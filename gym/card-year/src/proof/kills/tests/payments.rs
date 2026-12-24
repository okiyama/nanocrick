// lane: proof-kill
//! What the suite `kills` demands at rules version 2: floors, the kills aimed at a payment and the comparison at every
//! barrier, each held against a subject with the defect it is there for (`proof-design.md` §5.5).

use super::super::super::compare::payments::{payment_cases, PaymentCase};
use super::super::super::epochs::{Epochs, EpochsWriter};
use super::super::super::image::{self, Image};
use super::super::super::predict::{model, predict, Prediction};
use super::super::aimed::{all_landed, plans, statement_held, values_held, Aimed, AIMED, ALL_LANDED, FIELDS, STATEMENT, VALUES};
use super::super::floors::{self, floor, Landings, MEASURED, PLACES};
use super::super::roots::{every_barrier, state_root, EVERY_BARRIER};
use super::*;
use crate::run::files;
use crate::wire::{field, SlotKind};
use crate::world::Manifest;
use nanocrick::SavepointHeader;
use nc_gym_card_oracle::DeadLetter;
use std::path::PathBuf;

const SCALES: [Scale; 3] = [Scale::Fast, Scale::Release, Scale::Long];

// ---------------------------------------------------------------- floors

fn case(stream: &'static str, schedule: Schedule) -> KillCase {
    KillCase { stream, schedule }
}

/// A run with this many kills in each place, all of them with plans of the class `commit`: only the evidence tells the place.
fn kills_in(counts: [u64; 6]) -> KillRun {
    let lives = PLACES.iter().zip(counts).flat_map(|((phase, _), n)| (0..n).map(|_| life("Commit:3:2:-", KillClass::Commit, *phase, None, 2, 1)));
    run(lives.collect())
}

/// The verdict of the suite when these kills landed, and nothing else is wrong.
fn verdict(scale: Scale, landings: &Landings) -> (bool, Vec<String>) {
    let mut report = SuiteReport { cases_passed: 1, ..SuiteReport::new(Suite::Kills, scale) };
    floors::judge(&mut report, landings);
    (report.passed_with(&[]), report.failures)
}

fn counted(version_1: [u64; 6], version_2: [u64; 6]) -> Landings {
    let mut landings = Landings::default();
    landings.add(&case("short", Schedule::Seeded { seed: 15, kills: 25 }), &kills_in(version_1));
    landings.add(&case("hostile-payments", Schedule::Seeded { seed: 616, kills: 25 }), &kills_in(version_2));
    landings
}

// @spec NC-GYM-CARD-PROOF-900, NC-GYM-CARD-PROOF-914
#[test]
fn a_suite_whose_kills_of_version_2_all_landed_in_commits_fails_and_names_that_version_and_every_other_phase() {
    for scale in SCALES {
        let enough: [u64; 6] = std::array::from_fn(|place| floor(1, place, scale).max(floor(2, place, scale)));
        assert_eq!(verdict(scale, &counted(enough, enough)), (true, vec![]));
        let total = enough.iter().sum();
        let (passed, failures) = verdict(scale, &counted(enough, [total, 0, 0, 0, 0, 0]));
        assert!(!passed);
        assert_eq!(failures.len(), 5, "{failures:?}");
        for (_, place) in &PLACES[1..] {
            assert!(failures.iter().any(|f| f.contains(&floors::name(2, place))), "{place}: {failures:?}");
        }
    }
}

// @spec NC-GYM-CARD-PROOF-900
#[test]
fn a_version_and_phase_that_misses_its_floor_by_one_kill_fails_the_suite_by_its_name_and_one_that_meets_it_does_not() {
    for scale in SCALES {
        let exact = [1, 2].map(|version| std::array::from_fn(|place| floor(version, place, scale)));
        assert_eq!(verdict(scale, &counted(exact[0], exact[1])), (true, vec![]));
        for (version, place) in (0..2).flat_map(|v| (0..6).map(move |p| (v, p))) {
            let mut short = exact;
            short[version][place] -= 1;
            let (passed, failures) = verdict(scale, &counted(short[0], short[1]));
            assert!(!passed && failures.len() == 1, "{failures:?}");
            assert!(failures[0].contains(&floors::name(version as u32 + 1, PLACES[place].1)), "{failures:?}");
        }
    }
}

// @spec NC-GYM-CARD-PROOF-901
#[test]
fn a_floor_is_half_of_the_measured_number_and_at_least_1() {
    for (v, s, p) in (0..2).flat_map(|v| (0..3).flat_map(move |s| (0..6).map(move |p| (v, s, p)))) {
        // `long` contains every case of `release` and has its floors.
        let measured = MEASURED[v][s.min(1)][p];
        assert!(measured > 0, "version {}, {:?}, {}: nothing was measured", v + 1, SCALES[s], PLACES[p].1);
        assert_eq!(floor(v as u32 + 1, p, SCALES[s]), (measured / 2).max(1));
        assert!(s == 0 || measured > MEASURED[v][0][p], "`release` runs every case of `fast` and more schedules");
    }
}

