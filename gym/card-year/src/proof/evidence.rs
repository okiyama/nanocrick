// lane: proof-evidence
//! The two evidence files, `BREAKS.md` and `RESULTS.md` (`proof-design.md` §12.1, §12.2).

use super::rundir::{process::Waiting, CommandLock};
use super::{measure, ProofError, Scale, Suite, SuiteReport};
use crate::wire::format_date;
use nc_conformance::cell::one_line;
use std::collections::{BTreeMap, BTreeSet};
use std::fs::File;
use std::io::{ErrorKind, Write};
use std::ops::Range;
use std::path::Path;
use std::process::Command;

/// `RESULTS.md`, from the workspace root.
pub const RESULTS: &str = "gym/card-year/RESULTS.md";
/// `BREAKS.md`, from the workspace root.
pub const BREAKS: &str = "gym/card-year/BREAKS.md";

/// The two header lines of the table *Attack runs*, without the last LF.
pub const ATTACK_TABLE: &str = "| Date (UTC) | Revision | Build | Command | Planned | Landed | Evaluated | Passed | Failed | Result |\n|---|---|---|---|---|---|---|---|---|---|";

/// Appends the row of one suite to *Attack runs*, making the file or the section when it is missing (§12.2;
/// `attack --record`). The working tree is that of the current directory, to which `results` is relative.
// @spec NC-GYM-CARD-PROOF-401, NC-GYM-CARD-PROOF-521
pub fn record_attack(results: &Path, report: &SuiteReport) -> Result<(), ProofError> {
    let build = if cfg!(debug_assertions) { "debug" } else { "release" };
    // Before the revision: the temporary file of another writer would make the working tree look changed.
    let _lock = lock_results(results)?;
    append_row_locked(results, &Row::of(report).line(measure::today(), &revision(Path::new("."), results)?, build))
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

/// The most characters of a reason in a row.
const REASON_CHARS: usize = 100;

impl Row {
    /// The row of a report.
    // @spec NC-GYM-CARD-PROOF-522, NC-GYM-CARD-PROOF-523
    pub fn of(report: &SuiteReport) -> Row {
        let faults = report.faults.values().fold((0, 0), |(planned, landed), f| (planned + f.planned, landed + f.landed));
        Row {
            suite: report.suite,
            scale: report.scale,
            faults: (!report.faults.is_empty()).then_some(faults),
            evaluated: report.assertions.values().map(|a| a.evaluated).sum(),
            passed: report.cases_passed,
            failed: report.cases_failed,
            reason: (!report.passed()).then(|| reason(report).chars().take(REASON_CHARS).collect()),
        }
    }
    /// The line of the table, without an LF. `day` is an epoch day.
    // @spec NC-GYM-CARD-PROOF-401, NC-GYM-CARD-PROOF-523
    pub fn line(&self, day: u32, revision: &str, build: &str) -> String {
        let (planned, landed) = self.faults.map_or(("-".into(), "-".into()), |(p, l)| (p.to_string(), l.to_string()));
        let result = self.reason.as_ref().map_or("pass".to_owned(), |why| format!("FAIL: {}", one_line(why).replace('|', "\\|")));
        format!(
            "| {} | {revision} | {build} | `card-year attack {} --scale {}` | {planned} | {landed} | {} | {} | {} | {result} |",
            format_date(day),
            self.suite.name(),
            self.scale.name(),
            self.evaluated,
            self.passed,
            self.failed
        )
    }
}

/// Why a report that did not pass did not, the most telling reason first.
fn reason(report: &SuiteReport) -> String {
    if let Some(why) = &report.unavailable {
        return format!("could not run: {why}");
    }
    if report.cases_failed > 0 {
        return format!("{} cases failed", report.cases_failed);
    }
    if let Some(failure) = report.failures.first() {
        return failure.clone();
    }
    if let Some((kind, f)) = report.faults.iter().find(|(_, f)| f.landed != f.planned) {
        return format!("{} of {} planned faults landed: {kind}", f.landed, f.planned);
    }
    if report.cases_passed == 0 {
        return "no case ran".into();
    }
    match report.assertions.iter().find(|(_, a)| a.evaluated < a.floor) {
        Some((name, a)) => format!("evaluated {} times, floor {}: {name}", a.evaluated, a.floor),
        None => "an assertion stayed below its floor in the table".into(),
    }
}

/// The heading of the measurements.
const MEASUREMENTS: &str = "## Measurements";
/// The heading of the measurements over the year.
const YEAR_MEASUREMENTS: &str = "## Measurements, year";
/// The heading of the attack runs.
const ATTACK_RUNS: &str = "## Attack runs";

fn io_error(path: &Path, e: &std::io::Error) -> ProofError {
    ProofError::new(74, format!("{}: {e}", path.display()))
}

fn read_text(path: &Path) -> Result<String, ProofError> {
    std::fs::read_to_string(path).map_err(|e| io_error(path, &e))
}

/// The text of a results file, or the title of a new one.
fn read_results(path: &Path) -> Result<String, ProofError> {
    match std::fs::read_to_string(path) {
        Ok(text) => Ok(text),
        Err(e) if e.kind() == ErrorKind::NotFound => Ok("# Results\n".into()),
        Err(e) => Err(io_error(path, &e)),
    }
}

/// Locks the directory of a results file against other writers and waits for one that holds it. The file itself is
/// replaced by a rename, so a lock on it would be on the old one (§12.2).
// @spec NC-GYM-CARD-PROOF-972, NC-GYM-CARD-PROOF-973, NC-GYM-CARD-PROOF-974
fn lock_results(results: &Path) -> Result<CommandLock, ProofError> {
    let dir = results.parent().filter(|dir| !dir.as_os_str().is_empty()).unwrap_or(Path::new("."));
    let file = File::open(dir).map_err(|e| io_error(results, &e))?;
    let mut waiting = Waiting::of_command()?;
    match waiting.lock(&file).map_err(|e| io_error(dir, &e))? {
        true => Ok(CommandLock { file }),
        false => Err(waiting.refusal(dir, dir)),
    }
}

/// Puts a new text in the place of a file in one step: written beside it, synced and renamed.
fn replace_file(path: &Path, text: &str) -> Result<(), ProofError> {
    let new = path.with_extension("md.new");
    let written = File::create(&new).and_then(|mut f| f.write_all(text.as_bytes()).and_then(|()| f.sync_all()));
    written.and_then(|()| std::fs::rename(&new, path)).map_err(|e| {
        let _ = std::fs::remove_file(&new);
        io_error(path, &e)
    })
}

/// Each line of a Markdown text with its byte range, LF included, and whether it is inside a code fence or
/// opens or closes one.
fn lines_of(text: &str) -> impl Iterator<Item = (Range<usize>, &str, bool)> {
    let (mut at, mut fence) = (0, None);
    text.split_inclusive('\n').map(move |line| {
        let range = at..at + line.len();
        at = range.end;
        let mark = ["```", "~~~"].into_iter().find(|m| line.trim_start().starts_with(m));
        let code = fence.is_some() || mark.is_some();
        match (fence, mark) {
            (None, Some(_)) => fence = mark,
            (Some(open), Some(m)) if open == m => fence = None,
            _ => {}
        }
        (range, line, code)
    })
}

/// The bytes of a section: from its heading to the next heading of its level or above, or to the end.
fn section(text: &str, heading: &str) -> Option<Range<usize>> {
    let mut lines = lines_of(text).filter(|(_, _, code)| !code);
    let start = lines.find(|(_, line, _)| line.trim_end() == heading)?.0.start;
    let end = lines.find(|(_, line, _)| line.starts_with("## ") || line.starts_with("# ")).map_or(text.len(), |(range, _, _)| range.start);
    Some(start..end)
}

/// What to put between `text` and a new block so that a blank line parts them.
fn gap(text: &str) -> &'static str {
    match text {
        t if t.is_empty() || t.ends_with("\n\n") => "",
        t if t.ends_with('\n') => "\n",
        _ => "\n\n",
    }
}

