//! The DVR ring of barrier snapshots (ants-design §7).

/// Up to `depth` raw slot regions with their epoch and tick ids, allocated when the run starts.
/// Logical index `0` is the oldest entry, `len() - 1` the newest.
pub struct DvrRing {
    entries: Vec<Box<[u8]>>,
    epochs: Vec<u64>,
    ticks: Vec<u64>,
    head: usize,
    len: usize,
    /// An entry the handler loads at the start of its next `on_tick` (§7.3).
    pending_load: Option<usize>,
}

impl DvrRing {
    /// A ring of `depth` entries of `slot_bytes` each (`depth == 0` disables the DVR).
    pub fn new(depth: usize, slot_bytes: usize) -> DvrRing {
        DvrRing {
            entries: (0..depth).map(|_| vec![0u8; slot_bytes].into_boxed_slice()).collect(),
            epochs: vec![0; depth],
            ticks: vec![0; depth],
            head: 0,
            len: 0,
            pending_load: None,
        }
    }
    /// The ring depth.
    pub fn depth(&self) -> usize {
        self.entries.len()
    }
    /// The number of entries held.
    pub fn len(&self) -> usize {
        self.len
    }
    /// True when no entry is held.
    pub fn is_empty(&self) -> bool {
        self.len == 0
    }
    fn phys(&self, k: usize) -> usize {
        (self.head + k) % self.entries.len()
    }
    /// Copies `bytes` in as the newest entry, replacing the oldest when full; no allocation.
    pub fn capture(&mut self, epoch: u64, tick: u64, bytes: &[u8]) {
        let d = self.entries.len();
        if d == 0 {
            return;
        }
        let slot = if self.len < d {
            self.len += 1;
            self.phys(self.len - 1)
        } else {
            let s = self.head;
            self.head = (self.head + 1) % d;
            s
        };
        self.entries[slot].copy_from_slice(bytes);
        self.epochs[slot] = epoch;
        self.ticks[slot] = tick;
    }
    /// Entry `k` (0 = oldest): `(epoch, tick, slot bytes)`.
    pub fn get(&self, k: usize) -> (u64, u64, &[u8]) {
        assert!(k < self.len, "DVR entry {k} of {}", self.len);
        let p = self.phys(k);
        (self.epochs[p], self.ticks[p], &self.entries[p])
    }
    /// Drops every entry newer than `k`.
    pub fn truncate_after(&mut self, k: usize) {
        self.len = self.len.min(k + 1);
    }
    /// Sets the entry to load at the next tick.
    pub fn set_pending_load(&mut self, k: Option<usize>) {
        self.pending_load = k;
    }
    /// The pending load, if any.
    pub fn pending_load(&self) -> Option<usize> {
        self.pending_load
    }
    pub(crate) fn take_pending_load(&mut self) -> Option<usize> {
        self.pending_load.take()
    }
}
