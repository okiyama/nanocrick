// lane: oracle-intake
//! The oracle's interface, its parameters, and the acceptance of records
//! (`rules-design.md` §2 and §3, `proof-design.md` §9.1). What accepted legs do to a slot is in
//! `intake_legs.rs`, what needs the settlement half in `intake_with_settlement.rs`, and what needs a
//! slot state that only settlement can produce in `src/state_tests.rs`.
//!
//! Short ids in test names and messages follow the spec files; annotations carry the full ids.

mod support;

use nc_gym_card_oracle::{record_crc, DeadLetter, Model, Outcome, Params};
use std::path::{Path, PathBuf};
use support::*;

const NOTHING: Outcome = Outcome {
    egress: false,
    dead_letter: None,
    checkpoint: false,
};
const EMITTED: Outcome = Outcome {
    egress: true,
    dead_letter: None,
    checkpoint: false,
};
const BARRIER: Outcome = Outcome {
    egress: false,
    dead_letter: None,
    checkpoint: true,
};

fn dead(reason: u16, op_index: u8) -> Outcome {
    Outcome {
        egress: false,
        dead_letter: Some(DeadLetter { reason, op_index }),
        checkpoint: false,
    }
}
fn host(reason: u16) -> Outcome {
    dead(reason, 0xFF)
}
const APPLICATION: Outcome = Outcome {
    egress: false,
    dead_letter: Some(DeadLetter {
        reason: 11,
        op_index: 0,
    }),
    checkpoint: false,
};

fn params(world: &World) -> Params {
    Params {
        accounts: world.accounts,
        start_day: world.start_day,
        days: world.days,
        approvals: world.approvals,
        issuers: world.issuers,
        rules_version: 1,
        run_tag: 0xFEED_0000_0000_0001,
        late_fee_first: 3_000,
        late_fee_repeat: 4_100,
        hold_days: 7,
    }
}

fn model(world: &World) -> Model {
    Model::new(&params(world)).expect("accepted parameters")
}

/// A model of `SMALL` in which account 0 is open, has one approved request and one recorded and
/// cleared approval, and CHECKPOINT 5 has been accepted: a rejected record has something to spoil.
fn lived_in() -> Model {
    let mut model = model(&SMALL);
    assert_eq!(model.push(&open(&SMALL, 0, 50_000, 9)), NOTHING);
    assert_eq!(model.push(&leg(&SMALL, DECIDE, 0, 0, 10_000)), EMITTED);
    assert_eq!(model.push(&leg(&SMALL, RECORD, 0, 0, 10_000)), NOTHING);
    assert_eq!(model.push(&leg(&SMALL, CLEARING, 0, 0, 10_000)), NOTHING);
    let before = model.slots();
    assert_eq!(model.push(&control(CHECKPOINT, 5, 0)), BARRIER);
    assert_eq!(
        differences(&before, &model.slots()),
        [],
        "the first CHECKPOINT changes no slot either"
    );
    model
}

/// Pushes `record` to a lived-in model and checks the outcome and that no slot changed.
fn assert_rejected(name: &str, record: &Record, expected: Outcome) {
    let mut model = lived_in();
    let before = model.slots();
    assert_eq!(model.push(record), expected, "{name}");
    assert_eq!(
        differences(&before, &model.slots()),
        [],
        "{name}: a rejected record changes no slot"
    );
}

// ---- interface ------------------------------------------------------------------------------

// @spec NC-GYM-CARD-PROOF-206
#[test]
fn the_interface_has_the_types_of_the_proof_design_and_a_new_model_is_the_state_before_the_first_record(
) {
    let new: fn(&Params) -> Result<Model, String> = Model::new;
    let push: fn(&mut Model, &[u8; 128]) -> Outcome = Model::push;
    let slot_count: fn(&Model) -> u64 = Model::slot_count;
    let slots: fn(&Model) -> Vec<u8> = Model::slots;
    let _crc: fn(&[u8; 128]) -> u32 = record_crc;

    let mut model = new(&params(&SMALL)).expect("accepted parameters");
    assert_eq!(slot_count(&model), 133);
    assert_eq!(slots(&model), vec![0; 133 * 64]);
    assert_eq!(
        push(&mut model, &control(CHECKPOINT, 1, 0)),
        BARRIER,
        "before the first record the last accepted CHECKPOINT counts as 0"
    );
}

/// The entries of every dependency table of a manifest.
fn dependency_entries(manifest: &str) -> Vec<String> {
    let mut entries = Vec::new();
    let mut inside = false;
    for line in manifest.lines().map(str::trim) {
        if line.starts_with('[') {
            inside = line.contains("dependencies");
            if inside && line.contains("dependencies.") {
                entries.push(line.to_string());
            }
        } else if inside && !line.is_empty() && !line.starts_with('#') {
            entries.push(line.to_string());
        }
    }
    entries
}

// @spec NC-GYM-CARD-PROOF-204
#[test]
fn the_oracle_package_depends_on_no_crate_at_all() {
    let sample = "[package]\nname = \"x\"\n[dependencies]\n# none\nnanocrick = { path = \"y\" }\n\
                  [target.'cfg(unix)'.dev-dependencies]\nz = \"1\"\n[build-dependencies.w]\n";
    assert_eq!(
        dependency_entries(sample).len(),
        3,
        "the reader of this test sees every form"
    );

    let manifest = Path::new(env!("CARGO_MANIFEST_DIR")).join("Cargo.toml");
    let text = std::fs::read_to_string(manifest).expect("the package manifest");
    assert_eq!(dependency_entries(&text), Vec::<String>::new());
}

/// Paths a source text pulls in by a `path` attribute or an `include` macro. A path that is not a
/// literal on the same line comes back as text that names no file, and so fails the test.
fn included_paths(source: &str) -> Vec<String> {
    let mut paths = Vec::new();
    for line in source
        .lines()
        .map(str::trim)
        .filter(|line| !line.starts_with("//"))
    {
        if line.starts_with("#[") {
            if let Some((_, rest)) = line.split_once("path = ") {
                paths.push(
                    rest.split('"')
                        .nth(1)
                        .unwrap_or("not a literal")
                        .to_string(),
                );
            }
        }
        for name in ["include", "include_str", "include_bytes"] {
            if let Some((_, rest)) = line.split_once(&format!("{name}!(")) {
                let literal = rest
                    .strip_prefix('"')
                    .and_then(|rest| rest.split('"').next());
                paths.push(literal.unwrap_or("not a literal").to_string());
            }
        }
    }
    paths
}

