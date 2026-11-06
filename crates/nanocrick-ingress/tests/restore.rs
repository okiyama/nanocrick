//! Seek, restore_sidecar and the sidecars (`ingress-design.md` §7), barriers' sync (§3.1) and the
//! storage seam (§5).
mod common;
use common::*;
use nc_core::pipeline::Source;
use nc_ingress::{IngressConfig, JsonlInput, JsonlSource, Mapping};
use std::path::{Path, PathBuf};

const M: &str = "layout: 1\nslot_count: 8\ncoat_check: true\nfields:\n  domain_id: { from: a, intern: dense }\n  category_code: { from: c }\n";

/// Twelve units: interned accounts, a few rejects, blanks.
fn input() -> Vec<u8> {
    let mut s = String::new();
    for i in 0..12 {
        match i % 5 {
            3 => s.push_str("not json\n"),
            4 => s.push('\n'),
            _ => s.push_str(&format!("{{\"a\":\"acct-{}\",\"c\":{}}}\n", i % 6, i)),
        }
    }
    s.into_bytes()
}

fn cfg(dir: &Path) -> IngressConfig {
    IngressConfig {
        slab: Some(dir.join("slab.bin")),
        interner: Some(dir.join("interner.bin")),
        rejects: Some(dir.join("rejects.jsonl")),
        barrier_every: Some(2),
        barrier_bytes: None,
    }
}

fn open(dir: &Path, input: &Path) -> JsonlSource {
    JsonlSource::open(Mapping::from_yaml(M).unwrap(), JsonlInput::File(input.to_path_buf()), cfg(dir)).unwrap()
}

struct Full {
    recs: Vec<nc_abi::WireRecord>,
    slab: Vec<u8>,
    interner: Vec<u8>,
    rejects: Vec<u8>,
    input: PathBuf,
}

fn full() -> Full {
    let dir = scratch("full");
    let input = write(&dir, "in.jsonl", input());
    let mut src = open(&dir, &input);
    src.seek(0).unwrap();
    src.restore_sidecar(0).unwrap();
    let recs = drain(&mut src, 64);
    Full { recs, slab: read(&dir.join("slab.bin")), interner: read(&dir.join("interner.bin")), rejects: read(&dir.join("rejects.jsonl")), input }
}

fn files(dir: &Path) -> Vec<(String, Vec<u8>)> {
    let mut v: Vec<(String, Vec<u8>)> = std::fs::read_dir(dir).unwrap().map(|e| e.unwrap()).map(|e| (e.file_name().to_string_lossy().into_owned(), std::fs::read(e.path()).unwrap())).collect();
    v.sort();
    v
}

// @spec NC-INGRESS-RST-001
#[test]
fn seek_reproduces_the_uninterrupted_stream() {
    let f = full();
    let n = f.recs.len() as u64;
    assert!(f.recs.iter().any(|r| r.status_flag == nc_abi::status::CHECKPOINT));
    for k in 0..=n {
        let dir = scratch("seek");
        let mut src = open(&dir, &f.input);
        src.seek(k).unwrap();
        assert_eq!(bytes_of(&drain(&mut src, 3)), bytes_of(&f.recs[k as usize..]), "seek({k})");
        // Backwards and forwards again on the same adapter.
        let mut src = open(&dir, &f.input);
        let mut buf = vec![zeroed(); 5];
        src.pull(&mut buf).unwrap();
        src.seek(k).unwrap();
        assert_eq!(bytes_of(&drain(&mut src, 64)), bytes_of(&f.recs[k as usize..]), "pull then seek({k})");
    }
}

// @spec NC-INGRESS-RST-002
#[test]
fn seek_and_pull_before_restore_write_no_file() {
    let f = full();
    let dir = scratch("nowrite");
    let mut src = open(&dir, &f.input);
    src.seek(5).unwrap();
    drain(&mut src, 2);
    src.seek(1).unwrap();
    drain(&mut src, 7);
    assert!(files(&dir).is_empty(), "{:?}", files(&dir).iter().map(|x| x.0.clone()).collect::<Vec<_>>());
    // Existing sidecars are left as they are.
    write(&dir, "slab.bin", b"keep");
    write(&dir, "rejects.jsonl", b"keep too");
    let before = files(&dir);
    let mut src = open(&dir, &f.input);
    src.seek(3).unwrap();
    drain(&mut src, 64);
    assert_eq!(files(&dir), before);
}

