// lane: proof-measure
use super::bench::{command_line, run, Bench, Clocks, Sample, StreamFacts, Timed};
use super::gate::{parse_loadavg, Gate, Machine};
use super::native::{finished, printed_digest, stream_named, TimedLifeArgs};
use super::platform::{carried_revision, children_ticks, cpu_model, file_system, is_wsl2, memory_kb, revision, Platform};
use super::samples::*;
use super::seams::{clock_cost_ps, clock_step_ns, run_without_files, Clock, Pull, TimedSource};
use super::section::{render, revision_line, Report, Unit, TABLES};
use super::stats::{per_second, percentile, thousandths, Spread};
use super::{stream_of, today};
use crate::proof::args::{MeasureArgs, MeasuredWorld};
use crate::proof::fixtures::{fixture, make};
use crate::run::files::INGRESS;
use crate::proof::probe::{monotonic_adjusted_ns, monotonic_raw_ns, Timing};
use crate::proof::{CommandEnd, ProofError};
use crate::wire::{record, Leg, DAY_NS};
use crate::world::WorldParams;
use nanocrick::{NcError, Source, WireRecord};
use std::collections::{BTreeMap, BTreeSet};
use std::fs::{File, TryLockError};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex};

/// 2028-01-01.
const START: u32 = 21_184;

