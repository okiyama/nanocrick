//! Bounded SPSC stage ring (runtime-design §2): a fixed slot array allocated once, with atomic
//! producer and consumer cursors on separate cache lines. A side that finds the ring full
//! (producer) or empty (consumer) parks its thread; the other side unparks it after moving its
//! cursor. `send_all` and `recv_batch` move a cursor once per stretch of elements. Nothing here
//! allocates after `channel` returns (NC-CORE-RT-033).
use std::cell::UnsafeCell;
use std::mem::MaybeUninit;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering::SeqCst};
use std::sync::{Arc, OnceLock};
use std::thread::{self, Thread};

/// A cursor alone on its cache line, so the producer's and the consumer's stores do not share one.
#[repr(align(64))]
struct Cursor(AtomicUsize);

impl std::ops::Deref for Cursor {
    type Target = AtomicUsize;
    fn deref(&self) -> &AtomicUsize {
        &self.0
    }
}

struct Shared<T> {
    slots: Box<[UnsafeCell<MaybeUninit<T>>]>,
    mask: usize,
    /// Next slot to read; written only by the consumer.
    head: Cursor,
    /// Next slot to write; written only by the producer.
    tail: Cursor,
    /// Set when either end is dropped.
    closed: AtomicBool,
    producer: OnceLock<Thread>,
    consumer: OnceLock<Thread>,
    producer_parked: AtomicBool,
    consumer_parked: AtomicBool,
}

// SAFETY: a slot is accessed by the producer only while it is outside `head..tail` and by the
// consumer only while it is inside; the SeqCst cursor stores publish each hand-over.
unsafe impl<T: Send> Send for Shared<T> {}
unsafe impl<T: Send> Sync for Shared<T> {}

impl<T> Drop for Shared<T> {
    fn drop(&mut self) {
        let (h, t) = (*self.head.0.get_mut(), *self.tail.0.get_mut());
        for i in h..t {
            // SAFETY: slots in `head..tail` hold initialized values that nobody else will read.
            unsafe { self.slots[i & self.mask].get_mut().assume_init_drop() }
        }
    }
}

fn wake(parked: &AtomicBool, who: &OnceLock<Thread>) {
    if parked.load(SeqCst) {
        if let Some(t) = who.get() {
            t.unpark();
        }
    }
}

pub(crate) struct Sender<T>(Arc<Shared<T>>);
pub(crate) struct Receiver<T>(Arc<Shared<T>>);

/// A ring of `capacity` (a power of two, at least 1) elements.
pub(crate) fn channel<T>(capacity: usize) -> (Sender<T>, Receiver<T>) {
    assert!(capacity.is_power_of_two(), "ring capacity {capacity}");
    let shared = Arc::new(Shared {
        slots: (0..capacity).map(|_| UnsafeCell::new(MaybeUninit::uninit())).collect(),
        mask: capacity - 1,
        head: Cursor(AtomicUsize::new(0)),
        tail: Cursor(AtomicUsize::new(0)),
        closed: AtomicBool::new(false),
        producer: OnceLock::new(),
        consumer: OnceLock::new(),
        producer_parked: AtomicBool::new(false),
        consumer_parked: AtomicBool::new(false),
    });
    (Sender(shared.clone()), Receiver(shared))
}

impl<T> Sender<T> {
    /// Appends `v`, parking while the ring is full. `Err(v)` once the receiver is gone.
    #[cfg(test)]
    pub(crate) fn send(&self, v: T) -> Result<(), T> {
        let s = &*self.0;
        let t = s.tail.load(SeqCst);
        loop {
            if s.closed.load(SeqCst) {
                return Err(v);
            }
            if t - s.head.load(SeqCst) <= s.mask {
                break;
            }
            s.producer.get_or_init(thread::current);
            s.producer_parked.store(true, SeqCst);
            if t - s.head.load(SeqCst) > s.mask && !s.closed.load(SeqCst) {
                thread::park();
            }
            s.producer_parked.store(false, SeqCst);
        }
        // SAFETY: slot `t` is outside `head..tail`, so the consumer does not touch it.
        unsafe { (*s.slots[t & s.mask].get()).write(v) };
        s.tail.store(t + 1, SeqCst);
        wake(&s.consumer_parked, &s.consumer);
        Ok(())
    }
}

