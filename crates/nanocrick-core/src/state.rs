//! Live state table and dirty tracking (state-design §2–3).
use nc_abi::{bytemuck::Zeroable, StateSlot};
use std::cell::UnsafeCell;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};

const PAGE: usize = 4096;
const SLOTS_PER_PAGE: u64 = 64;

/// Live state: `align4096(slot_count * 64)` zeroed bytes of 64-byte-aligned process memory.
///
/// The table is shared by every stage thread. Slot bytes are written only through
/// raw-pointer field accessors (`SlotRef`), never through `&mut StateSlot`, and the
/// operator ownership rule keeps concurrent writers on disjoint bytes.
pub struct StateTable {
    /// `page_count * 64` slots: the logical slots, then the zero tail up to the 4 KiB boundary.
    slots: Box<[UnsafeCell<StateSlot>]>,
    slot_count: u64,
    /// A whole-table dirty request (`mark_all_dirty`) not yet consumed by a barrier commit.
    all_dirty: AtomicBool,
    /// A tick handler is running: the write accessors mark the pages whose bytes they change.
    tick_tracking: AtomicBool,
    /// Those pages, one bit each as in `DirtyBitmap`.
    tick_pages: Box<[AtomicU64]>,
}

// SAFETY: all shared mutation goes through raw pointers into `UnsafeCell`s. Stage threads
// write pairwise-disjoint bytes (build-time ownership check), whole-table reads and
// writes (`as_bytes`, `write_slot`, restore loads) happen only while every stage is
// quiesced at a barrier or before the stages start, ordered by channel synchronization.
unsafe impl Sync for StateTable {}

