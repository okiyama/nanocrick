// lane: proof-core
//! Argument parsing (`proof-design.md` §2): every flag, every refusal, and nothing touched by a refusal.
use crate::support::{assert_left_empty, card_year, hex, scratch, sha256, small_params, tree};
use nc_gym_card::proof::args::{
    AttackArgs, CheckArgs, Command, CompareArgs, EpochSelection, GenerateArgs, ImageSource, KillChoice, MeasureArgs, MeasuredWorld, MutateArgs, ReportArgs,
    ReportKind, RunArgs, WorldChoice,
};
use nc_gym_card::proof::life::LifeArgs;
use nc_gym_card::proof::plan::Plan;
use nc_gym_card::proof::{cli, Scale, Suite};
use nc_gym_card::run::Topology;
use nc_gym_card::world::{MutationRequest, WorldParams};
use std::path::{Path, PathBuf};

/// The arguments of a line, which are separated by single spaces; `''` is an empty argument.
pub fn split(line: &str) -> Vec<String> {
    line.split(' ').filter(|a| !a.is_empty()).map(|a| if a == "''" { String::new() } else { a.to_owned() }).collect()
}

/// `Command` has no equality, so commands are compared by their `Debug` text, which shows every field.
fn assert_parses(line: &str, want: Command) {
    let got = cli::parse(&split(line)).unwrap_or_else(|e| panic!("`{line}` is refused: {e}"));
    assert_eq!(format!("{got:?}"), format!("{want:?}"), "`{line}`");
}

fn assert_usage_error(line: &str) {
    match cli::parse(&split(line)) {
        Ok(c) => panic!("`{line}` is accepted as {c:?}"),
        Err(e) => {
            assert_eq!(e.exit, 64, "`{line}`: {e}");
            assert!(!e.message.is_empty(), "`{line}` is refused without a word");
        }
    }
}

fn plain_run() -> RunArgs {
    RunArgs {
        world: WorldChoice::Unspecified,
        dir: None,
        topology: Topology::default(),
        check_invariants: false,
        keep_images: None,
        fresh: false,
        kill: None,
        pause_at: None,
        apply_rules: None,
        stop_at_epoch: None,
        unchecked_change: false,
    }
}

fn p(s: &str) -> PathBuf {
    PathBuf::from(s)
}

/// Command lines that §2 does not allow, none of which needs a value read by another leaf.
const REFUSED: &[&str] = &[
    // unknown commands and flags, and arguments nobody asked for
    "runs",
    "--dir d",
    "generate --bogus",
    "generate --fresh",
    "generate --dir d stray",
    "mutate --from a --dir b --mutation drop_leg:1 --mutation-seed 0000000000000001 --world slice",
    "check-stream d --dir e",
    "check-stream d e",
    "run --out f",
    "run d",
    "run --dir d --stop-at-epoch 3",
    "export d --dir e",
    "export d e",
    "report summary d --epochs 1",
    "report summary d --epoch 1",
    "report summary d --account 1",
    "report summary --account 1 i --manifest m",
    "check i --manifest m --epoch 1",
    "check d --epoch x",
    "export d --epoch",
    "report balances d",
    "check d --account 1",
    "compare d --out f",
    "compare d --manifest m",
    "measure --results r --scale fast",
    // missing arguments and values
    "generate --dir",
    "generate --world",
    "generate --fixture",
    "generate --dir --fixture short",
    "mutate --dir b --mutation drop_leg:1 --mutation-seed 0000000000000001",
    "mutate --from a --mutation drop_leg:1 --mutation-seed 0000000000000001",
    "mutate --from a --dir b --mutation-seed 0000000000000001",
    "mutate --from a --dir b --mutation drop_leg:1",
    "check-stream",
    "run --batch",
    "run --keep-images",
    "run --kill-seed",
    "run --kill-at",
    "export",
    "export d --out",
    "report",
    "report summary",
    "report summary i --manifest",
    "check",
    "check d --previous",
    "compare",
    "compare d --epochs",
    "attack",
    "attack --scale fast",
    "measure",
    "measure --results",
    // values that are no value of their flag
    "generate --world month",
    "mutate --from a --dir b --mutation drop_leg --mutation-seed 0000000000000001",
    "mutate --from a --dir b --mutation drop_leg: --mutation-seed 0000000000000001",
    "mutate --from a --dir b --mutation :1 --mutation-seed 0000000000000001",
    "mutate --from a --dir b --mutation drop_leg:x --mutation-seed 0000000000000001",
    "mutate --from a --dir b --mutation drop_leg:4294967296 --mutation-seed 0000000000000001",
    "mutate --from a --dir b --mutation drop_leg:1 --mutation-seed x",
    // A seed is written as the manifest writes it: 16 lowercase hexadecimal digits without a prefix.
    "mutate --from a --dir b --mutation drop_leg:1 --mutation-seed 7",
    "mutate --from a --dir b --mutation drop_leg:1 --mutation-seed 00000000000000001",
    "mutate --from a --dir b --mutation drop_leg:1 --mutation-seed 000000000000000A",
    "mutate --from a --dir b --mutation drop_leg:1 --mutation-seed 0x00000000000001",
    "mutate --from a --dir b --mutation drop_leg:1 --mutation-seed +000000000000001",
    "run --batch x",
    "run --batch -1",
    "run --batch +1",
    "run --batch ''",
    "run --ring 1k",
    "run --partition 3,",
    "run --partition ''",
    "run --partition 2;1",
    "run --keep-images last",
    "run --keep-images 1,,2",
    "run --keep-images +1",
    "run --keep-images ''",
    "run --kill-seed x",
    "run --kill-seed 18446744073709551616",
    "run --kill-seed 1 --kills x",
    "run --kill-seed 1 --kills 0",
    "run --pause-at x",
    "report decisions d --account x",
    "report decisions d --account -1",
    "report decisions d --account 4294967296",
    "compare d --epochs first",
    "compare d --epochs 1,x",
    "measure --results r --world month",
    "measure --results r --runs x",
    "measure --results r --wait x",
    "measure --results r --max-load x",
    // contradictions
    "generate --world slice --fixture short",
    "generate --dir a --dir b",
    "run --world year --fixture golden",
    "run --kills 3",
    "run --kill-seed 1 --batch 7",
    "run --kill-seed 1 --ring 4",
    "run --kill-seed 1 --partition 3",
    "run --kill-seed 1 --verify-ownership",
    "run --kill-seed 1 --keep-images all",
    "run --kill-seed 1 --pause-at 5",
    "run --kill-seed 1 --kill-seed 2",
    "run --batch 1 --batch 2",
    "export d --out a --out b",
    "check i --manifest m --manifest n",
];

