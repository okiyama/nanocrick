//! Bounded SPSC stage ring (runtime-design §2): a fixed slot array allocated once, with atomic
//! producer and consumer cursors. A side that finds the ring full (producer) or empty (consumer)
//! parks its thread; the other side unparks it after moving its cursor. Nothing here allocates
//! after `channel` returns (NC-LIB-RT-033).
use std::cell::UnsafeCell;
use std::mem::MaybeUninit;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering::SeqCst};
use std::sync::{Arc, OnceLock};
use std::thread::{self, Thread};

struct Shared<T> {
    slots: Box<[UnsafeCell<MaybeUninit<T>>]>,
    mask: usize,
    /// Next slot to read; written only by the consumer.
    head: AtomicUsize,
    /// Next slot to write; written only by the producer.
    tail: AtomicUsize,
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
        let (h, t) = (*self.head.get_mut(), *self.tail.get_mut());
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
        head: AtomicUsize::new(0),
        tail: AtomicUsize::new(0),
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

impl<T> Receiver<T> {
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
