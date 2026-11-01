//! Out-of-band GPU worker for the complex-symmetric tridiagonal reduction (design §9).
//!
//! The worker (`gym/quantum-bio/gpu/csym_tridiag.py`) is a separate process that reads
//! requests on stdin and answers on stdout, all little-endian:
//! - request: `b"QGB1"`, `n: u64`, then the `n × n` row-major matrix as `(re, im)` f64 pairs;
//! - reply: `status: u8` (1 = reduced, 0 = near-isotropic reflector), then if 1 the diagonal
//!   `d` and the off-diagonal `e` (`e[i]` couples `i` and `i + 1`), `n` complex values each.
//!
//! `QUGB_GPU_SOLVER` holds the worker's command line (whitespace-separated, no quoting).
use num_complex::Complex64;
use std::io::{self, BufReader, BufWriter, Read, Write};
use std::process::{Child, ChildStdin, ChildStdout, Command, Stdio};
use std::sync::{Mutex, OnceLock};

/// Smallest `N` sent to the worker; below it the CPU reduction is as fast.
pub const GPU_MIN_N: usize = 2000;

/// A running worker.
pub struct Bridge {
    child: Child,
    stdin: BufWriter<ChildStdin>,
    stdout: BufReader<ChildStdout>,
}

impl Bridge {
    /// Starts the worker `cmd` and waits for its ready line `QGB1 ready`.
    pub fn spawn(cmd: &str) -> io::Result<Bridge> {
        let mut parts = cmd.split_whitespace();
        let prog = parts.next().ok_or_else(|| io::Error::new(io::ErrorKind::InvalidInput, "empty QUGB_GPU_SOLVER"))?;
        let mut child = Command::new(prog).args(parts).stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::inherit()).spawn()?;
        let stdin = BufWriter::with_capacity(1 << 20, child.stdin.take().expect("piped stdin"));
        let mut stdout = BufReader::with_capacity(1 << 20, child.stdout.take().expect("piped stdout"));
        let mut ready = [0u8; 11];
        if let Err(e) = stdout.read_exact(&mut ready) {
            let _ = child.kill();
            return Err(e);
        }
        if &ready != b"QGB1 ready\n" {
            let _ = child.kill();
            return Err(io::Error::new(io::ErrorKind::InvalidData, "GPU worker sent no ready line"));
        }
        Ok(Bridge { child, stdin, stdout })
    }

    /// Tridiagonal `(d, e)` of the complex-symmetric row-major `a`, or `None` when the worker
    /// meets a near-isotropic reflector (the caller then uses the general solver).
    pub fn tridiagonalize(&mut self, a: &[Complex64], n: usize) -> io::Result<Option<(Vec<Complex64>, Vec<Complex64>)>> {
        assert_eq!(a.len(), n * n);
        self.tridiagonalize_rows(n, |i, row| row.copy_from_slice(&a[i * n..(i + 1) * n]))
    }

    /// `tridiagonalize` of the `n × n` matrix whose row `i` is produced by `row(i, out)`: each row
    /// is streamed as it is formed, so the host holds one row, never the matrix (design §9).
    // @spec NC-GYM-QUGB-029
    pub fn tridiagonalize_rows(&mut self, n: usize, mut row: impl FnMut(usize, &mut [Complex64])) -> io::Result<Option<(Vec<Complex64>, Vec<Complex64>)>> {
        self.stdin.write_all(b"QGB1")?;
        self.stdin.write_all(&(n as u64).to_le_bytes())?;
        let mut r = vec![Complex64::new(0.0, 0.0); n];
        let mut buf = Vec::with_capacity(n * 16);
        for i in 0..n {
            row(i, &mut r);
            buf.clear();
            for z in &r {
                buf.extend_from_slice(&z.re.to_le_bytes());
                buf.extend_from_slice(&z.im.to_le_bytes());
            }
            self.stdin.write_all(&buf)?;
        }
        self.stdin.flush()?;
        let mut status = [0u8; 1];
        self.stdout.read_exact(&mut status)?;
        match status[0] {
            0 => Ok(None),
            1 => {
                let mut read_vec = || -> io::Result<Vec<Complex64>> {
                    let mut raw = vec![0u8; n * 16];
                    self.stdout.read_exact(&mut raw)?;
                    Ok(raw.as_chunks::<16>().0.iter().map(|c| Complex64::new(f64::from_le_bytes(c[..8].try_into().unwrap()), f64::from_le_bytes(c[8..].try_into().unwrap()))).collect())
                };
                let d = read_vec()?;
                let e = read_vec()?;
                Ok(Some((d, e)))
            }
            s => Err(io::Error::new(io::ErrorKind::InvalidData, format!("GPU worker status {s}"))),
        }
    }
}

impl Drop for Bridge {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

/// The process-wide worker named by `QUGB_GPU_SOLVER`, started on first use; `None` when the
/// variable is unset or the worker failed (a failure is reported once and the CPU is used).
fn shared() -> &'static Mutex<Option<Bridge>> {
    static B: OnceLock<Mutex<Option<Bridge>>> = OnceLock::new();
    B.get_or_init(|| {
        let b = std::env::var("QUGB_GPU_SOLVER").ok().and_then(|cmd| match Bridge::spawn(&cmd) {
            Ok(b) => Some(b),
            Err(e) => {
                eprintln!("quantum-bio: GPU worker {cmd:?} unavailable ({e}); using the CPU");
                None
            }
        });
        Mutex::new(b)
    })
}

/// Reduction on the shared worker: `Some(result)` when the worker answered, `None` when no
/// worker is available (then or after a failure, which retires the worker).
pub(crate) fn tridiagonalize_shared(a: &[Complex64], n: usize) -> Option<Option<(Vec<Complex64>, Vec<Complex64>)>> {
    assert_eq!(a.len(), n * n);
    tridiagonalize_shared_rows(n, |i, row| row.copy_from_slice(&a[i * n..(i + 1) * n]))
}

/// `tridiagonalize_shared` with the rows streamed from `row` (see `Bridge::tridiagonalize_rows`).
pub(crate) fn tridiagonalize_shared_rows(n: usize, row: impl FnMut(usize, &mut [Complex64])) -> Option<Option<(Vec<Complex64>, Vec<Complex64>)>> {
    let mut guard = shared().lock().unwrap_or_else(|p| p.into_inner());
    let bridge = guard.as_mut()?;
    match bridge.tridiagonalize_rows(n, row) {
        Ok(r) => Some(r),
        Err(e) => {
            eprintln!("quantum-bio: GPU worker failed ({e}); using the CPU from now on");
            *guard = None;
            None
        }
    }
}
