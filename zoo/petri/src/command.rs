//! The `petri.command` operator and the command and control records (petri-design §5.1, §5.2).
use crate::slots::{kind, CellSlot, LAYOUT_PETRI_COMMAND, PROFILE_CELL};
use nanocrick::abi::{status, NC_ABI_VERSION};
use nanocrick::prelude::*;
use nanocrick::Algebra;

/// `category_code` of `SEED`.
pub const CMD_SEED: u16 = 1;

/// The command operator: holds `W × H` and `spawn_energy`, reads only the record and its own slot.
pub struct PetriCommand {
    cells: u64,
    spawn_energy: u32,
}

impl PetriCommand {
    /// The operator for a grid of `cells` cells.
    pub fn new(cells: u64, spawn_energy: u32) -> PetriCommand {
        PetriCommand { cells, spawn_energy }
    }
}

/// The checks of §5.1 that read only the record and the operator's constants.
pub fn seed_is_valid(rec: &WireRecord, cells: u64) -> bool {
    rec.category_code == CMD_SEED && rec.primary_value == 0 && rec.secondary_value >> 32 == 0 && rec.payload[11..].iter().all(|&b| b == 0) && u64::from(rec.domain_id) < cells
}

/// The LIVE cell a valid `SEED` record writes (§5.1).
pub fn seeded_cell(rec: &WireRecord, spawn_energy: u32) -> CellSlot {
    let mut genome = [0u8; 8];
    genome.copy_from_slice(&rec.payload[0..8]);
    CellSlot {
        kind: kind::LIVE,
        color: [rec.payload[8], rec.payload[9], rec.payload[10]],
        energy: spawn_energy,
        rng_state: rec.secondary_value as u32,
        genome,
        heading: 1,
        ..CellSlot::default()
    }
}

impl Operator for PetriCommand {
    fn info(&self) -> OpInfo {
        OpInfo {
            name: "petri.command",
            abi_version: NC_ABI_VERSION,
            layout_id: LAYOUT_PETRI_COMMAND,
            profile_id: PROFILE_CELL,
            owned_slot_bytes: u64::MAX,
            owned_scratch_bytes: 0,
            algebra: Algebra::default(),
        }
    }
    /// A `SEED` writes an EMPTY or REMAINS cell LIVE and leaves a LIVE cell unchanged; both
    /// return `DROP`. A malformed command is `REJECT`ed before any slot byte is written.
    // @spec NC-ZOO-PETRI-SIM-004, NC-ZOO-PETRI-SIM-005, NC-ZOO-PETRI-SIM-006
    fn apply(&mut self, _ctx: &OpCtx, rec: &mut WireRecord, slot: SlotRef<'_>) -> Verdict {
        if !seed_is_valid(rec, self.cells) {
            return REJECT;
        }
        let k = slot.get_u8(0);
        if k == kind::EMPTY || k == kind::REMAINS {
            slot.store(&seeded_cell(rec, self.spawn_energy));
        }
        DROP
    }
}

fn zeroed() -> WireRecord {
    <WireRecord as nanocrick::abi::bytemuck::Zeroable>::zeroed()
}

/// A `SEED` record for cell `domain_id` (`sequence_id` 0; the source sets it).
pub fn seed_record(domain_id: u32, genome: [u8; 8], color: [u8; 3], rng_seed: u32) -> WireRecord {
    let mut r = zeroed();
    r.status_flag = status::NORMAL;
    r.layout_id = LAYOUT_PETRI_COMMAND;
    r.domain_id = domain_id;
    r.category_code = CMD_SEED;
    r.secondary_value = u64::from(rng_seed);
    r.payload[0..8].copy_from_slice(&genome);
    r.payload[8..11].copy_from_slice(&color);
    r
}

/// TICK `t` with `timestamp_ns = t × tick_ns` (wrapping).
pub fn tick_record(t: u64, tick_ns: u64) -> WireRecord {
    let mut r = zeroed();
    r.status_flag = status::TICK;
    r.sequence_id = t;
    r.timestamp_ns = t.wrapping_mul(tick_ns);
    r
}

/// CHECKPOINT `epoch` with `timestamp_ns`.
pub fn checkpoint_record(epoch: u64, timestamp_ns: u64) -> WireRecord {
    let mut r = zeroed();
    r.status_flag = status::CHECKPOINT;
    r.sequence_id = epoch;
    r.timestamp_ns = timestamp_ns;
    r
}
