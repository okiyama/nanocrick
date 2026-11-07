//! `PetriSource`: the clock and the ingress log (petri-design §5.2, §5.3).
use crate::bitmap::SeedHints;
use crate::command::{checkpoint_record, tick_record, CMD_SEED};
use crate::consts::Params;
use crate::controls::Controls;
use crate::slots::LAYOUT_PETRI_COMMAND;
use nanocrick::abi::{bytemuck, status};
use nanocrick::prelude::*;
use std::collections::VecDeque;
use std::fs::{File, OpenOptions};
use std::os::unix::fs::FileExt;
use std::path::Path;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

/// Most `SEED` commands in one frame.
pub const SEEDS_PER_FRAME: usize = 64;

/// The source's clock for windowed pacing (§5.3); tests inject a virtual one.
pub trait PacingClock: Send {
    /// Monotonic time since an arbitrary origin.
    fn now(&self) -> Duration;
    /// Blocks until `now() >= t`.
    fn sleep_until(&mut self, t: Duration);
}

/// The real monotonic clock (`Instant`).
pub struct MonotonicClock(Instant);

impl MonotonicClock {
    pub fn new() -> MonotonicClock {
        MonotonicClock(Instant::now())
    }
}

impl Default for MonotonicClock {
    fn default() -> Self {
        MonotonicClock::new()
    }
}

impl PacingClock for MonotonicClock {
    fn now(&self) -> Duration {
        self.0.elapsed()
    }
    fn sleep_until(&mut self, t: Duration) {
        let now = self.now();
        if t > now {
            std::thread::sleep(t - now);
        }
    }
}

/// Per-pipeline options of the source.
#[derive(Clone, Debug, Default)]
pub struct SourceOpts {
    /// Headless `--ticks T`: input ends after TICK `T` and its CHECKPOINT, if due or requested.
    pub last_tick: Option<u64>,
    /// Windowed mode: generated frames are paced at `tick_hz`.
    pub paced: bool,
}

/// What a source measured, shared with the zoo.
#[derive(Default)]
pub struct SourceStats {
    /// Intervals in ns between consecutive pulls that returned a TICK.
    pub tick_intervals_ns: Mutex<Vec<u64>>,
    /// The last TICK id handed out (`u64::MAX` before any).
    pub last_tick: AtomicU64,
}

const REC: u64 = 128;

/// The run's record generator, backed by `<dir>/ingress.bin`.
pub struct PetriSource {
    file: File,
    log_len: u64,
    params: Params,
    controls: Controls,
    hints: Arc<SeedHints>,
    opts: SourceOpts,
    stats: Arc<SourceStats>,
    /// `Some(i)`: the next pull returns logged record `i`.
    replay: Option<u64>,
    /// A seek past the log: every pull returns 0.
    beyond: bool,
    /// Input has ended (quit, last tick).
    ended: bool,
    next_tick: u64,
    /// The `sequence_id` of the next CHECKPOINT.
    next_epoch: u64,
    /// Generated records not yet returned (the rest of the current frame).
    frame: VecDeque<WireRecord>,
    /// `SEED` records the log holds after its last TICK: the first generated frame takes that
    /// many fewer queued commands (§5.2).
    carried_seeds: usize,
    /// The frame generated after a quit is in `frame`: input ends once it is returned.
    final_frame: bool,
    clock: Box<dyn PacingClock>,
    /// Pacing origin: tick `.1` was due at `.0`.
    pace: Option<(Duration, u64)>,
    last_tick_pull: Option<Instant>,
}

fn read_records(file: &File, at: u64, out: &mut [WireRecord]) -> Result<(), NcError> {
    file.read_exact_at(bytemuck::cast_slice_mut(out), at * REC).map_err(|e| NcError::io("ingress.bin", e))
}

/// The last TICK's index and record, and the last CHECKPOINT's `sequence_id`, of a log of
/// `len` records, scanning backward in blocks.
type Tail = (Option<(u64, WireRecord)>, Option<u64>);

