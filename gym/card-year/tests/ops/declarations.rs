// lane: ops
//! The chain and its declarations (`engine-design.md` §2, §3, §3.4).

use crate::support::*;
use nanocrick::{OpCtx, OpInfo, Operator, StateTable};
use nc_gym_card::ops::{chain, CardEdge};
use std::collections::BTreeSet;
use std::path::Path;

fn declared() -> Vec<OpInfo> {
    declared_at(1)
}
fn declared_at(rules_version: u32) -> Vec<OpInfo> {
    chain(&World::small().at(rules_version).constants).iter().map(|op| op.info()).collect()
}

// @spec NC-GYM-CARD-ENGINE-OPS-001
#[test]
fn the_chain_is_edge_then_network_then_issuer() {
    for version in 1..=4 {
        let names: Vec<&str> = declared_at(version).iter().map(|i| i.name).collect();
        assert_eq!(names, ["card.edge", "card.network", "card.issuer"], "version {version}");
    }
}

// @spec NC-GYM-CARD-ENGINE-OPS-056, NC-GYM-CARD-ENGINE-OPS-057, NC-GYM-CARD-ENGINE-OPS-002, NC-GYM-CARD-ENGINE-OPS-003, NC-GYM-CARD-ENGINE-OPS-004, NC-GYM-CARD-ENGINE-OPS-005
#[test]
fn at_version_5_card_limit_stands_before_the_issuer_and_the_others_declare_what_they_always_do() {
    let infos = declared_at(5);
    let owned: Vec<_> = infos.iter().map(|i| (i.name, i.owned_slot_bytes, i.owned_scratch_bytes)).collect();
    assert_eq!(
        owned,
        [
            ("card.edge", 0, 0),
            ("card.network", 0x0000_00FF_0000_0000, 0b010),
            ("card.limit", 0x0000_FF00_0000_0000, 0b100),
            ("card.issuer", 0x0000_0000_FFFF_FFFF, 0),
        ]
    );
    for i in infos {
        assert_eq!((i.abi_version, i.layout_id, i.profile_id), (1, 0xA0, 0x8020), "{}", i.name);
    }
}

// @spec NC-GYM-CARD-ENGINE-OPS-002
#[test]
fn every_operator_declares_abi_version_1_layout_a0_and_profile_8020() {
    let infos = declared();
    assert_eq!(infos.len(), 3);
    for i in infos {
        assert_eq!((i.abi_version, i.layout_id, i.profile_id), (1, 0xA0, 0x8020), "{}", i.name);
    }
}

// @spec NC-GYM-CARD-ENGINE-OPS-003
#[test]
fn card_edge_declares_no_slot_byte_and_no_scratch_byte() {
    let i = declared()[0];
    assert_eq!((i.owned_slot_bytes, i.owned_scratch_bytes), (0, 0));
}

// @spec NC-GYM-CARD-ENGINE-OPS-004
#[test]
fn card_network_declares_slot_bytes_32_to_39_and_scratch_byte_1() {
    let i = declared()[1];
    assert_eq!((i.owned_slot_bytes, i.owned_scratch_bytes), (0x0000_00FF_0000_0000, 0b10));
}

// @spec NC-GYM-CARD-ENGINE-OPS-005
#[test]
fn card_issuer_declares_slot_bytes_0_to_31_and_no_scratch_byte() {
    let i = declared()[2];
    assert_eq!((i.owned_slot_bytes, i.owned_scratch_bytes), (0x0000_0000_FFFF_FFFF, 0));
}

/// A source file of the package without its line comments.
fn code_of(path: &str) -> String {
    let text = std::fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join(path)).unwrap_or_else(|e| panic!("{path}: {e}"));
    text.lines().map(|l| l.split("//").next().unwrap_or("")).collect::<Vec<_>>().join("\n")
}

/// Every file of `src/ops` that runs per record: all but `mod.rs` and `chain.rs`, which builds the chain
/// once. A source that still holds a stub proves nothing.
fn sources() -> Vec<(String, String)> {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("src/ops");
    let mut names: Vec<String> = std::fs::read_dir(dir).unwrap().map(|f| f.unwrap().file_name().into_string().unwrap()).collect();
    names.retain(|n| n != "mod.rs" && n != "chain.rs");
    names.sort();
    for operator in ["edge.rs", "issuer.rs", "limit.rs", "network.rs"] {
        assert!(names.iter().any(|n| n == operator), "the scan does not see {operator}");
    }
    names
        .into_iter()
        .map(|name| {
            let code = code_of(&format!("src/ops/{name}"));
            assert!(!code.contains("todo!"), "{name} is a stub, so scanning it proves nothing");
            (name, code)
        })
        .collect()
}

// @spec NC-GYM-CARD-ENGINE-OPS-029, NC-GYM-CARD-ENGINE-OPS-067
#[test]
fn no_operator_source_mentions_apply_batch() {
    for (name, code) in sources() {
        assert!(!code.contains("apply_batch"), "{name} overrides the default apply_batch");
    }
}