// @spec NC-GYM-CARD-PROOF-001, NC-GYM-CARD-PROOF-567, NC-GYM-CARD-PROOF-570, NC-GYM-CARD-PROOF-571, NC-GYM-CARD-PROOF-1017
#[test]
fn a_command_line_outside_the_grammar_is_a_usage_error() {
    for line in REFUSED {
        assert_usage_error(line);
    }
}

// @spec NC-GYM-CARD-PROOF-001
#[test]
fn a_usage_error_of_the_binary_exits_64_and_creates_or_changes_no_file() {
    let cwd = scratch("usage");
    // `a` and `d` exist, so that a command which looked at them first would have something to touch.
    for d in ["a", "d"] {
        std::fs::create_dir(cwd.join(d)).unwrap();
        std::fs::write(cwd.join(d).join("ingress.bin"), b"left as it is").unwrap();
    }
    let before = tree(&cwd);
    for line in REFUSED {
        let e = card_year(&cwd, &split(line));
        assert_eq!(e.code, Some(64), "`{line}`: {e:?}");
        assert_eq!(e.out, "", "`{line}` prints nothing to stdout");
        assert!(!e.err.trim().is_empty(), "`{line}` says why");
        assert_eq!(tree(&cwd), before, "`{line}` touched a file");
    }
}

// @spec NC-GYM-CARD-PROOF-567
#[test]
fn a_seed_of_a_stream_is_16_lowercase_hexadecimal_digits_and_nothing_else() {
    for seed in ["7", "00000000000001f", "0000000000000001f", "000000000000001F", "0x0000000000001f", "+00000000000001f", "00000000000000 1", "zzzzzzzzzzzzzzzz"] {
        for command in ["generate", "run", "mutate"] {
            let before = if command == "mutate" { &["--from", "a", "--dir", "b", "--mutation", "drop_leg:1", "--mutation-seed"][..] } else { &["--seed"] };
            let args: Vec<String> = [command].iter().chain(before).chain(&[seed]).map(|&a| a.to_owned()).collect();
            assert_eq!(cli::parse(&args).unwrap_err().exit, 64, "{args:?}");
        }
    }
}