fn scratch(name: &str) -> PathBuf {
    // CARGO_TARGET_TMPDIR exists for integration tests only; this is the same place below the worktree.
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../target/tmp").join(format!("proof-measure-{name}"));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

/// A clock that advances by `step` at each reading.
fn counter(step: u64) -> Clock {
    let now = AtomicU64::new(0);
    Arc::new(move || now.fetch_add(step, Ordering::SeqCst) + step)
}

fn leg(sequence_id: u64) -> Leg {
    Leg { sequence_id, timestamp_ns: u64::from(START) * DAY_NS + sequence_id, amount: 100, account_slot: 1, approval_slot: 10 + sequence_id as u32, merchant: 1, mcc: 5411, issuer: 1 }
}

/// The egress record of an approved leg.
fn answered(sequence_id: u64) -> WireRecord {
    let mut r = leg(sequence_id).auth_decide();
    r.status_flag = 2;
    record::reseal(&mut r);
    r
}

fn midnight(day: u32) -> u64 {
    u64::from(day) * DAY_NS
}

// ---- integers ----

// @spec NC-GYM-CARD-PROOF-518
#[test]
fn a_percentile_is_the_sample_whose_rank_is_n_times_p_rounded_up() {
    let thousand: Vec<u64> = (1..=1_000).rev().collect();
    for (permille, want) in [(500, 500), (990, 990), (999, 999), (1_000, 1_000)] {
        assert_eq!(percentile(&thousand, permille).unwrap(), want, "{permille}");
    }
    // n·p is 5.5, 10.89 and 10.989: rank 6 and rank 11, never 5 or 10 and never a value between two samples.
    let eleven: Vec<u64> = (1..=11).map(|n| n * 10).collect();
    for (permille, want) in [(500, 60), (990, 110), (999, 110)] {
        assert_eq!(percentile(&eleven, permille).unwrap(), want, "{permille}");
    }
    // n·p is exactly 1: nothing is rounded up.
    assert_eq!(percentile(&[7, 3], 500).unwrap(), 3);
    assert_eq!(percentile(&[7], 1).unwrap(), 7);
    assert_eq!(percentile(&[5, 1, 5, 5], 500).unwrap(), 5);
}

// @spec NC-GYM-CARD-PROOF-518
#[test]
fn a_percentile_of_no_samples_is_an_error_and_not_a_number() {
    assert!(percentile(&[], 500).is_err());
}

// @spec NC-GYM-CARD-PROOF-385
#[test]
fn a_spread_is_the_median_the_minimum_and_the_maximum_and_needs_three_runs() {
    assert_eq!(Spread::of(&[30, 10, 20]).unwrap(), Spread { median: 20, min: 10, max: 30, runs: 3 });
    assert_eq!(Spread::of(&[9, 1, 1, 9, 2]).unwrap(), Spread { median: 2, min: 1, max: 9, runs: 5 });
    // Of an even number of runs the lower middle value is the median.
    assert_eq!(Spread::of(&[40, 10, 30, 20]).unwrap(), Spread { median: 20, min: 10, max: 40, runs: 4 });
    for few in [&[][..], &[1], &[1, 2]] {
        assert!(Spread::of(few).is_err(), "{few:?}");
    }
}

// @spec NC-GYM-CARD-PROOF-389
#[test]
fn a_rate_is_truncated_does_not_overflow_and_refuses_a_run_that_took_no_time() {
    assert_eq!(per_second(3, 2_000_000_000).unwrap(), 1);
    assert_eq!(per_second(1_000, 1_000_000).unwrap(), 1_000_000);
    // The product of count and 10^9 does not fit 64 bits.
    assert_eq!(per_second(100_000_000_000, 10_000_000_000).unwrap(), 10_000_000_000);
    assert!(per_second(1, 0).is_err());
}

// @spec NC-GYM-CARD-PROOF-385
#[test]
fn a_number_in_thousandths_is_printed_with_three_places() {
    for (value, want) in [(0, "0.000"), (7, "0.007"), (1_050, "1.050"), (1_234_567, "1234.567")] {
        assert_eq!(thousandths(value), want);
    }
}

// ---- from instants to durations ----

fn pull(at: u64, records: u64, called_ns: u64, returned_ns: u64) -> Pull {
    Pull { at, records, called_ns, returned_ns }
}

// @spec NC-GYM-CARD-PROOF-390
#[test]
fn a_decision_lasts_from_the_return_of_the_pull_of_its_auth_decide_leg_to_the_call_of_the_next_pull() {
    let ingress = [leg(1).auth_decide(), leg(1).auth_record(), record::tick(1, midnight(START)), leg(2).auth_decide(), record::end_of_stream(0)];
    let pulls = [pull(0, 1, 5, 10), pull(1, 1, 17, 20), pull(2, 1, 1_020, 1_030), pull(3, 1, 9_000, 9_100), pull(4, 1, 9_111, 9_500)];
    // 17 - 10 and 9111 - 9100; the two other gaps, 1000 and 7970, belong to no decision.
    assert_eq!(decision_latencies(&pulls, &ingress).unwrap(), [7, 11]);
}

// @spec NC-GYM-CARD-PROOF-390
#[test]
fn decisions_are_not_taken_from_pulls_of_several_records_nor_from_a_leg_no_pull_follows() {
    let ingress = [leg(1).auth_decide(), leg(1).auth_record()];
    assert!(decision_latencies(&[pull(0, 2, 5, 10), pull(2, 0, 17, 20)], &ingress).is_err());
    assert!(decision_latencies(&[pull(0, 1, 5, 10)], &ingress).is_err());
    assert!(decision_latencies(&[pull(1, 1, 5, 10), pull(2, 0, 17, 20)], &ingress).is_err(), "the leg was never pulled");
}

// @spec NC-GYM-CARD-PROOF-391
#[test]
fn an_answer_lasts_from_the_pull_that_delivered_the_approved_leg_to_the_push_that_wrote_it() {
    // Requests 1, 3 and 4 are approved, request 2 is declined.
    let ingress: Vec<WireRecord> = (1..=4).flat_map(|n| [leg(n).auth_decide(), leg(n).auth_record()]).collect();
    let egress = [answered(1), answered(3), answered(4)];
    let timings = [
        Timing::Pulled { at: 0, records: 5, ns: 100 },
        Timing::Pushed { records: 1, ns: 140 },
        Timing::CommitOpened { ns: 150 },
        Timing::CommitClosed { ns: 160 },
        Timing::Pushed { records: 2, ns: 190 },
        Timing::Pulled { at: 5, records: 3, ns: 200 },
        Timing::Pushed { records: 3, ns: 1_000 },
    ];
    assert_eq!(answer_latencies(&timings, &ingress, &egress).unwrap(), [40, 90, 800]);
    // One push may write several answers, and a push may write none.
    let timings = [
        Timing::Pulled { at: 0, records: 8, ns: 100 },
        Timing::Pushed { records: 0, ns: 110 },
        Timing::Pushed { records: 2, ns: 130 },
        Timing::Pushed { records: 3, ns: 170 },
    ];
    assert_eq!(answer_latencies(&timings, &ingress, &egress).unwrap(), [30, 30, 70]);
}

// @spec NC-GYM-CARD-PROOF-391
#[test]
fn an_answer_without_its_leg_its_pull_or_its_push_is_an_error_and_is_not_left_out() {
    let ingress = [leg(1).auth_decide(), leg(1).auth_record()];
    let pulled = Timing::Pulled { at: 0, records: 2, ns: 100 };
    let pushed = Timing::Pushed { records: 1, ns: 140 };
    assert_eq!(answer_latencies(&[pulled, pushed], &ingress, &[answered(1)]).unwrap(), [40]);
    assert!(answer_latencies(&[pulled, pushed], &ingress, &[answered(9)]).is_err(), "no leg");
    assert!(answer_latencies(&[pushed], &ingress, &[answered(1)]).is_err(), "no pull");
    assert!(answer_latencies(&[pulled], &ingress, &[answered(1)]).is_err(), "no push");
}

// @spec NC-GYM-CARD-PROOF-393
#[test]
fn a_commit_pause_lasts_from_the_egress_sync_that_opens_the_commit_to_its_close() {
    let timings = [
        Timing::CommitOpened { ns: 100 },
        Timing::CommitClosed { ns: 175 },
        Timing::Pushed { records: 1, ns: 180 },
        Timing::CommitOpened { ns: 200 },
        Timing::Settled { timestamp_ns: 1, took_ns: 9 },
        Timing::CommitClosed { ns: 230 },
    ];
    assert_eq!(commit_pauses(&timings).unwrap(), [75, 30]);
    assert!(commit_pauses(&timings[..4]).is_err(), "the second commit never closes");
    assert!(commit_pauses(&timings[1..]).is_err(), "a close without its opening");
}

// @spec NC-GYM-CARD-PROOF-394
#[test]
fn settlement_calls_that_cut_statements_are_told_from_those_that_do_not() {
    // The cycle days are the 20th and the 3rd, which the step at the start of the 4th closes.
    let ingress = [record::account_open(1, midnight(START) - 1, 1, 100_000, 20), record::account_open(2, midnight(START) - 1, 2, 100_000, 3)];
    let settled = |timestamp_ns, took_ns| Timing::Settled { timestamp_ns, took_ns };
    let hour = DAY_NS / 24;
    let timings = [
        settled(midnight(START), 1),
        settled(midnight(START + 2), 2),
        Timing::CommitOpened { ns: 5 },
        settled(midnight(START + 2) + hour, 3),
        settled(midnight(START + 3), 4),
        settled(midnight(START + 3) + hour, 5),
        settled(midnight(START + 4), 6),
    ];
    assert_eq!(settlement_pauses(&timings, &ingress, START), SettlementPauses { cutting: vec![4], other: vec![1, 2, 3, 5, 6] });
    // A step after missing TICKs closes several days, the cycle day among them, and need not stand at midnight.
    let timings = [settled(midnight(START), 1), settled(midnight(START + 5) + hour, 2), settled(midnight(START + 6), 3)];
    assert_eq!(settlement_pauses(&timings, &ingress, START), SettlementPauses { cutting: vec![2], other: vec![1, 3] });
}

// @spec NC-GYM-CARD-PROOF-395
#[test]
fn the_kill_of_the_recovery_measurement_is_at_the_checkpoint_that_ends_the_middle_interval() {
    let stream = |epochs: u64| {
        let mut records = Vec::new();
        for g in 1..=epochs {
            records.extend([leg(g).auth_decide(), record::tick(g, midnight(START)), record::checkpoint(g, midnight(START))]);
        }
        records.push(record::end_of_stream(0));
        records
    };
    // Of an even number of epochs the lower of the two in the middle is taken.
    for (epochs, plan) in [(9, "source:5:14:-"), (32, "source:16:47:-"), (1, "source:1:2:-")] {
        let kill = recovery_kill(&stream(epochs)).unwrap();
        assert_eq!(kill.to_string(), format!("{plan}@3/b4096/r1024/v0+0,0,0x0000000000000000"));
    }
    assert!(recovery_kill(&[record::end_of_stream(0)]).is_err());
}

// @spec NC-GYM-CARD-PROOF-395
#[test]
fn recovery_ends_twice_at_the_first_pull_and_at_the_pull_that_starts_at_the_record_of_the_kill() {
    let pulls = [pull(12, 2, 500, 510), pull(14, 1, 700, 710), pull(15, 3, 800, 810)];
    let recovery = Recovery::of(&pulls, 14).unwrap();
    assert_eq!(recovery, Recovery { first_pull_ns: 500, kill_pull_ns: 700 });
    assert!(Recovery::of(&pulls, 13).is_err(), "a pull that only passes over the record is none that starts at it");
    assert!(Recovery::of(&[pull(0, 14, 1, 2), pull(14, 1, 3, 4)], 14).is_err(), "a run from record 0 recovered nothing");
    assert!(Recovery::of(&[], 14).is_err());
    let values = recovery_values(100, &recovery).unwrap();
    assert_eq!(values, BTreeMap::from([("recovery_first", 400), ("recovery_kill", 600)]));
    assert!(recovery_values(501, &recovery).is_err(), "a pull before the process was started");
}

// ---- the numbers of one run ----

// @spec NC-GYM-CARD-PROOF-389, NC-GYM-CARD-PROOF-396
#[test]
fn a_whole_run_gives_two_rates_and_its_cpu_time_per_thousand_authorizations() {
    // 5,000 authorizations and 20,000 records in 2 s; 150 ticks are 1.5 s of user time, 25 are 0.25 s of system time.
    let values = whole_values(5_000, 20_000, 2_000_000_000, 150, 25).unwrap();
    let want = [("authorizations", 2_500), ("records", 10_000), ("wall", 2_000_000_000), ("cpu_user", 300_000), ("cpu_system", 50_000)];
    assert_eq!(values, BTreeMap::from(want));
    // 1,500,000 / 23 and 250,000 / 23, truncated once at the end.
    let values = whole_values(23_000, 20_000, 2_000_000_000, 150, 25).unwrap();
    assert_eq!((values["cpu_user"], values["cpu_system"]), (65_217, 10_869));
    assert!(whole_values(0, 20_000, 2_000_000_000, 150, 25).is_err());
}

// @spec NC-GYM-CARD-PROOF-390, NC-GYM-CARD-PROOF-392, NC-GYM-CARD-PROOF-519
#[test]
fn a_run_contributes_its_own_percentiles_and_maximum_and_the_cost_of_its_clock() {
    let samples: Vec<u64> = (1..=2_000).collect();
    let want = [("decision_p50", 1_000), ("decision_p99", 1_980), ("decision_p999", 1_998), ("decision_max", 2_000), ("decision_n", 2_000), ("clock", 25_000)];
    assert_eq!(decision_values(&samples, 25_000).unwrap(), BTreeMap::from(want));
    assert!(decision_values(&[], 25_000).is_err());
}

// @spec NC-GYM-CARD-PROOF-391, NC-GYM-CARD-PROOF-519
#[test]
fn answers_are_kept_apart_by_batch_size() {
    let samples: Vec<u64> = (1..=2_000).collect();
    let one = [("answer_one_p50", 1_000), ("answer_one_p99", 1_980), ("answer_one_p999", 1_998), ("answer_one_max", 2_000), ("answer_one_n", 2_000)];
    let default = [("answer_default_p50", 1_000), ("answer_default_p99", 1_980), ("answer_default_p999", 1_998), ("answer_default_max", 2_000), ("answer_default_n", 2_000)];
    assert_eq!(answer_values(&samples, true).unwrap(), BTreeMap::from(one));
    assert_eq!(answer_values(&samples, false).unwrap(), BTreeMap::from(default));
    assert!(answer_values(&[], true).is_err());
}

// @spec NC-GYM-CARD-PROOF-393, NC-GYM-CARD-PROOF-394
#[test]
fn pauses_are_reported_for_commits_for_calls_that_cut_statements_and_for_the_others() {
    let settlement = SettlementPauses { cutting: vec![90, 70, 80], other: vec![5, 6, 7, 8] };
    let want = [
        ("commit_p50", 20),
        ("commit_max", 30),
        ("commit_n", 3),
        ("settle_other_p50", 6),
        ("settle_other_max", 8),
        ("settle_other_n", 4),
        ("settle_cutting_p50", 80),
        ("settle_cutting_max", 90),
        ("settle_cutting_n", 3),
    ];
    assert_eq!(pause_values(&[10, 30, 20], &settlement).unwrap(), BTreeMap::from(want));
    assert!(pause_values(&[], &settlement).is_err());
    assert!(pause_values(&[1], &SettlementPauses { cutting: vec![], other: vec![1] }).is_err());
    assert!(pause_values(&[1], &SettlementPauses { cutting: vec![1], other: vec![] }).is_err());
}

// ---- the seams ----

/// Delivers `left` records in all; its sidecar calls leave traces.
struct Toy {
    left: usize,
    sidecar: Arc<AtomicU64>,
}

impl Source for Toy {
    fn pull(&mut self, buf: &mut [WireRecord]) -> Result<usize, NcError> {
        let n = buf.len().min(self.left);
        self.left -= n;
        Ok(n)
    }
    fn seek(&mut self, record_index: u64) -> Result<(), NcError> {
        self.left = 20 - record_index as usize;
        Ok(())
    }
    fn len_records(&self) -> Option<u64> {
        Some(20)
    }
    fn sidecar_offset(&self) -> u64 {
        77
    }
    fn restore_sidecar(&mut self, committed: u64) -> Result<(), NcError> {
        self.sidecar.store(committed, Ordering::SeqCst);
        Ok(())
    }
}

// @spec NC-GYM-CARD-PROOF-395
#[test]
fn the_timed_source_notes_each_pull_and_makes_one_start_at_the_record_of_the_kill() {
    let log = Arc::new(Mutex::new(Vec::new()));
    let sidecar = Arc::new(AtomicU64::new(0));
    let toy = Toy { left: 20, sidecar: sidecar.clone() };
    let mut source = TimedSource { inner: toy, split_at: Some(13), at: 0, clock: counter(10), log: log.clone() };
    let mut buf = [record::end_of_stream(0); 8];
    source.seek(3).unwrap();
    let delivered: Vec<usize> = (0..4).map(|_| source.pull(&mut buf).unwrap()).collect();
    // 3 to 11, a short pull to 13, then 13 to 20 and the end of the input.
    assert_eq!(delivered, [8, 2, 7, 0]);
    let want = [pull(3, 8, 10, 20), pull(11, 2, 30, 40), pull(13, 7, 50, 60), pull(20, 0, 70, 80)];
    assert_eq!(*log.lock().unwrap(), want);
    source.restore_sidecar(5).unwrap();
    assert_eq!((source.len_records(), source.sidecar_offset(), sidecar.load(Ordering::SeqCst)), (Some(20), 77, 5));
}

// @spec NC-GYM-CARD-PROOF-390
#[test]
fn the_run_without_files_pulls_one_record_at_a_time_and_answers_as_the_generator_expects() {
    let dir = scratch("without-files");
    let manifest = make(&fixture("short").unwrap(), &dir).unwrap();
    let bytes = std::fs::read(dir.join(INGRESS)).unwrap();
    let records: Arc<[WireRecord]> = bytes.chunks_exact(128).map(|r| record::from_bytes(r.try_into().unwrap())).collect();
    let files = |dir: &Path| std::fs::read_dir(dir).unwrap().map(|e| e.unwrap().file_name()).collect::<BTreeSet<_>>();
    let before = files(&dir);
    let run = run_without_files(&manifest, records.clone(), counter(1)).unwrap();
    assert_eq!(files(&dir), before);
    let expected = &manifest.world;
    assert_eq!((run.egress.len() as u64, run.dlq.len()), (128 * expected.requests_expected_approved, 0));
    assert!(!run.image.is_empty());
    let legs = run.pulls.iter().take(records.len());
    assert!(legs.clone().enumerate().all(|(i, p)| (p.at, p.records) == (i as u64, 1)));
    assert_eq!(legs.count(), records.len());
    let decisions = decision_latencies(&run.pulls, &records).unwrap();
    assert_eq!(decisions.len() as u64, expected.requests);
}

// @spec NC-GYM-CARD-PROOF-392
#[test]
fn the_cost_of_the_clock_is_the_time_of_many_readings_over_their_number() {
    assert_eq!(clock_cost_ps(&counter(25)), 25_000);
    // Readings of 20 ns and 31 ns in turn cost 25.5 ns; one gap alone would give either.
    let now = AtomicU64::new(0);
    let uneven: Clock = Arc::new(move || {
        let n = now.fetch_add(1, Ordering::SeqCst);
        n / 2 * 51 + n % 2 * 20
    });
    let cost = clock_cost_ps(&uneven);
    assert!((25_400..=25_600).contains(&cost), "{cost}");
}

// @spec NC-GYM-CARD-PROOF-670
#[test]
fn the_step_of_the_clock_is_the_smallest_difference_between_two_readings_in_a_row_that_is_not_zero() {
    assert_eq!(clock_step_ns(&counter(25)).unwrap(), 25);
    // Most readings see no step; the steps seen are 300, 100 and 700.
    let now = AtomicU64::new(0);
    let coarse: Clock = Arc::new(move || {
        let n = now.fetch_add(1, Ordering::SeqCst);
        n / 15 * 1_100 + [0, 300, 400][(n % 15 / 5) as usize]
    });
    assert_eq!(clock_step_ns(&coarse).unwrap(), 100);
    assert!(clock_step_ns(&counter(0)).is_err(), "a clock that stands still has no step");
}

// @spec NC-GYM-CARD-PROOF-388
#[test]
fn durations_come_from_the_raw_clock_of_the_probe_and_the_calendar_clock_is_read_in_today_alone() {
    let source = |file: &str| std::fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join("src/proof").join(file)).unwrap();
    // The names are put together so that the source scan does not find them here.
    let (system, monotonic) = (concat!("System", "Time"), concat!("Inst", "ant"));
    let code = |text: String| text.lines().filter(|l| !l.trim_start().starts_with("//")).collect::<Vec<_>>().join("\n");
    let main = code(source("measure.rs"));
    let (before, today) = main.split_once("pub fn today()").unwrap();
    assert!(!before.contains(system) && !main.contains(monotonic));
    assert!(today.contains(system), "today reads no calendar clock");
    let native = code(source("measure/native.rs"));
    assert!(native.contains("monotonic_raw_ns()"), "the real runs read no clock of the probe");
}

