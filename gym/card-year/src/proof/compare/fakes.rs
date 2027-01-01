// lane: proof-compare
//! A fake model with rules of its own, a fake id plan, and a finished run in memory, for the tests of the
//! comparison. The rules are not the payment rules: they only touch every kind of outcome.

use crate::proof::compare::{SlotPlan, Subject};
use crate::proof::epochs::{EpochLine, Epochs, Mark};
use crate::proof::image::Image;
use crate::proof::predict::PaymentModel;
use crate::proof::ProofError;
use crate::wire::SlotId;
use nanocrick::SavepointHeader;
use nc_gym_card_oracle::{DeadLetter, Outcome};
use std::cell::Cell;
use std::collections::BTreeMap;
use std::io::Read;

pub const DATA: u8 = 0x01;
pub const TICK: u8 = 0xFC;
pub const END: u8 = 0xFE;
pub const CHECKPOINT: u8 = 0xFF;

/// Category codes of the fake rules.
pub const OPEN: u16 = 1;
pub const APPROVED: u16 = 2;
pub const RECORDED: u16 = 3;
pub const CLEARED: u16 = 4;
pub const MALFORMED: u16 = 99;

/// A TICK above this time is accepted and not effective, as one after the end of the range is by the rules.
pub const LATEST: u64 = 1_000_000;

/// The plan `A = 2`, `C = 1`, `N = 4`: 15 slots.
pub struct Plan;
pub const SLOTS: u32 = 15;

impl SlotPlan for Plan {
    fn slot_count(&self) -> u64 {
        SLOTS as u64
    }
    fn rules_version(&self) -> u32 {
        1
    }
    fn locate(&self, slot: u32) -> Option<SlotId> {
        Some(match slot {
            0 => SlotId::World,
            1 | 2 => SlotId::Auth { account: slot - 1 },
            3 | 4 => SlotId::Ledger { account: slot - 3 },
            5 | 6 => SlotId::Statement { account: slot - 5, cycle: 0 },
            7..=14 => SlotId::Approval { account: (slot - 7) / 4, request: (slot - 7) % 4 },
            _ => return None,
        })
    }
}

/// The same plan at rules version 2.
pub struct PlanOfVersion2;

impl SlotPlan for PlanOfVersion2 {
    fn slot_count(&self) -> u64 {
        Plan.slot_count()
    }
    fn rules_version(&self) -> u32 {
        2
    }
    fn locate(&self, slot: u32) -> Option<SlotId> {
        Plan.locate(slot)
    }
}

/// [`Plan`] at rules version 3.
pub struct PlanOfVersion3;

impl SlotPlan for PlanOfVersion3 {
    fn slot_count(&self) -> u64 {
        Plan.slot_count()
    }
    fn rules_version(&self) -> u32 {
        3
    }
    fn locate(&self, slot: u32) -> Option<SlotId> {
        Plan.locate(slot)
    }
}

/// [`Plan`] at rules version 4.
pub struct PlanOfVersion4;

impl SlotPlan for PlanOfVersion4 {
    fn slot_count(&self) -> u64 {
        Plan.slot_count()
    }
    fn rules_version(&self) -> u32 {
        4
    }
    fn locate(&self, slot: u32) -> Option<SlotId> {
        Plan.locate(slot)
    }
}

/// [`Plan`] at rules version 5.
pub struct PlanOfVersion5;

impl SlotPlan for PlanOfVersion5 {
    fn slot_count(&self) -> u64 {
        Plan.slot_count()
    }
    fn rules_version(&self) -> u32 {
        5
    }
    fn locate(&self, slot: u32) -> Option<SlotId> {
        Plan.locate(slot)
    }
}

fn record(status: u8, sequence: u64, time: u64) -> [u8; 128] {
    let mut r = [0; 128];
    r[0..8].copy_from_slice(&sequence.to_le_bytes());
    r[8..16].copy_from_slice(&time.to_le_bytes());
    r[22] = status;
    r
}
pub fn data(category: u16, slot: u32, amount: i64) -> [u8; 128] {
    let mut r = record(DATA, 0, 0);
    r[16..20].copy_from_slice(&slot.to_le_bytes());
    r[20..22].copy_from_slice(&category.to_le_bytes());
    r[24..32].copy_from_slice(&amount.to_le_bytes());
    r
}
pub fn tick(time: u64) -> [u8; 128] {
    record(TICK, 0, time)
}
pub fn checkpoint(epoch: u64) -> [u8; 128] {
    record(CHECKPOINT, epoch, epoch * 10)
}
pub fn end() -> [u8; 128] {
    record(END, 0, 0)
}

