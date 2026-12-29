// lane: proof-core
//! Which refusal `export`, `check` and `report` make when several hold (`proof-design.md` §2, *Which refusal comes
//! first*): a table of conditions in the order of the design, and every pair of them.
use crate::directory::append;
use crate::pipeline::{copy, flip, lose, read, stream, text, Prepare, SHORT};
use crate::support::*;
use nanocrick::savepoint::{self, CommitHeader};
use nanocrick::StateTable;
use nc_gym_card::proof::epochs::{EpochLine, EpochsWriter, Mark};
use std::os::unix::fs::{symlink, FileTypeExt, OpenOptionsExt};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Mutex, OnceLock};
use std::time::Duration;

/// The newest epoch of [`base`], and the one that `--epoch` asks for.
const LAST: u64 = 8;
const ASKED: u64 = 5;

/// An image of the same epoch with the run tag of another run.
fn tagged(image: &[u8]) -> Vec<u8> {
    let h = savepoint::validate_bytes(image).unwrap();
    let mut slots = image[4_096..][..h.slot_count as usize * 64].to_vec();
    slots[0] ^= 1;
    let table = StateTable::new(h.slot_count);
    table.load(&slots);
    let header = CommitHeader {
        epoch_id: h.epoch_id,
        ingress_record_offset: h.ingress_record_offset,
        egress_record_offset: h.egress_record_offset,
        dlq_record_offset: h.dlq_record_offset,
        barrier_timestamp_ns: h.barrier_timestamp_ns,
        slab_write_offset: h.slab_write_offset,
    };
    savepoint::image(&table, h.profile_id, &header)
}

fn image(dir: &Path, epoch: u64) -> PathBuf {
    dir.join(format!("images/epoch-{epoch}.img"))
}

fn is_epoch_line(line: &str, epoch: u64) -> bool {
    line.starts_with("epoch\t") && line.split('\t').nth(3) == Some(&epoch.to_string())
}

/// The `epoch` line of [`LAST`] with the header of another image of that epoch, and the line of the epoch after it.
fn lines() -> &'static [String; 2] {
    static MADE: OnceLock<[String; 2]> = OnceLock::new();
    MADE.get_or_init(|| {
        let whole = finished();
        let dir = scratch("order-lines");
        let other = tagged(&read(image(whole, LAST)));
        EpochsWriter::open(&dir).unwrap().epoch(&EpochLine::from_header(Mark::Closed, 0, &savepoint::validate_bytes(&other).unwrap())).unwrap();
        let last = |text: String| text.split_inclusive('\n').next_back().unwrap().to_owned();
        let later = text(whole.join("epochs.tsv")).split_inclusive('\n').find(|l| is_epoch_line(l, LAST + 1)).unwrap().to_owned();
        [last(text(dir.join("epochs.tsv"))), later]
    })
}

/// A run of `short` with all its nine images kept.
fn finished() -> &'static Path {
    static MADE: OnceLock<PathBuf> = OnceLock::new();
    MADE.get_or_init(|| {
        let dir = copy(stream(SHORT), "order-finished");
        let e = on_dir(&dir, "run --dir {} --keep-images all");
        assert_eq!(e.code, Some(0), "{e:?}");
        dir
    })
}

/// That run as it was after epoch 8: epoch 8 in `sp.a`, epoch 7 in `sp.b`, no line and no image of epoch 9. The outputs
/// hold more than the images count, as after a kill.
fn base() -> &'static Path {
    static MADE: OnceLock<PathBuf> = OnceLock::new();
    MADE.get_or_init(|| {
        let dir = copy(finished(), "order-base");
        std::fs::copy(image(&dir, LAST), dir.join("sp.a")).unwrap();
        std::fs::copy(image(&dir, LAST - 1), dir.join("sp.b")).unwrap();
        std::fs::remove_file(image(&dir, LAST + 1)).unwrap();
        let lines = text(dir.join("epochs.tsv"));
        std::fs::write(dir.join("epochs.tsv"), lines.split_inclusive('\n').filter(|l| !is_epoch_line(l, LAST + 1)).collect::<String>()).unwrap();
        dir
    })
}

