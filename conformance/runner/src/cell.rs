//! Cells: resolving the two `nc-rust` forms, running one cell, exporting and digesting
//! (conformance-design §6.3).
use sha2::{Digest, Sha256};
use std::path::{Path, PathBuf};
use std::os::unix::process::CommandExt;
use std::process::{Command, ExitStatus, Stdio};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{mpsc, Arc, Mutex, OnceLock};
use std::time::{Duration, Instant};

/// A runtime column of the conformance matrix: `nc-rust` with its native operators or with the
/// Tier-1 C reference operators (`--operator-impl native` / `c-ffi`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Runtime {
    RustNative,
    RustCffi,
}

impl Runtime {
    pub const ALL: [Runtime; 2] = [Runtime::RustNative, Runtime::RustCffi];

    pub fn slug(self) -> &'static str {
        match self {
            Runtime::RustNative => "nc-rust-native",
            Runtime::RustCffi => "nc-rust-c-ffi",
        }
    }

    pub fn from_slug(s: &str) -> Option<Runtime> {
        Runtime::ALL.into_iter().find(|r| r.slug() == s)
    }
}

/// An executable implementing the runtime-design §7 CLI, plus flags every `run` gets.
#[derive(Clone, Debug)]
pub struct Exe {
    pub path: PathBuf,
    pub run_flags: Vec<String>,
}

fn crate_dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

/// Default root for generated fixtures and run directories (gitignored).
pub fn default_out(sub: &str) -> PathBuf {
    crate_dir().join("target/conformance").join(sub)
}

/// Why a check cannot run: `Unavailable` for an optional tool the host lacks or may not use
/// (`strace`; an incomplete verdict), `Failed` for an `nc-rust` build that fails (a failure).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum NotRun {
    Unavailable(String),
    Failed(String),
}

impl NotRun {
    pub fn reason(&self) -> &str {
        match self {
            NotRun::Unavailable(r) | NotRun::Failed(r) => r,
        }
    }
}

/// Longest reason kept by [`one_line`], in characters.
pub const REASON_MAX_CHARS: usize = 400;

/// A reason as one line (conformance-design §6.3 **Reasons**): lines trimmed and joined with ` / `,
/// tabs as spaces, cut at [`REASON_MAX_CHARS`] characters with a trailing `…`.
pub fn one_line(s: &str) -> String {
    let joined = s.lines().map(|l| l.replace('\t', " ").trim().to_string()).filter(|l| !l.is_empty()).collect::<Vec<_>>().join(" / ");
    if joined.chars().count() > REASON_MAX_CHARS {
        let mut cut: String = joined.chars().take(REASON_MAX_CHARS).collect();
        cut.push('…');
        cut
    } else {
        joined
    }
}

/// Default time limit of one runtime invocation.
pub const DEFAULT_TIME_LIMIT_S: u64 = 900;

/// The time limit of one runtime invocation: `NC_CONFORMANCE_TIMEOUT_S` (a positive whole number of
/// seconds) or [`DEFAULT_TIME_LIMIT_S`]; any other value of the variable is an error.
pub fn time_limit() -> Result<Duration, String> {
    match std::env::var("NC_CONFORMANCE_TIMEOUT_S") {
        Err(std::env::VarError::NotPresent) => Ok(Duration::from_secs(DEFAULT_TIME_LIMIT_S)),
        Ok(v) => match v.parse::<u64>() {
            Ok(n) if n > 0 => Ok(Duration::from_secs(n)),
            _ => Err(format!("NC_CONFORMANCE_TIMEOUT_S expects a positive whole number of seconds, got {v:?}")),
        },
        Err(e) => Err(format!("NC_CONFORMANCE_TIMEOUT_S: {e}")),
    }
}

/// Sends `SIGKILL` to every process of the process group `pgid` (`kill -s KILL -- -<pgid>`).
pub fn kill_group(pgid: u32) {
    let arg = format!("-{pgid}");
    for kill in ["kill", "/bin/kill", "/usr/bin/kill"] {
        let st = Command::new(kill).args(["-s", "KILL", "--", &arg]).stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null()).status();
        if st.is_ok() {
            return;
        }
    }
}

/// A command started in a new process group whose id is its pid.
pub fn spawn_in_group(cmd: &mut Command) -> std::io::Result<std::process::Child> {
    cmd.process_group(0).spawn()
}

/// A finished invocation: exit status, captured output, and wall time from spawn to exit.
pub struct Finished {
    pub status: ExitStatus,
    pub stdout: Vec<u8>,
    pub stderr: String,
    pub wall: Duration,
}