/// Appends a row to the table *Attack runs* of a file.
// @spec NC-GYM-CARD-PROOF-401, NC-GYM-CARD-PROOF-521
pub fn append_row(results: &Path, row: &str) -> Result<(), ProofError> {
    let _lock = lock_results(results)?;
    append_row_locked(results, row)
}

/// [`append_row`] for a caller that holds the lock.
fn append_row_locked(results: &Path, row: &str) -> Result<(), ProofError> {
    let text = read_results(results)?;
    let table = format!("{ATTACK_TABLE}\n{row}\n");
    let Some(at) = section(&text, ATTACK_RUNS) else {
        return replace_file(results, &format!("{text}{}{ATTACK_RUNS}\n\n{table}", gap(&text)));
    };
    let body = &text[at.clone()];
    let header = ATTACK_TABLE.lines().next();
    let mut lines = lines_of(body).filter(|(_, _, code)| !code).skip_while(|(_, line, _)| Some(line.trim_end()) != header);
    let new = match lines.next() {
        Some((first, _, _)) => {
            let end = lines.take_while(|(_, line, _)| line.starts_with('|')).last().map_or(first.end, |(range, _, _)| range.end);
            let (before, after) = text.split_at(at.start + end);
            let lf = if before.ends_with('\n') { "" } else { "\n" };
            format!("{before}{lf}{row}\n{after}")
        }
        None => {
            let (before, after) = text.split_at(at.end);
            let lf = if after.is_empty() { "" } else { "\n" };
            format!("{before}{}{table}{lf}{after}", gap(before))
        }
    };
    replace_file(results, &new)
}