fn rust_files(directory: &Path, found: &mut Vec<PathBuf>) {
    for entry in std::fs::read_dir(directory).expect("a source directory") {
        let path = entry.expect("a directory entry").path();
        if path.is_dir() {
            rust_files(&path, found);
        } else if path.extension().is_some_and(|extension| extension == "rs") {
            found.push(path);
        }
    }
}

// @spec NC-GYM-CARD-PROOF-205
#[test]
fn the_oracle_package_includes_no_source_file_from_outside_its_own_directory() {
    let call = "include!";
    let sample = format!(
        "#[path = \"../../src/a.rs\"]\nmod a;\n#[cfg_attr(all(), path = \"b.rs\")]\nmod b;\n\
         {call}(\"c.rs\");\n{call}(concat!(\"d\", \".rs\"));\n{call}(\n\"e.rs\");"
    );
    let found = included_paths(&sample);
    let expected = [
        "../../src/a.rs",
        "b.rs",
        "c.rs",
        "not a literal",
        "not a literal",
    ];
    assert_eq!(found, expected, "the reader of this test sees every form");

    let package = Path::new(env!("CARGO_MANIFEST_DIR"))
        .canonicalize()
        .expect("the package directory");
    let mut files = Vec::new();
    rust_files(&package, &mut files);
    assert!(files.iter().any(|file| file.ends_with("src/lib.rs")));
    let manifest =
        std::fs::read_to_string(package.join("Cargo.toml")).expect("the package manifest");
    assert!(
        !manifest.contains(".."),
        "a target path in the manifest leads out of the package"
    );
    for file in files {
        assert!(
            file.canonicalize()
                .expect("a source file")
                .starts_with(&package),
            "{} is a link out of the package",
            file.display()
        );
        let text = std::fs::read_to_string(&file).expect("a source file");
        for included in included_paths(&text) {
            let target = file.parent().expect("a directory").join(&included);
            let target = target.canonicalize().expect("an included file");
            assert!(
                target.starts_with(&package),
                "{} includes {included}",
                file.display()
            );
        }
    }
}

// ---- run parameters -------------------------------------------------------------------------

/// The parameter names of the rules leaf that occur as whole words in `message`.
fn named_parameters(message: &str) -> Vec<&'static str> {
    let words: Vec<&str> = message
        .split(|c: char| !(c.is_ascii_alphanumeric() || c == '_'))
        .collect();
    ["A", "START_DAY", "DAYS", "N", "I", "RUN_TAG"]
        .into_iter()
        .filter(|name| words.contains(name))
        .collect()
}

// @spec NC-GYM-CARD-RULES-WIRE-001, NC-GYM-CARD-RULES-WIRE-002, NC-GYM-CARD-RULES-WIRE-003
// @spec NC-GYM-CARD-RULES-WIRE-004, NC-GYM-CARD-RULES-WIRE-005, NC-GYM-CARD-RULES-WIRE-006
// @spec NC-GYM-CARD-RULES-WIRE-009, NC-GYM-CARD-PROOF-207
#[test]
fn a_parameter_outside_its_range_is_refused_with_a_message_that_names_it_and_no_other() {
    let good = params(&SMALL);
    let rows = [
        (
            "A",
            Params {
                accounts: 0,
                ..good
            },
        ),
        (
            "START_DAY",
            Params {
                start_day: 0,
                ..good
            },
        ),
        (
            "START_DAY",
            Params {
                start_day: 60_001,
                ..good
            },
        ),
        (
            "START_DAY",
            Params {
                start_day: u32::MAX,
                ..good
            },
        ),
        ("DAYS", Params { days: 0, ..good }),
        (
            "DAYS",
            Params {
                days: 3_661,
                ..good
            },
        ),
        (
            "DAYS",
            Params {
                days: u32::MAX,
                ..good
            },
        ),
        (
            "N",
            Params {
                approvals: 0,
                ..good
            },
        ),
        (
            "N",
            Params {
                approvals: 65_536,
                ..good
            },
        ),
        (
            "N",
            Params {
                approvals: u32::MAX,
                ..good
            },
        ),
        ("I", Params { issuers: 0, ..good }),
        (
            "I",
            Params {
                issuers: 65_536,
                ..good
            },
        ),
        (
            "I",
            Params {
                issuers: u32::MAX,
                ..good
            },
        ),
        ("RUN_TAG", Params { run_tag: 0, ..good }),
    ];
    for (name, refused) in rows {
        let message = Model::new(&refused)
            .err()
            .unwrap_or_else(|| panic!("accepted {refused:?}"));
        assert_eq!(
            named_parameters(&message),
            [name],
            "{refused:?} gave: {message}"
        );
    }
}

// @spec NC-GYM-CARD-PROOF-207
#[test]
fn of_several_parameters_out_of_range_the_first_in_the_order_of_the_rules_is_named() {
    let mut refused = Params {
        accounts: 0,
        start_day: 0,
        days: 0,
        approvals: 0,
        issuers: 0,
        rules_version: 1,
        run_tag: 0,
        late_fee_first: 3_000,
        late_fee_repeat: 4_100,
        hold_days: 7,
    };
    type Repair = fn(&mut Params);
    let repairs: [(&str, Repair); 6] = [
        ("A", |params| params.accounts = u32::MAX), // with N = 65,535 below, too large a table
        ("START_DAY", |params| params.start_day = 1),
        ("DAYS", |params| params.days = 1),
        ("N", |params| params.approvals = 65_535),
        ("I", |params| params.issuers = 1),
        ("RUN_TAG", |params| params.run_tag = 1),
    ];
    for (name, repair) in repairs {
        let message = Model::new(&refused)
            .err()
            .unwrap_or_else(|| panic!("accepted {refused:?}"));
        assert_eq!(
            named_parameters(&message),
            [name],
            "{refused:?} gave: {message}"
        );
        repair(&mut refused);
    }
    let message = Model::new(&refused)
        .err()
        .expect("the size of the table is judged last");
    assert_eq!(named_parameters(&message), ["A", "N"], "{message}");
}

