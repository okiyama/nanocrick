//! The handler-to-observer handoff (petri-design §6.1): every tick's delta list as a `DELTA`
//! frame on a bounded queue, a `FULL` frame on the first call of a handler and after a loss, and
//! the stream state `RESYNC` / `STREAMING` / `LOST` shared by both sides.
//!
//! # Public API
//!
//! [`channel`]`(slot_count, frame_queue)` makes the pair:
//!
//! - [`Publisher`] — the handler side, held by `PetriRules`. It never blocks; its pool of
//!   `--frame-queue` `DELTA` buffers is allocated here, and it allocates only to grow a pooled
//!   buffer for a delta list longer than its capacity. The handler calls
//!   [`Publisher::publish_tick`] once at the end of each `on_tick` with the tick id, the slot
//!   region and the tick's touched list (the delta list's indices, in order of first write).
//!   [`Publisher::set_lost`] is the seed-hint overflow path (§4.7).
//! - [`Observer`] — the consumer side (the renderer thread in windowed mode, the timelapse thread
//!   in headless mode). [`Observer::with_next`] / [`Observer::with_next_timeout`] handle a lost
//!   stream (discard every queued frame, return the buffers, set `RESYNC`) and then hand the next
//!   frame, in tick order, to a closure; the frame's buffer is returned to the handler when the
//!   closure returns. [`Observer::awaiting_full`] is true until the first `FULL` frame is applied
//!   and again after every discard; [`Observer::last_tick`] is the tick id of the last frame
//!   handed out.
//! - [`Frame`] — tick id, [`FrameKind`] and payload bytes: a `FULL` frame's payload is the whole
//!   slot region (`slot_count × 64` bytes); a `DELTA` frame's payload is [`ENTRY_BYTES`]-byte
//!   entries (`index: u32` little-endian, then the slot's 64 bytes), read with
//!   [`Frame::entries`] or [`Frame::entry`].
//! - [`SlotMirror`] — a CPU copy of the slot region that applies frames exactly as the GPU mirror
//!   does (`FULL` replaces, `DELTA` scatters); the structural guarantee of §6.1 is that it equals
//!   the slot region after the tick of the last frame applied.
//!
//! Both queues are `std::sync::mpsc::sync_channel`s, whose bounded ring is allocated when the
//! channel is made, so neither side allocates to send or receive.
use std::sync::atomic::{AtomicU8, AtomicUsize, Ordering};
use std::sync::mpsc::{sync_channel, Receiver, RecvTimeoutError, SyncSender, TryRecvError, TrySendError};
use std::sync::Arc;
use std::time::Duration;

/// Bytes of one `DELTA` entry: the `u32` slot index, then the slot's 64 bytes.
pub const ENTRY_BYTES: usize = 68;

/// The frame-queue bound of `--frame-queue` when it is not given.
pub const DEFAULT_FRAME_QUEUE: usize = 1024;

/// The stream state shared by handler and observer (§6.1).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum StreamState {
    /// Deltas flow.
    Streaming = 0,
    /// A frame was lost: the handler publishes nothing until the observer has discarded its
    /// queue and set `Resync`.
    Lost = 1,
    /// The handler's next tick publishes a `FULL` frame (the initial value).
    Resync = 2,
}

impl StreamState {
    fn from_u8(v: u8) -> StreamState {
        match v {
            0 => StreamState::Streaming,
            1 => StreamState::Lost,
            _ => StreamState::Resync,
        }
    }
}

/// The two kinds of frame.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FrameKind {
    /// The tick's delta list.
    Delta,
    /// A copy of the whole slot region.
    Full,
}

/// One published frame.
#[derive(Debug)]
pub struct Frame {
    /// The tick id of the `on_tick` call that published the frame.
    pub tick: u64,
    pub kind: FrameKind,
    /// `FULL`: the slot region. `DELTA`: `entry_count() × ENTRY_BYTES` bytes of entries.
    pub bytes: Vec<u8>,
}

impl Frame {
    /// The number of `DELTA` entries (`0` for a `FULL` frame).
    pub fn entry_count(&self) -> usize {
        match self.kind {
            FrameKind::Delta => self.bytes.len() / ENTRY_BYTES,
            FrameKind::Full => 0,
        }
    }
    /// `DELTA` entry `k`: the slot index and the slot's 64 bytes.
    pub fn entry(&self, k: usize) -> (u32, &[u8; 64]) {
        let e = &self.bytes[k * ENTRY_BYTES..(k + 1) * ENTRY_BYTES];
        let index = u32::from_le_bytes([e[0], e[1], e[2], e[3]]);
        (index, e[4..68].try_into().expect("64 bytes"))
    }
    /// The `DELTA` entries in order (empty for a `FULL` frame).
    pub fn entries(&self) -> impl Iterator<Item = (u32, &[u8; 64])> + '_ {
        (0..self.entry_count()).map(move |k| self.entry(k))
    }
}

