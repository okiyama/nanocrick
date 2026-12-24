// lane: proof-evidence
//! The mutation runner over `gym/card-year/mutants/mutants.txt` (`proof-design.md` §11.2).
//!
//! A mutant is a replacement of source text, applied to a scratch copy of the workspace. Nothing in the
//! package can switch one on, so the normal build holds no mutant and pays nothing for them.

use super::external::remove_directory;
use super::{evidence, ProofError, Suite, SuiteContext, SuiteReport};
use nc_conformance::cell::{one_line, run_limited};
use std::collections::BTreeSet;
use std::ffi::OsString;
use std::io::ErrorKind;
use std::path::{Component, Path};
use std::process::{Command, Stdio};
use std::time::Duration;

/// The list, from the workspace root.
pub const LIST: &str = "gym/card-year/mutants/mutants.txt";

/// A file at the root of the scratch copy that holds the id of the mutant applied, and exists only while one is.
/// The test that looks for every fragment of the list leaves that entry out; it would otherwise fail on every
/// mutant and no mutant could survive.
pub const MARKER: &str = "MUTANT";

/// What the list has to cover, by the word an entry gives in a line `covers`: the operators, the
/// sections of the rules on payments and settlement and the checks of `run` (PROOF-378), the harness (PROOF-379),
/// and the two blind spots (PROOF-380, PROOF-381); and the digest.
/// The checks of `run` are its refusals and expected values as well as those made once `start` has returned.
pub const REQUIRED: [&str; 30] = [
    "card.edge",
    "card.network",
    "card.issuer",
    "rules-5.6",
    "rules-6.1",
    "rules-6.2",
    "rules-6.3",
    "rules-6.4",
    "rules-6.5",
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
    "storage-syncs-ignored",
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
// @spec NC-GYM-CARD-PROOF-376
pub fn parse(text: &str) -> Result<Vec<Mutant>, ProofError> {
    let mut list: Vec<Mutant> = Vec::new();
    let mut lines = text.lines().zip(1u32..).filter(|(line, _)| !line.starts_with('#') && !line.trim().is_empty()).peekable();
    while let Some((line, at)) = lines.next() {
        let wrong = |what: &str| ProofError::new(65, format!("{LIST}: the entry at line {at}: {what}"));
        let id = line.strip_prefix("mutant M-").filter(|id| is_word(id)).ok_or_else(|| wrong("it does not begin with `mutant M-<name>`"))?;
        let mut field = |name: &str| lines.next_if(|(l, _)| l.split(' ').next() == Some(name)).map(|(l, _)| l[name.len()..].trim().to_owned());
        let covers = field("covers").filter(|word| is_word(word)).ok_or_else(|| wrong("no line `covers <word>`"))?;
        let file = field("file").filter(|f| is_inside(f)).ok_or_else(|| wrong("no line `file <path>` with a path inside the workspace"))?;
        let test = field("test").as_deref().and_then(named_test).ok_or_else(|| wrong("no line `test <package> <target> <name>`"))?;
        let silent = match field("silent") {
            Some(text) => Some(named_test(&text).ok_or_else(|| wrong("`silent` is not followed by <package> <target> <name>"))?),
            None => None,
        };
        let mut fragment = |name: &str| {
            lines.next_if(|(l, _)| *l == name)?;
            let mut found = Vec::new();
            while let Some((l, _)) = lines.next_if(|(l, _)| l.starts_with('|')) {
                found.push(&l[1..]);
            }
            Some(found.join("\n"))
        };
        let find = fragment("find").filter(|f| !f.is_empty()).ok_or_else(|| wrong("no `find` with a fragment"))?;
        let replace = fragment("replace").ok_or_else(|| wrong("no `replace`"))?;
        if find == replace {
            return Err(wrong("the replacement is the fragment itself"));
        }
        let id = format!("M-{id}");
        if list.iter().any(|m| m.id == id) {
            return Err(wrong("its id is given twice"));
        }
        list.push(Mutant { id, covers, file, test, silent, find, replace });
    }
    Ok(list)
}

fn is_word(text: &str) -> bool {
    !text.is_empty() && !text.contains(char::is_whitespace)
}

/// Whether a path stays below the directory it is joined to.
fn is_inside(path: &str) -> bool {
    !path.is_empty() && Path::new(path).components().all(|c| matches!(c, Component::Normal(_)))
}

fn named_test(text: &str) -> Option<NamedTest> {
    let mut words = text.split_whitespace().map(str::to_owned);
    let test = NamedTest { package: words.next()?, target: words.next()?, name: words.next()? };
    words.next().is_none().then_some(test)
}

/// The words of [`REQUIRED`] that no entry covers, and the words entries give that are not among them.
// @spec NC-GYM-CARD-PROOF-378, NC-GYM-CARD-PROOF-379, NC-GYM-CARD-PROOF-380, NC-GYM-CARD-PROOF-381
pub fn uncovered(list: &[Mutant]) -> Vec<String> {
    let missing = REQUIRED.iter().filter(|w| !list.iter().any(|m| m.covers == **w)).map(|w| w.to_string());
    let unknown = list.iter().filter(|m| !REQUIRED.contains(&m.covers.as_str())).map(|m| m.covers.clone());
    missing.chain(unknown).collect()
}

fn io_error(path: &Path, e: &std::io::Error) -> ProofError {
    ProofError::new(74, format!("{}: {e}", path.display()))
}

/// Copies the workspace without `.git` and `target`. An earlier copy is removed first with everything it built:
/// a program left in its `target` could hold the last run's mutant.
// @spec NC-GYM-CARD-PROOF-370
pub fn copy_workspace(from: &Path, to: &Path) -> Result<(), ProofError> {
    fn copy(from: &Path, to: &Path) -> Result<(), ProofError> {
        std::fs::create_dir_all(to).map_err(|e| io_error(to, &e))?;
        for entry in std::fs::read_dir(from).map_err(|e| io_error(from, &e))? {
            let entry = entry.map_err(|e| io_error(from, &e))?;
            let (path, name) = (entry.path(), entry.file_name());
            if name == ".git" || name == "target" {
                continue;
            }
            if path.is_dir() {
                copy(&path, &to.join(name))?;
            } else {
                std::fs::copy(&path, to.join(name)).map_err(|e| io_error(&path, &e))?;
            }
        }
        Ok(())
    }
    remove_directory(to)?;
    copy(from, to)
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

/// The packages of the fast tier.
const TIER: [&str; 5] = ["test", "-p", "nc-gym-card", "-p", "nc-gym-card-oracle"];

impl ProcessCargo {
    /// The Cargo of the environment, with the limits of the suite.
    pub fn from_env() -> ProcessCargo {
        ProcessCargo {
            program: std::env::var_os("CARGO").unwrap_or_else(|| "cargo".into()),
            leading: Vec::new(),
            named_limit: Duration::from_secs(600),
            tier_limit: Duration::from_secs(1_800),
        }
    }
    /// Cargo in the copy, building into the copy's own `target`: in a directory shared with the workspace, a
    /// mutant's program could stay behind in the user's build.
    fn command(&self, copy: &Path, args: &[&str]) -> Result<Command, ProofError> {
        let target = copy.canonicalize().map_err(|e| io_error(copy, &e))?.join("target");
        let mut command = Command::new(&self.program);
        command.args(&self.leading).args(args).current_dir(copy).env("CARGO_TARGET_DIR", target);
        Ok(command)
    }
    /// Runs tests under a limit. `None` when the limit ended them, else the exit status and the output.
    fn run(&self, copy: &Path, args: &[&str], limit: Duration) -> Result<Option<(bool, String, String)>, ProofError> {
        match run_limited(&mut self.command(copy, args)?, Some(limit)) {
            Ok(end) => Ok(Some((end.status.success(), String::from_utf8_lossy(&end.stdout).into_owned(), end.stderr))),
            Err(why) if why.starts_with("timeout") => Ok(None),
            Err(why) => Err(ProofError::new(74, why)),
        }
    }
}

/// Reads the output of `cargo test`. `named` is whether one test was asked for by name.
// @spec NC-GYM-CARD-PROOF-372, NC-GYM-CARD-PROOF-374
fn test_end(success: bool, stdout: &str, named: bool) -> TestEnd {
    let count = |line: &str, after: &str| -> u64 { line.split(after).next().and_then(|l| l.split_whitespace().last()).and_then(|n| n.parse().ok()).unwrap_or(0) };
    let results: Vec<&str> = stdout.lines().filter(|l| l.starts_with("test result:")).collect();
    if success {
        let passed: u64 = results.iter().map(|l| count(l, " passed")).sum();
        return if passed > 0 { TestEnd::Passed } else { TestEnd::NothingRan };
    }
    let failed: BTreeSet<&str> = stdout.lines().filter_map(|l| l.strip_prefix("test ")?.strip_suffix(" ... FAILED")).map(|n| n.split(" - ").next().unwrap_or(n)).collect();
    // A test had begun and gave no result, so its process died; or the harness counts a failure.
    let begun = stdout.lines().any(|l| l.strip_prefix("running ").is_some_and(|n| !n.starts_with("0 ")));
    let died = begun && results.is_empty();
    let counted = results.iter().any(|l| count(l, " failed") > 0);
    if named && failed.is_empty() && !died && !counted {
        return TestEnd::NothingRan;
    }
    TestEnd::Failed(failed.into_iter().map(str::to_owned).collect())
}

impl Cargo for ProcessCargo {
    // @spec NC-GYM-CARD-PROOF-377
    fn available(&mut self) -> bool {
        Command::new(&self.program).args(&self.leading).arg("--version").stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null()).status().is_ok()
    }
    fn compile(&mut self, copy: &Path) -> Result<Result<(), String>, ProofError> {
        let end = self.run(copy, &[&TIER[..], &["--no-run"]].concat(), self.tier_limit)?;
        Ok(match end {
            None => Err("the build ran into its time limit".into()),
            Some((true, _, _)) => Ok(()),
            Some((false, _, stderr)) => Err(stderr.lines().find(|l| l.starts_with("error")).map_or_else(|| one_line(&stderr), str::to_owned)),
        })
    }
    fn named(&mut self, copy: &Path, test: &NamedTest) -> Result<TestEnd, ProofError> {
        let target: &[&str] = if test.target == "lib" { &["--lib"] } else { &["--test", &test.target] };
        let args = [&["test", "-p", &test.package], target, &["--", "--exact", &test.name]].concat();
        Ok(self.run(copy, &args, self.named_limit)?.map_or(TestEnd::TimedOut, |(success, stdout, _)| test_end(success, &stdout, true)))
    }
    // @spec NC-GYM-CARD-PROOF-374
    fn tier(&mut self, copy: &Path) -> Result<TestEnd, ProofError> {
        let end = self.run(copy, &[&TIER[..], &["--no-fail-fast"]].concat(), self.tier_limit)?;
        Ok(end.map_or(TestEnd::TimedOut, |(success, stdout, _)| test_end(success, &stdout, false)))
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
    // @spec NC-GYM-CARD-PROOF-371, NC-GYM-CARD-PROOF-375, NC-GYM-CARD-PROOF-376, NC-GYM-CARD-PROOF-377, NC-GYM-CARD-PROOF-382, NC-GYM-CARD-PROOF-515
    pub fn exit_code(&self) -> i32 {
        if !self.cargo {
            return 2;
        }
        let tried = !self.planned.is_empty() && self.planned.iter().eq(self.fates.iter().map(|(id, _)| id));
        let killed = self.fates.iter().all(|(_, fate)| matches!(fate, Fate::Killed { .. }));
        let silent = self.silent.iter().all(|(_, end)| end.is_ok());
        i32::from(!(self.baseline.is_ok() && tried && killed && silent))
    }
    /// The list to print. `listed` are the ids under *Surviving mutants* of `BREAKS.md` (PROOF-409).
    // @spec NC-GYM-CARD-PROOF-372, NC-GYM-CARD-PROOF-373, NC-GYM-CARD-PROOF-375, NC-GYM-CARD-PROOF-376, NC-GYM-CARD-PROOF-409, NC-GYM-CARD-PROOF-515
    pub fn render(&self, listed: &[String]) -> String {
        let mut lines = Vec::new();
        if !self.cargo {
            lines.push("cargo cannot be started, so no mutant was tried".to_owned());
        }
        if let Err(why) = &self.baseline {
            lines.push(format!("the unmutated copy does not pass, so no mutant was tried: {why}"));
        }
        for (id, fate) in &self.fates {
            lines.push(match fate {
                Fate::Killed { hang: false } => format!("{id} killed"),
                Fate::Killed { hang: true } => format!("{id} killed by a hang: its test ran into the time limit"),
                Fate::KilledElsewhere(tests) if tests.is_empty() => format!("{id} killed elsewhere: another test failed or ran into the time limit"),
                Fate::KilledElsewhere(tests) => format!("{id} killed elsewhere, by {}; its entry names the wrong test", tests.join(", ")),
                Fate::Survived => format!("{id} survived: no test fails on it"),
                Fate::Broken(why) => format!("{id} broken: {why}"),
            });
            if *fate == Fate::Survived && !listed.contains(id) {
                lines.push(format!("{id} is not listed under Surviving mutants in BREAKS.md"));
            }
        }
        lines.extend(self.silent.iter().map(|(id, end)| match end {
            Ok(()) => format!("{id} silence over the blind spot shown"),
            Err(why) => format!("{id} silence over the blind spot not shown: {why}"),
        }));
        lines.join("\n") + "\n"
    }
}

/// What the end of a test that has to pass says; `None` when it passed.
fn not_passed(what: &str, end: &TestEnd) -> Option<String> {
    match end {
        TestEnd::Passed => None,
        TestEnd::Failed(tests) if tests.is_empty() => Some(format!("{what} failed")),
        TestEnd::Failed(tests) => Some(format!("{what} failed: {}", tests.join(", "))),
        TestEnd::TimedOut => Some(format!("{what} ran into the time limit")),
        TestEnd::NothingRan => Some(format!("{what}: no test ran")),
    }
}

/// Whether the unmutated copy compiles, passes the fast tier, and passes each named test under the limit it will
/// have with its mutant. A named test that does not run is left to its entry.
// @spec NC-GYM-CARD-PROOF-371
fn baseline(list: &[Mutant], copy: &Path, cargo: &mut dyn Cargo) -> Result<Result<(), String>, ProofError> {
    if let Err(why) = cargo.compile(copy)? {
        return Ok(Err(format!("it does not compile: {why}")));
    }
    if let Some(why) = not_passed("the fast tier", &cargo.tier(copy)?) {
        return Ok(Err(why));
    }
    let tests: BTreeSet<&NamedTest> = list.iter().flat_map(|m| [Some(&m.test), m.silent.as_ref()]).flatten().collect();
    for test in tests {
        let end = cargo.named(copy, test)?;
        if end == TestEnd::NothingRan {
            continue;
        }
        if let Some(why) = not_passed(&test.name, &end) {
            return Ok(Err(why));
        }
    }
    Ok(Ok(()))
}

/// Judges the mutant that is applied to the copy.
// @spec NC-GYM-CARD-PROOF-372, NC-GYM-CARD-PROOF-373, NC-GYM-CARD-PROOF-374, NC-GYM-CARD-PROOF-515
fn judge(m: &Mutant, copy: &Path, cargo: &mut dyn Cargo) -> Result<Fate, ProofError> {
    if let Err(why) = cargo.compile(copy)? {
        return Ok(Fate::Broken(format!("the copy does not compile: {why}")));
    }
    let own = |tests: &[String]| tests.is_empty() || tests.contains(&m.test.name);
    Ok(match cargo.named(copy, &m.test)? {
        TestEnd::Failed(tests) if own(&tests) => Fate::Killed { hang: false },
        TestEnd::Failed(tests) => Fate::Broken(format!("asked for {}, and {} failed", m.test.name, tests.join(", "))),
        TestEnd::TimedOut => Fate::Killed { hang: true },
        TestEnd::NothingRan => Fate::Broken(format!("its test {} did not run", m.test.name)),
        TestEnd::Passed => match cargo.tier(copy)? {
            TestEnd::Failed(tests) => Fate::KilledElsewhere(tests),
            TestEnd::TimedOut => Fate::KilledElsewhere(Vec::new()),
            TestEnd::Passed => Fate::Survived,
            TestEnd::NothingRan => Fate::Broken("the fast tier ran no test".into()),
        },
    })
}

/// Makes Cargo build the packages of the tier again, whatever the times of their files say. Cargo builds what is
/// newer than its last build, and where the clock of a machine steps back, as that of a virtual machine does, a
/// source just written is older than that: the last mutant's program would answer for this one.
// @spec NC-GYM-CARD-PROOF-372
fn forget_builds(copy: &Path) -> Result<(), ProofError> {
    let entries = |dir: &Path| match std::fs::read_dir(dir) {
        Ok(entries) => entries.map(|e| e.map(|e| e.path())).collect::<Result<Vec<_>, _>>().map_err(|e| io_error(dir, &e)),
        Err(e) if matches!(e.kind(), ErrorKind::NotFound | ErrorKind::NotADirectory) => Ok(Vec::new()),
        Err(e) => Err(io_error(dir, &e)),
    };
    for profile in entries(&copy.join("target"))? {
        for build in entries(&profile.join(".fingerprint"))? {
            if build.file_name().is_some_and(|name| name.to_string_lossy().starts_with("nc-gym-card-")) {
                remove_directory(&build)?;
            }
        }
    }
    Ok(())
}

/// What trying a mutant gave: its fate, and how its `silent` test ended if it has one.
type Trial = (Fate, Option<Result<(), String>>);

/// Applies a mutant, judges it and puts the source back, also when judging ended with an error.
fn try_mutant(m: &Mutant, copy: &Path, cargo: &mut dyn Cargo) -> Result<Trial, ProofError> {
    let broken = |why: String| Ok((Fate::Broken(why), m.silent.as_ref().map(|_| Err("the mutant was not applied".to_owned()))));
    let (path, marker) = (copy.join(&m.file), copy.join(MARKER));
    let source = match std::fs::read_to_string(&path) {
        Ok(source) => source,
        Err(e) => return broken(format!("{}: {e}", m.file)),
    };
    let found = source.matches(&m.find).count();
    if found != 1 {
        return broken(format!("its fragment occurs {found} times in {}", m.file));
    }
    let write = |path: &Path, text: &str| std::fs::write(path, text).map_err(|e| io_error(path, &e));
    write(&marker, &m.id)?;
    write(&path, &source.replacen(&m.find, &m.replace, 1))?;
    forget_builds(copy)?;
    let judged = judge(m, copy, cargo).and_then(|fate| {
        let silent = match &m.silent {
            Some(test) => Some(not_passed(&test.name, &cargo.named(copy, test)?).map_or(Ok(()), Err)),
            None => None,
        };
        Ok((fate, silent))
    });
    write(&path, &source)?;
    forget_builds(copy)?;
    std::fs::remove_file(&marker).map_err(|e| io_error(&marker, &e))?;
    judged
}

/// Tries each mutant on the copy, one at a time, and leaves the copy unmutated.
// @spec NC-GYM-CARD-PROOF-370, NC-GYM-CARD-PROOF-371, NC-GYM-CARD-PROOF-516
pub fn run_mutants(list: &[Mutant], copy: &Path, cargo: &mut dyn Cargo) -> Result<MutantRun, ProofError> {
    let mut run = MutantRun { cargo: cargo.available(), baseline: Ok(()), planned: list.iter().map(|m| m.id.clone()).collect(), fates: vec![], silent: vec![] };
    if !run.cargo {
        return Ok(run);
    }
    run.baseline = baseline(list, copy, cargo)?;
    if run.baseline.is_err() {
        return Ok(run);
    }
    for m in list {
        let (fate, silent) = try_mutant(m, copy, cargo)?;
        run.fates.push((m.id.clone(), fate));
        run.silent.extend(silent.map(|end| (m.id.clone(), end)));
    }
    Ok(run)
}

/// The assertion over the unmutated copy; its floor is 1.
const UNMUTATED: &str = "the unmutated copy passes";
/// The assertion over each mutant; its floor is their number.
const KILLED: &str = "the mutant is killed by the test it names";
/// The assertion over each mutant with a `silent` test; its floor is their number.
const SILENT: &str = "the checker stays silent over a known blind spot";

/// The suite over the workspace at `workspace`: the list, the copy below `context.scratch`, the mutants, the
/// report. The copy is removed unless a mutant survived.
// @spec NC-GYM-CARD-PROOF-370, NC-GYM-CARD-PROOF-377, NC-GYM-CARD-PROOF-382, NC-GYM-CARD-PROOF-409, NC-GYM-CARD-PROOF-524
pub fn mutants_of(workspace: &Path, context: &SuiteContext, cargo: &mut dyn Cargo) -> Result<SuiteReport, ProofError> {
    let path = workspace.join(LIST);
    let mut list = parse(&std::fs::read_to_string(&path).map_err(|e| ProofError::new(66, format!("{}: {e}", path.display())))?)?;
    if let Some(id) = &context.case {
        list.retain(|m| m.id == *id);
        if list.is_empty() {
            return Err(ProofError::usage(format!("the suite mutants has no case {id}")));
        }
    }
    let mut report = SuiteReport::new(Suite::Mutants, context.scale);
    report.single_case = context.case.is_some();
    if !cargo.available() {
        report.unavailable = Some("cargo cannot be started".into());
        return Ok(report);
    }
    let listed = evidence::surviving_mutants(&workspace.join(evidence::BREAKS))?;
    let copy = context.scratch.join("copy");
    copy_workspace(workspace, &copy)?;
    let run = run_mutants(&list, &copy, cargo)?;

    report.notes.extend(run.render(&listed).lines().map(str::to_owned));
    let unmutated = run.baseline.as_ref().err();
    report.assert(UNMUTATED, unmutated.is_none(), || format!("the unmutated copy fails: {}", unmutated.map_or("", String::as_str)));
    report.floor(UNMUTATED, 1);
    for (id, fate) in &run.fates {
        let silent = run.silent.iter().find(|(of, _)| of == id).map(|(_, end)| end);
        let killed = matches!(fate, Fate::Killed { .. });
        let again = format!("again: card-year attack mutants --scale {} --case {id}", context.scale.name());
        report.assert(KILLED, killed, || format!("case {id}: {fate:?}; {again}"));
        if let Some(end) = silent {
            report.assert(SILENT, end.is_ok(), || format!("case {id}: {end:?}; {again}"));
        }
        *(if killed && silent.is_none_or(Result::is_ok) { &mut report.cases_passed } else { &mut report.cases_failed }) += 1;
    }
    if unmutated.is_none() {
        report.floor(KILLED, list.len() as u64);
        let silent = list.iter().filter(|m| m.silent.is_some()).count() as u64;
        if silent > 0 {
            report.floor(SILENT, silent);
        }
    }
    if !run.fates.iter().any(|(_, fate)| *fate == Fate::Survived) {
        remove_directory(&copy)?;
    }
    Ok(report)
}

/// `attack mutants` over the workspace in the current directory (PROOF-370 to PROOF-382, PROOF-515, PROOF-516).
// @spec NC-GYM-CARD-PROOF-370
pub fn mutants(context: &SuiteContext) -> Result<SuiteReport, ProofError> {
    mutants_of(Path::new("."), context, &mut ProcessCargo::from_env())
}
