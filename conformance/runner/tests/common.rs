#![allow(dead_code)]
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

pub const EXE: &str = env!("CARGO_BIN_EXE_nc-conformance");

pub fn scratch(name: &str) -> PathBuf {
    let d = Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("nc-conformance-{name}"));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    d
}

pub fn run(args: &[&str]) -> Output {
    Command::new(EXE).args(args).output().unwrap()
}

pub fn text(o: &Output) -> String {
    format!("{}{}", String::from_utf8_lossy(&o.stdout), String::from_utf8_lossy(&o.stderr))
}

/// The last stdout line (the summary).
pub fn summary(o: &Output) -> String {
    String::from_utf8_lossy(&o.stdout).lines().rev().find(|l| !l.trim().is_empty()).unwrap_or("").to_string()
}

/// `go`/`elixir` runnable and an executable named: when false, those runtimes must be reported unavailable.
pub fn foreign_runtime_available(tool: &str, env: &str) -> bool {
    std::env::var_os(env).is_some() && Command::new(tool).arg(if tool == "go" { "version" } else { "--version" }).output().map(|o| o.status.success()).unwrap_or(false)
}

pub fn write_exe(path: &Path, body: &str) {
    std::fs::write(path, body).unwrap();
    std::fs::set_permissions(path, std::os::unix::fs::PermissionsExt::from_mode(0o755)).unwrap();
}

/// The runtime-selecting variables of the runner; tests that need a known environment remove them.
pub const RUNTIME_VARS: [&str; 6] = ["NC_RUST_BIN", "NC_RUST_FAULT_BIN", "NC_GO_BIN", "NC_GO_FAULT_BIN", "NC_ELIXIR_BIN", "NC_ELIXIR_FAULT_BIN"];

/// `nc-conformance ARGS` with every runtime variable removed and `NC_CONFORMANCE_TIMEOUT_S` unset.
pub fn bare(args: &[&str]) -> Command {
    let mut c = Command::new(EXE);
    c.args(args);
    for v in RUNTIME_VARS {
        c.env_remove(v);
    }
    c.env_remove("NC_CONFORMANCE_TIMEOUT_S");
    c
}

/// A `cargo` stand-in that fails every build with a two-line error containing a tab, so the runner
/// cannot build `nc-rust` (set as `CARGO`, which the runner builds with).
pub fn failing_cargo(dir: &Path) -> PathBuf {
    let p = dir.join("cargo");
    write_exe(&p, "#!/bin/sh\nprintf 'error: stub build failure\\n\\tsecond line\\n' >&2\nexit 101\n");
    p
}

/// A directory holding a `go` and an `elixir` that exit 0, so the toolchain checks pass.
pub fn fake_toolchains(dir: &Path) {
    write_exe(&dir.join("go"), "#!/bin/sh\nexit 0\n");
    write_exe(&dir.join("elixir"), "#!/bin/sh\nexit 0\n");
}

/// `dir` first on `PATH`.
pub fn path_with(dir: &Path) -> String {
    format!("{}:{}", dir.display(), std::env::var("PATH").unwrap_or_default())
}

/// A runtime stand-in that does not `exec`: it starts a background child that creates `marker`
/// after 3 s, then sleeps for a minute itself. Killing only the stand-in leaves the child running.
pub fn hanging_runtime(dir: &Path, marker: &Path) -> PathBuf {
    let p = dir.join("hanging-runtime");
    write_exe(&p, &format!("#!/bin/sh\n(sleep 3; touch '{}') &\nsleep 60\n", marker.display()));
    p
}
