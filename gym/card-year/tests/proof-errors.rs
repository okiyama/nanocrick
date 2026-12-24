// lane: proof-errors
//! `attack errors` (`proof-design.md` §6.6): the files that fail (`files.rs`), the plan (`plan.rs`), the requirements and
//! the programs that break them (`defects.rs`), the real adapters (`real.rs`), B-072 (`unsynced.rs`), and the suite.

#[path = "proof-errors/defects.rs"]
mod defects;
#[path = "proof-errors/files.rs"]
mod files;
#[path = "proof-errors/plan.rs"]
mod plan;
#[path = "proof-errors/real.rs"]
mod real;
#[path = "proof-errors/unsynced.rs"]
mod unsynced;

use nanocrick::WireRecord;
use nc_abi::bytemuck;
use nc_dst::scenario::HANG_LIMIT;
use nc_gym_card::proof::errors::cases::{reference, stream_fixture, Reference};
use nc_gym_card::proof::errors::judge::ASSERTIONS;
use nc_gym_card::proof::errors::{errors, Engine};
use nc_gym_card::proof::fixtures::make;
use nc_gym_card::proof::sim::runner::SweepStream;
use nc_gym_card::proof::sim::tally::CaseResult;
use nc_gym_card::proof::{Scale, Suite, SuiteContext, SuiteReport};
use std::path::{Path, PathBuf};
use std::sync::OnceLock;

const SCALES: [Scale; 3] = [Scale::Fast, Scale::Release, Scale::Long];

fn scratch(name: &str) -> PathBuf {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("proof-errors-{name}"));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

fn context(name: &str, scale: Scale) -> SuiteContext {
    SuiteContext { scale, binary: PathBuf::from(env!("CARGO_BIN_EXE_card-year")), scratch: scratch(name), case: None }
}

/// A stream of the suite and its runs without errors.
struct Made {
    stream: SweepStream,
    reference: Reference,
}

fn load(name: &str) -> SweepStream {
    let fixture = stream_fixture(name).unwrap_or_else(|| panic!("the suite knows no stream {name}"));
    let dir = scratch(&format!("stream-{name}"));
    let manifest = make(&fixture, &dir).unwrap();
    let bytes = std::fs::read(dir.join("ingress.bin")).unwrap();
    let records: Vec<WireRecord> = bytes.chunks_exact(128).map(bytemuck::pod_read_unaligned).collect();
    SweepStream::new(name, manifest, records.into()).unwrap()
}

/// `hostile-short`, made once.
fn made() -> &'static Made {
    static MADE: OnceLock<Made> = OnceLock::new();
    MADE.get_or_init(|| {
        let stream = load("hostile-short");
        let reference = reference(&stream, &Engine, HANG_LIMIT).unwrap();
        Made { stream, reference }
    })
}

/// The assertions a case failed.
fn failed(result: &CaseResult) -> Vec<&'static str> {
    result.checks.iter().filter(|c| !c.holds).map(|c| c.name).collect()
}

fn fast_report() -> &'static SuiteReport {
    static REPORT: OnceLock<SuiteReport> = OnceLock::new();
    REPORT.get_or_init(|| errors(&context("suite", Scale::Fast)).unwrap())
}

// @spec NC-GYM-CARD-PROOF-935, NC-GYM-CARD-PROOF-937, NC-GYM-CARD-PROOF-1115
#[test]
fn the_suite_passes_at_the_scale_fast_and_makes_every_assertion() {
    let report = fast_report();
    assert!(report.passed(), "{}", report.render());
    let mut made: Vec<&str> = report.assertions.iter().filter(|(_, a)| a.evaluated > 0).map(|(name, _)| name.as_str()).collect();
    let mut all = ASSERTIONS.to_vec();
    made.sort_unstable();
    all.sort_unstable();
    assert_eq!(made, all);
}

// @spec NC-GYM-CARD-PROOF-949, NC-GYM-CARD-PROOF-945, NC-GYM-CARD-PROOF-1119
#[test]
fn the_report_prints_both_splits_the_cases_with_an_image_and_what_shows_b_072() {
    let text = fast_report().render();
    for split in ["one stage", "several stages", "works again", "keeps failing"] {
        for fault in ["egress-push short", "dlq-sync late", "rename full", "open-read io"] {
            assert!(text.lines().any(|l| l.contains(&format!("fault {fault}, {split}: ")) && l.contains("planned") && l.contains("landed")), "{fault}, {split}: {text}");
        }
    }
    assert!(text.lines().any(|l| l.contains("cases left a valid image")), "{text}");
    for way in ["failed-sync", "kill"] {
        assert!(text.contains(&format!("hostile-short:unsynced-image:{way}: shows B-072 of BREAKS.md")), "{text}");
    }
}

// @spec NC-GYM-CARD-PROOF-954
#[test]
fn one_case_can_be_run_by_its_id_and_an_unknown_one_is_a_usage_error() {
    let with = |case: &str| SuiteContext { case: Some(case.to_owned()), ..context("one-case", Scale::Fast) };
    let report = errors(&with("hostile-short:unsynced-image:kill")).unwrap();
    assert!(report.passed() && report.single_case && report.cases_passed == 1, "{}", report.render());
    let error = errors(&with("hostile-short:no-such-case")).unwrap_err();
    assert_eq!(error.exit, 64, "{error}");
}

// @spec NC-GYM-CARD-PROOF-936
#[test]
#[ignore = "scale release"]
fn scale_release_the_suite_passes() {
    let report = errors(&context("suite-release", Scale::Release)).unwrap();
    assert!(report.passed(), "{}", report.render());
}

// @spec NC-GYM-CARD-PROOF-936, NC-GYM-CARD-PROOF-941
#[test]
#[ignore = "scale long"]
fn scale_long_the_suite_passes() {
    let report = errors(&context("suite-long", Scale::Long)).unwrap();
    assert!(report.passed(), "{}", report.render());
}

// @spec NC-GYM-CARD-PROOF-410
#[test]
fn errors_is_a_suite_of_attack_all() {
    assert!(Suite::ALL_IN_PROCESS.contains(&Suite::Errors));
    assert_eq!(Suite::from_name("errors"), Some(Suite::Errors));
}

// @spec NC-GYM-CARD-PROOF-1110
#[test]
fn the_design_names_a_defective_subject_for_every_assertion() {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../docs/intent/gym/card-year/proof/proof-design.md");
    let design = std::fs::read_to_string(path).unwrap();
    let table = design.split("**The suite must be able to fail.**").nth(1).unwrap().split("\n## ").next().unwrap();
    let mut rows: Vec<&str> = table.lines().filter_map(|l| l.strip_prefix("| `")?.split('`').next()).collect();
    let mut all = ASSERTIONS.to_vec();
    rows.sort_unstable();
    all.sort_unstable();
    assert_eq!(rows, all);
}

// @spec NC-GYM-CARD-PROOF-407
#[test]
fn breaks_md_names_both_cases_of_b_072_in_its_entry() {
    let text = std::fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join("BREAKS.md")).unwrap();
    let entry = text.split("\n## ").find(|e| e.starts_with("B-072 ")).expect("the entry B-072");
    assert!(entry.contains("\n- Class: engine\n") && entry.contains("\n- Status: open"), "{entry}");
    for way in ["failed-sync", "kill"] {
        assert!(entry.contains(&format!("hostile-short:unsynced-image:{way}`")), "{way}: {entry}");
    }
    assert!(entry.contains("shows B-072 of BREAKS.md"), "{entry}");
}
