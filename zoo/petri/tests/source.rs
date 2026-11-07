//! `PetriSource`: frames, the pull rule, the ingress log, epoch numbering, seed hints, pacing,
//! pause, checkpoint requests and quit (petri-design §5.2, §5.3, §7.2).
mod common;
use common::*;
use nanocrick::abi::status;
use nanocrick::{Source, WireRecord};
use nc_petri::bitmap::SeedHints;
use nc_petri::command::{seed_record, tick_record, CMD_SEED};
use nc_petri::consts::Params;
use nc_petri::controls::Controls;
use nc_petri::source::{PacingClock, PetriSource, SourceOpts};
use std::path::Path;
use std::sync::{Arc, Mutex};
use std::time::Duration;

fn zero() -> WireRecord {
    <WireRecord as bytemuck::Zeroable>::zeroed()
}

fn p() -> Params {
    let mut p = params(64, 36);
    p.tick_hz = 30;
    p
}

fn open(dir: &Path, c: &Controls, opts: SourceOpts) -> (PetriSource, Arc<SeedHints>) {
    let h = Arc::new(SeedHints::new());
    (PetriSource::open(&dir.join("ingress.bin"), c.params(), c.clone(), h.clone(), opts).unwrap(), h)
}

fn pull(s: &mut PetriSource, n: usize) -> Vec<WireRecord> {
    let mut buf = vec![zero(); n];
    let k = s.pull(&mut buf).unwrap();
    buf.truncate(k);
    buf
}

fn kinds(r: &[WireRecord]) -> Vec<(u8, u64)> {
    r.iter().map(|r| (r.status_flag, r.sequence_id)).collect()
}

const T: u8 = status::TICK;
const C: u8 = status::CHECKPOINT;
const N: u8 = status::NORMAL;

// @spec NC-ZOO-PETRI-SIM-037, NC-ZOO-PETRI-SIM-060, NC-ZOO-PETRI-SIM-056, NC-ZOO-PETRI-SIM-039
#[test]
fn frames_are_seeds_then_a_tick_then_a_due_checkpoint_one_tick_per_pull() {
    let d = scratch("src-frames");
    let c = Controls::new(p());
    let (mut s, _) = open(&d, &c, SourceOpts::default());
    s.seek(0).unwrap();
    let mut all = vec![];
    for t in 1..=9u64 {
        if t == 3 {
            for k in 0..70 {
                c.seed(k % 64, k / 64);
            }
        }
        let r = pull(&mut s, 256);
        all.extend_from_slice(&r);
        let ticks: Vec<&WireRecord> = r.iter().filter(|x| x.status_flag == T).collect();
        assert_eq!(ticks.len(), 1, "one TICK per pull");
        let tk = ticks[0];
        assert_eq!((tk.sequence_id, tk.timestamp_ns), (t, t.wrapping_mul(1_000_000_000 / 30)));
        let pos = r.iter().position(|x| x.status_flag == T).unwrap();
        if t == 8 {
            assert_eq!(kinds(&r[pos..]), vec![(T, 8), (C, 1)], "the CHECKPOINT right after its TICK");
            assert_eq!(r[pos + 1].timestamp_ns, tk.timestamp_ns);
        } else {
            assert_eq!(pos, r.len() - 1, "the pull ends with its TICK");
        }
        let seeds = r.iter().filter(|x| x.status_flag == N).count();
        assert_eq!(seeds, [0, 0, 64, 6, 0, 0, 0, 0, 0][t as usize - 1], "tick {t}: up to 64 seeds per frame");
    }
    // Seeds in queue order: cells 0..64 at tick 3, 64..70 at tick 4.
    let cells: Vec<u32> = all.iter().filter(|x| x.status_flag == N).map(|x| x.domain_id).collect();
    assert_eq!(cells, (0..70).collect::<Vec<_>>(), "cell k % 64 + (k / 64) × 64 = k");
    // Every returned record is in the log, in order.
    assert_eq!(log(&d), all);
    assert_eq!(s.len_records(), Some(all.len() as u64));
}