/// Runs a command over a directory whose `fifo` is a FIFO. It waits there at each opening until `meanwhile` was called, with
/// the number of the opening from 0. No timing is involved: a new FIFO is put in the place before the old one is let go, so
/// each opening is seen once.
fn beside_a_writer(dir: &Path, line: &str, fifo: &str, mut meanwhile: impl FnMut(usize)) -> Ended {
    const O_NONBLOCK: i32 = 0o4000;
    let args: Vec<String> = line.split(' ').map(|a| a.replace("{}", dir.to_str().unwrap())).collect();
    let mut child = Command::new(EXE).args(&args).stdin(Stdio::null()).stdout(Stdio::piped()).stderr(Stdio::piped()).spawn().unwrap();
    let mut openings = 0;
    for _ in 0..120_000 {
        if child.try_wait().unwrap().is_some() {
            break;
        }
        // Fails while nobody reads.
        if let Ok(end) = std::fs::File::options().write(true).custom_flags(O_NONBLOCK).open(dir.join(fifo)) {
            mkfifo(&dir.join("next"));
            std::fs::rename(dir.join("next"), dir.join(fifo)).unwrap();
            meanwhile(openings);
            openings += 1;
            drop(end);
        }
        std::thread::sleep(Duration::from_millis(1));
    }
    let _ = child.kill();
    let o = child.wait_with_output().unwrap();
    Ended { code: o.status.code(), out: String::from_utf8(o.stdout).unwrap(), err: String::from_utf8(o.stderr).unwrap() }
}

// ---- every pair of conditions ----

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Form {
    Export,
    Check,
    Report,
    ExportEpoch,
    CheckEpoch,
}
use Form::{Check, CheckEpoch, Export, ExportEpoch, Report};

const FORMS: [(Form, &str); 5] = [
    (Export, "export {}"),
    (Check, "check {}"),
    (Report, "report statements {}"),
    (ExportEpoch, "export {} --epoch 5"),
    (CheckEpoch, "check {} --epoch 5"),
];

impl Form {
    fn asks(self) -> bool {
        matches!(self, ExportEpoch | CheckEpoch)
    }
    fn exports(self) -> bool {
        matches!(self, Export | ExportEpoch)
    }
    fn checks(self) -> bool {
        matches!(self, Check | CheckEpoch)
    }
}

/// The exit code and what the last line on standard error holds, when a form refuses for a condition.
type Answer = Option<(i32, &'static [&'static str])>;

struct Condition {
    name: &'static str,
    /// Puts a directory into the state. The conditions of a pair are put in the order of the table.
    put: fn(&Path),
    /// More arguments of the command, `{}` standing for the directory.
    more: fn(Form) -> &'static str,
    /// What a form answers, `None` where the state is not its concern.
    answer: fn(Form) -> Answer,
}

/// The savepoint file that a condition on one of them takes: `sp.b`, unless another condition has it already.
fn one(dir: &Path) -> PathBuf {
    let is_untouched = |f: &Path| f.symlink_metadata().unwrap().is_file() && read(f) == read(image(base(), LAST - 1));
    let b = dir.join("sp.b");
    if is_untouched(&b) { b } else { dir.join("sp.a") }
}

fn replace(path: &Path, by: impl FnOnce(&Path)) {
    std::fs::remove_file(path).unwrap();
    by(path);
}

fn directory(path: &Path) {
    replace(path, |p| std::fs::create_dir(p).unwrap());
}

/// The kept images that `check` compares the image of [`LAST`] and the one of [`ASKED`] with.
fn compared(dir: &Path) -> [PathBuf; 2] {
    [image(dir, LAST - 1), image(dir, ASKED - 1)]
}

const NOTHING: fn(Form) -> &'static str = |_| "";
/// `--previous` names a file beside the directory's own.
const PREVIOUS: fn(Form) -> &'static str = |form| if form.checks() { "--previous {}/previous.img" } else { "" };