// @spec NC-GYM-CARD-PROOF-755
#[test]
fn the_seconds_on_both_clocks_and_their_ratio_stand_below_the_clock_for_the_whole_measurement() {
    let line = |text: &str| {
        let lines: Vec<&str> = text.lines().collect();
        let at = lines.iter().position(|l| l.starts_with("- **Clocks compared**")).unwrap_or_else(|| panic!("no such line:\n{text}"));
        assert!(lines[at - 1].starts_with("- **Clock**"), "{text}");
        lines[at].to_owned()
    };
    let shown = line(&render(&report()));
    for words in ["274.000 s passed on `CLOCK_MONOTONIC_RAW`", "301.345 s on `CLOCK_MONOTONIC`", "ratio 1.0998", "durations and rates of this section are by the raw clock"] {
        assert!(shown.contains(words), "{words:?}: {shown}");
    }
    // A statement and no check: any ratio is written, rounded to the nearest, also one below 1.
    for (adjusted_ns, ratio) in [(137_000_000_000, "ratio 0.5000"), (273_990_000_000, "ratio 1.0000"), (2_740_000_000_000, "ratio 10.0000")] {
        let mut other = report();
        other.passed.adjusted_ns = adjusted_ns;
        assert!(line(&render(&other)).contains(ratio), "{ratio}: {}", line(&render(&other)));
    }
    // Over the untimed run and all fifteen timed ones, between two readings.
    let dir = scratch("run-clocks");
    let mut bench = Scripted::new(&dir, &[10]);
    bench.run(&args(&dir)).unwrap();
    let shown = line(bench.written.as_ref().unwrap());
    assert!(shown.contains("160.000 s passed") && shown.contains("176.000 s on") && shown.contains("ratio 1.1000"), "{shown}");
    assert_eq!(bench.clocks_read, 2);
}

// @spec NC-GYM-CARD-PROOF-755
#[test]
fn the_two_clocks_are_two_and_neither_goes_back() {
    let read = || (monotonic_raw_ns(), monotonic_adjusted_ns());
    let (first, mut last) = (read(), read());
    for _ in 0..10_000 {
        let now = read();
        assert!(now.0 >= last.0 && now.1 >= last.1, "{now:?} after {last:?}");
        last = now;
    }
    assert!(last.0 > first.0 && last.1 > first.1);
}

// @spec NC-GYM-CARD-PROOF-388
#[test]
fn the_raw_clock_never_runs_backwards_and_moves() {
    let readings: Vec<u64> = (0..100_000).map(|_| crate::proof::probe::monotonic_raw_ns()).collect();
    assert!(readings.windows(2).all(|w| w[0] <= w[1]));
    assert!(readings[0] > 0 && readings[0] < readings[99_999]);
}

// ---- the machine ----

// @spec NC-GYM-CARD-PROOF-386
#[test]
fn the_one_minute_load_is_read_in_hundredths() {
    assert_eq!(parse_loadavg("2.97 2.23 1.79 1/365 121766\n"), Some(297));
    assert_eq!(parse_loadavg("0.07 0.00 0.00 1/1 1\n"), Some(7));
    assert_eq!(parse_loadavg("16.00 1.00 1.00 1/1 1\n"), Some(1_600));
    for broken in ["", "x", "1", "1.2.3 0", "-1.00 0"] {
        assert_eq!(parse_loadavg(broken), None, "{broken:?}");
    }
}

// @spec NC-GYM-CARD-PROOF-396
#[test]
fn the_cpu_time_of_the_children_is_read_from_the_fields_after_the_program_name() {
    // Fields 14 to 17 are utime, stime, cutime and cstime; the name may hold spaces and parentheses.
    let stat = "42 (a) b (c) S 1 42 42 0 -1 4194304 100 200 0 0 11 12 1234 567 20 0 1 0 999 1 1\n";
    assert_eq!(children_ticks(stat), Some((1_234, 567)));
    assert_eq!(children_ticks("42 (a) S 1 2"), None);
    assert_eq!(children_ticks(""), None);
}

// @spec NC-GYM-CARD-PROOF-398
#[test]
fn the_platform_is_read_from_the_text_of_proc() {
    assert!(is_wsl2("6.18.58.1-microsoft-standard-WSL2"));
    assert!(!is_wsl2("6.18.0-generic"));
    let cpuinfo = "processor\t: 0\nvendor_id\t: X\nmodel name\t: Some CPU @ 3 GHz\nprocessor\t: 1\nmodel name\t: Other\n";
    assert_eq!(cpu_model(cpuinfo).as_deref(), Some("Some CPU @ 3 GHz"));
    assert_eq!(cpu_model("processor\t: 0\n"), None);
    assert_eq!(memory_kb("MemTotal:       27707256 kB\nMemFree: 1 kB\n"), Some(27_707_256));
    assert_eq!(memory_kb("MemFree: 1 kB\n"), None);
    let mounts = "/dev/a / ext4 rw 0 0\nC: /mnt/c 9p rw 0 0\ntmpfs /home/x tmpfs rw 0 0\n/dev/b /home/x xfs rw 0 0\n";
    for (dir, want) in [("/usr/lib", "ext4"), ("/mnt/c/y", "9p"), ("/mnt/cd", "ext4"), ("/home/x/y", "xfs"), ("/home/x", "xfs")] {
        assert_eq!(file_system(mounts, Path::new(dir)).as_deref(), Some(want), "{dir}");
    }
    assert_eq!(file_system("", Path::new("/usr")), None);
}

