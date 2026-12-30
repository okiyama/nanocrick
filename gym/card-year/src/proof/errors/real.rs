// lane: proof-errors
//! The two groups of `attack errors` over real files: a file size limit and `/dev/full` (`proof-design.md` §6.6).

use super::cases::Reference;
use super::files::Kind;
use super::judge::{ADAPTER, LIMIT_FAILS, LIMIT_RECOVERS};
use crate::proof::check::io_error;
use crate::proof::common::hex;
use crate::proof::determinism::empty_dir;
use crate::proof::digest::digest;
use crate::proof::rundir::{process::run_limited, DIGEST};
use crate::proof::sim::cases::epoch_id;
use crate::proof::sim::judge::NO_HANG;
use crate::proof::sim::runner::SweepStream;
use crate::proof::sim::tally::{or_ended, CaseResult};
use crate::proof::{ProofError, SuiteContext};
use crate::run::{files, start, Expected, NoWrappers, Options, Topology};
use nanocrick::savepoint::{OpenMode, Storage};
use nanocrick::{NcError, Sink, WireRecord};
use nc_abi::bytemuck::{self, Zeroable};
use std::io::ErrorKind;
use std::ops::Range;
use std::path::Path;
use std::process::Command;
use std::sync::mpsc;
use std::time::Duration;

/// What the ids of the cases over the device begin with.
pub(super) const DEV_FULL: &str = "dev-full";

/// `ulimit -f` counts units of so many bytes.
pub const LIMIT_UNIT: u64 = 512;

/// What the limit strikes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LimitAt {
    /// The first image of an empty directory.
    Image,
    /// A push to egress after the middle epoch.
    Egress,
}

impl LimitAt {
    /// Both.
    pub const ALL: [LimitAt; 2] = [LimitAt::Image, LimitAt::Egress];
    /// `<stream>:limit:image` or `<stream>:limit:egress`.
    pub fn id(self, stream: &str) -> String {
        format!("{stream}:limit:{}", if self == LimitAt::Image { "image" } else { "egress" })
    }
}

/// A limit in bytes that lies inside one of these pushes, at least one record from either end; `None` when none has room
/// for one (PROOF-1112).
// @spec NC-GYM-CARD-PROOF-1112
pub fn egress_limit(pushes: &[Range<u64>]) -> Option<u64> {
    pushes.iter().find_map(|push| {
        let limit = (push.start + 128).div_ceil(LIMIT_UNIT) * LIMIT_UNIT;
        (limit + 128 <= push.end).then_some(limit)
    })
}

/// What a command left behind.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LimitSeen {
    pub exit: Option<i32>,
    pub stdout: String,
    pub stderr: String,
    /// The text of `digest.txt`, when there is one.
    pub digest_file: Option<String>,
    /// The length of `egress.bin`.
    pub egress_bytes: u64,
}

/// Enters `limit-fails`. `limit` is in bytes.
// @spec NC-GYM-CARD-PROOF-951, NC-GYM-CARD-PROOF-1112
pub fn judge_limited(at: LimitAt, limit: u64, seen: &LimitSeen, result: &mut CaseResult) {
    let names: &[&str] = if at == LimitAt::Image { &[files::IMAGE_A, files::IMAGE_B] } else { &[files::EGRESS] };
    let named = seen.stderr.contains("NC-E-IO") && names.iter().any(|name| seen.stderr.contains(name));
    let ends_at_limit = at == LimitAt::Image || seen.egress_bytes == limit;
    let holds = seen.exit == Some(74) && named && printed_digest(&seen.stdout).is_none() && seen.digest_file.is_none() && ends_at_limit;
    result.check(LIMIT_FAILS, holds, || format!("required exit 74, NC-E-IO naming one of {names:?}, no digest, and for egress a file of {limit} bytes; found {seen:?}"));
}

/// The digest in a printed text.
fn printed_digest(text: &str) -> Option<&str> {
    text.lines().rev().find_map(|line| line.trim_start().strip_prefix("digest ")).map(str::trim)
}