// @spec NC-GYM-CARD-PROOF-902
#[test]
fn a_kill_counts_for_its_phase_and_version_and_one_after_a_commit_or_aimed_at_a_payment_counts_nowhere() {
    let mut landings = Landings::default();
    landings.add(&case("golden", Schedule::Survivor0), &kills_in([1, 2, 3, 4, 5, 6]));
    landings.add(&case("P21", Schedule::Survivor0), &kills_in([6, 5, 4, 3, 2, 1]));
    landings.add(&case("year", Schedule::Seeded { seed: 716, kills: 100 }), &kills_in([1; 6]));
    landings.add(&case("hostile-payments", Schedule::DeadLetters), &kills_in([0, 0, 0, 0, 9, 0]));
    let want = Landings([[1, 2, 3, 4, 5, 6], [7, 6, 5, 4, 12, 2]]);
    assert_eq!(landings, want);
    for (stream, schedule) in [("P1", Schedule::Aimed), ("P2", Schedule::Aimed), ("P21", Schedule::Aimed), ("P2", Schedule::Uncredited)] {
        landings.add(&case(stream, schedule), &kills_in([9; 6]));
    }
    let after = |class| life("Commit:3:after:-", class, Phase::After, Some(CommitKind::Cached), 3, 1);
    let mut not_landed = life("Tick:3:57:-", KillClass::Tick, Phase::Tick, None, 2, 1);
    not_landed.0.evidence = None;
    landings.add(&case("payments", Schedule::Survivor0), &run(vec![after(KillClass::Commit), after(KillClass::Restore), not_landed, finishing()]));
    assert_eq!(landings, want);
}

// @spec NC-GYM-CARD-PROOF-903, NC-GYM-CARD-PROOF-900
#[test]
fn the_number_and_the_floor_of_each_version_and_phase_are_printed_and_a_single_case_has_no_floor() {
    let landings = Landings([[11, 12, 13, 14, 15, 16], [21, 22, 23, 24, 25, 26]]);
    for single_case in [false, true] {
        let mut report = SuiteReport { single_case, cases_passed: 1, ..SuiteReport::new(Suite::Kills, Scale::Fast) };
        floors::judge(&mut report, &landings);
        for (version, (_, place)) in [1u32, 2].into_iter().flat_map(|v| PLACES.iter().map(move |p| (v, p))) {
            let at = PLACES.iter().position(|p| p.1 == *place).unwrap();
            let landed = landings.0[version as usize - 1][at];
            let floor = if single_case { "no floor for a single case".to_owned() } else { format!("floor {}", floor(version, at, Scale::Fast)) };
            let line = format!("rules version {version}, phase {place}: {landed} landed, {floor}");
            assert!(report.notes.contains(&line), "{line}: {:?}", report.notes);
        }
    }
    let mut none = SuiteReport { single_case: true, cases_passed: 1, ..SuiteReport::new(Suite::Kills, Scale::Fast) };
    floors::judge(&mut none, &Landings::default());
    assert!(none.passed_with(&[]) && none.failures.is_empty(), "{none:?}");
}

// ---------------------------------------------------------------- the cases and their plans

fn ids(scale: Scale) -> BTreeSet<String> {
    cases(scale).iter().map(KillCase::id).collect()
}

// @spec NC-GYM-CARD-PROOF-904, NC-GYM-CARD-PROOF-905, NC-GYM-CARD-PROOF-1103
#[test]
fn every_scale_has_the_run_over_dead_letters_the_aimed_runs_and_a_survivor_0_run_over_each_payment_case() {
    for scale in SCALES {
        let ids = ids(scale);
        for id in ["hostile-payments-dead-letters", "P1-aimed", "P2-aimed", "P21-aimed", "P1-survivor-0", "P2-survivor-0", "P21-survivor-0"] {
            assert!(ids.contains(id), "{scale:?}: {id}");
        }
        assert_eq!(ids.iter().filter(|id| id.ends_with("-aimed") || id.ends_with("-dead-letters")).count(), 4);
    }
}

/// Garbage before every life, and the partitions in turn.
fn check_topology_and_tails(plans: &[Plan]) {
    let partitions = [vec![3], vec![2, 1], vec![1, 2], vec![1, 1, 1]];
    for (j, plan) in plans.iter().enumerate() {
        assert_eq!(plan.topology, PlanTopology { partition: partitions[j % 4].clone(), ..PlanTopology::default() }, "life {j}");
        assert_eq!((plan.tail.egress, plan.tail.dlq), (200, 100), "life {j}");
    }
}

// @spec NC-GYM-CARD-PROOF-904
#[test]
fn the_plans_over_dead_letters_kill_in_the_middle_of_the_last_one_of_each_interval_that_has_one() {
    let dead = |position| (position, DeadLetter { reason: 11, op_index: 0 });
    // Epoch ids with a gap. Interval 1 has two dead letters, 2 none, 3 one; the last lies after the last barrier.
    let barriers = [(10, 1), (20, 2), (30, 5)].map(|(position, epoch_id)| Barrier { position, epoch_id }).to_vec();
    let stream = Prediction { barriers, dead_letters: vec![dead(3), dead(9), dead(22), dead(31)], records: 33, ..Prediction::default() };
    let made = dead_letter_plans(&stream);
    let kills: Vec<Kill> = made.iter().map(|p| p.kill.expect("a kill")).collect();
    assert_eq!(kills, [parse_kill("Dlq:1:1:64"), parse_kill("Dlq:5:2:64")]);
    check_topology_and_tails(&made);
}