fn u64_at(bytes: &[u8], at: usize) -> u64 {
    u64::from_le_bytes(bytes[at..at + 8].try_into().unwrap())
}

/// The fake model.
pub struct FakeModel {
    slots: Vec<u8>,
    last_epoch: u64,
    ended: bool,
    /// Records given to `push`.
    pub pushed: u64,
    /// Calls of `slots`, which may be costly.
    pub tables: Cell<u64>,
}

impl FakeModel {
    pub fn new() -> FakeModel {
        FakeModel { slots: vec![0; SLOTS as usize * 64], last_epoch: 0, ended: false, pushed: 0, tables: Cell::new(0) }
    }
    fn add(&mut self, slot: u32, offset: usize, width: usize, value: i64) {
        let at = slot as usize * 64 + offset;
        let mut old = [0; 8];
        old[..width].copy_from_slice(&self.slots[at..at + width]);
        let new = i64::from_le_bytes(old).wrapping_add(value).to_le_bytes();
        self.slots[at..at + width].copy_from_slice(&new[..width]);
    }
}

/// A CRC no other function computes.
pub fn fake_crc(record: &[u8; 128]) -> u32 {
    let sum: u32 = record.iter().enumerate().filter(|(i, _)| !(40..44).contains(i)).map(|(_, &b)| b as u32).sum();
    0xC0DE_0000 | sum
}

impl PaymentModel for FakeModel {
    fn push(&mut self, record: &[u8; 128]) -> Outcome {
        self.pushed += 1;
        let mut out = Outcome::default();
        if self.ended {
            return out;
        }
        let dead = |reason, op_index| Some(DeadLetter { reason, op_index });
        let slot = u32::from_le_bytes(record[16..20].try_into().unwrap());
        let amount = u64_at(record, 24) as i64;
        match record[22] {
            TICK | CHECKPOINT | END if slot != 0 => out.dead_letter = dead(10, 0xFF),
            TICK => {
                let time = u64_at(record, 8);
                if time > u64_at(&self.slots, 8) && time <= LATEST {
                    self.slots[8..16].copy_from_slice(&time.to_le_bytes());
                } else {
                    self.add(0, 24, 4, 1);
                }
            }
            CHECKPOINT if u64_at(record, 0) > self.last_epoch => {
                self.last_epoch = u64_at(record, 0);
                out.checkpoint = true;
            }
            CHECKPOINT => out.dead_letter = dead(9, 0xFF),
            END => self.ended = true,
            _ => match u16::from_le_bytes(record[20..22].try_into().unwrap()) {
                OPEN => self.add(slot, 0, 1, 1),
                APPROVED => {
                    self.add(slot, 8, 8, -amount);
                    out.egress = true;
                }
                RECORDED => self.add(slot, 4, 4, amount),
                CLEARED => self.add(slot, 16, 4, amount),
                _ => out.dead_letter = dead(11, 0),
            },
        }
        out
    }
    fn slot_count(&self) -> u64 {
        SLOTS as u64
    }
    fn slots(&self) -> Vec<u8> {
        self.tables.set(self.tables.get() + 1);
        self.slots.clone()
    }
    fn record_crc(&self, record: &[u8; 128]) -> u32 {
        fake_crc(record)
    }
}

/// Hands out a few bytes at a time, across record borders.
struct Trickle<'a>(&'a [u8]);

impl Read for Trickle<'_> {
    fn read(&mut self, buf: &mut [u8]) -> std::io::Result<usize> {
        let n = buf.len().min(37).min(self.0.len());
        buf[..n].copy_from_slice(&self.0[..n]);
        self.0 = &self.0[n..];
        Ok(n)
    }
}

/// A finished run in memory, which a test then damages.
pub struct FakeRun {
    pub ingress: Vec<u8>,
    pub epochs: Epochs,
    pub images: BTreeMap<u64, Result<Image, String>>,
    pub egress: Vec<u8>,
    pub dlq: Vec<u8>,
    /// The epoch ids whose image was asked for, in order.
    pub asked: Vec<u64>,
}

