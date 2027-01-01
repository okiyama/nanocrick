// lane: proof-change
//! Changed runs: what a life writes down about itself, what is refused, and the suite `change` (`proof-design.md` §9.7).
use nanocrick::abi::status;
use nanocrick::WireRecord;
use nc_gym_card::proof::args::EpochSelection;
use nc_gym_card::proof::compare::payments::limit::limit_stream;
use nc_gym_card::proof::compare::payments::EdgeStream;
use nc_gym_card::proof::digest::sha256;
use nc_gym_card::proof::life::LifeArgs;
use nc_gym_card::proof::plan::Plan;
use nc_gym_card::proof::{image, life::Evidence};
use nc_gym_card::wire::record;
use nc_gym_card::world::{generate, Manifest, WorldParams};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};

const EXE: &str = env!("CARGO_BIN_EXE_card-year");

fn scratch(name: &str) -> PathBuf {
    let d = Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("proof-change-{name}"));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    d
}

fn example(id: &str) -> EdgeStream {
    limit_stream(id).expect("an example of the rules")
}

/// The stream in a directory of its own, `run`, and the place of its life records beside it.
fn directory(name: &str, stream: &EdgeStream) -> (PathBuf, PathBuf) {
    let d = scratch(name);
    stream.write(&d.join("run"), "a-changed-run").unwrap();
    (d.join("run"), d)
}

/// A life with one stage, batch 1 and ring 1.
fn life(dir: &Path, version: u32, stop_at_epoch: Option<u64>, kill: &str) -> LifeArgs {
    let operators = if version == 4 { 3 } else { 4 };
    LifeArgs {
        dir: dir.to_path_buf(),
        life: None,
        plan: Plan::parse(&format!("{kill}@{operators}/b1/r1/v0+0,0,0x0000000000000000")).unwrap(),
        evidence: (kill != "finish").then(|| dir.with_file_name("evidence.tsv")),
        pause_at: None,
        stop_at_epoch,
        apply_rules: (version == 4).then_some(4),
        unchecked_change: true,
        check_invariants: false,
        keep_images: Some(EpochSelection::All),
        raw: false,
        life_record: Some(dir.with_file_name("record")),
    }
}

/// Runs a life and returns its end and what it wrote down.
fn recorded(args: &LifeArgs) -> (Output, String) {
    let path = args.life_record.as_ref().unwrap();
    let _ = std::fs::remove_file(path);
    let ended = args.command(Path::new(EXE)).output().unwrap();
    (ended, std::fs::read_to_string(path).unwrap_or_default())
}

fn ended(output: &Output) -> Option<i32> {
    output.status.code()
}

fn told(output: &Output) -> String {
    String::from_utf8_lossy(&output.stderr).into_owned()
}

fn hex(bytes: &[u8]) -> String {
    sha256(bytes).iter().map(|b| format!("{b:02x}")).collect()
}

/// The position of the CHECKPOINT of each epoch.
fn barriers(stream: &[WireRecord]) -> BTreeMap<u64, u64> {
    (0..).zip(stream).filter(|(_, r)| r.status_flag == status::CHECKPOINT).map(|(at, r)| (r.sequence_id, at)).collect()
}

/// What a life writes of the commits of these epochs.
fn commits(barriers: &BTreeMap<u64, u64>, epochs: std::ops::RangeInclusive<u64>) -> String {
    epochs.map(|e| format!("phase = commit {e}\nreached = {}\nphase = reading\n", barriers[&e] + 1)).collect()
}

