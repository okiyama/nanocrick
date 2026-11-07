//! `AntSource`: the clock and the ingress log (ants-design §5.2, §5.3).
use crate::command::{checkpoint_record, set_rules_record, spawn_record, tick_record};
use crate::consts::Params;
use crate::controls::Controls;
use crate::prng::SplitMix64;
use crate::slots::{default_world, LAYOUT_ANT_COMMAND};
use nanocrick::abi::{bytemuck, status};
use nanocrick::prelude::*;
use std::collections::VecDeque;
use std::fs::{File, OpenOptions};
use std::os::unix::fs::FileExt;
use std::path::Path;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

/// Per-pipeline options of the source.
#[derive(Clone, Debug, Default)]
pub struct SourceOpts {
    /// Headless `--ticks T`: input ends after TICK `T` and its CHECKPOINT, if due.
    pub last_tick: Option<u64>,
    /// Headless `--swap-at E`: input ends after CHECKPOINT `E`.
    pub end_after_epoch: Option<u64>,
    /// Windowed mode: generated frames are paced at `tick_hz`.
    pub paced: bool,
    /// When the previous pipeline's `run` returned (a hot-swap): the source records the time
    /// to its first TICK.
    pub swap_started: Option<Instant>,
}

/// What a source measured, shared with the zoo.
#[derive(Default)]
pub struct SourceStats {
    /// Intervals in ns between consecutive pulls that returned a TICK.
    pub tick_intervals_ns: Mutex<Vec<u64>>,
    /// `swap_started` to the first TICK handed out, in ns.
    pub swap_resume_ns: Mutex<Option<u64>>,
    /// Set when input ended for a hot-swap (a latched request or `end_after_epoch`).
    pub ended_for_swap: std::sync::atomic::AtomicBool,
    /// The last TICK id handed out (`u64::MAX` before any).
    pub last_tick: AtomicU64,
}

/// The run's record generator, backed by `<dir>/ingress.bin`.
pub struct AntSource {
    file: File,
    log_len: u64,
    params: Params,
    controls: Controls,
    opts: SourceOpts,
    stats: Arc<SourceStats>,
    /// `Some(i)`: the next pull returns logged record `i`.
    replay: Option<u64>,
    /// A seek past the log: every pull returns 0.
    beyond: bool,
    /// Input has ended (quit, hot-swap barrier, last tick).
    ended: bool,
    /// The next initial record to generate (`0 ..= N`), until they are done.
    initial_next: Option<u32>,
    mix: SplitMix64,
    next_tick: u64,
    /// Generated records not yet returned (the rest of the current frame).
    frame: VecDeque<WireRecord>,
    /// The last pull ended a frame: a pause may block before the next one.
    at_boundary: bool,
    /// A hot-swap request was latched: input ends after the next CHECKPOINT.
    end_after_next_checkpoint: bool,
    /// Pacing origin: tick `.1` was due at `.0`.
    pace: Option<(Instant, u64)>,
    last_tick_pull: Option<Instant>,
}

fn read_records(file: &File, at: u64, out: &mut [WireRecord]) -> Result<(), NcError> {
    file.read_exact_at(bytemuck::cast_slice_mut(out), at * REC).map_err(|e| NcError::io("ingress.bin", e))
}

const REC: u64 = 128;

impl AntSource {
    /// Opens (or creates) the log at `log`, truncating a partial trailing record, and derives
    /// where generation continues from the log's tail (ants-design §5.2, *Continuing after the log*).
    // @spec NC-ZOO-ANTS-SIM-024, NC-ZOO-ANTS-SIM-023
    pub fn open(log: &Path, params: &Params, controls: Controls, opts: SourceOpts) -> Result<AntSource, NcError> {
        let file = OpenOptions::new().read(true).write(true).create(true).truncate(false).open(log).map_err(|e| NcError::io(log.display(), e))?;
        let bytes = file.metadata().map_err(|e| NcError::io(log.display(), e))?.len();
        if bytes % REC != 0 {
            file.set_len(bytes - bytes % REC).map_err(|e| NcError::io(log.display(), e))?;
            file.sync_data().map_err(|e| NcError::io(log.display(), e))?;
        }
        let log_len = bytes / REC;
        let n = u64::from(params.ants);
        let mut mix = SplitMix64(params.seed);
        let mut initial_next = None;
        let mut next_tick = 1;
        let mut frame = VecDeque::new();
        if log_len <= n {
            initial_next = Some(log_len as u32);
            for _ in 0..3 * log_len.saturating_sub(1) {
                mix.next();
            }
        } else {
            // The last TICK, scanning back over the frames after the initial records.
            let mut rec = [<WireRecord as bytemuck::Zeroable>::zeroed()];
            let mut k = log_len;
            while k > n + 1 {
                k -= 1;
                read_records(&file, k, &mut rec)?;
                if rec[0].status_flag == status::TICK {
                    let t = rec[0].sequence_id;
                    next_tick = t + 1;
                    let c = u64::from(params.checkpoint_every);
                    if k == log_len - 1 && t % c == 0 {
                        // The completion rule.
                        frame.push_back(checkpoint_record(t / c, rec[0].timestamp_ns));
                    }
                    break;
                }
            }
        }
        Ok(AntSource {
            file,
            log_len,
            params: *params,
            controls,
            opts,
            stats: Arc::new(SourceStats { last_tick: AtomicU64::new(u64::MAX), ..SourceStats::default() }),
            replay: None,
            beyond: false,
            ended: false,
            initial_next,
            mix,
            next_tick,
            frame,
            at_boundary: false,
            end_after_next_checkpoint: false,
            pace: None,
            last_tick_pull: None,
        })
    }
    /// The source's measurements.
    pub fn stats(&self) -> Arc<SourceStats> {
        self.stats.clone()
    }