/// Runs `cmd` in its own process group with stdin closed and stdout and stderr captured. With a
/// `limit`, an invocation that has not exited and closed its output within it is killed with its
/// whole process group and reported as `timeout after <N> s`.
pub fn run_limited(cmd: &mut Command, limit: Option<Duration>) -> Result<Finished, String> {
    let program = cmd.get_program().to_string_lossy().into_owned();
    cmd.stdin(Stdio::null()).stdout(Stdio::piped()).stderr(Stdio::piped());
    let t = Instant::now();
    let mut child = spawn_in_group(cmd).map_err(|e| format!("spawn {program}: {e}"))?;
    let pgid = child.id();
    let (mut out, mut err) = (child.stdout.take().unwrap(), child.stderr.take().unwrap());
    let reader = |r: &mut dyn std::io::Read| {
        let mut v = Vec::new();
        let _ = r.read_to_end(&mut v);
        v
    };
    let out_t = std::thread::spawn(move || reader(&mut out));
    let err_t = std::thread::spawn(move || reader(&mut err));
    let timed_out = Arc::new(AtomicBool::new(false));
    let (done, watch) = mpsc::channel::<()>();
    let watchdog = limit.map(|lim| {
        let timed_out = timed_out.clone();
        std::thread::spawn(move || {
            if let Err(mpsc::RecvTimeoutError::Timeout) = watch.recv_timeout(lim) {
                timed_out.store(true, Ordering::SeqCst);
                kill_group(pgid);
            }
        })
    });
    let status = child.wait().map_err(|e| format!("wait {program}: {e}"));
    let wall = t.elapsed();
    let stdout = out_t.join().unwrap_or_default();
    let stderr = String::from_utf8_lossy(&err_t.join().unwrap_or_default()).into_owned();
    let _ = done.send(());
    if let Some(w) = watchdog {
        let _ = w.join();
    }
    if timed_out.load(Ordering::SeqCst) {
        return Err(format!("timeout after {} s", limit.unwrap_or_default().as_secs()));
    }
    Ok(Finished { status: status?, stdout, stderr, wall })
}

/// The `nc-rust` binary: `NC_RUST_BIN` (`NC_RUST_FAULT_BIN` for the fault-inject build), or a
/// release build of `crates/nanocrick-cli` (`cargo build --release -p nc-cli`, with
/// `--features fault-inject` for the fault build) into this crate's `target/nc-rust[-fault]/`.
pub fn nc_rust_bin(fault_inject: bool) -> Result<PathBuf, String> {
    static BUILT: OnceLock<Mutex<[Option<Result<PathBuf, String>>; 2]>> = OnceLock::new();
    let var = if fault_inject { "NC_RUST_FAULT_BIN" } else { "NC_RUST_BIN" };
    if let Some(p) = std::env::var_os(var) {
        return Ok(PathBuf::from(p));
    }
    let cell = BUILT.get_or_init(|| Mutex::new([None, None]));
    let mut g = cell.lock().unwrap();
    let slot = &mut g[fault_inject as usize];
    if slot.is_none() {
        *slot = Some(build_nc_rust(fault_inject));
    }
    slot.clone().unwrap()
}

fn build_nc_rust(fault_inject: bool) -> Result<PathBuf, String> {
    let manifest = crate_dir().join("../../Cargo.toml");
    let target = crate_dir().join(if fault_inject { "target/nc-rust-fault" } else { "target/nc-rust" });
    let cargo = std::env::var_os("CARGO").unwrap_or_else(|| "cargo".into());
    let mut c = Command::new(&cargo);
    c.args(["build", "--release", "-q", "-p", "nc-cli", "--manifest-path"]).arg(&manifest).arg("--target-dir").arg(&target);
    if fault_inject {
        c.args(["--features", "fault-inject"]);
    }
    let o = c.output().map_err(|e| one_line(&format!("nc-rust build failed: cannot run {cargo:?}: {e}")))?;
    if !o.status.success() {
        return Err(one_line(&format!("nc-rust build failed: {}", String::from_utf8_lossy(&o.stderr))));
    }
    Ok(target.join("release/nc-rust"))
}

/// Resolves a runtime to the `nc-rust` executable (`nc_rust`, else [`nc_rust_bin`]) with its
/// `--operator-impl` flag, or fails with `nc-rust build failed: ...`.
pub fn resolve(rt: Runtime, nc_rust: Option<&Path>) -> Result<Exe, NotRun> {
    let path = match nc_rust {
        Some(p) => p.to_path_buf(),
        None => nc_rust_bin(false).map_err(NotRun::Failed)?,
    };
    let imp = match rt {
        Runtime::RustNative => "native",
        Runtime::RustCffi => "c-ffi",
    };
    Ok(Exe { path, run_flags: vec!["--operator-impl".into(), imp.into()] })
}

