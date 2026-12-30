// lane: world-gen
//! The mutation kinds by name and the mutation request (`world-design.md` §6.2, §8.1, §11). They are here
//! and not beside `mutate` because the manifest's reader and writer need them.

use super::WorldError;

/// The kinds of §8.3 by name, in table order: kind number `k` is entry `k - 1`. The first 33 are those of
/// rules version 1, the first 45 those of versions 2 and 3, the first 46 those of version 4.
pub const MUTATION_KINDS: [&str; 53] = [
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
    "payment_repeated",
    "payment_numbers_exchanged",
    "payment_number_ahead",
    "payment_number_unusable",
    "payment_amount_out_of_range",
    "payment_wrong_account",
    "payment_bad_timestamp",
    "payment_after_tick",
    "payment_before_opening",
    "payment_without_opening",
    "payment_before_statement",
    "payment_flood",
    "clearing_after_expiry",
    "limit_repeated",
    "limit_changed",
    "limit_out_of_range",
    "limit_bad_timestamp",
    "limit_payload_nonzero",
    "limit_before_opening",
    "request_repeated_after_limit",
];

/// The kinds a stream of this rules version has: the first 33 for 1, the first 45 for 2 and 3, the first 46 for 4,
/// all for 5, none for another value.
// @spec NC-GYM-CARD-WORLD-287, NC-GYM-CARD-WORLD-443
pub fn mutation_kinds(rules_version: u32) -> &'static [&'static str] {
    match rules_version {
        1 => &MUTATION_KINDS[..33],
        2 | 3 => &MUTATION_KINDS[..45],
        4 => &MUTATION_KINDS[..46],
        5 => &MUTATION_KINDS,
        _ => &[],
    }
}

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
    // @spec NC-GYM-CARD-WORLD-130
    pub fn canonical(&self) -> Result<MutationRequest, WorldError> {
        if self.kinds.is_empty() {
            return Err(WorldError::new(64, "the mutation request names no kind"));
        }
        let mut counts = [0u32; MUTATION_KINDS.len()];
        for (kind, count) in &self.kinds {
            let Some(row) = MUTATION_KINDS.iter().position(|known| known == kind) else {
                return Err(WorldError::new(64, format!("unknown mutation kind {kind:?}")));
            };
            if *count == 0 {
                return Err(WorldError::new(64, format!("the count of mutation kind {kind} is 0")));
            }
            if counts[row] != 0 {
                return Err(WorldError::new(64, format!("mutation kind {kind} is named twice")));
            }
            counts[row] = *count;
        }
        let kinds = MUTATION_KINDS.iter().zip(counts).filter(|(_, count)| *count > 0);
        Ok(MutationRequest { seed: self.seed, kinds: kinds.map(|(kind, count)| ((*kind).to_owned(), count)).collect() })
    }
    /// The lines `mutation_seed` and `mutation`, in table order, each with its LF. 64 as in §8.1, step 1 (WORLD-220).
    // @spec NC-GYM-CARD-WORLD-220
    pub fn lines(&self) -> Result<String, WorldError> {
        let mut text = format!("mutation_seed = {:016x}\n", self.seed);
        for (kind, count) in self.canonical()?.kinds {
            text.push_str(&format!("mutation = {kind}:{count}\n"));
        }
        Ok(text)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn request(kinds: &[(&str, u32)]) -> MutationRequest {
        MutationRequest { seed: 0xAB, kinds: kinds.iter().map(|(kind, count)| ((*kind).to_owned(), *count)).collect() }
    }

    // @spec NC-GYM-CARD-WORLD-220
    #[test]
    fn a_requests_lines_are_its_seed_in_sixteen_hex_digits_and_its_kinds_in_table_order() {
        let any_order = request(&[("drop_opening", 1), ("duplicate_leg", 4_294_967_295), ("corrupt_tick", 20)]);
        let table_order = request(&[("duplicate_leg", 4_294_967_295), ("corrupt_tick", 20), ("drop_opening", 1)]);
        assert_eq!(any_order.canonical(), Ok(table_order.clone()));
        assert_eq!(table_order.canonical(), Ok(table_order));
        let text = "mutation_seed = 00000000000000ab\nmutation = duplicate_leg:4294967295\nmutation = corrupt_tick:20\nmutation = drop_opening:1\n";
        assert_eq!(any_order.lines().as_deref(), Ok(text));
        let all = MutationRequest { seed: u64::MAX, kinds: MUTATION_KINDS.iter().rev().map(|kind| ((*kind).to_owned(), 1)).collect() };
        let want: String = MUTATION_KINDS.iter().map(|kind| format!("mutation = {kind}:1\n")).collect();
        assert_eq!(all.lines(), Ok(format!("mutation_seed = ffffffffffffffff\n{want}")));
    }

    // @spec NC-GYM-CARD-WORLD-130
    #[test]
    fn a_request_with_an_unknown_kind_a_kind_named_twice_a_count_of_zero_or_no_kind_is_a_usage_error() {
        for kinds in [
            &[][..],
            &[("drop_leg", 0)],
            &[("drop_leg", 1), ("swap_legs", 0)],
            &[("drop_legs", 1)],
            &[("Drop_leg", 1)],
            &[("", 1)],
            &[("drop_leg", 1), ("swap_legs", 1), ("drop_leg", 1)],
            &[("drop_leg", 1), ("drop_leg", 2)],
        ] {
            let request = request(kinds);
            assert_eq!(request.canonical().unwrap_err().exit, 64, "{kinds:?}");
            assert_eq!(request.lines().unwrap_err().exit, 64, "{kinds:?}");
        }
    }
}