impl StateTable {
    /// A zeroed table of `slot_count` slots (padded to a whole number of 4 KiB pages).
    // @spec NC-CORE-STATE-001
    pub fn new(slot_count: u64) -> StateTable {
        let n = page_count(slot_count) * SLOTS_PER_PAGE;
        let slots = (0..n).map(|_| UnsafeCell::new(StateSlot::zeroed())).collect();
        let tick_pages = (0..page_count(slot_count).div_ceil(64)).map(|_| AtomicU64::new(0)).collect();
        StateTable { slots, slot_count, all_dirty: AtomicBool::new(false), tick_tracking: AtomicBool::new(false), tick_pages }
    }
    /// The number of logical slots.
    pub fn slot_count(&self) -> u64 {
        self.slot_count
    }
    fn base(&self) -> *mut u8 {
        UnsafeCell::raw_get(self.slots.as_ptr()) as *mut u8
    }
    fn len_bytes(&self) -> usize {
        self.slots.len() * 64
    }
    /// The whole allocation, including the zero tail up to the 4 KiB boundary.
    ///
    /// Callers read it only while no stage is writing (barrier commit, tests).
    pub fn as_bytes(&self) -> &[u8] {
        // SAFETY: `base()` points to `len_bytes()` initialized bytes owned by `self`;
        // the lifetime is tied to `&self`, and no stage writes while this is read.
        unsafe { std::slice::from_raw_parts(self.base(), self.len_bytes()) }
    }
    /// Starts recording the pages the write accessors change (before a tick handler).
    #[cfg_attr(not(feature = "fs"), allow(dead_code))]
    pub(crate) fn track_writes(&self) {
        self.tick_tracking.store(true, Ordering::Relaxed);
    }
    /// Stops recording and moves the recorded pages into `into`.
    #[cfg_attr(not(feature = "fs"), allow(dead_code))]
    pub(crate) fn take_tracked(&self, into: &mut DirtyBitmap) {
        self.tick_tracking.store(false, Ordering::Relaxed);
        for (w, t) in into.words.iter_mut().zip(self.tick_pages.iter()) {
            *w |= t.swap(0, Ordering::Relaxed);
        }
    }
    /// Marks the page of `domain_id` if writes are being recorded.
    #[inline]
    pub(crate) fn note_access(&self, domain_id: u32) {
        if self.tick_tracking.load(Ordering::Relaxed) {
            self.tick_pages[(domain_id >> 12) as usize].fetch_or(1 << (domain_id >> 6 & 63), Ordering::Relaxed);
        }
    }
    /// As `note_access`, but only if `new` differs from the bytes at `offset`. Called before the write.
    #[inline]
    pub(crate) fn note_write(&self, domain_id: u32, offset: usize, new: &[u8]) {
        if self.tick_tracking.load(Ordering::Relaxed) {
            debug_assert!(offset + new.len() <= 64);
            // SAFETY: in-bounds bytes of one slot, which the caller is about to write and so holds exclusively.
            let old = unsafe { std::slice::from_raw_parts(self.byte_ptr(domain_id, offset), new.len()) };
            if old != new {
                self.note_access(domain_id);
            }
        }
    }
    /// Pointer to byte `offset` of slot `domain_id`.
    pub(crate) fn byte_ptr(&self, domain_id: u32, offset: usize) -> *mut u8 {
        assert!((domain_id as u64) < self.slot_count && offset < 64, "slot {domain_id} out of range");
        // SAFETY: the index is in bounds of the allocation (checked above).
        unsafe { self.base().add(domain_id as usize * 64 + offset) }
    }
    /// Copies out one slot's 64 bytes. Callers read it only while no stage writes that slot
    /// (a tick handler, a barrier, tests).
    pub fn read_slot(&self, domain_id: u32) -> [u8; 64] {
        let mut out = [0u8; 64];
        // SAFETY: `byte_ptr` checks the slot is in bounds; its 64 bytes are initialized and no
        // thread writes them during this copy (caller contract above).
        unsafe { std::ptr::copy_nonoverlapping(self.byte_ptr(domain_id, 0), out.as_mut_ptr(), 64) };
        out
    }
    /// Writes one slot's 64 bytes (test and restore helper).
    pub fn write_slot(&self, domain_id: u32, bytes: &[u8; 64]) {
        self.note_write(domain_id, 0, bytes);
        let p = self.byte_ptr(domain_id, 0);
        // SAFETY: `p` addresses 64 in-bounds bytes of this slot; the caller holds the slot
        // exclusively (no stage is running an operator on it).
        unsafe { std::ptr::copy_nonoverlapping(bytes.as_ptr(), p, 64) }
    }
    /// Reads the bytes of slot `domain_id` selected by `mask` (bit i = byte i); other bytes
    /// read as zero and are never touched, so bytes another stage may write concurrently
    /// are not read.
    #[cfg_attr(not(feature = "fs"), allow(dead_code))]
    pub(crate) fn read_masked(&self, domain_id: u32, mask: u64) -> [u8; 64] {
        let mut out = [0u8; 64];
        for (i, b) in out.iter_mut().enumerate() {
            if mask >> i & 1 == 1 {
                // SAFETY: in-bounds byte of this slot that no other thread writes now.
                *b = unsafe { self.byte_ptr(domain_id, i).read() };
            }
        }
        out
    }
    /// Copies `slots` (`slot_count * 64` bytes) into the table and zeroes the tail.
    // @spec NC-CORE-STATE-049
    pub fn load(&self, slots: &[u8]) {
        assert_eq!(slots.len() as u64, self.slot_count * 64);
        if self.tick_tracking.load(Ordering::Relaxed) {
            self.mark_all_dirty();
        }
        // SAFETY: both ranges are in bounds and disjoint; called before any stage starts.
        unsafe {
            std::ptr::copy_nonoverlapping(slots.as_ptr(), self.base(), slots.len());
            std::ptr::write_bytes(self.base().add(slots.len()), 0, self.len_bytes() - slots.len());
        }
    }
    /// Exclusive typed access to the `slot_count` canonical slots (never the zero tail).
    // @spec NC-CORE-STATE-049
    pub fn slots_mut(&mut self) -> &mut [StateSlot] {
        // SAFETY: `UnsafeCell<StateSlot>` is `repr(transparent)`, so the allocation holds
        // `slots.len() >= slot_count` contiguous `StateSlot`s; `&mut self` makes this the only
        // access to them, and the slice stops at `slot_count`, leaving the zero tail untouched.
        unsafe { std::slice::from_raw_parts_mut(self.base() as *mut StateSlot, self.slot_count as usize) }
    }
    /// Requests that the next barrier commit set every page bit `0 .. page_count - 1` in `D`,
    /// so it (and the next commit to the other file) rewrites and rehashes every slot page.
    /// For writers that change slot bytes outside operator dispatch, which no private dirty
    /// bitmap sees: the runtime after a tick handler, or an owner restoring a table snapshot.
    // @spec NC-CORE-STATE-006
    pub fn mark_all_dirty(&self) {
        self.all_dirty.store(true, Ordering::Release);
    }
    /// Consumes a pending `mark_all_dirty` request.
    #[cfg_attr(not(feature = "fs"), allow(dead_code))]
    pub(crate) fn take_all_dirty(&self) -> bool {
        self.all_dirty.swap(false, Ordering::AcqRel)
    }
    /// Zeroes the whole table (fresh start).
    #[cfg_attr(not(feature = "fs"), allow(dead_code))]
    pub(crate) fn zero(&self) {
        // SAFETY: in-bounds; called before any stage starts.
        unsafe { std::ptr::write_bytes(self.base(), 0, self.len_bytes()) }
    }
    /// Field-granular access to slot `domain_id`; panics when it is not below `slot_count`.
    #[cfg(feature = "fs")]
    pub fn slot(&self, domain_id: u32) -> crate::pipeline::SlotRef<'_> {
        crate::pipeline::SlotRef::new(self, domain_id)
    }
}

