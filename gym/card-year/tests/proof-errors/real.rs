// lane: proof-errors
//! The file size limit and `/dev/full`.

use super::{context, failed, made};
use nanocrick::savepoint::{FsStorage, OpenMode, Storage};
use nanocrick::{FileSink, NcError, Sink, WireRecord};
use nc_dst::scenario::HANG_LIMIT;
use nc_gym_card::proof::common::hex;
use nc_gym_card::proof::digest::digest;
use nc_gym_card::proof::errors::judge::{ADAPTER, LIMIT_FAILS, LIMIT_RECOVERS};
use nc_gym_card::proof::errors::real::{egress_limit, judge_limited, judge_unlimited, run_full_sink, run_full_storage, run_limit_case, LimitAt, LimitSeen, LIMIT_UNIT};
use nc_gym_card::proof::sim::tally::CaseResult;
use nc_gym_card::proof::Scale;
use std::io;
use std::path::Path;

// @spec NC-GYM-CARD-PROOF-1112
#[test]
fn the_limit_for_egress_lies_inside_one_push_a_record_or_more_from_either_end() {
    for pushes in [vec![0..128 * 9], vec![0..256, 256..128 * 40], vec![128 * 7..128 * 13], vec![128 * 3..128 * 5]] {
        let limit = egress_limit(&pushes).unwrap_or_else(|| panic!("no limit for {pushes:?}"));
        assert_eq!(limit % LIMIT_UNIT, 0);
        assert!(pushes.iter().any(|p| p.start + 128 <= limit && limit + 128 <= p.end), "{limit}: {pushes:?}");
    }
    // Room for a limit, but not for a record on both sides of it; and no push at all.
    for pushes in [vec![128 * 4..128 * 8], vec![128 * 5..128 * 8, 128 * 8..128 * 12], vec![]] {
        assert_eq!(egress_limit(&pushes), None, "{pushes:?}");
    }
}

fn limited() -> LimitSeen {
    LimitSeen { exit: Some(74), stdout: String::new(), stderr: "error: NC-E-IO (exit 74): run/egress.bin: File too large (os error 27)".into(), digest_file: None, egress_bytes: 5120 }
}

// @spec NC-GYM-CARD-PROOF-951, NC-GYM-CARD-PROOF-1112, NC-GYM-CARD-PROOF-1110
#[test]
fn a_command_that_reports_success_or_another_error_under_the_limit_or_ends_short_of_it_fails_by_name() {
    let judged = |at, seen: &LimitSeen| {
        let mut result = CaseResult::new("c", &[]);
        judge_limited(at, 5120, seen, &mut result);
        failed(&result)
    };
    let at_image = LimitSeen { stderr: limited().stderr.replace("egress.bin", "sp.a"), ..limited() };
    assert!(judged(LimitAt::Egress, &limited()).is_empty());
    assert!(judged(LimitAt::Image, &at_image).is_empty());
    let digest = format!("digest {}\n", hex(&[7; 32]));
    for seen in [
        LimitSeen { exit: Some(0), stdout: digest.clone(), digest_file: Some(digest.clone()), ..limited() },
        LimitSeen { exit: Some(0), ..limited() },
        LimitSeen { exit: None, ..limited() },
        LimitSeen { stderr: "error: NC-E-IO (exit 74): File too large".into(), ..limited() },
        LimitSeen { stderr: limited().stderr.replace("NC-E-IO", "NC-E-SINK-SHORT"), ..limited() },
        LimitSeen { stdout: digest.clone(), ..limited() },
        LimitSeen { digest_file: Some(digest), ..limited() },
        LimitSeen { egress_bytes: 5120 - 128, ..limited() },
        LimitSeen { egress_bytes: 5121, ..limited() },
    ] {
        assert_eq!(judged(LimitAt::Egress, &seen), [LIMIT_FAILS], "{seen:?}");
    }
    assert_eq!(judged(LimitAt::Image, &limited()), [LIMIT_FAILS], "the error names egress.bin and not an image");
}

// @spec NC-GYM-CARD-PROOF-952, NC-GYM-CARD-PROOF-1110
#[test]
fn a_command_without_the_limit_that_fails_or_prints_another_digest_fails_by_name() {
    let line = |byte| format!("digest {}\n", hex(&[byte; 32]));
    let good = LimitSeen { exit: Some(0), stdout: line(7), stderr: String::new(), digest_file: Some(line(7)), egress_bytes: 5120 };
    let judged = |seen: &LimitSeen| {
        let mut result = CaseResult::new("c", &[]);
        judge_unlimited(&[7; 32], seen, &mut result);
        failed(&result)
    };
    assert!(judged(&good).is_empty());
    let failing = [
        LimitSeen { exit: Some(1), ..good.clone() },
        LimitSeen { stdout: line(8), ..good.clone() },
        LimitSeen { stdout: String::new(), ..good.clone() },
        LimitSeen { digest_file: Some(line(8)), ..good.clone() },
        LimitSeen { digest_file: None, ..good },
    ];
    for seen in failing {
        assert_eq!(judged(&seen), [LIMIT_RECOVERS], "{seen:?}");
    }
}

