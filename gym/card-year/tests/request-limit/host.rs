// lane: limit
//! A host for the intake chain and the settlement handler that applies one record at a time, so that a test can look at
//! the table after each, and the engine over the same records.

use nanocrick::{OpCtx, Operator, Pipeline, StateTable, StopReason, TickHandler, WireRecord};
use nc_abi::status;
use nc_core::forms::{dlq_record, egress_record};
use nc_core::validate::{validate, ValidationCtx};
use nc_dst::scenario::{export, BASE};
use nc_dst::{SimSink, SimSource, SimStorage, SimWorld, SinkKind};
use nc_gym_card::ops::chain;
use nc_gym_card::proof::image::Image;
use nc_gym_card::settle::Settlement;
use nc_gym_card::wire::{field, RunConstants, SlotKind, LAYOUT_ID, PROFILE_ID};
use std::sync::{Arc, Mutex};

/// What became of a record.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Fate {
    /// A TICK, given to the handler.
    Tick,
    /// An accepted CHECKPOINT.
    Barrier,
    /// The accepted END_OF_STREAM. Nothing after it is read.
    End,
    /// A data record that is written to no output.
    Dropped,
    /// A data record that went to egress.
    Emitted,
    /// A dead letter with this operator index and reason.
    Dead(u8, u16),
    /// It stands behind the END_OF_STREAM.
    Unread,
}

pub struct Host {
    pub constants: RunConstants,
    pub table: StateTable,
    pub egress: Vec<WireRecord>,
    pub dead: Vec<WireRecord>,
    chain: Vec<Box<dyn Operator>>,
    settlement: Settlement,
    epoch: u64,
    ended: bool,
}

impl Host {
    pub fn new(constants: RunConstants) -> Host {
        Host {
            constants,
            table: StateTable::new(constants.slot_count()),
            egress: Vec::new(),
            dead: Vec::new(),
            chain: chain(&constants),
            settlement: Settlement::new(constants),
            epoch: 0,
            ended: false,
        }
    }

    /// Another process with these constants, on the table and the outputs of this one.
    pub fn goes_on_with(self, constants: RunConstants) -> Host {
        Host { constants, chain: chain(&constants), settlement: Settlement::new(constants), ..self }
    }

    pub fn apply(&mut self, r: &WireRecord) -> Fate {
        if self.ended {
            return Fate::Unread;
        }
        let ctx = ValidationCtx { layout_id: LAYOUT_ID, slot_count: self.constants.slot_count(), last_committed_epoch: self.epoch };
        if let Err(reason) = validate(r, &ctx) {
            return self.dead_letter(r, 0xFF, reason);
        }
        match r.status_flag {
            status::TICK => {
                self.settlement.on_tick(r.sequence_id, r.timestamp_ns, &self.table);
                Fate::Tick
            }
            status::CHECKPOINT => {
                self.epoch = r.sequence_id;
                Fate::Barrier
            }
            status::END_OF_STREAM => {
                self.ended = true;
                Fate::End
            }
            _ => self.data(r),
        }
    }

    fn data(&mut self, r: &WireRecord) -> Fate {
        let mut passed = *r;
        let count = self.chain.len() as u32;
        for (k, op) in self.chain.iter_mut().enumerate() {
            let ctx = OpCtx { epoch_id: self.epoch, op_index: k as u32, op_count: count, abi_version: 1, _reserved: 0 };
            let slot = self.table.slot(r.domain_id).with_owned(op.info().owned_slot_bytes);
            match op.apply(&ctx, &mut passed, slot) {
                0 => {}
                1 => {
                    self.egress.push(egress_record(&passed));
                    return Fate::Emitted;
                }
                2 => return Fate::Dropped,
                _ => return self.dead_letter(r, k as u8, 11),
            }
        }
        panic!("the last operator passes a record on")
    }

    fn dead_letter(&mut self, r: &WireRecord, op_index: u8, reason: u16) -> Fate {
        self.dead.push(dlq_record(r, op_index, reason));
        Fate::Dead(op_index, reason)
    }