// @spec NC-GYM-CARD-PROOF-1304, NC-GYM-CARD-RULES-SWITCH-018
#[test]
fn a_life_writes_down_what_it_applied_where_it_began_and_what_it_read() {
    let y1 = example("Y1");
    let (dir, _) = directory("record", &y1);
    let at = barriers(&y1.records);
    let empty = hex(&vec![0; y1.constants(1).unwrap().slot_count() as usize * 64]);
    // Asked for version 4, and built with it.
    let (end, text) = recorded(&life(&dir, 4, Some(3), "finish"));
    assert_eq!(ended(&end), Some(0), "{}", told(&end));
    let begins = format!("rules = 4\nphase = restore 0\nrestored = 0 0\ntable = {empty}\nphase = reading\nfirst = 0\n");
    assert_eq!(text, begins + &commits(&at, 1..=3) + &format!("stopped = 3\nrecords = {}\n", at[&3] + 1));
    // Asked for nothing, it applies the version of the manifest, from the table and the position the first one left.
    let table = image::newest(&dir).unwrap().unwrap().1.slots;
    let (end, text) = recorded(&life(&dir, 5, None, "finish"));
    assert_eq!(ended(&end), Some(0), "{}", told(&end));
    let (from, all) = (at[&3] + 1, y1.records.len() as u64);
    let begins = format!("rules = 5\nphase = restore 3\nrestored = 3 {from}\ntable = {}\nphase = reading\nfirst = {from}\n", hex(&table));
    assert_eq!(text, begins + &commits(&at, 4..=61) + &format!("ended = {all}\nrecords = {}\n", all - from));
    // A life at a stop that is already reached applies nothing and has nothing to write down.
    let (dir, _) = directory("record-at-the-stop", &y1);
    recorded(&life(&dir, 4, Some(3), "finish"));
    let (end, text) = recorded(&life(&dir, 4, Some(3), "finish"));
    assert_eq!((ended(&end), text.as_str()), (Some(0), ""));
}

// @spec NC-GYM-CARD-PROOF-1304, NC-GYM-CARD-RULES-SWITCH-045
#[test]
fn a_life_writes_down_its_phase_and_the_position_it_reached_before_it_is_killed() {
    use std::os::unix::process::ExitStatusExt;
    let y1 = example("Y1");
    let at = barriers(&y1.records);
    let middle = at[&3] + 9;
    let after_three = commits(&at, 1..=3);
    for (place, last, seen) in [
        (format!("source:4:{middle}:-"), format!("{after_three}reached = {}\n", middle + 1), ("source", 3)),
        ("commit:4:2:-".into(), format!("{after_three}phase = commit 4\nreached = {}\n", at[&4] + 1), ("commit", 4)),
        ("commit:3:after:-".into(), format!("{after_three}reached = "), ("after", 3)),
    ] {
        let (dir, d) = directory("record-killed", &y1);
        let (end, text) = recorded(&life(&dir, 4, Some(38), &place));
        assert_eq!(end.status.signal(), Some(9), "{place}: {}", told(&end));
        assert!(text.split_once("first = 0\n").unwrap().1.starts_with(&last), "{place}: {text}");
        assert!(text.lines().last().unwrap().starts_with("reached = "), "{place}: {text}");
        assert!(!text.contains("stopped") && !text.contains("ended") && !text.contains("records"), "{place}: {text}");
        let evidence = Evidence::read(&d.join("evidence.tsv")).unwrap().unwrap().to_text();
        assert!(evidence.starts_with(&format!("phase\t{}\nepoch\t{}\n", seen.0, seen.1)), "{place}: {evidence}");
    }
    // In a restore nothing has been applied yet, and where it would end is not known.
    let (dir, _) = directory("record-killed-restoring", &y1);
    assert_eq!(ended(&recorded(&life(&dir, 4, Some(4), "finish")).0), Some(0));
    let (end, text) = recorded(&life(&dir, 5, None, "restore:0:8:-"));
    assert_eq!(end.status.signal(), Some(9), "{}", told(&end));
    assert_eq!(text, "rules = 5\nphase = restore 4\nreached = 0\n");
}

// @spec NC-GYM-CARD-PROOF-1304
#[test]
fn a_life_whose_record_cannot_be_written_ends_with_74_and_one_without_it_writes_none() {
    let y1 = example("Y1");
    let (dir, d) = directory("record-nowhere", &y1);
    let (end, _) = recorded(&LifeArgs { life_record: Some(d.join("no/such/record")), ..life(&dir, 4, Some(3), "finish") });
    assert_eq!(ended(&end), Some(74), "{}", told(&end));
    assert!(told(&end).contains("no/such/record"), "{}", told(&end));
    let end = LifeArgs { life_record: None, ..life(&dir, 4, Some(3), "finish") }.command(Path::new(EXE)).output().unwrap();
    assert_eq!((ended(&end), d.join("record").exists()), (Some(0), false));
}