    /// Initial record `k` (`0` = `SET_RULES`, `k >= 1` the `SPAWN` for slot `k`).
    fn initial_record(&mut self, k: u32) -> WireRecord {
        let w = default_world(self.params.tick_hz);
        if k == 0 {
            return set_rules_record(&w);
        }
        let c = self.params.consts();
        let colony = (k - 1) & 1;
        let nest = c.nest(colony);
        let r = i64::from(w.nest_radius_mm);
        let span = 2 * r as u64 + 1;
        let (u1, u2, u3) = (self.mix.next(), self.mix.next(), self.mix.next());
        let x = (i64::from(nest.0) + (u1 % span) as i64 - r).clamp(0, i64::from(c.arena_w_mm) - 1);
        let y = (i64::from(nest.1) + (u2 % span) as i64 - r).clamp(0, i64::from(c.arena_h_mm) - 1);
        spawn_record(k, x as i32, y as i32, colony, u3 as u32, nest)
    }

    /// Logged records from the replay cursor: up to the first TICK and the CHECKPOINT after it.
    fn pull_replay(&mut self, pos: u64, buf: &mut [WireRecord]) -> Result<usize, NcError> {
        let n = (buf.len() as u64).min(self.log_len - pos) as usize;
        read_records(&self.file, pos, &mut buf[..n])?;
        let mut take = n;
        if let Some(t) = buf[..n].iter().position(|r| r.status_flag == status::TICK) {
            take = t + 1;
            if take < n && buf[take].status_flag == status::CHECKPOINT {
                take += 1;
            } else if take == n && t > 0 && pos + (n as u64) < self.log_len {
                // A TICK in the last buffer slot whose CHECKPOINT did not fit: keep them together.
                let mut next = [<WireRecord as bytemuck::Zeroable>::zeroed()];
                read_records(&self.file, pos + n as u64, &mut next)?;
                if next[0].status_flag == status::CHECKPOINT {
                    take = t;
                }
            }
        }
        self.replay = Some(pos + take as u64);
        Ok(take)
    }

    /// Generated records: the rest of the initial records, then frames.
    fn pull_generate(&mut self, buf: &mut [WireRecord]) -> Result<usize, NcError> {
        let mut n = 0;
        while n < buf.len() {
            if let Some(rec) = self.frame.front().copied() {
                if rec.status_flag == status::TICK && n + 1 == buf.len() && self.frame.len() > 1 && n > 0 {
                    break; // keep a TICK with its CHECKPOINT
                }
                self.frame.pop_front();
                let mut rec = rec;
                if rec.status_flag == status::NORMAL {
                    sanitize_command(&mut rec, self.log_len + n as u64);
                }
                buf[n] = rec;
                n += 1;
                if rec.status_flag == status::CHECKPOINT && (self.end_after_next_checkpoint || self.opts.end_after_epoch == Some(rec.sequence_id)) {
                    self.ended = true;
                    self.stats.ended_for_swap.store(true, Ordering::SeqCst);
                }
                if self.frame.is_empty() && buf[..n].iter().any(|r| r.status_flag == status::TICK || r.status_flag == status::CHECKPOINT) {
                    self.at_boundary = true;
                    break;
                }
                continue;
            }
            if let Some(k) = self.initial_next {
                let mut rec = self.initial_record(k);
                rec.sequence_id = self.log_len + n as u64;
                buf[n] = rec;
                n += 1;
                self.initial_next = (k < self.params.ants).then_some(k + 1);
                continue;
            }
            // A new frame.
            if self.opts.last_tick.is_some_and(|t| self.next_tick > t) {
                self.ended = n == 0;
                break;
            }
            if self.at_boundary && buf.len() > 1 {
                match self.controls.gate() {
                    None => {
                        self.ended = true;
                        break;
                    }
                    Some(true) => self.pace = None,
                    Some(false) => {}
                }
            }
            if self.controls.take_swap_request() {
                self.end_after_next_checkpoint = true;
            }
            self.controls.take_commands(&mut self.frame);
            let t = self.next_tick;
            self.next_tick += 1;
            let tick_ns = self.params.tick_ns();
            let tick = tick_record(t, tick_ns);
            self.frame.push_back(tick);
            let c = u64::from(self.params.checkpoint_every);
            if t.is_multiple_of(c) {
                self.frame.push_back(checkpoint_record(t / c, tick.timestamp_ns));
            }
            if self.opts.paced {
                self.wait_for(t);
            }
        }
        Ok(n)
    }