// @spec NC-GYM-CARD-RULES-WIRE-007, NC-GYM-CARD-RULES-WIRE-009, NC-GYM-CARD-PROOF-207
#[test]
fn a_table_of_more_than_two_to_the_32_minus_one_slots_is_refused_also_when_its_size_wraps() {
    let good = params(&World {
        statements: 1,
        days: 31,
        ..SMALL
    });
    let rows = [
        // 1 + 65,537 × 65,535 is 2^32, one slot too many, and 0 in 32 bits.
        (
            "one slot too many",
            Params {
                accounts: 65_537,
                approvals: 65_532,
                ..good
            },
        ),
        // 1 + 2^30 × 4 is 2^32 + 1, and 1 in 32 bits.
        (
            "wraps to one slot",
            Params {
                accounts: 1 << 30,
                approvals: 1,
                ..good
            },
        ),
        (
            "largest of everything",
            Params {
                accounts: u32::MAX,
                approvals: 65_535,
                days: 3_660,
                ..good
            },
        ),
        (
            "largest A",
            Params {
                accounts: u32::MAX,
                approvals: 1,
                ..good
            },
        ),
    ];
    for (name, refused) in rows {
        let message = Model::new(&refused)
            .err()
            .unwrap_or_else(|| panic!("{name}: accepted"));
        let named = named_parameters(&message);
        assert!(
            named.contains(&"A") && named.contains(&"N"),
            "{name}: {message}"
        );
    }
}

// @spec NC-GYM-CARD-RULES-WIRE-008, NC-GYM-CARD-RULES-WIRE-030, NC-GYM-CARD-RULES-WIRE-101
// @spec NC-GYM-CARD-RULES-WIRE-123, NC-GYM-CARD-PROOF-206, NC-GYM-CARD-PROOF-213, NC-GYM-CARD-PROOF-468
#[test]
fn parameters_at_both_ends_of_every_range_are_accepted_and_give_a_zeroed_table_of_the_derived_size()
{
    let good = params(&SMALL);
    let rows = [
        (133, good),
        (15, params(&EXAMPLE)),
        (259_001, params(&SLICE)),
        (
            1 + 45,
            Params {
                accounts: 1,
                approvals: 41,
                ..good
            },
        ),
        (
            133,
            Params {
                start_day: 1,
                days: 58,
                ..good
            },
        ),
        (
            1 + 3 * (2 + 121 + 40),
            Params {
                start_day: 60_000,
                days: 3_660,
                ..good
            },
        ),
        (1 + 3 * (2 + 1 + 40), Params { days: 1, ..good }),
        (
            1 + 3 * (2 + 2 + 1),
            Params {
                approvals: 1,
                ..good
            },
        ),
        (
            1 + 3 * (2 + 2 + 65_535),
            Params {
                approvals: 65_535,
                ..good
            },
        ),
        (133, Params { issuers: 1, ..good }),
        (
            133,
            Params {
                issuers: 65_535,
                ..good
            },
        ),
        (133, Params { run_tag: 1, ..good }),
        (
            133,
            Params {
                run_tag: u64::MAX,
                ..good
            },
        ),
    ];
    for (slot_count, accepted) in rows {
        let model = Model::new(&accepted).unwrap_or_else(|e| panic!("refused {accepted:?}: {e}"));
        assert_eq!(model.slot_count(), slot_count, "{accepted:?}");
        let table = model.slots();
        assert_eq!(table.len() as u64, slot_count * 64, "{accepted:?}");
        assert!(table.iter().all(|&byte| byte == 0), "{accepted:?}");
    }
}

// @spec NC-GYM-CARD-RULES-WIRE-010, NC-GYM-CARD-RULES-WIRE-015
#[test]
fn an_account_has_one_statement_slot_for_every_calendar_month_the_range_touches() {
    // (START_DAY, DAYS, C); the calendar dates of the first and last day stand beside each row.
    let rows = [
        (21_184, 1, 1),       // 2028-01-01 to 2028-01-01
        (21_184, 31, 1),      // to 2028-01-31
        (21_184, 32, 2),      // to 2028-02-01
        (21_184, 60, 2),      // to 2028-02-29, a leap day
        (21_184, 61, 3),      // to 2028-03-01
        (21_184, 366, 12),    // to 2028-12-31
        (21_184, 367, 13),    // to 2029-01-01
        (21_214, 1, 1),       // 2028-01-31 alone
        (21_214, 2, 2),       // to 2028-02-01: two days, two months
        (21_214, 31, 3),      // to 2028-03-01: 31 days, three months
        (21_243, 1, 1),       // 2028-02-29 alone
        (21_243, 2, 2),       // to 2028-03-01
        (11_015, 2, 1),       // 2000-02-28 to 2000-02-29: 2000 is a leap year
        (11_016, 2, 2),       // 2000-02-29 to 2000-03-01
        (47_540, 2, 2),       // 2100-02-28 to 2100-03-01: 2100 is not
        (1, 30, 1),           // 1970-01-02 to 1970-01-31
        (1, 31, 2),           // to 1970-02-01
        (21_184, 3_660, 121), // to 2038-01-07
        (21_214, 3_660, 122), // to 2038-02-06
        (60_000, 3_660, 121), // 2134-04-11 to 2144-04-17
    ];
    for (start_day, days, statements) in rows {
        let one = Params {
            accounts: 1,
            start_day,
            days,
            approvals: 1,
            issuers: 1,
            rules_version: 1,
            run_tag: 1,
            late_fee_first: 3_000,
            late_fee_repeat: 4_100,
            hold_days: 7,
        };
        let model = Model::new(&one).expect("accepted parameters");
        assert_eq!(
            model.slot_count(),
            1 + 2 + statements + 1,
            "{days} days from day {start_day}"
        );
    }
}

// ---- the record and its CRC -----------------------------------------------------------------

