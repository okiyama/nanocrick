mod common;
use common::*;
use nc_core::nc_abi::{bytemuck, SavepointHeader, NC_SAVEPOINT_LAYOUT_VERSION};
use nc_core::savepoint::{image, merkle_root, validate_bytes, Invalid, Migrations, Store, Which};
use nc_core::state::StateTable;

const SLOTS: u64 = 3000;
const L: u16 = NC_SAVEPOINT_LAYOUT_VERSION;

/// Test step from layout `L - 1` to `L`: layout `L - 1` stores the eight 64-bit words of a slot
/// in reverse order. The step is its own inverse, which is how the old-layout file is built.
fn reverse_words(s: &[u8; 64]) -> [u8; 64] {
    let mut out = [0u8; 64];
    for w in 0..8 {
        out[w * 8..w * 8 + 8].copy_from_slice(&s[(7 - w) * 8..(7 - w) * 8 + 8]);
    }
    out
}

/// A live table in layout `L` with distinct bytes in a few slots across all three chunks.
fn current_table() -> StateTable {
    let t = StateTable::new(SLOTS);
    for d in [0u32, 1, 63, 64, 1024, 2047, 2999] {
        let mut s = [0u8; 64];
        for (i, b) in s.iter_mut().enumerate() {
            *b = (d as u8).wrapping_mul(31).wrapping_add(i as u8);
        }
        t.write_slot(d, &s);
    }
    t
}

fn set_header(bytes: &mut [u8], f: impl FnOnce(&mut SavepointHeader)) {
    let mut h: SavepointHeader = bytemuck::pod_read_unaligned(&bytes[..128]);
    f(&mut h);
    h.header_crc32 = oracle_crc32(&bytemuck::bytes_of(&h)[..124]);
    bytes[..128].copy_from_slice(bytemuck::bytes_of(&h));
}

/// The savepoint file image of `current` written in layout `version` (its slots passed through
/// the inverse step), with valid leaves, root and CRC over those bytes.
fn old_layout_image(current: &StateTable, version: u16) -> Vec<u8> {
    let old = StateTable::new(SLOTS);
    for d in 0..SLOTS as u32 {
        old.write_slot(d, &reverse_words(&current.read_slot(d)));
    }
    let mut bytes = image(&old, 1, &header(1, 10, 0, 0));
    set_header(&mut bytes, |h| h.layout_version = version);
    bytes
}

fn slots_of(t: &StateTable) -> &[u8] {
    &t.as_bytes()[..(SLOTS * 64) as usize]
}

fn registry() -> Migrations {
    Migrations::new().step(L - 1, reverse_words)
}

/// A savepoint in layout `L - 1` restores through the registry's step: live state is the migrated
/// state, both files are fully dirty, and the following commits write layout-`L` files whose
/// recomputed roots match the migrated state (the same bytes as a layout-`L` image of it).
// @spec NC-CORE-STATE-042, NC-CORE-STATE-051
#[test]
fn old_layout_savepoint_restores_through_the_migration_step() {
    let dir = tmpdir("migrate-restore");
    let base = dir.join("sp");
    let want = current_table();
    let old = old_layout_image(&want, L - 1);
    assert!(validate_bytes(&old).is_err(), "the old-layout file is not a layout-L savepoint");
    std::fs::write(file_a(&base), &old).unwrap();

    let state = StateTable::new(SLOTS);
    let (mut store, restored) = Store::open_migrating(&base, &expect(SLOTS), &state, &registry()).unwrap();
    let restored = restored.unwrap();
    assert_eq!((restored.which, restored.header.layout_version, restored.header.epoch_id), (Which::A, L - 1, 1));
    assert_eq!(slots_of(&state), slots_of(&want), "live state holds the migrated slots");
    let all = (1u64 << 47) - 1;
    assert_eq!((store.da(), store.db()), (&[all][..], &[all][..]), "D_selected and D_other are both full");

    // Epoch 2 creates B.b, epoch 3 replaces B.a: both now hold layout L.
    for (e, file) in [(2u64, file_b(&base)), (3, file_a(&base))] {
        let h = header(e, e * 10, 0, 0);
        let stats = store.commit(&state, &h).unwrap();
        assert!(stats.created && stats.slot_pages_written == 47, "epoch {e} writes a whole new image: {stats:?}");
        let bytes = std::fs::read(&file).unwrap();
        let sh = validate_bytes(&bytes).unwrap();
        assert_eq!(sh.layout_version, L);
        assert_eq!(sh.state_root, merkle_root(slots_of(&want)), "epoch {e}: root over the migrated slots");
        assert_eq!(bytes, image(&want, 1, &h), "epoch {e}: the layout-L image of the migrated state");
    }
}

/// Without a registry an old-layout file is invalid, as is a file whose layout the registry
/// cannot reach, a version above the runtime's, and an old-layout file whose bytes as written
/// do not match its leaves.
// @spec NC-CORE-STATE-042
#[test]
fn migration_accepts_only_reachable_intact_old_layouts() {
    let want = current_table();
    let cases: Vec<(&str, Vec<u8>, Migrations)> = vec![
        ("no registry", old_layout_image(&want, L - 1), Migrations::new()),
        ("version above the runtime's", old_layout_image(&want, L + 1), registry()),
        ("no step for the version", old_layout_image(&want, L - 1), Migrations::new().step(L, reverse_words)),
        ("slot byte changed after hashing", {
            let mut b = old_layout_image(&want, L - 1);
            b[4096 + 70] ^= 1;
            b
        }, registry()),
    ];
    for (what, bytes, reg) in cases {
        let dir = tmpdir("migrate-reject");
        let base = dir.join("sp");
        std::fs::write(file_a(&base), &bytes).unwrap();
        let e = Store::open_migrating(&base, &expect(SLOTS), &StateTable::new(SLOTS), &reg).err().unwrap_or_else(|| panic!("{what}: accepted"));
        assert_eq!((e.code, e.exit_code), ("NC-E-SAVEPOINT-INVALID", 65), "{what}");
    }
    assert_eq!(validate_bytes(&old_layout_image(&want, L - 1)).err(), Some(Invalid::LayoutVersion));
}

/// A layout-`L` savepoint restores through a registry exactly as without one.
// @spec NC-CORE-STATE-042
#[test]
fn current_layout_restore_is_unchanged_by_a_registry() {
    let dir = tmpdir("migrate-current");
    let base = dir.join("sp");
    make_savepoints(&base, SLOTS, 2);
    let plain = StateTable::new(SLOTS);
    let (s1, r1) = Store::open(&base, &expect(SLOTS), &plain).unwrap();
    let migrating = StateTable::new(SLOTS);
    let (s2, r2) = Store::open_migrating(&base, &expect(SLOTS), &migrating, &registry()).unwrap();
    assert_eq!(slots_of(&plain), slots_of(&migrating));
    assert_eq!((r1.unwrap().which, s1.da(), s1.db()), (r2.unwrap().which, s2.da(), s2.db()));
}