/// The operator chain of a run, as its `--profile`, `--layout` and `--operators` flags.
#[derive(Debug)]
pub struct Chain {
    pub profile: &'static str,
    pub layout: &'static str,
    pub operators: &'static str,
}

/// The reference fraud chain (conformance-design §3), over `G1`–`G3` and `K1`.
pub const FRAUD_CHAIN: Chain = Chain { profile: "account", layout: "fraud_auth", operators: "fraud.spend,fraud.velocity,fraud.geo" };

/// The application chain (conformance-design §3.4), over `A1`: layout `0x80`, profile `0x8000`.
pub const TALLY_CHAIN: Chain = Chain { profile: "32768", layout: "128", operators: "tally.count,tally.limit" };

/// The flags of one `run`.
#[derive(Clone, Debug)]
pub struct RunSpec {
    pub chain: &'static Chain,
    pub slots: u64,
    pub partition: String,
    pub batch: Option<usize>,
    pub ring: Option<usize>,
    pub verify_ownership: bool,
}

/// A run directory: `egress.bin`, `dlq.bin`, savepoint base `sp`, `export.bin`.
pub struct RunDir(pub PathBuf);

impl RunDir {
    /// A fresh, empty directory.
    pub fn fresh(path: PathBuf) -> std::io::Result<RunDir> {
        let _ = std::fs::remove_dir_all(&path);
        std::fs::create_dir_all(&path)?;
        Ok(RunDir(path))
    }

    pub fn p(&self, f: &str) -> PathBuf {
        self.0.join(f)
    }

    pub fn run_args(&self, exe: &Exe, input: &Path, s: &RunSpec) -> Vec<String> {
        let d = |f: &str| self.p(f).display().to_string();
        let mut a: Vec<String> = vec!["run".into(), "--in".into(), input.display().to_string(), "--out".into(), d("egress.bin"), "--dlq".into(), d("dlq.bin")];
        a.extend(["--savepoint".into(), d("sp"), "--profile".into(), s.chain.profile.into(), "--layout".into(), s.chain.layout.into()]);
        a.extend(["--slots".into(), s.slots.to_string(), "--operators".into(), s.chain.operators.into()]);
        a.extend(["--partition".into(), s.partition.clone()]);
        a.extend(exe.run_flags.iter().cloned());
        if let Some(b) = s.batch {
            a.extend(["--batch".into(), b.to_string()]);
        }
        if let Some(r) = s.ring {
            a.extend(["--ring".into(), r.to_string()]);
        }
        if s.verify_ownership {
            a.push("--verify-ownership".into());
        }
        a
    }

    pub fn command(&self, exe: &Exe, input: &Path, s: &RunSpec) -> Command {
        let mut c = Command::new(&exe.path);
        c.args(self.run_args(exe, input, s));
        c
    }

    /// Runs `run` to completion in its own process group, timing it from spawn to exit; with a
    /// `limit`, a run past it is killed with its process group and fails as `timeout after <N> s`.
    pub fn run(&self, exe: &Exe, input: &Path, s: &RunSpec, limit: Option<Duration>) -> Result<RunOutcome, String> {
        let f = run_limited(&mut self.command(exe, input, s), limit)?;
        Ok(RunOutcome { status: f.status, stderr: f.stderr, wall: f.wall })
    }

    /// `savepoint export sp --out export.bin` with the same runtime's CLI, under the same `limit`.
    pub fn export(&self, exe: &Exe, limit: Option<Duration>) -> Result<PathBuf, String> {
        let out = self.p("export.bin");
        let mut c = Command::new(&exe.path);
        c.args(["savepoint", "export"]).arg(self.p("sp")).arg("--out").arg(&out);
        let f = run_limited(&mut c, limit).map_err(|e| format!("savepoint export: {e}"))?;
        if !f.status.success() {
            return Err(format!("savepoint export failed: {}", stop_line(&f.stderr)));
        }
        Ok(out)
    }

    /// Exports, then digests `egress.bin`, `dlq.bin` and `export.bin`.
    pub fn digests(&self, exe: &Exe, limit: Option<Duration>) -> Result<Digests, String> {
        self.export(exe, limit)?;
        let h = |f: &str| sha256_file(&self.p(f)).map_err(|e| format!("{f}: {e}"));
        Ok(Digests { egress: h("egress.bin")?, dlq: h("dlq.bin")?, export: h("export.bin")? })
    }
}

