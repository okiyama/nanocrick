// lane: settle
//! The memory of the noted slots, which no test outside this module can see. The package allows no counting
//! allocator here, so the tests hold the two lists to the buffers they were made with.

use super::*;
use crate::wire::{record, RunParams};

/// Fills each pull with clearings of the approval slots from 15 on, round and round.
struct Endless(u32);

impl Source for Endless {
    fn pull(&mut self, buf: &mut [WireRecord]) -> Result<usize, NcError> {
        for r in buf.iter_mut() {
            *r = record::tick(1, 1);
            (r.category_code, r.domain_id) = (4, 15 + self.0 % 40);
            self.0 = self.0.wrapping_add(7);
        }
        Ok(buf.len())
    }
    fn seek(&mut self, _: u64) -> Result<(), NcError> {
        Ok(())
    }
    fn len_records(&self) -> Option<u64> {
        None
    }
}

// @spec NC-GYM-CARD-ENGINE-SETTLE-079
#[test]
fn the_noted_slots_stay_in_the_buffers_they_were_given_also_when_the_queue_overflows() {
    let params = RunParams { accounts: 2, days: 31, approvals: 1_000, ..RunParams::slice(1) };
    let (mut source, mut visits) = note(Endless(0), &RunConstants::new(&params).unwrap());
    let buffers = |source: &Noting<Endless>, visits: &Visits| {
        let q = locked(&source.queue);
        [(q.slots.as_ptr(), q.slots.capacity()), (visits.listed.as_ptr(), visits.listed.capacity())]
    };
    let before = buffers(&source, &visits);
    let mut buf = vec![record::tick(1, 1); 4_096];
    let mut scans = 0;
    for round in 0..60 {
        // One pull for each TICK at first, then more than the queue holds.
        for _ in 0..if round < 40 { 1 } else { 20 } {
            assert_eq!(source.pull(&mut buf).unwrap(), 4_096);
        }
        let scan = visits.take().is_none();
        visits.settled(false);
        scans += u32::from(scan);
        assert_eq!(buffers(&source, &visits), before, "round {round}");
        assert!(locked(&source.queue).slots.len() <= CAPACITY);
    }
    assert_eq!(scans, 21, "the first step and those after an overflow");
}