struct Shared {
    state: AtomicU8,
    /// `DELTA` entries in frames queued and not yet received by the observer.
    queued_entries: AtomicUsize,
    /// Frames queued and not yet received.
    queued_frames: AtomicUsize,
    /// The summed capacity, in entries, of every `DELTA` buffer of the pool.
    pool_entries: AtomicUsize,
    frame_queue: usize,
    max_entries: usize,
    base_entries: usize,
    slot_bytes: usize,
}

impl Shared {
    fn state(&self) -> StreamState {
        StreamState::from_u8(self.state.load(Ordering::Acquire))
    }
    fn delta_buffer(&self, entries: usize) -> Frame {
        Frame { tick: 0, kind: FrameKind::Delta, bytes: Vec::with_capacity(entries * ENTRY_BYTES) }
    }
}

/// Makes the frame channel of a table of `slot_count` slots, queueing at most `frame_queue`
/// frames (`--frame-queue`) and `4 × slot_count` `DELTA` entries. Allocates here, once, the
/// pool of `frame_queue` `DELTA` buffers of base capacity `max(1, 4 × slot_count / frame_queue)`
/// entries, the full-frame buffer (`slot_count × 64` bytes) and both bounded rings.
pub fn channel(slot_count: u64, frame_queue: usize) -> (Publisher, Observer) {
    let frame_queue = frame_queue.max(1);
    let slot_bytes = slot_count as usize * 64;
    let max_entries = 4 * slot_count as usize;
    let base_entries = (max_entries / frame_queue).max(1);
    let shared = Arc::new(Shared {
        state: AtomicU8::new(StreamState::Resync as u8),
        queued_entries: AtomicUsize::new(0),
        queued_frames: AtomicUsize::new(0),
        pool_entries: AtomicUsize::new(0),
        frame_queue,
        max_entries,
        base_entries,
        slot_bytes,
    });
    let mut pool = Vec::with_capacity(frame_queue);
    for _ in 0..frame_queue {
        let f = shared.delta_buffer(base_entries);
        shared.pool_entries.fetch_add(f.bytes.capacity() / ENTRY_BYTES, Ordering::AcqRel);
        pool.push(f);
    }
    let (tx, rx) = sync_channel::<Frame>(frame_queue);
    // Every buffer in flight fits the return ring: the pool and the full-frame buffer.
    let (ret_tx, ret_rx) = sync_channel::<Frame>(frame_queue + 1);
    let full = Frame { tick: 0, kind: FrameKind::Full, bytes: vec![0u8; slot_bytes] };
    let publisher = Publisher { shared: shared.clone(), tx, returns: ret_rx, full: Some(full), pool };
    let observer = Observer { shared, rx, returns: ret_tx, awaiting_full: true, last_tick: None };
    (publisher, observer)
}

/// The handler side of the frame channel.
pub struct Publisher {
    shared: Arc<Shared>,
    tx: SyncSender<Frame>,
    returns: Receiver<Frame>,
    /// The full-frame buffer while the handler holds it.
    full: Option<Frame>,
    /// The `DELTA` buffers the handler holds.
    pool: Vec<Frame>,
}

impl Publisher {
    /// The current stream state.
    pub fn state(&self) -> StreamState {
        self.shared.state()
    }

    /// Sets `LOST` (the seed-hint overflow path of §4.7: the tick's delta list is incomplete).
    pub fn set_lost(&self) {
        self.shared.state.store(StreamState::Lost as u8, Ordering::Release);
    }

    /// The `DELTA` buffers the handler holds now (tests).
    pub fn pooled(&self) -> usize {
        self.pool.len()
    }

    /// Takes every buffer the observer has returned: the full-frame buffer back into its place,
    /// `DELTA` buffers into the pool (which has room for all of them).
    fn drain_returns(&mut self) {
        while let Ok(f) = self.returns.try_recv() {
            if f.kind == FrameKind::Full {
                self.full = Some(f);
            } else {
                self.pool.push(f);
            }
        }
    }