// Each line is accepted with the flag given once, so that what is refused is the second one.
// @spec NC-GYM-CARD-PROOF-570
#[test]
fn a_flag_that_takes_one_value_is_refused_when_it_is_given_twice() {
    for (line, flags) in [
        ("generate", &["--dir d", "--world slice", "--fixture short", "--accounts 24", "--seed 000000000000001f"][..]),
        ("mutate --mutation drop_leg:1 --dir b --mutation-seed 0000000000000001", &["--from a"]),
        ("mutate --mutation drop_leg:1 --from a --mutation-seed 0000000000000001", &["--dir b"]),
        ("mutate --mutation drop_leg:1 --from a --dir b", &["--mutation-seed 0000000000000001"]),
        ("run", &["--dir d", "--world year", "--fixture golden", "--partition 3", "--batch 7", "--ring 4", "--keep-images all", "--kill-seed 1"]),
        ("run --kill-seed 1", &["--kills 2"]),
        ("export d", &["--out f", "--epoch 8"]),
        ("check d", &["--epoch 8"]),
        ("report decisions i", &["--manifest m", "--account 1"]),
        ("check i --manifest m", &["--previous j"]),
        ("check i", &["--manifest m"]),
        ("compare d", &["--epochs last"]),
        ("measure", &["--results r"]),
        ("measure --results r", &["--world year", "--lock l", "--max-load 1", "--wait 1", "--runs 1"]),
    ] {
        for flag in flags {
            let once = format!("{line} {flag}");
            assert!(cli::parse(&split(&once)).is_ok(), "`{once}`");
            assert_usage_error(&format!("{once} {flag}"));
        }
    }
}

// @spec NC-GYM-CARD-PROOF-001, NC-GYM-CARD-PROOF-571
#[test]
fn a_value_another_leaf_reads_is_a_usage_error_when_it_is_malformed() {
    let plan = "finish@3/b64/r4/v0+0,0,0x0000000000000001";
    for line in [
        "generate --accounts x",
        "generate --accounts",
        "generate --start-date 2028-13-01",
        "generate --seed 7",
        "generate --accounts 5 --accounts 6",
        "generate --accounts 5 --fixture short",
        "generate --fixture nonesuch",
        "run --fixture hostile-nonesuch",
        "run --kill-at finish",
        "run --kill-at commit:1:after:~4@3/b1/r1/v2+0,0,0x0000000000000001",
    ] {
        assert_usage_error(line);
    }
    for with in ["--kill-seed 1", "--fresh", "--batch 7", "--ring 4", "--partition 3", "--verify-ownership", "--kills 2", "--keep-images all", "--pause-at 5"] {
        assert_usage_error(&format!("run --kill-at {plan} {with}"));
    }
}

// @spec NC-GYM-CARD-PROOF-001
#[test]
fn an_attack_on_no_suite_or_with_flags_that_contradict_each_other_is_a_usage_error() {
    for line in [
        "attack nonesuch",
        "attack kills --scale tiny",
        "attack kills matrix --case 3",
        "attack all --case 3",
        "attack kills --write-golden",
        "attack matrix kills --write-golden",
        "attack matrix --write-golden --record",
        "attack matrix --write-golden --scale fast",
        "attack matrix --write-golden --case 3",
    ] {
        assert_usage_error(line);
    }
}

// A row in `RESULTS.md` stands for a whole suite.
// @spec NC-GYM-CARD-PROOF-820
#[test]
fn an_attack_on_one_case_is_not_recorded() {
    let lines = ["attack matrix --case short:3,1 --record", "attack matrix --record --scale fast --case short:3,1", "attack external --case kill-1 --record"];
    for line in lines {
        let e = cli::parse(&split(line)).unwrap_err();
        assert!(e.exit == 64 && e.message.contains("--record") && e.message.contains("--case"), "`{line}`: {e}");
    }
    refused_before_anything_exists("record-one-case", &lines);
}

// @spec NC-GYM-CARD-PROOF-064
#[test]
fn fresh_together_with_a_seeded_kill_run_is_refused_in_either_order() {
    let cwd = scratch("fresh-kill");
    for line in ["run --fresh --kill-seed 1", "run --kill-seed 1 --fresh", "run --dir d --kill-seed 1 --kills 2 --fresh"] {
        assert_usage_error(line);
        assert_eq!(card_year(&cwd, &split(line)).code, Some(64), "`{line}`");
        assert!(tree(&cwd).is_empty(), "`{line}` touched a file");
    }
}

// @spec NC-GYM-CARD-PROOF-064
#[test]
fn fresh_together_with_explicit_kill_plans_is_refused() {
    let plan = "finish@3/b64/r4/v0+0,0,0x0000000000000001";
    assert_usage_error(&format!("run --fresh --kill-at {plan}"));
    assert_usage_error(&format!("run --kill-at {plan} --fresh"));
}

