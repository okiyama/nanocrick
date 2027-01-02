//! H-7 (break hunt of 2027-01-01): the adapter creates `slab.bin`, `interner.bin` and the rejects
//! file and never syncs their directory. On a model of a power cut that loses every directory
//! entry not synced since it was made, a savepoint survives that names slab bytes of a file that
//! is gone, and every restart refuses with NC-E-INPUT-MISMATCH.
//!
//! Not part of the repository: copy to `crates/nanocrick-ingress/tests/hunt_slabdir.rs` of a clone
//! and run `cargo test -p nanocrick-ingress --test hunt_slabdir -- --nocapture`.
mod common;
use common::*;
use nc_ingress::storage::{FsStorage, OpenMode, Storage};
use nc_ingress::{IngressConfig, JsonlInput, JsonlSource, Mapping};
use std::collections::BTreeSet;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

/// `FsStorage`, with the names whose directory entry was made and not yet made durable.
#[derive(Clone, Default)]
struct Cut {
    pending: Arc<Mutex<BTreeSet<PathBuf>>>,
}

impl Cut {
    /// The power cut: every entry that is not durable is gone.
    fn cut(&self) -> Vec<PathBuf> {
        let lost: Vec<PathBuf> = std::mem::take(&mut *self.pending.lock().unwrap()).into_iter().collect();
        for p in &lost {
            let _ = std::fs::remove_file(p);
        }
        lost
    }
}

impl Storage for Cut {
    type File = <FsStorage as Storage>::File;
    fn open(&mut self, path: &Path, mode: OpenMode) -> std::io::Result<Self::File> {
        if matches!(mode, OpenMode::CreateTruncate) && !path.exists() {
            self.pending.lock().unwrap().insert(path.to_path_buf());
        }
        FsStorage.open(path, mode)
    }
    fn exists(&mut self, path: &Path) -> std::io::Result<bool> {
        FsStorage.exists(path)
    }
    fn len(&mut self, f: &mut Self::File) -> std::io::Result<u64> {
        FsStorage.len(f)
    }
    fn set_len(&mut self, f: &mut Self::File, len: u64) -> std::io::Result<()> {
        FsStorage.set_len(f, len)
    }
    fn write_at(&mut self, f: &mut Self::File, offset: u64, buf: &[u8]) -> std::io::Result<()> {
        FsStorage.write_at(f, offset, buf)
    }
    fn read_at(&mut self, f: &mut Self::File, offset: u64, buf: &mut [u8]) -> std::io::Result<()> {
        FsStorage.read_at(f, offset, buf)
    }
    fn sync_data(&mut self, f: &mut Self::File) -> std::io::Result<()> {
        FsStorage.sync_data(f)
    }
    fn rename(&mut self, from: &Path, to: &Path) -> std::io::Result<()> {
        let mut p = self.pending.lock().unwrap();
        p.remove(from);
        p.insert(to.to_path_buf());
        drop(p);
        FsStorage.rename(from, to)
    }
    fn sync_dir(&mut self, dir: &Path) -> std::io::Result<()> {
        self.pending.lock().unwrap().retain(|p| p.parent() != Some(dir));
        FsStorage.sync_dir(dir)
    }
    fn remove(&mut self, path: &Path) -> std::io::Result<()> {
        self.pending.lock().unwrap().remove(path);
        FsStorage.remove(path)
    }
}

const PM: &str = "layout: fraud_auth\nslot_count: 8\ncoat_check: true\nfields:\n  timestamp_ns: { from: t, timestamp: epoch_s }\n  domain_id: { from: a, intern: dense }\n  primary_value: { from: p }\n  secondary_value: { from: m, hash: xxh64 }\n";

fn input() -> Vec<u8> {
    let mut s = String::new();
    for i in 0..40u64 {
        if i % 7 == 3 {
            s.push_str("{\"broken\"\n");
        }
        let amount = if i % 11 == 5 { 900_000 } else { 100 + i };
        s.push_str(&format!("{{\"t\":{},\"a\":\"u{}\",\"p\":{amount},\"m\":\"shop{}\"}}\n", 1000 + i, i % 5, i % 3));
    }
    s.into_bytes()
}

/// The fraud chain over `input`: savepoint and sinks in `run`, sidecars in `side`.
fn run_pipeline(run: &Path, side: &Path, input: &Path, stop: Option<u64>, st: &Cut) -> Result<nc_core::pipeline::RunReport, nc_core::NcError> {
    use nc_core::pipeline::{FileSink, Pipeline};
    let cfg = IngressConfig {
        slab: Some(side.join("slab.bin")),
        interner: Some(side.join("interner.bin")),
        rejects: Some(side.join("rejects.jsonl")),
        barrier_every: Some(6),
        barrier_bytes: None,
    };
    let src = JsonlSource::open_with_storage(Mapping::from_yaml(PM).unwrap(), JsonlInput::File(input.to_path_buf()), cfg, st.clone())?;
    let mut b = Pipeline::builder()
        .source(src)
        .sink(FileSink::open_lazy(&run.join("egress.bin")).unwrap())
        .dlq(FileSink::open_lazy(&run.join("dlq.bin")).unwrap())
        .savepoint(run.join("sp"))
        .storage(st.clone())
        .operators(vec![nc_cli::fraud::spend(), nc_cli::fraud::velocity(), nc_cli::fraud::geo()])
        .profile(1)
        .layout(1)
        .slot_count(8);
    if let Some(e) = stop {
        b = b.stop_at_epoch(e);
    }
    b.build()?.run()
}

fn case(name: &str, same_dir: bool) -> (Vec<String>, Result<u64, String>) {
    let run = scratch(&format!("{name}-run"));
    let side = if same_dir { run.clone() } else { scratch(&format!("{name}-side")) };
    let input = write(&run, "in.jsonl", input());
    // The sinks are not under attack here (that is B-010): their entries are made durable first.
    std::fs::File::create(run.join("egress.bin")).unwrap();
    std::fs::File::create(run.join("dlq.bin")).unwrap();
    std::fs::File::open(&run).unwrap().sync_all().unwrap();
    let st = Cut::default();
    let first = run_pipeline(&run, &side, &input, Some(3), &st).unwrap();
    assert_eq!(first.last_epoch, 3, "three commits: two that create an image, one in place");
    let mut sp = run.join("sp").into_os_string();
    sp.push(".a");
    let h = nc_core::savepoint::verify(Path::new(&sp)).unwrap();
    assert!(h.epoch_id == 3 && h.slab_write_offset > 0, "the committed header names slab bytes");
    let lost: Vec<String> = st.cut().iter().map(|p| name_of(p)).collect();
    let again = run_pipeline(&run, &side, &input, None, &Cut::default());
    (lost, again.map(|r| r.last_epoch).map_err(|e| e.code.to_string()))
}

fn name_of(p: &Path) -> String {
    p.file_name().unwrap().to_string_lossy().into_owned()
}

#[test]
fn control_sidecars_beside_the_savepoint_survive_the_cut() {
    let (lost, again) = case("h7-same", true);
    println!("same directory: lost {lost:?}, restart {again:?}");
    assert!(lost.is_empty(), "{lost:?}");
    assert!(again.is_ok(), "{again:?}");
}

#[test]
fn sidecars_in_another_directory_are_lost_and_the_restart_refuses() {
    let (lost, again) = case("h7-other", false);
    println!("other directory: lost {lost:?}, restart {again:?}");
    // The break: were the entries durable, nothing would be lost and the restart would pass.
    assert!(lost.is_empty(), "entries never made durable: {lost:?}; restart: {again:?}");
}
