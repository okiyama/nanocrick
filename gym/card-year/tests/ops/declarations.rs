// lane: ops
//! The chain and its declarations (`engine-design.md` §2, §3, §3.4).

use crate::support::*;
use nanocrick::{OpCtx, OpInfo, Operator, StateTable};
use nc_gym_card::ops::{chain, CardEdge};

fn declared() -> Vec<OpInfo> {
    chain(&World::small().constants).iter().map(|op| op.info()).collect()
}

// @spec NC-GYM-CARD-ENGINE-OPS-001
#[test]
#[ignore = "needs lane wire"]
fn the_chain_is_edge_then_network_then_issuer() {
    let names: Vec<&str> = declared().iter().map(|i| i.name).collect();
    assert_eq!(names, ["card.edge", "card.network", "card.issuer"]);
}

// @spec NC-GYM-CARD-ENGINE-OPS-002
#[test]
#[ignore = "needs lane wire"]
fn every_operator_declares_abi_version_1_layout_a0_and_profile_8020() {
    let infos = declared();
    assert_eq!(infos.len(), 3);
    for i in infos {
        assert_eq!((i.abi_version, i.layout_id, i.profile_id), (1, 0xA0, 0x8020), "{}", i.name);
    }
}

// @spec NC-GYM-CARD-ENGINE-OPS-003
#[test]
#[ignore = "needs lane wire"]
fn card_edge_declares_no_slot_byte_and_no_scratch_byte() {
    let i = declared()[0];
    assert_eq!((i.owned_slot_bytes, i.owned_scratch_bytes), (0, 0));
}

// @spec NC-GYM-CARD-ENGINE-OPS-004
#[test]
#[ignore = "needs lane wire"]
fn card_network_declares_slot_bytes_32_to_39_and_scratch_byte_1() {
    let i = declared()[1];
    assert_eq!((i.owned_slot_bytes, i.owned_scratch_bytes), (0x0000_00FF_0000_0000, 0b10));
}

// @spec NC-GYM-CARD-ENGINE-OPS-005
#[test]
#[ignore = "needs lane wire"]
fn card_issuer_declares_slot_bytes_0_to_31_and_no_scratch_byte() {
    let i = declared()[2];
    assert_eq!((i.owned_slot_bytes, i.owned_scratch_bytes), (0x0000_0000_FFFF_FFFF, 0));
}

/// The operators' sources without line comments. A source that still holds a stub proves nothing.
fn sources() -> [(&'static str, String); 3] {
    [
        ("edge.rs", include_str!("../../src/ops/edge.rs")),
        ("network.rs", include_str!("../../src/ops/network.rs")),
        ("issuer.rs", include_str!("../../src/ops/issuer.rs")),
    ]
    .map(|(name, text)| {
        let code: String = text.lines().map(|l| l.split("//").next().unwrap_or("")).collect::<Vec<_>>().join("\n");
        assert!(code.contains("fn apply("), "{name}: the scan does not see the operator");
        assert!(!code.contains("todo!"), "{name} is a stub, so scanning it proves nothing");
        (name, code)
    })
}

// @spec NC-GYM-CARD-ENGINE-OPS-029
#[test]
fn no_operator_source_mentions_apply_batch() {
    for (name, code) in sources() {
        assert!(!code.contains("apply_batch"), "{name} overrides the default apply_batch");
    }
}

// @spec NC-GYM-CARD-ENGINE-OPS-029
#[test]
#[ignore = "needs lane wire"]
fn a_batch_through_card_edge_stops_at_the_first_rejection_as_the_engine_s_default_does() {
    let w = World::small();
    let good = w.leg(AUTH_DECIDE, 0, 0, 1);
    let bad = edited(&good, |r| r.secondary_value = 1);
    let mut records = [good, bad, good];
    let mut verdicts = [9u8; 3];
    let ctx = OpCtx { epoch_id: 0, op_index: 0, op_count: 3, abi_version: 1, _reserved: 0 };
    let state = StateTable::new(w.slot_count());
    let handled = CardEdge::new(w.constants).apply_batch(&ctx, &mut records, &state, &mut verdicts);
    assert_eq!((handled, verdicts), (2, [PASS, REJECT, 9]));
}

/// A source scan, because a counting allocator needs code this package may not contain
/// (`NC-GYM-CARD-PROOF-245`). It rules out the ways to allocate that a plain operator would use.
// @spec NC-GYM-CARD-ENGINE-OPS-031
#[test]
fn no_operator_source_names_a_type_or_call_that_allocates() {
    const ALLOCATES: [&str; 18] = [
        "Vec", "vec!", "Box", "String", "format!", "to_vec", "to_owned", "to_string", ".collect", "Rc", "Arc", "BTree", "VecDeque", "Cow",
        "print!", "println!", "dbg!", ".into_boxed",
    ];
    for (name, code) in sources() {
        for word in ALLOCATES {
            assert!(!code.contains(word), "{name} uses {word}");
        }
    }
}