const fn state(name: &'static str, put: fn(&Path), answer: fn(Form) -> Answer) -> Condition {
    Condition { name, put, more: NOTHING, answer }
}
const fn option(name: &'static str, put: fn(&Path), more: fn(Form) -> &'static str, answer: fn(Form) -> Answer) -> Condition {
    Condition { name, put, more, answer }
}

/// The conditions in the order of the design. Those of one step that can hold together stand in the order it gives them.
const ORDER: [Condition; 34] = [
    // 1. Without an image or `epochs.tsv`.
    option("a usage error", |_| (), |_| "--no-such-option", |_| Some((64, &["--no-such-option"]))),
    option("a directory to write to", |_| (), |f| if f.exports() { "--out {}/images" } else { "" }, |f| f.exports().then_some((64, &["images"]))),
    state("a held lock", |_| (), |f| f.exports().then_some((75, &["CARD-E-LOCKED", "command.lock"]))),
    state("no manifest", |d| lose(d, &["ingress.manifest"]), |f| (!f.exports()).then_some((66, &["NC-E-INPUT-MISSING", "ingress.manifest"]))),
    // 2 to 5. The savepoint files.
    state("an unreadable savepoint file", |d| directory(&one(d)), |_| Some((74, &["NC-E-IO", "/sp."]))),
    state("a run that keeps working", |d| replace(&one(d), mkfifo), |f| (!f.asks()).then_some((75, &["CARD-E-LOCKED", "a run is working in the directory"]))),
    state("a header of another run", |d| std::fs::write(one(d), plain_image(6)).unwrap(), |f| (!f.exports()).then_some((65, &["CARD-E-IMAGE-FOREIGN", "epoch 6", "slot count"]))),
    state("a tag of another run", |d| std::fs::write(one(d), tagged(&read(image(d, 6)))).unwrap(), |f| (!f.exports()).then_some((65, &["CARD-E-IMAGE-FOREIGN", "epoch 6", "run tag"]))),
    state("one epoch twice", |d| std::fs::copy(d.join("sp.b"), d.join("sp.a")).map(|_| ()).unwrap(), |_| Some((70, &["NC-E-INVARIANT"]))),
    // 6. The image to speak of, without `--epoch` and with it.
    state("no savepoint file", |d| lose(d, &["sp.a", "sp.b"]), |f| (!f.asks()).then_some((66, &["NC-E-INPUT-MISSING", "no savepoint image"]))),
    state(
        "no valid image",
        |d| ["sp.a", "sp.b"].map(|f| d.join(f)).into_iter().filter(|p| p.symlink_metadata().unwrap().is_file()).for_each(|p| flip(p, 4_096 + 70)),
        |f| (!f.asks()).then_some((65, &["NC-E-SAVEPOINT-INVALID", "no savepoint image is valid"])),
    ),
    state("`epochs.tsv` a directory", |d| directory(&d.join("epochs.tsv")), |f| (!f.asks()).then_some((74, &["NC-E-IO", "epochs.tsv"]))),
    // A link to a regular file whose first byte no process can read, whatever its user may do.
    state("`epochs.tsv` unreadable", |d| replace(&d.join("epochs.tsv"), |p| symlink("/proc/self/mem", p).unwrap()), |f| (!f.asks()).then_some((74, &["NC-E-IO", "epochs.tsv"]))),
    state("`epochs.tsv` a device", |d| replace(&d.join("epochs.tsv"), |p| symlink("/dev/null", p).unwrap()), |f| (!f.asks()).then_some((65, &["CARD-E-FILE-KIND", "epochs.tsv"]))),
    // Of these two the line that stands first decides.
    state("a malformed line", |d| append(d.join("epochs.tsv"), b"nonsense\n"), |f| (!f.asks()).then_some((65, &["CARD-E-EVIDENCE", "epochs.tsv"]))),
    state("a line `changed`", |d| append(d.join("epochs.tsv"), b"changed\n"), |f| (!f.asks()).then_some((65, &["CARD-E-CHANGED", "epochs.tsv"]))),
    state(
        "another header recorded",
        |d| {
            let all: String = text(d.join("epochs.tsv")).split_inclusive('\n').map(|l| if is_epoch_line(l, LAST) { &lines()[0] } else { l }).collect();
            std::fs::write(d.join("epochs.tsv"), all).unwrap();
        },
        |f| (!f.asks()).then_some((65, &["CARD-E-NOT-LAST", "another header"])),
    ),
    state("the epoch asked for nowhere", |d| std::fs::remove_file(image(d, ASKED)).unwrap(), |f| f.asks().then_some((66, &["NC-E-INPUT-MISSING", "holds epoch 5"]))),
    state("the epoch asked for unreadable", |d| directory(&image(d, ASKED)), |f| f.asks().then_some((74, &["NC-E-IO", "epoch-5.img"]))),
    state("the epoch asked for damaged", |d| flip(image(d, ASKED), 4_096 + 70), |f| f.asks().then_some((65, &["NC-E-SAVEPOINT-INVALID", "epoch-5.img"]))),
    state("another epoch under the name asked for", |d| std::fs::write(image(d, ASKED), read(image(d, 6))).unwrap(), |f| f.asks().then_some((65, &["NC-E-SAVEPOINT-INVALID", "epoch-5.img", "found 6"]))),
    state("the epoch asked for of another run", |d| std::fs::write(image(d, ASKED), tagged(&read(image(d, ASKED)))).unwrap(), |f| (f == CheckEpoch).then_some((65, &["CARD-E-IMAGE-FOREIGN", "epoch 5", "run tag"]))),
    // 7 to 10. `check` alone, and the account of `report`.
    option("no image of `--previous`", |_| (), PREVIOUS, |f| f.checks().then_some((66, &["NC-E-INPUT-MISSING", "previous.img"]))),
    option("an unreadable image of `--previous`", |d| std::fs::create_dir(d.join("previous.img")).unwrap(), PREVIOUS, |f| f.checks().then_some((74, &["NC-E-IO", "previous.img"]))),
    option("a damaged image of `--previous`", |d| std::fs::write(d.join("previous.img"), b"").unwrap(), PREVIOUS, |f| f.checks().then_some((65, &["NC-E-SAVEPOINT-INVALID", "previous.img"]))),
    option("an image of `--previous` of another run", |d| std::fs::write(d.join("previous.img"), tagged(&read(image(d, 3)))).unwrap(), PREVIOUS, |f| f.checks().then_some((65, &["CARD-E-IMAGE-FOREIGN", "epoch 3", "run tag"]))),
    state("the kept image before it unreadable", |d| compared(d).iter().for_each(|p| directory(p)), |f| match f {
        Check => Some((74, &["NC-E-IO", "epoch-7.img"])),
        CheckEpoch => Some((74, &["NC-E-IO", "epoch-4.img"])),
        _ => None,
    }),
    state("the kept image before it of another run", |d| compared(d).iter().for_each(|p| std::fs::write(p, tagged(&read(p))).unwrap()), |f| match f {
        Check => Some((65, &["CARD-E-IMAGE-FOREIGN", "epoch 7", "run tag"])),
        CheckEpoch => Some((65, &["CARD-E-IMAGE-FOREIGN", "epoch 4", "run tag"])),
        _ => None,
    }),
    state("`egress.bin` a directory", |d| directory(&d.join("egress.bin")), |f| f.checks().then_some((74, &["NC-E-IO", "egress.bin"]))),
    state("no `dlq.bin`", |d| lose(d, &["dlq.bin"]), |f| f.checks().then_some((66, &["NC-E-INPUT-MISSING", "dlq.bin"]))),
    state("`egress.bin` unreadable", |d| replace(&d.join("egress.bin"), |p| symlink("/proc/self/mem", p).unwrap()), |f| f.checks().then_some((74, &["NC-E-IO", "egress.bin"]))),
    option("an image of `--previous` that is not earlier", |d| std::fs::copy(image(d, LAST), d.join("previous.img")).map(|_| ()).unwrap(), PREVIOUS, |f| f.checks().then_some((64, &["--previous", "epoch 8"]))),
    option("an account the stream does not have", |_| (), |f| if f == Report { "--account 4000000" } else { "" }, |f| (f == Report).then_some((64, &["--account 4000000"]))),
    // No refusal of `check` and `report`: the judgement and the report come after all of these.
    state("a later epoch recorded", |d| append(d.join("epochs.tsv"), lines()[1].as_bytes()), |f| match f {
        Export => Some((65, &["CARD-E-NOT-LAST", "epoch 9"])),
        Check | Report => Some((1, &["epoch 9", "epoch 8"])),
        _ => None,
    }),
];

