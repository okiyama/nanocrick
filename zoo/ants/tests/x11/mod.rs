//! A private X server for the window tests (ants-design §10.3): `Xvfb` on a display of its own,
//! driven by `x11drive.py` (XTest input, window lookup, `WM_DELETE_WINDOW`), so a test opens its
//! window and injects its input there and never on the desktop. The exhibit under test runs as an
//! X11 client (`WAYLAND_DISPLAY` removed, `DISPLAY` the private server). Every failure to provide
//! the server, Python, `libXtst` or XTEST is a reason the test is `unavailable`.
#![allow(dead_code)]
use std::path::{Path, PathBuf};
use std::process::{Child, Command, ExitStatus, Stdio};
use std::sync::atomic::{AtomicU32, Ordering};
use std::time::{Duration, Instant};

static NEXT: AtomicU32 = AtomicU32::new(0);

fn driver() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/x11/x11drive.py")
}

/// A running `Xvfb`, killed on drop.
pub struct Display {
    xvfb: Child,
    /// The display name, `:N`.
    pub name: String,
}

/// A viewable top-level window: its id and absolute geometry.
#[derive(Clone, Debug)]
pub struct Win {
    pub id: String,
    pub x: i32,
    pub y: i32,
    pub w: u32,
    pub h: u32,
}

impl Display {
    /// An existing X display (no server is started or stopped), for checks that need its window
    /// manager; `Err` when it cannot be opened or lacks XTEST.
    pub fn attach(name: &str) -> Result<Display, String> {
        // A placeholder child that has already exited stands in for the server.
        let mut xvfb = Command::new("true").spawn().map_err(|e| format!("true: {e}"))?;
        let _ = xvfb.wait();
        let d = Display { xvfb, name: name.to_string() };
        d.drive(&["probe"]).map_err(|(_, why)| why)?;
        Ok(d)
    }

    /// Starts `Xvfb` with one `1280 × 720` screen on a display number no other server holds.
    pub fn start() -> Result<Display, String> {
        let base = 300 + std::process::id() % 400;
        for _ in 0..24 {
            let n = base + NEXT.fetch_add(1, Ordering::SeqCst) * 7 % 2000;
            let name = format!(":{n}");
            let xvfb = Command::new("Xvfb")
                .args([name.as_str(), "-nolisten", "tcp", "-screen", "0", "1280x720x24"])
                .stdin(Stdio::null())
                .stdout(Stdio::null())
                .stderr(Stdio::null())
                .spawn()
                .map_err(|e| format!("Xvfb: {e}"))?;
            let mut d = Display { xvfb, name };
            let t0 = Instant::now();
            loop {
                if d.xvfb.try_wait().ok().flatten().is_some() {
                    break; // the display number is taken: try the next one
                }
                match d.drive(&["probe"]) {
                    Ok(_) => return Ok(d),
                    Err((2, why)) if !why.contains("cannot open the display") => return Err(why),
                    Err((_, why)) if t0.elapsed() > Duration::from_secs(5) => return Err(format!("Xvfb {} did not come up: {why}", d.name)),
                    Err(_) => std::thread::sleep(Duration::from_millis(50)),
                }
            }
        }
        Err("no free X display number for Xvfb".into())
    }

    /// Runs one `x11drive.py` action against this display; `Err((status, stderr))` on failure.
    pub fn drive(&self, args: &[&str]) -> Result<String, (i32, String)> {
        let o = Command::new("python3")
            .arg("-I")
            .arg(driver())
            .args(args)
            .env("DISPLAY", &self.name)
            .output()
            .map_err(|e| (2, format!("python3: {e}")))?;
        if o.status.success() {
            Ok(String::from_utf8_lossy(&o.stdout).trim().to_string())
        } else {
            Err((o.status.code().unwrap_or(-1), String::from_utf8_lossy(&o.stderr).trim().to_string()))
        }
    }

    /// Waits up to `secs` for a viewable window named `name`.
    pub fn find(&self, name: &str, secs: u32) -> Result<Win, String> {
        let out = self.drive(&["find", name, &secs.to_string()]).map_err(|(_, e)| e)?;
        let f: Vec<&str> = out.split_whitespace().collect();
        let n = |i: usize| f[i].parse::<i64>().unwrap();
        Ok(Win { id: f[0].to_string(), x: n(1) as i32, y: n(2) as i32, w: n(3) as u32, h: n(4) as u32 })
    }

