// lane: proof-evidence
//! The two evidence files, `BREAKS.md` and `RESULTS.md` (`proof-design.md` §12.1, §12.2).

use super::{ProofError, SuiteReport};
use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

/// `RESULTS.md`, from the workspace root.
pub const RESULTS: &str = "gym/card-year/RESULTS.md";
/// `BREAKS.md`, from the workspace root.
pub const BREAKS: &str = "gym/card-year/BREAKS.md";

/// The two header lines of the table *Attack runs*, without the last LF.
pub const ATTACK_TABLE: &str = "| Date (UTC) | Revision | Build | Command | Planned | Landed | Evaluated | Passed | Failed |\n|---|---|---|---|---|---|---|---|---|";

/// Appends the row of one suite to *Attack runs*, making the file or the section when it is missing (§12.2;
/// `attack --record`).
pub fn record_attack(results: &Path, report: &SuiteReport) -> Result<(), ProofError> {
    let _ = (results, report);
    todo!()
}

/// One row of *Attack runs*, without an LF. `day` is an epoch day.
pub fn attack_row(day: u32, revision: &str, build: &str, report: &SuiteReport) -> String {
    let _ = (day, revision, build, report);
    todo!()
}

/// Appends a row to the table *Attack runs* of a file.
pub fn append_row(results: &Path, row: &str) -> Result<(), ProofError> {
    let _ = (results, row);
    todo!()
}

/// The first 12 digits of the commit checked out in `dir`, with `+` when the working tree has changed.
/// A change of [`RESULTS`] alone does not count: `--record` makes one with every row it writes.
// FORK: §12.2 says `+` for a changed working tree and names no exception.
pub fn revision(dir: &Path) -> Result<String, ProofError> {
    let _ = dir;
    todo!()
}

/// Rewrites the section *Measurements* and keeps the rest of the file (§12.2; `measure`). `section` is the
/// text below the heading `## Measurements`, which this function writes itself.
pub fn write_measurements(results: &Path, section: &str) -> Result<(), ProofError> {
    let _ = (results, section);
    todo!()
}

/// What *Measurements* says of the machine and the conditions (§12.2; PROOF-398).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Platform {
    /// The kernel release.
    pub kernel: String,
    /// WSL2, or else native Linux.
    pub wsl2: bool,
    /// The CPU.
    pub cpu: String,
    /// The memory.
    pub memory: String,
    /// The file system of the run directory.
    pub file_system: String,
    /// The source revision.
    pub revision: String,
    /// The build profile.
    pub build: String,
    /// The clock.
    pub clock: String,
    /// The lock file.
    pub lock: String,
    /// The load bound.
    pub max_load: String,
    /// The highest load seen.
    pub highest_load: String,
}

/// One table of *Measurements* and the command that produced it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Table {
    /// The command.
    pub command: String,
    /// The table, in Markdown.
    pub markdown: String,
}

/// The text of the section *Measurements*, for [`write_measurements`]. A table without a command is refused.
pub fn measurements(platform: &Platform, tables: &[Table]) -> Result<String, ProofError> {
    let _ = (platform, tables);
    todo!()
}

/// One entry of `BREAKS.md`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Break {
    /// `B-NNN`.
    pub id: String,
    /// The rest of the heading.
    pub title: String,
    /// The fields by name; a field's text may run over several lines.
    pub fields: BTreeMap<String, String>,
}

/// The entries of `BREAKS.md`, in file order.
pub fn breaks(text: &str) -> Vec<Break> {
    let _ = text;
    todo!()
}

/// What is wrong with the form of the entries, each line naming its entry; nothing when all is well (§12.1).
/// `tests` are the names of the tests of the workspace. A class or a status may be followed by a remark in
/// parentheses.
pub fn check_breaks(text: &str, tests: &BTreeSet<String>) -> Vec<String> {
    let _ = (text, tests);
    todo!()
}

/// What the engine does wrong on its own (§10), each with the attack that shows it: the word an entry of
/// `BREAKS.md` has in its field *Reproduce* or *Guard* (PROOF-407).
pub const ENGINE_BREAKS: [(&str, &str); 9] = [
    ("a wrong stream accepted on restore", "N1"),
    ("altered committed sinks", "N2"),
    ("a CHECKPOINT with a forged epoch", "N3"),
    ("both images deleted", "N4"),
    ("a cleared CRC flag", "N9"),
    ("an END_OF_STREAM in the middle", "N10"),
    ("two processes on one directory", "N11"),
    ("an untagged image resumed", "N12"),
    ("a sink's name lost in the lost-write model", "power"),
];

/// The breaks of [`ENGINE_BREAKS`] without an entry of the class `engine`, by their first word group; and the
/// entry for altered sinks when its status is not `open` (PROOF-407, PROOF-408).
pub fn missing_breaks(text: &str) -> Vec<String> {
    let _ = text;
    todo!()
}

/// The names of all functions marked `#[test]` below `root`, `target` not entered.
pub fn workspace_tests(root: &Path) -> Result<BTreeSet<String>, ProofError> {
    let _ = root;
    todo!()
}

/// The ids listed under *Surviving mutants* (§11.2, §12.1): the first word of each list item.
pub fn surviving_mutants(breaks: &Path) -> Result<Vec<String>, ProofError> {
    let _ = breaks;
    todo!()
}
