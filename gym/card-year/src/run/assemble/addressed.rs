// lane: settle
//! Which approvals a settlement step visits (`engine-design.md` §4.1): [`Noting`] notes the approval slots
//! that the records of the source address, and [`Visits`] tells the handler which of them to visit.
//!
//! `SETTLE` ids are `NC-GYM-CARD-ENGINE-SETTLE`.

use crate::wire::{RecordKind, RunConstants, SlotKind};
use nanocrick::{NcError, Source, WireRecord};
use std::ops::Range;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

/// Noted slots held at most (SETTLE-074).
pub const CAPACITY: usize = 65_536;

/// The noted slots, those of earlier pulls first. Its memory is allocated once.
struct Queue {
    slots: Vec<u32>,
    /// How many of `slots` come from pulls before the current one.
    earlier: usize,
    /// Whether a slot of an earlier pull, or of the current one, found no room.
    lost_earlier: bool,
    lost: bool,
}

impl Queue {
    /// A pull has returned these records: those of the pull before are handed on, all of them.
    // @spec NC-GYM-CARD-ENGINE-SETTLE-074, NC-GYM-CARD-ENGINE-SETTLE-079
    fn add_pull(&mut self, slots: impl Iterator<Item = u32>) {
        self.earlier = self.slots.len();
        self.lost_earlier |= self.lost;
        self.lost = false;
        for slot in slots {
            if self.slots.len() < CAPACITY {
                self.slots.push(slot);
            } else {
                self.lost = true;
            }
        }
    }

    /// Copies the slots to `listed` and forgets those of earlier pulls, whose legs are all applied. Returns whether
    /// a slot was lost.
    fn take(&mut self, listed: &mut Vec<u32>) -> bool {
        listed.extend_from_slice(&self.slots);
        self.slots.drain(..self.earlier);
        self.earlier = 0;
        let lost = self.lost_earlier || self.lost;
        self.lost_earlier = false;
        lost
    }
}

fn locked(queue: &Mutex<Queue>) -> MutexGuard<'_, Queue> {
    queue.lock().unwrap_or_else(PoisonError::into_inner)
}

/// The caller's source, with the approval slots its records address noted for the handler.
pub struct Noting<S> {
    inner: S,
    approvals: Range<u64>,
    queue: Arc<Mutex<Queue>>,
}

/// The handler's side: what the next step visits.
pub struct Visits {
    /// `None` for a handler without a source, which always scans.
    queue: Option<Arc<Mutex<Queue>>>,
    /// The slots of the step at hand, ascending, each once.
    listed: Vec<u32>,
    /// Whether the table may hold a due approval that no noted slot names.
    scan_next: bool,
}

/// Puts the noting wrapper around a source and returns it with the handler's side.
pub fn note<S: Source>(source: S, constants: &RunConstants) -> (Noting<S>, Visits) {
    let slots = Vec::with_capacity(CAPACITY);
    let queue = Arc::new(Mutex::new(Queue { slots, earlier: 0, lost_earlier: false, lost: false }));
    let noting = Noting { inner: source, approvals: constants.slots(SlotKind::Approval), queue: queue.clone() };
    (noting, Visits { queue: Some(queue), listed: Vec::with_capacity(CAPACITY), scan_next: true })
}

impl<S: Source> Source for Noting<S> {
    /// Notes the slots before the engine sees the records. It judges no record: one that is dead-lettered later costs
    /// a visit and changes nothing.
    // @spec NC-GYM-CARD-ENGINE-SETTLE-070, NC-GYM-CARD-ENGINE-SETTLE-078
    fn pull(&mut self, buf: &mut [WireRecord]) -> Result<usize, NcError> {
        let n = self.inner.pull(buf)?;
        let records = buf.iter().take(n);
        let legs = records.filter(|r| r.category_code == RecordKind::AuthRecord.code() || r.category_code == RecordKind::Clearing.code());
        let approvals = &self.approvals;
        locked(&self.queue).add_pull(legs.map(|r| r.domain_id).filter(|&slot| approvals.contains(&u64::from(slot))));
        Ok(n)
    }
    fn seek(&mut self, record_index: u64) -> Result<(), NcError> {
        self.inner.seek(record_index)
    }
    fn len_records(&self) -> Option<u64> {
        self.inner.len_records()
    }
    fn sidecar_offset(&self) -> u64 {
        self.inner.sidecar_offset()
    }
    fn restore_sidecar(&mut self, committed: u64) -> Result<(), NcError> {
        self.inner.restore_sidecar(committed)
    }
}

impl Visits {
    /// A full scan at every step.
    // @spec NC-GYM-CARD-ENGINE-SETTLE-073
    pub fn everything() -> Visits {
        Visits { queue: None, listed: Vec::new(), scan_next: true }
    }

    /// The approval slots an effective TICK has to visit beside those of the windows, ascending and each once, or
    /// `None` for a full scan. Called once for each effective TICK and for no other. It allocates nothing: the list
    /// has room for a full queue.
    // @spec NC-GYM-CARD-ENGINE-SETTLE-070, NC-GYM-CARD-ENGINE-SETTLE-072, NC-GYM-CARD-ENGINE-SETTLE-074, NC-GYM-CARD-ENGINE-SETTLE-077, NC-GYM-CARD-ENGINE-SETTLE-079
    pub fn take(&mut self) -> Option<&[u32]> {
        self.listed.clear();
        let lost = locked(self.queue.as_ref()?).take(&mut self.listed);
        if lost || self.scan_next {
            return None;
        }
        self.listed.sort_unstable();
        self.listed.dedup();
        Some(&self.listed)
    }

    /// The step is done; `due` tells whether it left an approval due.
    // @spec NC-GYM-CARD-ENGINE-SETTLE-075
    pub fn settled(&mut self, due: bool) {
        self.scan_next = due;
    }
}

/// Whether a step compares the index with a full scan before it writes: in builds with debug assertions.
// @spec NC-GYM-CARD-ENGINE-SETTLE-076
pub const COMPARED_WITH_THE_SCAN: bool = cfg!(debug_assertions);

#[cfg(test)]
mod tests;