// @spec NC-INGRESS-RST-003
#[test]
fn seek_past_the_end_is_an_input_mismatch() {
    let f = full();
    let n = f.recs.len() as u64;
    let dir = scratch("past");
    let mut src = open(&dir, &f.input);
    src.seek(n).unwrap();
    let mut buf = vec![zeroed(); 4];
    assert_eq!(src.pull(&mut buf).unwrap(), 0);
    let mut src = open(&dir, &f.input);
    let e = src.seek(n + 1).unwrap_err();
    assert_eq!((e.code, e.exit_code), ("NC-E-INPUT-MISMATCH", 65));
}

/// Sets up the sidecars of an uninterrupted run and an adapter at position `k`.
fn at(k: u64) -> (Full, PathBuf, JsonlSource) {
    let f = full();
    let dir = scratch("at");
    for (name, b) in [("slab.bin", &f.slab), ("interner.bin", &f.interner), ("rejects.jsonl", &f.rejects)] {
        write(&dir, name, b);
    }
    let mut src = open(&dir, &f.input);
    src.seek(k).unwrap();
    (f, dir, src)
}

/// `S_k` from the records' tickets.
fn s_k(f: &Full, k: usize) -> u64 {
    data(&f.recs[..k]).iter().map(|r| nc_ingress::CoatTicket::read(r).slab_len as u64).sum()
}

// @spec NC-INGRESS-RST-004
#[test]
fn a_wrong_committed_slab_offset_is_an_input_mismatch() {
    let k = 6;
    let (f, dir, mut src) = at(k);
    let s = s_k(&f, k as usize);
    assert!(s > 0);
    let before = files(&dir);
    for c in [s - 1, s + 1, 0] {
        let (_, _, mut src) = at(k);
        let e = src.restore_sidecar(c).unwrap_err();
        assert_eq!(e.code, "NC-E-INPUT-MISMATCH", "c = {c}");
    }
    assert_eq!(files(&dir), before);
    src.restore_sidecar(s).unwrap();
}

// @spec NC-INGRESS-RST-005
#[test]
fn short_sidecars_are_an_input_mismatch() {
    let k = 9;
    for (name, missing) in [("slab.bin", false), ("interner.bin", false), ("rejects.jsonl", false), ("slab.bin", true), ("interner.bin", true), ("rejects.jsonl", true)] {
        let (f, dir, mut src) = at(k);
        let p = dir.join(name);
        if missing {
            std::fs::remove_file(&p).unwrap();
        } else {
            let b = read(&p);
            // Cut each file to below its derived length: S_k, I_k and J_k are all > 0 at k = 9.
            let want = match name {
                "slab.bin" => s_k(&f, k as usize) as usize,
                _ => 1,
            };
            std::fs::write(&p, &b[..want - 1]).unwrap();
        }
        let e = src.restore_sidecar(s_k(&f, k as usize)).unwrap_err();
        assert_eq!(e.code, "NC-E-INPUT-MISMATCH", "{name} missing={missing}");
    }
    // At position 0 every derived length is 0: missing files are fine.
    let f = full();
    let dir = scratch("fresh");
    let mut src = open(&dir, &f.input);
    src.restore_sidecar(0).unwrap();
    // A slab with wrong bytes but the right length passes: content is checked at claim time.
    let (f, dir, mut src) = at(k);
    let mut b = read(&dir.join("slab.bin"));
    b[0] ^= 0xFF;
    std::fs::write(dir.join("slab.bin"), &b).unwrap();
    src.restore_sidecar(s_k(&f, k as usize)).unwrap();
}

fn open_rec(dir: &Path, input: &Path, rec: &Rec) -> JsonlSource<Rec> {
    JsonlSource::open_with_storage(Mapping::from_yaml(M).unwrap(), JsonlInput::File(input.to_path_buf()), cfg(dir), rec.clone()).unwrap()
}