// @spec NC-GYM-CARD-RULES-WIRE-034, NC-GYM-CARD-RULES-WIRE-094, NC-GYM-CARD-RULES-WIRE-099
// @spec NC-GYM-CARD-RULES-WIRE-100, NC-GYM-CARD-PROOF-214
#[test]
fn the_record_crc_gives_both_known_answers_and_depends_on_every_byte_but_its_own_four() {
    let record = known_answer();
    assert_eq!(record_crc(&record), 0x981B_C068);
    let mut egress = record;
    egress[22] = 0x02;
    assert_eq!(record_crc(&egress), 0x09C7_0499, "as an egress record");

    for at in 0..128 {
        for bit in 0..8 {
            let mut changed = record;
            changed[at] ^= 1 << bit;
            let mut zeroed = changed;
            zeroed[40..44].fill(0);
            assert_eq!(
                record_crc(&changed),
                bitwise_crc(&zeroed),
                "byte {at}, bit {bit}"
            );
            assert_eq!(
                record_crc(&changed) == 0x981B_C068,
                (40..44).contains(&at),
                "byte {at}, bit {bit}"
            );
        }
    }
    assert_eq!(record_crc(&[0; 128]), bitwise_crc(&[0; 128]));
    let mut ones = [0xFF; 128];
    ones[40..44].fill(0);
    assert_eq!(record_crc(&[0xFF; 128]), bitwise_crc(&ones));
}

// @spec NC-GYM-CARD-RULES-WIRE-033, NC-GYM-CARD-RULES-WIRE-036, NC-GYM-CARD-RULES-WIRE-040
// @spec NC-GYM-CARD-RULES-WIRE-100, NC-GYM-CARD-PROOF-208
#[test]
fn the_known_answer_record_is_read_from_its_printed_bytes_and_approved_into_slot_42() {
    let mut model = model(&SLICE);
    assert_eq!(model.push(&open(&SLICE, 41, 12_345, 28)), NOTHING);
    assert_eq!(model.push(&known_answer()), EMITTED);
    let expected = AuthSlot {
        status: 1,
        cycle_day: 28,
        window_next: 8,
        open_to_buy: 12_345,
        decision_log: 0x1000_0000,
        credit_limit: 12_345,
        holds_window: 12_345,
        ..AuthSlot::default()
    };
    assert_eq!(slot(&model.slots(), 42), expected.bytes());
}

// ---- host checks ----------------------------------------------------------------------------

