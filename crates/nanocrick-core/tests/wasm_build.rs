//! `nc-core` without its `fs` feature builds for `wasm32-unknown-unknown` and still provides the in-memory
//! subset (NC-CORE-STATE-050). A throwaway crate under `CARGO_TARGET_TMPDIR` depends on `nc-core` with
//! `default-features = false`, uses every part of that subset, and is checked for the wasm32 target with
//! this workspace's `Cargo.lock`, offline. Needs `rustup target add wasm32-unknown-unknown`.
use std::path::Path;
use std::process::Command;

const CONSUMER: &str = r#"
pub use nc_core::forms::{dlq_record, egress_record};
pub use nc_core::nc_abi::{SavepointHeader, StateSlot, WireRecord};
pub use nc_core::savepoint::{
    chunk_count, file_size, header_crc32, image, merkle_leaf, merkle_leaves, merkle_root, validate_bytes, CommitHeader,
    Invalid,
};
pub use nc_core::state::{page_count, DirtyBitmap, StateTable};
pub use nc_core::validate::{crc_ok, validate, ValidationCtx};

pub fn table(slot_count: u64, slots: &[u8]) -> StateTable {
    let mut t = StateTable::new(slot_count);
    t.load(slots);
    let _: &mut [StateSlot] = t.slots_mut();
    t.mark_all_dirty();
    t
}

pub fn dirty(slot_count: u64, domain_id: u32) -> DirtyBitmap {
    let mut d = DirtyBitmap::new(slot_count);
    d.mark(domain_id);
    d
}

pub fn round_trip(t: &StateTable, h: &CommitHeader) -> Result<SavepointHeader, Invalid> {
    validate_bytes(&image(t, 1, h))
}

pub fn route(rec: &WireRecord, ctx: &ValidationCtx) -> WireRecord {
    match validate(rec, ctx) {
        Ok(()) => egress_record(rec),
        Err(reason) => dlq_record(rec, 0xFF, reason),
    }
}

pub fn root(t: &StateTable) -> [u8; 32] {
    merkle_root(t.as_bytes())
}
"#;

// @spec NC-CORE-STATE-050
#[test]
fn nc_core_without_default_features_builds_for_wasm32_with_the_in_memory_subset() {
    let manifest_dir = Path::new(env!("CARGO_MANIFEST_DIR"));
    let root = Path::new(env!("CARGO_TARGET_TMPDIR")).join("nc-core-wasm32");
    let krate = root.join("consumer");
    std::fs::create_dir_all(krate.join("src")).unwrap();
    let manifest = format!(
        "[package]\nname = \"nc-core-wasm32-consumer\"\nversion = \"0.0.0\"\nedition = \"2021\"\npublish = false\n\n\
         [dependencies]\nnc-core = {{ package = \"nanocrick-core\", path = {:?}, default-features = false }}\n\n[workspace]\n",
        manifest_dir.display().to_string()
    );
    std::fs::write(krate.join("Cargo.toml"), manifest).unwrap();
    std::fs::write(krate.join("src/lib.rs"), CONSUMER).unwrap();
    std::fs::copy(manifest_dir.join("../../Cargo.lock"), krate.join("Cargo.lock")).unwrap();
    let o = Command::new(std::env::var("CARGO").unwrap_or_else(|_| "cargo".into()))
        .args(["check", "--offline", "--lib", "--target", "wasm32-unknown-unknown", "--manifest-path"])
        .arg(krate.join("Cargo.toml"))
        .env("CARGO_TARGET_DIR", root.join("target"))
        .output()
        .unwrap();
    assert!(
        o.status.success(),
        "wasm32 check of nc-core without default features (needs `rustup target add wasm32-unknown-unknown`):\n{}",
        String::from_utf8_lossy(&o.stderr)
    );
}