// @spec NC-ZOO-PETRI-SIM-056
#[test]
fn a_one_record_buffer_returns_one_record_and_a_checkpoint_that_does_not_fit_starts_the_next_pull() {
    let d = scratch("src-one");
    let mut q = p();
    q.checkpoint_every = 2;
    let c = Controls::new(q);
    let (mut s, _) = open(&d, &c, SourceOpts::default());
    s.seek(0).unwrap();
    assert_eq!(kinds(&pull(&mut s, 1)), vec![(T, 1)]);
    assert_eq!(kinds(&pull(&mut s, 1)), vec![(T, 2)]);
    assert_eq!(kinds(&pull(&mut s, 1)), vec![(C, 1)]);
    assert_eq!(kinds(&pull(&mut s, 2)), vec![(T, 3)]);
    c.seed(1, 1);
    // A buffer of 2: the seed and TICK 4; its CHECKPOINT goes first in the next pull.
    assert_eq!(kinds(&pull(&mut s, 2)).iter().map(|k| k.0).collect::<Vec<_>>(), vec![N, T]);
    assert_eq!(kinds(&pull(&mut s, 5)), vec![(C, 2), (T, 5)], "the leftover CHECKPOINT, then the next frame");
    // Replay of the same log with buffers of 1 and of 64 returns the same records.
    let all = log(&d);
    let (mut r, _) = open(&d, &c, SourceOpts::default());
    r.seek(0).unwrap();
    let mut got = vec![];
    while got.len() < all.len() {
        got.extend(pull(&mut r, 1));
    }
    assert_eq!(got, all);
    let (mut r, _) = open(&d, &c, SourceOpts::default());
    r.seek(0).unwrap();
    let first = pull(&mut r, 64);
    assert_eq!(kinds(&first), vec![(T, 1)]);
    assert_eq!(kinds(&pull(&mut r, 64)), vec![(T, 2), (C, 1)]);
}

// @spec NC-ZOO-PETRI-SIM-038, NC-ZOO-PETRI-CLI-013
#[test]
fn checkpoint_requests_add_barriers_and_epochs_count_the_checkpoints_of_the_log() {
    let d = scratch("src-epoch");
    let c = Controls::new(p()); // checkpoint_every 8
    let (mut s, _) = open(&d, &c, SourceOpts::default());
    s.seek(0).unwrap();
    let mut ckpts = vec![];
    for t in 1..=16u64 {
        if t == 3 || t == 16 {
            c.checkpoint();
        }
        for r in pull(&mut s, 64) {
            if r.status_flag == C {
                ckpts.push((t, r.sequence_id));
            }
        }
    }
    assert_eq!(ckpts, vec![(3, 1), (8, 2), (16, 3)], "a request at a due tick gives exactly one");
    // A new source continues the numbering from the log.
    let (mut s2, _) = open(&d, &c, SourceOpts::default());
    s2.seek(log(&d).len() as u64).unwrap();
    let mut next = vec![];
    for _ in 17..=24 {
        next.extend(pull(&mut s2, 64).into_iter().filter(|r| r.status_flag == C).map(|r| r.sequence_id));
    }
    assert_eq!(next, vec![4]);
}

// @spec NC-ZOO-PETRI-SIM-040, NC-ZOO-PETRI-SIM-057
#[test]
fn seek_replays_continues_or_ends_and_a_due_checkpoint_is_completed() {
    let d = scratch("src-seek");
    let c = Controls::new(p());
    let (mut s, _) = open(&d, &c, SourceOpts::default());
    s.seek(0).unwrap();
    for _ in 0..10 {
        pull(&mut s, 64);
    }
    let all = log(&d);
    drop(s);
    let (mut r, _) = open(&d, &c, SourceOpts::default());
    assert_eq!(r.len_records(), Some(all.len() as u64));
    r.seek(3).unwrap();
    assert_eq!(pull(&mut r, 64)[0], all[3], "below the length: replay");
    let (mut r, _) = open(&d, &c, SourceOpts::default());
    r.seek(all.len() as u64).unwrap();
    assert_eq!(kinds(&pull(&mut r, 64)), vec![(T, 11)], "at the length: generation continues");
    let (mut r, _) = open(&d, &c, SourceOpts::default());
    r.seek(all.len() as u64 + 5).unwrap();
    assert!(pull(&mut r, 64).is_empty(), "beyond the length: 0");
    // A log ending with TICK 16 (due) gets its CHECKPOINT first.
    let cut = scratch("src-complete");
    let mut recs: Vec<WireRecord> = (1..=16).map(|t| tick_record(t, 1_000_000_000 / 30)).collect();
    recs.insert(8, nc_petri::command::checkpoint_record(1, 0));
    std::fs::write(cut.join("ingress.bin"), bytemuck::cast_slice::<WireRecord, u8>(&recs)).unwrap();
    let (mut r, _) = open(&cut, &c, SourceOpts::default());
    r.seek(recs.len() as u64).unwrap();
    assert_eq!(kinds(&pull(&mut r, 64)), vec![(C, 2), (T, 17)]);
}