/// Pairs that cannot stand together: every one of the first with every one of the second, and why.
const APART: [(&[&str], &[&str], &str); 10] = [
    (&["a header of another run"], &["a tag of another run"], "one refusal, of which the design gives no order"),
    (&["an unreadable savepoint file", "a run that keeps working"], &["one epoch twice"], "both files are valid images then; the run that works is a FIFO in the place of one"),
    (
        &["an unreadable savepoint file", "a run that keeps working", "a header of another run", "a tag of another run", "one epoch twice", "no valid image"],
        &["no savepoint file"],
        "there is no file to be in the state",
    ),
    (&["a tag of another run", "one epoch twice"], &["no valid image"], "both are said of valid images only"),
    (
        &["`epochs.tsv` a directory", "`epochs.tsv` unreadable", "`epochs.tsv` a device"],
        &["`epochs.tsv` a directory", "`epochs.tsv` unreadable", "`epochs.tsv` a device", "a malformed line", "a line `changed`", "another header recorded", "a later epoch recorded"],
        "one file is one of these, and only a regular one has lines",
    ),
    (
        &["a run that keeps working"],
        &["`epochs.tsv` a directory", "`epochs.tsv` unreadable", "`epochs.tsv` a device", "a malformed line", "a line `changed`"],
        "two readings that end in one refusal are the same",
    ),
    (
        &["the epoch asked for nowhere", "the epoch asked for unreadable", "the epoch asked for damaged", "another epoch under the name asked for"],
        &["the epoch asked for unreadable", "the epoch asked for damaged", "another epoch under the name asked for", "the epoch asked for of another run"],
        "one file",
    ),
    (
        &["no image of `--previous`", "an unreadable image of `--previous`", "a damaged image of `--previous`", "an image of `--previous` of another run"],
        &["an unreadable image of `--previous`", "a damaged image of `--previous`", "an image of `--previous` of another run", "an image of `--previous` that is not earlier"],
        "one option",
    ),
    (&["`egress.bin` a directory"], &["`egress.bin` unreadable"], "one file"),
    (&["the kept image before it unreadable"], &["the kept image before it of another run"], "one file"),
];