/// The stream of a payment case in a directory.
fn written(name: &str, stream: &str) -> (PathBuf, PaymentCase) {
    let dir = toy::scratch(name).join("stream");
    let case = payment_cases().into_iter().find(|c| c.id == stream).unwrap();
    case.stream.write(&dir, "aimed").unwrap();
    (dir, case)
}

fn predicted(dir: &Path) -> Prediction {
    predict(&mut model(&Manifest::read(&dir.join(files::MANIFEST)).unwrap()).unwrap(), &dir.join(files::INGRESS)).unwrap()
}

/// The list of `proof-design.md` §5.5, written out. `at` are the last TICK of the first interval, its CHECKPOINT and
/// the first TICK of the second.
fn listed(first: u64, at: (Option<u64>, u64, u64)) -> Vec<Kill> {
    let mut list = vec![format!("Commit:{first}:4:224")];
    list.extend(at.0.map(|tick| format!("Tick:{first}:{tick}:-")));
    list.push(format!("Source:{first}:{}:-", at.1));
    let both = |g: u64| {
        let commit = (0..=10).map(move |call| format!("Commit:{g}:{call}:-"));
        let restore = (0..=16).map(move |call| format!("Restore:{g}:{call}:-"));
        commit.chain(restore).chain([format!("Restore:{g}:after:-")])
    };
    list.extend(both(first));
    list.push(format!("Tick:{}:{}:-", first + 1, at.2));
    list.extend(both(first + 1));
    list.iter().map(|kill| parse_kill(kill)).collect()
}

// @spec NC-GYM-CARD-PROOF-905
#[test]
fn the_aimed_plans_are_the_list_of_the_design_over_each_of_the_three_payment_cases() {
    // In P2 the payment stands between the TICK and the CHECKPOINT, in P1 before both.
    let places = [("P1", 25, (Some(607), 608, 609), 62), ("P2", 25, (Some(606), 608, 609), 62), ("P21", 12, (None, 235, 236), 61)];
    for (aimed, (stream, first, at, kills)) in AIMED.iter().zip(places) {
        assert_eq!((aimed.stream, aimed.first), (stream, first));
        let (dir, _) = written(&format!("aimed-plans-{stream}"), stream);
        let made = plans(aimed, &predicted(&dir));
        assert_eq!(made.iter().map(|p| p.kill.expect("a kill")).collect::<Vec<_>>(), listed(first, at), "{stream}");
        assert_eq!(made.len(), kills, "{stream}");
        check_topology_and_tails(&made);
    }
}

// ---------------------------------------------------------------- the kills that landed

/// The names of the calls of a rewrite over a table of one page, up to the header write.
const REWRITE: [&str; 11] = ["sync", "sync", "exists", "open", "set_len", "set_len", "write_at", "start_writeback", "write_at", "sync_data", "header"];

/// The lives of a sound aimed run, as the probe shows them.
fn aimed_lives(aimed: &Aimed) -> Vec<(LifeRecord, u64)> {
    let g = aimed.first;
    let seen = |phase, epoch_id, ordinal, call: &str| {
        let (mut record, dlq) = life("Commit:1:2:-", None, phase, None, g, 0);
        record.evidence = Some(Evidence { phase, epoch_id, ordinal, call: call.into(), file: "-".into(), write: None, calls: None });
        (record, dlq)
    };
    let both = |g: u64| {
        let commit = REWRITE.iter().zip(0..).map(move |(call, n)| seen(Phase::Commit, g, n, call));
        let restore = (0..17).map(move |n| seen(Phase::Restore, 0, n, "x"));
        let mut after = seen(Phase::After, g, 17, "pull");
        after.0.evidence.as_mut().unwrap().calls = Some(17);
        commit.chain(restore).chain([after]).collect::<Vec<_>>()
    };
    let mut torn = seen(Phase::Commit, g, 4, "write_at");
    torn.0.evidence.as_mut().unwrap().write = Some((4_096, 4_096, 224));
    let mut lives = vec![torn];
    if aimed.ticks {
        lives.push(seen(Phase::Tick, g - 1, 606, "on_tick"));
    }
    lives.push(seen(Phase::Source, g - 1, 608, "pull"));
    lives.extend(both(g));
    lives.push(seen(Phase::Tick, g, 609, "on_tick"));
    lives.extend(both(g + 1));
    lives.push(finishing());
    lives
}

