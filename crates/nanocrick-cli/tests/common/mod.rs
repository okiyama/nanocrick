#![allow(dead_code)]
use std::path::{Path, PathBuf};
use std::process::{Command, Output};
use std::sync::atomic::{AtomicU32, Ordering};


/// Root for this test binary's scratch directories, under cargo's per-target temp dir. On first
/// use it removes directories left by earlier runs of the same test binary.
fn scratch_root() -> std::path::PathBuf {
    static ROOT: std::sync::OnceLock<std::path::PathBuf> = std::sync::OnceLock::new();
    ROOT.get_or_init(|| {
        let exe = std::env::current_exe().ok().and_then(|p| p.file_stem().map(|s| s.to_string_lossy().into_owned())).unwrap_or_default();
        let root = std::path::Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("nc-cli-{exe}"));
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(&root).unwrap();
        root
    })
    .clone()
}

pub const EXE: &str = env!("CARGO_BIN_EXE_nc-rust");

pub fn tmpdir(name: &str) -> PathBuf {
    static N: AtomicU32 = AtomicU32::new(0);
    let d = scratch_root().join(format!("{}-{name}", N.fetch_add(1, Ordering::Relaxed)));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    d
}

/// A run directory: ingress `in.bin`, egress `out.bin`, DLQ `dlq.bin`, savepoint base `sp`.
pub struct RunDir(pub PathBuf);

impl RunDir {
    pub fn new(name: &str, ingress: &[nc_core::nc_abi::WireRecord]) -> RunDir {
        let d = tmpdir(name);
        nc_datagen::write_file(&d.join("in.bin"), ingress).unwrap();
        RunDir(d)
    }
    pub fn p(&self, f: &str) -> PathBuf {
        self.0.join(f)
    }
    pub fn run_args(&self, partition: &str, extra: &[&str]) -> Vec<String> {
        let mut a: Vec<String> = [
            "run", "--in", &self.p("in.bin").display().to_string(), "--out", &self.p("out.bin").display().to_string(),
            "--dlq", &self.p("dlq.bin").display().to_string(), "--savepoint", &self.p("sp").display().to_string(),
            "--profile", "account", "--layout", "fraud_auth", "--slots", "3000",
            "--operators", "fraud.spend,fraud.velocity,fraud.geo", "--partition", partition,
        ]
        .iter()
        .map(|s| s.to_string())
        .collect();
        a.extend(extra.iter().map(|s| s.to_string()));
        a
    }
    pub fn run(&self, partition: &str, extra: &[&str]) -> Output {
        Command::new(EXE).args(self.run_args(partition, extra)).output().unwrap()
    }
    /// `nc-rust savepoint export sp --out export.bin`, returning the export bytes.
    pub fn export(&self) -> Vec<u8> {
        let out = self.p("export.bin");
        let o = Command::new(EXE).args(["savepoint", "export"]).arg(self.p("sp")).arg("--out").arg(&out).output().unwrap();
        assert!(o.status.success(), "export failed: {}", String::from_utf8_lossy(&o.stderr));
        std::fs::read(out).unwrap()
    }
    /// (egress, DLQ, export) bytes.
    pub fn artifacts(&self) -> (Vec<u8>, Vec<u8>, Vec<u8>) {
        (std::fs::read(self.p("out.bin")).unwrap(), std::fs::read(self.p("dlq.bin")).unwrap(), self.export())
    }
}

/// The JSON stop line: the last non-empty stderr line.
pub fn stop_line(o: &Output) -> String {
    String::from_utf8_lossy(&o.stderr).lines().rev().find(|l| !l.trim().is_empty()).unwrap_or("").to_string()
}

/// Extracts `"key":value` from a flat JSON object line (numbers and strings).
pub fn json_field(line: &str, key: &str) -> Option<String> {
    let pat = format!("\"{key}\":");
    let start = line.find(&pat)? + pat.len();
    let rest = line[start..].trim_start();
    if let Some(s) = rest.strip_prefix('"') {
        Some(s[..s.find('"')?].to_string())
    } else {
        Some(rest[..rest.find(|c: char| c == ',' || c == '}').unwrap_or(rest.len())].trim().to_string())
    }
}

pub fn append_garbage(path: &Path) {
    use std::io::Write;
    let mut f = std::fs::OpenOptions::new().append(true).create(true).open(path).unwrap();
    f.write_all(&[0xAB; 128 * 3 + 40]).unwrap();
}