/// `page_count = ceil(slot_count / 64)`.
// @spec NC-CORE-STATE-002
pub fn page_count(slot_count: u64) -> u64 {
    slot_count.div_ceil(SLOTS_PER_PAGE)
}

/// Byte length of the padded live table and of the savepoint slot region.
pub(crate) fn slot_region_len(slot_count: u64) -> u64 {
    page_count(slot_count) * PAGE as u64
}

/// A private dirty-page bitmap: one bit per 4 KiB (64-slot) page.
#[derive(Clone, Debug)]
pub struct DirtyBitmap {
    words: Vec<u64>,
    page_count: u64,
}

#[cfg_attr(not(feature = "fs"), allow(dead_code))]
impl DirtyBitmap {
    /// An all-clear bitmap with one bit per page of a `slot_count`-slot table.
    // @spec NC-CORE-STATE-002
    pub fn new(slot_count: u64) -> DirtyBitmap {
        let pc = page_count(slot_count);
        DirtyBitmap { words: vec![0; pc.div_ceil(64) as usize], page_count: pc }
    }
    /// Marks the page holding `domain_id`.
    // @spec NC-CORE-STATE-003
    pub fn mark(&mut self, domain_id: u32) {
        let p = (domain_id >> 6) as u64;
        if p < self.page_count {
            self.words[(p >> 6) as usize] |= 1 << (p & 63);
        }
    }
    /// The bitmap words; page `p` is bit `p & 63` of word `p >> 6`.
    pub fn words(&self) -> &[u64] {
        &self.words
    }
    pub(crate) fn clear(&mut self) {
        self.words.iter_mut().for_each(|w| *w = 0);
    }
    /// Sets bits `0 .. page_count - 1`, leaving bits `>= page_count` zero.
    pub(crate) fn set_all(&mut self) {
        let pc = self.page_count;
        for (i, w) in self.words.iter_mut().enumerate() {
            let lo = i as u64 * 64;
            let n = pc.saturating_sub(lo).min(64);
            *w = if n == 64 { u64::MAX } else { (1u64 << n) - 1 };
        }
    }
    pub(crate) fn or_from(&mut self, other: &DirtyBitmap) {
        for (a, b) in self.words.iter_mut().zip(&other.words) {
            *a |= *b;
        }
    }
    /// Set page indices in ascending order.
    pub(crate) fn pages(&self) -> impl Iterator<Item = u64> + '_ {
        self.words.iter().enumerate().flat_map(|(i, &w)| (0..64u64).filter(move |b| w >> b & 1 == 1).map(move |b| i as u64 * 64 + b))
    }
}
