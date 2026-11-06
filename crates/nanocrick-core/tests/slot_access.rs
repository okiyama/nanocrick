//! `SlotRef` field access for any profile (runtime-design §6.1): typed little-endian accessors by
//! offset and `Pod` views copied under the owned mask.
use nc_core::nc_abi::bytemuck::{Pod, Zeroable};
use nc_core::state::StateTable;

const D: u32 = 70; // second 4 KiB page, so the slot base is not the table base

fn slot_bytes(t: &StateTable, d: u32) -> [u8; 64] {
    t.read_slot(d)
}

/// Every byte of every slot except `d` is zero.
fn only_slot_written(t: &StateTable, d: u32) {
    let others = t.as_bytes().iter().enumerate().filter(|&(i, &b)| b != 0 && i / 64 != d as usize).count();
    assert_eq!(others, 0, "a write reached outside slot {d}");
}

// @spec NC-CORE-RT-034
#[test]
fn typed_accessors_read_and_write_little_endian_fields_at_any_offset() {
    let t = StateTable::new(3000);
    let s = t.slot(D);
    s.set_u16(21, 0xBEEF);
    s.set_u32(16, 0x0102_0304);
    s.set_u8(20, 0x7F);
    s.set_i64(8, -2);
    s.set_u64(0, 0x1122_3344_5566_7788);
    s.set_i32(23, i32::MIN + 1);
    s.set_i16(60, -300);
    s.set_i8(63, -1);
    s.set_u32(41, 0xDEAD_BEEF);
    let b = slot_bytes(&t, D);
    assert_eq!(&b[0..8], &0x1122_3344_5566_7788u64.to_le_bytes());
    assert_eq!(&b[8..16], &(-2i64).to_le_bytes());
    assert_eq!(&b[16..20], &[4, 3, 2, 1]);
    assert_eq!((b[20], &b[21..23]), (0x7F, &[0xEF, 0xBE][..]));
    assert_eq!(&b[23..27], &(i32::MIN + 1).to_le_bytes());
    assert_eq!(&b[41..45], &0xDEAD_BEEFu32.to_le_bytes());
    assert_eq!(&b[60..62], &(-300i16).to_le_bytes());
    assert_eq!(b[63], 0xFF);
    assert_eq!((s.get_u64(0), s.get_i64(8), s.get_u64(8)), (0x1122_3344_5566_7788, -2, u64::MAX - 1));
    assert_eq!((s.get_u32(16), s.get_u8(20), s.get_u16(21), s.get_i32(23)), (0x0102_0304, 0x7F, 0xBEEF, i32::MIN + 1));
    assert_eq!((s.get_i16(60), s.get_u16(60), s.get_i8(63), s.get_u8(63)), (-300, (-300i16) as u16, -1, 0xFF));
    assert_eq!(s.get_u32(41), 0xDEAD_BEEF);
    only_slot_written(&t, D);
}

// @spec NC-CORE-RT-037
#[test]
#[should_panic]
fn a_field_ending_past_slot_byte_63_panics_on_write() {
    let t = StateTable::new(3000);
    t.slot(D).set_u16(63, 1);
}

// @spec NC-CORE-RT-037
#[test]
#[should_panic]
fn a_field_ending_past_slot_byte_63_panics_on_read() {
    let t = StateTable::new(3000);
    let _ = t.slot(D).get_u64(57);
}

// @spec NC-CORE-RT-038
#[cfg(debug_assertions)]
#[test]
#[should_panic(expected = "owned")]
fn a_write_outside_the_owned_mask_panics_in_debug_builds() {
    let t = StateTable::new(3000);
    t.slot(D).with_owned(0x00FF).set_u16(7, 1); // byte 8 is not owned
}

// @spec NC-CORE-RT-038
#[cfg(debug_assertions)]
#[test]
#[should_panic(expected = "owned")]
fn a_read_outside_the_owned_mask_panics_in_debug_builds() {
    let t = StateTable::new(3000);
    let _ = t.slot(D).with_owned(0xFF00).get_u8(0);
}

// @spec NC-CORE-RT-034
#[test]
fn owned_reports_the_mask_a_ref_carries() {
    let t = StateTable::new(3000);
    assert_eq!(t.slot(D).owned(), u64::MAX);
    assert_eq!(t.slot(D).with_owned(0x7F_0000).owned(), 0x7F_0000);
}

/// A view at the offsets of the conformance application profile (§3.4 of the conformance LLD).
#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable, PartialEq, Eq, Debug)]
struct Tally {
    count: u64,
    sum: i64,
    max_units: u32,
    over: u8,
    last_tag: [u8; 2],
    rest: [u8; 41],
}

