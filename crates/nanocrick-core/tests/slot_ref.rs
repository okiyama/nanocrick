//! `SlotRef` / `AccountRef`: field-granular raw-pointer access to the shared live slot table.
use nc_core::nc_abi;
use nc_core::pipeline::{AccountRef, SlotRef};
use nc_core::state::StateTable;
use std::path::Path;

/// Names of the `fields.txt` rows of record `rec` whose field name starts with `prefix`.
fn fields_txt_rows(rec: &str, prefix: &str) -> Vec<String> {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../conformance/layout/fields.txt");
    let text = std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
    text.lines()
        .filter_map(|l| {
            let mut cols = l.split_whitespace();
            let (r, f) = (cols.next()?, cols.next()?);
            (r == rec && f.starts_with(prefix)).then(|| f.to_string())
        })
        .collect()
}

/// `(offset, size)` of a `fields.txt` row in the binding's compile-time-asserted listing.
fn listed(rec: &str, field: &str) -> (usize, usize) {
    nc_abi::layout_listing()
        .iter()
        .find(|(r, f, _, _)| *r == rec && *f == field)
        .map(|&(_, _, o, s)| (o, s))
        .unwrap_or_else(|| panic!("{rec} {field} is missing from nc_abi::layout_listing()"))
}

type Write = fn(&AccountRef<'_>);
type Read = fn(&AccountRef<'_>) -> Vec<u8>;

/// Every profile-1 accessor pair, keyed by its `fields.txt` row; each writer stores a value
/// with no zero byte, and each reader returns the field's little-endian bytes.
const ACCESSORS: [(&str, Write, Read); 7] = [
    ("SSA-TOTAL-SPEND-CENTS", |a| a.set_total_spend_cents(-0x0102_0304_0506_0708), |a| a.total_spend_cents().to_le_bytes().to_vec()),
    ("SSA-TX-COUNT", |a| a.set_tx_count(0x1112_1314_1516_1718), |a| a.tx_count().to_le_bytes().to_vec()),
    ("SSA-LAST-TIMESTAMP-NS", |a| a.set_last_timestamp_ns(0x2122_2324_2526_2728), |a| a.last_timestamp_ns().to_le_bytes().to_vec()),
    ("SSA-LAST-GEO-HASH", |a| a.set_last_geo_hash(0x3132_3334_3536_3738), |a| a.last_geo_hash().to_le_bytes().to_vec()),
    ("SSA-RISK-SPEND", |a| a.set_risk_flag(0, 0x41), |a| vec![a.risk_flag(0)]),
    ("SSA-RISK-VELOCITY", |a| a.set_risk_flag(1, 0x42), |a| vec![a.risk_flag(1)]),
    ("SSA-RISK-GEO", |a| a.set_risk_flag(2, 0x43), |a| vec![a.risk_flag(2)]),
];

/// The profile-1 accessors address exactly the byte ranges that `fields.txt` names for the
/// `NCSTATE.cpy` account fields, as computed (and compile-time asserted) by `nc-abi`.
// @spec NC-CORE-ABI-010, NC-CORE-RT-032
#[test]
fn account_accessors_address_the_fields_txt_byte_ranges() {
    let rows = fields_txt_rows("NC-STATE-SLOT", "SSA-");
    let mut covered: Vec<&str> = ACCESSORS.iter().map(|a| a.0).collect();
    covered.sort();
    let mut want: Vec<&str> = rows.iter().map(String::as_str).collect();
    want.sort();
    assert_eq!(covered, want, "one accessor per SSA-* row of fields.txt");

    const D: u32 = 70; // second 4 KiB page, so the slot base is not the table base
    for (name, write, read) in ACCESSORS {
        let (off, size) = listed("NC-STATE-SLOT", name);
        let table = StateTable::new(3000);
        let a = table.slot(D).account();
        write(&a);
        let slot = &table.as_bytes()[D as usize * 64..D as usize * 64 + 64];
        let value = read(&a);
        assert_eq!(value.len(), size, "{name}: accessor width");
        assert!(value.iter().all(|&b| b != 0), "{name}: test value has a zero byte");
        assert_eq!(&slot[off..off + size], &value[..], "{name}: bytes {off}..{}", off + size);
        for (i, &b) in slot.iter().enumerate() {
            if !(off..off + size).contains(&i) {
                assert_eq!(b, 0, "{name}: wrote byte {i} outside {off}..{}", off + size);
            }
        }
        let others = table.as_bytes().iter().enumerate().filter(|&(i, &b)| b != 0 && i / 64 != D as usize).count();
        assert_eq!(others, 0, "{name}: wrote outside slot {D}");
    }
}

/// `SlotRef` is a `Copy` handle that stage threads share (`Send + Sync`); it carries no
/// `&mut StateSlot`, so it can be handed to every stage at once.
fn shareable<T: Copy + Send + Sync>() {}

/// Three stage threads write disjoint fields of the same slots through `SlotRef` at the same time;
/// every write lands and none disturbs a byte another thread owns.
// @spec NC-CORE-RT-032
#[test]
fn concurrent_stage_threads_write_disjoint_fields_of_shared_slots() {
    shareable::<SlotRef<'static>>();
    shareable::<AccountRef<'static>>();
    const SLOTS: u32 = 128;
    const ROUNDS: u64 = 20_000;
    let table = StateTable::new(3000);
    let start = std::sync::Barrier::new(3);
    std::thread::scope(|s| {
        for k in 0..3usize {
            let (table, start) = (&table, &start);
            s.spawn(move || {
                start.wait();
                for _ in 0..ROUNDS {
                    for d in 0..SLOTS {
                        let a = table.slot(d).account();
                        match k {
                            0 => a.set_total_spend_cents(a.total_spend_cents().wrapping_add(1)),
                            1 => a.set_tx_count(a.tx_count().wrapping_add(1)),
                            _ => a.set_last_geo_hash(a.last_geo_hash().wrapping_add(1)),
                        }
                        a.set_risk_flag(k, a.risk_flag(k).wrapping_add(1));
                    }
                }
            });
        }
    });
    for d in 0..SLOTS {
        let a = table.slot(d).account();
        assert_eq!((a.total_spend_cents() as u64, a.tx_count(), a.last_geo_hash()), (ROUNDS, ROUNDS, ROUNDS), "slot {d}");
        assert_eq!((0..3).map(|k| a.risk_flag(k)).collect::<Vec<_>>(), vec![ROUNDS as u8; 3], "slot {d}");
        assert_eq!(a.last_timestamp_ns(), 0, "slot {d}: no thread owns last_timestamp_ns");
    }
}

/// Slot bytes `off..off + len` as an owned-mask.
fn mask(off: usize, len: usize) -> u64 {
    (0..len).fold(0u64, |m, i| m | 1 << (off + i))
}

fn spend_bytes() -> u64 {
    let (off, size) = listed("NC-STATE-SLOT", "SSA-TOTAL-SPEND-CENTS");
    mask(off, size)
}

/// A setter whose bytes are all in the ref's owned mask succeeds, and the other bytes of the
/// mask do not matter.
// @spec NC-CORE-RT-032
#[test]
fn setter_inside_the_owned_mask_writes() {
    let table = StateTable::new(8);
    let a = table.slot(3).with_owned(spend_bytes()).account();
    a.set_total_spend_cents(-5);
    assert_eq!(a.total_spend_cents(), -5);
    let (off, _) = listed("NC-STATE-SLOT", "SSA-RISK-GEO");
    table.slot(3).with_owned(mask(off, 1)).account().set_risk_flag(2, 7);
    assert_eq!(table.slot(3).account().risk_flag(2), 7);
}

/// Debug builds assert every setter's bytes lie in the owned mask the ref was handed with.
// @spec NC-CORE-RT-032
#[test]
#[should_panic(expected = "owned")]
#[cfg(debug_assertions)]
fn u64_setter_outside_the_owned_mask_panics() {
    let table = StateTable::new(8);
    table.slot(3).with_owned(!spend_bytes()).account().set_total_spend_cents(1);
}

/// A mask covering only part of a 8-byte field is still a violation.
// @spec NC-CORE-RT-032
#[test]
#[should_panic(expected = "owned")]
#[cfg(debug_assertions)]
fn u64_setter_with_a_partly_owned_field_panics() {
    let table = StateTable::new(8);
    let (off, size) = listed("NC-STATE-SLOT", "SSA-TX-COUNT");
    table.slot(3).with_owned(mask(off, size - 1)).account().set_tx_count(1);
}

// @spec NC-CORE-RT-032
#[test]
#[should_panic(expected = "owned")]
#[cfg(debug_assertions)]
fn u8_setter_outside_the_owned_mask_panics() {
    let table = StateTable::new(8);
    let (off, _) = listed("NC-STATE-SLOT", "SSA-RISK-GEO");
    table.slot(3).with_owned(!mask(off, 1)).account().set_risk_flag(2, 1);
}
