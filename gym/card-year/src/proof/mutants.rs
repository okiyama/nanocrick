// lane: proof-evidence
//! The mutation runner over `gym/card-year/mutants/mutants.txt` (`proof-design.md` §11.2).
//!
//! A mutant is a replacement of source text, applied to a scratch copy of the workspace. Nothing in the
//! package can switch one on, so the normal build holds no mutant and pays nothing for them.

use super::{ProofError, SuiteContext, SuiteReport};
use std::ffi::OsString;
use std::path::{Path, PathBuf};
use std::time::Duration;

/// The list, from the workspace root.
pub const LIST: &str = "gym/card-year/mutants/mutants.txt";

/// A file at the root of the scratch copy that holds the id of the mutant applied, and exists only while one is.
/// The test that looks for every fragment of the list leaves that entry out; it would otherwise fail on every
/// mutant and no mutant could survive.
pub const MARKER: &str = "MUTANT";

/// What the list has to cover, by the word an entry gives in a line `covers`: the operators, the settlement
/// sections of the rules and the checks of `run` (PROOF-378), the harness (PROOF-379), and the two blind
/// spots (PROOF-380, PROOF-381); and the digest.
/// The checks of `run` are its refusals and expected values as well as those made once `start` has returned.
pub const REQUIRED: [&str; 27] = [
    "card.edge",
    "card.network",
    "card.issuer",
    "rules-6.1",
    "rules-6.2",
    "rules-6.3",
    "rules-6.4",
    "run-stream-differs",
    "run-stream-lost",
    "run-images-lost",
    "run-expected-last-epoch",
    "run-expected-egress",
    "run-expected-dead-letters",
    "run-committed-epochs",
    "run-barrier-count",
    "run-record-balance",
    "run-export-cursors",
    "run-epoch-lines-agree",
    "run-no-valid-image",
    "harness-probe-never-kills",
    "harness-parent-skips-resume-check",
    "harness-comparison-always-equal",
    "harness-restart-deletes-savepoint",
    "harness-sweep-plans-no-fault",
    "settlement-with-a-memory",
    "swapped-decline-codes",
    "digest",
];

/// One test, as Cargo is asked for it. Text form: `<package> <target> <name>`.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct NamedTest {
    /// The package.
    pub package: String,
    /// `lib`, or the name of a file of `tests/`.
    pub target: String,
    /// The test's full path in the target.
    pub name: String,
}

/// One entry of the list.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Mutant {
    /// The id, `M-…`.
    pub id: String,
    /// What it covers: one word of [`REQUIRED`]. An entry stands for one thing, so that each has a mutant of its own.
    pub covers: String,
    /// The file, from the workspace root.
    pub file: String,
    /// The test expected to fail.
    pub test: NamedTest,
    /// A test that has to pass on this mutant: the checker's silence over a known blind spot (PROOF-382).
    pub silent: Option<NamedTest>,
    /// The source fragment, which occurs once in the file.
    pub find: String,
    /// Its replacement.
    pub replace: String,
}

/// Reads the list. Lines that start with `#` and blank lines between entries are skipped. An entry is
///
/// ```text
/// mutant M-<name>
/// covers <word>
/// file <path>
/// test <package> <target> <name>
/// silent <package> <target> <name>        optional
/// find
/// |<line of the fragment>
/// replace
/// |<line of the replacement>
/// ```
///
/// A fragment is its lines without the `|`, joined by LF. A `replace` without lines removes the fragment.
/// Exit 65 for a malformed entry, an id given twice, or a replacement equal to its fragment.
pub fn parse(text: &str) -> Result<Vec<Mutant>, ProofError> {
    let _ = text;
    todo!()
}

/// The words of [`REQUIRED`] that no entry covers, and the words entries give that are not among them.
pub fn uncovered(list: &[Mutant]) -> Vec<String> {
    let _ = list;
    todo!()
}

/// Copies the workspace without `.git` and `target`. An earlier copy is removed first with everything it built:
/// a program left in its `target` could hold the last run's mutant.
pub fn copy_workspace(from: &Path, to: &Path) -> Result<(), ProofError> {
    let _ = (from, to);
    todo!()
}