fn are_apart(a: &str, b: &str) -> bool {
    APART.iter().any(|(first, second, _)| (first.contains(&a) && second.contains(&b)) || (first.contains(&b) && second.contains(&a)))
}

/// Puts a directory into the states of these conditions and holds each form's answer against the first that concerns it.
fn wrong_answers(conditions: &[&Condition], name: &str) -> Vec<String> {
    let dir = copy(base(), name);
    for condition in conditions {
        (condition.put)(&dir);
    }
    let has = |name: &str| conditions.iter().any(|c| c.name == name);
    let _lock = has("a held lock").then(|| hold(&dir.join("command.lock")));
    let fifo = ["sp.a", "sp.b"].into_iter().find(|f| dir.join(f).symlink_metadata().is_ok_and(|found| found.file_type().is_fifo()));
    let mut wrong = vec![];
    for (form, line) in FORMS {
        let mut line = line.to_owned();
        for more in conditions.iter().map(|c| (c.more)(form)).filter(|more| !more.is_empty()) {
            line = format!("{line} {more}");
        }
        let e = match fifo {
            None => on_dir(&dir, &line),
            Some(fifo) => beside_a_writer(&dir, &line, fifo, |_| {
                if dir.join("epochs.tsv").metadata().is_ok_and(|found| found.is_file()) {
                    append(dir.join("epochs.tsv"), b"life\t1\t9\t1\n");
                }
            }),
        };
        let (code, words) = conditions.iter().find_map(|c| (c.answer)(form)).unwrap_or((0, &[]));
        let judged = e.out.lines().any(|l| l.starts_with("violations") || l.starts_with("judged") || l.starts_with("statement"));
        let said = if code == 1 { e.failed().join("\n") } else { e.last_error_line().to_owned() };
        if e.code != Some(code) || !words.iter().all(|word| said.contains(word)) || judged != (code < 2 && !form.exports()) {
            let names: Vec<_> = conditions.iter().map(|c| c.name).collect();
            wrong.push(format!("{names:?}, `{line}`: expected {code} {words:?}, found {:?}, a result printed: {judged}, {said}", e.code));
        }
    }
    let _ = std::fs::remove_dir_all(&dir);
    wrong
}