pub struct RunOutcome {
    pub status: ExitStatus,
    pub stderr: String,
    pub wall: Duration,
}

impl RunOutcome {
    pub fn stop_line(&self) -> String {
        stop_line(&self.stderr)
    }
}

/// SHA-256 digests (lowercase hex) of a cell's three artifacts.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Digests {
    pub egress: String,
    pub dlq: String,
    pub export: String,
}

impl Digests {
    /// Names of the artifacts whose digest differs from `want`.
    pub fn differing(&self, want: &Digests) -> Vec<&'static str> {
        let mut d = Vec::new();
        if self.egress != want.egress {
            d.push("egress");
        }
        if self.dlq != want.dlq {
            d.push("dlq");
        }
        if self.export != want.export {
            d.push("export");
        }
        d
    }

    /// Reads `<dir>/{egress,dlq,export}.sha256`.
    pub fn read_golden(dir: &Path) -> Result<Digests, String> {
        let r = |a: &str| {
            let p = dir.join(format!("{a}.sha256"));
            std::fs::read_to_string(&p).map(|s| s.trim().to_string()).map_err(|e| format!("{}: {e}", p.display()))
        };
        Ok(Digests { egress: r("egress")?, dlq: r("dlq")?, export: r("export")? })
    }
}

/// Streaming SHA-256 of a file, lowercase hex.
pub fn sha256_file(path: &Path) -> std::io::Result<String> {
    use std::io::Read;
    let mut f = std::fs::File::open(path)?;
    let mut h = Sha256::new();
    let mut buf = vec![0u8; 1 << 20];
    loop {
        let n = f.read(&mut buf)?;
        if n == 0 {
            break;
        }
        h.update(&buf[..n]);
    }
    Ok(h.finalize().iter().map(|b| format!("{b:02x}")).collect())
}

/// The JSON stop line: the last non-empty stderr line.
pub fn stop_line(stderr: &str) -> String {
    stderr.lines().rev().find(|l| !l.trim().is_empty()).unwrap_or("").to_string()
}

/// `"key":value` from a flat JSON object line (numbers and strings).
pub fn json_field(line: &str, key: &str) -> Option<String> {
    let pat = format!("\"{key}\":");
    let start = line.find(&pat)? + pat.len();
    let rest = line[start..].trim_start();
    if let Some(s) = rest.strip_prefix('"') {
        Some(s[..s.find('"')?].to_string())
    } else {
        Some(rest[..rest.find([',', '}']).unwrap_or(rest.len())].trim().to_string())
    }
}

/// Appends bytes past the committed cursors (§6.2 step 3).
pub fn append_garbage(path: &Path) -> std::io::Result<()> {
    use std::io::Write;
    std::fs::OpenOptions::new().append(true).create(true).open(path)?.write_all(&[0xAB; 128 * 3 + 40])
}

/// Verdict over a harness's checks: 0 all ran and passed, 1 any failed, 2 none failed but some unavailable.
#[derive(Default)]
pub struct Tally {
    pub total: usize,
    pub passed: usize,
    pub failed: usize,
    /// (runtime, reason) → count.
    pub unavailable: std::collections::BTreeMap<(String, String), usize>,
}

impl Tally {
    pub fn exit(&self) -> i32 {
        if self.failed > 0 {
            1
        } else if !self.unavailable.is_empty() {
            2
        } else {
            0
        }
    }

    /// Counts `n` checks of `runtime` that could not run: unavailable, or failed.
    pub fn not_run(&mut self, runtime: &str, why: &NotRun, n: usize) {
        match why {
            NotRun::Unavailable(r) => *self.unavailable.entry((runtime.to_string(), r.clone())).or_default() += n,
            NotRun::Failed(_) => self.failed += n,
        }
    }

    pub fn summary(&self, what: &str, wall: Duration) -> String {
        let verdict = ["PASS", "FAIL", "INCOMPLETE"][self.exit() as usize];
        let un: usize = self.unavailable.values().sum();
        let mut s = format!(
            "{verdict}: {} {what}, {} run, {} passed, {} failed, {un} unavailable",
            self.total,
            self.passed + self.failed,
            self.passed,
            self.failed
        );
        for ((rt, why), n) in &self.unavailable {
            s.push_str(&format!("; {rt}: {n} unavailable ({why})"));
        }
        s.push_str(&format!("; wall {:.1} s", wall.as_secs_f64()));
        s
    }
}