// @spec NC-GYM-CARD-PROOF-694
#[test]
fn a_raw_life_has_no_record() {
    let (dir, _) = directory("record-raw", &example("Y1"));
    let before = tree(&dir);
    let (end, text) = recorded(&LifeArgs { raw: true, ..life(&dir, 4, Some(3), "finish") });
    assert_eq!((ended(&end), text.as_str()), (Some(64), ""), "{}", told(&end));
    assert_eq!(tree(&dir), before);
}

/// The files of a directory with their bytes, but for empty lock files.
fn tree(dir: &Path) -> BTreeMap<PathBuf, Vec<u8>> {
    let mut found = BTreeMap::new();
    for entry in std::fs::read_dir(dir).unwrap().map(Result::unwrap) {
        let path = entry.path();
        if path.is_dir() {
            found.extend(tree(&path));
            continue;
        }
        let bytes = std::fs::read(&path).unwrap();
        if !(bytes.is_empty() && path.to_string_lossy().ends_with("lock")) {
            found.insert(path, bytes);
        }
    }
    found
}

/// A well-formed stream of version 5 with limits from the seventeenth day on, and the first epoch after the first of them.
fn well_formed(name: &str) -> (PathBuf, u64) {
    let mut params = WorldParams::limits();
    params.accounts = 10;
    params.end_date = params.start_date + 39;
    for (name, value) in [("request_limit_first_day", "16"), ("request_limit_spread_days", "8"), ("request_limit_permille", "900")] {
        params.set(name, value).unwrap();
    }
    let dir = scratch(name).join("run");
    generate(&params, &dir).unwrap();
    let bytes = std::fs::read(dir.join("ingress.bin")).unwrap();
    let all: Vec<WireRecord> = bytes.as_chunks::<128>().0.iter().map(record::from_bytes).collect();
    let limit = all.iter().position(|r| r.status_flag == status::NORMAL && r.category_code == 6).unwrap() as u64;
    let after = barriers(&all).into_iter().find(|(_, at)| *at > limit).unwrap().0;
    (dir, after)
}

// @spec NC-GYM-CARD-PROOF-1316
#[test]
fn a_life_with_a_record_is_not_held_to_the_numbers_of_the_whole_stream() {
    // Version 4 past the first limit, then version 5: a dead letter that the whole stream at version 5 does not have.
    for (record, exit) in [(true, 0), (false, 1)] {
        let edited = (directory(&format!("numbers-edited-{record}"), &example("Y1")).0, 39);
        for (dir, after) in [edited, well_formed(&format!("numbers-well-formed-{record}"))] {
            let told_to = |args: LifeArgs| LifeArgs { life_record: args.life_record.clone().filter(|_| record), ..args }.command(Path::new(EXE)).output().unwrap();
            let end = told_to(life(&dir, 4, Some(after), "finish"));
            assert_eq!(ended(&end), Some(0), "{}", told(&end));
            let end = told_to(life(&dir, 5, None, "finish"));
            assert_eq!(ended(&end), Some(exit), "record {record}, {}: {}", dir.display(), told(&end));
        }
    }
    // The other end checks stay: a second line for an epoch in `epochs.tsv` that says something else is found.
    let (dir, _) = directory("numbers-other-checks", &example("Y1"));
    recorded(&life(&dir, 4, Some(39), "finish"));
    let tsv = std::fs::read_to_string(dir.join("epochs.tsv")).unwrap();
    let line = tsv.lines().find(|line| line.starts_with("epoch\t") && line.split('\t').nth(3) == Some("7")).unwrap();
    let mut fields: Vec<&str> = line.split('\t').collect();
    fields[5] = "9";
    std::fs::write(dir.join("epochs.tsv"), format!("{tsv}{}\n", fields.join("\t"))).unwrap();
    let (end, _) = recorded(&life(&dir, 5, None, "finish"));
    assert_eq!(ended(&end), Some(1), "{}", told(&end));
    assert!(told(&end).contains("epochs.tsv, epoch 7"), "{}", told(&end));
}