/// Enters `limit-recovers`.
// @spec NC-GYM-CARD-PROOF-952
pub fn judge_unlimited(digest: &[u8; 32], seen: &LimitSeen, result: &mut CaseResult) {
    let digest = hex(digest);
    let holds = seen.exit == Some(0) && printed_digest(&seen.stdout) == Some(&digest) && seen.digest_file.as_deref().and_then(printed_digest) == Some(&digest);
    result.check(LIMIT_RECOVERS, holds, || format!("required exit 0 with the digest {digest}, found {seen:?}"));
}

/// Runs the command under the limit and again without it.
// @spec NC-GYM-CARD-PROOF-951, NC-GYM-CARD-PROOF-952, NC-GYM-CARD-PROOF-1112
pub fn run_limit_case(context: &SuiteContext, stream: &SweepStream, reference: &Reference, at: LimitAt, limit: Duration) -> CaseResult {
    let id = at.id(&stream.name);
    let ended = |why| CaseResult { id: id.clone(), error: Some(why), ..CaseResult::default() };
    or_ended(|| under_limit(context, stream, reference, at, limit).unwrap_or_else(|e| ended(e.to_string())), ended)
}

fn under_limit(context: &SuiteContext, stream: &SweepStream, reference: &Reference, at: LimitAt, limit: Duration) -> Result<CaseResult, ProofError> {
    let id = at.id(&stream.name);
    let mut result = CaseResult::new(id.as_str(), &[NO_HANG, LIMIT_FAILS, LIMIT_RECOVERS]);
    let dir = empty_dir(&context.scratch, &id.replace(':', "-"))?;
    let write = |name: &str, bytes: &[u8]| std::fs::write(dir.join(name), bytes).map_err(|e| io_error(&dir.join(name), &e));
    write(files::INGRESS, bytemuck::cast_slice(&stream.records))?;
    write(files::MANIFEST, &stream.manifest.to_bytes())?;
    let baseline = &reference.baseline;
    let bytes = match at {
        LimitAt::Image => baseline.outputs.export.len() as u64 / 2 / LIMIT_UNIT * LIMIT_UNIT,
        LimitAt::Egress => {
            let run = reference.runs.last().ok_or_else(|| ProofError::new(1, "no run from the middle epoch"))?;
            stop_at(&dir, epoch_id(baseline, run.from), limit)?;
            // Before the next commit, whose image is longer than the limit.
            let interval = run.calls[0].iter().take_while(|c| c.kind != Kind::EgressSync);
            let pushes: Vec<Range<u64>> = interval.filter(|c| c.kind == Kind::EgressPush).map(|c| c.offset..c.offset + c.len).collect();
            egress_limit(&pushes).ok_or_else(|| ProofError::new(1, format!("no push after the middle epoch has room for a file size limit: {pushes:?}")))?
        }
    };
    for limited in [true, false] {
        match run_command(&context.binary, &dir, limited.then_some(bytes), limit) {
            Err(why) => {
                result.check(NO_HANG, false, || why);
                break;
            }
            Ok(seen) => {
                result.check(NO_HANG, true, String::new);
                match limited {
                    true => judge_limited(at, bytes, &seen, &mut result),
                    false => judge_unlimited(&digest(&baseline.outputs.egress, &baseline.outputs.dlq, &baseline.outputs.export), &seen, &mut result),
                }
            }
        }
    }
    Ok(result)
}

/// Runs a directory in this process up to an epoch.
fn stop_at(dir: &Path, epoch: u64, limit: Duration) -> Result<(), ProofError> {
    let (done, ended) = mpsc::channel();
    let dir = dir.to_owned();
    std::thread::spawn(move || {
        let options = Options { topology: Topology::default(), stop_at_epoch: Some(epoch), ..Options::default() };
        // The receiver is gone after a hang.
        done.send(start(&dir, &options, &Expected::default(), &mut NoWrappers).map(drop))
    });
    ended.recv_timeout(limit).map_err(|_| ProofError::new(1, format!("the run to epoch {epoch} did not return")))??;
    Ok(())
}

