#![allow(dead_code)]
use nanocrick::StateTable;
use nc_petri::consts::Params;
use nc_petri::slots::{kind, CellSlot};
use nc_petri::zoo::{HeadlessReport, RunOpts, Zoo};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

static N: AtomicU64 = AtomicU64::new(0);

/// A fresh, empty scratch directory under the system temp directory.
pub fn scratch(name: &str) -> PathBuf {
    let d = std::env::temp_dir().join(format!("nc-petri-test-{name}-{}-{}", std::process::id(), N.fetch_add(1, Ordering::SeqCst)));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    d
}

/// Small-run parameters: a `w × h` grid, `checkpoint_every` 8.
pub fn params(w: u32, h: u32) -> Params {
    let mut p = Params::with(w, h, 20);
    p.seed = 7;
    p.checkpoint_every = 8;
    p
}

pub fn slot(t: &StateTable, i: u32) -> CellSlot {
    bytemuck::cast(t.read_slot(i))
}

pub fn put(t: &StateTable, i: u32, c: &CellSlot) {
    t.write_slot(i, bytemuck::cast_ref(c));
}

pub fn live(genome: [u8; 8], color: [u8; 3], energy: u32, rng: u32) -> CellSlot {
    CellSlot { kind: kind::LIVE, color, energy, rng_state: rng, genome, heading: 1, ..CellSlot::default() }
}

/// `savepoint export` of `dir/petri` into a scratch file; returns the file's bytes.
pub fn export(dir: &Path) -> Vec<u8> {
    let out = dir.join("export.bin");
    nanocrick::savepoint::export(&dir.join("petri"), &out).unwrap();
    let b = std::fs::read(&out).unwrap();
    std::fs::remove_file(&out).unwrap();
    b
}

/// The slot region of an exported savepoint image.
pub fn slot_region(image: &[u8], slot_count: u64) -> &[u8] {
    &image[4096..4096 + slot_count as usize * 64]
}

/// A fresh run directory with its manifest written.
pub fn fresh_zoo(name: &str, p: &Params) -> Zoo {
    let dir = scratch(name);
    let z = Zoo::new(&dir, *p);
    z.write_manifest().unwrap();
    z
}

/// A headless run of `z` built with `stop_at_epoch(k)`.
pub fn run_to_epoch(z: &Zoo, k: u64) -> HeadlessReport {
    z.run_headless(RunOpts { stop_at_epoch: Some(k), ..RunOpts::default() }).unwrap()
}

/// "The export at epoch `k`" of a fresh run of `p`.
pub fn export_at(p: &Params, k: u64) -> Vec<u8> {
    let z = fresh_zoo("epoch", p);
    run_to_epoch(&z, k);
    export(&z.dir)
}

/// The records of `dir/ingress.bin`.
pub fn log(dir: &Path) -> Vec<nanocrick::WireRecord> {
    bytemuck::pod_collect_to_vec(&std::fs::read(dir.join("ingress.bin")).unwrap())
}

pub fn args(s: &str) -> Vec<String> {
    s.split_whitespace().map(String::from).collect()
}