fn card_year(line: &str, dir: &Path) -> Output {
    Command::new(EXE).arg("run").arg("--dir").arg(dir).args(line.split_whitespace()).output().unwrap()
}

// @spec NC-GYM-CARD-PROOF-692
#[test]
fn a_kill_run_takes_no_unchecked_change() {
    let (dir, _) = directory("unchecked-kill-run", &example("Y1"));
    let before = tree(&dir);
    for kills in ["--kill-seed 1", "--kill-seed 1 --kills 2", "--kill-at commit:2:9:-@4/b7/r2/v1+0,0,0x0000000000000000"] {
        for line in [format!("--unchecked-change {kills}"), format!("{kills} --unchecked-change")] {
            let end = card_year(&line, &dir);
            assert_eq!(ended(&end), Some(64), "{line}: {}", told(&end));
            assert!(told(&end).contains("--unchecked-change"), "{line}: {}", told(&end));
            assert_eq!(tree(&dir), before, "{line}");
        }
    }
}

/// An answer to a request of the example Y15: done, or refused with this code name.
type Answer = Option<&'static str>;

// @spec NC-GYM-CARD-PROOF-1311
#[test]
fn run_and_life_answer_each_request_of_the_example_y15_and_a_refusal_changes_no_file() {
    let y1 = example("Y1");
    let at = barriers(&y1.records);
    let (version, usage): (Answer, Answer) = (Some("CARD-E-VERSION"), Some("NC-E-USAGE"));
    let mut longer = y1.clone();
    let end = *y1.records.last().unwrap();
    longer.records.push(record::checkpoint(62, end.timestamp_ns));
    // The same with the end that every stream has to have, so that only the barrier is wrong.
    let mut ended_twice = longer.clone();
    ended_twice.records.push(end);
    // A `LIMIT_SET` at 20 January 09:00 whose CRC is wrong: behind the TICK of that hour, which is epoch 20 and nine more.
    let mut damaged = y1.clone();
    let limit = *y1.records.iter().find(|r| r.status_flag == status::NORMAL && r.category_code == 6).unwrap();
    let noon = 9 * 3_600 * 1_000_000_000 + y1.records[at[&20] as usize].timestamp_ns;
    let place = y1.records.iter().position(|r| r.timestamp_ns > noon).unwrap();
    damaged.records.insert(place, WireRecord { timestamp_ns: noon, record_crc32: !limit.record_crc32, ..limit });
    // The stream, the epoch the run has committed before, the version, the epoch, unchecked, and the answer.
    type Row<'a> = (&'a EdgeStream, Option<u64>, Option<u32>, Option<u64>, bool, Answer);
    let rows: [Row; 14] = [
        (&y1, None, Some(4), Some(39), false, version),
        (&y1, None, Some(4), Some(39), true, None),
        (&y1, None, Some(4), Some(62), false, version),
        (&y1, None, Some(4), Some(62), true, version),
        (&y1, None, Some(4), None, false, version),
        // The stream does not end as one has to, which is looked at before what it allows.
        (&longer, None, Some(4), Some(62), false, Some("CARD-E-STREAM-END")),
        (&ended_twice, None, Some(4), Some(62), false, version),
        (&damaged, None, Some(4), Some(38), false, version),
        (&damaged, None, Some(4), Some(20), false, None),
        (&y1, Some(38), Some(4), Some(37), false, usage),
        (&y1, Some(38), Some(4), Some(38), false, None),
        (&y1, None, Some(3), Some(38), false, version),
        (&y1, None, None, None, false, None),
        (&y1, None, Some(3), Some(38), true, version),
    ];
    for (n, (stream, committed, apply, stop, unchecked, answer)) in rows.into_iter().enumerate() {
        for by_life in [false, true] {
            let what = format!("row {n}, life {by_life}");
            let (dir, _) = directory(&format!("y15-{n}-{by_life}"), stream);
            if let Some(epoch) = committed {
                assert_eq!(ended(&recorded(&life(&dir, 4, Some(epoch), "finish")).0), Some(0));
            }
            let before = tree(&dir);
            let end = if by_life {
                let asked = life(&dir, if apply == Some(4) { 4 } else { 5 }, stop, "finish");
                LifeArgs { apply_rules: apply, unchecked_change: unchecked, life_record: None, ..asked }.command(Path::new(EXE)).output().unwrap()
            } else {
                let flag = |name: &str, value: Option<u64>| value.map_or(String::new(), |v| format!(" {name} {v}"));
                let line = flag("--apply-rules", apply.map(u64::from)) + &flag("--stop-at-epoch", stop) + if unchecked { " --unchecked-change" } else { "" };
                card_year(&line, &dir)
            };
            let Some(code) = answer else {
                assert_eq!(ended(&end), Some(0), "{what}: {}", told(&end));
                let newest = image::newest(&dir).unwrap().unwrap().1;
                assert_eq!(newest.header.epoch_id, stop.unwrap_or(61), "{what}");
                // Where the run stands at the barrier already, no record is applied.
                assert!(committed.is_none() || tree(&dir) == before, "{what}");
                continue;
            };
            assert_eq!(ended(&end), Some(if code == "CARD-E-STREAM-END" { 65 } else { 64 }), "{what}: {}", told(&end));
            // The command line alone shows that an epoch is missing, and is refused before the engine is asked.
            let by_the_line = !by_life && stop.is_none();
            assert!(told(&end).contains(if by_the_line { "--stop-at-epoch" } else { code }), "{what}: {}", told(&end));
            assert_eq!(tree(&dir), before, "{what}");
        }
    }
}