// The other half of PROOF-001: what the grammar allows is understood, flag by flag.
// @spec NC-GYM-CARD-PROOF-001, NC-GYM-CARD-PROOF-568
#[test]
fn every_command_and_flag_is_read_into_its_field() {
    for line in ["", "help", "--help"] {
        assert_parses(line, Command::Help);
    }
    let generate = |world, dir| Command::Generate(GenerateArgs { world, dir });
    assert_parses("generate", generate(WorldChoice::Unspecified, None));
    assert_parses("generate --dir d", generate(WorldChoice::Unspecified, Some(p("d"))));
    let request = MutationRequest { seed: 0x1f, kinds: vec![("drop_leg".into(), 2), ("corrupt_tick".into(), 1)] };
    assert_parses(
        "mutate --mutation-seed 000000000000001f --mutation drop_leg:2 --dir b --mutation corrupt_tick:1 --from a",
        Command::Mutate(MutateArgs { from: p("a"), dir: p("b"), request }),
    );
    assert_parses("check-stream d", Command::CheckStream { dir: p("d") });

    let run = |change: &dyn Fn(&mut RunArgs)| {
        let mut a = plain_run();
        change(&mut a);
        Command::Run(a)
    };
    assert_parses("run", run(&|_| ()));
    assert_parses("run --dir d", run(&|a| a.dir = Some(p("d"))));
    assert_parses("run --partition 2,1", run(&|a| a.topology.partition = Some(vec![2, 1])));
    assert_parses("run --batch 7", run(&|a| a.topology.batch_size = Some(7)));
    assert_parses("run --ring 16", run(&|a| a.topology.ring_capacity = Some(16)));
    assert_parses("run --verify-ownership", run(&|a| a.topology.verify_ownership = true));
    assert_parses("run --check-invariants", run(&|a| a.check_invariants = true));
    assert_parses("run --keep-images all", run(&|a| a.keep_images = Some(EpochSelection::All)));
    assert_parses("run --keep-images 3,11", run(&|a| a.keep_images = Some(EpochSelection::Ids(vec![3, 11]))));
    assert_parses("run --fresh", run(&|a| a.fresh = true));
    assert_parses("run --kill-seed 5", run(&|a| a.kill = Some(KillChoice::Seeded { seed: 5, kills: 25 })));
    assert_parses("run --kills 3 --kill-seed 5", run(&|a| a.kill = Some(KillChoice::Seeded { seed: 5, kills: 3 })));
    assert_parses("run --pause-at 81", run(&|a| a.pause_at = Some(81)));
    assert_parses(
        "run --fresh --batch 1 --dir d --check-invariants --keep-images 2",
        run(&|a| {
            a.fresh = true;
            a.topology.batch_size = Some(1);
            a.dir = Some(p("d"));
            a.check_invariants = true;
            a.keep_images = Some(EpochSelection::Ids(vec![2]));
        }),
    );

    assert_parses("export d", Command::Export { dir: p("d"), epoch: None, out: None });
    assert_parses("export d --epoch 8", Command::Export { dir: p("d"), epoch: Some(8), out: None });
    assert_parses("export --out f d", Command::Export { dir: p("d"), epoch: None, out: Some(p("f")) });

    let image = || ImageSource::Image { image: p("i"), manifest: p("m") };
    for (word, kind) in [("statements", ReportKind::Statements), ("decisions", ReportKind::Decisions), ("summary", ReportKind::Summary)] {
        assert_parses(&format!("report {word} d"), Command::Report(ReportArgs { kind, source: ImageSource::Dir(p("d")), account: None }));
        assert_parses(&format!("report {word} i --manifest m"), Command::Report(ReportArgs { kind, source: image(), account: None }));
    }
    assert_parses(
        "report decisions --account 41 d",
        Command::Report(ReportArgs { kind: ReportKind::Decisions, source: ImageSource::Dir(p("d")), account: Some(41) }),
    );
    assert_parses("check d", Command::Check(CheckArgs { source: ImageSource::Dir(p("d")), epoch: None, previous: None }));
    assert_parses("check d --epoch 8", Command::Check(CheckArgs { source: ImageSource::Dir(p("d")), epoch: Some(8), previous: None }));
    assert_parses("check i --manifest m --previous j", Command::Check(CheckArgs { source: image(), epoch: None, previous: Some(p("j")) }));

    let compare = |epochs| Command::Compare(CompareArgs { dir: p("d"), epochs });
    assert_parses("compare d", compare(EpochSelection::Last));
    assert_parses("compare d --epochs last", compare(EpochSelection::Last));
    assert_parses("compare d --epochs all", compare(EpochSelection::All));
    assert_parses("compare d --epochs 4", compare(EpochSelection::Ids(vec![4])));

    let measure = MeasureArgs { results: p("r"), world: None, lock: None, max_load_hundredths: None, wait_s: None, runs: None };
    assert_parses("measure --results r", Command::Measure(measure.clone()));
    let full = MeasureArgs { lock: Some(p("l")), wait_s: Some(30), runs: Some(5), max_load_hundredths: Some(150), ..measure.clone() };
    let load = ["1", "50"].join(".");
    assert_parses(&format!("measure --runs 5 --lock l --results r --wait 30 --max-load {load}"), Command::Measure(full));
    for (text, hundredths) in [("2".to_owned(), 200), (["0", "5"].join("."), 50), (["12", "34"].join("."), 1_234)] {
        let want = MeasureArgs { max_load_hundredths: Some(hundredths), ..measure.clone() };
        assert_parses(&format!("measure --results r --max-load {text}"), Command::Measure(want));
    }
    for (name, world) in [("slice", MeasuredWorld::Slice), ("year", MeasuredWorld::Year)] {
        assert_parses(&format!("measure --world {name} --results r"), Command::Measure(MeasureArgs { world: Some(world), ..measure.clone() }));
    }
}