/// The first 12 digits of the commit checked out in the repository at `dir`, with `+` when its working tree has
/// a change in any path but `results`, the file being written, relative to `dir`. Without that exception the
/// second row of one `attack --record` would call the tree changed because of the first.
// @spec NC-GYM-CARD-PROOF-401
pub fn revision(dir: &Path, results: &Path) -> Result<String, ProofError> {
    let git = |args: &[&str]| {
        let out = Command::new("git").arg("-C").arg(dir).args(args).output().map_err(|e| ProofError::new(74, format!("git: {e}")))?;
        match out.status.success() {
            true => Ok(String::from_utf8_lossy(&out.stdout).into_owned()),
            false => Err(ProofError::new(74, format!("git {}: {}", args.join(" "), one_line(&String::from_utf8_lossy(&out.stderr))))),
        }
    };
    let head = git(&["rev-parse", "HEAD"])?;
    let but = format!(":(top,exclude,literal){}", results.display());
    let changed = !git(&["status", "--porcelain", "--untracked-files=all", "--", ":/", &but])?.is_empty();
    Ok(format!("{}{}", head.trim().chars().take(12).collect::<String>(), if changed { "+" } else { "" }))
}

/// Rewrites the section *Measurements* and keeps the rest of the file (§12.2; `measure`). `section` is the
/// text below the heading `## Measurements`, which this function writes itself.
// @spec NC-GYM-CARD-PROOF-400, NC-GYM-CARD-PROOF-521
pub fn write_measurements(results: &Path, body: &str) -> Result<(), ProofError> {
    write_section(results, MEASUREMENTS, &[YEAR_MEASUREMENTS, ATTACK_RUNS], body)
}

/// As [`write_measurements`], for the section *Measurements, year* (§12.2; `measure --world year`).
// @spec NC-GYM-CARD-PROOF-673, NC-GYM-CARD-PROOF-521
pub fn write_year_measurements(results: &Path, body: &str) -> Result<(), ProofError> {
    write_section(results, YEAR_MEASUREMENTS, &[ATTACK_RUNS], body)
}

/// Rewrites the section `heading`. A new one goes before the first of the sections `before` that the file holds, or to
/// the end.
fn write_section(results: &Path, heading: &str, before: &[&str], body: &str) -> Result<(), ProofError> {
    let _lock = lock_results(results)?;
    let text = read_results(results)?;
    let next = || before.iter().filter_map(|other| section(&text, other)).map(|other| other.start).min();
    let at = section(&text, heading).unwrap_or_else(|| {
        let start = next().unwrap_or(text.len());
        start..start
    });
    let (before, after) = (&text[..at.start], &text[at.end..]);
    let mut new = format!("{heading}\n\n{body}");
    if !new.ends_with('\n') {
        new.push('\n');
    }
    if !after.is_empty() {
        new.push_str(gap(&new));
    }
    let lead = if at.is_empty() { gap(before) } else { "" };
    replace_file(results, &format!("{before}{lead}{new}{after}"))
}

/// One entry of `BREAKS.md`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Break {
    /// `B-NNN`.
    pub id: String,
    /// The rest of the heading.
    pub title: String,
    /// The fields by name; a field's text may run over several lines, which are joined by a blank.
    pub fields: BTreeMap<String, String>,
}

/// The fields of an entry.
const FIELDS: [&str; 9] = ["Class", "Status", "Claim", "Found by", "Reproduce", "What happened", "Root cause", "Fix", "Guard"];
/// The classes of a break.
const CLASSES: [&str; 5] = ["card year", "engine", "rules text", "oracle", "harness"];
/// The statuses of a break.
const STATUSES: [&str; 4] = ["fixed", "mitigated", "open", "not reproduced"];

/// Id and title of the heading `## B-NNN <title>`.
fn break_heading(line: &str) -> Option<(&str, &str)> {
    let (id, title) = line.trim_end().strip_prefix("## ")?.split_once(' ')?;
    let digits = id.strip_prefix("B-")?;
    (digits.len() == 3 && digits.bytes().all(|b| b.is_ascii_digit())).then_some((id, title))
}

