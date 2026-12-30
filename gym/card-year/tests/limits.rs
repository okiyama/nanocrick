// lane: fix-limits
//! What `card-year` does when the system refuses it a standard output, memory, threads or a longer file
//! (`engine-specs.md`, *Start: memory and threads*; `proof-specs.md`, *Commands*). Limits are set by a shell around
//! the binary. A test that looks at the address space of its own process starts this test binary again.

use nanocrick::savepoint::{self, FsStorage};
use nanocrick::{FileSink, FileSource};
use nc_gym_card::limits::{check_limits, needed_bytes, MEMORY, THREADS};
use nc_gym_card::run::{assemble, check_inputs, files, Options, Seams, Topology};
use std::collections::BTreeMap;
use std::os::unix::process::ExitStatusExt;
use std::path::{Path, PathBuf};
use std::process::Command;

const EXE: &str = env!("CARGO_BIN_EXE_card-year");

/// 400,000 KiB of address space: enough for any run of `short` but one with a batch of 2^20 records.
const LITTLE_MEMORY: &str = "ulimit -v 400000";
const BIG_BATCH: [&str; 2] = ["--batch", "1048576"];
/// The sum for `short`, 1,609 slots, with that batch: a table of 26 pages, and 384 bytes for a record, twice.
const BIG_BATCH_BYTES: &str = "805412864";
/// Stacks of 10^9 bytes, of which 2,500,000 KiB hold two and not three.
const TWO_THREADS: &str = "export RUST_MIN_STACK=1000000000; ulimit -v 2500000";
const THREE_STAGES: [&str; 2] = ["--partition", "1,1,1"];

fn scratch(name: &str) -> PathBuf {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("limits-{name}"));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

#[derive(Debug)]
struct Ended {
    code: Option<i32>,
    signal: Option<i32>,
    out: String,
    err: String,
}

impl Ended {
    fn digest(&self) -> &str {
        assert_eq!(self.code, Some(0), "{self:?}");
        self.out.lines().last().and_then(|line| line.strip_prefix("digest ")).expect("a digest").trim()
    }
    #[track_caller]
    fn refused(&self, code: &str, words: &[&str]) {
        let last = self.err.lines().last().unwrap_or("");
        assert_eq!(self.code, Some(74), "{self:?}");
        assert!(last.contains(code) && words.iter().all(|word| last.contains(word)), "{code} {words:?} not in {last:?}");
    }
}

/// `card-year ARGS` in `at`, after the shell has run `before`, with `redirect` behind it. It leaves no core file.
fn shell(at: &Path, before: &str, args: &[&str], redirect: &str) -> Ended {
    let script = format!("{before}\nexec prlimit --core=1:1 \"$0\" \"$@\" {redirect}");
    let done = Command::new("bash").args(["-c", &script, EXE]).args(args).current_dir(at).output().unwrap();
    let text = |bytes: Vec<u8>| String::from_utf8_lossy(&bytes).into_owned();
    Ended { code: done.status.code(), signal: done.status.signal(), out: text(done.stdout), err: text(done.stderr) }
}

fn card_year(at: &Path, args: &[&str]) -> Ended {
    shell(at, ":", args, "")
}

/// Every file below `dir` with its bytes.
fn tree(dir: &Path) -> BTreeMap<PathBuf, Vec<u8>> {
    let mut found = BTreeMap::new();
    for entry in std::fs::read_dir(dir).unwrap() {
        let path = entry.unwrap().path();
        if path.is_dir() {
            found.extend(tree(&path));
        } else {
            found.insert(path.clone(), std::fs::read(&path).unwrap());
        }
    }
    found
}

fn names(dir: &Path) -> Vec<String> {
    tree(dir).into_keys().map(|path| path.strip_prefix(dir).unwrap().display().to_string()).collect()
}

/// A directory with the stream of `short` in `d`.
fn with_short(name: &str) -> PathBuf {
    let at = scratch(name);
    assert_eq!(card_year(&at, &["generate", "--fixture", "short", "--dir", "d"]).code, Some(0));
    at
}