// @spec NC-GYM-CARD-PROOF-906, NC-GYM-CARD-PROOF-1100, NC-GYM-CARD-PROOF-914
#[test]
fn an_aimed_run_without_one_of_its_kills_or_with_one_call_more_in_a_restore_fails_and_names_what_is_missing() {
    for aimed in &AIMED {
        let sound = aimed_lives(aimed);
        let found = |lives: Vec<(LifeRecord, u64)>| all_landed(aimed, &run(lives));
        assert_eq!(found(sound.clone()), Checked { assertion: ALL_LANDED, failure: None }, "{}", aimed.stream);
        // Whichever kill is missing, the tick and the torn write among them.
        for missing in 0..sound.len() - 1 {
            let mut lives = sound.clone();
            lives.remove(missing);
            assert!(found(lives).failure.is_some(), "{}: without kill {missing}", aimed.stream);
        }
        // One that did not land, and two in the wrong order.
        let mut lives = sound.clone();
        lives[5].0.evidence = None;
        assert!(found(lives).failure.is_some());
        let mut lives = sound.clone();
        lives.swap(5, 6);
        assert!(found(lives).failure.is_some());
        // What is named: the epoch and the call.
        let start = 2 + usize::from(aimed.ticks);
        let mut lives = sound.clone();
        lives.remove(start + 7);
        let why = found(lives).failure.unwrap();
        assert!(why.contains(&format!("epoch {}", aimed.first)) && why.contains("call 7"), "{why}");
        let mut lives = sound.clone();
        lives.remove(start + 11 + 9);
        let why = found(lives).failure.unwrap();
        assert!(why.contains(&format!("epoch {}", aimed.first)) && why.contains("restore") && why.contains("call 9"), "{why}");
        // An engine whose restore makes one call more, and one whose header write comes one call later.
        for epoch in 0..2 {
            let mut lives = sound.clone();
            let after = start + 28 + epoch * 30;
            let seen = lives[after].0.evidence.as_mut().unwrap();
            assert_eq!(seen.phase, Phase::After);
            (seen.ordinal, seen.calls) = (18, Some(18));
            let why = found(lives).failure.unwrap();
            assert!(why.contains(&format!("epoch {}", aimed.first + epoch as u64)) && why.contains("18"), "{why}");
            let mut lives = sound.clone();
            lives[start + 10 + epoch * 30].0.evidence.as_mut().unwrap().call = "sync_data".into();
            assert!(found(lives).failure.is_some());
        }
        let mut lives = sound.clone();
        lives[0].0.evidence.as_mut().unwrap().write = Some((4_096, 4_096, 4_096));
        assert!(found(lives).failure.is_some(), "the first write was not torn");
    }
}

// ---------------------------------------------------------------- the stated values

fn read(image: &Image, slot: u32, kind: SlotKind, name: &str) -> i128 {
    field(kind, name, 2).unwrap().read(image.slot(slot))
}

fn change(image: &mut Image, slot: u32, kind: SlotKind, name: &str, value: i128) {
    let at = slot as usize * 64;
    let bytes: &mut [u8; 64] = (&mut image.slots[at..at + 64]).try_into().unwrap();
    field(kind, name, 2).unwrap().write(bytes, value);
}

/// The oracle's tables of a payment case, by epoch.
fn oracle_images(name: &str, stream: &str) -> Vec<Image> {
    let (dir, case) = written(&format!("{name}-{stream}"), stream);
    let mut model = model(&Manifest::read(&dir.join(files::MANIFEST)).unwrap()).unwrap();
    let mut images = vec![];
    for record in &case.stream.records {
        if model.push(crate::wire::record::to_bytes(record)).checkpoint {
            let header = SavepointHeader { epoch_id: record.sequence_id, ..nc_abi::bytemuck::Zeroable::zeroed() };
            images.push(Image { header, slots: model.slots() });
        }
    }
    images
}

/// The values are written by hand, so the oracle is held to them too.
// @spec NC-GYM-CARD-PROOF-907
#[test]
fn the_oracle_has_the_stated_values_in_both_aimed_epochs_and_a_change_of_any_of_the_five_fields_is_named() {
    for aimed in &AIMED {
        let images = oracle_images("oracle-values", aimed.stream);
        for image in &images {
            let checked = values_held(aimed, image);
            let id = image.header.epoch_id;
            if ![aimed.first, aimed.first + 1].contains(&id) {
                assert_eq!(checked, None, "nothing is stated for epoch {id}");
                continue;
            }
            assert_eq!(checked, Some(Checked { assertion: VALUES, failure: None }), "{} {id}", aimed.stream);
            for name in FIELDS {
                let mut wrong = image.clone();
                let value = read(image, 3, SlotKind::Ledger, name);
                change(&mut wrong, 3, SlotKind::Ledger, name, if name == "past_due" { 1 - value } else { value + 1 });
                let why = values_held(aimed, &wrong).unwrap().failure.unwrap_or_else(|| panic!("{} {id}: {name}", aimed.stream));
                assert!(why.contains(name) && why.contains(&format!("epoch {id}")), "{why}");
            }
        }
    }
}

// @spec NC-GYM-CARD-PROOF-908, NC-GYM-CARD-PROOF-914
#[test]
fn a_statement_1_with_the_payment_twice_or_not_at_all_or_with_the_other_mark_is_named_by_its_field() {
    for aimed in &AIMED {
        let last = oracle_images("oracle-statement", aimed.stream).pop().unwrap();
        assert_eq!(statement_held(aimed, &last), Checked { assertion: STATEMENT, failure: None }, "{}", aimed.stream);
        for (name, value) in [("payments", 5_000), ("payments", 0), ("new_balance", 25_000), ("new_balance", 30_000), ("flags", 1 - i128::from(aimed.flags))] {
            let mut wrong = last.clone();
            change(&mut wrong, 6, SlotKind::Statement, name, value);
            let why = statement_held(aimed, &wrong).failure.unwrap_or_else(|| panic!("{}: {name} {value}", aimed.stream));
            assert!(why.contains(name) && why.contains(&value.to_string()), "{why}");
        }
    }
}

