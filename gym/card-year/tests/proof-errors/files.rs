// lane: proof-errors
//! The files that number calls, fail one and know what is durable.

use nanocrick::savepoint::{OpenMode, Storage};
use nanocrick::{Sink, WireRecord};
use nc_abi::bytemuck::{self, Zeroable};
use nc_gym_card::proof::errors::files::{After, Fault, Files, Injection, Kind, DIR, DLQ, EGRESS};
use std::io::ErrorKind;
use std::path::Path;

const IMAGE: &str = "/sim/sp.a";

fn record(n: u64) -> WireRecord {
    let mut r = WireRecord::zeroed();
    r.sequence_id = n;
    r
}

fn records(from: u64, count: u64) -> Vec<WireRecord> {
    (from..from + count).map(record).collect()
}

fn bytes(records: &[WireRecord]) -> Vec<u8> {
    bytemuck::cast_slice(records).to_vec()
}

fn at(call: u64, fault: Fault, after: After) -> Option<Injection> {
    Some(Injection { call, fault, after })
}

/// Files with a durable image of ones and two durable egress records, numbering from here on.
fn begun() -> Files {
    let files = Files::new();
    let mut storage = files.storage();
    let mut f = storage.open(Path::new(IMAGE), OpenMode::CreateTruncate).unwrap();
    storage.write_at(&mut f, 0, &[1; 64]).unwrap();
    storage.sync_data(&mut f).unwrap();
    let mut egress = files.egress();
    egress.push(&records(1, 2)).unwrap();
    egress.sync().unwrap();
    files.dlq().sync().unwrap();
    storage.sync_dir(Path::new(DIR)).unwrap();
    files.inject(None);
    files
}

// @spec NC-GYM-CARD-PROOF-1116
#[test]
fn every_kind_of_call_has_a_name_of_its_own_with_the_two_sinks_apart_and_open_by_its_mode() {
    let names: Vec<&str> = Kind::ALL.iter().map(|k| k.name()).collect();
    let expected = [
        "exists", "open-read", "open-rewrite", "open-create", "len", "set-len", "read-at", "write-at", "sync-data", "sync-dir", "start-writeback", "rename", "remove", "egress-push", "egress-sync", "egress-truncate", "egress-len", "dlq-push",
        "dlq-sync", "dlq-truncate", "dlq-len",
    ];
    assert_eq!(names, expected);
    assert_eq!(Kind::ALL.iter().filter(|k| k.is_storage()).count(), 13);
}

// @spec NC-GYM-CARD-PROOF-1116
#[test]
fn every_call_is_numbered_under_its_kind_and_a_push_of_no_record_is_none() {
    let files = begun();
    let (mut storage, mut egress, mut dlq) = (files.storage(), files.egress(), files.dlq());
    let (image, tmp) = (Path::new(IMAGE), Path::new("/sim/sp.b.tmp"));
    storage.exists(image).unwrap();
    let mut f = storage.open(image, OpenMode::Read).unwrap();
    storage.len(&mut f).unwrap();
    storage.read_at(&mut f, 0, &mut [0; 8]).unwrap();
    let mut f = storage.open(image, OpenMode::ReadWrite).unwrap();
    storage.write_at(&mut f, 16, &[2; 8]).unwrap();
    storage.start_writeback(&mut f).unwrap();
    storage.sync_data(&mut f).unwrap();
    let mut f = storage.open(tmp, OpenMode::CreateTruncate).unwrap();
    storage.set_len(&mut f, 8).unwrap();
    storage.rename(tmp, Path::new("/sim/sp.b")).unwrap();
    storage.sync_dir(Path::new(DIR)).unwrap();
    storage.remove(Path::new("/sim/sp.b")).unwrap();
    for sink in [&mut egress, &mut dlq] {
        sink.len_records().unwrap();
        sink.truncate(0).unwrap();
        sink.push(&[]).unwrap();
        sink.push(&records(5, 3)).unwrap();
        sink.sync().unwrap();
    }
    use Kind::*;
    let calls = files.calls();
    let kinds: Vec<Kind> = calls.iter().map(|c| c.kind).collect();
    let expected = [
        Exists, OpenRead, Len, ReadAt, OpenRewrite, WriteAt, StartWriteback, SyncData, OpenCreate, SetLen, Rename, SyncDir, Remove, EgressLen, EgressTruncate, EgressPush, EgressSync, DlqLen, DlqTruncate, DlqPush, DlqSync,
    ];
    assert_eq!(kinds, expected);
    assert_eq!((calls[5].offset, calls[5].len, calls[5].path.as_path()), (16, 8, image));
    assert_eq!((calls[10].path.as_path(), calls[15].offset, calls[15].len), (Path::new("/sim/sp.b"), 0, 384));
}