impl<T> Sender<T> {
    /// Appends every element of `items` in order, filling the free slots it finds and then
    /// moving the producer cursor once per stretch; parks while the ring is full. Leaves `items`
    /// empty. `Err` once the receiver is gone (the elements not yet handed over are dropped).
    pub(crate) fn send_all(&self, items: &mut Vec<T>) -> Result<(), ()> {
        let s = &*self.0;
        let mut it = items.drain(..);
        let mut next = it.next();
        let mut t = s.tail.load(SeqCst);
        while next.is_some() {
            let free = loop {
                if s.closed.load(SeqCst) {
                    return Err(());
                }
                let free = s.mask + 1 - (t - s.head.load(SeqCst));
                if free > 0 {
                    break free;
                }
                s.producer.get_or_init(thread::current);
                s.producer_parked.store(true, SeqCst);
                if t - s.head.load(SeqCst) > s.mask && !s.closed.load(SeqCst) {
                    thread::park();
                }
                s.producer_parked.store(false, SeqCst);
            };
            let mut k = 0;
            while k < free {
                let Some(v) = next.take() else { break };
                // SAFETY: slot `t + k` is outside `head..tail` (fewer than `free` slots are in
                // use past `t`), so the consumer does not touch it.
                unsafe { (*s.slots[(t + k) & s.mask].get()).write(v) };
                k += 1;
                next = it.next();
            }
            t += k;
            s.tail.store(t, SeqCst);
            wake(&s.consumer_parked, &s.consumer);
        }
        Ok(())
    }
}

impl<T> Receiver<T> {
    /// Waits for at least one element, then moves up to `max` (at least 1) of those ready into
    /// `out`, stopping after the first for which `boundary` is true, and moves the consumer cursor
    /// once. `Err` once the ring is empty and the sender is gone.
    pub(crate) fn recv_batch(&self, out: &mut Vec<T>, max: usize, boundary: impl Fn(&T) -> bool) -> Result<(), ()> {
        let s = &*self.0;
        let h = s.head.load(SeqCst);
        let t = loop {
            let t = s.tail.load(SeqCst);
            if t != h {
                break t;
            }
            if s.closed.load(SeqCst) {
                let t = s.tail.load(SeqCst);
                if t != h {
                    break t;
                }
                return Err(());
            }
            s.consumer.get_or_init(thread::current);
            s.consumer_parked.store(true, SeqCst);
            if s.tail.load(SeqCst) == h && !s.closed.load(SeqCst) {
                thread::park();
            }
            s.consumer_parked.store(false, SeqCst);
        };
        let mut k = 0;
        while h + k != t && k < max.max(1) {
            // SAFETY: slot `h + k` is inside `head..tail`: initialized, and the producer does not
            // touch it until the cursor store below.
            let v = unsafe { (*s.slots[(h + k) & s.mask].get()).assume_init_read() };
            k += 1;
            let stop = boundary(&v);
            out.push(v);
            if stop {
                break;
            }
        }
        s.head.store(h + k, SeqCst);
        wake(&s.producer_parked, &s.producer);
        Ok(())
    }

    #[cfg(test)]
    fn take(&self, h: usize) -> T {
        let s = &*self.0;
        // SAFETY: slot `h` is inside `head..tail`: initialized, and the producer does not touch it.
        let v = unsafe { (*s.slots[h & s.mask].get()).assume_init_read() };
        s.head.store(h + 1, SeqCst);
        wake(&s.producer_parked, &s.producer);
        v
    }
    /// The next element, parking while the ring is empty. `Err` once it is empty and the sender
    /// is gone.
    #[cfg(test)]
    pub(crate) fn recv(&self) -> Result<T, ()> {
        let s = &*self.0;
        let h = s.head.load(SeqCst);
        loop {
            if s.tail.load(SeqCst) != h {
                return Ok(self.take(h));
            }
            if s.closed.load(SeqCst) {
                return if s.tail.load(SeqCst) != h { Ok(self.take(h)) } else { Err(()) };
            }
            s.consumer.get_or_init(thread::current);
            s.consumer_parked.store(true, SeqCst);
            if s.tail.load(SeqCst) == h && !s.closed.load(SeqCst) {
                thread::park();
            }
            s.consumer_parked.store(false, SeqCst);
        }
    }
    /// The next element if one is ready.
    #[cfg(test)]
    pub(crate) fn try_recv(&self) -> Option<T> {
        let s = &*self.0;
        let h = s.head.load(SeqCst);
        (s.tail.load(SeqCst) != h).then(|| self.take(h))
    }
}