fn scan_tail(file: &File, len: u64) -> Result<Tail, NcError> {
    const BLOCK: u64 = 4096;
    let mut buf = vec![<WireRecord as bytemuck::Zeroable>::zeroed(); BLOCK as usize];
    let (mut tick, mut ckpt) = (None, None);
    let mut end = len;
    while end > 0 && (tick.is_none() || ckpt.is_none()) {
        let start = end.saturating_sub(BLOCK);
        let n = (end - start) as usize;
        read_records(file, start, &mut buf[..n])?;
        for k in (0..n).rev() {
            let r = buf[k];
            if tick.is_none() && r.status_flag == status::TICK {
                tick = Some((start + k as u64, r));
            }
            if ckpt.is_none() && r.status_flag == status::CHECKPOINT {
                ckpt = Some(r.sequence_id);
            }
        }
        end = start;
    }
    Ok((tick, ckpt))
}

impl PetriSource {
    /// Opens (or creates) the log at `log`, truncating a partial trailing record, and derives
    /// where generation continues from the log's tail (§5.2, *Continuing after the log*).
    // @spec NC-ZOO-PETRI-SIM-040, NC-ZOO-PETRI-SIM-041
    pub fn open(log: &Path, params: &Params, controls: Controls, hints: Arc<SeedHints>, opts: SourceOpts) -> Result<PetriSource, NcError> {
        let file = OpenOptions::new().read(true).write(true).create(true).truncate(false).open(log).map_err(|e| NcError::io(log.display(), e))?;
        let bytes = file.metadata().map_err(|e| NcError::io(log.display(), e))?.len();
        if bytes % REC != 0 {
            file.set_len(bytes - bytes % REC).map_err(|e| NcError::io(log.display(), e))?;
            file.sync_data().map_err(|e| NcError::io(log.display(), e))?;
        }
        let log_len = bytes / REC;
        let (tick, ckpt) = scan_tail(&file, log_len)?;
        let carried_seeds = trailing_commands(&file, log_len)?;
        let mut next_tick = 1;
        let mut next_epoch = ckpt.map_or(1, |e| e + 1);
        let mut frame = VecDeque::new();
        if let Some((k, r)) = tick {
            let t = r.sequence_id;
            next_tick = t + 1;
            if k == log_len - 1 && t.is_multiple_of(params.checkpoint_every) {
                // The completion rule.
                frame.push_back(checkpoint_record(next_epoch, r.timestamp_ns));
                next_epoch += 1;
            }
        }
        Ok(PetriSource {
            file,
            log_len,
            params: *params,
            controls,
            hints,
            opts,
            stats: Arc::new(SourceStats { last_tick: AtomicU64::new(u64::MAX), ..SourceStats::default() }),
            replay: None,
            beyond: false,
            ended: false,
            next_tick,
            next_epoch,
            frame,
            carried_seeds,
            final_frame: false,
            clock: Box::new(MonotonicClock::new()),
            pace: None,
            last_tick_pull: None,
        })
    }
    /// Replaces the pacing clock (tests).
    pub fn with_clock(mut self, clock: Box<dyn PacingClock>) -> PetriSource {
        self.clock = clock;
        self
    }
    /// The source's measurements.
    pub fn stats(&self) -> Arc<SourceStats> {
        self.stats.clone()
    }

    /// Logged records from the replay cursor, ending with the first TICK and, when it follows
    /// and fits, its CHECKPOINT.
    fn pull_replay(&mut self, pos: u64, buf: &mut [WireRecord]) -> Result<usize, NcError> {
        let n = (buf.len() as u64).min(self.log_len - pos) as usize;
        read_records(&self.file, pos, &mut buf[..n])?;
        let mut take = n;
        if let Some(t) = buf[..n].iter().position(|r| r.status_flag == status::TICK) {
            take = t + 1;
            if take < n && buf[take].status_flag == status::CHECKPOINT {
                take += 1;
            }
        }
        self.replay = Some(pos + take as u64);
        Ok(take)
    }