/// The digest of `short` from a run without a limit.
fn reference(at: &Path) -> String {
    card_year(at, &["run", "--fixture", "short", "--dir", "reference"]).digest().to_owned()
}

// ---- memory and threads ----

// @spec NC-GYM-CARD-ENGINE-RUN-177, NC-GYM-CARD-ENGINE-RUN-178, NC-GYM-CARD-ENGINE-RUN-185, NC-GYM-CARD-PROOF-016, NC-GYM-CARD-PROOF-1032
#[test]
fn a_run_whose_memory_cannot_be_had_is_refused_with_the_bytes_it_needs_and_runs_once_the_limit_is_gone() {
    let at = with_short("memory");
    let run = [&["run", "--dir", "d"][..], &BIG_BATCH].concat();
    let before = tree(&at.join("d"));
    shell(&at, LITTLE_MEMORY, &run, "").refused(MEMORY, &[BIG_BATCH_BYTES, "allocator"]);
    let mut after = tree(&at.join("d"));
    assert_eq!(after.remove(&at.join("d/lock")), Some(vec![]));
    after.retain(|path, _| before.contains_key(path) || !path.ends_with("command.lock"));
    assert_eq!(after, before, "a refused start changes no file");
    assert_eq!(shell(&at, LITTLE_MEMORY, &["run", "--dir", "d"], "").digest(), reference(&at), "the limit holds a run with small batches");
    assert_eq!(card_year(&at, &[&run[..], &["--fresh"]].concat()).digest(), reference(&at));
}

// @spec NC-GYM-CARD-PROOF-1030, NC-GYM-CARD-PROOF-1031
#[test]
fn a_run_whose_memory_or_threads_cannot_be_had_is_refused_before_a_stream_is_generated() {
    let at = scratch("before-generation");
    let run = ["run", "--fixture", "short", "--dir"];
    shell(&at, LITTLE_MEMORY, &[&run[..], &["m"], &BIG_BATCH].concat(), "").refused(MEMORY, &[BIG_BATCH_BYTES]);
    assert_eq!(names(&at.join("m")), ["command.lock"]);
    shell(&at, TWO_THREADS, &[&run[..], &["t"], &THREE_STAGES].concat(), "").refused(THREADS, &["3 threads"]);
    assert_eq!(names(&at.join("t")), ["command.lock"]);
}

// @spec NC-GYM-CARD-PROOF-1030
#[test]
fn a_run_with_explicit_plans_is_checked_for_the_plan_with_the_most_stages_before_a_stream_is_generated() {
    let at = scratch("plans");
    let one = "source:1:0:-@3/b4096/r2/v0+0,0,0x0000000000000000";
    let three = "finish@1,1,1/b4096/r2/v0+0,0,0x0000000000000000";
    let run = ["run", "--fixture", "short", "--dir", "d", "--kill-at", one, "--kill-at", three];
    shell(&at, TWO_THREADS, &run, "").refused(THREADS, &["3 threads"]);
    assert_eq!(names(&at.join("d")), ["command.lock"]);
}

// The bigger batch stands in the first of two plans with as many stages.
// @spec NC-GYM-CARD-PROOF-1030
#[test]
fn of_two_plans_with_as_many_stages_the_first_is_the_one_checked() {
    let at = scratch("first-plan");
    let first = "source:1:0:-@3/b1048576/r2/v0+0,0,0x0000000000000000";
    let second = "finish@3/b4096/r2/v0+0,0,0x0000000000000000";
    shell(&at, LITTLE_MEMORY, &["run", "--fixture", "short", "--dir", "d", "--kill-at", first, "--kill-at", second], "").refused(MEMORY, &[BIG_BATCH_BYTES]);
    assert_eq!(names(&at.join("d")), ["command.lock"]);
}

