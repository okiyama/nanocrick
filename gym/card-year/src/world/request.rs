// lane: world-gen
//! The mutation kinds by name and the mutation request (`world-design.md` §6.2, §8.1, §11). They are here
//! and not beside `mutate` because the manifest's reader and writer need them.

use super::WorldError;

/// The kinds of §8.3 by name, in table order: kind number `k` is entry `k - 1`.
pub const MUTATION_KINDS: [&str; 33] = [
    "duplicate_leg",
    "duplicate_message",
    "drop_leg",
    "swap_legs",
    "swap_messages",
    "split_by_tick",
    "split_by_checkpoint",
    "corrupt_record",
    "corrupt_tick",
    "corrupt_checkpoint",
    "clear_crc_flag",
    "amount_out_of_range",
    "unknown_kind",
    "wrong_slot_kind",
    "slot_out_of_plan",
    "wrong_account",
    "request_number_repeated",
    "request_number_beyond_log",
    "request_number_foreign",
    "orphan_clearing",
    "early_clearing",
    "bad_timestamp",
    "status_alert",
    "status_poison",
    "status_unknown",
    "reserved_nonzero",
    "layout_unknown",
    "layout_catalogue",
    "checkpoint_repeated",
    "control_nonzero",
    "wrong_issuer",
    "clearing_above_approval",
    "drop_opening",
];

/// A mutation seed and the kinds to apply, each with its count (§8.1).
#[derive(Clone, Debug, PartialEq)]
pub struct MutationRequest {
    /// `mutation_seed`.
    pub seed: u64,
    /// Kind names and counts, in any order.
    pub kinds: Vec<(String, u32)>,
}

impl MutationRequest {
    /// The same request in table order. 64 for an unknown kind, a kind named twice, a count of 0 and an
    /// empty request (§8.1, step 1; WORLD-130, WORLD-226).
    pub fn canonical(&self) -> Result<MutationRequest, WorldError> {
        todo!()
    }
    /// The lines `mutation_seed` and `mutation`, in table order, each with its LF. 64 as in §8.1, step 1 (WORLD-220).
    pub fn lines(&self) -> Result<String, WorldError> {
        todo!()
    }
}
