// lane: v5-oracle
//! The 124 streams of `gym/card-year/third-model/mid-year-rule/vectors.json` through the oracle: every
//! byte of the last table, of egress and of the dead letters, and the table at the last barrier before
//! the first record of kind 6, at which versions 4 and 5 agree. The runs that change their version
//! there are in `src/state_tests/limit.rs`.

mod limit_vectors;
mod support;

use limit_vectors::{vectors, Vector};
use nc_gym_card_oracle::{Model, Params};
use support::*;

fn model(vector: &Vector, rules_version: u32) -> Model {
    let p = vector.params;
    Model::new(&Params {
        accounts: p.accounts,
        start_day: p.start_day,
        days: p.days,
        approvals: p.approvals,
        issuers: p.issuers,
        rules_version,
        run_tag: p.run_tag,
        late_fee_first: p.late_fee_first,
        late_fee_repeat: p.late_fee_repeat,
        hold_days: p.hold_days,
    })
    .unwrap_or_else(|refusal| panic!("{}: {refusal}", vector.name))
}

struct Ran {
    model: Model,
    egress: Vec<Record>,
    dead_letters: Vec<Record>,
    /// The table at the barrier `Vector::change` names.
    at_change: Option<Vec<u8>>,
}

/// Runs the vector, or its records up to the barrier of the change.
fn run(vector: &Vector, rules_version: u32, to_the_change: bool) -> Ran {
    let mut ran = Ran {
        model: model(vector, rules_version),
        egress: Vec::new(),
        dead_letters: Vec::new(),
        at_change: None,
    };
    for record in &vector.records {
        let outcome = ran.model.push(record);
        if outcome.egress {
            // `rules-design.md` §3.4: the record with status 2 and a new CRC.
            ran.egress.push(with(record, 22, &[2]));
        }
        if let Some(letter) = outcome.dead_letter {
            // The record with its two fields, and its CRC as it was.
            let mut dead = *record;
            dead[45] = letter.op_index;
            put(&mut dead, 46, &letter.reason.to_le_bytes());
            ran.dead_letters.push(dead);
        }
        let epoch = u64::from_le_bytes(std::array::from_fn(|k| record[k]));
        if outcome.checkpoint && vector.change.as_ref().is_some_and(|c| c.0 == epoch) {
            ran.at_change = Some(ran.model.slots());
            if to_the_change {
                break;
            }
        }
    }
    ran
}

// @spec NC-GYM-CARD-PROOF-1280, NC-GYM-CARD-RULES-LIMIT-002, NC-GYM-CARD-RULES-LIMIT-006
// @spec NC-GYM-CARD-RULES-LIMIT-007, NC-GYM-CARD-RULES-LIMIT-008, NC-GYM-CARD-RULES-LIMIT-009
// @spec NC-GYM-CARD-RULES-LIMIT-010, NC-GYM-CARD-RULES-LIMIT-013, NC-GYM-CARD-RULES-LIMIT-015
// @spec NC-GYM-CARD-RULES-LIMIT-016, NC-GYM-CARD-RULES-LIMIT-018, NC-GYM-CARD-RULES-LIMIT-022
// @spec NC-GYM-CARD-RULES-LIMIT-023, NC-GYM-CARD-RULES-LIMIT-024, NC-GYM-CARD-RULES-LIMIT-027
// @spec NC-GYM-CARD-RULES-LIMIT-039, NC-GYM-CARD-RULES-LIMIT-040
#[test]
fn every_vector_of_the_two_models_ends_with_their_bytes() {
    let vectors = vectors();
    let (mut at_version_5, mut changes, mut refused, mut records) = (0, 0, 0, 0);
    for vector in &vectors {
        let name = &vector.name;
        let version = vector.params.rules_version;
        let ran = run(vector, version, false);
        let table = ran.model.slots();
        // Slot by slot first, for a message that says where.
        for id in 0..(table.len() / 64) as u32 {
            let stated = vector.slots.iter().find(|(slot, _)| *slot == id);
            let wanted = stated.map_or([0; 64], |(_, bytes)| *bytes);
            assert_eq!(slot(&table, id), wanted, "{name}: slot {id}");
        }
        assert_eq!(sha256(&table), vector.table_sha256, "{name}: the table");
        assert_eq!(ran.egress, vector.egress, "{name}: egress");
        assert_eq!(sha256(&ran.egress.concat()), vector.egress_sha256, "{name}");
        let letter = |dead: &Record| (dead[45], u16::from_le_bytes([dead[46], dead[47]]));
        let letters: Vec<(u8, u16)> = ran.dead_letters.iter().map(letter).collect();
        assert_eq!(letters, vector.dead_letters, "{name}: the dead letters");
        let digest = sha256(&ran.dead_letters.concat());
        assert_eq!(digest, vector.dead_letters_sha256, "{name}: their bytes");
        if let Some((epoch, digest)) = &vector.change {
            let before = run(vector, 4, true);
            for ran in [&ran, &before] {
                let table = ran.at_change.as_ref().expect("the epoch of the change");
                assert_eq!(&sha256(table), digest, "{name}: the table at {epoch}");
            }
            changes += 1;
        }
        at_version_5 += u32::from(version == 5);
        let first_approval =
            table.len() as u32 / 64 - vector.params.accounts * vector.params.approvals;
        let approvals = vector.slots.iter().filter(|(id, _)| *id >= first_approval);
        refused += approvals.filter(|(_, slot)| slot[49] == 5).count();
        records += vector.records.len();
    }
    println!(
        "{} vectors, {records} records, {changes} changes",
        vectors.len()
    );
    assert_eq!((vectors.len(), at_version_5, records), (124, 113, 37_768));
    assert!(changes >= 100 && refused >= 100, "{changes}, {refused}");
}

/// The two streams that no worked example can state are among them.
// @spec NC-GYM-CARD-PROOF-212, NC-GYM-CARD-PROOF-467
#[test]
fn a_limit_after_the_end_and_a_repeated_epoch_are_among_the_vectors() {
    let vectors = vectors();
    let find = |name: &str| {
        let found = vectors.iter().find(|vector| vector.name == name);
        found.unwrap_or_else(|| panic!("no vector {name}"))
    };
    let after = find("a limit after the end");
    let end = after.records.iter().position(|record| record[22] == END);
    let behind = &after.records[end.expect("an END_OF_STREAM") + 1..];
    assert_eq!(behind.len(), 2);
    assert!(behind.iter().all(|record| record[20] == 6));
    // Neither is a dead letter or a limit.
    assert_eq!(run(after, 5, false).dead_letters.len(), 0);

    let again = find("an epoch again");
    assert_eq!(again.dead_letters, [(0xFF, 9), (0xFF, 9)]);
}