// @spec NC-GYM-CARD-PROOF-938
#[test]
fn each_kind_of_call_gets_the_errors_of_the_table() {
    use Fault::*;
    for kind in Kind::ALL {
        let expected: &[Fault] = match kind {
            Kind::Exists | Kind::OpenRead | Kind::OpenRewrite | Kind::Len | Kind::ReadAt | Kind::StartWriteback | Kind::EgressLen | Kind::DlqLen => &[Io],
            Kind::WriteAt | Kind::EgressPush | Kind::DlqPush => &[Full, Io, Late, Short],
            _ => &[Full, Io, Late],
        };
        assert_eq!(kind.faults(), expected, "{kind:?}");
    }
}

// @spec NC-GYM-CARD-PROOF-938
#[test]
fn an_error_leaves_nothing_half_or_everything_of_the_call_behind() {
    for (fault, kept, full) in [(Fault::Full, 0, true), (Fault::Io, 0, false), (Fault::Late, 7, false), (Fault::Short, 3, true)] {
        let files = begun();
        let mut storage = files.storage();
        let mut f = storage.open(Path::new(IMAGE), OpenMode::ReadWrite).unwrap();
        files.inject(at(0, fault, After::WorksAgain));
        let error = storage.write_at(&mut f, 60, &[9; 7]).unwrap_err();
        assert_eq!(error.kind() == ErrorKind::StorageFull, full, "{fault:?}: {error}");
        let mut expected = vec![1; 64];
        expected.resize(64.max(60 + kept), 0);
        expected[60..60 + kept].fill(9);
        if fault == Fault::Short {
            // The half that fits before the end of the file leaves its length as it was.
            assert_eq!(expected.len(), 64);
        }
        assert_eq!(files.read(Path::new(IMAGE)).unwrap(), expected, "{fault:?}");
    }
    // A push of three records: half of its bytes is a record and a half.
    let files = begun();
    files.inject(at(0, Fault::Short, After::WorksAgain));
    let error = files.egress().push(&records(3, 3)).unwrap_err();
    assert_eq!((error.code, error.exit_code), ("NC-E-IO", 74));
    let mut expected = bytes(&records(1, 2));
    expected.extend_from_slice(&bytes(&records(3, 3))[..192]);
    assert_eq!(files.read(Path::new(EGRESS)).unwrap(), expected);
}

// @spec NC-GYM-CARD-PROOF-938
#[test]
fn a_failed_change_of_a_name_or_a_length_happens_only_when_the_error_is_late() {
    let to = Path::new("/sim/sp.b");
    for fault in [Fault::Full, Fault::Io, Fault::Late] {
        let late = fault == Fault::Late;
        let files = begun();
        files.inject(at(0, fault, After::WorksAgain));
        files.storage().rename(Path::new(IMAGE), to).unwrap_err();
        assert_eq!((files.read(to).is_some(), files.read(Path::new(IMAGE)).is_none()), (late, late), "{fault:?}");
        let files = begun();
        files.inject(at(0, fault, After::WorksAgain));
        files.storage().remove(Path::new(IMAGE)).unwrap_err();
        assert_eq!(files.read(Path::new(IMAGE)).is_none(), late, "{fault:?}");
        let files = begun();
        files.inject(at(0, fault, After::WorksAgain));
        files.egress().truncate(1).unwrap_err();
        assert_eq!(files.read(Path::new(EGRESS)).unwrap().len(), if late { 128 } else { 256 }, "{fault:?}");
        let files = begun();
        files.inject(at(0, fault, After::WorksAgain));
        assert!(files.storage().open(Path::new(IMAGE), OpenMode::CreateTruncate).is_err());
        assert_eq!(files.read(Path::new(IMAGE)).unwrap().is_empty(), late, "{fault:?}");
    }
}

// @spec NC-GYM-CARD-PROOF-939
#[test]
fn storage_that_works_again_does_and_storage_that_keeps_failing_fails_every_change_with_a_text_of_its_own() {
    for (fault, full) in [(Fault::Short, true), (Fault::Io, false)] {
        let files = begun();
        files.inject(at(0, fault, After::KeepsFailing));
        let first = files.egress().push(&records(3, 2)).unwrap_err().to_string();
        let injected = files.returned().expect("the error was returned");
        assert!(first.contains(&injected), "{first}: {injected}");
        let left = (files.read(Path::new(EGRESS)), files.read(Path::new(IMAGE)));
        let mut storage = files.storage();
        // Reads work.
        assert!(storage.exists(Path::new(IMAGE)).unwrap());
        let mut f = storage.open(Path::new(IMAGE), OpenMode::ReadWrite).unwrap();
        storage.read_at(&mut f, 0, &mut [0; 8]).unwrap();
        assert_eq!(files.egress().len_records().unwrap(), if full { 3 } else { 2 });
        for error in [storage.write_at(&mut f, 0, &[7; 8]), storage.set_len(&mut f, 1), storage.sync_data(&mut f), storage.remove(Path::new(IMAGE)), storage.sync_dir(Path::new(DIR))] {
            let error = error.unwrap_err();
            assert_eq!(error.kind() == ErrorKind::StorageFull, full, "{error}");
            assert_ne!(error.to_string(), injected);
        }
        let texts = [files.egress().sync().unwrap_err().to_string(), files.dlq().push(&records(1, 1)).unwrap_err().to_string()];
        assert!(texts.iter().all(|t| !t.contains(&injected)) && texts[0] != texts[1], "{texts:?}");
        assert_eq!((files.read(Path::new(EGRESS)), files.read(Path::new(IMAGE))), left);
        assert_eq!(files.returned(), Some(injected));
    }
    let files = begun();
    files.inject(at(0, Fault::Io, After::WorksAgain));
    let mut egress = files.egress();
    egress.push(&records(3, 2)).unwrap_err();
    egress.push(&records(3, 2)).unwrap();
    assert_eq!(egress.sync().unwrap(), 4);
    assert_eq!(files.durable(Path::new(EGRESS)).unwrap(), bytes(&records(1, 4)));
}