// @spec NC-ZOO-PETRI-SIM-041
#[test]
fn a_partial_trailing_record_is_truncated() {
    let d = scratch("src-trunc");
    let recs = [tick_record(1, 1), tick_record(2, 2)];
    let mut bytes = bytemuck::cast_slice::<WireRecord, u8>(&recs).to_vec();
    bytes.extend_from_slice(&[7u8; 50]);
    std::fs::write(d.join("ingress.bin"), &bytes).unwrap();
    let c = Controls::new(p());
    let (r, _) = open(&d, &c, SourceOpts::default());
    assert_eq!(std::fs::metadata(d.join("ingress.bin")).unwrap().len(), 256);
    assert_eq!(r.len_records(), Some(2));
}

// @spec NC-ZOO-PETRI-SIM-042, NC-ZOO-PETRI-SIM-034, NC-ZOO-PETRI-CLI-014
#[test]
fn seed_records_carry_only_their_command_fields_and_are_hinted() {
    let d = scratch("src-seed");
    let q = p();
    let c = Controls::new(q);
    let (mut s, hints) = open(&d, &c, SourceOpts::default());
    s.seek(0).unwrap();
    let mut dirty = seed_record(77, [1; 8], [2; 3], 3);
    dirty.timestamp_ns = 5;
    dirty.record_flags = 1;
    dirty.op_scratch = [9; 16];
    dirty.dlq_reason = 4;
    dirty.dlq_op_index = 2;
    dirty.primary_value = 6;
    dirty.secondary_value |= 1 << 40;
    dirty.payload[20] = 1;
    dirty.layout_id = 3;
    c.queue_command(dirty);
    assert!(c.seed(5, 6));
    assert!(!c.seed(64, 0), "off the grid: ignored");
    let r = pull(&mut s, 64);
    assert_eq!(hints.snapshot().0, vec![77, 6 * 64 + 5], "hinted before pull returns");
    let a = r[0];
    assert_eq!((a.sequence_id, a.timestamp_ns, a.status_flag, a.layout_id, a.record_flags, a.op_scratch, a.dlq_op_index, a.dlq_reason, a.primary_value, a.secondary_value), (0, 0, N, 0x91, 0, [0; 16], 0, 0, 0, 3));
    assert!(a.payload[11..].iter().all(|&b| b == 0));
    assert_eq!(&a.payload[..11], &[1, 1, 1, 1, 1, 1, 1, 1, 2, 2, 2]);
    // The viewer seed: genome, colour and PRNG seed from three outputs of the stream at !seed.
    let b = r[1];
    let mut st = !q.seed;
    let mut sm = || {
        st = st.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = st;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE5_E4B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    };
    let (o1, o2, o3) = (sm(), sm(), sm());
    assert_eq!((b.sequence_id, b.category_code, b.domain_id, b.secondary_value), (1, CMD_SEED, 6 * 64 + 5, o3 & 0xFFFF_FFFF));
    assert_eq!(&b.payload[..8], &o1.to_le_bytes());
    assert_eq!(&b.payload[8..11], &o2.to_le_bytes()[..3]);
    // Replayed seeds are hinted too.
    hints.drain(|_, _| {});
    let (mut r2, h2) = open(&d, &c, SourceOpts::default());
    r2.seek(0).unwrap();
    pull(&mut r2, 64);
    assert_eq!(h2.snapshot().0, vec![77, 6 * 64 + 5]);
}