// ---------------------------------------------------------------- a resumed life that credits wrongly

/// Writes an image back to its file with new hashes.
fn seal(path: &Path, image: &Image) {
    let table = nanocrick::StateTable::new(image.header.slot_count);
    table.load(&image.slots);
    let h = &image.header;
    let commit = nanocrick::savepoint::CommitHeader {
        epoch_id: h.epoch_id,
        ingress_record_offset: h.ingress_record_offset,
        egress_record_offset: h.egress_record_offset,
        dlq_record_offset: h.dlq_record_offset,
        barrier_timestamp_ns: h.barrier_timestamp_ns,
        slab_write_offset: h.slab_write_offset,
    };
    std::fs::write(path, nanocrick::savepoint::image(&table, h.profile_id, &commit)).unwrap();
}

/// Not a test: with `NC_LIFE_OF_A_PAYMENT` set, this test binary is one `card-year life`. With `NC_CREDITS` a number, the
/// life that installs the second aimed epoch credits the payment of the image it resumes from that many times.
#[test]
fn the_process_of_a_life_that_may_credit_a_payment_wrongly() {
    let Ok(args) = std::env::var("NC_LIFE_OF_A_PAYMENT") else { return };
    let args: Vec<String> = args.split_whitespace().skip(1).map(str::to_owned).collect();
    let args = super::super::super::life::LifeArgs::parse(&args).unwrap();
    let installs = args.plan.kill.is_some_and(|k| k.class == KillClass::Commit && k.index == KillIndex::At(10));
    let credits: Option<i128> = std::env::var("NC_CREDITS").ok().map(|n| n.parse().unwrap());
    if let (true, Some(credits), Some((path, mut image))) = (installs, credits, image::newest(&args.dir).unwrap()) {
        let waiting = read(&image, 3, SlotKind::Ledger, "payments_window");
        if waiting > 0 {
            change(&mut image, 3, SlotKind::Ledger, "payments_window", waiting * credits);
            seal(&path, &image);
        }
    }
    std::process::exit(super::super::super::life::life(&args));
}

/// A `card-year` whose lives are processes of this test binary. `after` is done in the directory of a life that finished.
fn binary(at: &Path, credits: Option<u32>, after: &str) -> PathBuf {
    use std::os::unix::fs::PermissionsExt;
    let path = at.join("card-year");
    let test = "proof::kills::tests::payments::the_process_of_a_life_that_may_credit_a_payment_wrongly";
    let own = std::env::current_exe().unwrap();
    let credits = credits.map_or(String::new(), |n| format!("NC_CREDITS={n} "));
    let script = format!(
        "#!/bin/sh\nNC_LIFE_OF_A_PAYMENT=\"$*\" {credits}'{}' --exact {test} --nocapture\ncode=$?\n[ $code -gt 128 ] && kill -$((code - 128)) $$\nif [ $code = 0 ]; then\ncd \"$2\"\n{after}\nfi\nexit $code\n",
        own.display()
    );
    std::fs::write(&path, script).unwrap();
    std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o755)).unwrap();
    path
}

fn suite(name: &str, id: &str, credits: Option<u32>) -> SuiteReport {
    let at = toy::scratch(name);
    let binary = binary(&at, credits, ":");
    kills(&SuiteContext { scale: Scale::Fast, binary, scratch: at, case: Some(id.into()) }).unwrap()
}

// @spec NC-GYM-CARD-PROOF-907, NC-GYM-CARD-PROOF-914
#[test]
fn a_resumed_life_that_credits_the_payment_twice_or_never_fails_the_aimed_case_by_name_beside_the_check_of_the_root() {
    std::thread::scope(|scope| {
        for id in ["P2-aimed", "P21-aimed"] {
            for (credits, found) in [(2, "found 5000"), (0, "found 0")] {
                scope.spawn(move || {
                    let report = suite(&format!("credits-{id}-{credits}"), id, Some(credits));
                    assert!(!report.passed(), "{}", report.render());
                    let named = |f: &&String| f.starts_with(id) && f.contains(VALUES) && f.contains("cycle_payments") && f.contains(found);
                    assert!(report.failures.iter().any(|f| named(&f)), "{}", report.render());
                    // The image that the life resumed from was sound at every kill before.
                    assert_eq!(report.assertions[VALUES].failed, 1);
                    assert!(report.failures.iter().any(|f| f.contains(assertion::SURVIVOR_HEADER)), "{}", report.render());
                });
            }
        }
    });
}

// ---------------------------------------------------------------- a finished aimed run

/// One aimed run over P2 whose `killed/` stays, and copies of it to damage.
struct Finished {
    at: PathBuf,
    run: KillRun,
}

const P2_AIMED: KillCase = KillCase { stream: "P2", schedule: Schedule::Aimed };