/// `card-year run` in a directory, under a file size limit or without one. The signal the kernel sends at the limit is
/// ignored, so that the write returns an error.
fn run_command(binary: &Path, dir: &Path, limit: Option<u64>, time: Duration) -> Result<LimitSeen, String> {
    let limits = limit.map_or(String::new(), |bytes| format!("ulimit -f {} && ", bytes / LIMIT_UNIT));
    let mut command = Command::new("sh");
    command.arg("-c").arg(format!("trap '' XFSZ && {limits}exec \"$0\" run --dir \"$1\"")).arg(binary).arg(dir);
    let finished = run_limited(&mut command, Some(time))?;
    Ok(LimitSeen {
        exit: finished.status.code(),
        stdout: String::from_utf8_lossy(&finished.stdout).into_owned(),
        stderr: finished.stderr,
        digest_file: std::fs::read_to_string(dir.join(DIGEST)).ok(),
        egress_bytes: std::fs::metadata(dir.join(files::EGRESS)).map_or(0, |m| m.len()),
    })
}

const DEVICE: &str = "/dev/full";

/// The case of one call, `Ok` when the adapter did as it has to.
fn full_case(adapter: &str, call: &str, done: Result<(), String>) -> CaseResult {
    let mut result = CaseResult::new(format!("{DEV_FULL}:{adapter}:{call}"), &[ADAPTER]);
    result.check(ADAPTER, done.is_ok(), || done.unwrap_err());
    result
}

/// One case for each of `push`, `sync` and `truncate` of a sink opened on `/dev/full`.
// @spec NC-GYM-CARD-PROOF-953
pub fn run_full_sink(open: &dyn Fn(&Path) -> Result<Box<dyn Sink>, NcError>) -> Vec<CaseResult> {
    // The engine's error keeps the system's text and not its kind.
    let full = std::io::Error::from_raw_os_error(28).to_string();
    let case = |call: &str, make: &dyn Fn(&mut dyn Sink) -> Result<(), NcError>, text: &str| {
        let done = match open(Path::new(DEVICE)).map(|mut sink| make(sink.as_mut())) {
            Err(e) => Err(format!("the sink was not opened: {e}")),
            Ok(Err(e)) if e.code == "NC-E-IO" && e.detail.contains(text) => Ok(()),
            Ok(other) => Err(format!("required NC-E-IO with the text {text:?}, found {other:?}")),
        };
        full_case("file-sink", call, done)
    };
    vec![case("push", &|sink| sink.push(&[WireRecord::zeroed()]), &full), case("sync", &|sink| sink.sync().map(drop), ""), case("truncate", &|sink| sink.truncate(0), "")]
}

/// One case for each of `write_at`, `sync_data` and `set_len` of a storage over `/dev/full`.
// @spec NC-GYM-CARD-PROOF-953
pub fn run_full_storage<S: Storage>(mut storage: S) -> Vec<CaseResult> {
    let mut case = |call: &str, make: &dyn Fn(&mut S, &mut S::File) -> std::io::Result<()>, full: bool| {
        let done = match storage.open(Path::new(DEVICE), OpenMode::ReadWrite) {
            Err(e) => Err(format!("the device was not opened: {e}")),
            Ok(mut file) => match make(&mut storage, &mut file) {
                Err(e) if !full || e.kind() == ErrorKind::StorageFull => Ok(()),
                other => Err(format!("required an error{}, found {other:?}", if full { " of a full disk" } else { "" })),
            },
        };
        full_case("fs-storage", call, done)
    };
    vec![case("write-at", &|s, f| s.write_at(f, 0, &[1; 4096]), true), case("sync-data", &|s, f| s.sync_data(f), false), case("set-len", &|s, f| s.set_len(f, 0), false)]
}