// @spec NC-GYM-CARD-PROOF-940
#[test]
fn what_a_failed_sync_left_behind_is_lost_for_every_later_sync_of_this_process_and_the_next() {
    for fault in [Fault::Io, Fault::Full] {
        for next in [false, true] {
            let files = begun();
            let mut egress = files.egress();
            egress.push(&records(3, 1)).unwrap();
            files.inject(at(0, fault, After::WorksAgain));
            egress.sync().unwrap_err();
            let files = if next { files.next_process() } else { files };
            let mut egress = files.egress();
            // Success, and nothing written.
            assert_eq!(egress.sync().unwrap(), 3);
            assert_eq!(files.durable(Path::new(EGRESS)).unwrap(), bytes(&records(1, 2)));
            assert_eq!(files.read(Path::new(EGRESS)).unwrap(), bytes(&records(1, 3)));
            // What comes later is synced: the hole before it stays.
            egress.push(&records(4, 1)).unwrap();
            egress.sync().unwrap();
            let durable = files.durable(Path::new(EGRESS)).unwrap();
            assert_eq!(durable.len(), 512);
            assert_eq!((&durable[256..384], &durable[384..]), (&[0; 128][..], &bytes(&records(4, 1))[..]));
        }
    }
}

// @spec NC-GYM-CARD-PROOF-940
#[test]
fn a_sync_that_failed_late_made_its_file_durable_and_another_file_is_not_touched_by_a_failed_sync() {
    let files = begun();
    let (mut egress, mut dlq) = (files.egress(), files.dlq());
    egress.push(&records(3, 1)).unwrap();
    dlq.push(&records(7, 1)).unwrap();
    files.inject(at(0, Fault::Late, After::WorksAgain));
    egress.sync().unwrap_err();
    assert_eq!(files.durable(Path::new(EGRESS)).unwrap(), bytes(&records(1, 3)));
    assert_eq!(files.durable(Path::new(DLQ)).unwrap(), Vec::<u8>::new());
    dlq.sync().unwrap();
    assert_eq!(files.durable(Path::new(DLQ)).unwrap(), bytes(&records(7, 1)));
}

// @spec NC-GYM-CARD-PROOF-1111
#[test]
fn a_kill_keeps_what_the_process_saw_and_the_next_one_can_still_sync_it_while_a_power_cut_loses_it() {
    let files = begun();
    let mut egress = files.egress();
    files.kill_after(0);
    egress.push(&records(3, 1)).unwrap_err();
    egress.sync().unwrap_err();
    assert!(!files.storage().exists(Path::new(IMAGE)).is_ok());
    assert_eq!(files.after_power_cut().read(Path::new(EGRESS)).unwrap(), bytes(&records(1, 2)));
    let next = files.next_process();
    assert_eq!(next.read(Path::new(EGRESS)).unwrap(), bytes(&records(1, 3)));
    assert_eq!(next.durable(Path::new(EGRESS)).unwrap(), bytes(&records(1, 2)));
    next.egress().sync().unwrap();
    assert_eq!(next.after_power_cut().read(Path::new(EGRESS)).unwrap(), bytes(&records(1, 3)));
    // The next process is another machine's memory: what it does leaves the first files alone.
    assert_eq!(files.durable(Path::new(EGRESS)).unwrap(), bytes(&records(1, 2)));
}

// @spec NC-GYM-CARD-PROOF-954
#[test]
fn a_power_cut_loses_a_name_whose_directory_was_not_synced_or_whose_sync_failed() {
    let to = Path::new("/sim/sp.b");
    for failed in [false, true] {
        let files = begun();
        let mut storage = files.storage();
        storage.rename(Path::new(IMAGE), to).unwrap();
        if failed {
            files.inject(at(0, Fault::Io, After::WorksAgain));
            storage.sync_dir(Path::new(DIR)).unwrap_err();
            storage.sync_dir(Path::new(DIR)).unwrap();
        }
        let left = files.after_power_cut();
        assert_eq!((left.read(Path::new(IMAGE)), left.read(to)), (Some(vec![1; 64]), None), "sync_dir failed: {failed}");
    }
    let files = begun();
    files.storage().rename(Path::new(IMAGE), to).unwrap();
    files.storage().sync_dir(Path::new(DIR)).unwrap();
    assert_eq!(files.after_power_cut().read(to), Some(vec![1; 64]));
}