/// Tasks of a process that stands at a position, with one operator in each stage: the stages and the thread that waits for them.
fn tasks_of(dir: &Path, version: u32, partition: &str) -> usize {
    let paused = LifeArgs {
        plan: Plan::parse(&format!("finish@{partition}/b1/r1/v0+0,0,0x0000000000000000")).unwrap(),
        life_record: None,
        pause_at: Some(3),
        keep_images: None,
        ..life(dir, version, None, "finish")
    };
    let mut process = paused.command(Path::new(EXE)).stdout(Stdio::null()).spawn().unwrap();
    while !dir.join("paused").exists() {
        assert!(process.try_wait().unwrap().is_none(), "ended before the pause");
        std::thread::sleep(std::time::Duration::from_millis(1));
    }
    let tasks = std::fs::read_dir(format!("/proc/{}/task", process.id())).unwrap().count();
    process.kill().unwrap();
    process.wait().unwrap();
    tasks
}

// @spec NC-GYM-CARD-PROOF-1303
#[test]
fn a_life_of_the_version_before_has_three_operators_and_one_of_version_5_has_four() {
    let d = scratch("operators");
    let manifest = generate(&WorldParams::limits(), &d.join("stream")).unwrap();
    assert_eq!(manifest, Manifest::read(&d.join("stream/ingress.manifest")).unwrap());
    let fresh = |name: &str| {
        let dir = d.join(name);
        std::fs::create_dir(&dir).unwrap();
        for file in ["ingress.bin", "ingress.manifest"] {
            std::fs::copy(d.join("stream").join(file), dir.join(file)).unwrap();
        }
        dir
    };
    assert_eq!(tasks_of(&fresh("three"), 4, "1,1,1"), 1 + 3);
    assert_eq!(tasks_of(&fresh("four"), 5, "1,1,1,1"), 1 + 4);
    for (version, partition) in [(4, "1,1,1,1"), (5, "1,1,1")] {
        let dir = fresh(&format!("refused-{version}"));
        let args = LifeArgs { plan: Plan::parse(&format!("finish@{partition}/b1/r1/v0+0,0,0x0000000000000000")).unwrap(), life_record: None, ..life(&dir, version, None, "finish") };
        let end = args.command(Path::new(EXE)).output().unwrap();
        assert_eq!(ended(&end), Some(64), "{version}: {}", told(&end));
        assert!(told(&end).contains("operators"), "{version}: {}", told(&end));
    }
}

#[path = "proof-change/comparison.rs"]
mod comparison;
#[path = "proof-change/judge.rs"]
mod judged;
#[path = "proof-change/year.rs"]
mod year;