impl FakeRun {
    /// The run of an engine that agrees with [`FakeModel`].
    pub fn of(stream: &[[u8; 128]]) -> FakeRun {
        let mut run =
            FakeRun { ingress: stream.concat(), epochs: Epochs::default(), images: BTreeMap::new(), egress: vec![], dlq: vec![], asked: vec![] };
        let mut model = FakeModel::new();
        for (i, record) in stream.iter().enumerate() {
            let outcome = model.push(record);
            if outcome.egress {
                let mut r = *record;
                r[22] = 0x02;
                let crc = fake_crc(&r);
                r[40..44].copy_from_slice(&crc.to_le_bytes());
                run.egress.extend_from_slice(&r);
            }
            if let Some(d) = outcome.dead_letter {
                let mut r = *record;
                r[45] = d.op_index;
                r[46..48].copy_from_slice(&d.reason.to_le_bytes());
                run.dlq.extend_from_slice(&r);
            }
            if outcome.checkpoint {
                let epoch_id = u64_at(record, 0);
                let state_root = [epoch_id as u8; 32];
                let mut header: SavepointHeader = nc_abi::bytemuck::Zeroable::zeroed();
                header.epoch_id = epoch_id;
                header.slot_count = SLOTS as u64;
                header.profile_id = crate::wire::PROFILE_ID;
                header.state_root = state_root;
                header.ingress_record_offset = i as u64 + 1;
                header.egress_record_offset = run.egress.len() as u64 / 128;
                header.dlq_record_offset = run.dlq.len() as u64 / 128;
                header.barrier_timestamp_ns = u64_at(record, 8);
                run.images.insert(epoch_id, Ok(Image { header, slots: model.slots() }));
                run.epochs.epochs.push(EpochLine {
                    mark: Mark::Closed,
                    life: 0,
                    epoch_id,
                    ingress: i as u64 + 1,
                    egress: run.egress.len() as u64 / 128,
                    dlq: run.dlq.len() as u64 / 128,
                    state_root,
                    header: nc_abi::bytemuck::cast(header),
                });
            }
        }
        run
    }
    /// The bytes of a slot in the image of an epoch.
    pub fn slot(&mut self, epoch_id: u64, slot: u32) -> &mut [u8] {
        let image = self.images.get_mut(&epoch_id).unwrap().as_mut().ok().unwrap();
        &mut image.slots[slot as usize * 64..][..64]
    }
    /// The first line of an epoch.
    pub fn line(&mut self, epoch_id: u64) -> &mut EpochLine {
        self.epochs.epochs.iter_mut().find(|e| e.epoch_id == epoch_id).unwrap()
    }
    /// As if the run had ended before this epoch was committed; the sinks keep what follows.
    pub fn uncommit(&mut self, epoch_id: u64) {
        self.epochs.epochs.retain(|e| e.epoch_id != epoch_id);
        self.images.remove(&epoch_id);
    }
}

impl Subject for FakeRun {
    fn ingress(&self) -> Result<Box<dyn Read + '_>, ProofError> {
        Ok(Box::new(Trickle(&self.ingress)))
    }
    fn epochs(&self) -> &Epochs {
        &self.epochs
    }
    fn image(&mut self, epoch_id: u64) -> Result<Result<Image, String>, ProofError> {
        self.asked.push(epoch_id);
        Ok(self.images.get(&epoch_id).expect("no image is asked for of an epoch that was not committed").clone())
    }
    fn egress(&self) -> Result<Vec<u8>, ProofError> {
        Ok(self.egress.clone())
    }
    fn dlq(&self) -> Result<Vec<u8>, ProofError> {
        Ok(self.dlq.clone())
    }
}

/// Barriers: epoch 1 at 4, epoch 3 at 11, epoch 7 at 17. Egress from 1, 6, 12, 14; dead letters from 5, 13, 15.
pub fn stream() -> Vec<[u8; 128]> {
    vec![
        data(OPEN, 1, 5),
        data(APPROVED, 1, 100),
        data(RECORDED, 7, 100),
        tick(1_000),
        checkpoint(1),
        data(MALFORMED, 1, 1),
        data(APPROVED, 2, 50),
        data(CLEARED, 7, 100),
        tick(900),
        tick(2_000),
        tick(2_000),
        checkpoint(3),
        data(APPROVED, 1, 7),
        checkpoint(2),
        data(APPROVED, 1, 8),
        data(MALFORMED, 3, 2),
        tick(3_000),
        checkpoint(7),
        end(),
    ]
}