impl Finished {
    fn new(name: &str) -> Finished {
        let (stream, _) = written(name, "P2");
        let at = stream.parent().unwrap().to_owned();
        let spec = KillRunSpec {
            dir: at.join("case"),
            binary: binary(&at, None, ":"),
            kill: KillChoice::Plans(plans(&AIMED[1], &predicted(&stream))),
            check_invariants: false,
            scale: Some(Scale::Fast),
            stream,
        };
        let run = kill_run_of(&P2_AIMED, &spec).unwrap();
        assert_eq!(run.end, CommandEnd::default(), "{:?}", run.end);
        Finished { at, run }
    }
    /// What the suite says of the case when `killed/` was damaged in this way, and whether the directory stayed.
    fn judged(&self, name: &str, damage: impl FnOnce(&Path)) -> (SuiteReport, bool) {
        self.judged_run(name, self.run.clone(), damage)
    }
    fn judged_run(&self, name: &str, mut run: KillRun, damage: impl FnOnce(&Path)) -> (SuiteReport, bool) {
        let killed = self.at.join(name);
        std::fs::create_dir_all(&killed).unwrap();
        for file in std::fs::read_dir(self.at.join("case/killed")).unwrap().map(|e| e.unwrap()) {
            std::fs::copy(file.path(), killed.join(file.file_name())).unwrap();
        }
        damage(&killed);
        hold(&P2_AIMED, &mut run, &killed);
        let mut report = SuiteReport { single_case: true, ..SuiteReport::new(Suite::Kills, Scale::Fast) };
        tally(&mut report, &P2_AIMED.id(), &run);
        (report, killed.exists())
    }
}

/// Rewrites one line of `epochs.tsv`, or leaves it out.
fn edit_epochs(dir: &Path, epoch_id: u64, edit: impl Fn(Vec<String>) -> Vec<Vec<String>>) {
    let path = dir.join("epochs.tsv");
    let text = std::fs::read_to_string(&path).unwrap();
    let mut out = String::new();
    let mut edited = false;
    for line in text.lines() {
        let fields: Vec<String> = line.split('\t').map(str::to_owned).collect();
        let lines = if !edited && fields[0] == "epoch" && fields[3] == epoch_id.to_string() {
            edited = true;
            edit(fields)
        } else {
            vec![fields]
        };
        lines.iter().for_each(|l| out += &(l.join("\t") + "\n"));
    }
    assert!(edited, "epoch {epoch_id} has a line");
    std::fs::write(path, out).unwrap();
}

fn other_digit(text: &str) -> String {
    let first = if text.starts_with('0') { "1" } else { "0" };
    format!("{first}{}", &text[1..])
}

