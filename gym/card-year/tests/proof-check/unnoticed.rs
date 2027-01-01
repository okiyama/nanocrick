// lane: proof-check
//! The wrong expiries that no invariant sees: the table of *unnoticed expiries* in `proof-design.md` §8. Each row is planted into
//! the images of a finished run of `card-year`, which is then given to `check` and to `compare`.
use super::*;
use crate::version_3::{day, F};
use nc_gym_card::proof::compare::payments::expiry::expiry_stream;
use nc_gym_card::wire::{DAY_NS, SECOND_NS};
use std::collections::BTreeMap;

const DESIGN: &str = include_str!("../../../../docs/intent/gym/card-year/proof/proof-design.md");

/// AUTH and LEDGER of account 0.
const AUTH: u32 = 1;
const LEDGER: u32 = 3;
const OTB: F = F(8, 8);
const HOLDS: F = F(8, 8);
const COUNT: F = F(26, 2);
const STATE: F = F(48, 1);
const FLAGS: F = F(50, 1);
const HOLD: F = F(52, 4);
const SETTLED: F = F(60, 4);

/// Slot, field, the value the table calls right, the planted one.
type Change = (u32, F, i64, i64);

/// A row of the table.
struct Row {
    example: &'static str,
    /// The first barrier with the planted values, in days and hours of January 2028.
    from: (u8, u64),
    /// Whether the later barriers have them too.
    on: bool,
    changes: &'static [Change],
    /// The cells of the row up to the rule behind it.
    told: &'static str,
}

const ROWS: [Row; 8] = [
    Row {
        example: "L1",
        from: (9, 0),
        on: true,
        changes: &[(7, SETTLED, 777_600, 727_200)],
        told: "| L1 | from 9 January on | slot 7: `settled_s` 777,600 | 727,200, the second of 8 January 10:00 |",
    },
    Row {
        example: "L4",
        from: (9, 0),
        on: true,
        changes: &[(7, STATE, 2, 4), (7, FLAGS, 0, 4)],
        told: "| L4 | from 9 January on | slot 7: `CLEARED`, `flags` 0 | `EXPIRED`, `flags` 4 |",
    },
    Row {
        example: "L31",
        from: (9, 12),
        on: false,
        changes: &[
            (7, STATE, 4, 1),
            (7, HOLD, 0, 30_000),
            (7, SETTLED, 820_800, 208_800),
            (8, STATE, 4, 1),
            (8, HOLD, 0, 10_000),
            (8, SETTLED, 820_800, 208_800),
            (LEDGER, HOLDS, 0, 40_000),
            (AUTH, OTB, 50_000, 10_000),
        ],
        told: "| L31 | 9 January 12:00 alone | slots 7 and 8: `EXPIRED`, `hold` 0, `settled_s` 820,800 | `OPEN`, `hold` 30,000 and 10,000, `settled_s` 208,800 |",
    },
    Row {
        example: "L31",
        from: (9, 12),
        on: false,
        changes: &[(8, STATE, 4, 1), (8, HOLD, 0, 10_000), (8, SETTLED, 820_800, 208_800), (LEDGER, HOLDS, 0, 10_000), (AUTH, OTB, 50_000, 40_000)],
        told: "| L31 | 9 January 12:00 alone | slot 8: `EXPIRED`, `hold` 0, `settled_s` 820,800 | `OPEN`, `hold` 10,000, `settled_s` 208,800 |",
    },
    Row {
        example: "L10",
        from: (11, 0),
        on: true,
        changes: &[(7, SETTLED, 882_000, 864_000)],
        told: "| L10 | from 11 January on | slot 7: `settled_s` 882,000 | 864,000 |",
    },
    Row {
        example: "L5",
        from: (10, 0),
        on: true,
        changes: &[(7, SETTLED, 781_200, 777_600)],
        told: "| L5 | from 10 January on | slot 7: `settled_s` 781,200 | 777,600 |",
    },
    Row { example: "L7", from: (10, 0), on: true, changes: &[(7, FLAGS, 6, 4)], told: "| L7 | from 10 January on | slot 7: `flags` 6 | 4 |" },
    Row { example: "L5", from: (10, 0), on: false, changes: &[(LEDGER, COUNT, 1, 0)], told: "| L5 | 10 January alone | slot 3: `cycle_purchase_count` 1 | 0 |" },
];