// @spec NC-GYM-CARD-ENGINE-RUN-185, NC-GYM-CARD-ENGINE-RUN-045
#[test]
fn a_resume_is_checked_like_a_first_start_and_only_after_its_images_and_sinks() {
    let at = with_short("resume");
    card_year(&at, &["run", "--dir", "d"]).digest();
    let before = tree(&at.join("d"));
    let run = [&["run", "--dir", "d"][..], &BIG_BATCH].concat();
    shell(&at, LITTLE_MEMORY, &run, "").refused(MEMORY, &[BIG_BATCH_BYTES]);
    assert!(tree(&at.join("d")) == before, "a refused resume changed the directory");
    // What the restore would refuse comes before the memory, and a missing sink before that.
    std::fs::write(at.join("d/egress.bin"), b"").unwrap();
    let ended = shell(&at, LITTLE_MEMORY, &run, "");
    assert_eq!(ended.code, Some(65), "{ended:?}");
    assert!(ended.err.contains("NC-E-SINK-SHORT"), "{ended:?}");
    std::fs::remove_file(at.join("d/dlq.bin")).unwrap();
    let ended = shell(&at, LITTLE_MEMORY, &run, "");
    assert_eq!(ended.code, Some(65), "{ended:?}");
    assert!(ended.err.contains("CARD-E-SINK-MISSING"), "{ended:?}");
}

// @spec NC-GYM-CARD-PROOF-429
#[test]
fn a_fresh_start_whose_memory_or_threads_cannot_be_had_removes_nothing() {
    let at = with_short("fresh");
    let digest = card_year(&at, &["run", "--dir", "d"]).digest().to_owned();
    let before = tree(&at.join("d"));
    let fresh = ["run", "--dir", "d", "--fresh"];
    shell(&at, LITTLE_MEMORY, &[&fresh[..], &BIG_BATCH].concat(), "").refused(MEMORY, &[BIG_BATCH_BYTES]);
    assert!(tree(&at.join("d")) == before, "memory refused, and the directory now holds {:?}", names(&at.join("d")));
    shell(&at, TWO_THREADS, &[&fresh[..], &THREE_STAGES].concat(), "").refused(THREADS, &["3 threads"]);
    assert!(tree(&at.join("d")) == before, "threads refused, and the directory now holds {:?}", names(&at.join("d")));
    assert_eq!(card_year(&at, &fresh).digest(), digest);
}

// The limit holds two stacks of the size asked for, so only a check that has three threads alive at once is refused.
// @spec NC-GYM-CARD-ENGINE-RUN-180, NC-GYM-CARD-ENGINE-RUN-181, NC-GYM-CARD-ENGINE-RUN-185, NC-GYM-CARD-PROOF-1032
#[test]
fn a_run_that_cannot_have_all_its_threads_at_once_is_refused_and_one_that_can_runs() {
    let at = with_short("threads");
    let run = [&["run", "--dir", "d"][..], &THREE_STAGES].concat();
    shell(&at, TWO_THREADS, &run, "").refused(THREADS, &["3 threads", "os error"]);
    assert_eq!(shell(&at, TWO_THREADS, &["run", "--dir", "d", "--partition", "2,1"], "").digest(), reference(&at));
    assert_eq!(card_year(&at, &[&run[..], &["--fresh"]].concat()).digest(), reference(&at));
}

// 1,500,000 KiB hold the memory of the big batch or a stack of 10^9 bytes, and not both.
// @spec NC-GYM-CARD-ENGINE-RUN-182
#[test]
fn the_threads_are_tried_while_the_memory_is_still_reserved() {
    let at = with_short("both");
    let limit = "export RUST_MIN_STACK=1000000000; ulimit -v 1500000";
    shell(&at, limit, &[&["run", "--dir", "d"][..], &BIG_BATCH].concat(), "").refused(THREADS, &["1 thread"]);
}

