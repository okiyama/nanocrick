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