/// The entries of `BREAKS.md`, in file order.
pub fn breaks(text: &str) -> Vec<Break> {
    let mut found: Vec<Break> = Vec::new();
    let mut open: Option<String> = None;
    let mut inside = false;
    for (_, line, code) in lines_of(text) {
        if !code && line.starts_with("## ") {
            let heading = break_heading(line);
            inside = heading.is_some();
            open = None;
            found.extend(heading.map(|(id, title)| Break { id: id.into(), title: title.into(), fields: BTreeMap::new() }));
            continue;
        }
        let Some(entry) = found.last_mut().filter(|_| inside) else { continue };
        if let Some((name, value)) = line.strip_prefix("- ").and_then(|l| l.split_once(':')) {
            entry.fields.insert(name.to_owned(), value.trim().to_owned());
            open = Some(name.to_owned());
        } else if let Some(field) = open.as_ref().filter(|_| !line.trim().is_empty()).and_then(|name| entry.fields.get_mut(name)) {
            if !field.is_empty() {
                field.push(' ');
            }
            field.push_str(line.trim());
        }
    }
    found
}

/// The word of `allowed` that a field holds, alone or followed by a remark in parentheses.
fn leading<'a>(field: &str, allowed: &[&'a str]) -> Option<&'a str> {
    allowed.iter().copied().find(|word| {
        field.strip_prefix(word).is_some_and(|rest| rest.is_empty() || (rest.starts_with(" (") && rest.ends_with(')')))
    })
}

/// What is wrong with the form of the entries, each line naming its entry; nothing when all is well (§12.1).
/// `tests` are the names of the tests of the workspace. A class or a status may be followed by a remark in
/// parentheses.
// @spec NC-GYM-CARD-PROOF-403, NC-GYM-CARD-PROOF-404, NC-GYM-CARD-PROOF-405, NC-GYM-CARD-PROOF-406
pub fn check_breaks(text: &str, tests: &BTreeSet<String>) -> Vec<String> {
    let mut wrong = Vec::new();
    for Break { id, fields, .. } in breaks(text) {
        let field = |name: &str| fields.get(name).map_or("", String::as_str);
        wrong.extend(FIELDS.iter().filter(|name| field(name).is_empty()).map(|name| format!("{id}: the field {name} is missing or empty")));
        for (name, allowed) in [("Class", &CLASSES[..]), ("Status", &STATUSES[..])] {
            if !field(name).is_empty() && leading(field(name), allowed).is_none() {
                wrong.push(format!("{id}: {name} is {:?}, required one of {}", field(name), allowed.join(", ")));
            }
        }
        let guarded = field("Guard").split(|c: char| !c.is_alphanumeric() && c != '_').any(|word| tests.contains(word));
        if leading(field("Status"), &STATUSES) == Some("fixed") && !guarded {
            wrong.push(format!("{id}: Status is fixed and Guard names no test of the workspace: {:?}", field("Guard")));
        }
    }
    wrong
}

/// What the engine does wrong on its own (§10), each with the attack that shows it, as the text of its entry in
/// `BREAKS.md` names it (PROOF-407).
pub const ENGINE_BREAKS: [(&str, &str); 10] = [
    ("a wrong stream accepted on restore", "engine attack N1"),
    ("altered committed sinks", "engine attack N2"),
    ("a CHECKPOINT with a forged epoch", "engine attack N3"),
    ("both images deleted", "engine attack N4"),
    ("a cleared CRC flag", "engine attack N9"),
    ("an END_OF_STREAM in the middle", "engine attack N10"),
    ("two processes on one directory", "engine attack N11"),
    ("an untagged image resumed", "engine attack N12"),
    ("an image of epoch 0 resumed", "engine attack N13"),
    ("a sink's name lost in the lost-write model", "card-year attack power"),
];

/// The breaks of [`ENGINE_BREAKS`] that no entry of the class `engine` names the attack of; and the entry for
/// altered sinks when its status is not `open` (PROOF-407, PROOF-408).
// @spec NC-GYM-CARD-PROOF-407, NC-GYM-CARD-PROOF-408
pub fn missing_breaks(text: &str) -> Vec<String> {
    let entries = breaks(text);
    let mut wrong = Vec::new();
    for (what, attack) in ENGINE_BREAKS {
        let entry = entries.iter().find(|b| {
            let engine = leading(b.fields.get("Class").map_or("", String::as_str), &CLASSES) == Some("engine");
            engine && b.fields.values().any(|text| names(text, attack))
        });
        match entry {
            None => wrong.push(format!("no entry of the class engine names `{attack}`: {what}")),
            Some(b) if attack == ALTERED_SINKS => {
                let status = b.fields.get("Status").map_or("", String::as_str);
                if leading(status, &STATUSES) != Some("open") {
                    wrong.push(format!("{}: {what}: Status is {status:?}, required open", b.id));
                }
            }
            Some(_) => {}
        }
    }
    wrong
}