    /// Generated records: the rest of the current frame, then new frames, ending with the
    /// first TICK and, when it follows and fits, its CHECKPOINT.
    // @spec NC-ZOO-PETRI-SIM-037, NC-ZOO-PETRI-SIM-038, NC-ZOO-PETRI-SIM-042, NC-ZOO-PETRI-SIM-056, NC-ZOO-PETRI-SIM-059, NC-ZOO-PETRI-SIM-060, NC-ZOO-PETRI-CLI-010, NC-ZOO-PETRI-CLI-011, NC-ZOO-PETRI-CLI-012, NC-ZOO-PETRI-CLI-013, NC-ZOO-PETRI-CLI-015
    fn pull_generate(&mut self, buf: &mut [WireRecord]) -> Result<usize, NcError> {
        let mut n = 0;
        let mut ticked = false;
        while n < buf.len() {
            if let Some(rec) = self.frame.front().copied() {
                if ticked && rec.status_flag != status::CHECKPOINT {
                    break;
                }
                self.frame.pop_front();
                let mut rec = rec;
                if rec.status_flag == status::NORMAL {
                    sanitize_command(&mut rec, self.log_len + n as u64);
                }
                buf[n] = rec;
                n += 1;
                if ticked {
                    break; // the TICK's CHECKPOINT
                }
                ticked = rec.status_flag == status::TICK;
                continue;
            }
            if ticked {
                break;
            }
            // A new frame.
            if self.final_frame {
                self.ended = true;
                break;
            }
            if self.opts.last_tick.is_some_and(|t| self.next_tick > t) {
                self.ended = n == 0;
                break;
            }
            let quit = if self.controls.quitting() {
                true
            } else if n > 0 && self.controls.paused() {
                break; // hand out what this pull holds before blocking
            } else {
                match self.controls.gate() {
                    None => true,
                    Some(true) => {
                        self.pace = None;
                        false
                    }
                    Some(false) => false,
                }
            };
            let max = SEEDS_PER_FRAME - std::mem::take(&mut self.carried_seeds).min(SEEDS_PER_FRAME);
            self.controls.take_commands(&mut self.frame, max);
            let t = self.next_tick;
            self.next_tick += 1;
            let tick = tick_record(t, self.params.tick_ns());
            self.frame.push_back(tick);
            let requested = self.controls.take_checkpoint_request();
            if quit || requested || t.is_multiple_of(self.params.checkpoint_every) {
                self.frame.push_back(checkpoint_record(self.next_epoch, tick.timestamp_ns));
                self.next_epoch += 1;
            }
            self.final_frame = quit;
            if self.opts.paced {
                self.wait_for(t);
            }
        }
        Ok(n)
    }

    /// Windowed pacing: blocks until tick `t` is due at `tick_hz` on the monotonic clock.
    fn wait_for(&mut self, t: u64) {
        let period = self.params.tick_ns();
        let now = self.clock.now();
        let (t0, k0) = *self.pace.get_or_insert((now, t));
        let due = t0 + Duration::from_nanos(period.saturating_mul(t - k0));
        self.clock.sleep_until(due);
    }

    /// Appends generated records to the log (synced when they hold a CHECKPOINT).
    fn append(&mut self, recs: &[WireRecord]) -> Result<(), NcError> {
        self.file.write_all_at(bytemuck::cast_slice(recs), self.log_len * REC).map_err(|e| NcError::io("ingress.bin", e))?;
        self.log_len += recs.len() as u64;
        if recs.iter().any(|r| r.status_flag == status::CHECKPOINT) {
            self.file.sync_data().map_err(|e| NcError::io("ingress.bin", e))?;
        }
        Ok(())
    }