    pub fn slot(&self, slot: u32) -> [u8; 64] {
        self.table.read_slot(slot)
    }
    /// The slots of the table, without the zeros the engine adds to fill a page.
    pub fn slots(&self) -> &[u8] {
        &self.table.as_bytes()[..self.constants.slot_count() as usize * 64]
    }
    pub fn get(&self, slot: u32, name: &str) -> i64 {
        value(&self.constants, &self.slot(slot), slot, name)
    }
}

/// A field of a slot. The fields of the limit have their places at every version, so that a run of version 4 can be
/// asked for the bytes there.
pub fn value(k: &RunConstants, bytes: &[u8; 64], slot: u32, name: &str) -> i64 {
    let kind = k.locate(slot).unwrap_or_else(|| panic!("no slot {slot}")).kind();
    let version = if kind == SlotKind::Auth { 5 } else { k.rules_version() };
    let f = field(kind, name, version).unwrap_or_else(|| panic!("{} has no {name}", kind.name()));
    f.read(bytes) as u64 as i64
}

/// Runs the records in the engine and holds its outputs, the table after every TICK, and the image of the last barrier
/// against those of a [`Host`]. `barriers` are the epochs the host accepted.
pub fn the_engine_agrees(what: &str, k: &RunConstants, records: &[WireRecord], partition: &[usize]) {
    let mut host = Host::new(*k);
    let (mut epochs, mut at_ticks, mut at_barriers) = (Vec::new(), Vec::new(), Vec::new());
    for r in records {
        match host.apply(r) {
            Fate::Tick => at_ticks.push(host.slots().to_vec()),
            Fate::Barrier => {
                epochs.push(r.sequence_id);
                at_barriers.push(host.slots().to_vec());
            }
            _ => {}
        }
    }
    let run = |stop: Option<u64>| {
        let world = SimWorld::new();
        world.begin_run(epochs.clone(), k.slot_count());
        let tables = Arc::new(Mutex::new(Vec::new()));
        let (log, bytes) = (tables.clone(), k.slot_count() as usize * 64);
        let (source, mut settlement) = Settlement::with_source(*k, SimSource::new(&world, records.to_vec().into()));
        let mut b = Pipeline::builder()
            .source(source)
            .sink(SimSink::new(&world, SinkKind::Egress))
            .dlq(SimSink::new(&world, SinkKind::Dlq))
            .savepoint(BASE)
            .storage(SimStorage::new(&world))
            .operators(chain(k))
            .partition(partition)
            .batch_size(5)
            .ring_capacity(4)
            .verify_ownership(true)
            .profile(PROFILE_ID)
            .layout(LAYOUT_ID)
            .slot_count(k.slot_count())
            .tick_handler(move |id: u64, ts: u64, table: &StateTable| {
                settlement.on_tick(id, ts, table);
                log.lock().unwrap().push(table.as_bytes()[..bytes].to_vec());
            });
        if let Some(epoch) = stop {
            b = b.stop_at_epoch(epoch);
        }
        let report = b.build().expect("the pipeline builds").run().unwrap_or_else(|e| panic!("{what}, {partition:?}: {e}"));
        let tables = std::mem::take(&mut *tables.lock().unwrap());
        (world, report.stop, tables)
    };
    let (world, _, tables) = run(None);
    assert!(tables == at_ticks, "{what}, {partition:?}: the table after a TICK");
    let sinks = world.lock();
    assert!(sinks.egress == host.egress && sinks.dlq == host.dead, "{what}, {partition:?}: egress or dead letters");
    drop(sinks);
    // A barrier in the middle and the last one: the image holds what the records before it left, a TICK or none between.
    let mut stops: Vec<usize> = [at_barriers.len() / 2, at_barriers.len().wrapping_sub(1)].into_iter().filter(|&i| i < at_barriers.len()).collect();
    stops.dedup();
    for i in stops {
        let (world, stop, _) = run(Some(epochs[i]));
        assert_eq!(stop, StopReason::StopAtEpoch(epochs[i]), "{what}");
        let (file, _) = export(&world).expect("a committed image");
        assert!(Image::from_bytes(&file).unwrap().slots == at_barriers[i], "{what}, {partition:?}: the image of epoch {}", epochs[i]);
    }
}
