//! `--operator-impl c-ffi`: the Tier-1 C reference operators of `fraud_ops.c` and `tally_ops.c`,
//! linked statically by `build.rs` and adapted to the native `Operator` trait.
//!
//! The host-side contract (m in `1..=n`, `u8` verdicts in `0..3`, EMIT only at the last
//! operator, REJECT only at operator 0) is enforced by the pipeline for every operator,
//! native or C, so C protocol failures halt with exit 70 exactly like native ones.
use nc_core::nc_abi::{OpCtx, OpInfoRaw, StateSlot, WireRecord};
use nc_core::pipeline::{Algebra, OpInfo, Operator, SlotRef, Verdict};
use nc_core::state::StateTable;

type AbiVersionFn = unsafe extern "C" fn() -> u32;
type InfoFn = unsafe extern "C" fn() -> *const OpInfoRaw;
type ApplyFn = unsafe extern "C" fn(*const OpCtx, *mut WireRecord, *mut StateSlot) -> u8;
type ApplyBatchFn = unsafe extern "C" fn(*const OpCtx, *mut WireRecord, *const *mut StateSlot, *mut u8, u32) -> u32;

/// The four Tier-1 entry points of one operator.
struct Symbols {
    abi_version: AbiVersionFn,
    info: InfoFn,
    apply: ApplyFn,
    apply_batch: ApplyBatchFn,
}

macro_rules! tier1 {
    ($($prefix:literal => $abi:ident, $info:ident, $apply:ident, $batch:ident;)*) => {
        extern "C" {
            $(
                fn $abi() -> u32;
                fn $info() -> *const OpInfoRaw;
                fn $apply(ctx: *const OpCtx, rec: *mut WireRecord, slot: *mut StateSlot) -> u8;
                fn $batch(ctx: *const OpCtx, recs: *mut WireRecord, slots: *const *mut StateSlot, verdicts: *mut u8, n: u32) -> u32;
            )*
        }
        /// Statically linked symbol table, keyed by the export prefix `nc_op_<name>`.
        static TABLE: &[(&str, Symbols)] = &[
            $(($prefix, Symbols { abi_version: $abi, info: $info, apply: $apply, apply_batch: $batch }),)*
        ];
    };
}

tier1! {
    "nc_op_fraud_spend" => nc_op_fraud_spend_abi_version, nc_op_fraud_spend_info, nc_op_fraud_spend_apply, nc_op_fraud_spend_apply_batch;
    "nc_op_fraud_velocity" => nc_op_fraud_velocity_abi_version, nc_op_fraud_velocity_info, nc_op_fraud_velocity_apply, nc_op_fraud_velocity_apply_batch;
    "nc_op_fraud_geo" => nc_op_fraud_geo_abi_version, nc_op_fraud_geo_info, nc_op_fraud_geo_apply, nc_op_fraud_geo_apply_batch;
    "nc_op_tally_count" => nc_op_tally_count_abi_version, nc_op_tally_count_info, nc_op_tally_count_apply, nc_op_tally_count_apply_batch;
    "nc_op_tally_limit" => nc_op_tally_limit_abi_version, nc_op_tally_limit_info, nc_op_tally_limit_apply, nc_op_tally_limit_apply_batch;
}

/// A Tier-1 C operator behind the native `Operator` trait.
struct CffiOp {
    syms: &'static Symbols,
    info: OpInfo,
    /// Reused `nc_state_slot_t*` array for `apply_batch`.
    slots: Vec<*mut StateSlot>,
}

// SAFETY: the raw pointers in `slots` are scratch filled and consumed within one
// `apply_batch` call on the owning stage thread; the C operators keep no state.
unsafe impl Send for CffiOp {}

impl Operator for CffiOp {
    fn info(&self) -> OpInfo {
        self.info
    }
    fn apply(&mut self, ctx: &OpCtx, rec: &mut WireRecord, slot: SlotRef<'_>) -> Verdict {
        // SAFETY: `ctx` and `rec` are valid for the call; the slot pointer addresses a live
        // 64-byte slot, and the C operator writes only the bytes it owns.
        unsafe { (self.syms.apply)(ctx, rec, slot.as_ptr()) }
    }
    fn apply_batch(&mut self, ctx: &OpCtx, recs: &mut [WireRecord], state: &StateTable, verdicts: &mut [Verdict]) -> usize {
        self.slots.clear();
        self.slots.extend(recs.iter().map(|r| state.slot(r.domain_id).as_ptr()));
        // A sub-batch holds at most `batch_size` records and `PipelineBuilder::build` enforces
        // `batch_size <= 2^20` (NC-CORE-RT-004), so the length always fits `u32`.
        let n = u32::try_from(recs.len()).expect("batch fits in u32");
        // SAFETY: `recs`, `slots` and `verdicts` hold `n` valid elements each, laid out per
        // nanocrick_abi.h; the C operator touches only rec, its slots and its own constants.
        let m = unsafe { (self.syms.apply_batch)(ctx, recs.as_mut_ptr(), self.slots.as_ptr(), verdicts.as_mut_ptr(), n) };
        m as usize
    }
}

/// Resolves the Tier-1 operator `name` (`nc_op_<name>_*`, `.` replaced by `_`). The
/// unprefixed `nc_op_*` fallback does not apply: the reference library exports only
/// prefixed symbols.
// @spec NC-CORE-RT-042
pub fn by_name(name: &str) -> Option<Box<dyn Operator>> {
    let prefix = format!("nc_op_{}", name.replace('.', "_"));
    let syms = &TABLE.iter().find(|(p, _)| *p == prefix)?.1;
    // SAFETY: `info` returns a pointer to a static, immutable `nc_op_info_t`.
    let raw: &'static OpInfoRaw = unsafe { &*(syms.info)() };
    // SAFETY: no arguments, no side effects.
    let abi = unsafe { (syms.abi_version)() };
    let len = raw.name.iter().position(|&b| b == 0).unwrap_or(raw.name.len());
    let op_name = std::str::from_utf8(&raw.name[..len]).unwrap_or("?");
    let info = OpInfo {
        name: op_name,
        // Both version sources must be 1 (NC-CORE-ABI-051): report the first that differs.
        abi_version: if abi != nc_core::nc_abi::NC_ABI_VERSION { abi } else { raw.abi_version },
        layout_id: raw.layout_id,
        profile_id: raw.profile_id,
        owned_slot_bytes: raw.owned_slot_bytes,
        owned_scratch_bytes: raw.owned_scratch_bytes,
        algebra: Algebra {
            associative: raw.algebra_flags & 0x01 != 0,
            commutative: raw.algebra_flags & 0x02 != 0,
            sticky_only: raw.algebra_flags & 0x04 != 0,
        },
    };
    Some(Box::new(CffiOp { syms, info, slots: Vec::new() }))
}