/// The attack whose entry has to stay `open` (PROOF-408).
const ALTERED_SINKS: &str = "engine attack N2";

/// Whether a text holds `words` and no digit or letter directly after them, so that `N1` is not `N12`.
fn names(text: &str, words: &str) -> bool {
    text.match_indices(words).any(|(at, _)| !text[at + words.len()..].starts_with(char::is_alphanumeric))
}

/// What is wrong with the headings: an entry whose heading is not `## B-NNN <title>`, a number left out or given
/// twice. Entries are never deleted, so the ids run from B-001 without a gap (§12.1).
// @spec NC-GYM-CARD-PROOF-403
pub fn check_ids(text: &str) -> Vec<String> {
    let headings = lines_of(text).filter(|(_, line, code)| !code && line.starts_with("## B")).map(|(_, line, _)| line.trim_end());
    let mut wrong = Vec::new();
    for (heading, n) in headings.zip(1u32..) {
        let expected = format!("B-{n:03}");
        if break_heading(heading).is_none_or(|(id, _)| id != expected) {
            wrong.push(format!("the entry {expected} is due, found the heading {heading:?}"));
        }
    }
    wrong
}

/// The names of all functions marked `#[test]` below `root`, `target` not entered.
pub fn workspace_tests(root: &Path) -> Result<BTreeSet<String>, ProofError> {
    let mut found = BTreeSet::new();
    for entry in std::fs::read_dir(root).map_err(|e| io_error(root, &e))? {
        let entry = entry.map_err(|e| io_error(root, &e))?;
        let (path, name) = (entry.path(), entry.file_name());
        if path.is_dir() {
            if name != "target" && name != ".git" {
                found.extend(workspace_tests(&path)?);
            }
        } else if path.extension().is_some_and(|e| e == "rs") {
            let text = read_text(&path)?;
            let mut lines = text.lines().map(str::trim);
            while lines.any(|l| l == "#[test]") {
                // Attributes and comments may stand between the mark and the function.
                let function = lines.by_ref().find(|l| !l.starts_with("#[") && !l.starts_with("//"));
                let name = function.and_then(|l| l.split_once("fn ")).and_then(|(_, rest)| rest.split('(').next());
                found.extend(name.map(str::to_owned));
            }
        }
    }
    Ok(found)
}

/// The mutants listed under *Surviving mutants* (§11.2, §12.1): each list item that begins with an id `M-…`, plain, in
/// bold or as code, unless the word after the id and its requirements in parentheses is `killed`. An item runs to the
/// next one or to an empty line.
// @spec NC-GYM-CARD-PROOF-409, NC-GYM-CARD-PROOF-838
pub fn surviving_mutants(breaks: &Path) -> Result<Vec<String>, ProofError> {
    let text = read_text(breaks)?;
    let Some(at) = section(&text, "## Surviving mutants") else { return Ok(Vec::new()) };
    let mut items: Vec<String> = Vec::new();
    let mut open = false;
    for line in text[at].lines() {
        if let Some(item) = line.strip_prefix("- ") {
            items.push(item.to_owned());
            open = true;
        } else if line.trim().is_empty() {
            open = false;
        } else if let (true, Some(item)) = (open, items.last_mut()) {
            item.push(' ');
            item.push_str(line.trim());
        }
    }
    let survivor = |item: &String| {
        let item = item.trim_start_matches(['*', '`']);
        let end = item.find(|c: char| !(c.is_ascii_alphanumeric() || c == '-')).unwrap_or(item.len());
        let (id, rest) = item.split_at(end);
        let rest = rest.trim_start_matches(['*', '`', ':', ' ']);
        let state = rest.strip_prefix('(').and_then(|r| r.split_once(')')).map_or(rest, |(_, after)| after);
        let killed = state.trim_start_matches(['*', ':', ' ']).split(|c: char| !c.is_ascii_alphanumeric()).next() == Some("killed");
        (id.starts_with("M-") && !killed).then(|| id.to_owned())
    };
    Ok(items.iter().filter_map(survivor).collect())
}