/// How a call of `cargo test` ended.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum TestEnd {
    /// At least one test ran and none failed.
    Passed,
    /// The tests that failed; none when a test had started and its process died.
    Failed(Vec<String>),
    /// The time limit ended it.
    TimedOut,
    /// No test ran: none has that name, it is ignored, or Cargo ended before it started one.
    NothingRan,
}

/// Cargo, over the scratch copy.
pub trait Cargo {
    /// Whether it can be started at all.
    fn available(&mut self) -> bool;
    /// Compiles the tests of both packages; the inner `Err` is the compiler's first error.
    fn compile(&mut self, copy: &Path) -> Result<Result<(), String>, ProofError>;
    /// Runs one test.
    fn named(&mut self, copy: &Path, test: &NamedTest) -> Result<TestEnd, ProofError>;
    /// Runs `cargo test -p nc-gym-card -p nc-gym-card-oracle`.
    fn tier(&mut self, copy: &Path) -> Result<TestEnd, ProofError>;
}

/// Cargo as a process.
#[derive(Clone, Debug)]
pub struct ProcessCargo {
    /// The program.
    pub program: OsString,
    /// Arguments before Cargo's own.
    pub leading: Vec<OsString>,
    /// The time limit of a named test.
    pub named_limit: Duration,
    /// The time limit of the fast tier.
    pub tier_limit: Duration,
}

impl ProcessCargo {
    /// The Cargo of the environment, with the limits of the suite.
    pub fn from_env() -> ProcessCargo {
        todo!()
    }
}

impl Cargo for ProcessCargo {
    fn available(&mut self) -> bool {
        todo!()
    }
    fn compile(&mut self, copy: &Path) -> Result<Result<(), String>, ProofError> {
        let _ = copy;
        todo!()
    }
    fn named(&mut self, copy: &Path, test: &NamedTest) -> Result<TestEnd, ProofError> {
        let _ = (copy, test);
        todo!()
    }
    fn tier(&mut self, copy: &Path) -> Result<TestEnd, ProofError> {
        let _ = copy;
        todo!()
    }
}

/// What became of a mutant (§11.2).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Fate {
    /// The named test failed, or was ended by its time limit.
    Killed {
        /// Ended by the limit.
        hang: bool,
    },
    /// The named test passed and another did not; which ones, none when the limit ended the tier.
    KilledElsewhere(Vec<String>),
    /// Nothing failed.
    Survived,
    /// It could not be tried; the text says why.
    Broken(String),
}

/// The result of the suite before it becomes a report.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MutantRun {
    /// Whether Cargo could be started.
    pub cargo: bool,
    /// Why the unmutated copy failed, if it did. No mutant was applied then.
    pub baseline: Result<(), String>,
    /// Every mutant asked for, in the order of the list.
    pub planned: Vec<String>,
    /// The mutants tried, in the order of the list.
    pub fates: Vec<(String, Fate)>,
    /// For each mutant with a `silent` test: whether it passed, or how it ended.
    pub silent: Vec<(String, Result<(), String>)>,
}

impl MutantRun {
    /// 2 without Cargo; 1 when the unmutated copy failed, a mutant is not killed by its test or was not tried,
    /// or a `silent` test did not pass; else 0. A run over no mutant is no pass.
    pub fn exit_code(&self) -> i32 {
        todo!()
    }
    /// The list to print. `listed` are the ids under *Surviving mutants* of `BREAKS.md` (PROOF-409).
    pub fn render(&self, listed: &[String]) -> String {
        let _ = listed;
        todo!()
    }
}

/// Tries each mutant on the copy, one at a time, and leaves the copy unmutated.
pub fn run_mutants(list: &[Mutant], copy: &Path, cargo: &mut dyn Cargo) -> Result<MutantRun, ProofError> {
    let _ = (list, copy, cargo);
    todo!()
}

/// The suite over the workspace at `workspace`: the list, the copy below `context.scratch`, the mutants, the
/// report.
pub fn mutants_of(workspace: &Path, context: &SuiteContext, cargo: &mut dyn Cargo) -> Result<SuiteReport, ProofError> {
    let _ = (workspace, context, cargo);
    todo!()
}

/// `attack mutants` over the workspace in the current directory (PROOF-370 to PROOF-382, PROOF-515, PROOF-516).
pub fn mutants(context: &SuiteContext) -> Result<SuiteReport, ProofError> {
    let _ = (context, PathBuf::new());
    todo!()
}