// @spec NC-GYM-CARD-PROOF-951, NC-GYM-CARD-PROOF-952, NC-GYM-CARD-PROOF-1112
#[test]
fn card_year_run_fails_at_the_limit_at_an_image_and_in_egress_and_recovers_without_it() {
    let context = context("limit", Scale::Fast);
    let made = made();
    for (at, id) in [(LimitAt::Image, "hostile-short:limit:image"), (LimitAt::Egress, "hostile-short:limit:egress")] {
        let result = run_limit_case(&context, &made.stream, &made.reference, at, HANG_LIMIT);
        assert_eq!(result.id, id);
        assert!(result.passed(), "{:?}", result.failures());
        let checks: Vec<&str> = result.checks.iter().map(|c| c.name).collect();
        assert!(checks.contains(&LIMIT_FAILS) && checks.contains(&LIMIT_RECOVERS), "{checks:?}");
    }
    let mut reference = made.reference.clone();
    reference.baseline.outputs.dlq[0] ^= 1;
    let want = |r: &nc_gym_card::proof::errors::cases::Reference| digest(&r.baseline.outputs.egress, &r.baseline.outputs.dlq, &r.baseline.outputs.export);
    assert_ne!(want(&reference), want(&made.reference));
    let result = run_limit_case(&context, &made.stream, &reference, LimitAt::Image, HANG_LIMIT);
    assert_eq!(failed(&result), [LIMIT_RECOVERS], "{:?}", result.failures());
}

fn file_sink(path: &Path) -> Result<Box<dyn Sink>, NcError> {
    FileSink::open(path).map(|sink| Box::new(sink) as Box<dyn Sink>)
}

// @spec NC-GYM-CARD-PROOF-953
#[test]
fn the_file_adapters_pass_on_every_error_of_dev_full() {
    let results: Vec<CaseResult> = run_full_sink(&file_sink).into_iter().chain(run_full_storage(FsStorage)).collect();
    let ids: Vec<&str> = results.iter().map(|r| r.id.as_str()).collect();
    assert_eq!(ids, ["dev-full:file-sink:push", "dev-full:file-sink:sync", "dev-full:file-sink:truncate", "dev-full:fs-storage:write-at", "dev-full:fs-storage:sync-data", "dev-full:fs-storage:set-len"]);
    for result in &results {
        assert!(result.passed() && result.checks.iter().any(|c| c.name == ADAPTER), "{:?}", result.failures());
    }
}

/// Reports success, whatever it is asked.
struct Yes;

impl Sink for Yes {
    fn push(&mut self, _: &[WireRecord]) -> Result<(), NcError> {
        Ok(())
    }
    fn sync(&mut self) -> Result<u64, NcError> {
        Ok(0)
    }
    fn truncate(&mut self, _: u64) -> Result<(), NcError> {
        Ok(())
    }
    fn len_records(&self) -> Result<u64, NcError> {
        Ok(0)
    }
}

/// A storage that opens everything and answers each change with `Ok`, or with an error that is not that of a full disk.
struct Answers(bool);

impl Answers {
    fn answer(&self) -> io::Result<()> {
        if self.0 { Ok(()) } else { Err(io::Error::from(io::ErrorKind::PermissionDenied)) }
    }
}

impl Storage for Answers {
    type File = ();
    fn open(&mut self, _: &Path, _: OpenMode) -> io::Result<()> {
        Ok(())
    }
    fn exists(&mut self, _: &Path) -> io::Result<bool> {
        Ok(true)
    }
    fn len(&mut self, _: &mut ()) -> io::Result<u64> {
        Ok(0)
    }
    fn set_len(&mut self, _: &mut (), _: u64) -> io::Result<()> {
        self.answer()
    }
    fn write_at(&mut self, _: &mut (), _: u64, _: &[u8]) -> io::Result<()> {
        self.answer()
    }
    fn read_at(&mut self, _: &mut (), _: u64, _: &mut [u8]) -> io::Result<()> {
        Ok(())
    }
    fn sync_data(&mut self, _: &mut ()) -> io::Result<()> {
        self.answer()
    }
    fn rename(&mut self, _: &Path, _: &Path) -> io::Result<()> {
        Ok(())
    }
    fn sync_dir(&mut self, _: &Path) -> io::Result<()> {
        Ok(())
    }
    fn remove(&mut self, _: &Path) -> io::Result<()> {
        Ok(())
    }
}

// @spec NC-GYM-CARD-PROOF-953, NC-GYM-CARD-PROOF-1110
#[test]
fn adapters_that_report_success_that_cannot_open_the_device_or_that_give_another_error_fail_by_name() {
    let all_fail = |results: Vec<CaseResult>| results.len() == 3 && results.iter().all(|r| failed(r) == [ADAPTER]);
    assert!(all_fail(run_full_sink(&|_| Ok(Box::new(Yes)))));
    assert!(all_fail(run_full_sink(&|_| Err(NcError::new("NC-E-IO", "/dev/full: No space left on device (os error 28)")))));
    assert!(all_fail(run_full_storage(Answers(true))));
    // For want of space it must be only when something is written.
    let failing: Vec<bool> = run_full_storage(Answers(false)).iter().map(CaseResult::passed).collect();
    assert_eq!(failing, [false, true, true]);
}
