// lane: proof-evidence
//! The two evidence files, `BREAKS.md` and `RESULTS.md` (`proof-design.md` §12.1, §12.2).

use super::{ProofError, Scale, Suite, SuiteReport};
use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

/// `RESULTS.md`, from the workspace root.
pub const RESULTS: &str = "gym/card-year/RESULTS.md";
/// `BREAKS.md`, from the workspace root.
pub const BREAKS: &str = "gym/card-year/BREAKS.md";

/// The two header lines of the table *Attack runs*, without the last LF.
pub const ATTACK_TABLE: &str = "| Date (UTC) | Revision | Build | Command | Planned | Landed | Evaluated | Passed | Failed | Result |\n|---|---|---|---|---|---|---|---|---|---|";

/// Appends the row of one suite to *Attack runs*, making the file or the section when it is missing (§12.2;
/// `attack --record`).
pub fn record_attack(results: &Path, report: &SuiteReport) -> Result<(), ProofError> {
    let _ = (results, report);
    todo!()
}

/// What a row says of a suite.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Row {
    /// The suite.
    pub suite: Suite,
    /// Its scale.
    pub scale: Scale,
    /// Faults planned and landed, summed over their kinds; `None` for a suite that plans none (PROOF-523).
    pub faults: Option<(u64, u64)>,
    /// Evaluations, summed over the assertions (PROOF-522).
    pub evaluated: u64,
    /// Cases that passed.
    pub passed: u64,
    /// Cases that failed.
    pub failed: u64,
    /// The suite's own verdict: why it did not pass, in a few words, or `None` when it did.
    pub reason: Option<String>,
}

impl Row {
    /// The row of a report.
    pub fn of(report: &SuiteReport) -> Row {
        let _ = report;
        todo!()
    }
    /// The line of the table, without an LF. `day` is an epoch day.
    pub fn line(&self, day: u32, revision: &str, build: &str) -> String {
        let _ = (day, revision, build);
        todo!()
    }
}

/// Appends a row to the table *Attack runs* of a file.
pub fn append_row(results: &Path, row: &str) -> Result<(), ProofError> {
    let _ = (results, row);
    todo!()
}

/// The first 12 digits of the commit checked out in the repository at `dir`, with `+` when its working tree has
/// a change in any path but `results`, the file being written, relative to `dir`. Without that exception the
/// second row of one `attack --record` would call the tree changed because of the first.
pub fn revision(dir: &Path, results: &Path) -> Result<String, ProofError> {
    let _ = (dir, results);
    todo!()
}

/// Rewrites the section *Measurements* and keeps the rest of the file (§12.2; `measure`). `section` is the
/// text below the heading `## Measurements`, which this function writes itself.
pub fn write_measurements(results: &Path, section: &str) -> Result<(), ProofError> {
    let _ = (results, section);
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

/// What the engine does wrong on its own (§10), each with the attack that shows it, as the text of its entry in
/// `BREAKS.md` names it (PROOF-407).
pub const ENGINE_BREAKS: [(&str, &str); 9] = [
    ("a wrong stream accepted on restore", "engine attack N1"),
    ("altered committed sinks", "engine attack N2"),
    ("a CHECKPOINT with a forged epoch", "engine attack N3"),
    ("both images deleted", "engine attack N4"),
    ("a cleared CRC flag", "engine attack N9"),
    ("an END_OF_STREAM in the middle", "engine attack N10"),
    ("two processes on one directory", "engine attack N11"),
    ("an untagged image resumed", "engine attack N12"),
    ("a sink's name lost in the lost-write model", "card-year attack power"),
];

/// The breaks of [`ENGINE_BREAKS`] without an entry of the class `engine`, by their first word group; and the
/// entry for altered sinks when its status is not `open` (PROOF-407, PROOF-408).
pub fn missing_breaks(text: &str) -> Vec<String> {
    let _ = text;
    todo!()
}

/// What is wrong with the headings: an entry whose heading is not `## B-NNN <title>`, a number left out or given
/// twice. Entries are never deleted, so the ids run from B-001 without a gap (§12.1).
pub fn check_ids(text: &str) -> Vec<String> {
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