// @spec NC-GYM-CARD-PROOF-001, NC-GYM-CARD-PROOF-569
#[test]
fn flags_whose_values_other_leaves_read_are_read_into_their_fields() {
    let mut params = WorldParams::slice();
    params.accounts = 24;
    params.settlement_period_s = 7_200;
    let mut seeded = WorldParams::slice();
    seeded.seed = 0x1f;
    let choice = |name: &str, params: &WorldParams| WorldChoice::Params { name: name.into(), params: params.clone() };
    let generate = |world| Command::Generate(GenerateArgs { world, dir: None });
    assert_parses("generate --world slice", generate(choice("slice", &WorldParams::slice())));
    assert_parses("generate --world year", generate(choice("year", &WorldParams::year())));
    assert_parses("generate --accounts 24 --settlement-period-s 7200", generate(choice("slice", &params)));
    assert_parses("generate --seed 000000000000001f", generate(choice("slice", &seeded)));
    let mut year = WorldParams::year();
    year.accounts = 24;
    // The set is the start, wherever it stands on the line.
    assert_parses("generate --accounts 24 --world year", generate(choice("year", &year)));
    assert_parses("generate --fixture hostile-short", generate(WorldChoice::Fixture("hostile-short".into())));
    // Every parameter line of the manifest is a flag: each line of `year`, given as flags over `slice`, makes `year`.
    let flags: String = WorldParams::year().lines().lines().map(|l| l.split_once(" = ").unwrap()).map(|(n, v)| format!(" --{} {v}", n.replace('_', "-"))).collect();
    assert_parses(&format!("generate{flags} --rules-version 2"), generate(choice("slice", &WorldParams::year())));

    let texts = ["commit:17:9:57@2,1/b7/r2/v1+311,45,0x9f3c61d2a7b80e14", "finish@1,2/b64/r4/v0+0,77,0x03d1b2c4e5f60718"];
    let plans = texts.iter().map(|t| Plan::parse(t).unwrap()).collect();
    assert_parses(&format!("run --kill-at {} --kill-at {}", texts[0], texts[1]), Command::Run(RunArgs { kill: Some(KillChoice::Plans(plans)), ..plain_run() }));

}

// @spec NC-GYM-CARD-PROOF-001
#[test]
fn the_flags_of_attack_and_life_are_read_into_their_fields() {
    let attack = |suites: &[Suite], scale, record, case: Option<&str>| {
        Command::Attack(AttackArgs { suites: suites.to_vec(), scale, record, case: case.map(str::to_owned) })
    };
    assert_parses("attack kills matrix", attack(&[Suite::Kills, Suite::Matrix], Scale::Release, false, None));
    assert_parses("attack all external --scale long", attack(&[&Suite::ALL_IN_PROCESS[..], &[Suite::External]].concat(), Scale::Long, false, None));
    assert_parses("attack sim --record --scale fast", attack(&[Suite::Sim], Scale::Fast, true, None));
    assert_parses("attack sim --case 7a", attack(&[Suite::Sim], Scale::Release, false, Some("7a")));
    assert_parses("attack matrix --write-golden", Command::WriteGolden);

    let life = LifeArgs {
        dir: p("d"),
        life: Some(3),
        plan: Plan::parse("commit:17:9:57@2,1/b7/r2/v1+311,45,0x9f3c61d2a7b80e14").unwrap(),
        evidence: Some(p("life-3.tsv")),
        pause_at: None,
        stop_at_epoch: None,
        apply_rules: None,
        unchecked_change: false,
        check_invariants: true,
        keep_images: None,
        raw: false,
        life_record: None,
    };
    assert_parses(&format!("life {}", life.to_args().join(" ")), Command::Life(life));
}