// The date of the rows of *Attack runs*, whose requirement line is another lane's.
// @spec NC-GYM-CARD-PROOF-401
#[test]
fn today_is_the_utc_day_the_program_date_gives() {
    let date = || {
        let o = std::process::Command::new("date").args(["-u", "+%s"]).output().unwrap();
        String::from_utf8(o.stdout).unwrap().trim().parse::<u64>().unwrap() / 86_400
    };
    let (before, day, after) = (date(), u64::from(today()), date());
    assert!((before..=after).contains(&day), "{before} {day} {after}");
}

/// A machine whose load and time are given.
struct Script {
    /// Loads to come; the last one stays.
    loads: Vec<u32>,
    /// Loads read.
    reads: usize,
    now: u64,
    /// Told at each pause, with the seconds passed so far.
    on_pause: Box<dyn FnMut(u64)>,
}

impl Script {
    fn new(loads: &[u32]) -> Script {
        Script { loads: loads.to_vec(), reads: 0, now: 5_000_000_000, on_pause: Box::new(|_| {}) }
    }
    fn waited_s(&self) -> u64 {
        (self.now - 5_000_000_000) / 1_000_000_000
    }
}

impl Machine for Script {
    fn load(&mut self) -> Result<u32, ProofError> {
        self.reads += 1;
        Ok(self.loads[(self.reads - 1).min(self.loads.len() - 1)])
    }
    fn now_ns(&mut self) -> u64 {
        self.now
    }
    fn pause(&mut self) {
        self.now += 1_000_000_000;
        let waited = self.waited_s();
        assert!(waited < 100_000, "it waits for ever");
        (self.on_pause)(waited);
    }
}

/// Whether another handle finds the lock taken.
fn is_locked(path: &Path) -> bool {
    let file = File::options().write(true).open(path).unwrap();
    match file.try_lock() {
        // Unlocked and not only closed: a process that another test is starting holds a copy of the handle for a moment.
        Ok(()) => {
            file.unlock().unwrap();
            false
        }
        Err(TryLockError::WouldBlock) => true,
        Err(TryLockError::Error(e)) => panic!("{e}"),
    }
}

// @spec NC-GYM-CARD-PROOF-386
#[test]
fn a_run_starts_at_the_bound_and_not_above_it() {
    let dir = scratch("gate-bound");
    let mut machine = Script::new(&[250, 151, 150, 90]);
    let mut gate = Gate::lock(&dir.join("lock"), 150, 600, &mut machine).unwrap().unwrap();
    assert_eq!(gate.wait_until_quiet(&mut machine).unwrap(), Ok(()));
    assert_eq!((machine.reads, machine.waited_s()), (3, 2));
    assert_eq!(gate.wait_until_quiet(&mut machine).unwrap(), Ok(()));
    assert_eq!((machine.reads, machine.waited_s()), (4, 2), "a quiet machine is not waited for");
}

// @spec NC-GYM-CARD-PROOF-520
#[test]
fn a_load_that_stays_above_the_bound_is_waited_for_as_long_as_told_and_no_longer() {
    let dir = scratch("gate-busy");
    for wait_s in [0, 7] {
        let mut machine = Script::new(&[101]);
        let mut gate = Gate::lock(&dir.join("lock"), 100, wait_s, &mut machine).unwrap().unwrap();
        let busy = gate.wait_until_quiet(&mut machine).unwrap().unwrap_err();
        assert_eq!(machine.waited_s(), wait_s);
        assert!(busy.0.contains("1.01") && busy.0.contains("1.00"), "{busy:?}");
    }
}

// A busy wait before a quiet run is no busy run.
// @spec NC-GYM-CARD-PROOF-796
#[test]
fn the_highest_loads_of_the_waits_and_of_the_ends_of_the_runs_are_kept_apart() {
    let dir = scratch("gate-highest");
    let mut machine = Script::new(&[120, 80, 60, 310, 50, 90]);
    let mut gate = Gate::lock(&dir.join("lock"), 100, 600, &mut machine).unwrap().unwrap();
    gate.wait_until_quiet(&mut machine).unwrap().unwrap();
    assert_eq!((gate.highest_waiting(), gate.highest_after_runs()), (120, 0));
    gate.observe(&mut machine).unwrap();
    assert_eq!((gate.highest_waiting(), gate.highest_after_runs()), (120, 60));
    gate.observe(&mut machine).unwrap();
    gate.observe(&mut machine).unwrap();
    gate.wait_until_quiet(&mut machine).unwrap().unwrap();
    assert_eq!((gate.highest_waiting(), gate.highest_after_runs()), (120, 310));
}

// @spec NC-GYM-CARD-PROOF-387, NC-GYM-CARD-PROOF-520
#[test]
fn a_lock_held_elsewhere_is_waited_for_as_long_as_told_and_is_free_again_after_the_gate() {
    let dir = scratch("gate-lock");
    // The file and its directory are made.
    let path = dir.join("a/b/lock");
    let mut machine = Script::new(&[0]);
    let gate = Gate::lock(&path, 100, 5, &mut machine).unwrap().unwrap();
    assert!(is_locked(&path));
    std::fs::write(&path, "somebody's text").unwrap();
    let refused = Gate::lock(&path, 100, 5, &mut machine).unwrap().unwrap_err();
    assert_eq!(machine.waited_s(), 5);
    assert!(refused.0.contains("lock"), "{refused:?}");
    drop(gate);
    assert!(!is_locked(&path));
    drop(Gate::lock(&path, 100, 5, &mut machine).unwrap().unwrap());
    assert_eq!(std::fs::read_to_string(&path).unwrap(), "somebody's text", "the lock file is not emptied");

    // One that is released during the wait is taken.
    let held = File::options().write(true).open(&path).unwrap();
    held.lock().unwrap();
    let mut held = Some(held);
    let mut machine = Script::new(&[0]);
    machine.on_pause = Box::new(move |s| if s == 3 { held.take().unwrap().unlock().unwrap() });
    let _gate = Gate::lock(&path, 100, 5, &mut machine).unwrap().unwrap();
    assert_eq!(machine.waited_s(), 3);
}

// ---- the command over a scripted bench ----

const DIGEST: [u8; 32] = [0xAB; 32];

fn platform() -> Platform {
    Platform {
        kernel: "6.18.0-test".into(),
        wsl2: false,
        cpu: "Some CPU".into(),
        memory_kb: 27_707_256,
        file_system: "ext4".into(),
        cores: 16,
        program_revision: Some("0123456789ab+".into()),
        tree_revision: "0123456789ab+".into(),
        compiler: Some("rustc 1.0.0-test".into()),
        debug: true,
    }
}

struct Scripted {
    machine: Script,
    lock: PathBuf,
    /// What happened, in order.
    events: Vec<String>,
    /// The timed run, from 0, that ends with another digest.
    wrong: Option<usize>,
    /// The timed run, from 0, that ends with an error.
    fails: Option<usize>,
    /// Another writer never lets go of the results file.
    kept_out: bool,
    timed: usize,
    written: Option<String>,
    kinds: BTreeMap<Timed, u64>,
    rules_version: u32,
    clocks_read: u32,
}

impl Scripted {
    fn new(dir: &Path, loads: &[u32]) -> Scripted {
        let machine = Script::new(loads);
        Scripted { machine, lock: dir.join("lock"), events: vec![], wrong: None, fails: None, kept_out: false, timed: 0, written: None, kinds: BTreeMap::new(), rules_version: 1, clocks_read: 0 }
    }
    fn run(&mut self, args: &MeasureArgs) -> Result<CommandEnd, ProofError> {
        run(args, self, &mut Vec::new())
    }
}

impl Machine for Scripted {
    fn load(&mut self) -> Result<u32, ProofError> {
        let load = self.machine.load()?;
        // One lock from before the first timed run to after the last, not one for each.
        assert!(is_locked(&self.lock), "the load is read without the lock");
        self.events.push(format!("load {load}"));
        Ok(load)
    }
    fn now_ns(&mut self) -> u64 {
        self.machine.now_ns()
    }
    fn pause(&mut self) {
        self.machine.pause()
    }
}

impl Bench for Scripted {
    fn stream(&mut self) -> Result<StreamFacts, ProofError> {
        Ok(StreamFacts { name: "slice".into(), authorizations: 1_000, records: 4_000, rules_version: self.rules_version })
    }
    fn untimed(&mut self) -> Result<[u8; 32], ProofError> {
        self.events.push("untimed".into());
        Ok(DIGEST)
    }
    /// Run `i` of a kind, from 0, gives every number of the kind the value 2,000, 1,000 or 3,000 and `i` more.
    fn timed(&mut self, kind: Timed) -> Result<Sample, ProofError> {
        assert!(is_locked(&self.lock), "a timed run without the lock");
        self.events.push(format!("timed {kind:?}"));
        if self.fails == Some(self.timed) {
            return Err(ProofError::new(74, "a run that failed"));
        }
        let i = self.kinds.entry(kind).or_default();
        let value = [2_000, 1_000, 3_000][*i as usize % 3] + *i;
        *i += 1;
        let digest = if self.wrong == Some(self.timed) { [0; 32] } else { DIGEST };
        self.timed += 1;
        let keys = TABLES.iter().filter(|t| t.timed == kind).flat_map(|t| t.rows);
        Ok(Sample { digest, values: keys.map(|(key, ..)| (*key, value)).collect() })
    }
    fn clock_step_ns(&mut self) -> Result<u64, ProofError> {
        Ok(7_919)
    }
    /// Each timed run and the untimed one take 10 s on the raw clock and 11 s on the other; the clocks start apart.
    fn clocks(&mut self) -> Clocks {
        let runs = self.events.iter().filter(|e| e.starts_with("timed") || *e == "untimed").count() as u64;
        self.clocks_read += 1;
        Clocks { raw_ns: 5_000_000_000 + runs * 10_000_000_000, adjusted_ns: 900_000_000_000 + runs * 11_000_000_000 }
    }
    fn platform(&mut self) -> Result<Platform, ProofError> {
        Ok(platform())
    }
    fn write(&mut self, section: &str) -> Result<(), ProofError> {
        self.events.push("write".into());
        assert!(self.written.replace(section.to_owned()).is_none(), "written twice");
        if self.kept_out {
            return Err(ProofError::refusal(crate::proof::common::code::LOCKED, "the results are in use"));
        }
        Ok(())
    }
}

