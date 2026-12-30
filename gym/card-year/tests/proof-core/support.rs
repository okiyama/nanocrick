// lane: proof-core
//! What the tests of the lane share: scratch directories, the binary, images and manifests built by hand.
use nanocrick::abi::bytemuck;
use nanocrick::savepoint::{self, CommitHeader};
use nanocrick::{StateTable, WireRecord};
use nc_gym_card::proof::epochs::{EpochLine, Mark};
use nc_gym_card::world::{ActivityClass, Category, Derivation, LimitBand, Manifest, RecordCounts, Rules, WorldCounts, WorldParams};
use sha2::{Digest, Sha256};
use std::collections::BTreeMap;
use std::ffi::OsStr;
use std::fs::File;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::sync::mpsc;
use std::time::Duration;

pub const EXE: &str = env!("CARGO_BIN_EXE_card-year");
/// The state profile of the card year (`card-year-design.md` §4).
pub const PROFILE: u16 = 0x8020;

/// A new, empty directory of this name.
pub fn scratch(name: &str) -> PathBuf {
    let d = Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("proof-core-{name}"));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    d
}

/// The lines of a manifest before its last one, `identity`.
pub fn unstated(manifest: &str) -> &str {
    let (lines, last) = manifest.split_at(manifest.trim_end().rfind('\n').unwrap() + 1);
    assert!(last.starts_with("identity = "), "{last}");
    lines
}

/// The SHA-256 of a manifest's lines before the last one.
pub fn stream_identity(manifest: &[u8]) -> [u8; 32] {
    sha256(unstated(std::str::from_utf8(manifest).unwrap()).as_bytes())
}

/// A manifest changed by `change`, with the line `identity` that belongs to the changed lines.
pub fn restated(manifest: &str, change: impl Fn(&str) -> String) -> String {
    let lines = change(unstated(manifest));
    assert_ne!(lines, unstated(manifest));
    let hex: String = sha256(lines.as_bytes()).iter().map(|b| format!("{b:02x}")).collect();
    format!("{lines}identity = {hex}\n")
}

/// How a command ended.
#[derive(Debug)]
pub struct Ended {
    /// `None`: killed by a signal.
    pub code: Option<i32>,
    pub out: String,
    pub err: String,
}

impl Ended {
    pub fn last_error_line(&self) -> &str {
        self.err.lines().last().unwrap_or("")
    }
    /// The failed checks of the command, one text each, in the order printed.
    pub fn failed(&self) -> Vec<&str> {
        self.err.lines().filter_map(|l| l.strip_prefix("failed: ")).collect()
    }
    /// The one stdout line with this label, without the label and its padding.
    pub fn line(&self, label: &str) -> &str {
        line_of(&self.out, label)
    }
}

/// The one line of a text with this label, without the label and its padding.
pub fn line_of<'a>(text: &'a str, label: &str) -> &'a str {
    let mut found = text.lines().filter(|l| l.split(' ').next() == Some(label));
    let line = found.next().unwrap_or_else(|| panic!("no line {label} in:\n{text}"));
    assert!(found.next().is_none(), "two lines {label} in:\n{text}");
    line[label.len()..].trim_start()
}

/// Runs a command to its end. A command that waits for something is a failure, not a hang.
pub fn finish(cmd: &mut Command) -> Ended {
    let f = nc_conformance::cell::run_limited(cmd, Some(Duration::from_secs(300))).unwrap();
    Ended { code: f.status.code(), out: String::from_utf8(f.stdout).unwrap(), err: f.stderr }
}

/// `card-year` with these arguments in this working directory.
pub fn card_year<S: AsRef<OsStr>>(cwd: &Path, args: &[S]) -> Ended {
    finish(Command::new(EXE).args(args).current_dir(cwd))
}