// @spec NC-GYM-CARD-ENGINE-OPS-029
#[test]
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

/// Words that name a type or a call that allocates.
const ALLOCATES: [&str; 25] = [
    "Vec", "vec!", "Box", "String", "format!", "to_vec", "to_owned", "to_string", ".collect", "Rc", "Arc", "BTree", "Cow", "print!",
    "println!", "dbg!", ".into_boxed", ".into()", ".concat", ".join", ".repeat", "PathBuf", "BinaryHeap", "LinkedList", "alloc::",
];

/// What an operator may call besides its own functions: the language and core, and accessors of `SlotRef` views.
const CORE_CALLS: [&str; 17] = [
    "derive", "Some", "and_then", "contains", "default", "from", "is_some", "is_some_and", "max", "wrapping_add", "wrapping_sub", "AuthSlot",
    "ApprovalSlot", "LedgerSlot", "LegPayload", "AccountOpenPayload", "PaymentPayload",
];
/// Functions of `wire` an operator may call, with the file whose text is scanned for them.
const WIRE_CALLS: [(&str, &str); 13] = [
    ("src/wire/plan.rs", "open_ns"),
    ("src/wire/plan.rs", "end_ns"),
    ("src/wire/plan.rs", "account_of_auth"),
    ("src/wire/plan.rs", "request_in_block"),
    ("src/wire/plan.rs", "approval"),
    ("src/wire/plan.rs", "issuer_of"),
    ("src/wire/plan.rs", "stored_second"),
    ("src/wire/plan.rs", "rules_version"),
    ("src/wire/plan.rs", "accounts"),
    ("src/wire/plan.rs", "slots"),
    ("src/wire/record.rs", "from_code"),
    ("src/wire/record.rs", "code"),
    ("src/wire/record.rs", "addressed_to"),
];

/// The identifiers that stand directly before a parenthesis: calls, definitions and tuple patterns.
fn called(code: &str) -> BTreeSet<&str> {
    let is_word = |c: char| c.is_alphanumeric() || c == '_';
    code.match_indices('(')
        .map(|(at, _)| &code[code[..at].rfind(|c| !is_word(c)).map_or(0, |i| i + 1)..at])
        .filter(|w| !w.is_empty())
        .collect()
}

/// The text of `fn name` up to the brace that closes it.
fn body<'a>(code: &'a str, name: &str) -> &'a str {
    let from = code.find(&format!("fn {name}(")).unwrap_or_else(|| panic!("no fn {name}"));
    let mut depth = 0;
    for (i, c) in code[from..].char_indices() {
        match c {
            '{' => depth += 1,
            '}' if depth == 1 => return &code[from..=from + i],
            '}' => depth -= 1,
            _ => {}
        }
    }
    panic!("fn {name} does not end")
}

/// A source scan; `tests/alloc.rs` counts the allocations (`NC-GYM-CARD-PROOF-955`). No operator names a way to allocate,
/// each calls only what is listed here, and the listed functions of `wire` name none either.
// @spec NC-GYM-CARD-ENGINE-OPS-031, NC-GYM-CARD-ENGINE-OPS-067, NC-GYM-CARD-ENGINE-OPS-078
#[test]
fn neither_an_operator_nor_a_function_it_calls_names_a_way_to_allocate() {
    let clean = |what: &str, code: &str| {
        for word in ALLOCATES {
            assert!(!code.contains(word), "{what} uses {word}");
        }
    };
    // `layout.rs` whole: its accessors come out of a macro. It holds nothing that allocates.
    let layout = code_of("src/wire/layout.rs");
    clean("layout.rs", &layout);
    for (file, name) in WIRE_CALLS {
        clean(name, body(&code_of(file), name));
    }
    for (name, code) in sources() {
        clean(&name, &code);
        for call in called(&code) {
            let known = CORE_CALLS.contains(&call)
                || WIRE_CALLS.iter().any(|(_, f)| *f == call)
                || code.contains(&format!("fn {call}("))
                || layout.contains(&format!("fn {call}("))
                || layout.contains(&format!(" {call} / "))
                || layout.contains(&format!("/ {call}:"));
            assert!(known, "{name} calls {call}, which this scan does not know");
        }
    }
}

// @spec NC-GYM-CARD-ENGINE-OPS-031
#[test]
fn the_allocation_scan_finds_a_planted_call_and_a_planted_word() {
    assert_eq!(called("let x = describe(rec).len() + (1);"), BTreeSet::from(["describe", "len"]));
    let code = "fn a(x: u8) { if x > 1 { b() } }\nfn b() { format!(\"\"); }";
    assert_eq!(body(code, "a"), "fn a(x: u8) { if x > 1 { b() } }");
    assert!(!ALLOCATES.iter().any(|w| body(code, "a").contains(w)));
    assert!(ALLOCATES.iter().any(|w| body(code, "b").contains(w)));
}