// @spec NC-GYM-CARD-ENGINE-RUN-178, NC-GYM-CARD-ENGINE-RUN-179
#[test]
fn a_need_beyond_any_address_space_is_refused_with_its_exact_number_and_without_a_panic() {
    // The two images: 2 × (4,096 + 64 × (2^64 − 1), rounded up, + 32 bytes for each of 2^54 chunks).
    let images = 2 * (4_096 + (1u128 << 70) + (1u128 << 59));
    assert_eq!(needed_bytes(u64::MAX, &Topology::default()), images);
    let refused = check_limits(u64::MAX, &Topology::default()).unwrap_err();
    assert_eq!((refused.code, refused.exit_code), (MEMORY, 74));
    assert!(refused.detail.contains(&images.to_string()), "{}", refused.detail);
    let sizes = Topology { partition: Some(vec![]), batch_size: Some(usize::MAX), ring_capacity: Some(usize::MAX), verify_ownership: false };
    let _ = check_limits(u64::MAX, &sizes);
}

// ---- in a process of its own ----

/// Which part a child of this binary plays.
const PART: &str = "CARD_YEAR_LIMITS_PART";

/// Runs [`the_part_of_a_child`] alone in a process with one allocation arena, in `at`.
fn child(part: &str, at: &Path) {
    let done = Command::new(std::env::current_exe().unwrap())
        .args(["--exact", "the_part_of_a_child", "--nocapture", "--test-threads=1"])
        .envs([(PART, part), ("MALLOC_ARENA_MAX", "1")])
        .env_remove("RUST_MIN_STACK")
        .current_dir(at)
        .output()
        .unwrap();
    let text = String::from_utf8_lossy(&done.stdout);
    assert!(done.status.success() && text.contains("part played"), "{part}: {text}\n{}", String::from_utf8_lossy(&done.stderr));
}

/// A line of `/proc/self/status` in bytes.
fn memory(line: &str) -> u128 {
    let status = std::fs::read_to_string("/proc/self/status").unwrap();
    let value = status.lines().find_map(|l| l.strip_prefix(line)?.strip_prefix(':')).unwrap();
    value.trim().strip_suffix(" kB").unwrap().parse::<u128>().unwrap() * 1024
}

#[test]
fn the_part_of_a_child() {
    match std::env::var(PART).as_deref() {
        Err(_) => return,
        Ok("bound") => measure_a_run(),
        Ok("give-back") => check_many_times(),
        Ok("allocator") => allocate_after_a_check(),
        Ok(other) => panic!("no part is called {other}"),
    }
    println!("part played");
}

/// `B Q PARTITION` in the file `settings`; the stream in `d`. The pipeline and the export run without the check.
fn measure_a_run() {
    let settings = std::fs::read_to_string("settings").unwrap();
    let numbers = |text: &str| -> Vec<usize> { text.split(',').map(|n| n.parse().unwrap()).collect() };
    let [batch, ring, partition] = [0, 1, 2].map(|i| settings.split(' ').nth(i).map(numbers).unwrap());
    let stages = partition.len() as u128;
    let topology = Topology { partition: Some(partition), batch_size: Some(batch[0]), ring_capacity: Some(ring[0]), verify_ownership: false };
    let options = Options { topology, ..Options::default() };
    let dir = Path::new("d");
    let manifest = check_inputs(dir, &options).unwrap();
    let seams = Seams {
        source: FileSource::open(&dir.join(files::INGRESS)).unwrap(),
        egress: FileSink::open_lazy(&dir.join(files::EGRESS)).unwrap(),
        dlq: FileSink::open_lazy(&dir.join(files::DLQ)).unwrap(),
        storage: FsStorage,
    };
    let before = memory("VmSize");
    let base = dir.join(files::SAVEPOINT_BASE);
    assemble(&manifest, &options, &base, seams, Ok).unwrap().run().unwrap();
    savepoint::export(&base, Path::new("export.bin")).unwrap();
    // The stacks are the threads' part of the check and no part of the sum.
    let allocated = memory("VmPeak") - before - stages * (2 << 20);
    let needed = needed_bytes(manifest.params.slot_count(), &options.topology);
    assert!(needed > 0, "the sum counts nothing");
    assert!(needed <= allocated, "the sum asks for {needed} bytes and the run allocated {allocated}");
}