fn args(dir: &Path) -> MeasureArgs {
    MeasureArgs { results: dir.join("RESULTS.md"), world: None, lock: Some(dir.join("lock")), max_load_hundredths: None, wait_s: None, runs: None }
}

const KINDS: [Timed; 5] = [Timed::Whole, Timed::WithoutFiles, Timed::BatchOfOne, Timed::DefaultBatch, Timed::Recovery];

// @spec NC-GYM-CARD-PROOF-383, NC-GYM-CARD-PROOF-385, NC-GYM-CARD-PROOF-387
#[test]
fn the_untimed_run_comes_first_then_three_runs_of_each_kind_under_the_lock_then_the_section() {
    let dir = scratch("run-order");
    let mut bench = Scripted::new(&dir, &[10]);
    assert_eq!(bench.run(&args(&dir)).unwrap(), CommandEnd::default());
    let runs: Vec<&String> = bench.events.iter().filter(|e| !e.starts_with("load")).collect();
    assert_eq!((runs[0].as_str(), runs[runs.len() - 1].as_str()), ("untimed", "write"));
    assert_eq!(runs.iter().filter(|e| **e == "untimed" || **e == "write").count(), 2);
    assert_eq!(bench.kinds, KINDS.into_iter().map(|k| (k, 3)).collect());
    assert!(!is_locked(&dir.join("lock")), "the lock outlives the command");
}

// @spec NC-GYM-CARD-PROOF-973
#[test]
fn a_section_that_cannot_be_written_is_printed_before_the_command_ends_with_the_error() {
    let dir = scratch("run-kept-out");
    let mut bench = Scripted::new(&dir, &[10]);
    bench.kept_out = true;
    let mut out = Vec::new();
    assert_eq!(run(&args(&dir), &mut bench, &mut out).unwrap_err().exit, 75);
    let section = bench.written.unwrap();
    assert!(section.len() > 100 && String::from_utf8(out).unwrap().contains(&section));
}

// @spec NC-GYM-CARD-PROOF-386
#[test]
fn the_load_is_read_right_before_every_timed_run_and_none_starts_above_the_default_bound() {
    let dir = scratch("run-load");
    // Above 1.00 at first and again after each few readings.
    let loads: Vec<u32> = (0..200).map(|i| if i % 5 < 2 { 101 } else { 100 }).collect();
    let mut bench = Scripted::new(&dir, &loads);
    bench.run(&args(&dir)).unwrap();
    let mut starts = 0;
    for (i, event) in bench.events.iter().enumerate().filter(|(_, e)| e.starts_with("timed")) {
        starts += 1;
        assert_eq!(bench.events[i - 1], "load 100", "before {event}");
    }
    assert_eq!(starts, 15);
}

// @spec NC-GYM-CARD-PROOF-386
#[test]
fn the_bound_given_replaces_the_default() {
    let dir = scratch("run-bound");
    let mut bench = Scripted::new(&dir, &[400]);
    bench.run(&MeasureArgs { max_load_hundredths: Some(400), ..args(&dir) }).unwrap();
    assert_eq!((bench.timed, bench.machine.waited_s()), (15, 0));
}

// @spec NC-GYM-CARD-PROOF-384
#[test]
fn a_timed_run_with_another_digest_fails_the_command_and_nothing_is_written() {
    for wrong in 0..15 {
        let dir = scratch("run-digest");
        let mut bench = Scripted::new(&dir, &[10]);
        bench.wrong = Some(wrong);
        let end = bench.run(&args(&dir)).unwrap();
        assert_eq!((end.failed.len(), end.unavailable.len()), (1, 0), "run {wrong}");
        assert!(end.failed[0].contains(&"ab".repeat(32)) && end.failed[0].contains(&"00".repeat(32)), "{}", end.failed[0]);
        assert_eq!(bench.written, None, "run {wrong}");
    }
}

// @spec NC-GYM-CARD-PROOF-520
#[test]
fn a_busy_machine_ends_the_command_as_unavailable_after_600_seconds_and_nothing_is_written() {
    let dir = scratch("run-busy");
    let mut bench = Scripted::new(&dir, &[500]);
    let end = bench.run(&args(&dir)).unwrap();
    assert_eq!((end.failed.len(), end.unavailable.len()), (0, 1));
    assert_eq!((bench.machine.waited_s(), bench.timed, bench.written), (600, 0, None));
    // Also when it grows busy in the middle.
    let mut bench = Scripted::new(&dir, &[10, 10, 10, 10, 10, 500]);
    let end = bench.run(&MeasureArgs { wait_s: Some(9), ..args(&dir) }).unwrap();
    assert_eq!((end.failed.len(), end.unavailable.len()), (0, 1));
    assert!(bench.timed > 0 && bench.written.is_none() && bench.machine.waited_s() == 9);
}

// @spec NC-GYM-CARD-PROOF-387, NC-GYM-CARD-PROOF-520
#[test]
fn a_lock_held_elsewhere_ends_the_command_as_unavailable_and_nothing_is_timed_or_written() {
    let dir = scratch("run-locked");
    let held = File::create(dir.join("lock")).unwrap();
    held.lock().unwrap();
    let mut bench = Scripted::new(&dir, &[10]);
    let end = bench.run(&MeasureArgs { wait_s: Some(4), ..args(&dir) }).unwrap();
    assert_eq!((end.failed.len(), end.unavailable.len()), (0, 1));
    assert_eq!((bench.machine.waited_s(), bench.timed, bench.written), (4, 0, None));
}

// @spec NC-GYM-CARD-PROOF-385
#[test]
fn fewer_than_three_runs_are_a_usage_error_before_anything_is_touched_and_more_are_made() {
    let dir = scratch("run-few");
    for runs in [0, 1, 2] {
        let mut bench = Scripted::new(&dir, &[10]);
        assert_eq!(bench.run(&MeasureArgs { runs: Some(runs), ..args(&dir) }).unwrap_err().exit, 64);
        assert!(bench.events.is_empty() && !dir.join("lock").exists(), "{runs}");
    }
    let mut bench = Scripted::new(&dir, &[10]);
    bench.run(&MeasureArgs { runs: Some(5), ..args(&dir) }).unwrap();
    assert_eq!(bench.kinds, KINDS.into_iter().map(|k| (k, 5)).collect());
}

// @spec NC-GYM-CARD-PROOF-672
#[test]
fn over_the_year_one_run_is_enough_three_are_the_default_and_none_is_a_usage_error() {
    let dir = scratch("run-year");
    let year = MeasureArgs { world: Some(MeasuredWorld::Year), ..args(&dir) };
    for (runs, made) in [(Some(1), 1), (Some(2), 2), (None, 3), (Some(4), 4)] {
        let mut bench = Scripted::new(&dir, &[10]);
        bench.run(&MeasureArgs { runs, ..year.clone() }).unwrap();
        assert!(!bench.kinds.is_empty() && bench.kinds.values().all(|n| *n == made), "{runs:?}: {:?}", bench.kinds);
        let text = bench.written.unwrap();
        assert!(rows(&text).iter().all(|(_, cells)| cells[5] == made.to_string()), "{text}");
        assert_eq!(text.contains("no variation between runs"), made < 3, "{text}");
        assert!(text.contains(&format!(", {made} run{},", if made == 1 { "" } else { "s" })), "{text}");
    }
    let mut bench = Scripted::new(&dir, &[10]);
    assert_eq!(bench.run(&MeasureArgs { runs: Some(0), ..year }).unwrap_err().exit, 64);
    assert!(bench.events.is_empty());
    // The slice, named, asks for three as it does without a name.
    let slice = MeasureArgs { world: Some(MeasuredWorld::Slice), runs: Some(2), ..args(&dir) };
    assert_eq!(bench.run(&slice).unwrap_err().exit, 64);
}

// ---- the text ----

/// The rows of the tables: heading, label, unit, median, minimum, maximum, runs.
fn rows(section: &str) -> Vec<(String, Vec<String>)> {
    let mut heading = String::new();
    let mut rows = Vec::new();
    for line in section.lines() {
        if let Some(h) = line.strip_prefix("### ") {
            heading = h.to_owned();
        } else if line.starts_with('|') && !line.starts_with("|---") && !line.starts_with("| Number ") {
            rows.push((heading.clone(), line.trim_matches('|').split('|').map(|c| c.trim().to_owned()).collect()));
        }
    }
    rows
}