    /// Presses and releases `button` (1 left, 3 right) with the pointer at `(x, y)` in `win`.
    pub fn click(&self, win: &Win, x: i32, y: i32, button: u32) {
        self.drive(&["click", &win.id, &x.to_string(), &y.to_string(), &button.to_string()]).expect("click");
    }

    /// Presses and releases the key named by X keysym `keysym` in `win`.
    pub fn key(&self, win: &Win, keysym: &str) {
        self.drive(&["key", &win.id, keysym]).expect("key");
    }

    /// Asks `win` to close, as a window manager does (`WM_DELETE_WINDOW`).
    pub fn close(&self, win: &Win) {
        self.drive(&["close", &win.id]).expect("close");
    }

    /// The pixels of `win` as rows of `[r, g, b]`, read back from the server, with its size.
    pub fn capture(&self, win: &Win, scratch: &Path) -> (u32, u32, Vec<[u8; 3]>) {
        let file = scratch.join(format!("capture-{}.bgrx", NEXT.fetch_add(1, Ordering::SeqCst)));
        let out = self.drive(&["capture", &win.id, file.to_str().unwrap()]).expect("capture");
        let f: Vec<u32> = out.split_whitespace().map(|v| v.parse().unwrap()).collect();
        let raw = std::fs::read(&file).unwrap();
        let _ = std::fs::remove_file(&file);
        (f[0], f[1], raw.chunks(4).map(|p| [p[2], p[1], p[0]]).collect())
    }

    /// `bin` as an X11 client of this display.
    pub fn command(&self, bin: &str) -> Command {
        let mut c = Command::new(bin);
        c.env_remove("WAYLAND_DISPLAY").env("DISPLAY", &self.name).stdin(Stdio::null()).stdout(Stdio::null());
        c
    }
}

impl Drop for Display {
    fn drop(&mut self) {
        let _ = self.xvfb.kill();
        let _ = self.xvfb.wait();
    }
}

/// A child process killed on drop unless it has exited, so no window outlives its test.
pub struct Running(pub Child);

impl Running {
    /// Waits up to `secs` for the process to exit; `None` (and the process killed) on timeout.
    pub fn wait(&mut self, secs: u64) -> Option<ExitStatus> {
        let t0 = Instant::now();
        while t0.elapsed() < Duration::from_secs(secs) {
            if let Some(s) = self.0.try_wait().ok().flatten() {
                return Some(s);
            }
            std::thread::sleep(Duration::from_millis(20));
        }
        let _ = self.0.kill();
        let _ = self.0.wait();
        None
    }
    /// True once the process has exited.
    pub fn exited(&mut self) -> bool {
        self.0.try_wait().ok().flatten().is_some()
    }
}

impl Drop for Running {
    fn drop(&mut self) {
        if !self.exited() {
            let _ = self.0.kill();
            let _ = self.0.wait();
        }
    }
}

/// Polls `f` every 20 ms for up to `secs`; true once it holds.
pub fn wait_until(secs: u64, mut f: impl FnMut() -> bool) -> bool {
    let t0 = Instant::now();
    while t0.elapsed() < Duration::from_secs(secs) {
        if f() {
            return true;
        }
        std::thread::sleep(Duration::from_millis(20));
    }
    f()
}

/// The length of `path` in bytes, 0 when absent.
pub fn len(path: &Path) -> u64 {
    std::fs::metadata(path).map(|m| m.len()).unwrap_or(0)
}

/// Waits until `path` stops growing for `quiet_ms` (a paused source logs nothing).
pub fn wait_still(path: &Path, quiet_ms: u64, secs: u64) -> bool {
    let t0 = Instant::now();
    let mut last = (len(path), Instant::now());
    while t0.elapsed() < Duration::from_secs(secs) {
        std::thread::sleep(Duration::from_millis(20));
        let l = len(path);
        if l != last.0 {
            last = (l, Instant::now());
        } else if last.1.elapsed() >= Duration::from_millis(quiet_ms) {
            return true;
        }
    }
    false
}
