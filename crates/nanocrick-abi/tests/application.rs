//! Application layouts and profiles (abi-design §7.1, §8.1): the reserved id ranges, their
//! constants in the copybook, the C header and the binding, and the payload accessors.
use nc_abi::bytemuck::{self, Pod, Zeroable};
use nc_abi::{layout, profile, WireRecord};
use std::path::Path;
use std::process::Command;

fn repo_file(rel: &str) -> String {
    let p = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..").join(rel);
    std::fs::read_to_string(&p).unwrap_or_else(|e| panic!("{}: {e}", p.display()))
}

/// The `VALUE <lo> THRU <hi>` of the condition name `name` in copybook `cpy`.
fn copybook_range(cpy: &str, name: &str) -> (u64, u64) {
    let text = repo_file(&format!("crates/nanocrick-abi/copybooks/{cpy}"));
    let line = text
        .lines()
        .find(|l| l.split_whitespace().take(2).eq(["88", name]))
        .unwrap_or_else(|| panic!("no condition name {name} in {cpy}"));
    let w: Vec<&str> = line.split_whitespace().collect();
    assert_eq!((w[2], w[4]), ("VALUE", "THRU"), "{name}: {line}");
    (w[3].parse().unwrap(), w[5].trim_end_matches('.').parse().unwrap())
}

/// The data name that an `88` line of `cpy` belongs to: the nearest preceding non-88 item.
fn condition_owner(cpy: &str, name: &str) -> String {
    let text = repo_file(&format!("crates/nanocrick-abi/copybooks/{cpy}"));
    let mut owner = String::new();
    for l in text.lines() {
        let w: Vec<&str> = l.split_whitespace().collect();
        if w.len() >= 2 && w[0] == "88" && w[1] == name {
            return owner;
        }
        if w.len() >= 2 && w[0].len() == 2 && w[0].chars().all(|c| c.is_ascii_digit()) && w[0] != "88" {
            owner = w[1].trim_end_matches('.').to_string();
        }
    }
    panic!("no condition name {name} in {cpy}")
}

/// The value of a `#define` in `nanocrick_abi.h` (decimal or hex, optional `u` suffix).
fn header_define(name: &str) -> u64 {
    let text = repo_file("crates/nanocrick-abi/include/nanocrick_abi.h");
    let line = text
        .lines()
        .find(|l| l.split_whitespace().nth(1) == Some(name) && l.trim_start().starts_with("#define"))
        .unwrap_or_else(|| panic!("no #define {name} in nanocrick_abi.h"));
    let v = line.split_whitespace().nth(2).unwrap().trim_end_matches(['u', 'U']);
    match v.strip_prefix("0x").or_else(|| v.strip_prefix("0X")) {
        Some(hex) => u64::from_str_radix(hex, 16).unwrap(),
        None => v.parse().unwrap(),
    }
}

// @spec NC-CORE-ABI-070, NC-CORE-ABI-076, NC-CORE-ABI-077
#[test]
fn application_ranges_are_the_upper_halves_in_the_copybooks_the_header_and_the_binding() {
    for (cpy, name, field, range) in [
        ("NCWIRE.cpy", "WR-LAYOUT-APPLICATION", "WR-LAYOUT-ID", (128, 255)),
        ("NCOPABI.cpy", "OI-LAYOUT-APPLICATION", "OI-LAYOUT-ID", (128, 255)),
        ("NCSVPT.cpy", "SH-PROFILE-APPLICATION", "SH-PROFILE-ID", (32768, 65535)),
        ("NCOPABI.cpy", "OI-PROFILE-APPLICATION", "OI-PROFILE-ID", (32768, 65535)),
    ] {
        assert_eq!(copybook_range(cpy, name), range, "{cpy} {name}");
        assert_eq!(condition_owner(cpy, name), field, "{cpy} {name}");
    }
    assert_eq!((header_define("NC_LAYOUT_APP_FIRST"), header_define("NC_LAYOUT_APP_LAST")), (128, 255));
    assert_eq!((header_define("NC_PROFILE_APP_FIRST"), header_define("NC_PROFILE_APP_LAST")), (32768, 65535));
    assert_eq!((layout::APP_FIRST, layout::APP_LAST, profile::APP_FIRST, profile::APP_LAST), (0x80, 0xFF, 0x8000, 0xFFFF));
}

// @spec NC-CORE-ABI-077
#[test]
fn is_application_splits_each_id_space_at_its_high_bit() {
    for id in 0..=255u8 {
        assert_eq!(layout::is_application(id), id >= 0x80, "layout {id}");
    }
    for id in [0u16, 1, 4, 5, 0x7FFF] {
        assert!(!profile::is_application(id), "profile {id:#x}");
    }
    for id in [0x8000u16, 0x8001, 0xC000, 0xFFFF] {
        assert!(profile::is_application(id), "profile {id:#x}");
    }
}