// @spec NC-GYM-CARD-PROOF-385, NC-GYM-CARD-PROOF-389, NC-GYM-CARD-PROOF-390, NC-GYM-CARD-PROOF-391, NC-GYM-CARD-PROOF-392, NC-GYM-CARD-PROOF-393, NC-GYM-CARD-PROOF-394, NC-GYM-CARD-PROOF-395, NC-GYM-CARD-PROOF-396, NC-GYM-CARD-PROOF-519
#[test]
fn every_number_of_p1_to_p5_stands_in_the_section_with_median_minimum_maximum_and_runs() {
    let dir = scratch("run-text");
    let mut bench = Scripted::new(&dir, &[10]);
    bench.run(&args(&dir)).unwrap();
    let section = bench.written.unwrap();
    let mut found = rows(&section).into_iter();
    for table in TABLES {
        for (_, label, unit) in table.rows {
            let (heading, cells) = found.next().unwrap_or_else(|| panic!("no row {label}"));
            assert!(heading.starts_with(&format!("{}: {}", table.id, table.title)), "{heading}");
            // The three runs gave 2000, 1001 and 3002.
            let want = match unit {
                Unit::Count => ["count", "2000", "1001", "3002", "3"],
                Unit::PerSecond => ["per second", "2000", "1001", "3002", "3"],
                Unit::Nanoseconds => ["µs", "2.000", "1.001", "3.002", "3"],
                Unit::Picoseconds => ["ns", "2.000", "1.001", "3.002", "3"],
                Unit::Microseconds => ["ms", "2.000", "1.001", "3.002", "3"],
            };
            assert_eq!(cells[0], *label);
            assert_eq!(cells[1..], want, "{label}");
        }
    }
    assert_eq!(found.next(), None);
    assert_eq!(TABLES.iter().map(|t| t.id).collect::<BTreeSet<_>>(), BTreeSet::from(["P1", "P2", "P3", "P4", "P5"]));
}

fn report() -> Report {
    let numbers = TABLES.iter().flat_map(|t| t.rows).map(|(key, ..)| (*key, Spread { median: 2, min: 1, max: 3, runs: 3 })).collect();
    Report {
        platform: platform(),
        clock_step_ns: 137,
        passed: Clocks { raw_ns: 274_000_000_000, adjusted_ns: 301_345_200_000 },
        command: "card-year measure --results R.md --runs 3".into(),
        stream: "slice".into(),
        authorizations: 1_000,
        records: 4_000,
        rules_version: 1,
        lock: "some/measure.lock".into(),
        max_load: 100,
        highest_after_runs: 97,
        highest_waiting: 88,
        digest: DIGEST,
        numbers,
    }
}

// Requirement lines 398 and 399 are shared with lane proof-evidence, which writes the file; the text is made here.
// @spec NC-GYM-CARD-PROOF-398, NC-GYM-CARD-PROOF-796, NC-GYM-CARD-PROOF-797, NC-GYM-CARD-PROOF-798, NC-GYM-CARD-PROOF-799
#[test]
fn the_section_declares_the_platform_and_the_conditions_of_the_runs() {
    let text = render(&report());
    // `write_measurements` writes the heading of the section, and any line of that level would end it.
    assert!(text.starts_with("- **Platform**") && text.ends_with('\n') && !text.ends_with("\n\n"));
    assert!(!text.lines().any(|l| l.starts_with("# ") || l.starts_with("## ")), "{text}");
    for (label, value) in [
        ("Platform", "native Linux"),
        ("Platform", "6.18.0-test"),
        ("CPU", "Some CPU"),
        ("Memory", "27707256 kB"),
        ("File system", "ext4"),
        ("Revision", "0123456789ab+"),
        ("Build", "debug"),
        ("Clock", "CLOCK_MONOTONIC_RAW"),
        ("Clock", "137 ns"),
        ("CPU time", "/proc/self/stat"),
        ("CPU time", "10 ms"),
        ("Lock", "some/measure.lock"),
        ("Load bound", "1.00"),
        ("CPU", "16 logical cores"),
        ("Compiler", "rustc 1.0.0-test"),
        ("Highest load seen", "0.97 at the ends of timed runs"),
        ("Highest load seen", "0.88 while waiting"),
        ("Default topology", "partition 3"),
        ("Default topology", "batch 4096"),
        ("Stream", "slice"),
        ("Stream", "1000 authorizations"),
        ("Stream", "4000 records"),
        ("Digest", &"ab".repeat(32)),
    ] {
        let line = text.lines().find(|l| l.starts_with(&format!("- **{label}**"))).unwrap_or_else(|| panic!("no line {label}"));
        assert!(line.contains(value), "{line}");
    }
    let mut other = report();
    (other.platform.wsl2, other.platform.debug) = (true, false);
    let text = render(&other);
    let line = |label: &str| text.lines().find(|l| l.starts_with(&format!("- **{label}**"))).unwrap();
    assert!(line("Platform").contains("WSL2") && !line("Platform").contains("native"));
    let wsl2 = line("WSL2");
    assert!(wsl2.contains("memory is the virtual machine's") && wsl2.contains("load average does not see the Windows host"), "{wsl2}");
    assert!(!render(&report()).contains("**WSL2**"), "said of native Linux");
    other.platform.compiler = None;
    assert!(render(&other).contains("- **Compiler**: not compiled into the program measured"));
    assert_eq!(render(&report()).matches("- **Default topology**").count(), 1);
    assert!(line("Build").contains("release") && !line("Build").contains("debug"));
}

// @spec NC-GYM-CARD-PROOF-399, NC-GYM-CARD-PROOF-517
#[test]
fn every_table_stands_under_the_command_that_made_it_and_names_build_stream_topology_and_runs() {
    let text = render(&report());
    let tables: Vec<&str> = text.split("\n### ").skip(1).collect();
    assert_eq!(tables.len(), TABLES.len());
    for (part, table) in tables.iter().zip(TABLES) {
        let above = part.split("\n|").next().unwrap();
        for needed in ["`card-year measure --results R.md --runs 3`", "`slice`", "debug build", "3 runs", "native Linux", table.conditions] {
            assert!(above.contains(needed), "{}: {needed:?} is missing above the table", table.id);
        }
    }
}

// @spec NC-GYM-CARD-PROOF-642
#[test]
fn the_rules_version_is_a_line_of_its_own_from_version_2_on_and_changes_no_other_byte() {
    let written = |rules_version| {
        let dir = scratch("run-rules");
        let mut bench = Scripted::new(&dir, &[10]);
        bench.rules_version = rules_version;
        bench.run(&args(&dir)).unwrap();
        bench.written.unwrap()
    };
    let one = written(1);
    assert!(!one.to_lowercase().contains("rules version"), "{one}");
    for version in 2..=4 {
        let (line, text) = (format!("- **Rules version**: {version}\n"), written(version));
        assert_eq!(text.matches(&line).count(), 1, "{text}");
        assert_eq!(text.replace(&line, ""), one);
        let above = text.split_once(&line).unwrap().0;
        assert!(above.lines().last().unwrap().starts_with("- **Stream**"), "{text}");
    }
}

// @spec NC-GYM-CARD-PROOF-642, NC-GYM-CARD-PROOF-671
#[test]
fn the_stream_of_the_year_is_the_world_set_year_at_rules_version_2_and_that_of_the_slice_is_at_version_1() {
    let year = stream_named(MeasuredWorld::Year.name()).unwrap();
    assert_eq!((&year.params, &year.mutations, year.params.rules.version()), (&WorldParams::year(), &None, 2));
    let slice = stream_named(MeasuredWorld::Slice.name()).unwrap();
    assert_eq!((&slice.params, &slice.mutations, slice.params.rules.version()), (&WorldParams::slice(), &None, 1));
}

// @spec NC-GYM-CARD-PROOF-675
#[test]
fn the_answer_latency_at_the_default_batch_stands_under_what_it_is_and_what_it_is_not() {
    let text = render(&report());
    let said = [
        "up to 4096 records",
        "at each TICK and CHECKPOINT",
        "waits for every settlement call and commit ahead of it in its pull, and for the settlement call of the TICK that follows it",
        "property of the batch size in a replay",
        "not what a cardholder would wait",
        "The decision itself is the table \"decision latency without files\"",
    ];
    for part in text.split("\n### ").skip(1) {
        let above = part.split("\n|").next().unwrap();
        let meant = part.starts_with("P2: answer latency with files, default batch\n");
        for words in said {
            assert_eq!(above.contains(words), meant, "{words:?} above:\n{part}");
        }
    }
    assert!(text.contains("### P2: answer latency with files, default batch\n"));
}

// @spec NC-GYM-CARD-PROOF-793, NC-GYM-CARD-PROOF-794
#[test]
fn every_table_says_from_which_event_to_which_and_the_latencies_at_batch_1_that_they_are_service_times() {
    let text = render(&report());
    let above = |heading: &str| {
        let part = text.split("\n### ").find(|part| part.starts_with(&format!("{heading}\n"))).unwrap_or_else(|| panic!("no {heading}"));
        part.split("\n|").next().unwrap().to_owned()
    };
    let answer = "from the return of the pull that delivered the approved leg to the return of the push that wrote its answer";
    let events: [(&str, &[&str]); 7] = [
        ("P1: throughput", &["from before the process is started to after its exit"]),
        ("P2: decision latency without files", &["from the return of the pull that delivered the AUTH_DECIDE leg to the call of the next pull"]),
        ("P2: answer latency with files, batch 1", &[answer]),
        ("P2: answer latency with files, default batch", &[answer]),
        ("P3: commit pause and settlement pause", &["from the call of the egress sync that opens it to the return of the sync that closes it", "from the call of the settlement step to its return"]),
        ("P4: recovery time", &["from before the process is started to the call of its first pull after the restore", "to the call of the pull that starts at the record of the kill"]),
        ("P5: compute per 1,000 authorizations", &["between a reading before the process is started and one after its exit"]),
    ];
    assert_eq!(events.len(), TABLES.len());
    for (heading, said) in events {
        let above = above(heading);
        for words in said {
            assert!(above.contains(words), "{words:?} is missing above {heading}:\n{above}");
        }
        let service = ["service times", "a replay offers no record while a commit or a settlement call runs", "a request arriving then would also wait for it (P3)"];
        let one = heading == "P2: decision latency without files" || heading.ends_with("batch 1");
        assert!(service.iter().all(|words| above.contains(words) == one), "{heading}:\n{above}");
        for words in ["approvals only", "durable only with the next commit"] {
            assert_eq!(above.contains(words), heading.starts_with("P2: answer"), "{words:?}, {heading}:\n{above}");
        }
    }
}

