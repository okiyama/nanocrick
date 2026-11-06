//! `fraud.slack`, the gym-only fourth operator of the topological upgrade benchmark
//! (fraud-velocity-design §1.3): it claims the ACCOUNT profile's slack bytes `40..47` as one
//! little-endian `u64` counter of the records it sees. Native Rust only; registered with the
//! harness's upgrade legs, never with `nc-rust`.
use nc_core::nc_abi::{layout, profile, OpCtx, WireRecord, NC_ABI_VERSION};
use nc_core::pipeline::{Algebra, OpInfo, Operator, SlotRef, Verdict, PASS};

/// The operator's name.
pub const NAME: &str = "fraud.slack";
/// Slot bytes `40..47`.
pub const OWNED_SLOT_BYTES: u64 = 0x0000_FF00_0000_0000;
/// Slot byte offset of `slack_count`.
pub const SLACK_COUNT: usize = 40;

struct Slack;

impl Operator for Slack {
    // @spec NC-GYM-FRAUD-018
    fn info(&self) -> OpInfo {
        OpInfo {
            name: NAME,
            abi_version: NC_ABI_VERSION,
            layout_id: layout::FRAUD_AUTH,
            profile_id: profile::ACCOUNT,
            owned_slot_bytes: OWNED_SLOT_BYTES,
            owned_scratch_bytes: 0,
            algebra: Algebra { associative: true, commutative: true, sticky_only: false },
        }
    }
    // @spec NC-GYM-FRAUD-019
    fn apply(&mut self, _ctx: &OpCtx, _rec: &mut WireRecord, slot: SlotRef<'_>) -> Verdict {
        slot.set_u64(SLACK_COUNT, slot.get_u64(SLACK_COUNT).wrapping_add(1));
        PASS
    }
}

/// A new `fraud.slack`.
pub fn operator() -> Box<dyn Operator> {
    Box::new(Slack)
}

/// The native operator named `name`: a reference operator of `nc-cli`, or `fraud.slack`.
pub fn by_name(name: &str) -> Option<Box<dyn Operator>> {
    if name == NAME {
        Some(operator())
    } else {
        nc_cli::operator_by_name(name, false)
    }
}