const COUNT_BYTES: u64 = 0xFFFF; // bytes 0..15
const LIMIT_BYTES: u64 = 0x7F_0000; // bytes 16..22

// @spec NC-CORE-RT-035
#[test]
fn load_takes_the_owned_bytes_and_zeroes_the_rest() {
    let t = StateTable::new(3000);
    let mut full = [0u8; 64];
    full.iter_mut().enumerate().for_each(|(i, b)| *b = 0x80 | i as u8);
    t.write_slot(D, &full);
    let v: Tally = t.slot(D).with_owned(LIMIT_BYTES).load();
    let b = nc_core::nc_abi::bytemuck::bytes_of(&v);
    for (i, &x) in b.iter().enumerate() {
        assert_eq!(x, if (16..23).contains(&i) { 0x80 | i as u8 } else { 0 }, "byte {i}");
    }
    let all: Tally = t.slot(D).load();
    assert_eq!(nc_core::nc_abi::bytemuck::bytes_of(&all), &full[..]);
    let none: Tally = t.slot(D).with_owned(0).load();
    assert_eq!(none, Tally::zeroed());
}

// @spec NC-CORE-RT-039
#[test]
fn store_writes_exactly_the_owned_bytes() {
    let t = StateTable::new(3000);
    let mut full = [0u8; 64];
    full.iter_mut().enumerate().for_each(|(i, b)| *b = 0x40 | i as u8);
    t.write_slot(D, &full);
    let s = t.slot(D).with_owned(COUNT_BYTES);
    let mut v: Tally = s.load();
    assert_eq!(v.count, u64::from_le_bytes(full[0..8].try_into().unwrap()));
    v.count = 7;
    v.sum = -9;
    s.store(&v);
    let b = slot_bytes(&t, D);
    assert_eq!(&b[0..8], &7u64.to_le_bytes());
    assert_eq!(&b[8..16], &(-9i64).to_le_bytes());
    assert_eq!(&b[16..], &full[16..], "bytes outside the mask are not written");
    // An empty mask writes nothing.
    t.slot(D).with_owned(0).store(&Tally::zeroed());
    assert_eq!(slot_bytes(&t, D), b);
}

// @spec NC-CORE-RT-039
#[cfg(debug_assertions)]
#[test]
#[should_panic(expected = "owned")]
fn storing_a_change_to_an_unowned_field_panics_in_debug_builds() {
    let t = StateTable::new(3000);
    let s = t.slot(D).with_owned(LIMIT_BYTES);
    let mut v: Tally = s.load();
    v.count = 1; // bytes 0..7 belong to another operator
    s.store(&v);
}

// @spec NC-CORE-RT-046
#[test]
fn update_loads_applies_and_stores() {
    let t = StateTable::new(3000);
    let s = t.slot(D).with_owned(LIMIT_BYTES);
    let seen = s.update(|v: &mut Tally| {
        v.max_units = 70_000;
        v.over = 1;
        v.last_tag = 0x1234u16.to_le_bytes();
        v.max_units
    });
    assert_eq!(seen, 70_000);
    let b = slot_bytes(&t, D);
    assert_eq!(&b[16..20], &70_000u32.to_le_bytes());
    assert_eq!((b[20], &b[21..23]), (1, &[0x34, 0x12][..]));
    assert!(b[..16].iter().chain(&b[23..]).all(|&x| x == 0));
    only_slot_written(&t, D);
}

/// Two threads update disjoint owned ranges of the same slot through views at the same time;
/// because `store` writes only the owned bytes, neither loses the other's updates.
// @spec NC-CORE-RT-035, NC-CORE-RT-039, NC-CORE-RT-046
#[test]
fn concurrent_views_of_disjoint_owned_ranges_lose_no_update() {
    const N: u64 = 20_000;
    let t = StateTable::new(64);
    std::thread::scope(|sc| {
        sc.spawn(|| {
            let s = t.slot(3).with_owned(COUNT_BYTES);
            for _ in 0..N {
                s.update(|v: &mut Tally| {
                    v.count += 1;
                    v.sum -= 2;
                });
            }
        });
        sc.spawn(|| {
            let s = t.slot(3).with_owned(LIMIT_BYTES);
            for i in 0..N {
                s.update(|v: &mut Tally| {
                    v.max_units = v.max_units.max(i as u32);
                    v.last_tag = (i as u16).to_le_bytes();
                });
            }
        });
    });
    let v: Tally = t.slot(3).load();
    assert_eq!((v.count, v.sum, v.max_units, u16::from_le_bytes(v.last_tag)), (N, -2 * N as i64, N as u32 - 1, (N - 1) as u16));
}