/// `card-year` with arguments separated by spaces, `{}` standing for `dir`.
pub fn on_dir(dir: &Path, line: &str) -> Ended {
    let args: Vec<String> = line.split(' ').map(|a| a.replace("{}", dir.to_str().unwrap())).collect();
    card_year(dir.parent().unwrap(), &args)
}

/// Every path below a directory with what it holds: file bytes, `None` for a directory.
pub type Tree = BTreeMap<PathBuf, Option<Vec<u8>>>;

pub fn tree(dir: &Path) -> Tree {
    fn walk(root: &Path, at: &Path, into: &mut Tree) {
        for entry in std::fs::read_dir(at).unwrap() {
            let path = entry.unwrap().path();
            let name = path.strip_prefix(root).unwrap().to_path_buf();
            if path.is_dir() && !path.is_symlink() {
                into.insert(name, None);
                walk(root, &path, into);
            } else {
                into.insert(name, Some(std::fs::read(&path).unwrap()));
            }
        }
    }
    let mut t = Tree::new();
    if dir.exists() {
        walk(dir, dir, &mut t);
    }
    t
}

/// The tree without empty lock files, the one addition a refusal may make (`proof-design.md` §2.1).
pub fn tree_but_locks(dir: &Path) -> Tree {
    let lock = |p: &Path| p == Path::new("lock") || p == Path::new("command.lock");
    tree(dir).into_iter().filter(|(p, bytes)| !(lock(p) && bytes.as_deref() == Some(&[]))).collect()
}

/// Asserts that a directory does not exist or holds an empty `command.lock` and nothing else.
pub fn assert_left_empty(dir: &Path, what: &str) {
    let t = tree(dir);
    assert!(t.is_empty() || t == Tree::from([(PathBuf::from("command.lock"), Some(vec![]))]), "{what} left {:?}", t.keys());
}

pub fn copy_tree(from: &Path, to: &Path) {
    let _ = std::fs::remove_dir_all(to);
    std::fs::create_dir_all(to).unwrap();
    for (path, bytes) in tree(from) {
        match bytes {
            None => std::fs::create_dir_all(to.join(path)).unwrap(),
            Some(b) => std::fs::write(to.join(path), b).unwrap(),
        }
    }
}

/// A lock file held by the test. It unlocks when dropped: a child process that another test of this binary is starting
/// holds a copy of every open handle until it runs its own program, so closing the handle alone can leave the file
/// locked for a moment (B-016).
pub struct Held(File);

impl Drop for Held {
    fn drop(&mut self) {
        self.0.unlock().unwrap();
    }
}

/// Opens (and creates) a lock file and locks it, as another process would.
pub fn hold(path: &Path) -> Held {
    let f = File::options().create(true).truncate(false).write(true).open(path).unwrap();
    f.try_lock().unwrap();
    Held(f)
}

/// Whether someone else holds the lock on this file. A missing file is held by nobody.
pub fn is_held(path: &Path) -> bool {
    let Ok(f) = File::options().write(true).open(path) else { return false };
    match f.try_lock() {
        // Unlocked as in [`Held`], so that the look itself keeps out no command that follows.
        Ok(()) => {
            f.unlock().unwrap();
            false
        }
        Err(e) => matches!(e, std::fs::TryLockError::WouldBlock),
    }
}

pub fn mkfifo(path: &Path) {
    assert!(Command::new("mkfifo").arg(path).status().unwrap().success());
}

/// A command stopped in the middle of its work: it has opened a FIFO in the place of one of its files, and gets
/// no further until the test's end of the FIFO is used. No timing is involved.
pub struct Stopped {
    pub child: Child,
    _fifo: File,
}