    /// Publishes tick `tick` (§6.1): in `RESYNC`, a `FULL` frame of `region` and then
    /// `STREAMING`; in `STREAMING`, a `DELTA` frame of `(index, region[index × 64 ..][..64])` for
    /// every index of `touched` in order, or `LOST` when it fails to be queued (the queue holds
    /// `--frame-queue` frames, no pooled buffer is available, or the queue would hold more than
    /// `4 × slot_count` entries); in `LOST`, nothing. Never blocks; allocates only to grow a
    /// pooled buffer for a delta list longer than its capacity. Returns the kind queued.
    pub fn publish_tick(&mut self, tick: u64, region: &[u8], touched: &[u32]) -> Option<FrameKind> {
        // The state first: a buffer returned before the observer set RESYNC is then in the ring.
        let state = self.state();
        self.drain_returns();
        match state {
            StreamState::Lost => None,
            StreamState::Resync => {
                // The observer returns the full-frame buffer before it sets RESYNC (§6.1).
                let mut f = self.full.take()?;
                f.bytes.copy_from_slice(&region[..self.shared.slot_bytes]);
                f.tick = tick;
                self.shared.queued_frames.fetch_add(1, Ordering::AcqRel);
                match self.tx.try_send(f) {
                    Ok(()) => {
                        self.shared.state.store(StreamState::Streaming as u8, Ordering::Release);
                        Some(FrameKind::Full)
                    }
                    Err(TrySendError::Full(f)) | Err(TrySendError::Disconnected(f)) => {
                        self.shared.queued_frames.fetch_sub(1, Ordering::AcqRel);
                        self.full = Some(f);
                        None
                    }
                }
            }
            StreamState::Streaming => {
                let n = touched.len();
                let sh = self.shared.clone();
                if sh.queued_frames.load(Ordering::Acquire) >= sh.frame_queue || sh.queued_entries.load(Ordering::Acquire) + n > sh.max_entries {
                    self.set_lost();
                    return None;
                }
                let Some(mut f) = self.take_buffer(n) else {
                    self.set_lost();
                    return None;
                };
                f.tick = tick;
                f.kind = FrameKind::Delta;
                for &i in touched {
                    let i = i as usize;
                    f.bytes.extend_from_slice(&(i as u32).to_le_bytes());
                    f.bytes.extend_from_slice(&region[i * 64..i * 64 + 64]);
                }
                sh.queued_entries.fetch_add(n, Ordering::AcqRel);
                sh.queued_frames.fetch_add(1, Ordering::AcqRel);
                match self.tx.try_send(f) {
                    Ok(()) => Some(FrameKind::Delta),
                    Err(TrySendError::Full(f)) | Err(TrySendError::Disconnected(f)) => {
                        sh.queued_entries.fetch_sub(n, Ordering::AcqRel);
                        sh.queued_frames.fetch_sub(1, Ordering::AcqRel);
                        self.pool.push(f);
                        self.set_lost();
                        None
                    }
                }
            }
        }
    }

    /// A pooled `DELTA` buffer, emptied, with room for `n` entries: the first with that
    /// capacity, else the last one grown to it; `None` when the pool is empty.
    fn take_buffer(&mut self, n: usize) -> Option<Frame> {
        let need = n * ENTRY_BYTES;
        let k = self.pool.iter().position(|f| f.bytes.capacity() >= need).or_else(|| self.pool.len().checked_sub(1))?;
        let mut f = self.pool.swap_remove(k);
        f.bytes.clear();
        if f.bytes.capacity() < need {
            let before = f.bytes.capacity() / ENTRY_BYTES;
            f.bytes.reserve_exact(need);
            self.shared.pool_entries.fetch_add(f.bytes.capacity() / ENTRY_BYTES - before, Ordering::AcqRel);
        }
        Some(f)
    }
}

/// The observer side of the frame channel.
pub struct Observer {
    shared: Arc<Shared>,
    rx: Receiver<Frame>,
    returns: SyncSender<Frame>,
    awaiting_full: bool,
    last_tick: Option<u64>,
}

impl Observer {
    /// The current stream state.
    pub fn state(&self) -> StreamState {
        self.shared.state()
    }

    /// True until a `FULL` frame has been handed out, and again after every discard.
    pub fn awaiting_full(&self) -> bool {
        self.awaiting_full
    }

    /// The tick id of the last frame handed out, if any.
    pub fn last_tick(&self) -> Option<u64> {
        self.last_tick
    }

    /// The slot region's size in bytes.
    pub fn slot_bytes(&self) -> usize {
        self.shared.slot_bytes
    }