impl<T> Drop for Sender<T> {
    fn drop(&mut self) {
        self.0.closed.store(true, SeqCst);
        wake(&self.0.consumer_parked, &self.0.consumer);
    }
}

impl<T> Drop for Receiver<T> {
    fn drop(&mut self) {
        self.0.closed.store(true, SeqCst);
        wake(&self.0.producer_parked, &self.0.producer);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // @spec NC-CORE-RT-033
    #[test]
    fn batches_arrive_in_order_stop_after_a_boundary_and_respect_the_capacity() {
        for cap in [1, 2, 4, 1024] {
            let (tx, rx) = channel::<u64>(cap);
            let n = 50_000u64;
            let h = thread::spawn(move || {
                let mut next = 0u64;
                while next < n {
                    // Sub-batches of 1..=37 elements.
                    let len = 1 + next % 37;
                    let mut v: Vec<u64> = (next..(next + len).min(n)).collect();
                    next += v.len() as u64;
                    tx.send_all(&mut v).unwrap();
                    assert!(v.is_empty());
                }
            });
            let mut got = Vec::new();
            let mut out = Vec::new();
            while (got.len() as u64) < n {
                out.clear();
                // Every multiple of 100 ends a batch; at most 64 per batch.
                rx.recv_batch(&mut out, 64, |&x| x % 100 == 0).unwrap();
                assert!(!out.is_empty() && out.len() <= 64, "capacity {cap}");
                assert!(out[..out.len() - 1].iter().all(|x| x % 100 != 0), "capacity {cap}: nothing after a boundary in one batch: {out:?}");
                got.extend_from_slice(&out);
            }
            h.join().unwrap();
            assert_eq!(got, (0..n).collect::<Vec<_>>(), "capacity {cap}");
            assert!(rx.recv_batch(&mut out, 64, |_| false).is_err(), "the sender is gone");
        }
        // A receiver that is gone: the remaining elements are dropped, the sender sees Err.
        let (tx, rx) = channel::<Arc<()>>(2);
        drop(rx);
        let a = Arc::new(());
        let mut v = vec![a.clone(), a.clone(), a.clone()];
        assert!(tx.send_all(&mut v).is_err());
        assert!(v.is_empty());
        assert_eq!(Arc::strong_count(&a), 1);
    }

    #[test]
    fn delivers_in_order_across_threads_and_reports_disconnects() {
        for cap in [1, 2, 1024] {
            let (tx, rx) = channel::<Box<u64>>(cap);
            let n = 100_000u64;
            let h = thread::spawn(move || {
                for i in 0..n {
                    tx.send(Box::new(i)).unwrap();
                }
            });
            for i in 0..n {
                let v = if i % 3 == 0 { rx.try_recv().map(Ok).unwrap_or_else(|| rx.recv()) } else { rx.recv() };
                assert_eq!(*v.unwrap(), i, "capacity {cap}");
            }
            h.join().unwrap();
            assert!(rx.recv().is_err(), "the sender is gone");
        }
        let (tx, rx) = channel::<String>(2);
        drop(rx);
        assert_eq!(tx.send("x".into()), Err("x".to_string()));
        // Elements still in the ring are dropped with it.
        let (tx, rx) = channel::<Arc<()>>(4);
        let a = Arc::new(());
        tx.send(a.clone()).unwrap();
        tx.send(a.clone()).unwrap();
        drop((tx, rx));
        assert_eq!(Arc::strong_count(&a), 1);
    }
}
