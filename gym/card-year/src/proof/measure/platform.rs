// lane: proof-measure
//! What the machine says of itself (`proof-design.md` §12.2). The readers of `/proc` text are functions of the text.

use crate::proof::ProofError;
use std::path::{Path, PathBuf};
use std::process::Command;

/// The platform lines of the section.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Platform {
    /// `/proc/sys/kernel/osrelease`.
    pub kernel: String,
    /// Whether it is WSL2, else native Linux.
    pub wsl2: bool,
    /// The CPU's model name.
    pub cpu: String,
    /// `MemTotal` in kB.
    pub memory_kb: u64,
    /// File system of the run directory.
    pub file_system: String,
    /// The logical cores.
    pub cores: u32,
    /// The revision of the sources this program was built from, as `rerun.sh` had it compiled in; `None` without.
    pub program_revision: Option<String>,
    /// That of the working tree now: 12 digits of the commit, with `+` for a change.
    pub tree_revision: String,
    /// The compiler's version, compiled in likewise.
    pub compiler: Option<String>,
    /// Whether this is a debug build.
    pub debug: bool,
}

impl Platform {
    /// Reads it for runs below `dir`, an existing directory, and for the file `results` that will be written.
    // @spec NC-GYM-CARD-PROOF-398, NC-GYM-CARD-PROOF-797
    pub fn read(dir: &Path, results: &Path) -> Result<Platform, ProofError> {
        let text = |path: &str| std::fs::read_to_string(path).map_err(|e| ProofError::new(74, format!("{path}: {e}")));
        let absent = |what: &str| ProofError::new(74, format!("the {what} cannot be determined"));
        let at = |path: &Path, e: std::io::Error| ProofError::new(74, format!("{}: {e}", path.display()));
        let kernel = text("/proc/sys/kernel/osrelease")?.trim().to_owned();
        let dir = dir.canonicalize().map_err(|e| at(dir, e))?;
        let results = resolved(results).map_err(|e| at(results, e))?;
        let top = PathBuf::from(git(&["rev-parse", "--show-toplevel"])?.trim_end_matches('\n'));
        let results = results.strip_prefix(&top).ok().and_then(Path::to_str);
        let status = git(&["status", "--porcelain", "-z", "--untracked-files=all"])?;
        Ok(Platform {
            wsl2: is_wsl2(&kernel),
            kernel,
            cpu: cpu_model(&text("/proc/cpuinfo")?).ok_or_else(|| absent("CPU"))?,
            memory_kb: memory_kb(&text("/proc/meminfo")?).ok_or_else(|| absent("memory"))?,
            file_system: file_system(&text("/proc/mounts")?, &dir).ok_or_else(|| absent("file system"))?,
            cores: cores(&text("/proc/cpuinfo")?),
            program_revision: carried_revision(option_env!("CARD_YEAR_REVISION")),
            compiler: option_env!("CARD_YEAR_COMPILER").map(str::to_owned),
            tree_revision: revision(&git(&["rev-parse", "HEAD"])?, &status, results).ok_or_else(|| absent("source revision"))?,
            debug: cfg!(debug_assertions),
        })
    }
}

/// Whether a kernel release is that of WSL2.
pub fn is_wsl2(release: &str) -> bool {
    release.to_ascii_lowercase().contains("wsl2")
}

/// The first `model name` of `/proc/cpuinfo`.
pub fn cpu_model(cpuinfo: &str) -> Option<String> {
    let line = cpuinfo.lines().find(|l| l.starts_with("model name"))?;
    Some(line.split_once(':')?.1.trim().to_owned())
}

/// The logical cores of `/proc/cpuinfo`.
pub fn cores(cpuinfo: &str) -> u32 {
    cpuinfo.lines().filter(|l| l.starts_with("processor")).count() as u32
}

/// `MemTotal` of `/proc/meminfo`, in kB.
pub fn memory_kb(meminfo: &str) -> Option<u64> {
    meminfo.lines().find_map(|l| l.strip_prefix("MemTotal:"))?.trim().strip_suffix("kB")?.trim().parse().ok()
}

/// The file system type of the longest mount point in `/proc/mounts` that holds the absolute path `dir`; of two
/// mounts on one point the later.
pub fn file_system(mounts: &str, dir: &Path) -> Option<String> {
    let mount = |line: &str| {
        let mut fields = line.split_whitespace().skip(1);
        let point = fields.next()?.replace("\\040", " ").replace("\\011", "\t").replace("\\012", "\n").replace("\\134", "\\");
        Some((PathBuf::from(point), fields.next()?.to_owned()))
    };
    // The last of several greatest, so a later mount hides an earlier one.
    mounts.lines().filter_map(mount).filter(|(point, _)| dir.starts_with(point)).max_by_key(|(point, _)| point.components().count()).map(|(_, kind)| kind)
}

/// User and system clock ticks of the children waited for, from `/proc/self/stat` (PROOF-396).
pub fn children_ticks(stat: &str) -> Option<(u64, u64)> {
    // The program's name, in parentheses, is field 2 and may hold anything.
    let mut fields = stat.rsplit_once(')')?.1.split_whitespace().skip(13);
    Some((fields.next()?.parse().ok()?, fields.next()?.parse().ok()?))
}

/// The revision from `git rev-parse HEAD` and `git status --porcelain -z`: 12 digits, and `+` when a path other than
/// `results`, both seen from the top of the working tree, has a change.
pub fn revision(head: &str, status: &str, results: Option<&str>) -> Option<String> {
    let digits = head.trim().get(..12).filter(|d| d.bytes().all(|b| b.is_ascii_hexdigit()))?;
    // Each entry is two letters, a space and a path. A renamed or copied file has a second path, which is an
    // entry of its own here and counts as a change either way.
    let changed = status.split('\0').filter(|e| !e.is_empty()).any(|entry| entry.get(3..) != results || results.is_none());
    Some(format!("{digits}{}", if changed { "+" } else { "" }))
}

/// Runs git on the sources this program was built from and returns what it prints.
fn git(args: &[&str]) -> Result<String, ProofError> {
    let failed = |why: String| ProofError::new(74, format!("git {}: {why}", args.join(" ")));
    let output = Command::new("git")
        .args(["--no-optional-locks", "-C", env!("CARGO_MANIFEST_DIR")])
        .args(args)
        .output()
        .map_err(|e| failed(e.to_string()))?;
    if !output.status.success() {
        return Err(failed(String::from_utf8_lossy(&output.stderr).into_owned()));
    }
    String::from_utf8(output.stdout).map_err(|e| failed(e.to_string()))
}

/// The absolute path of a file that need not exist, links in it resolved as far as it exists.
pub fn resolved(path: &Path) -> std::io::Result<PathBuf> {
    if let Ok(whole) = path.canonicalize() {
        return Ok(whole);
    }
    let dir = path.parent().filter(|d| !d.as_os_str().is_empty()).unwrap_or(Path::new("."));
    Ok(dir.canonicalize()?.join(path.file_name().unwrap_or_default()))
}

/// A revision that was compiled in, when it has the form of one: 12 lowercase hexadecimal digits and perhaps `+`.
// @spec NC-GYM-CARD-PROOF-398
pub fn carried_revision(text: Option<&str>) -> Option<String> {
    let digits = text?.strip_suffix('+').or(text)?;
    let lower_hex = |b: u8| b.is_ascii_digit() || (b'a'..=b'f').contains(&b);
    (digits.len() == 12 && digits.bytes().all(lower_hex)).then(|| text.map(str::to_owned))?
}