// @spec NC-GYM-CARD-PROOF-790
#[test]
fn the_median_of_an_even_number_of_runs_is_the_lower_middle_value_and_the_section_says_so() {
    assert_eq!(Spread::over(&[7, 3], 1).unwrap().median, 3);
    assert_eq!(Spread::of(&[9, 1, 4, 6]).unwrap().median, 4);
    assert!(render(&report()).contains("the median of an even number of runs is the lower of the two middle values"));
}

// @spec NC-GYM-CARD-PROOF-398, NC-GYM-CARD-PROOF-792
#[test]
fn the_revision_is_that_of_the_program_and_a_working_tree_at_another_commit_is_named_beside_it() {
    let of = |program: Option<&str>, tree: &str| revision_line(&Platform { program_revision: program.map(str::to_owned), tree_revision: tree.into(), ..platform() });
    let (built, other) = ("0123456789ab", "ba9876543210+");
    // One commit: that of the program alone, whatever has changed in the tree since.
    for tree in ["0123456789ab", "0123456789ab+"] {
        assert_eq!(of(Some(built), tree), "`0123456789ab`, compiled into the program measured");
    }
    let changed = of(Some("0123456789ab+"), "0123456789ab");
    assert!(changed.starts_with("`0123456789ab+`, compiled into the program measured") && changed.contains("changes that no commit holds"), "{changed}");
    let apart = of(Some(built), other);
    assert!(apart.starts_with("`0123456789ab`, compiled into the program measured"), "{apart}");
    assert!(apart.contains("NOT the working tree") && apart.contains("`ba9876543210+`"), "{apart}");
    let none = of(None, other);
    assert!(none.starts_with("not compiled into the program measured") && none.contains("may be built from other sources") && none.contains("`ba9876543210+`"), "{none}");
}

// @spec NC-GYM-CARD-PROOF-398
#[test]
fn a_text_compiled_in_as_the_revision_is_believed_only_in_the_form_of_one() {
    assert_eq!(carried_revision(Some("0123456789ab")).as_deref(), Some("0123456789ab"));
    assert_eq!(carried_revision(Some("0123456789ab+")).as_deref(), Some("0123456789ab+"));
    for not in ["", "+", "0123456789a", "0123456789abc", "0123456789ab++", "0123456789xy", "0123456789AB"] {
        assert_eq!(carried_revision(Some(not)), None, "{not:?}");
    }
    assert_eq!(carried_revision(None), None);
}

// Another call could time a run by a clock the section does not name.
// @spec NC-GYM-CARD-PROOF-795
#[test]
fn the_kernel_is_asked_for_a_clock_at_one_place_and_the_adjusted_one_is_read_at_one() {
    let source = |file: &str| std::fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join("src/proof").join(file)).unwrap();
    let count = |file: &str, what: &str| source(file).lines().filter(|l| !l.trim_start().starts_with("//")).map(|l| l.matches(what).count()).sum::<usize>();
    assert_eq!(count("probe.rs", "fn clock_gettime("), 1);
    assert_eq!(count("probe.rs", "clock_gettime"), 2, "a declaration and a call");
    // `clock_ns` is called by the two named clocks alone.
    assert_eq!(count("probe.rs", "clock_ns("), 3);
    let files = ["bench", "gate", "native", "platform", "samples", "seams", "section", "stats"];
    let reads: Vec<(&str, usize)> = files.into_iter().map(|f| (f, count(&format!("measure/{f}.rs"), "monotonic_adjusted_ns()"))).filter(|(_, n)| *n > 0).collect();
    assert_eq!(reads, [("native", 1)]);
    assert!(source("measure/native.rs").contains("Clocks { raw_ns: monotonic_raw_ns(), adjusted_ns: monotonic_adjusted_ns() }"));
}

// @spec NC-GYM-CARD-PROOF-675
#[test]
fn a_pull_of_more_records_than_the_section_speaks_of_is_refused() {
    let pulls = |most| [Timing::Pulled { at: 0, records: most, ns: 1 }, Timing::Pulled { at: most, records: 3, ns: 2 }];
    assert!(check_batches(&pulls(4_096), false).is_ok());
    assert!(check_batches(&pulls(4_097), false).is_err());
}

// @spec NC-GYM-CARD-PROOF-517, NC-GYM-CARD-PROOF-671
#[test]
fn the_command_measures_slice_unless_it_is_told_the_year() {
    let of = |world| stream_of(&MeasureArgs { world, ..args(Path::new("x")) });
    assert_eq!([of(None), of(Some(MeasuredWorld::Slice)), of(Some(MeasuredWorld::Year))], ["slice", "slice", "year"]);
    let text = std::fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join("src/proof/measure.rs")).unwrap();
    let body = text.split_once("pub fn measure(").unwrap().1.split_once("\n}\n").unwrap().0;
    assert!(body.contains("measure_fixture(stream_of(args), "), "{body}");
}

// @spec NC-GYM-CARD-PROOF-397
#[test]
fn stand_in_latency_is_said_to_be_unmeasured_while_the_rules_define_no_stand_in() {
    let text = render(&report());
    let line = text.lines().find(|l| l.contains("P6")).expect("a line about P6");
    assert!(line.contains("not measured") && !line.starts_with('|') && !line.starts_with('#'), "{line}");
}

// ---- added after the inspection of the tests ----

// @spec NC-GYM-CARD-PROOF-389, NC-GYM-CARD-PROOF-396
#[test]
fn a_run_that_resumed_or_did_not_reach_the_last_epoch_is_no_whole_run() {
    let epoch = |mark: &str, id: u64| format!("epoch\t{mark}\t0\t{id}\t{}\t0\t0\t{}\t{}\n", id * 9, "0".repeat(64), "0".repeat(256));
    let fresh = "format 1\nlife\t0\t0\t0\n";
    let all = format!("{fresh}{}{}", epoch("closed", 1), epoch("closed", 2));
    assert_eq!(did_all_the_work(&all, 2), Ok(()));
    for (why, text) in [
        ("one epoch is missing", format!("{fresh}{}", epoch("closed", 1))),
        ("an epoch was restored", format!("{fresh}{}{}", epoch("restored", 1), epoch("closed", 2))),
        ("a finished directory was run again", format!("{all}life\t1\t2\t18\n")),
        ("it resumed", all.replace("life\t0\t0\t0", "life\t0\t1\t9")),
        ("no life", all.replace("life\t0\t0\t0\n", "")),
        ("nothing", String::new()),
    ] {
        assert!(did_all_the_work(&text, 2).is_err(), "{why}");
    }
}

// @spec NC-GYM-CARD-PROOF-391
#[test]
fn a_run_at_another_batch_size_than_its_label_says_is_refused() {
    let pulled = |at, records| Timing::Pulled { at, records, ns: 1 };
    let one = [pulled(0, 1), Timing::Pushed { records: 1, ns: 2 }, pulled(1, 1), pulled(2, 0)];
    let several = [pulled(0, 4), pulled(4, 1)];
    assert!(check_batches(&one, true).is_ok() && check_batches(&several, false).is_ok());
    assert!(check_batches(&several, true).is_err(), "a pull of four at batch size 1");
    assert!(check_batches(&one, false).is_err(), "no pull of several at the default batch size");
    assert!(check_batches(&[], true).is_err());
}

// @spec NC-GYM-CARD-PROOF-396
#[test]
fn the_cpu_time_of_a_run_is_the_difference_of_two_readings() {
    assert_eq!(cpu_between((100, 40), (175, 41)).unwrap(), (75, 1));
    assert!(cpu_between((100, 40), (99, 41)).is_err());
}

// @spec NC-GYM-CARD-PROOF-386, NC-GYM-CARD-PROOF-398, NC-GYM-CARD-PROOF-399
#[test]
fn the_conditions_written_are_those_of_the_runs() {
    let dir = scratch("run-conditions");
    // The peak is read after a timed run: the first reading is before the first, the second after it.
    let mut bench = Scripted::new(&dir, &[210, 777, 390, 380]);
    let given = MeasureArgs { max_load_hundredths: Some(400), runs: Some(5), wait_s: Some(50), ..args(&dir) };
    bench.run(&given).unwrap();
    let text = bench.written.unwrap();
    let line = |label: &str| text.lines().find(|l| l.starts_with(&format!("- **{label}**"))).unwrap_or_else(|| panic!("no line {label}"));
    let lock = dir.join("lock").display().to_string();
    for (label, value) in [
        ("Platform", "native Linux"),
        ("Platform", "6.18.0-test"),
        ("CPU", "Some CPU"),
        ("Memory", "27707256 kB"),
        ("File system", "ext4"),
        ("Revision", "0123456789ab+"),
        ("Build", "debug"),
        ("Clock", "7919 ns"),
        ("Lock", &lock),
        ("Load bound", "4.00"),
        ("Highest load seen", "7.77 at the ends of timed runs"),
        ("Highest load seen", "3.90 while waiting"),
        ("Stream", "1000 authorizations"),
        ("Stream", "4000 records"),
        ("Digest", &"ab".repeat(32)),
    ] {
        assert!(line(label).contains(value), "{}", line(label));
    }
    let command = format!("`{}`", command_line(&given));
    assert_eq!(text.lines().filter(|l| **l == command).count(), TABLES.len());
}