// @spec NC-INGRESS-RST-006
#[test]
fn a_differing_interner_prefix_is_an_input_mismatch_and_nothing_past_it_is_read() {
    let k = 9u64;
    let f = full();
    let dir = scratch("intern");
    // Only the entries with first_seen < k are compared.
    let mut i_k = 0usize;
    let mut off = 0usize;
    while off < f.interner.len() {
        let first_seen = u64::from_le_bytes(f.interner[off + 4..off + 12].try_into().unwrap());
        let len = u32::from_le_bytes(f.interner[off + 12..off + 16].try_into().unwrap()) as usize;
        if first_seen < k {
            i_k = off + 20 + len;
        }
        off += 20 + len;
    }
    assert!(i_k > 0 && i_k < f.interner.len(), "the fixture assigns ids both before and after record {k}");
    for (name, b) in [("slab.bin", &f.slab), ("rejects.jsonl", &f.rejects)] {
        write(&dir, name, b);
    }
    let s = s_k(&f, k as usize);
    // A flipped byte past I_k is not read and passes.
    let mut tail = f.interner.clone();
    *tail.last_mut().unwrap() ^= 1;
    write(&dir, "interner.bin", &tail);
    let rec = Rec::default();
    let mut src = open_rec(&dir, &f.input, &rec);
    src.seek(k).unwrap();
    rec.take();
    src.restore_sidecar(s).unwrap();
    let reads: Vec<String> = rec.take().into_iter().filter(|l| l.starts_with("read_at interner")).collect();
    assert_eq!(reads, vec![format!("read_at interner.bin 0 {i_k}")]);
    // A flipped byte inside I_k fails.
    for at in [0, i_k / 2, i_k - 1] {
        let mut bad = f.interner.clone();
        bad[at] ^= 1;
        write(&dir, "interner.bin", &bad);
        let mut src = open(&dir, &f.input);
        src.seek(k).unwrap();
        assert_eq!(src.restore_sidecar(s).unwrap_err().code, "NC-E-INPUT-MISMATCH", "byte {at}");
    }
}

// @spec NC-INGRESS-RST-007
#[test]
fn restore_truncates_the_sidecars_and_the_run_continues_identically() {
    let f = full();
    let n = f.recs.len();
    for k in 0..=n {
        let dir = scratch("trunc");
        for (name, b) in [("slab.bin", &f.slab), ("interner.bin", &f.interner), ("rejects.jsonl", &f.rejects)] {
            let mut b = b.clone();
            b.extend_from_slice(b"garbage after the committed length");
            write(&dir, name, b);
        }
        let mut src = open(&dir, &f.input);
        src.seek(k as u64).unwrap();
        src.restore_sidecar(s_k(&f, k)).unwrap();
        assert_eq!(read(&dir.join("slab.bin")).len() as u64, s_k(&f, k), "k = {k}");
        let rest = drain(&mut src, 4);
        assert_eq!(bytes_of(&rest), bytes_of(&f.recs[k..]));
        if k < n {
            assert_eq!(read(&dir.join("slab.bin")), f.slab, "k = {k}");
            assert_eq!(read(&dir.join("interner.bin")), f.interner, "k = {k}");
            assert_eq!(read(&dir.join("rejects.jsonl")), f.rejects, "k = {k}");
        }
    }
    // Missing sidecars are created (empty at position 0).
    let dir = scratch("create");
    let mut src = open(&dir, &f.input);
    src.restore_sidecar(0).unwrap();
    assert_eq!(files(&dir).iter().map(|x| (x.0.as_str(), x.1.len())).collect::<Vec<_>>(), vec![("interner.bin", 0), ("rejects.jsonl", 0), ("slab.bin", 0)]);
}

