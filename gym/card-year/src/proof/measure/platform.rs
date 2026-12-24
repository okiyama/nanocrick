// lane: proof-measure
//! What the machine says of itself (`proof-design.md` §12.2). The readers of `/proc` text are functions of the text.

use crate::proof::ProofError;
use std::path::Path;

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
    /// 12 digits of the commit, with `+` for a changed working tree.
    pub revision: String,
    /// Whether this is a debug build.
    pub debug: bool,
}

impl Platform {
    /// Reads it for runs below `dir`, an existing directory, and for the file `results` that will be written.
    pub fn read(dir: &Path, results: &Path) -> Result<Platform, ProofError> {
        let _ = (dir, results);
        todo!()
    }
}

/// Whether a kernel release is that of WSL2.
pub fn is_wsl2(release: &str) -> bool {
    let _ = release;
    todo!()
}

/// The first `model name` of `/proc/cpuinfo`.
pub fn cpu_model(cpuinfo: &str) -> Option<String> {
    let _ = cpuinfo;
    todo!()
}

/// `MemTotal` of `/proc/meminfo`, in kB.
pub fn memory_kb(meminfo: &str) -> Option<u64> {
    let _ = meminfo;
    todo!()
}

/// The file system type of the longest mount point in `/proc/mounts` that holds the absolute path `dir`; of two
/// mounts on one point the later.
pub fn file_system(mounts: &str, dir: &Path) -> Option<String> {
    let _ = (mounts, dir);
    todo!()
}

/// User and system clock ticks of the children waited for, from `/proc/self/stat` (PROOF-396).
pub fn children_ticks(stat: &str) -> Option<(u64, u64)> {
    let _ = stat;
    todo!()
}

/// The revision from `git rev-parse HEAD` and `git status --porcelain -z`: 12 digits, and `+` when a path other than
/// `results`, both seen from the top of the working tree, has a change.
pub fn revision(head: &str, status: &str, results: Option<&str>) -> Option<String> {
    let _ = (head, status, results);
    todo!()
}