    /// Windowed pacing: blocks until tick `t` is due at `tick_hz` on the monotonic clock.
    fn wait_for(&mut self, t: u64) {
        let period = Duration::from_nanos(self.params.tick_ns());
        let (t0, k0) = *self.pace.get_or_insert((Instant::now(), t));
        let due = t0 + period * (t - k0) as u32;
        let now = Instant::now();
        if due > now {
            std::thread::sleep(due - now);
        }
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

    fn note_pull(&mut self, recs: &[WireRecord]) {
        let Some(t) = recs.iter().find(|r| r.status_flag == status::TICK) else { return };
        let now = Instant::now();
        if let Some(prev) = self.last_tick_pull.replace(now) {
            self.stats.tick_intervals_ns.lock().unwrap_or_else(|e| e.into_inner()).push((now - prev).as_nanos() as u64);
        }
        self.stats.last_tick.store(t.sequence_id, Ordering::SeqCst);
        if let Some(s) = self.opts.swap_started.take() {
            *self.stats.swap_resume_ns.lock().unwrap_or_else(|e| e.into_inner()) = Some((now - s).as_nanos() as u64);
        }
    }
}

/// The source's fields of a command record: `sequence_id` = its log index, layout `0x90`,
/// status `NORMAL`, zero timestamp, flags, scratch and DLQ fields.
fn sanitize_command(r: &mut WireRecord, index: u64) {
    r.sequence_id = index;
    r.timestamp_ns = 0;
    r.status_flag = status::NORMAL;
    r.layout_id = LAYOUT_ANT_COMMAND;
    r.record_crc32 = 0;
    r.record_flags = 0;
    r.dlq_op_index = 0;
    r.dlq_reason = 0;
    r.op_scratch = [0; 16];
}

impl Source for AntSource {
    /// At most one TICK (and the CHECKPOINT right after it) per pull; every returned record is
    /// in the log first, synced before a CHECKPOINT is returned (ants-design §5.2).
    // @spec NC-ZOO-ANTS-SIM-020, NC-ZOO-ANTS-SIM-021, NC-ZOO-ANTS-SIM-022, NC-ZOO-ANTS-SIM-027, NC-ZOO-ANTS-CLI-005, NC-ZOO-ANTS-CLI-006, NC-ZOO-ANTS-CLI-007, NC-ZOO-ANTS-CLI-009, NC-ZOO-ANTS-SWAP-001, NC-ZOO-ANTS-SWAP-007, NC-ZOO-ANTS-DVR-005
    fn pull(&mut self, buf: &mut [WireRecord]) -> Result<usize, NcError> {
        if self.beyond || self.ended || buf.is_empty() {
            return Ok(0);
        }
        // The barrier re-read of a restore pulls one record; a quit waits for the run proper.
        if buf.len() > 1 && self.controls.quitting() {
            self.ended = true;
            return Ok(0);
        }
        if let Some(pos) = self.replay {
            if pos < self.log_len {
                if self.at_boundary && buf.len() > 1 && self.controls.gate().is_none() {
                    self.ended = true;
                    return Ok(0);
                }
                let n = self.pull_replay(pos, buf)?;
                let recs = &buf[..n];
                self.at_boundary = recs.iter().any(|r| r.status_flag == status::TICK);
                if recs.iter().any(|r| r.status_flag == status::CHECKPOINT && self.opts.end_after_epoch == Some(r.sequence_id)) {
                    self.ended = true;
                    self.stats.ended_for_swap.store(true, Ordering::SeqCst);
                }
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
    // @spec NC-ZOO-ANTS-SIM-023
    fn seek(&mut self, record_index: u64) -> Result<(), NcError> {
        self.at_boundary = false;
        self.beyond = record_index > self.log_len;
        self.replay = (record_index < self.log_len).then_some(record_index);
        Ok(())
    }
    fn len_records(&self) -> Option<u64> {
        None
    }
}

/// The id of the last TICK in the log at `log` (`None` when it holds none, or no log); reads only.
pub fn last_logged_tick(log: &Path) -> Result<Option<u64>, NcError> {
    let bytes = match std::fs::read(log) {
        Ok(b) => b,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(None),
        Err(e) => return Err(NcError::io(log.display(), e)),
    };
    let whole = bytes.len() - bytes.len() % REC as usize;
    let recs: Vec<WireRecord> = bytemuck::pod_collect_to_vec(&bytes[..whole]);
    Ok(recs.iter().rev().find(|r| r.status_flag == status::TICK).map(|r| r.sequence_id))
}