/// One valid record of each kind that a lived-in model accepts.
fn valid_controls() -> [(&'static str, Record); 3] {
    [
        ("TICK", control(TICK, 3, SMALL.at(3_600))),
        ("CHECKPOINT", control(CHECKPOINT, 6, SMALL.at(3_600))),
        ("END_OF_STREAM", control(END, 0, SMALL.at(3_600))),
    ]
}
fn valid_data() -> [(&'static str, Record); 4] {
    [
        ("ACCOUNT_OPEN", open(&SMALL, 1, 50_000, 9)),
        ("AUTH_DECIDE", leg(&SMALL, DECIDE, 0, 1, 10_000)),
        ("AUTH_RECORD", leg(&SMALL, RECORD, 0, 1, 10_000)),
        ("CLEARING", leg(&SMALL, CLEARING, 0, 1, 10_000)),
    ]
}
fn valid_records() -> Vec<(&'static str, Record)> {
    valid_controls().into_iter().chain(valid_data()).collect()
}

// @spec NC-GYM-CARD-RULES-WIRE-042, NC-GYM-CARD-RULES-WIRE-056, NC-GYM-CARD-RULES-WIRE-057
// @spec NC-GYM-CARD-RULES-WIRE-118, NC-GYM-CARD-PROOF-209
#[test]
fn a_record_whose_crc_does_not_match_is_dead_lettered_with_reason_4_wherever_the_damage_is() {
    for (name, record) in valid_records() {
        for at in (0..128).filter(|&at| at != 44) {
            let mut damaged = record;
            damaged[at] ^= 0x10;
            assert_rejected(&format!("{name}, byte {at} damaged"), &damaged, host(4));
        }
        let mut damaged = record;
        damaged[44] ^= 0x10;
        assert_rejected(
            &format!("{name}, flags damaged but CRC_PRESENT still set"),
            &damaged,
            host(4),
        );
    }
}

// @spec NC-GYM-CARD-RULES-WIRE-043, NC-GYM-CARD-RULES-WIRE-044, NC-GYM-CARD-RULES-WIRE-045
// @spec NC-GYM-CARD-RULES-WIRE-056, NC-GYM-CARD-RULES-WIRE-057, NC-GYM-CARD-PROOF-209
#[test]
fn every_status_that_is_neither_data_nor_control_is_dead_lettered_with_its_own_reason() {
    for status in 0..=u8::MAX {
        let reason = match status {
            0x01 | 0xFC | 0xFE | 0xFF => continue,
            0x02 => 3,
            0xEE => 1,
            _ => 2,
        };
        let record = with(&leg(&SMALL, DECIDE, 0, 1, 10_000), 22, &[status]);
        assert_rejected(&format!("status {status:#04x}"), &record, host(reason));
        assert_rejected(
            &format!("status {status:#04x}, no CRC"),
            &without_crc(&record),
            host(reason),
        );
    }
}

// @spec NC-GYM-CARD-RULES-WIRE-046, NC-GYM-CARD-RULES-WIRE-056, NC-GYM-CARD-RULES-WIRE-057
// @spec NC-GYM-CARD-PROOF-209
#[test]
fn a_reserved_flag_bit_or_a_used_dead_letter_field_or_scratch_byte_is_dead_lettered_with_reason_5()
{
    for (name, record) in valid_records() {
        for bit in 1..8 {
            let flagged = with(&record, 44, &[0x01 | 1 << bit]);
            assert_rejected(&format!("{name}, flag bit {bit}"), &flagged, host(5));
            assert_rejected(
                &format!("{name}, flag bit {bit}, no CRC"),
                &without_crc(&flagged),
                host(5),
            );
        }
        for at in 45..64 {
            for value in [0x01, 0x80, 0xFF] {
                let used = with(&record, at, &[value]);
                assert_rejected(&format!("{name}, byte {at} = {value}"), &used, host(5));
            }
        }
    }
}

// @spec NC-GYM-CARD-RULES-WIRE-047, NC-GYM-CARD-RULES-WIRE-056, NC-GYM-CARD-RULES-WIRE-057
// @spec NC-GYM-CARD-PROOF-209
#[test]
fn a_control_record_with_any_field_that_must_be_zero_in_use_is_dead_lettered_with_reason_10() {
    for (name, record) in valid_controls() {
        // domain_id, category_code; layout_id; primary_value, secondary_value; payload.
        for at in (16..22).chain(23..24).chain(24..40).chain(64..128) {
            for value in [0x01, 0x80, 0xA0] {
                let used = with(&record, at, &[value]);
                assert_rejected(
                    &format!("{name}, byte {at} = {value:#04x}"),
                    &used,
                    host(10),
                );
            }
            let used = without_crc(&with(&record, at, &[0x01]));
            assert_rejected(&format!("{name}, byte {at}, no CRC"), &used, host(10));
        }
    }
}

// @spec NC-GYM-CARD-RULES-WIRE-048, NC-GYM-CARD-RULES-WIRE-055, NC-GYM-CARD-RULES-WIRE-058
// @spec NC-GYM-CARD-RULES-WIRE-060, NC-GYM-CARD-RULES-WIRE-062, NC-GYM-CARD-PROOF-210
#[test]
fn a_checkpoint_is_accepted_exactly_when_its_epoch_is_above_that_of_the_last_accepted_one() {
    let good = |epoch: u64| control(CHECKPOINT, epoch, 0);
    let mut model = lived_in(); // CHECKPOINT 5 accepted
    let before = model.slots();
    let mut wrong_crc = good(900);
    wrong_crc[41] ^= 1;
    let steps = [
        ("epoch 0", good(0), host(9)),
        ("lower", good(4), host(9)),
        ("equal", good(5), host(9)),
        ("next", good(6), BARRIER),
        ("the same again", good(6), host(9)),
        ("a larger step", good(100), BARRIER),
        ("rejected for its CRC", wrong_crc, host(4)),
        (
            "rejected for a reserved byte",
            with(&good(901), 50, &[1]),
            host(5),
        ),
        (
            "rejected for a payload byte",
            with(&good(902), 127, &[1]),
            host(10),
        ),
        ("rejected for its epoch", good(99), host(9)),
        (
            "compared with 100, not with a rejected one",
            good(101),
            BARRIER,
        ),
        ("above 101 as an unsigned integer", good(1 << 63), BARRIER),
        ("below 2^63 as an unsigned integer", good(102), host(9)),
        ("the largest", good(u64::MAX), BARRIER),
        ("nothing is larger", good(u64::MAX), host(9)),
        ("and nothing wraps", good(0), host(9)),
    ];
    for (name, record, expected) in steps {
        assert_eq!(model.push(&record), expected, "{name}");
        assert_eq!(
            differences(&before, &model.slots()),
            [],
            "{name}: a CHECKPOINT changes no slot"
        );
    }

    let mut fresh = self::model(&SMALL);
    assert_eq!(
        fresh.push(&good(0)),
        host(9),
        "epoch 0 is not above the 0 before the first"
    );
    assert_eq!(fresh.push(&good(u64::MAX)), BARRIER);
}

// @spec NC-GYM-CARD-RULES-WIRE-049, NC-GYM-CARD-RULES-WIRE-050, NC-GYM-CARD-RULES-WIRE-056
// @spec NC-GYM-CARD-RULES-WIRE-057, NC-GYM-CARD-PROOF-209
#[test]
fn every_layout_but_the_card_years_is_dead_lettered_as_unknown_or_as_another_programs() {
    for layout in (0..=u8::MAX).filter(|&layout| layout != 0xA0) {
        let reason = if (1..=5).contains(&layout) { 7 } else { 6 };
        for (name, record) in valid_data() {
            let other = with(&record, 23, &[layout]);
            assert_rejected(&format!("{name}, layout {layout}"), &other, host(reason));
        }
    }
}

// @spec NC-GYM-CARD-RULES-WIRE-051, NC-GYM-CARD-RULES-WIRE-056, NC-GYM-CARD-RULES-WIRE-057
// @spec NC-GYM-CARD-RULES-WIRE-030, NC-GYM-CARD-PROOF-209
#[test]
fn a_slot_past_the_end_of_the_table_is_dead_lettered_with_reason_8_and_the_last_slot_is_not() {
    for (name, record) in valid_data() {
        for domain in [133_u32, 134, 1 << 16, 1 << 31, u32::MAX] {
            let outside = with(&record, 16, &domain.to_le_bytes());
            assert_rejected(&format!("{name}, slot {domain}"), &outside, host(8));
        }
    }
    let mut model = lived_in();
    assert_eq!(model.push(&leg(&SMALL, RECORD, 2, 39, 1)), NOTHING);
    assert_eq!(
        slot(&model.slots(), 132)[0],
        1,
        "slot 132 is the last of 133"
    );
}

// @spec NC-GYM-CARD-RULES-WIRE-041
#[test]
fn a_record_with_every_fault_gets_the_reason_of_the_first_check_and_each_repair_reveals_the_next() {
    let mut data = leg(&SMALL, DECIDE, 0, 1, 10_000);
    data[22] = 0x02;
    data[23] = 0x77;
    data[44] = 0x03;
    data[45] = 9;
    put(&mut data, 16, &u32::MAX.to_le_bytes());
    put(&mut data, 24, &0_i64.to_le_bytes());
    let mut epoch = control(CHECKPOINT, 5, 0);
    epoch[22] = 0xEE;
    epoch[23] = 0x01;
    epoch[44] = 0x05;
    epoch[127] = 1;

    // (offset, bytes, outcome once they are in place)
    type Repair = (usize, Vec<u8>, Outcome);
    let chains: [(&str, Record, Vec<Repair>); 2] = [
        (
            "data record",
            data,
            vec![
                (40, vec![0; 4], host(3)),
                (22, vec![0x55], host(2)),
                (22, vec![0x01], host(5)),
                (44, vec![0x01, 0], host(6)),
                (23, vec![0x05], host(7)),
                (23, vec![0xA0], host(8)),
                (16, SMALL.auth(0).to_le_bytes().to_vec(), APPLICATION),
                (24, 10_000_i64.to_le_bytes().to_vec(), EMITTED),
            ],
        ),
        (
            "control record",
            epoch,
            vec![
                (40, vec![0; 4], host(1)),
                (22, vec![0xFF], host(5)),
                (44, vec![0x01], host(10)),
                (23, vec![0], host(10)),
                (127, vec![0], host(9)),
                (0, 6_u64.to_le_bytes().to_vec(), BARRIER),
            ],
        ),
    ];
    for (name, mut record, repairs) in chains {
        assert_ne!(
            sealed(record),
            record,
            "{name}: the chain starts with a wrong CRC"
        );
        assert_eq!(
            lived_in().push(&record),
            host(4),
            "{name}: the CRC comes first"
        );
        for (at, bytes, expected) in repairs {
            record = with(&record, at, &bytes); // seals: the first repair is the CRC alone
            assert_eq!(
                lived_in().push(&record),
                expected,
                "{name} after repairing byte {at}"
            );
        }
    }
}

// @spec NC-GYM-CARD-RULES-WIRE-052, NC-GYM-CARD-RULES-WIRE-053, NC-GYM-CARD-RULES-WIRE-054
// @spec NC-GYM-CARD-RULES-WIRE-060, NC-GYM-CARD-RULES-WIRE-061, NC-GYM-CARD-RULES-WIRE-062
// @spec NC-GYM-CARD-PROOF-210, NC-GYM-CARD-PROOF-211
#[test]
fn a_checkpoint_or_end_of_stream_is_accepted_at_any_time_and_without_a_crc_and_changes_no_slot() {
    // A TICK's acceptance is in `src/state_tests.rs` and, with its effect, in the settlement tests.
    for timestamp_ns in [
        0,
        SMALL.open_ns() - 1,
        SMALL.at(0),
        SMALL.end_ns(),
        u64::MAX,
    ] {
        let rows = [
            (control(CHECKPOINT, 6, timestamp_ns), BARRIER),
            (control(CHECKPOINT, u64::MAX, timestamp_ns), BARRIER),
            (control(END, 0, timestamp_ns), NOTHING),
            (control(END, 5, timestamp_ns), NOTHING),
            (control(END, u64::MAX, timestamp_ns), NOTHING),
        ];
        for (record, expected) in rows {
            for record in [record, without_crc(&record)] {
                let mut model = lived_in();
                let before = model.slots();
                assert_eq!(model.push(&record), expected, "{record:?}");
                assert_eq!(differences(&before, &model.slots()), [], "{record:?}");
            }
        }
    }
}

// @spec NC-GYM-CARD-RULES-WIRE-063, NC-GYM-CARD-PROOF-212, NC-GYM-CARD-PROOF-467
#[test]
fn after_an_accepted_end_of_stream_no_record_of_any_kind_has_an_outcome_or_changes_a_slot() {
    let mut model = lived_in();
    assert_eq!(model.push(&control(END, 0, 0)), NOTHING);
    let before = model.slots();
    let mut later = valid_records();
    later.push(("a second END_OF_STREAM", control(END, 0, 0)));
    later.push(("a record of zeros", [0; 128]));
    later.push(("a wrong CRC", [0xFF; 128]));
    later.push(("a failed application check", leg(&SMALL, DECIDE, 0, 2, 0)));
    later.push(("a stale CHECKPOINT", control(CHECKPOINT, 1, 0)));
    for (name, record) in later {
        assert_eq!(model.push(&record), NOTHING, "{name}");
        assert_eq!(differences(&before, &model.slots()), [], "{name}");
    }
}

// @spec NC-GYM-CARD-RULES-WIRE-064
#[test]
fn a_dead_lettered_end_of_stream_does_not_end_the_stream() {
    let good = control(END, 0, 0);
    let mut wrong_crc = good;
    wrong_crc[127] ^= 1;
    let rows = [
        (wrong_crc, host(4)),
        (with(&good, 60, &[1]), host(5)),
        (with(&good, 23, &[0xA0]), host(10)),
    ];
    let mut model = lived_in();
    for (n, (record, expected)) in rows.into_iter().enumerate() {
        assert_eq!(model.push(&record), expected);
        let next = leg(&SMALL, DECIDE, 0, 1 + n as u32, 1);
        assert_eq!(model.push(&next), EMITTED, "the next record is applied");
    }
}

// ---- application checks ---------------------------------------------------------------------

// @spec NC-GYM-CARD-RULES-WIRE-068
#[test]
fn a_data_record_without_a_crc_fails_the_application_check_but_only_after_every_host_check() {
    for (name, record) in valid_data() {
        assert_rejected(
            &format!("{name}, no CRC"),
            &without_crc(&record),
            APPLICATION,
        );
        let mut matching = record;
        matching[44] = 0;
        assert_rejected(
            &format!("{name}, a matching CRC not declared"),
            &sealed(matching),
            APPLICATION,
        );
        let rows = [
            (23, vec![9], 6),
            (23, vec![1], 7),
            (16, vec![0xFF; 4], 8),
            (50, vec![1], 5),
        ];
        for (at, bytes, reason) in rows {
            let faulty = without_crc(&with(&record, at, &bytes));
            assert_rejected(&format!("{name}, no CRC, byte {at}"), &faulty, host(reason));
        }
    }
}

// @spec NC-GYM-CARD-RULES-WIRE-069, NC-GYM-CARD-RULES-WIRE-070, NC-GYM-CARD-RULES-WIRE-073
// @spec NC-GYM-CARD-RULES-WIRE-074, NC-GYM-CARD-RULES-WIRE-086, NC-GYM-CARD-RULES-WIRE-087
#[test]
fn a_time_kind_or_amount_out_of_range_is_dead_lettered_with_reason_11_for_every_kind_of_leg() {
    let time = |ns: u64| (8, ns.to_le_bytes().to_vec());
    let kind = |code: u16| (20, code.to_le_bytes().to_vec());
    let amount = |cents: i64| (24, cents.to_le_bytes().to_vec());
    let secondary = |value: u64| (32, value.to_le_bytes().to_vec());
    let faults = [
        (
            "a nanosecond before the opening day",
            time(SMALL.open_ns() - 1),
        ),
        ("at the end of the range", time(SMALL.end_ns())),
        ("time 0", time(0)),
        ("the largest time", time(u64::MAX)),
        ("kind 0", kind(0)),
        ("kind 5", kind(5)),
        ("kind 0x0102, whose low byte is a kind", kind(0x0102)),
        ("kind 0x0200, whose high byte is a kind", kind(0x0200)),
        ("the largest kind", kind(u16::MAX)),
        ("amount 0", amount(0)),
        ("amount -1", amount(-1)),
        ("the smallest amount", amount(i64::MIN)),
        ("a cent above the largest", amount(MAX_AMOUNT + 1)),
        ("2^32 + 1, which is 1 in 32 bits", amount((1 << 32) + 1)),
        ("-(2^32) + 1, which is 1 in 32 bits", amount(1 - (1 << 32))),
        ("the largest integer", amount(i64::MAX)),
        ("secondary 1", secondary(1)),
        ("secondary 2^63", secondary(1 << 63)),
    ];
    for (name, record) in valid_data() {
        for (fault, (at, bytes)) in &faults {
            assert_rejected(
                &format!("{name}, {fault}"),
                &with(&record, *at, bytes),
                APPLICATION,
            );
        }
    }
}

// @spec NC-GYM-CARD-RULES-WIRE-039, NC-GYM-CARD-RULES-WIRE-075, NC-GYM-CARD-RULES-WIRE-076
// @spec NC-GYM-CARD-RULES-WIRE-086
#[test]
fn an_opening_with_a_cycle_day_outside_1_to_28_or_a_further_payload_byte_is_dead_lettered() {
    let good = open(&SMALL, 1, 50_000, 9);
    for cycle_day in (0..=u8::MAX).filter(|day| !(1..=28).contains(day)) {
        assert_rejected(
            &format!("cycle day {cycle_day}"),
            &with(&good, 64, &[cycle_day]),
            APPLICATION,
        );
    }
    for at in 65..128 {
        for value in [0x01, 0x80] {
            assert_rejected(
                &format!("byte {at} = {value}"),
                &with(&good, at, &[value]),
                APPLICATION,
            );
        }
    }
}

// @spec NC-GYM-CARD-RULES-WIRE-040, NC-GYM-CARD-RULES-WIRE-082, NC-GYM-CARD-RULES-WIRE-086
#[test]
fn a_leg_with_a_payload_byte_beyond_its_five_fields_is_dead_lettered() {
    for kind in [DECIDE, RECORD, CLEARING] {
        let good = leg(&SMALL, kind, 0, 1, 10_000);
        for at in 80..128 {
            for value in [0x01, 0x80] {
                let used = with(&good, at, &[value]);
                assert_rejected(
                    &format!("kind {kind}, byte {at} = {value}"),
                    &used,
                    APPLICATION,
                );
            }
        }
    }
}

// @spec NC-GYM-CARD-RULES-WIRE-025, NC-GYM-CARD-RULES-WIRE-026, NC-GYM-CARD-RULES-WIRE-027
// @spec NC-GYM-CARD-RULES-WIRE-028, NC-GYM-CARD-RULES-WIRE-029, NC-GYM-CARD-RULES-WIRE-035
// @spec NC-GYM-CARD-RULES-WIRE-036, NC-GYM-CARD-RULES-WIRE-037, NC-GYM-CARD-RULES-WIRE-038
// @spec NC-GYM-CARD-RULES-WIRE-071, NC-GYM-CARD-RULES-WIRE-072, NC-GYM-CARD-RULES-WIRE-077
// @spec NC-GYM-CARD-RULES-WIRE-078, NC-GYM-CARD-RULES-WIRE-079, NC-GYM-CARD-RULES-WIRE-080
// @spec NC-GYM-CARD-RULES-WIRE-081, NC-GYM-CARD-RULES-WIRE-083, NC-GYM-CARD-RULES-WIRE-097
#[test]
fn of_every_combination_of_slots_only_the_well_addressed_ones_are_accepted() {
    // The table of `SMALL`, written out: slots 1 to 3 are AUTH, 13 to 52, 53 to 92 and 93 to 132 the
    // approvals of accounts 0, 1 and 2, and everything else is no slot a leg may name.
    let account_of_approval = |slot: u32| match slot {
        13..=52 => Some(1),
        53..=92 => Some(2),
        93..=132 => Some(3),
        _ => None,
    };
    // Every slot id in the table, and ids beyond it.
    let ids: Vec<u32> = (0..=134)
        .chain([1 << 16, (1 << 16) + 1, u32::MAX])
        .collect();
    let account_ids: Vec<u32> = (0..=14)
        .chain([52, 53, 132, 133, (1 << 16) + 1, u32::MAX])
        .collect();
    let mut accepted = 0;

    for &domain in ids.iter().filter(|&&id| id < 133) {
        let record = with(&open(&SMALL, 0, 50_000, 9), 16, &domain.to_le_bytes());
        let expected = if (1..=3).contains(&domain) {
            NOTHING
        } else {
            APPLICATION
        };
        assert_eq!(
            model(&SMALL).push(&record),
            expected,
            "ACCOUNT_OPEN to slot {domain}"
        );
    }

    // One model per kind: no account is open, so an accepted AUTH_DECIDE is declined and dropped,
    // and a repeated leg is accepted and dropped as well. Only acceptance is judged here.
    for kind in [DECIDE, RECORD, CLEARING] {
        let mut model = model(&SMALL);
        let good = leg(&SMALL, kind, 0, 0, 10_000);
        for &account_slot in &account_ids {
            for &approval_slot in &ids {
                let near = [0, 1, 2, 3, 4, 12, 13, account_slot, approval_slot];
                for domain in near.into_iter().filter(|&domain| domain < 133) {
                    let mut record = good;
                    put(&mut record, 16, &domain.to_le_bytes());
                    put(&mut record, 64, &account_slot.to_le_bytes());
                    put(&mut record, 68, &approval_slot.to_le_bytes());
                    let own = if kind == DECIDE {
                        account_slot
                    } else {
                        approval_slot
                    };
                    let agree = (1..=3).contains(&account_slot)
                        && account_of_approval(approval_slot) == Some(account_slot)
                        && domain == own;
                    accepted += u32::from(agree);
                    assert_eq!(
                        model.push(&sealed(record)),
                        if agree { NOTHING } else { APPLICATION },
                        "kind {kind} to slot {domain}, account slot {account_slot}, approval slot {approval_slot}"
                    );
                }
            }
        }
    }
    assert!(
        accepted >= 360,
        "each of 120 approvals was accepted for each kind"
    );
}

// @spec NC-GYM-CARD-RULES-WIRE-069, NC-GYM-CARD-RULES-WIRE-083, NC-GYM-CARD-RULES-WIRE-084
// @spec NC-GYM-CARD-RULES-WIRE-085, NC-GYM-CARD-RULES-WIRE-097, NC-GYM-CARD-PROOF-211
#[test]
fn a_leg_at_the_edge_of_every_range_is_accepted_and_its_carried_fields_are_never_judged() {
    let earliest = SMALL.open_ns().to_le_bytes().to_vec();
    let latest = (SMALL.end_ns() - 1).to_le_bytes().to_vec();
    let mut edges = vec![
        ("the first nanosecond", 8, earliest),
        ("the last nanosecond", 8, latest),
        ("one cent", 24, 1_i64.to_le_bytes().to_vec()),
        ("the largest amount", 24, MAX_AMOUNT.to_le_bytes().to_vec()),
        ("message number 0", 0, vec![0; 8]),
        ("the largest message number", 0, vec![0xFF; 8]),
    ];
    for cycle_day in [1, 28] {
        let record = open(&SMALL, 1, 50_000, cycle_day);
        assert_eq!(lived_in().push(&record), NOTHING, "cycle day {cycle_day}");
    }
    for (edge, at, bytes) in &edges {
        assert_eq!(
            lived_in().push(&with(&open(&SMALL, 1, 50_000, 9), *at, bytes)),
            NOTHING,
            "opening, {edge}"
        );
    }
    for (edge, bytes) in [("zero", [0; 4]), ("all ones", [0xFF; 4])] {
        edges.push((edge, 72, bytes.to_vec())); // merchant
        edges.push((edge, 76, bytes[..2].to_vec())); // mcc
        edges.push((edge, 78, bytes[..2].to_vec())); // issuer
    }
    for kind in [DECIDE, RECORD, CLEARING] {
        for (edge, at, bytes) in &edges {
            let record = with(&leg(&SMALL, kind, 0, 1, 10_000), *at, bytes);
            let outcome = lived_in().push(&record);
            assert_eq!(outcome.dead_letter, None, "kind {kind}, byte {at}: {edge}");
            assert!(!outcome.checkpoint);
        }
    }

    // The first day of all: OPEN_NS is 0. And the last: END_NS is day 63,660.
    let first = World {
        start_day: 1,
        days: 58,
        ..SMALL
    };
    let last = World {
        start_day: 60_000,
        days: 3_660,
        statements: 121,
        ..SMALL
    };
    for (world, opens, ends) in [
        (first, 0, 59 * DAY_NS),
        (last, 59_999 * DAY_NS, 63_660 * DAY_NS),
    ] {
        let at = |ns| leg_at(&world, RECORD, 0, 0, 1, ns);
        assert_eq!(model(&world).push(&at(opens)), NOTHING);
        assert_eq!(model(&world).push(&at(ends - 1)), NOTHING);
        assert_eq!(model(&world).push(&at(ends)), APPLICATION);
    }
}

// ---- output records -------------------------------------------------------------------------

/// Applies `stream` and builds both outputs from outcomes and input records, as the comparison does.
fn outputs(world: &World, stream: &[Record]) -> (Vec<Record>, Vec<Record>) {
    let mut model = model(world);
    let (mut egress, mut dead_letters) = (Vec::new(), Vec::new());
    for record in stream {
        let outcome = model.push(record);
        assert!(
            !(outcome.egress && outcome.dead_letter.is_some()),
            "never both"
        );
        if outcome.egress {
            let mut output = *record;
            output[22] = 0x02;
            let crc = record_crc(&output);
            put(&mut output, 40, &crc.to_le_bytes());
            egress.push(output);
        }
        if let Some(letter) = outcome.dead_letter {
            let mut output = *record;
            output[45] = letter.op_index;
            put(&mut output, 46, &letter.reason.to_le_bytes());
            dead_letters.push(output);
        }
    }
    (egress, dead_letters)
}

// @spec NC-GYM-CARD-RULES-WIRE-088, NC-GYM-CARD-RULES-WIRE-089, NC-GYM-CARD-RULES-WIRE-090
// @spec NC-GYM-CARD-RULES-WIRE-091, NC-GYM-CARD-RULES-WIRE-092, NC-GYM-CARD-RULES-WIRE-093
// @spec NC-GYM-CARD-RULES-WIRE-094, NC-GYM-CARD-RULES-WIRE-095, NC-GYM-CARD-RULES-WIRE-096
// @spec NC-GYM-CARD-RULES-WIRE-097, NC-GYM-CARD-RULES-WIRE-100
#[test]
fn the_outcomes_of_a_mixed_stream_give_exactly_the_expected_output_records_in_stream_order() {
    let known = known_answer();
    let mut wrong_crc = known;
    wrong_crc[0] ^= 1;
    let used_fields = with(&known, 45, &[0xAB, 0xCD, 0xEF]);
    let no_amount = with(&known, 24, &[0; 8]);
    let second = leg(&SLICE, DECIDE, 41, 8, 5);
    let stream = [
        no_amount,                          // dead letter 1
        open(&SLICE, 41, 12_350, 3),        // dropped
        wrong_crc,                          // dead letter 2
        known,                              // egress 1
        known,                              // repeated: dropped, no dead letter
        used_fields,                        // dead letter 3
        leg(&SLICE, RECORD, 41, 7, 12_345), // dropped
        control(CHECKPOINT, 1, 0),          // neither
        second,                             // egress 2, the last five cents
        leg(&SLICE, DECIDE, 41, 9, 1),      // declined: dropped, no dead letter
        control(CHECKPOINT, 1, 0),          // dead letter 4
        control(END, 0, 0),                 // neither
        no_amount,                          // after the end: neither
    ];
    let (egress, dead_letters) = outputs(&SLICE, &stream);

    let mut first_out = known;
    first_out[22] = 0x02;
    put(&mut first_out, 40, &[0x99, 0x04, 0xC7, 0x09]);
    assert_eq!(egress, [first_out, with(&second, 22, &[0x02])]);

    let marked = |record: &Record, op_index: u8, reason: u8| {
        let mut letter = *record;
        put(&mut letter, 45, &[op_index, reason, 0]);
        letter
    };
    let expected = [
        marked(&no_amount, 0x00, 11),
        marked(&wrong_crc, 0xFF, 4),
        marked(&used_fields, 0xFF, 5),
        marked(&control(CHECKPOINT, 1, 0), 0xFF, 9),
    ];
    assert_eq!(dead_letters, expected);
}