    /// Returns a buffer to the handler. A `DELTA` buffer that leaves the pool's summed capacity
    /// above `4 × slot_count` entries is dropped and replaced by one of base capacity (§6.1).
    // @spec NC-ZOO-PETRI-VIEW-023
    fn give_back(&self, mut f: Frame) {
        let sh = &self.shared;
        if f.kind == FrameKind::Delta && sh.pool_entries.load(Ordering::Acquire) > sh.max_entries {
            sh.pool_entries.fetch_sub(f.bytes.capacity() / ENTRY_BYTES, Ordering::AcqRel);
            f = sh.delta_buffer(sh.base_entries);
            sh.pool_entries.fetch_add(f.bytes.capacity() / ENTRY_BYTES, Ordering::AcqRel);
        }
        // The return ring holds every buffer in flight, so this fails only if the handler is gone.
        let _ = self.returns.try_send(f);
    }

    /// The summed capacity in entries of the pool's `DELTA` buffers (tests).
    pub fn pool_entries(&self) -> usize {
        self.shared.pool_entries.load(Ordering::Acquire)
    }

    /// When the state is `LOST`: discards every queued frame, returns their buffers, and then
    /// sets `RESYNC` (§6.1). Returns whether it discarded.
    pub fn resync_if_lost(&mut self) -> bool {
        if self.shared.state() != StreamState::Lost {
            return false;
        }
        while let Ok(f) = self.rx.try_recv() {
            self.received(&f);
            self.give_back(f);
        }
        self.awaiting_full = true;
        let _ = self.shared.state.compare_exchange(StreamState::Lost as u8, StreamState::Resync as u8, Ordering::AcqRel, Ordering::Acquire);
        true
    }

    fn received(&self, f: &Frame) {
        self.shared.queued_frames.fetch_sub(1, Ordering::AcqRel);
        if f.kind == FrameKind::Delta {
            self.shared.queued_entries.fetch_sub(f.entry_count(), Ordering::AcqRel);
        }
    }

    fn hand_out<R>(&mut self, f: Frame, apply: impl FnOnce(&Frame) -> R) -> R {
        self.received(&f);
        if f.kind == FrameKind::Full {
            self.awaiting_full = false;
        }
        self.last_tick = Some(f.tick);
        let r = apply(&f);
        self.give_back(f);
        r
    }

    /// Resynchronises a lost stream, then calls `apply` on the next queued frame, if any, and
    /// returns its buffer to the handler. Never blocks.
    pub fn with_next<R>(&mut self, apply: impl FnOnce(&Frame) -> R) -> Option<R> {
        self.resync_if_lost();
        match self.rx.try_recv() {
            Ok(f) => Some(self.hand_out(f, apply)),
            Err(TryRecvError::Empty) | Err(TryRecvError::Disconnected) => None,
        }
    }

    /// As [`Observer::with_next`], waiting up to `timeout` for a frame. Returns `Err(())` when the
    /// handler side is gone and the queue is empty.
    #[allow(clippy::result_unit_err)]
    pub fn with_next_timeout<R>(&mut self, timeout: Duration, apply: impl FnOnce(&Frame) -> R) -> Result<Option<R>, ()> {
        self.resync_if_lost();
        match self.rx.recv_timeout(timeout) {
            Ok(f) => Ok(Some(self.hand_out(f, apply))),
            Err(RecvTimeoutError::Timeout) => Ok(None),
            Err(RecvTimeoutError::Disconnected) => Err(()),
        }
    }
}

/// A CPU copy of the slot region, starting at zero, to which frames are applied in order
/// (§6.1's structural guarantee; the CPU twin of the GPU slot mirror of §6.2).
pub struct SlotMirror {
    pub bytes: Vec<u8>,
}

impl SlotMirror {
    /// `slot_count × 64` zero bytes.
    pub fn new(slot_count: u64) -> SlotMirror {
        SlotMirror { bytes: vec![0u8; slot_count as usize * 64] }
    }
    /// A `FULL` frame replaces the mirror; a `DELTA` frame writes each entry's 64 bytes at
    /// `index × 64`.
    pub fn apply(&mut self, f: &Frame) {
        match f.kind {
            FrameKind::Full => self.bytes.copy_from_slice(&f.bytes),
            FrameKind::Delta => {
                for (i, s) in f.entries() {
                    let i = i as usize * 64;
                    self.bytes[i..i + 64].copy_from_slice(s);
                }
            }
        }
    }
}