// @spec NC-INGRESS-RST-005, NC-INGRESS-RST-007
#[test]
fn the_rejects_length_counts_only_units_before_the_last_data_record() {
    // Units: data, reject, data, CHECKPOINT (k = 3 after it), reject, reject, data.
    let m = "layout: 1\nfields:\n  category_code: { from: c }\n";
    let dir = scratch("jk");
    let input = write(&dir, "in.jsonl", b"{\"c\":1}\nx\n{\"c\":2}\ny\nz\n{\"c\":3}\n");
    let cfg = IngressConfig { rejects: Some(dir.join("rejects.jsonl")), barrier_every: Some(2), ..Default::default() };
    let mut src = JsonlSource::open(Mapping::from_yaml(m).unwrap(), JsonlInput::File(input.clone()), cfg.clone()).unwrap();
    src.restore_sidecar(0).unwrap();
    drain(&mut src, 64);
    let all = read(&dir.join("rejects.jsonl"));
    let first = b"{\"source_index\":1,\"reason\":\"invalid_json\",\"target\":null}\n";
    assert!(all.starts_with(first) && all.len() > first.len());
    let mut src = JsonlSource::open(Mapping::from_yaml(m).unwrap(), JsonlInput::File(input), cfg).unwrap();
    src.seek(3).unwrap();
    src.restore_sidecar(0).unwrap();
    assert_eq!(read(&dir.join("rejects.jsonl")), first);
    drain(&mut src, 64);
    assert_eq!(read(&dir.join("rejects.jsonl")), all);
}

// @spec NC-INGRESS-RST-008
#[test]
fn seek_after_restore_is_an_invariant_failure() {
    let f = full();
    let dir = scratch("seekafter");
    let mut src = open(&dir, &f.input);
    src.restore_sidecar(0).unwrap();
    for k in [0, 1, 5] {
        let e = src.seek(k).unwrap_err();
        assert_eq!((e.code, e.exit_code), ("NC-E-INVARIANT", 70), "seek({k})");
    }
}

// @spec NC-INGRESS-RST-009
#[test]
fn standard_input_supports_position_zero_only() {
    let m = Mapping::from_yaml("layout: 1\n").unwrap();
    let mut src = JsonlSource::open(m.clone(), JsonlInput::Stdin, IngressConfig::default()).unwrap();
    assert_eq!(src.seek(1).unwrap_err().code, "NC-E-INPUT-MISMATCH");
    src.seek(0).unwrap();
    src.restore_sidecar(0).unwrap();
    assert_eq!(src.seek(3).unwrap_err().code, "NC-E-INPUT-MISMATCH");
    assert_eq!(src.seek(0).unwrap_err().code, "NC-E-INVARIANT");
}

// @spec NC-INGRESS-RST-010
#[test]
fn a_second_restore_is_an_invariant_failure_and_changes_no_file() {
    let k = 6;
    let (f, dir, mut src) = at(k);
    let s = s_k(&f, k as usize);
    src.restore_sidecar(s).unwrap();
    let before = files(&dir);
    let e = src.restore_sidecar(s).unwrap_err();
    assert_eq!((e.code, e.exit_code), ("NC-E-INVARIANT", 70));
    let e = src.restore_sidecar(0).unwrap_err();
    assert_eq!(e.code, "NC-E-INVARIANT");
    assert_eq!(files(&dir), before);
    // ... and issues no storage operation.
    let rec = Rec::default();
    let mut src = open_rec(&dir, &f.input, &rec);
    src.restore_sidecar(0).unwrap_or(());
    rec.take();
    assert!(src.restore_sidecar(0).is_err());
    assert!(rec.take().is_empty());
}

// @spec NC-INGRESS-BAR-006
#[test]
fn every_sidecar_is_synced_before_a_checkpoint_is_returned() {
    let f = full();
    let dir = scratch("sync");
    let rec = Rec::default();
    let mut src = open_rec(&dir, &f.input, &rec);
    src.restore_sidecar(0).unwrap();
    rec.take();
    let mut buf = vec![zeroed(); 64];
    let mut checkpoints = 0;
    loop {
        let n = src.pull(&mut buf).unwrap();
        if n == 0 {
            break;
        }
        let log = rec.take();
        if buf[n - 1].status_flag == nc_abi::status::CHECKPOINT {
            checkpoints += 1;
            // The last operations before the pull returned are one sync per sidecar.
            let tail: Vec<&str> = log.iter().rev().take(3).map(String::as_str).collect();
            let mut tail = tail;
            tail.sort();
            assert_eq!(tail, vec!["sync_data interner.bin", "sync_data rejects.jsonl", "sync_data slab.bin"], "{log:?}");
        }
    }
    assert!(checkpoints >= 3);
}