// @spec NC-GYM-CARD-PROOF-013
#[test]
fn the_usage_text_names_every_command_and_neither_life_nor_pause_at() {
    let usage = cli::usage();
    let cwd = scratch("help");
    let help = card_year(&cwd, &["--help"]);
    assert_eq!((help.code, help.out.trim_end()), (Some(0), usage.trim_end()));
    // What a usage error prints is held to the same rule.
    let refused = card_year(&cwd, &["run", "--bogus"]);
    for text in [&usage, &refused.err] {
        let words: Vec<&str> = text.split(|c: char| !c.is_ascii_alphanumeric() && c != '-').collect();
        // Whole words: `timed-life` is one of its own and not a mention of `life`.
        for internal in ["life", "timed-life", "--pause-at"] {
            assert!(!words.contains(&internal), "{internal} is named in:\n{text}");
        }
    }
    for command in ["generate", "mutate", "check-stream", "run", "export", "report", "check", "compare", "attack", "measure"] {
        assert!(usage.contains(&format!("card-year {command}")), "{command} is missing from:\n{usage}");
    }
    for flag in ["--fresh", "--keep-images", "--check-invariants", "--kill-seed", "--kill-at", "--fixture", "--world", "--mutation-seed", "--write-golden"] {
        assert!(usage.contains(flag), "{flag} is missing from:\n{usage}");
    }
    assert!(usage.contains("16 lowercase hexadecimal digits"), "how a seed is written:\n{usage}");
}

/// Runs each line in an empty directory and requires 64 with nothing left behind, `d` being the directory named.
pub fn refused_before_anything_exists(name: &str, lines: &[&str]) {
    for (i, line) in lines.iter().enumerate() {
        let cwd = scratch(&format!("{name}-{i}"));
        let e = card_year(&cwd, &split(line));
        assert_eq!(e.code, Some(64), "`{line}`: {e:?}");
        assert!(tree(&cwd).is_empty(), "`{line}` left {:?}", tree(&cwd).keys());
    }
}

// @spec NC-GYM-CARD-PROOF-526
#[test]
fn refused_world_parameters_leave_no_directory_and_no_lock_file() {
    refused_before_anything_exists(
        "world-refused",
        &["generate --accounts 0 --dir d", "generate --accounts 0", "run --issuers 0 --dir d", "run --settlement-period-s 7", "run --fresh --accounts 0 --dir d"],
    );
}

// @spec NC-GYM-CARD-PROOF-527
#[test]
fn a_refused_mutation_request_leaves_no_directory_and_no_lock_file() {
    let line = |mutation: &str| format!("mutate --from a --dir d --mutation-seed 0000000000000001 {mutation}");
    let lines = [line("--mutation nonesuch:1"), line("--mutation drop_leg:0"), line("--mutation drop_leg:1 --mutation drop_leg:2")];
    refused_before_anything_exists("mutation-refused", &lines.each_ref().map(String::as_str));
}

// @spec NC-GYM-CARD-PROOF-528, NC-GYM-CARD-PROOF-574
#[test]
fn a_mutation_of_a_directory_into_itself_is_refused_before_a_lock_is_taken() {
    let cwd = scratch("mutate-self");
    std::fs::create_dir_all(cwd.join("a/sub")).unwrap();
    std::fs::write(cwd.join("a/ingress.bin"), b"base").unwrap();
    std::os::unix::fs::symlink("a", cwd.join("link")).unwrap();
    let absolute = cwd.join("a").to_str().unwrap().to_owned();
    let before = tree(&cwd.join("a"));
    for (from, dir) in [("a", "a"), ("a", "a/"), ("a", "./a"), ("a", "a/sub/.."), ("a", "link"), ("link", "a"), ("a", &absolute), ("absent", "absent")] {
        let e = card_year(&cwd, &["mutate", "--from", from, "--dir", dir, "--mutation", "drop_leg:1", "--mutation-seed", "0000000000000001"]);
        assert_eq!(e.code, Some(64), "{from} into {dir}: {e:?}");
        assert_eq!(tree(&cwd.join("a")), before, "{from} into {dir} touched the base");
        assert!(!cwd.join("absent").exists());
    }
}

// @spec NC-GYM-CARD-PROOF-530
#[test]
fn refused_options_leave_no_directory_no_stream_and_no_lock_file() {
    refused_before_anything_exists("options-refused", &["run --batch 0 --dir d", "run --ring 3", "run --partition 2,2 --dir d", "run --fresh --batch 0 --dir d"]);
}