// Every condition alone, and every two that can stand together: the answer is that of the earlier one in the design.
// @spec NC-GYM-CARD-PROOF-009, NC-GYM-CARD-PROOF-417, NC-GYM-CARD-PROOF-418, NC-GYM-CARD-PROOF-465, NC-GYM-CARD-PROOF-533, NC-GYM-CARD-PROOF-536, NC-GYM-CARD-PROOF-537
// @spec NC-GYM-CARD-PROOF-721, NC-GYM-CARD-PROOF-743, NC-GYM-CARD-PROOF-994, NC-GYM-CARD-PROOF-1001, NC-GYM-CARD-PROOF-1003, NC-GYM-CARD-PROOF-1004, NC-GYM-CARD-PROOF-1005
// @spec NC-GYM-CARD-PROOF-1011, NC-GYM-CARD-PROOF-1012, NC-GYM-CARD-PROOF-1014, NC-GYM-CARD-PROOF-1016, NC-GYM-CARD-PROOF-1022, NC-GYM-CARD-PROOF-1024, NC-GYM-CARD-PROOF-1154
// @spec NC-GYM-CARD-PROOF-1155, NC-GYM-CARD-PROOF-1156
#[test]
fn of_any_two_conditions_the_earlier_one_of_the_design_is_what_the_command_says() {
    for name in APART.iter().flat_map(|(first, second, _)| first.iter().chain(*second)) {
        assert!(ORDER.iter().any(|c| c.name == *name), "{name} is no condition");
    }
    let mut cases: Vec<Vec<&Condition>> = vec![vec![]];
    cases.extend(ORDER.iter().map(|c| vec![c]));
    for (at, first) in ORDER.iter().enumerate() {
        cases.extend(ORDER[at + 1..].iter().filter(|second| !are_apart(first.name, second.name)).map(|second| vec![first, second]));
    }
    assert_eq!(cases.len(), 543, "a condition or a pair that cannot stand together was added or lost");
    let (next, wrong) = (AtomicUsize::new(0), Mutex::new(vec![]));
    base();
    lines();
    std::thread::scope(|scope| {
        for _ in 0..std::thread::available_parallelism().map_or(1, |n| n.get()).min(6) {
            scope.spawn(|| {
                while let Some(case) = cases.get(next.fetch_add(1, Ordering::Relaxed)) {
                    let name = case.iter().map(|c| ORDER.iter().position(|o| o.name == c.name).unwrap().to_string()).collect::<Vec<_>>().join("-");
                    let found = wrong_answers(case, &format!("order-of-{name}"));
                    wrong.lock().unwrap().extend(found);
                }
            });
        }
    });
    let wrong = wrong.into_inner().unwrap();
    assert!(wrong.is_empty(), "{} of {} cases, 5 commands each:\n{}", wrong.len(), cases.len(), wrong.join("\n"));
}

// ---- when two readings of `epochs.tsv` are the same ----