impl Stopped {
    /// `reads`: whether the command reads the FIFO, else it writes it.
    pub fn at_fifo(cmd: &mut Command, fifo: &Path, reads: bool) -> Stopped {
        let mut child = cmd.stdin(Stdio::null()).stdout(Stdio::piped()).stderr(Stdio::piped()).spawn().unwrap();
        let (tx, rx) = mpsc::channel();
        let path = fifo.to_path_buf();
        // Opening one end returns when the other end is opened.
        std::thread::spawn(move || tx.send(File::options().read(!reads).write(reads).open(path)));
        for _ in 0..6_000 {
            if let Ok(end) = rx.try_recv() {
                return Stopped { child, _fifo: end.unwrap() };
            }
            if child.try_wait().unwrap().is_some() {
                let o = child.wait_with_output().unwrap();
                panic!("ended before it opened {}: {:?}\n{}", fifo.display(), o.status, String::from_utf8_lossy(&o.stderr));
            }
            std::thread::sleep(Duration::from_millis(10));
        }
        let _ = child.kill();
        panic!("never opened {}", fifo.display());
    }
    /// A command stopped by `SIGSTOP` as soon as `seen` exists. One that ended before the signal came is no use; then
    /// `again` makes the next one.
    pub fn at_sight(mut again: impl FnMut() -> Command, seen: &Path) -> Child {
        for _ in 0..200 {
            let mut child = again().stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null()).spawn().unwrap();
            while !seen.exists() && child.try_wait().unwrap().is_none() {
                std::thread::yield_now();
            }
            let _ = Command::new("kill").args(["-STOP", &child.id().to_string()]).stderr(Stdio::null()).status().unwrap();
            if seen.exists() && child.try_wait().unwrap().is_none() {
                return child;
            }
            let _ = child.kill();
            child.wait().unwrap();
        }
        panic!("no command could be stopped at {}", seen.display());
    }
    /// Closes the test's end of the FIFO, unused, and waits for the command.
    pub fn go_on(self) -> Ended {
        drop(self._fifo);
        let o = self.child.wait_with_output().unwrap();
        let text = |bytes: Vec<u8>| String::from_utf8(bytes).unwrap();
        Ended { code: o.status.code(), out: text(o.stdout), err: text(o.stderr) }
    }
    /// `SIGKILL`.
    pub fn kill(mut self) {
        self.child.kill().unwrap();
        self.child.wait().unwrap();
    }
}

pub fn sha256(bytes: &[u8]) -> [u8; 32] {
    Sha256::digest(bytes).into()
}

pub fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

/// The records of a stream or sink file.
pub fn records(bytes: &[u8]) -> Vec<WireRecord> {
    bytes.chunks_exact(128).map(bytemuck::pod_read_unaligned).collect()
}

pub fn bytes_of(records: &[WireRecord]) -> Vec<u8> {
    records.iter().flat_map(|r| bytemuck::bytes_of(r).to_vec()).collect()
}

/// Offsets of a savepoint header that a test chooses.
#[derive(Clone, Copy)]
pub struct At {
    pub epoch: u64,
    pub ingress: u64,
    pub egress: u64,
    pub dlq: u64,
}

/// The bytes of a savepoint file, made by the engine, over a table with these slots set.
pub fn image_bytes(slot_count: u64, profile: u16, at: At, slots: &[(u32, [u8; 64])]) -> Vec<u8> {
    let table = StateTable::new(slot_count);
    for (id, bytes) in slots {
        table.write_slot(*id, bytes);
    }
    let header = CommitHeader {
        epoch_id: at.epoch,
        ingress_record_offset: at.ingress,
        egress_record_offset: at.egress,
        dlq_record_offset: at.dlq,
        barrier_timestamp_ns: 7,
        slab_write_offset: 0,
    };
    savepoint::image(&table, profile, &header)
}

/// An image of 3,000 slots, larger than a pipe holds, at this epoch.
pub fn plain_image(epoch: u64) -> Vec<u8> {
    image_bytes(3_000, PROFILE, At { epoch, ingress: 10 * epoch, egress: 2 * epoch, dlq: epoch }, &[(5, [epoch as u8; 64])])
}