// @spec NC-GYM-CARD-PROOF-1233
#[test]
fn the_planted_expiries_are_the_rows_of_the_design() {
    let table = DESIGN.split_once("| Example | Planted at the barriers |").expect("the table").1;
    let rows: Vec<&str> = table.lines().skip(2).take_while(|line| line.starts_with('|')).collect();
    assert_eq!(rows.len(), ROWS.len());
    for (line, row) in rows.iter().zip(&ROWS) {
        assert!(line.starts_with(row.told), "{line}");
    }
}

fn get(slots: &[u8], slot: u32, F(at, bytes): F) -> i64 {
    let mut value = [0; 8];
    value[..bytes].copy_from_slice(&slots[slot as usize * 64 + at..][..bytes]);
    i64::from_le_bytes(value)
}
fn set(slots: &mut [u8], slot: u32, F(at, bytes): F, value: i64) {
    slots[slot as usize * 64 + at..][..bytes].copy_from_slice(&value.to_le_bytes()[..bytes]);
}

/// Every file of the run directory that holds an image of this epoch: `check` reads the savepoint pair where it has the epoch
/// and the kept copy elsewhere.
fn files_of(d: &Path, epoch: u64) -> Vec<PathBuf> {
    let pair = ["sp.a", "sp.b"].map(|f| d.join(f)).into_iter().filter(|p| read(p).0.epoch_id == epoch);
    pair.chain([kept(d, epoch)]).collect()
}
fn store(d: &Path, h: &SavepointHeader, slots: &[u8]) {
    for path in files_of(d, h.epoch_id) {
        write(&path, h, PROFILE, slots);
    }
}
fn check(d: &Path, epoch: u64) -> Output {
    card(&["check", s(d), "--epoch", &epoch.to_string()])
}

// @spec NC-GYM-CARD-PROOF-1233, NC-GYM-CARD-PROOF-203
#[test]
fn the_checker_is_silent_over_every_unnoticed_expiry_and_compare_names_its_slots() {
    for (n, row) in ROWS.iter().enumerate() {
        let what = format!("row {}, {}", n + 1, row.example);
        let d = scratch(&format!("unnoticed-{}", n + 1)).join("run");
        expiry_stream(row.example).expect("an example").write(&d, "unnoticed").unwrap();
        ends(&card(&["run", "--dir", s(&d), "--keep-images", "all"]), 0);
        let last = read(&newest(&d)).0.epoch_id;
        let images: BTreeMap<u64, _> = (1..=last).map(|epoch| (epoch, read(&kept(&d, epoch)))).collect();
        let first = u64::from(day(2028, 1, row.from.0)) * DAY_NS + row.from.1 * 3_600 * SECOND_NS;
        let planted: Vec<u64> = images.iter().filter(|(_, (h, _))| h.barrier_timestamp_ns == first || row.on && h.barrier_timestamp_ns > first).map(|(&epoch, _)| epoch).collect();
        assert!(images[&planted[0]].0.barrier_timestamp_ns == first && (planted.len() > 1) == row.on, "{what}: {planted:?}");
        for epoch in &planted {
            let (h, mut slots) = images[epoch].clone();
            for &(slot, field, right, wrong) in row.changes {
                assert_eq!(get(&slots, slot, field), right, "{what}, epoch {epoch}, slot {slot}: not what the table calls right");
                set(&mut slots, slot, field, wrong);
            }
            store(&d, &h, &slots);
        }
        for epoch in 1..=last {
            let o = check(&d, epoch);
            assert!(o.status.code() == Some(0) && !text(&o).contains("failed: "), "{what}, epoch {epoch}: {}", text(&o));
        }
        let mut slots: Vec<u32> = row.changes.iter().map(|change| change.0).collect();
        slots.sort_unstable();
        slots.dedup();
        let list = slots.iter().map(u32::to_string).collect::<Vec<_>>().join(", ");
        for epoch in &planted {
            let o = card(&["compare", s(&d), "--epochs", &epoch.to_string()]);
            let line = format!("slots differing at this epoch: {}   ({list})", slots.len());
            assert!(o.status.code() == Some(1) && stdout(&o).lines().any(|l| l == line), "{what}, epoch {epoch}: {}", text(&o));
        }
        // The files that `check` was silent about are those it reads: with a cent more held in LEDGER it reports them.
        for epoch in &planted {
            let (h, mut slots) = read(&kept(&d, *epoch));
            let held = get(&slots, LEDGER, HOLDS);
            set(&mut slots, LEDGER, HOLDS, held + 1);
            store(&d, &h, &slots);
            let o = check(&d, *epoch);
            assert_eq!(o.status.code(), Some(1), "{what}, epoch {epoch}, with a cent more held: {}", text(&o));
        }
    }
}
