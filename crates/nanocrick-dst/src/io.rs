//! `SimSource` and `SimSink` (sim-design §5).
use crate::world::{sim_crash, SimWorld, SinkKind, Stall, StallEnd};
use nc_abi::WireRecord;
use nc_core::pipeline::{Sink, Source};
use nc_core::NcError;
use std::sync::Arc;

/// A `Source` over a case's ingress records; its position is the world's ingress clock.
pub struct SimSource {
    records: Arc<[WireRecord]>,
    pos: u64,
    world: SimWorld,
}

impl SimSource {
    /// A source over `records` that drives `world`'s ingress clock, at position 0.
    pub fn new(world: &SimWorld, records: Arc<[WireRecord]>) -> SimSource {
        world.set_source_len(records.len() as u64);
        world.set_clock(0);
        SimSource { records, pos: 0, world: world.clone() }
    }
}

// @spec NC-DST-SIM-STOR-007, NC-DST-SIM-STOR-008
impl Source for SimSource {
    fn pull(&mut self, buf: &mut [WireRecord]) -> Result<usize, NcError> {
        let start = (self.pos as usize).min(self.records.len());
        let n = buf.len().min(self.records.len() - start);
        buf[..n].copy_from_slice(&self.records[start..start + n]);
        self.pos = (start + n) as u64;
        self.world.set_clock(self.pos);
        Ok(n)
    }
    fn seek(&mut self, record_index: u64) -> Result<(), NcError> {
        self.pos = record_index;
        self.world.set_clock(record_index);
        let mut w = self.world.lock();
        w.run.last_seek = Some(record_index);
        if w.run.restore_ops.is_none() {
            w.run.restore_ops = Some(w.next_op);
            w.tracker.restored = true;
        }
        Ok(())
    }
    fn len_records(&self) -> Option<u64> {
        Some(self.records.len() as u64)
    }
}

/// A `Sink` over the world's egress or DLQ records.
pub struct SimSink {
    world: SimWorld,
    kind: SinkKind,
}

impl SimSink {
    /// The world's egress (`SinkKind::Egress`) or DLQ (`SinkKind::Dlq`) sink.
    pub fn new(world: &SimWorld, kind: SinkKind) -> SimSink {
        SimSink { world: world.clone(), kind }
    }
}

fn crashed() -> NcError {
    NcError::io("sim sink", sim_crash())
}

/// Polls of the stalled thread without a change of the ingress clock that end a stall.
pub const STALL_IDLE_POLLS: u32 = 10_000;

/// Holds the calling thread until the ingress clock advanced `k` records, the source is
/// exhausted, or the clock did not change across [`STALL_IDLE_POLLS`] polls (one
/// `std::thread::yield_now()` each). Returns `(t0, t1, why)`.
// @spec NC-DST-SIM-FAULT-019
pub fn stall(world: &SimWorld, k: u64) -> (u64, u64, StallEnd) {
    let t0 = world.clock();
    let (mut last, mut idle) = (t0, 0u32);
    loop {
        let t = world.clock();
        if t.saturating_sub(t0) >= k {
            return (t0, t, StallEnd::Ticks);
        }
        if t >= world.source_len() {
            return (t0, t, StallEnd::Exhausted);
        }
        if t == last {
            idle += 1;
            if idle >= STALL_IDLE_POLLS {
                return (t0, t, StallEnd::Saturated);
            }
        } else {
            last = t;
            idle = 0;
        }
        std::thread::yield_now();
    }
}

impl SimSink {
    fn records<'a>(&self, w: &'a mut crate::world::WorldState) -> &'a mut Vec<WireRecord> {
        match self.kind {
            SinkKind::Egress => &mut w.egress,
            SinkKind::Dlq => &mut w.dlq,
        }
    }
}

// @spec NC-DST-SIM-STOR-009, NC-DST-SIM-STOR-010
impl Sink for SimSink {
    fn push(&mut self, recs: &[WireRecord]) -> Result<(), NcError> {
        let fault = {
            let mut w = self.world.lock();
            if w.crashed {
                return Err(crashed());
            }
            let n = {
                let c = w.run.pushes.entry(self.kind).or_insert(0);
                *c += 1;
                *c
            };
            let kind = self.kind;
            let hit = w.plan.stalls.iter_mut().find(|(s, fired)| !*fired && s.sink == kind && s.at_push == n);
            match hit {
                Some((s, fired)) => {
                    *fired = true;
                    let s = *s;
                    w.counters.stalls += 1;
                    Some(s)
                }
                None => None,
            }
        };
        if let Some(f) = fault {
            let (t0, t1, end) = stall(&self.world, f.ticks);
            self.world.lock().run.stalls.push(Stall { fault: f, t0, t1, end });
        }
        let mut w = self.world.lock();
        if w.crashed {
            return Err(crashed());
        }
        self.records(&mut w).extend_from_slice(recs);
        Ok(())
    }
    fn sync(&mut self) -> Result<u64, NcError> {
        let mut w = self.world.lock();
        if w.crashed {
            return Err(crashed());
        }
        Ok(self.records(&mut w).len() as u64)
    }
    fn truncate(&mut self, record_count: u64) -> Result<(), NcError> {
        let mut w = self.world.lock();
        if w.crashed {
            return Err(crashed());
        }
        self.records(&mut w).truncate(record_count as usize);
        Ok(())
    }
    fn len_records(&self) -> Result<u64, NcError> {
        let mut w = self.world.lock();
        if w.crashed {
            return Err(crashed());
        }
        Ok(self.records(&mut w).len() as u64)
    }
}