    /// The seed hints of the returned records, and the tick-interval measurement.
    fn note_pull(&mut self, recs: &[WireRecord]) {
        for r in recs {
            if r.status_flag == status::NORMAL && r.category_code == CMD_SEED {
                self.hints.push(r.domain_id);
            }
        }
        let Some(t) = recs.iter().find(|r| r.status_flag == status::TICK) else { return };
        let now = Instant::now();
        if let Some(prev) = self.last_tick_pull.replace(now) {
            self.stats.tick_intervals_ns.lock().unwrap_or_else(|e| e.into_inner()).push((now - prev).as_nanos() as u64);
        }
        self.stats.last_tick.store(t.sequence_id, Ordering::SeqCst);
    }
}

/// The source's fields of a command record (§5.1): `sequence_id` = its log index, layout
/// `0x91`, status `NORMAL`, zero timestamp, flags, CRC, scratch, DLQ fields and
/// `primary_value`, zero bits `32..63` of `secondary_value` and payload bytes `11..64`.
fn sanitize_command(r: &mut WireRecord, index: u64) {
    r.sequence_id = index;
    r.timestamp_ns = 0;
    r.status_flag = status::NORMAL;
    r.layout_id = LAYOUT_PETRI_COMMAND;
    r.record_crc32 = 0;
    r.record_flags = 0;
    r.dlq_op_index = 0;
    r.dlq_reason = 0;
    r.op_scratch = [0; 16];
    r.primary_value = 0;
    r.secondary_value &= 0xFFFF_FFFF;
    r.payload[11..].fill(0);
}

impl Source for PetriSource {
    /// At most one TICK (and the CHECKPOINT right after it) per pull; every returned record is
    /// in the log first, synced before a CHECKPOINT is returned; every returned `SEED` is
    /// hinted before the pull returns (§5.2).
    // @spec NC-ZOO-PETRI-SIM-034, NC-ZOO-PETRI-SIM-039, NC-ZOO-PETRI-SIM-058
    fn pull(&mut self, buf: &mut [WireRecord]) -> Result<usize, NcError> {
        if self.beyond || self.ended || buf.is_empty() {
            return Ok(0);
        }
        // Replayed records are never paused or paced.
        if let Some(pos) = self.replay {
            if pos < self.log_len {
                let n = self.pull_replay(pos, buf)?;
                self.note_pull(&buf[..n]);
                return Ok(n);
            }
            self.replay = None;
        }
        let n = self.pull_generate(buf)?;
        self.append(&buf[..n])?;
        self.note_pull(&buf[..n]);
        Ok(n)
    }
    // @spec NC-ZOO-PETRI-SIM-040
    fn seek(&mut self, record_index: u64) -> Result<(), NcError> {
        self.beyond = record_index > self.log_len;
        self.replay = (record_index < self.log_len).then_some(record_index);
        Ok(())
    }
    /// The log's current length in records.
    // @spec NC-ZOO-PETRI-SIM-057
    fn len_records(&self) -> Option<u64> {
        Some(self.log_len)
    }
}

/// The id of the last TICK in the log at `log` (`None` when it holds none, or no log); reads only.
pub fn last_logged_tick(log: &Path) -> Result<Option<u64>, NcError> {
    let file = match File::open(log) {
        Ok(f) => f,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(None),
        Err(e) => return Err(NcError::io(log.display(), e)),
    };
    let len = file.metadata().map_err(|e| NcError::io(log.display(), e))?.len() / REC;
    Ok(scan_tail(&file, len)?.0.map(|(_, r)| r.sequence_id))
}

/// The number of command records at the end of a log of `len` records, after its last
/// control record.
fn trailing_commands(file: &File, len: u64) -> Result<usize, NcError> {
    let mut rec = [<WireRecord as bytemuck::Zeroable>::zeroed()];
    let mut n = 0;
    let mut k = len;
    while k > 0 {
        k -= 1;
        read_records(file, k, &mut rec)?;
        if rec[0].status_flag != status::NORMAL {
            break;
        }
        n += 1;
    }
    Ok(n)
}
