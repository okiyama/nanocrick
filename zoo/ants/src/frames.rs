//! The handler-to-renderer handoff: a pre-allocated triple buffer, newest frame wins
//! (ants-design §6.1).
use std::cell::UnsafeCell;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Mutex;

const NEW: usize = 4;
const NO_TICK: u64 = u64::MAX;

struct Buf {
    tick: u64,
    bytes: Box<[u8]>,
}

/// Three slot-region buffers: the writer (the tick handler) fills its back buffer and swaps it
/// with the middle in one atomic exchange; a reader swaps the middle with its front buffer.
pub struct Frames {
    bufs: [UnsafeCell<Buf>; 3],
    /// Index of the middle buffer, `| NEW` when it holds a frame no reader has taken.
    middle: AtomicUsize,
    /// The writer's back buffer (only the one writer touches it).
    back: AtomicUsize,
    /// The reader's front buffer; the lock serialises readers.
    front: Mutex<usize>,
}

// SAFETY: buffer `back` is touched only by the single writer, buffer `front` only under the
// reader lock, and ownership of the middle buffer moves by atomic exchange (AcqRel), so no
// buffer is accessed by two threads at once.
unsafe impl Sync for Frames {}
unsafe impl Send for Frames {}

impl Frames {
    /// Three buffers of `slot_bytes` bytes each.
    pub fn new(slot_bytes: usize) -> Frames {
        let mk = || UnsafeCell::new(Buf { tick: NO_TICK, bytes: vec![0u8; slot_bytes].into_boxed_slice() });
        Frames { bufs: [mk(), mk(), mk()], middle: AtomicUsize::new(1), back: AtomicUsize::new(0), front: Mutex::new(2) }
    }

    /// Copies `bytes` into the back buffer tagged `tick` and publishes it; never waits and never
    /// allocates. Only one thread at a time may publish (the pipeline's terminal stage).
    // @spec NC-ZOO-ANTS-VIEW-001
    pub fn publish(&self, tick: u64, bytes: &[u8]) {
        let b = self.back.load(Ordering::Relaxed);
        // SAFETY: the back buffer belongs to the writer until the exchange below.
        let buf = unsafe { &mut *self.bufs[b].get() };
        buf.bytes.copy_from_slice(bytes);
        buf.tick = tick;
        let old = self.middle.swap(b | NEW, Ordering::AcqRel);
        self.back.store(old & 3, Ordering::Relaxed);
    }

    /// Takes the newest frame if one arrived since the last take and calls `f(tick, bytes)` on it.
    pub fn take_new<R>(&self, f: impl FnOnce(u64, &[u8]) -> R) -> Option<R> {
        let mut front = self.front.lock().unwrap_or_else(|e| e.into_inner());
        if self.middle.load(Ordering::Acquire) & NEW == 0 {
            return None;
        }
        let old = self.middle.swap(*front, Ordering::AcqRel);
        *front = old & 3;
        // SAFETY: the front buffer belongs to the reader holding the lock.
        let buf = unsafe { &*self.bufs[*front].get() };
        Some(f(buf.tick, &buf.bytes))
    }

    /// Calls `f(tick, bytes)` on the newest frame published so far (taking a new one first),
    /// or returns `None` when nothing was ever published.
    pub fn with_newest<R>(&self, f: impl FnOnce(u64, &[u8]) -> R) -> Option<R> {
        let mut front = self.front.lock().unwrap_or_else(|e| e.into_inner());
        if self.middle.load(Ordering::Acquire) & NEW != 0 {
            let old = self.middle.swap(*front, Ordering::AcqRel);
            *front = old & 3;
        }
        // SAFETY: as in `take_new`.
        let buf = unsafe { &*self.bufs[*front].get() };
        (buf.tick != NO_TICK).then(|| f(buf.tick, &buf.bytes))
    }
}