/// `Options::validate` cannot refuse a partition of four operators, since it does not know the rules version.
// @spec NC-GYM-CARD-PROOF-530, NC-GYM-CARD-PROOF-711
#[test]
fn a_partition_of_four_operators_below_version_5_is_refused_before_anything_is_made_or_removed() {
    let plan = |partition: &str| format!("commit:2:9:57@{partition}/b7/r2/v1+0,0,0x0000000000000000");
    let lines: Vec<String> = ["4", "3,1", "2,2", "1,1,1,1"]
        .iter()
        .flat_map(|partition| {
            let two_plans = format!("--kill-at {} --kill-at {}", plan("1,2"), plan(partition));
            [format!("--partition {partition}"), format!("--fresh --partition {partition}"), two_plans]
        })
        .collect();
    let refused = |cwd: &Path, line: &str, version: u32| {
        let before = tree(cwd);
        let e = card_year(cwd, &split(line));
        assert_eq!(e.code, Some(64), "`{line}`: {e:?}");
        assert!(e.err.contains(&format!("does not split the 3 operators of rules version {version} ")), "`{line}`: {e:?}");
        assert!(tree(cwd) == before, "`{line}` changed the directory");
    };
    let cwd = scratch("partition-of-four-on-nothing");
    for (world, version) in [("", 1), ("--fixture short", 1), ("--world payments", 2), ("--rules-version 2", 2)] {
        lines.iter().for_each(|line| refused(&cwd, &format!("run {world} {line} --dir d"), version));
    }
    // The command line makes no stream of version 3 or 4, but runs one it finds. The version is that of the stream and
    // not that of the flags, which without a word on the world is 1.
    for params in [small_params(8), WorldParams::fees(), WorldParams::expiry()] {
        let version = params.rules.version();
        let cwd = scratch(&format!("partition-of-four-version-{version}"));
        std::fs::create_dir(cwd.join("d")).unwrap();
        nc_gym_card::world::generate(&params, &cwd.join("d")).unwrap();
        lines.iter().for_each(|line| refused(&cwd, &format!("run {line} --dir d"), version));
        refused(&cwd, "run --rules-version 2 --partition 2,2 --dir d", version);
    }
    let cwd = scratch("partition-of-four-on-results");
    assert_eq!(card_year(&cwd, &["run", "--fixture", "short", "--dir", "d"]).code, Some(0));
    lines.iter().for_each(|line| refused(&cwd, &format!("run {line} --dir d"), 1));
}

/// Suites call `run` without a command line and so without its look at the request.
// @spec NC-GYM-CARD-PROOF-530
#[test]
fn run_called_without_a_command_line_refuses_a_partition_that_does_not_fit_before_it_makes_a_directory() {
    let cwd = scratch("partition-without-a-command-line");
    let Ok(Command::Run(args)) = cli::parse(&split(&format!("run --fixture short --partition 2,2 --dir {}", cwd.join("d").display()))) else { panic!("no run") };
    let e = nc_gym_card::proof::run_cmd::run(&args, &mut Vec::new()).expect_err("a refusal");
    assert_eq!(e.exit, 64, "{e}");
    assert!(tree(&cwd).is_empty(), "left {:?}", tree(&cwd).keys());
}

// @spec NC-GYM-CARD-PROOF-529
#[test]
fn a_request_refused_by_the_world_itself_leaves_at_most_an_empty_command_lock() {
    // One approval slot per account cannot hold a month of purchases, which only the pre-pass finds.
    let line = |command: &str| (format!("{command} --accounts 24 --approvals-per-account 1 --dir d"), 64);
    refused_by_the_world("world-too-small", &[line("generate"), line("run"), line("run --fresh")]);
}

/// Runs each line beside `base/`, the stream `short`, and requires the exit code and no trace but a lock file.
fn refused_by_the_world(name: &str, lines: &[(String, i32)]) {
    let cwd = scratch(name);
    assert_eq!(card_year(&cwd, &["generate", "--fixture", "short", "--dir", "base"]).code, Some(0));
    for (line, exit) in lines {
        let _ = std::fs::remove_dir_all(cwd.join("d"));
        let e = card_year(&cwd, &split(line));
        assert_eq!(e.code, Some(*exit), "`{line}`: {e:?}");
        assert_left_empty(&cwd.join("d"), line);
        assert!(!cwd.join("absent").exists());
    }
}

// @spec NC-GYM-CARD-PROOF-529
#[test]
fn a_mutation_refused_by_the_world_itself_leaves_at_most_an_empty_command_lock() {
    let lines = [
        // There are 24 openings, and no base at all.
        ("mutate --from base --dir d --mutation drop_opening:25 --mutation-seed 0000000000000001".to_owned(), 64),
        ("mutate --from absent --dir d --mutation drop_opening:1 --mutation-seed 0000000000000001".to_owned(), 66),
    ];
    refused_by_the_world("mutation-too-large", &lines);
}

