// lane: proof-kill
//! The evidence file's form, the arguments of a life, and what a life passes on.

use super::super::plan::{Cut, Kill, KillClass, KillIndex, PlanTopology, Tail};
use super::super::probe::toy;
use super::*;

fn plan(kill: Option<Kill>) -> Plan {
    Plan { kill, topology: PlanTopology { partition: vec![2, 1], batch: 7, ring: 2, verify: true }, tail: Tail { egress: 3, dlq: 4, fill_seed: 5 } }
}

fn args(dir: &Path) -> LifeArgs {
    LifeArgs {
        dir: dir.to_path_buf(),
        life: None,
        plan: plan(None),
        evidence: None,
        pause_at: None,
        stop_at_epoch: None,
        apply_rules: None,
        unchecked_change: false,
        check_invariants: false,
        keep_images: None,
        raw: false,
        life_record: None,
    }
}

// @spec NC-GYM-CARD-PROOF-073
#[test]
fn the_evidence_file_has_one_line_per_field_with_a_tab_and_a_dash_where_a_field_does_not_apply() {
    let dir = toy::scratch("evidence-text");
    let torn = Evidence {
        phase: Phase::Commit,
        epoch_id: 17,
        ordinal: 9,
        call: "header".into(),
        file: "sp.a".into(),
        write: Some((0, 4096, 57)),
        calls: None,
    };
    assert_eq!(torn.to_text(), "phase\tcommit\nepoch\t17\nordinal\t9\ncall\theader\nfile\tsp.a\noffset\t0\nlength\t4096\nwritten\t57\ncalls\t-\n");
    let after = Evidence { phase: Phase::After, epoch_id: 0, ordinal: 10, call: "pull".into(), file: "ingress.bin".into(), write: None, calls: Some(10) };
    assert_eq!(after.to_text(), "phase\tafter\nepoch\t0\nordinal\t10\ncall\tpull\nfile\tingress.bin\noffset\t-\nlength\t-\nwritten\t-\ncalls\t10\n");
    for phase in [Phase::Commit, Phase::Restore, Phase::Source, Phase::Egress, Phase::Dlq, Phase::Tick, Phase::After] {
        let e = Evidence { phase, ..torn.clone() };
        std::fs::write(dir.join("life-0.tsv"), e.to_text()).unwrap();
        assert_eq!(Evidence::read(&dir.join("life-0.tsv")).unwrap(), Some(e));
    }
    assert_eq!(Evidence::read(&dir.join("life-1.tsv")).unwrap(), None);
    // Half a file is no evidence, and is not taken for a missing one either.
    std::fs::write(dir.join("life-0.tsv"), &torn.to_text()[..40]).unwrap();
    assert!(Evidence::read(&dir.join("life-0.tsv")).is_err());
}

fn split(options: &Options) -> &[usize] {
    options.topology.partition.as_deref().unwrap()
}

/// Remembers how it was asked to run.
#[derive(Default)]
struct FakeRunner(Vec<String>);

impl Runner for FakeRunner {
    fn run_directory(&mut self, _: &Path, options: &Options, probe: ProbeOptions) -> Result<CommandEnd, ProofError> {
        self.0.push(format!("run_directory {:?} {:?} {:?} {:?} {}", split(options), probe.life, probe.kill, probe.pause_at, probe.check_invariants));
        Ok(CommandEnd::default())
    }
    fn start(&mut self, _: &Path, options: &Options, expected: &Expected, probe: ProbeOptions) -> Result<CommandEnd, ProofError> {
        self.0.push(format!("start {:?} {:?} {expected:?} {:?} {:?} {:?} {}", split(options), options.stop_at_epoch, probe.life, probe.keep_images, probe.pause_at, probe.check_invariants));
        Ok(CommandEnd::default())
    }
    fn raw(&mut self, _: &Path, options: &Options, probe: ProbeOptions) -> Result<CommandEnd, ProofError> {
        self.0.push(format!("raw {:?} {:?} {:?} {:?} {}", split(options), options.stop_at_epoch, probe.life, probe.pause_at, probe.check_invariants));
        Ok(CommandEnd::default())
    }
}

