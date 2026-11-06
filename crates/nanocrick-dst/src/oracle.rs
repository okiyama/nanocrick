//! The differential oracle (sim-design §7.1): the reference fraud chain re-implemented from the
//! rules of `NC-DST-CONF-003`..`008` over a `HashMap` of ACCOUNT slots, on one thread, with host
//! validation reused from `nc_core`. It shares no code with `nc_cli::fraud`,
//! `conformance/operators/` or `SlotRef`. The function between the `oracle-begin` and
//! `oracle-end` markers, with every helper it calls, is at most 30 lines of rustfmt-formatted
//! Rust (comments and blank lines not counted).
use nc_abi::{layout, status, WireRecord};
use nc_core::validate::{validate, ValidationCtx};
use std::collections::HashMap;

/// What the oracle expects from a stream.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Expected {
    /// ACCOUNT slots by `domain_id`, for every domain a valid NORMAL record touched.
    pub slots: HashMap<u32, [u8; 64]>,
    /// `sequence_id` of every emitted record, in order.
    pub alerts: Vec<u64>,
    /// `(sequence_id, dlq_reason)` of every dead letter, in order.
    pub dead: Vec<(u64, u16)>,
}

// oracle-begin
/// The oracle over `stream` for a pipeline of `slot_count` slots.
// @spec NC-DST-SIM-ORACLE-001, NC-DST-SIM-ORACLE-002, NC-DST-SIM-ORACLE-003, NC-DST-SIM-ORACLE-004, NC-DST-SIM-ORACLE-005
pub fn oracle(stream: &[WireRecord], slot_count: u64) -> Expected {
    let mut x = Expected::default();
    let mut ctx = ValidationCtx {
        layout_id: layout::FRAUD_AUTH,
        slot_count,
        last_committed_epoch: 0,
    };
    for r in stream {
        match (validate(r, &ctx), r.status_flag) {
            (Ok(()), status::NORMAL) if r.timestamp_ns != 0 => {
                let s = x.slots.entry(r.domain_id).or_insert([0; 64]);
                let w = |o: usize| u64::from_le_bytes(s[o..o + 8].try_into().unwrap());
                let (t, n, l, g) = (r.timestamp_ns, w(8).wrapping_add(1), w(16), w(24));
                let jump = l != 0 && t >= l && r.secondary_value != g && t - l < 60_000_000_000;
                let v = [w(0).wrapping_add(r.primary_value as u64), n, t.max(l)];
                s[..24].copy_from_slice(&v.map(u64::to_le_bytes).concat());
                s[24..32].copy_from_slice(&[g, r.secondary_value][(t >= l) as usize].to_le_bytes());
                let f = [r.primary_value > 500_000, n > 25, jump];
                (0..3).for_each(|i| s[32 + i] |= f[i] as u8);
                let emit = s[32] | s[33] | s[34] != 0;
                x.alerts.extend(emit.then_some(r.sequence_id));
            }
            (Ok(()), status::CHECKPOINT) => ctx.last_committed_epoch = r.sequence_id,
            (Ok(()), status::END_OF_STREAM) => break,
            (Ok(()), status::TICK) => {}
            // A host rejection, or fraud.spend's REJECT of a zero timestamp (OPERATOR_REJECT).
            (v, _) => x.dead.push((r.sequence_id, v.err().unwrap_or(11))),
        }
    }
    x
}
// oracle-end

/// The oracle's slot array: `slot_count × 64` bytes, zero for untouched domains.
pub fn slot_array(x: &Expected, slot_count: u64) -> Vec<u8> {
    let mut a = vec![0u8; slot_count as usize * 64];
    for (&d, s) in &x.slots {
        a[d as usize * 64..d as usize * 64 + 64].copy_from_slice(s);
    }
    a
}