// @spec NC-GYM-CARD-ENGINE-RUN-184
#[test]
fn the_sum_is_never_above_what_a_completed_run_has_allocated() {
    let short = with_short("bound-short");
    let table = scratch("bound-table");
    let world = ["generate", "--accounts", "16", "--approvals-per-account", "4095", "--end-date", "2028-01-01", "--dir", "d"];
    assert_eq!(card_year(&table, &world).code, Some(0));
    for (at, settings) in [(&short, "4096 1024 3"), (&short, "1048576 1024 3"), (&short, "262144 1048576 1,1,1"), (&table, "16 1024 3")] {
        std::fs::write(at.join("settings"), settings).unwrap();
        for file in [files::IMAGE_A, files::IMAGE_B, files::EGRESS, files::DLQ] {
            let _ = std::fs::remove_file(at.join("d").join(file));
        }
        child("bound", at);
    }
}

/// 2^25 slots ask for 4 GiB. Two thousand checks would fill the address space if one of them kept anything.
fn check_many_times() {
    let (size, resident) = (memory("VmSize"), memory("VmHWM"));
    let three = Topology { partition: Some(vec![1, 1, 1]), ..Topology::default() };
    assert!(needed_bytes(1 << 25, &three) >= 1 << 32);
    for _ in 0..2_000 {
        check_limits(1 << 25, &three).unwrap();
    }
    assert!(memory("VmPeak") >= size + (1 << 32), "the memory was never reserved");
    assert!(memory("VmSize") < size + (1 << 30), "memory was kept");
    assert!(memory("VmHWM") < resident + (64 << 20), "the reservation was written to");
    // A joined thread leaves the process a moment after the join.
    let threads = || std::fs::read_dir("/proc/self/task").unwrap().count();
    assert!((0..1_000).any(|_| threads() <= 2 || { std::thread::yield_now(); false }), "{} threads are left", threads());
}

// @spec NC-GYM-CARD-ENGINE-RUN-183, NC-GYM-CARD-ENGINE-RUN-186
#[test]
fn the_check_gives_back_what_it_took_and_writes_to_none_of_it() {
    child("give-back", &scratch("give-back"));
}

/// glibc maps a large block on its own and gives it back when it is freed. A freed block of up to 32 MiB makes it
/// take later ones up to that size from the heap, where a small block behind them keeps them from being given back.
fn allocate_after_a_check() {
    let topology = Topology { batch_size: Some(1 << 15), ..Topology::default() };
    assert!((24 << 20..32 << 20).contains(&needed_bytes(1, &topology)));
    check_limits(1, &topology).unwrap();
    let size = memory("VmSize");
    let large: Vec<u8> = Vec::with_capacity(16 << 20);
    let behind: Vec<Vec<u8>> = (0..8).map(|_| Vec::with_capacity(100 << 10)).collect();
    std::hint::black_box((&large, &behind));
    drop(large);
    assert!(memory("VmSize") < size + (8 << 20), "the freed block stays with the process");
}

// @spec NC-GYM-CARD-ENGINE-RUN-183
#[test]
fn the_check_does_not_change_how_the_allocator_gives_back_later_blocks() {
    child("allocator", &scratch("allocator"));
}

// ---- standard output ----

const READ_ONLY: &str = "1</dev/null";