// @spec NC-GYM-CARD-PROOF-543, NC-GYM-CARD-PROOF-544
#[test]
fn a_life_that_stops_at_an_epoch_calls_start_with_that_epoch_and_with_no_expected_value() {
    let dir = toy::scratch("stop-at");
    let mut runner = FakeRunner::default();
    let stop = LifeArgs { stop_at_epoch: Some(14), keep_images: Some(EpochSelection::All), pause_at: Some(9), check_invariants: true, ..args(&dir) };
    assert_eq!(carry_out(&stop, &mut runner).unwrap(), CommandEnd::default());
    assert_eq!(runner.0, ["start [2, 1] Some(14) Expected { last_epoch: None, egress_records: None, dead_letters: None } None Some(All) Some(9) true"]);
}

// @spec NC-GYM-CARD-PROOF-543
#[test]
fn a_life_runs_the_whole_directory_unless_it_is_raw_or_stops_at_an_epoch() {
    let dir = toy::scratch("runner");
    let mut runner = FakeRunner::default();
    let kill = Kill { class: KillClass::Source, epoch_id: 1, index: KillIndex::At(3), cut: Cut::Whole };
    carry_out(&LifeArgs { plan: plan(Some(kill)), life: Some(2), evidence: Some(dir.join("life-2.tsv")), check_invariants: true, ..args(&dir) }, &mut runner).unwrap();
    carry_out(&LifeArgs { raw: true, stop_at_epoch: Some(3), pause_at: Some(4), ..args(&dir) }, &mut runner).unwrap();
    assert_eq!(runner.0, [format!("run_directory [2, 1] Some(2) {:?} None true", Some((kill, dir.join("life-2.tsv")))), "raw [2, 1] Some(3) None Some(4) false".into()]);
    // A kill without a place for its evidence could not be told from one that never landed.
    assert_eq!(carry_out(&LifeArgs { plan: plan(Some(kill)), ..args(&dir) }, &mut runner).unwrap_err().exit, 64);
    assert_eq!(runner.0.len(), 2);
}

// @spec NC-GYM-CARD-PROOF-543
#[test]
fn the_arguments_of_a_life_are_read_back_as_they_were_written() {
    let kill = Kill { class: KillClass::Commit, epoch_id: 17, index: KillIndex::At(9), cut: Cut::Drawn(115) };
    let full = LifeArgs {
        life: Some(3),
        plan: plan(Some(kill)),
        evidence: Some("k/life-3.tsv".into()),
        pause_at: Some(12),
        stop_at_epoch: Some(4),
        check_invariants: true,
        keep_images: Some(EpochSelection::Ids(vec![1, 15])),
        raw: true,
        life_record: Some("k/life-3.txt".into()),
        ..args(Path::new("k/killed"))
    };
    for life in [args(Path::new("d")), full] {
        assert_eq!(LifeArgs::parse(&life.to_args()).unwrap(), life);
    }
    let finish = plan(None).to_string();
    let good = ["d", "--plan", &finish];
    for bad in [&["--stop-at-epoch"][..], &["--stop-at-epoch", "x"], &["--unknown"], &["second"], &["--life", "1", "--life", "1"], &["--plan", &finish]] {
        let bad: Vec<String> = good.iter().chain(bad).map(|s| s.to_string()).collect();
        assert_eq!(LifeArgs::parse(&bad).unwrap_err().exit, 64, "{bad:?}");
    }
    for bad in [&[][..], &["d"], &["--plan", &finish]] {
        let bad: Vec<String> = bad.iter().map(|s| s.to_string()).collect();
        assert_eq!(LifeArgs::parse(&bad).unwrap_err().exit, 64, "{bad:?}");
    }
}