// In every try the file changes between the two readings, while the command waits at a FIFO in the place of `sp.b`.
// @spec NC-GYM-CARD-PROOF-1024
#[test]
fn two_readings_are_the_same_by_their_lines_their_unfinished_end_and_their_refusal() {
    const FORMAT: &str = "format 1\n";
    let sound = text(base().join("epochs.tsv"));
    let growing = |from: &str, by: &str| -> Vec<String> { (0..6).map(|n| format!("{from}{}", by.repeat(n))).collect() };
    let in_turn = |a: &str, b: &str| -> Vec<String> { (0..6).map(|n| if n % 2 == 0 { a } else { b }.to_owned()).collect() };
    let life = "life\t1\t9\t1\n";
    let cases: [(&str, Vec<String>, i32, &str); 6] = [
        ("one more line", growing(&sound, life), 75, "a run is working in the directory"),
        // Refused in the same words each time, however the file goes on.
        ("more after `changed`", growing(&format!("{sound}changed\n"), life), 65, "CARD-E-CHANGED"),
        ("more after a malformed line", growing(&format!("{sound}nonsense\n"), life), 65, "CARD-E-EVIDENCE"),
        // The same complete lines, and an `epoch` line begun after them or not.
        ("an `epoch` line begun", in_turn(&sound, &format!("{sound}epoch\t1")), 75, "a run is working in the directory"),
        ("a `life` line begun", in_turn(&sound, &format!("{sound}life\t1")), 0, ""),
        // Neither holds a `life` or an `epoch` line.
        ("the format line alone", in_turn("", FORMAT), 65, "CARD-E-NOT-LAST"),
    ];
    for (name, contents, code, word) in cases {
        for line in ["export {}", "check {}", "report summary {}"] {
            let dir = copy(base(), "order-readings");
            replace(&dir.join("sp.b"), mkfifo);
            std::fs::write(dir.join("epochs.tsv"), &contents[0]).unwrap();
            let mut tries = 0;
            // `check` opens the other savepoint file once more after its last reading; that is no try.
            let e = beside_a_writer(&dir, line, "sp.b", |n| {
                if let Some(next) = contents.get(n + 1) {
                    std::fs::write(dir.join("epochs.tsv"), next).unwrap();
                }
                tries = n + 1;
            });
            assert_eq!(e.code, Some(code), "{name}, `{line}`: {e:?}");
            assert!(code == 0 || e.last_error_line().contains(word), "{name}, `{line}`: {e:?}");
            let expected = if code == 75 { 5 } else { 1 + usize::from(code == 0 && line.starts_with("check")) };
            assert_eq!(tries, expected, "{name}, `{line}`: {e:?}");
        }
    }
}

// ---- the kept image that is compared with ----

// @spec NC-GYM-CARD-PROOF-536, NC-GYM-CARD-PROOF-1157
#[test]
fn a_kept_image_that_cannot_be_compared_with_is_a_failed_check_and_no_older_one_takes_its_place() {
    let cases: [(&str, Prepare, &str); 4] = [
        ("damaged", |p| flip(p.to_owned(), 4_096 + 70), "epoch-7.img"),
        ("empty", |p| std::fs::write(p, b"").unwrap(), "epoch-7.img"),
        ("of another epoch", |p| std::fs::write(p, read(p.with_file_name("epoch-6.img"))).unwrap(), "epoch-7.img"),
        ("of another slot count", |p| std::fs::write(p, plain_image(7)).unwrap(), "epoch 7"),
    ];
    for (name, put, word) in cases {
        let dir = copy(base(), "order-kept");
        lose(&dir, &["sp.b"]);
        assert!(on_dir(&dir, "check {}").line("evaluated").contains("V18"), "{name}");
        put(&image(&dir, LAST - 1));
        let e = on_dir(&dir, "check {}");
        assert_eq!(e.code, Some(1), "{name}: {e:?}");
        assert!(matches!(e.failed()[..], [failed] if failed.contains(word)), "{name}: {e:?}");
        assert!(e.line("violations") == "0" && e.out.lines().last().unwrap().starts_with("judged") && !e.line("evaluated").contains("V18"), "{name}: {e:?}");
    }
}