fn record() -> WireRecord {
    let mut r: WireRecord = Zeroable::zeroed();
    r.payload.iter_mut().enumerate().for_each(|(i, b)| *b = 0xA0 ^ i as u8);
    r
}

// @spec NC-CORE-ABI-074
#[test]
fn payload_accessors_read_and_write_little_endian_integers_at_any_offset() {
    let mut r = record();
    r.set_payload_u16(5, 0xBEEF);
    assert_eq!(&r.payload[4..8], &[0xA4, 0xEF, 0xBE, 0xA7]);
    assert_eq!(r.payload_u16(5), 0xBEEF);
    r.set_payload_u32(0, 0x0102_0304);
    assert_eq!(&r.payload[0..4], &[4, 3, 2, 1]);
    assert_eq!(r.payload_u32(0), 0x0102_0304);
    r.set_payload_u64(56, 0x1122_3344_5566_7788);
    assert_eq!(&r.payload[56..64], &0x1122_3344_5566_7788u64.to_le_bytes());
    assert_eq!(r.payload_u64(56), 0x1122_3344_5566_7788);
    r.set_payload_i64(9, -2);
    assert_eq!((r.payload_i64(9), r.payload_u64(9)), (-2, u64::MAX - 1));
    r.set_payload_i32(17, i32::MIN);
    assert_eq!(r.payload_i32(17), i32::MIN);
    r.set_payload_i16(30, -300);
    assert_eq!(r.payload_i16(30), -300);
    r.set_payload_i8(63, -1);
    assert_eq!((r.payload_i8(63), r.payload_u8(63)), (-1, 0xFF));
    r.set_payload_u8(62, 7);
    assert_eq!(r.payload_u8(62), 7);
    // Nothing outside the payload moved.
    let mut z = record();
    z.payload = r.payload;
    assert_eq!(z, r);
}

// @spec NC-CORE-ABI-078
#[test]
#[should_panic]
fn a_payload_field_ending_past_byte_63_panics_on_read() {
    let _ = record().payload_u16(63);
}

// @spec NC-CORE-ABI-078
#[test]
#[should_panic]
fn a_payload_field_ending_past_byte_63_panics_on_write() {
    record().set_payload_u64(57, 1);
}

/// An application's payload, at the offsets of the conformance application layout (§3.4).
#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable, PartialEq, Eq, Debug)]
struct Event {
    units: [u8; 4],
    filler: u8,
    tag: [u8; 2],
    rest: [u8; 57],
}

// @spec NC-CORE-ABI-079
#[test]
fn payload_views_copy_the_64_payload_bytes_to_and_from_a_pod_type() {
    let r = record();
    let v: Event = r.payload_view();
    assert_eq!(bytemuck::bytes_of(&v), &r.payload[..]);
    let mut w = r;
    let e = Event { units: 70_000u32.to_le_bytes(), filler: 1, tag: 0x1234u16.to_le_bytes(), rest: [9; 57] };
    w.set_payload_view(&e);
    assert_eq!(&w.payload[..], bytemuck::bytes_of(&e));
    assert_eq!((w.payload_u32(0), w.payload_u16(5)), (70_000, 0x1234));
    assert_eq!((w.sequence_id, w.op_scratch), (r.sequence_id, r.op_scratch));
}

// @spec NC-CORE-ABI-079
#[test]
fn a_payload_view_of_another_size_does_not_compile() {
    let root = Path::new(env!("CARGO_TARGET_TMPDIR")).join("nc-abi-view-size");
    let krate = root.join("probe");
    std::fs::create_dir_all(krate.join("src")).unwrap();
    let manifest = format!(
        "[package]\nname = \"view-size-probe\"\nversion = \"0.0.0\"\nedition = \"2021\"\npublish = false\n\n\
         [dependencies]\nnc-abi = {{ package = \"nanocrick-abi\", path = {:?} }}\n\n[workspace]\n",
        env!("CARGO_MANIFEST_DIR")
    );
    std::fs::write(krate.join("Cargo.toml"), manifest).unwrap();
    std::fs::write(krate.join("src/lib.rs"), "pub fn half(r: &nc_abi::WireRecord) -> [u8; 32] { r.payload_view::<[u8; 32]>() }\n").unwrap();
    std::fs::copy(Path::new(env!("CARGO_MANIFEST_DIR")).join("../../Cargo.lock"), krate.join("Cargo.lock")).unwrap();
    let o = Command::new(std::env::var("CARGO").unwrap_or_else(|_| "cargo".into()))
        .args(["build", "--offline", "--lib", "--manifest-path"])
        .arg(krate.join("Cargo.toml"))
        .env("CARGO_TARGET_DIR", root.join("target"))
        .output()
        .unwrap();
    let stderr = String::from_utf8_lossy(&o.stderr);
    assert!(!o.status.success(), "a 32-byte payload view compiled");
    assert!(stderr.contains("64"), "the error does not name the 64-byte requirement:\n{stderr}");
}