// @spec NC-GYM-CARD-PROOF-908, NC-GYM-CARD-PROOF-909, NC-GYM-CARD-PROOF-910, NC-GYM-CARD-PROOF-914, NC-GYM-CARD-PROOF-1101, NC-GYM-CARD-PROOF-1104
#[test]
fn a_finished_aimed_run_passes_and_goes_and_with_any_damage_to_its_outputs_or_lines_it_fails_by_name_and_stays() {
    let finished = Finished::new("finished-aimed");
    let (sound, stays) = finished.judged("sound", |_| ());
    assert!(sound.passed_with(&[]) && !stays, "{}", sound.render());
    for (name, times) in [(VALUES, 49), (STATEMENT, 1), (ALL_LANDED, 1), (EVERY_BARRIER, 1), (assertion::KILLED_ORACLE, 1)] {
        assert_eq!((sound.assertions[name].evaluated, sound.assertions[name].failed), (times, 0), "{name}");
    }
    let fails = |what: &str, check: &str, detail: &str, damage: &dyn Fn(&Path)| {
        let (report, stays) = finished.judged(what, damage);
        assert!(!report.passed_with(&[]) && stays, "{what}: {}", report.render());
        assert!(report.failures.iter().any(|f| f.contains(check) && f.contains(detail)), "{what}: {}", report.render());
    };
    // Statement 1 and the last barrier, in an image that is valid.
    let statement = |name: &'static str, value| {
        move |dir: &Path| {
            let (path, mut image) = image::newest(dir).unwrap().unwrap();
            change(&mut image, 6, SlotKind::Statement, name, value);
            seal(&path, &image);
        }
    };
    fails("paid-twice", STATEMENT, "payments", &statement("payments", 5_000));
    fails("paid-never", STATEMENT, "payments", &statement("payments", 0));
    fails("last-barrier", assertion::KILLED_ORACLE, "slot 6,", &statement("purchase_count", 7));
    fails("egress", assertion::KILLED_ORACLE, "egress", &|dir| {
        let mut bytes = std::fs::read(dir.join("egress.bin")).unwrap();
        bytes[70] ^= 1;
        std::fs::write(dir.join("egress.bin"), bytes).unwrap();
    });
    fails("dead-letter", assertion::KILLED_ORACLE, "dead letters", &|dir| {
        let mut bytes = std::fs::read(dir.join("dlq.bin")).unwrap();
        bytes.extend([7; 128]);
        std::fs::write(dir.join("dlq.bin"), bytes).unwrap();
    });
    // A kill of the list that is not there, and a restore of one call more, by number, epoch and call.
    let without = |lives: &mut Vec<LifeRecord>| drop(lives.remove(3 + 7));
    let one_more = |lives: &mut Vec<LifeRecord>| lives[3 + 28].evidence.as_mut().unwrap().calls = Some(18);
    let changes: [(&str, &dyn Fn(&mut Vec<LifeRecord>), &[&str]); 2] =
        [("no-call-7", &without, &["kill 10", "epoch 25", "call 7"]), ("call-18", &one_more, &["kill 31", "epoch 25", "18"])];
    for (what, change, details) in changes {
        let mut run = finished.run.clone();
        change(&mut run.lives);
        let (report, stays) = finished.judged_run(what, run, |_| ());
        assert!(!report.passed_with(&[]) && stays, "{what}: {}", report.render());
        let named = |f: &String| f.contains(ALL_LANDED) && details.iter().all(|d| f.contains(d));
        assert!(report.failures.iter().any(named), "{what}: {}", report.render());
    }
    // The lines of a barrier in the middle: ingress, egress and DLQ offset, and the root.
    for (what, at) in [("ingress", 4), ("egress-offset", 5), ("dlq-offset", 6)] {
        fails(what, EVERY_BARRIER, "epoch 40", &|dir| {
            edit_epochs(dir, 40, |mut f| {
                f[at] = (f[at].parse::<u64>().unwrap() + 1).to_string();
                vec![f]
            });
        });
    }
    let root = |mut f: Vec<String>| {
        f[7] = other_digit(&f[7]);
        f
    };
    fails("root", EVERY_BARRIER, "epoch 40", &|dir| edit_epochs(dir, 40, |f| vec![root(f)]));
    fails("no-line", EVERY_BARRIER, "epoch 40", &|dir| edit_epochs(dir, 40, |_| vec![]));
    fails("second-line", EVERY_BARRIER, "epoch 40", &|dir| {
        edit_epochs(dir, 40, |f| {
            let mut second = root(f.clone());
            second[1] = "restored".into();
            vec![f, second]
        })
    });
    // Fewer looks at the images than there were survivors, and none at all.
    for times in [None, Some(48)] {
        let mut run = finished.run.clone();
        run.assertions.retain(|a| a.0 != VALUES);
        run.assertions.extend(times.map(|n| (VALUES, n, 0)));
        let (report, stays) = finished.judged_run(&format!("looks-{times:?}"), run, |_| ());
        assert!(!report.passed_with(&[]) && stays, "{}", report.render());
        assert!(report.failures.iter().any(|f| f.contains(VALUES) && f.contains("49")), "{}", report.render());
    }
    // Another check failed, and the finishing life exited with 0: compared all the same.
    let at_the_end = [STATEMENT, EVERY_BARRIER, assertion::KILLED_ORACLE];
    let mut run = finished.run.clone();
    run.end.failed.push("life 62, digest equals the reference: another digest".into());
    let (report, stays) = finished.judged_run("failed-check", run, statement("payments", 5_000));
    assert!(stays);
    for name in at_the_end {
        assert_eq!(report.assertions.get(name).map(|a| a.evaluated), Some(1), "{name}: {}", report.render());
    }
    assert!(report.failures.iter().any(|f| f.contains(STATEMENT) && f.contains("payments")), "{}", report.render());
    // The end was not reached: another exit code, which leaves no text, though the last barrier has its line; and
    // exit code 0 without that line. Nothing is compared, and the case fails by the names of the checks not made.
    let mut other_exit = KillRun { summary: String::new(), ..finished.run.clone() };
    other_exit.end.failed.push("life 62, finishing life passed: exited with 1".into());
    let no_line = |dir: &Path| {
        let last = image::newest(dir).unwrap().unwrap().1.header.epoch_id;
        edit_epochs(dir, last, |_| vec![]);
    };
    let not_reached = [finished.judged_run("other-exit", other_exit, |_| ()), finished.judged("no-last-line", no_line)];
    for (report, stays) in not_reached {
        assert!(!report.passed_with(&[]) && stays, "{}", report.render());
        for name in at_the_end {
            assert_eq!(report.assertions.get(name).map_or(0, |a| a.evaluated), 0, "{name}: {}", report.render());
            assert!(report.failures.iter().any(|f| f.contains(name)), "{name}: {}", report.render());
        }
    }
}

// @spec NC-GYM-CARD-PROOF-910
#[test]
fn the_epoch_named_is_the_first_that_differs_in_the_order_of_the_stream_and_not_the_first_in_the_file() {
    let (dir, _) = written("first-epoch", "P1");
    super::super::super::run_cmd::run_directory(&dir, &Default::default(), Default::default()).unwrap();
    assert_eq!(every_barrier(&dir).unwrap(), Checked { assertion: EVERY_BARRIER, failure: None });
    let lines = Epochs::read(&dir).unwrap();
    let mut writer = EpochsWriter::open(&dir).unwrap();
    let mut wrong = lines.epoch(7).unwrap().clone();
    wrong.egress += 1;
    writer.epoch(&wrong).unwrap();
    drop(writer);
    // Epoch 9 has no line, and the wrong line of epoch 7 is the last of the file.
    edit_epochs(&dir, 9, |_| vec![]);
    let why = every_barrier(&dir).unwrap().failure.unwrap();
    assert!(why.contains("epoch 7") && !why.contains("epoch 9"), "{why}");
}

// ---------------------------------------------------------------- the root

// @spec NC-GYM-CARD-PROOF-1102
#[test]
fn the_root_of_2500_slots_is_the_one_computed_by_another_program() {
    // Made with Python's hashlib: three chunks, the last of 452 slots.
    let slots: Vec<u8> = (0..2_500usize * 64).map(|i| (i * 7 + i / 251) as u8).collect();
    let hex: String = state_root(&slots).iter().map(|b| format!("{b:02x}")).collect();
    assert_eq!(hex, "7125356d0044ab62cca633d7f2245bd638ba3dbf6a4bed7b4e26d4648ad4fddc");
}