// @spec NC-ZOO-PETRI-SIM-059
#[test]
fn a_log_cut_inside_a_frames_seeds_continues_that_frame() {
    let d = scratch("src-carry");
    let mut recs = vec![tick_record(1, 1_000_000_000 / 30)];
    for k in 0..10u32 {
        let mut r = seed_record(k, [0; 8], [0; 3], k);
        r.sequence_id = recs.len() as u64;
        recs.push(r);
    }
    std::fs::write(d.join("ingress.bin"), bytemuck::cast_slice::<WireRecord, u8>(&recs)).unwrap();
    let c = Controls::new(p());
    for k in 100..200 {
        c.seed(k % 64, k / 64);
    }
    let (mut s, _) = open(&d, &c, SourceOpts::default());
    s.seek(1).unwrap();
    let mut frame = vec![];
    while !frame.iter().any(|r: &WireRecord| r.status_flag == T) {
        frame.extend(pull(&mut s, 256));
    }
    let seeds = frame.iter().filter(|r| r.status_flag == N).count();
    assert_eq!(seeds, 64, "10 logged + 54 new");
    assert_eq!(frame.last().unwrap().sequence_id, 2);
    assert_eq!(c.queued_len(), 100 - 54);
}

/// A virtual pacing clock that records every wait.
#[derive(Clone, Default)]
struct VClock {
    now: Arc<Mutex<Duration>>,
    waits: Arc<Mutex<Vec<Duration>>>,
}

impl PacingClock for VClock {
    fn now(&self) -> Duration {
        *self.now.lock().unwrap()
    }
    fn sleep_until(&mut self, t: Duration) {
        self.waits.lock().unwrap().push(t);
        let mut n = self.now.lock().unwrap();
        if t > *n {
            *n = t;
        }
    }
}

// @spec NC-ZOO-PETRI-CLI-011, NC-ZOO-PETRI-CLI-025
#[test]
fn generated_frames_are_paced_on_the_clock_and_replays_are_not() {
    let d = scratch("src-pace");
    let c = Controls::new(p());
    let clock = VClock::default();
    let (s, _) = open(&d, &c, SourceOpts { last_tick: None, paced: true });
    let mut s = s.with_clock(Box::new(clock.clone()));
    s.seek(0).unwrap();
    for _ in 0..5 {
        pull(&mut s, 64);
    }
    let period = Duration::from_nanos(1_000_000_000 / 30);
    assert_eq!(*clock.waits.lock().unwrap(), (0..5).map(|k| period * k).collect::<Vec<_>>());
    let replay_clock = VClock::default();
    let (r, _) = open(&d, &c, SourceOpts { last_tick: None, paced: true });
    let mut r = r.with_clock(Box::new(replay_clock.clone()));
    r.seek(0).unwrap();
    for _ in 0..5 {
        pull(&mut r, 64);
    }
    assert!(replay_clock.waits.lock().unwrap().is_empty(), "replayed records are not paced");
}

// @spec NC-ZOO-PETRI-CLI-012
#[test]
fn pause_blocks_before_the_next_generated_frame_until_resume() {
    let d = scratch("src-pause");
    let c = Controls::new(p());
    let (mut s, _) = open(&d, &c, SourceOpts::default());
    s.seek(0).unwrap();
    pull(&mut s, 64);
    c.pause();
    let done = Arc::new(Mutex::new(None));
    let d2 = done.clone();
    let th = std::thread::spawn(move || {
        let r = pull(&mut s, 64);
        *d2.lock().unwrap() = Some(kinds(&r));
        s
    });
    assert!(c.wait_quiescent(), "the source blocks in the pause");
    std::thread::sleep(Duration::from_millis(50));
    assert!(done.lock().unwrap().is_none(), "no record while paused");
    c.resume();
    let mut s = th.join().unwrap();
    assert_eq!(done.lock().unwrap().clone().unwrap(), vec![(T, 2)]);
    // Replay is never paused.
    drop(s.pull(&mut [zero()]));
    let (mut r, _) = open(&d, &c, SourceOpts::default());
    c.pause();
    r.seek(0).unwrap();
    assert_eq!(kinds(&pull(&mut r, 64)), vec![(T, 1)], "a replayed record flows while paused");
    c.resume();
}

// @spec NC-ZOO-PETRI-CLI-015
#[test]
fn quit_commits_a_checkpoint_after_the_next_tick_and_then_ends_input() {
    let d = scratch("src-quit");
    let c = Controls::new(p());
    let (mut s, _) = open(&d, &c, SourceOpts::default());
    s.seek(0).unwrap();
    pull(&mut s, 64);
    pull(&mut s, 64);
    c.quit();
    assert_eq!(kinds(&pull(&mut s, 64)), vec![(T, 3), (C, 1)]);
    assert!(pull(&mut s, 64).is_empty());
    assert!(pull(&mut s, 64).is_empty());
}