/// The parameter lines of the set `slice`, from `world-design.md` §6.1.
const SLICE_LINES: &str = "seed = 4341524459454152
accounts = 1000
start_date = 2028-01-01
end_date = 2028-01-31
settlement_period_s = 3600
approvals_per_account = 256
issuers = 4
merchants = 500
limit_bands = 40:50000:150000,40:160000:800000,20:810000:2500000
limit_step = 10000
cycle_day_min = 1
cycle_day_max = 28
activity_classes = 60:300,30:1200,10:4000
candidates_per_day = 24
hour_weights = 1,1,1,1,1,2,4,8,10,10,10,12,16,14,10,10,12,16,18,16,12,8,5,3
burst_permille = 5
burst_size_min = 2
burst_size_max = 20
burst_gap_max_s = 90
categories = 5411:30:500:20000,5812:22:800:12000,5541:12:1500:9000,5999:12:500:25000,4111:10:200:1000,4899:8:500:6000,5732:4:2000:150000,4511:2:8000:120000
submission_step_s = 900
clearing_lag_weights = 55,30,10,3,2
prompt_permille = 20
prompt_max_s = 600
";

// @spec NC-GYM-CARD-PROOF-004, NC-GYM-CARD-PROOF-005, NC-GYM-CARD-PROOF-655
#[test]
fn the_default_directory_name_hashes_the_parameter_version_and_mutation_lines() {
    use nc_gym_card::proof::rundir::default_name;
    let slice = WorldParams::slice();
    // Known answers, computed with another SHA-256 over the text of the two design documents.
    assert_eq!(default_name("slice", &slice, None).unwrap(), "slice-4487ca82fbc8fe73");
    assert_eq!(default_name("golden", &slice, None).unwrap(), "golden-4487ca82fbc8fe73");
    let request = MutationRequest { seed: 1, kinds: vec![("corrupt_tick".into(), 1), ("drop_leg".into(), 2)] };
    assert_eq!(default_name("hostile", &slice, Some(&request)).unwrap(), "hostile-920d84489ce958f6");
    // The same by the rule, for parameters that differ from the set they start from.
    let mut other = slice.clone();
    other.accounts = 1_001;
    let text = SLICE_LINES.replace("accounts = 1000", "accounts = 1001") + "generator_version = 1\n";
    assert_eq!(default_name("slice", &other, None).unwrap(), format!("slice-{}", &hex(&sha256(text.as_bytes()))[..16]));
}

// @spec NC-GYM-CARD-PROOF-004, NC-GYM-CARD-PROOF-005
#[test]
fn generate_and_run_without_dir_name_one_directory_under_the_current_one() {
    use nc_gym_card::proof::rundir::default_name;
    let cwd = scratch("default-dir");
    default_directory_of(&cwd, "short");
    // Parameter flags without a set start from `slice` and are named after it.
    let e = card_year(&cwd, &["generate", "--accounts", "3", "--end-date", "2028-01-02"]);
    assert_eq!(e.code, Some(0), "{e:?}");
    let mut params = WorldParams::slice();
    params.set("accounts", "3").unwrap();
    params.set("end_date", "2028-01-02").unwrap();
    assert!(cwd.join("target/card-year").join(default_name("slice", &params, None).unwrap()).join("ingress.manifest").is_file());
}

/// `generate` and then `run` with this fixture and without `--dir`: one directory, of the name of the rule.
fn default_directory_of(cwd: &std::path::Path, name: &str) {
    use nc_gym_card::proof::{fixtures::fixture, rundir::default_name};
    let f = fixture(name).unwrap();
    let dir = cwd.join("target/card-year").join(default_name(name, &f.params, f.mutations.as_ref()).unwrap());
    assert_eq!(card_year(cwd, &["generate", "--fixture", name]).code, Some(0));
    assert!(dir.join("ingress.manifest").is_file(), "{}", dir.display());
    assert_eq!(card_year(cwd, &["run", "--fixture", name]).code, Some(0));
    assert!(dir.join("digest.txt").is_file(), "`run` works in the directory `generate` made");
    assert_eq!(std::fs::read_dir(cwd.join("target/card-year")).unwrap().count(), 1);
}

// @spec NC-GYM-CARD-PROOF-005
#[test]
fn generate_and_run_of_a_mutated_fixture_without_dir_name_one_directory() {
    default_directory_of(&scratch("default-dir-mutated"), "hostile-short");
}

// @spec NC-GYM-CARD-PROOF-1020
#[test]
fn a_summary_of_one_account_is_refused_by_the_name_of_the_option_before_a_file_is_read() {
    let cwd = scratch("summary-account");
    let e = card_year(&cwd, &split("report summary nowhere --account 2"));
    assert_eq!(e.code, Some(64), "{e:?}");
    assert!(e.last_error_line().contains("--account"), "{e:?}");
}