// @spec NC-GYM-CARD-PROOF-911
#[test]
fn the_module_that_computes_the_root_names_no_crate_of_the_engine() {
    let source = include_str!("../roots.rs");
    let code: Vec<&str> = source.lines().filter(|l| !l.trim_start().starts_with("//")).collect();
    assert!(code.iter().any(|l| l.contains("Sha256")), "the hash is taken here");
    for line in code {
        for word in ["nanocrick", "nc_abi", "nc_conformance", "nc_datagen", "savepoint::", "image::", "merkle"] {
            assert!(!line.contains(word), "{word}: {line}");
        }
    }
}

// ---------------------------------------------------------------- the reference

const YEAR_CASE: KillCase = KillCase { stream: "year", schedule: Schedule::Seeded { seed: 716, kills: 100 } };

/// The schedule over `year` rehearsed over `payments`, with what the suite asks of it.
// @spec NC-GYM-CARD-PROOF-700, NC-GYM-CARD-PROOF-910, NC-GYM-CARD-PROOF-914
#[test]
fn the_reference_of_the_schedule_over_year_is_held_to_the_oracle_before_the_first_life_and_its_killed_run_at_every_barrier() {
    let at = toy::scratch("year-reference");
    make(&fixture("payments").unwrap(), &at.join("stream")).unwrap();
    let rehearse = |name: &str, after: &str| {
        let own = at.join(name);
        std::fs::create_dir_all(&own).unwrap();
        let spec = KillRunSpec {
            stream: at.join("stream"),
            dir: own.join("case"),
            binary: binary(&own, None, after),
            kill: KillChoice::Seeded { seed: 716, kills: 4 },
            check_invariants: false,
            scale: Some(Scale::Long),
        };
        let mut run = kill_run_of(&YEAR_CASE, &spec).unwrap();
        hold(&YEAR_CASE, &mut run, &spec.dir.join("killed"));
        run
    };
    let count = |run: &KillRun, name: &str| run.assertions.iter().find(|a| a.0 == name).map(|a| (a.1, a.2));
    let sound = rehearse("sound", ":");
    assert_eq!(sound.end, CommandEnd::default(), "{:?}", sound.end);
    for name in [assertion::ORACLE, assertion::KILLED_ORACLE, EVERY_BARRIER] {
        assert_eq!(count(&sound, name), Some((1, 0)), "{name}");
    }
    // Exit code 0 of a finishing life that left no line of itself: the end was not reached.
    let unlined = rehearse("no-life-line", "[ \"${PWD##*/}\" = killed ] && sed -i '/^life/d' epochs.tsv");
    assert!(unlined.end.failed.iter().any(|f| f.contains(assertion::FINISHED) && f.contains("no line")), "{:?}", unlined.end);
    assert_eq!((count(&unlined, EVERY_BARRIER), count(&unlined, assertion::KILLED_ORACLE)), (None, None));
    let changed = rehearse("changed", "LC_ALL=C tr '\\001' '\\002' < egress.bin > changed && mv changed egress.bin");
    assert_eq!(count(&changed, assertion::ORACLE), Some((1, 1)));
    assert!(changed.lives.is_empty(), "no life of that run is started");
    assert!(changed.end.failed.iter().any(|f| f.contains(assertion::ORACLE) && f.contains("egress")), "{:?}", changed.end);
}

// @spec NC-GYM-CARD-PROOF-913, NC-GYM-CARD-PROOF-914
#[test]
fn a_run_that_should_have_compared_its_reference_and_did_not_is_a_failed_case_also_alone() {
    let cases = [case("short", Schedule::Survivor0), case("P21", Schedule::Survivor0), YEAR_CASE];
    for owing in cases {
        assert!(owes(&owing).contains(&(assertion::ORACLE, 1)), "{}", owing.id());
        let dir = kept(&format!("reference-{}", owing.id()));
        let ended = |assertions: &[(&'static str, u64, u64)]| {
            let mut run = KillRun { summary: "digest x\n".into(), ..sound() };
            run.assertions.extend(assertions);
            hold(&owing, &mut run, &dir);
            run.end.failed.iter().any(|f| f.contains(assertion::ORACLE))
        };
        assert!(ended(&[]), "{}", owing.id());
        assert!(!ended(&[(assertion::ORACLE, 1, 0)]), "{}", owing.id());
    }
    assert!(owes(&case("short", Schedule::Seeded { seed: 15, kills: 25 })).is_empty());
}

// @spec NC-GYM-CARD-PROOF-912
#[test]
fn the_report_names_the_streams_whose_reference_was_compared_and_no_other() {
    let compared = |times| KillRun { assertions: vec![(assertion::ORACLE, times, 0)], ..run(vec![finishing()]) };
    let runs = [("short", compared(1)), ("golden", compared(0)), ("hostile", run(vec![finishing()])), ("year", compared(1)), ("short", run(vec![finishing()]))];
    let mut report = SuiteReport::new(Suite::Kills, Scale::Long);
    note_references(&mut report, &runs);
    assert_eq!(report.notes, ["reference compared with the oracle over: short, year"]);
}