// @spec NC-GYM-CARD-PROOF-399
#[test]
fn the_command_line_holds_every_flag_given_and_no_other() {
    let bare = MeasureArgs { results: "a/R.md".into(), world: None, lock: None, max_load_hundredths: None, wait_s: None, runs: None };
    assert_eq!(command_line(&bare), "card-year measure --results a/R.md");
    let full = MeasureArgs { lock: Some("l".into()), max_load_hundredths: Some(405), wait_s: Some(7), runs: Some(4), ..bare };
    assert_eq!(command_line(&full), "card-year measure --results a/R.md --lock l --max-load 4.05 --wait 7 --runs 4");
    for (world, name) in [(MeasuredWorld::Slice, "slice"), (MeasuredWorld::Year, "year")] {
        let of = MeasureArgs { world: Some(world), ..full.clone() };
        assert_eq!(command_line(&of), format!("card-year measure --results a/R.md --world {name} --lock l --max-load 4.05 --wait 7 --runs 4"));
    }
}

// @spec NC-GYM-CARD-PROOF-385
#[test]
fn a_timed_run_that_fails_ends_the_command_with_its_error_and_is_not_left_out() {
    let dir = scratch("run-fails");
    for fails in [0, 7, 24] {
        let mut bench = Scripted::new(&dir, &[10]);
        bench.fails = Some(fails);
        let error = bench.run(&MeasureArgs { runs: Some(5), ..args(&dir) }).unwrap_err();
        assert_eq!((error.exit, error.message.as_str(), bench.timed), (74, "a run that failed", fails));
        assert!(bench.written.is_none() && !is_locked(&dir.join("lock")));
    }
}

// @spec NC-GYM-CARD-PROOF-389
#[test]
fn a_process_that_did_not_exit_0_is_an_error_with_what_it_printed() {
    let sh = |script: &str| std::process::Command::new("sh").args(["-c", script]).output().unwrap();
    assert!(finished("the run", &sh("exit 0")).is_ok());
    let error = finished("the run", &sh("echo why >&2; exit 65")).unwrap_err();
    assert!(error.message.contains("why") && error.message.contains("65") && error.message.contains("the run"), "{error}");
    assert!(finished("the run", &sh("kill -9 $$")).is_err());
}

// @spec NC-GYM-CARD-PROOF-384
#[test]
fn the_digest_of_a_run_is_the_last_line_it_prints() {
    let text = format!("export     epoch 1, 9 bytes  {}\ndigest     {}\n", "00".repeat(32), "ab".repeat(32));
    assert_eq!(printed_digest(&text), Some(DIGEST));
    for broken in ["", "digest     ab\n", &format!("{text}more\n"), &text.replace("digest ", "digits ")] {
        assert_eq!(printed_digest(broken), None, "{broken:?}");
    }
}

// @spec NC-GYM-CARD-PROOF-395
#[test]
fn the_recovering_process_is_told_and_reports_in_text_that_reads_back() {
    let args = TimedLifeArgs { dir: "a b/killed".into(), split_at: 47, report: "r.tsv".into() };
    let words = args.to_args();
    assert_eq!(words, ["timed-life", "--dir", "a b/killed", "--split-at", "47", "--report", "r.tsv"]);
    assert_eq!(TimedLifeArgs::parse(&words[1..]).unwrap(), args);
    for end in [0, 1, 2, 5] {
        assert_eq!(TimedLifeArgs::parse(&words[1..1 + end]).unwrap_err().exit, 64);
    }
    let mut unknown = words[1..].to_vec();
    unknown[4] = "--raport".into();
    assert_eq!(TimedLifeArgs::parse(&unknown).unwrap_err().exit, 64);
    let recovery = Recovery { first_pull_ns: 5, kill_pull_ns: u64::MAX };
    assert_eq!(Recovery::parse(&recovery.to_text()), Some(recovery));
    assert_eq!(Recovery::parse("first_pull\t5\n"), None);
}

// @spec NC-GYM-CARD-PROOF-387, NC-GYM-CARD-PROOF-520
#[test]
fn a_lock_file_that_is_the_results_file_and_a_results_file_without_a_directory_are_refused_before_any_run() {
    let dir = scratch("run-refused");
    let results = dir.join("RESULTS.md");
    std::fs::create_dir(dir.join("sub")).unwrap();
    for exists in [false, true] {
        if exists {
            std::fs::write(&results, "kept").unwrap();
        }
        for lock in [results.clone(), dir.join("sub/../RESULTS.md")] {
            let mut bench = Scripted::new(&dir, &[10]);
            assert_eq!(bench.run(&MeasureArgs { lock: Some(lock), ..args(&dir) }).unwrap_err().exit, 64);
            assert!(bench.events.is_empty());
        }
        assert_eq!(results.exists(), exists);
    }
    assert_eq!(std::fs::read_to_string(&results).unwrap(), "kept");
    let mut bench = Scripted::new(&dir, &[10]);
    assert_eq!(bench.run(&MeasureArgs { results: dir.join("none/RESULTS.md"), ..args(&dir) }).unwrap_err().exit, 66);
    assert!(bench.events.is_empty() && !dir.join("lock").exists());
}

// @spec NC-GYM-CARD-PROOF-398
#[test]
fn a_revision_is_marked_when_anything_but_the_results_file_changed() {
    let head = "0123456789abcdef0123456789abcdef01234567\n";
    let of = |status: &str| revision(head, status, Some("gym/card-year/RESULTS.md")).unwrap();
    assert_eq!(of(""), "0123456789ab");
    assert_eq!(of(" M gym/card-year/RESULTS.md\0"), "0123456789ab");
    assert_eq!(of("?? gym/card-year/RESULTS.md\0"), "0123456789ab");
    assert_eq!(of(" M gym/card-year/RESULTS.md\0 M a b\0"), "0123456789ab+");
    // A renamed file is followed by its old name.
    assert_eq!(of("R  gym/card-year/RESULTS.md\0src/lib.rs\0"), "0123456789ab+");
    assert_eq!(revision(head, " M gym/card-year/RESULTS.md\0", None).unwrap(), "0123456789ab+");
    assert_eq!(revision("fatal: x", "", None), None);
}

// @spec NC-GYM-CARD-PROOF-398
#[test]
fn the_platform_of_this_machine_can_be_read_for_a_relative_and_for_a_linked_directory() {
    let dir = scratch("platform");
    let platform = Platform::read(&dir, &dir.join("RESULTS.md")).unwrap();
    assert!(!platform.kernel.is_empty() && !platform.kernel.ends_with('\n') && !platform.cpu.is_empty() && platform.memory_kb > 0);
    assert_eq!(platform.debug, cfg!(debug_assertions));
    assert_eq!(platform.tree_revision.trim_end_matches('+').len(), 12);
    let cores = std::fs::read_to_string("/proc/cpuinfo").unwrap().lines().filter(|l| l.starts_with("processor")).count();
    assert_eq!(platform.cores as usize, cores);
    assert_eq!(platform.program_revision, carried_revision(option_env!("CARD_YEAR_REVISION")));
    assert_eq!(platform.compiler.as_deref(), option_env!("CARD_YEAR_COMPILER"));
    std::os::unix::fs::symlink(&dir, dir.join("link")).unwrap();
    assert_eq!(Platform::read(&dir.join("link"), &dir.join("RESULTS.md")).unwrap(), platform);
    // Unit tests run in the package's directory.
    assert!(!Platform::read(Path::new("src"), Path::new("RESULTS.md")).unwrap().file_system.is_empty());
    // A mount point with a space is written with an escape.
    let mounts = "/dev/a / ext4 rw 0 0\n/dev/b /a\\040b xfs rw 0 0\n";
    assert_eq!(file_system(mounts, Path::new("/a b/c")).as_deref(), Some("xfs"));
}

// The number a function hands to the kernel is what counts.
// @spec NC-GYM-CARD-PROOF-388, NC-GYM-CARD-PROOF-755
#[test]
fn the_probe_asks_the_kernel_for_clock_4_which_is_the_raw_one_and_for_clock_1_which_is_adjusted() {
    let text = std::fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join("src/proof/probe.rs")).unwrap();
    for (function, clock, number) in [("monotonic_raw_ns", "CLOCK_MONOTONIC_RAW", 4), ("monotonic_adjusted_ns", "CLOCK_MONOTONIC", 1)] {
        assert!(text.contains(&format!("\nconst {clock}: i32 = {number};\n")), "no constant {clock}");
        assert!(text.contains(&format!("\npub fn {function}() -> u64 {{\n    clock_ns({clock})\n}}\n")), "{function} reads another clock");
    }
    assert!(text.contains("clock_gettime(clock, &mut time)"));
}