// @spec NC-INGRESS-COAT-005
#[test]
fn slab_and_interner_operations_go_through_storage() {
    let f = full();
    let dir = scratch("seam");
    let rec = Rec::default();
    let mut src = open_rec(&dir, &f.input, &rec);
    src.restore_sidecar(0).unwrap();
    let recs = drain(&mut src, 64);
    assert_eq!(bytes_of(&recs), bytes_of(&f.recs));
    let log = rec.take();
    // Every byte of the slab and interner was written through the storage.
    let written = |file: &str| -> u64 { log.iter().filter_map(|l| l.strip_prefix(&format!("write_at {file} "))).map(|r| r.split(' ').nth(1).unwrap().parse::<u64>().unwrap()).sum() };
    assert_eq!(written("slab.bin"), f.slab.len() as u64);
    assert_eq!(written("interner.bin"), f.interner.len() as u64);
    assert!(log.iter().any(|l| l == "open slab.bin CreateTruncate"));
    assert!(log.iter().any(|l| l == "open interner.bin CreateTruncate"));
    assert_eq!(read(&dir.join("slab.bin")), f.slab);
    assert_eq!(read(&dir.join("interner.bin")), f.interner);
}

const PM: &str = "layout: fraud_auth\nslot_count: 8\ncoat_check: true\nfields:\n  timestamp_ns: { from: t, timestamp: epoch_s }\n  domain_id: { from: a, intern: dense }\n  primary_value: { from: p }\n  secondary_value: { from: m, hash: xxh64 }\n";

fn pipeline_input() -> Vec<u8> {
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

/// Runs the fraud chain over `input` in `dir`; `stop` stops at that epoch.
fn run_pipeline(dir: &Path, input: &Path, stop: Option<u64>) -> nc_core::pipeline::RunReport {
    use nc_core::pipeline::{FileSink, Pipeline};
    let m = Mapping::from_yaml(PM).unwrap();
    let cfg = IngressConfig {
        slab: Some(dir.join("slab.bin")),
        interner: Some(dir.join("interner.bin")),
        rejects: Some(dir.join("rejects.jsonl")),
        barrier_every: Some(6),
        barrier_bytes: None,
    };
    let src = JsonlSource::open(m, JsonlInput::File(input.to_path_buf()), cfg).unwrap();
    let mut b = Pipeline::builder()
        .source(src)
        .sink(FileSink::open_lazy(&dir.join("egress.bin")).unwrap())
        .dlq(FileSink::open_lazy(&dir.join("dlq.bin")).unwrap())
        .savepoint(dir.join("sp"))
        .operators(vec![nc_cli::fraud::spend(), nc_cli::fraud::velocity(), nc_cli::fraud::geo()])
        .profile(1)
        .layout(1)
        .slot_count(8);
    if let Some(e) = stop {
        b = b.stop_at_epoch(e);
    }
    b.build().unwrap().run().unwrap()
}

// @spec NC-INGRESS-RST-001, NC-INGRESS-RST-007, NC-INGRESS-BAR-007
#[test]
fn a_pipeline_restored_from_a_savepoint_ends_with_the_uninterrupted_files() {
    let whole = scratch("pipe-whole");
    let input = write(&whole, "in.jsonl", pipeline_input());
    let rep = run_pipeline(&whole, &input, None);
    assert!(rep.records_out > 0, "some records alert");
    let parted = scratch("pipe-parted");
    let first = run_pipeline(&parted, &input, Some(2));
    assert_eq!(first.last_epoch, 2);
    // The committed header names the slab bytes of the records up to its barrier.
    let mut sp = parted.join("sp").into_os_string();
    sp.push(".b");
    let h = nc_core::savepoint::verify(Path::new(&sp)).unwrap();
    assert_eq!(h.epoch_id, 2);
    assert!(h.slab_write_offset > 0 && h.slab_write_offset < read(&whole.join("slab.bin")).len() as u64);
    // Append bytes the committed state does not name, as a crash after the barrier would.
    for f in ["slab.bin", "interner.bin", "rejects.jsonl"] {
        let mut b = read(&parted.join(f));
        b.extend_from_slice(b"uncommitted");
        std::fs::write(parted.join(f), b).unwrap();
    }
    run_pipeline(&parted, &input, None);
    for f in ["egress.bin", "dlq.bin", "slab.bin", "interner.bin", "rejects.jsonl"] {
        assert_eq!(read(&parted.join(f)), read(&whole.join(f)), "{f}");
    }
}