/// Writes little-endian bytes into a slot.
pub fn put(slot: &mut [u8; 64], offset: usize, bytes: &[u8]) {
    slot[offset..offset + bytes.len()].copy_from_slice(bytes);
}

/// The 128 header bytes of [`epoch_line`]: the values of the line at their offsets (`NCSVPT.cpy`), one byte elsewhere.
fn header_of(epoch: u64) -> [u8; 128] {
    let mut header = [0xA0 | epoch as u8; 128];
    for (at, value) in [(32, epoch), (40, 10 * epoch), (48, 2 * epoch), (56, epoch)] {
        header[at..at + 8].copy_from_slice(&value.to_le_bytes());
    }
    header[64..96].fill(epoch as u8);
    header
}

/// An `epoch` line whose values all follow from the epoch id.
pub fn epoch_line(mark: Mark, life: u64, epoch: u64) -> EpochLine {
    EpochLine { mark, life, epoch_id: epoch, ingress: 10 * epoch, egress: 2 * epoch, dlq: epoch, state_root: [epoch as u8; 32], header: header_of(epoch) }
}

/// The text of [`epoch_line`], written out here by the form of `proof-design.md` §2.1.
pub fn epoch_text(mark: &str, life: u64, epoch: u64) -> String {
    let (root, header) = (format!("{epoch:02x}").repeat(32), hex(&header_of(epoch)));
    format!("epoch\t{mark}\t{life}\t{epoch}\t{}\t{}\t{epoch}\t{root}\t{header}\n", 10 * epoch, 2 * epoch)
}

/// Parameters of a small world: 3 accounts, 4 approvals each, 2028-01-01 to `days` days later. The slot plan is
/// WORLD 0, AUTH from 1, LEDGER from 4, STATEMENT from 7, APPROVAL after the statements.
pub fn small_params(days: u32) -> WorldParams {
    WorldParams {
        rules: Rules::V1,
        seed: 9,
        accounts: 3,
        start_date: 21_184,
        end_date: 21_184 + days - 1,
        settlement_period_s: 21_600,
        approvals_per_account: 4,
        issuers: 2,
        merchants: 5,
        limit_bands: vec![LimitBand { weight: 1, low: 50_000, high: 150_000 }],
        limit_step: 10_000,
        cycle_day_min: 1,
        cycle_day_max: 28,
        activity_classes: vec![ActivityClass { weight: 1, rate: 300 }],
        candidates_per_day: 24,
        hour_weights: vec![1; 24],
        burst_permille: 0,
        burst_size_min: 1,
        burst_size_max: 1,
        burst_gap_max_s: 1,
        categories: vec![Category { code: 5_411, weight: 1, low: 100, high: 200 }],
        submission_step_s: 900,
        clearing_lag_weights: vec![1],
        prompt_permille: 0,
        prompt_max_s: 600,
    }
}

/// A manifest with these parameters and derivation over this ingress. It promises `checkpoints` CHECKPOINTs and
/// 17 approved requests.
pub fn manifest(params: WorldParams, checkpoints: u64, derivation: Derivation, ingress: &[u8]) -> Manifest {
    let statements_per_account = if params.end_date - params.start_date < 31 { 1 } else { 2 };
    Manifest {
        generator_version: 1,
        slot_count: 1 + u64::from(params.accounts) * u64::from(2 + statements_per_account + params.approvals_per_account),
        statements_per_account,
        params,
        records: RecordCounts { total: ingress.len() as u64 / 128, checkpoint: checkpoints, ..RecordCounts::default() },
        world: WorldCounts { requests: 20, requests_expected_approved: 17, requests_expected_declined: 3, clearings: 11, clearings_beyond_range: 1, payments: 0, payments_beyond_range: 0, approvals_never_cleared: 0, limits_beyond_range: 0 },
        ingress_bytes: ingress.len() as u64,
        ingress_sha256: sha256(ingress),
        derivation,
    }
}
