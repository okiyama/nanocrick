//! `nanocrick` without its `fs` feature builds for `wasm32-unknown-unknown` and keeps the in-memory
//! subset of `nanocrick-core` (NC-CORE-STATE-050) under the facade's paths. A throwaway crate under
//! `CARGO_TARGET_TMPDIR` depends on `nanocrick` with `default-features = false`, uses that subset,
//! and is checked for the wasm32 target with this workspace's `Cargo.lock`, offline. Needs
//! `rustup target add wasm32-unknown-unknown`.
use std::path::Path;
use std::process::Command;

const CONSUMER: &str = r#"
pub use nanocrick::abi::{SavepointHeader, StateSlot, WireRecord};
pub use nanocrick::forms::{dlq_record, egress_record};
pub use nanocrick::savepoint::{
    chunk_count, file_size, header_crc32, image, merkle_leaf, merkle_leaves, merkle_root, validate_bytes, CommitHeader,
    Invalid,
};
pub use nanocrick::state::page_count;
pub use nanocrick::validate::{crc_ok, validate, ValidationCtx};
pub use nanocrick::{DirtyBitmap, NcError, OpCtx, StateTable};

pub fn table(slot_count: u64, slots: &[u8]) -> StateTable {
    let t = StateTable::new(slot_count);
    t.load(slots);
    t.mark_all_dirty();
    t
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

pub fn prelude_names(t: &StateTable) -> u64 {
    use nanocrick::prelude::*;
    let _: Option<(&WireRecord, &StateSlot, &OpCtx, NcError)> = None;
    t.slot_count()
}
"#;

/// `cargo check`s, for wasm32, a throwaway crate named `name` whose `src/lib.rs` is `lib_rs` and
/// which depends on this crate without default features; returns (success, stderr).
fn check_wasm32_consumer(name: &str, lib_rs: &str) -> (bool, String) {
    let manifest_dir = Path::new(env!("CARGO_MANIFEST_DIR"));
    let root = Path::new(env!("CARGO_TARGET_TMPDIR")).join("nanocrick-wasm32");
    let krate = root.join(name);
    std::fs::create_dir_all(krate.join("src")).unwrap();
    let manifest = format!(
        "[package]\nname = \"nanocrick-wasm32-{name}\"\nversion = \"0.0.0\"\nedition = \"2021\"\npublish = false\n\n\
         [dependencies]\nnanocrick = {{ path = {:?}, default-features = false }}\n\n[workspace]\n",
        manifest_dir.display().to_string()
    );
    std::fs::write(krate.join("Cargo.toml"), manifest).unwrap();
    std::fs::write(krate.join("src/lib.rs"), lib_rs).unwrap();
    std::fs::copy(manifest_dir.join("../../Cargo.lock"), krate.join("Cargo.lock")).unwrap();
    let o = Command::new(std::env::var("CARGO").unwrap_or_else(|_| "cargo".into()))
        .args(["check", "--offline", "--lib", "--target", "wasm32-unknown-unknown", "--manifest-path"])
        .arg(krate.join("Cargo.toml"))
        .env("CARGO_TARGET_DIR", root.join("target"))
        .output()
        .unwrap();
    (o.status.success(), String::from_utf8_lossy(&o.stderr).into_owned())
}

// @spec NC-CORE-RT-061
#[test]
fn nanocrick_without_default_features_builds_for_wasm32_with_the_in_memory_subset() {
    let (ok, stderr) = check_wasm32_consumer("consumer", CONSUMER);
    assert!(ok, "wasm32 check of nanocrick without default features (needs `rustup target add wasm32-unknown-unknown`):\n{stderr}");
}

// @spec NC-CORE-RT-061
#[test]
fn nanocrick_without_default_features_provides_none_of_the_fs_items() {
    // Each probe names one item that NC-CORE-STATE-050 restricts to the `fs` feature; every one must
    // fail to resolve, and nothing else may fail.
    let probes = [
        "pub use nanocrick::pipeline;",
        "pub use nanocrick::restore;",
        "pub use nanocrick::cadence;",
        "pub use nanocrick::Pipeline;",
        "pub use nanocrick::FileSource;",
        "pub use nanocrick::FileSink;",
        "pub use nanocrick::savepoint::Store;",
        "pub use nanocrick::savepoint::verify;",
        "pub use nanocrick::savepoint::inspect;",
        "pub use nanocrick::savepoint::export;",
        "pub use nanocrick::prelude::Operator;",
    ];
    for (i, probe) in probes.iter().enumerate() {
        let (ok, stderr) = check_wasm32_consumer(&format!("probe{i}"), probe);
        assert!(!ok, "`{probe}` resolved without the fs feature");
        assert!(stderr.contains("E0432") || stderr.contains("unresolved import"), "`{probe}` failed for another reason:\n{stderr}");
    }
}