// @spec NC-GYM-CARD-PROOF-1025, NC-GYM-CARD-PROOF-1026
#[test]
fn every_command_whose_standard_output_cannot_be_written_ends_with_74_and_touches_no_file() {
    let at = with_short("read-only");
    card_year(&at, &["run", "--dir", "d"]).digest();
    let before = tree(&at);
    let plan = "finish@3/b4096/r2/v0+0,0,0x0000000000000000";
    let commands: [&[&str]; 15] = [
        &[],
        &["help"],
        &["check-stream", "d"],
        &["export", "d"],
        &["report", "summary", "d"],
        &["check", "d"],
        &["compare", "d"],
        &["generate", "--fixture", "short", "--dir", "new"],
        &["mutate", "--from", "d", "--dir", "new", "--mutation", "corrupt_record:1", "--mutation-seed", "0000000000000001"],
        &["run", "--fixture", "short", "--dir", "new"],
        &["run", "--dir", "d", "--kill-seed", "7", "--kills", "1"],
        &["attack", "determinism", "--scale", "fast", "--case", "none"],
        &["measure", "--results", "none.md", "--wait", "0"],
        &["life", "d", "--plan", plan],
        &["timed-life", "--dir", "d", "--split-at", "1", "--report", "r"],
    ];
    for command in commands {
        let ended = shell(&at, ":", command, READ_ONLY);
        assert_eq!(ended.code, Some(74), "{command:?}: {ended:?}");
        ended.refused("NC-E-IO", &["standard output"]);
        assert!(tree(&at) == before, "{command:?} changed the files: {:?}", names(&at));
    }
    assert_eq!(shell(&at, ":", &["run", "--fixture", "short", "--dir", "new"], ">/dev/full").code, Some(74));
    assert!(tree(&at) == before, "standard output full: {:?}", names(&at));
}

// @spec NC-GYM-CARD-PROOF-1027
#[test]
fn a_usage_error_found_before_a_file_is_touched_ends_with_64_whatever_standard_output_is() {
    let at = scratch("usage-first");
    let commands: [&[&str]; 8] = [
        &["nothing"],
        &["run", "--accounts", "0", "--dir", "new"],
        &["generate", "--accounts", "0", "--dir", "new"],
        &["run", "--partition", "2,2", "--dir", "new"],
        &["run", "--kill-seed", "7", "--kills", "10001", "--dir", "new"],
        &["mutate", "--from", "a", "--dir", "a", "--mutation", "corrupt_record:1", "--mutation-seed", "0000000000000001"],
        &["mutate", "--from", "a", "--dir", "b", "--mutation", "nothing:1", "--mutation-seed", "0000000000000001"],
        &["run", "--fixture", "nothing", "--dir", "new"],
    ];
    for command in commands {
        let ended = shell(&at, ":", command, READ_ONLY);
        assert_eq!(ended.code, Some(64), "{command:?}: {ended:?}");
    }
    assert_eq!(std::fs::read_dir(&at).unwrap().count(), 0);
}

// @spec NC-GYM-CARD-PROOF-1029
#[test]
fn a_command_whose_output_is_discarded_or_was_closed_ends_as_if_it_were_read() {
    let at = with_short("discarded");
    for redirect in [">/dev/null", "1<>/dev/null", ">&-"] {
        assert_eq!(shell(&at, ":", &["run", "--dir", "d", "--fresh"], redirect).code, Some(0), "run {redirect}");
        assert!(at.join("d/digest.txt").exists());
        assert_eq!(shell(&at, ":", &["check", "d"], redirect).code, Some(0), "check {redirect}");
        assert_eq!(shell(&at, ":", &["check", "nowhere"], redirect).code, Some(66), "check of nothing {redirect}");
    }
}

// @spec NC-GYM-CARD-PROOF-1028
#[test]
fn a_run_whose_reader_has_gone_writes_its_digest_and_ends_with_74() {
    let at = with_short("no-reader");
    // The reader is gone before the command starts.
    let ended = shell(&at, "exec 7> >(:); wait $!", &["run", "--dir", "d"], ">&7");
    ended.refused("NC-E-IO", &["standard output"]);
    assert!(std::fs::read_to_string(at.join("d/digest.txt")).unwrap().contains(&reference(&at)));
}

// ---- a limit on the size of a file ----

// @spec NC-GYM-CARD-PROOF-1033
#[test]
fn a_run_ended_by_a_file_size_limit_gives_the_reference_digest_once_the_limit_is_gone() {
    let at = with_short("file-size");
    // 25 is SIGXFSZ. An image of `short` has 112 KiB.
    assert_eq!(shell(&at, "ulimit -f 100", &["run", "--dir", "d"], "").signal, Some(25));
    assert!(!at.join("d/digest.txt").exists());
    assert_eq!(card_year(&at, &["run", "--dir", "d"]).digest(), reference(&at));
}
