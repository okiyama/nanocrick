// lane: join
//! Rules version 5 on the command line, and a year that changes its rules from version 4 to version 5
//! (`proof-design.md` §2, *The first part of a changed run*). The stream has ten accounts, forty days with four
//! settlements each, and request limits from the seventeenth day on.
use crate::args::{refused_before_anything_exists, split};
use crate::directory::{append, newest_image, Interfering};
use crate::pipeline::{copy, flip, lose, read, text, tsv};
use crate::support::*;
use nanocrick::abi::status;
use nc_gym_card::proof::args::Command;
use nc_gym_card::proof::cli;
use nc_gym_card::proof::epochs::{AppliedLine, Epochs, EpochsWriter, LifeLine};
use nc_gym_card::proof::life::LifeArgs;
use nc_gym_card::proof::plan::Plan;
use nc_gym_card::run::Options;
use nc_gym_card::world::{Manifest, WorldParams};
use std::path::{Path, PathBuf};
use std::sync::OnceLock;

const WORLD: &str = "--world limits --accounts 10 --end-date 2028-02-09 --settlement-period-s 21600 --hold-days 5 \
    --request-limit-permille 900 --request-limit-first-day 16 --request-limit-spread-days 8";

/// A directory with the stream alone, and the same world at rules version 4.
fn stream(rules_version: u32) -> &'static Path {
    static MADE: [OnceLock<PathBuf>; 2] = [const { OnceLock::new() }; 2];
    MADE[(rules_version - 4) as usize].get_or_init(|| {
        let dir = scratch(&format!("shared-version-{rules_version}"));
        let world = if rules_version == 5 { WORLD } else { &format!("{} --rules-version 4", WORLD.split(" --request").next().unwrap()) };
        let e = on_dir(&dir, &format!("generate {world} --dir {{}}"));
        assert_eq!(e.code, Some(0), "{e:?}");
        assert_eq!(manifest_of(&dir).rules_version(), rules_version);
        dir
    })
}

/// A directory after one run of version 5 to its end, and how that ended.
fn finished(rules_version: u32) -> &'static (PathBuf, Ended) {
    static MADE: [OnceLock<(PathBuf, Ended)>; 2] = [const { OnceLock::new() }; 2];
    MADE[(rules_version - 4) as usize].get_or_init(|| {
        let dir = copy(stream(rules_version), &format!("shared-run-of-{rules_version}"));
        let e = on_dir(&dir, "run --dir {} --keep-images all");
        assert_eq!((e.code, e.err.as_str()), (Some(0), ""), "{e:?}");
        (dir, e)
    })
}

fn manifest_of(dir: &Path) -> Manifest {
    Manifest::read(&dir.join("ingress.manifest")).unwrap()
}

/// The last epoch before the first record of kind 6, and the first one after it.
fn around_the_first_limit() -> (u64, u64) {
    let all = records(&read(stream(5).join("ingress.bin")));
    let first = all.iter().position(|r| r.status_flag == status::NORMAL && r.category_code == 6).unwrap();
    let epoch = |r: &nanocrick::WireRecord| (r.status_flag == status::CHECKPOINT).then_some(r.sequence_id);
    (all[..first].iter().rev().find_map(epoch).unwrap(), all[first..].iter().find_map(epoch).unwrap())
}

/// Runs the first part up to this epoch; it must end well.
fn first_part(dir: &Path, epoch: u64) -> Ended {
    let e = on_dir(dir, &format!("run --dir {{}} --apply-rules 4 --stop-at-epoch {epoch}"));
    assert_eq!((e.code, e.err.as_str()), (Some(0), ""), "{e:?}");
    e
}

/// The arguments of `card-year life` with a version and a stop.
fn life(dir: &Path, apply_rules: Option<u32>, stop_at_epoch: Option<u64>) -> LifeArgs {
    LifeArgs {
        dir: dir.to_path_buf(),
        life: None,
        plan: Plan::parse(&format!("finish@{}/b64/r4/v0+0,0,0x0000000000000001", if apply_rules == Some(4) { "1,2" } else { "2,2" })).unwrap(),
        evidence: None,
        pause_at: None,
        stop_at_epoch,
        apply_rules,
        unchecked_change: false,
        check_invariants: false,
        keep_images: None,
        raw: false,
        life_record: None,
    }
}

fn run_life(args: &LifeArgs) -> Ended {
    finish(std::process::Command::new(EXE).arg("life").args(args.to_args()))
}

// ---- the flags of versions 3, 4 and 5 ----

// @spec NC-GYM-CARD-PROOF-575, NC-GYM-CARD-PROOF-576, NC-GYM-CARD-PROOF-1191, NC-GYM-CARD-PROOF-1237
#[test]
fn generate_and_run_make_streams_of_the_versions_3_4_and_5() {
    let parent = scratch("versions-3-to-5");
    let short = "--accounts 3 --end-date 2028-01-03";
    for (i, (line, version)) in [
        (format!("generate --rules-version 3 {short}"), 3),
        (format!("run --rules-version 4 {short}"), 4),
        (format!("generate --rules-version 5 {short}"), 5),
        (format!("run --rules-version 5 {short}"), 5),
        ("generate --world fees --accounts 3 --end-date 2028-06-03".to_owned(), 3),
        (format!("generate --world expiry {short}"), 4),
        (format!("generate --world limits {short}"), 5),
        (format!("run --world limits --rules-version 2 {short}"), 2),
        (format!("generate --world payments --rules-version 5 {short}"), 5),
    ]
    .into_iter()
    .enumerate()
    {
        let e = card_year(&parent, &split(&format!("{line} --dir d{i}")));
        assert_eq!(e.code, Some(0), "{line}: {e:?}");
        assert_eq!(manifest_of(&parent.join(format!("d{i}"))).rules_version(), version, "{line}");
    }
}

/// The lines of the settings that versions 4 and 5 add, as a manifest has them.
fn settings(dir: &Path) -> Vec<String> {
    let names = ["hold_days", "uncleared_permille", "request_limit_permille", "request_limit_min", "request_limit_max", "request_limit_first_day", "request_limit_spread_days"];
    text(dir.join("ingress.manifest")).lines().filter(|l| names.contains(&l.split(' ').next().unwrap())).map(str::to_owned).collect()
}

// The defaults are those of `world-design.md` §2.6 and §2.7.
// @spec NC-GYM-CARD-PROOF-1193, NC-GYM-CARD-PROOF-1239
#[test]
fn a_set_of_a_lower_version_gets_the_default_settings_of_versions_4_and_5_that_no_flag_names() {
    let parent = scratch("default-settings");
    let holds = ["hold_days = 7", "uncleared_permille = 10"];
    let limits = WorldParams::slice().tap(5);
    let limits: Vec<&str> = limits.iter().map(String::as_str).filter(|l| l.starts_with("request_limit")).collect();
    assert_eq!(limits.len(), 5);
    let with = |named: &[&'static str], rest: &[&str]| -> Vec<String> {
        rest.iter().map(|line| named.iter().find(|n| n.split(' ').next() == line.split(' ').next()).unwrap_or(line).to_string()).collect()
    };
    let all: Vec<&str> = holds.iter().copied().chain(limits.iter().copied()).collect();
    for (i, (flags, want)) in [
        ("--rules-version 4", with(&[], &holds)),
        ("--rules-version 4 --world payments", with(&[], &holds)),
        ("--rules-version 4 --hold-days 9", with(&["hold_days = 9"], &holds)),
        ("--rules-version 5", with(&[], &all)),
        ("--rules-version 5 --world fees --end-date 2028-06-02", with(&[], &all)),
        ("--rules-version 5 --request-limit-max 77 --uncleared-permille 3", with(&["request_limit_max = 77", "uncleared_permille = 3"], &all)),
        // The set of version 4 keeps its own term.
        ("--rules-version 5 --world expiry", with(&["hold_days = 3", "uncleared_permille = 600"], &all)),
    ]
    .into_iter()
    .enumerate()
    {
        for command in ["generate", "run"] {
            let name = format!("{command}-{i}");
            let end = if flags.contains("--end-date") { "" } else { " --end-date 2028-01-02" };
            let e = card_year(&parent, &split(&format!("{command} {flags} --accounts 3{end} --dir {name}")));
            assert_eq!(e.code, Some(0), "{flags}: {e:?}");
            let want = if flags.ends_with("expiry") { want.iter().zip(&all).map(|(w, _)| w.clone()).collect() } else { want.clone() };
            let found = settings(&parent.join(&name));
            if flags.ends_with("expiry") {
                assert_eq!(found[2..], want[2..], "{flags}");
                assert_eq!(found[..2], WorldParams::expiry().tap(4)[..2], "{flags}");
            } else {
                assert_eq!(found, want, "{command} {flags}");
            }
        }
    }
}

// @spec NC-GYM-CARD-RULES-WIRE-143, NC-GYM-CARD-RULES-LIFE-003, NC-GYM-CARD-PROOF-1051
#[test]
fn a_manifest_states_the_late_fees_and_the_term_of_a_hold_that_neither_a_flag_nor_the_set_gives() {
    let parent = scratch("default-parameters");
    let short = "--accounts 3 --end-date 2028-01-02";
    for (i, (flags, first, repeat)) in
        [("", 3_000, 4_100), (" --late-fee-first 9", 9, 4_100), (" --late-fee-repeat 0", 3_000, 0), (" --world payments", 3_000, 4_100)].into_iter().enumerate()
    {
        for version in 3..=5 {
            for command in ["generate", "run"] {
                let name = format!("{command}-{version}-{i}");
                let e = card_year(&parent, &split(&format!("{command} --rules-version {version}{flags} {short} --dir {name}")));
                assert_eq!(e.code, Some(0), "{e:?}");
                let stated = text(parent.join(&name).join("ingress.manifest"));
                let of = |key: &str| stated.lines().find_map(|l| l.strip_prefix(&format!("{key} = "))).map(str::to_owned);
                assert_eq!((of("late_fee_first"), of("late_fee_repeat")), (Some(first.to_string()), Some(repeat.to_string())), "{name}");
                assert_eq!(of("hold_days"), (version >= 4).then(|| "7".to_owned()), "{name}");
            }
        }
    }
}

/// The lines of the settings of versions 4 and 5 that a set has at a version.
trait Tap {
    fn tap(self, version: u32) -> Vec<String>;
}

impl Tap for WorldParams {
    fn tap(mut self, version: u32) -> Vec<String> {
        self.set_rules_version(version).unwrap();
        let of = |l: &&str| l.starts_with("hold_days") || l.starts_with("uncleared") || l.starts_with("request_limit");
        self.lines().lines().filter(of).map(str::to_owned).collect()
    }
}

const HOLD_FLAGS: [&str; 2] = ["--hold-days 5", "--uncleared-permille 5"];
const LIMIT_FLAGS: [&str; 5] =
    ["--request-limit-permille 5", "--request-limit-min 5", "--request-limit-max 5", "--request-limit-first-day 5", "--request-limit-spread-days 5"];

// @spec NC-GYM-CARD-PROOF-1192, NC-GYM-CARD-PROOF-1238, NC-GYM-CARD-PROOF-1050
#[test]
fn a_setting_that_the_version_of_the_flags_lacks_is_refused_whatever_the_directory_holds() {
    for (flags, lacking) in [(&HOLD_FLAGS[..], &["", "--rules-version 1", "--rules-version 2", "--world payments", "--rules-version 3", "--world fees"][..]), (&LIMIT_FLAGS, &["", "--rules-version 1", "--world payments", "--rules-version 3", "--rules-version 4", "--world expiry"]), (&["--late-fee-first 5", "--late-fee-repeat 5"], &["", "--rules-version 1", "--world payments"])] {
        for flag in flags {
            for version in lacking {
                let version = if version.is_empty() { String::new() } else { format!(" {version}") };
                refused_before_anything_exists("lacking", &[&format!("generate{version} {flag} --dir d"), &format!("run {flag}{version} --dir d")]);
            }
        }
    }
    // The stream there has the setting; the parameters of the command line do not.
    let dir = copy(&finished(5).0, "lacking-over-5");
    let before = tree_but_locks(&dir);
    for flag in HOLD_FLAGS.iter().chain(&LIMIT_FLAGS) {
        for line in [format!("run --dir {{}} {flag}"), format!("run --dir {{}} --rules-version 3 {flag}"), format!("generate --dir {{}} {flag}")] {
            let e = on_dir(&dir, &line);
            assert_eq!(e.code, Some(64), "{line}: {e:?}");
            assert_eq!(tree_but_locks(&dir), before, "{line}");
        }
    }
}

// @spec NC-GYM-CARD-PROOF-646, NC-GYM-CARD-PROOF-048
#[test]
fn a_directory_of_version_5_is_not_the_stream_of_a_command_line_that_names_a_lower_version() {
    for (held, asked) in [(5, 1), (5, 4), (4, 5), (4, 3)] {
        let dir = copy(&finished(held).0, "other-version");
        let before = tree_but_locks(&dir);
        for fresh in ["", " --fresh"] {
            let e = on_dir(&dir, &format!("run --dir {{}} --rules-version {asked}{fresh}"));
            assert_eq!(e.code, Some(65), "{asked} over {held}: {e:?}");
            assert!(e.last_error_line().contains("CARD-E-STREAM-DIFFERS"), "{asked} over {held}: {e:?}");
            assert_eq!(tree_but_locks(&dir), before, "{asked} over {held}");
        }
    }
    // The stream of `slice` at a version is another one than that of `slice` at each other version.
    let parent = scratch("slice-of-each-version");
    for held in 1..=5 {
        let made = card_year(&parent, &split(&format!("generate --rules-version {held} --end-date 2028-01-02 --dir d{held}")));
        assert_eq!(made.code, Some(0), "{made:?}");
        let before = tree_but_locks(&parent.join(format!("d{held}")));
        for asked in (1..=5).filter(|asked| *asked != held) {
            let e = card_year(&parent, &split(&format!("run --rules-version {asked} --end-date 2028-01-02 --dir d{held}")));
            assert_eq!(e.code, Some(65), "{asked} over {held}: {e:?}");
            assert!(e.last_error_line().contains("CARD-E-STREAM-DIFFERS"), "{asked} over {held}: {e:?}");
            assert_eq!(tree_but_locks(&parent.join(format!("d{held}"))), before, "{asked} over {held}");
        }
    }
}

// ---- a whole run of version 5 ----

/// Approval slots of the committed table: response code, state and flags of each that a request has used.
fn approvals(dir: &Path) -> Vec<(u8, u8, u8)> {
    let m = manifest_of(dir);
    let image = nc_gym_card::proof::image::Image::from_bytes(&read(dir.join("export.bin"))).unwrap();
    let first = 1 + u64::from(m.params.accounts) * u64::from(2 + m.statements_per_account);
    let slots = image.slots[64 * first as usize..].chunks(64);
    // `state` at byte 48, `response` at 49, `flags` at 50 of an APPROVAL slot.
    slots.filter(|s| s.iter().any(|b| *b != 0)).map(|s| (s[49], s[48], s[50])).collect()
}

// @spec NC-GYM-CARD-PROOF-1240, NC-GYM-CARD-PROOF-1194, NC-GYM-CARD-ENGINE-RUN-144
#[test]
fn a_run_of_version_4_or_5_ends_well_and_counts_what_its_version_adds() {
    for version in [4, 5] {
        // Two clearings are moved behind the end of the holds they belong to.
        let parent = scratch(&format!("counts-of-{version}"));
        let from = stream(version).display().to_string();
        let made = card_year(&parent, &split(&format!("mutate --from {from} --dir run --mutation clearing_after_expiry:2 --mutation-seed 0000000000000001")));
        assert_eq!(made.code, Some(0), "{made:?}");
        let dir = &parent.join("run");
        let e = on_dir(dir, "run --dir {} --keep-images all");
        assert_eq!((e.code, e.err.as_str()), (Some(0), ""), "{e:?}");
        let used = approvals(dir);
        let count = |of: fn(&(u8, u8, u8)) -> bool| used.iter().filter(|a| of(a)).count();
        let (limited, expired, after_end) = (count(|a| a.0 == 5), count(|a| a.1 == 4), count(|a| a.2 & 4 != 0));
        assert!(expired > 2 && after_end == 2 && (limited > 5) == (version == 5), "{version}: {limited}, {expired}, {after_end}");
        assert_eq!(e.line("rules"), version.to_string());
        let mut names = vec!["NONE", "APPROVED", "DECLINED_FUNDS", "DECLINED_NOT_OPEN", "DECLINED_NO_ROUTE"];
        names.extend((version == 5).then_some("DECLINED_LIMIT"));
        names.push("UNLOGGED");
        let found: Vec<&str> = e.line("responses").split(' ').map(|p| p.split(':').next().unwrap()).collect();
        assert_eq!(found, names);
        assert_eq!(e.line("responses").contains(&format!(" DECLINED_LIMIT:{limited} ")), version == 5, "{}", e.line("responses"));
        assert!(e.line("states").ends_with(&format!(" EXPIRED:{expired}")), "{}", e.line("states"));
        assert!(e.line("flags").ends_with(&format!(" AFTER_END:{after_end}")), "{}", e.line("flags"));
        assert_eq!(text(dir.join("digest.txt")), e.out);
        // The oracle agrees at every barrier, on both sinks and on the table.
        let compared = on_dir(dir, "compare {} --epochs all");
        assert_eq!((compared.code, compared.err.as_str()), (Some(0), ""), "{compared:?}");
    }
}

/// The digest is computed again from the three files.
// @spec NC-GYM-CARD-PROOF-582, NC-GYM-CARD-PROOF-585
#[test]
fn a_run_of_each_version_from_2_on_names_it_behind_the_identity_and_has_the_digest_that_version_1_would_take() {
    let parent = scratch("line-and-digest");
    for version in 2..=5 {
        let e = card_year(&parent, &split(&format!("run --rules-version {version} --accounts 3 --end-date 2028-01-03 --dir d{version}")));
        assert_eq!(e.code, Some(0), "{e:?}");
        let labels: Vec<&str> = e.out.lines().take(3).map(|l| l.split(' ').next().unwrap()).collect();
        assert_eq!((labels, e.line("rules")), (vec!["identity", "rules", "stream"], version.to_string().as_str()));
        let mut bytes = b"nanocrick card-year digest 1\n".to_vec();
        for file in ["egress.bin", "dlq.bin", "export.bin"] {
            let content = read(parent.join(format!("d{version}")).join(file));
            bytes.extend((content.len() as u64).to_le_bytes());
            bytes.extend(content);
        }
        let digest: String = nc_gym_card::proof::digest::sha256(&bytes).iter().map(|b| format!("{b:02x}")).collect();
        assert_eq!(e.line("digest"), digest, "version {version}");
    }
}

// @spec NC-GYM-CARD-PROOF-1240, NC-GYM-CARD-PROOF-1194
#[test]
fn a_count_of_0_is_printed_beside_the_names_that_versions_4_and_5_add() {
    let parent = scratch("counts-of-0");
    for version in [4, 5] {
        let e = card_year(&parent, &split(&format!("run --rules-version {version} --accounts 3 --end-date 2028-01-03 --dir d{version}")));
        assert_eq!(e.code, Some(0), "{e:?}");
        assert_eq!(e.line("responses").contains(" DECLINED_LIMIT:0 UNLOGGED:"), version == 5, "{e:?}");
        assert!(e.line("states").ends_with(" EXPIRED:0") && e.line("flags").ends_with(" AFTER_END:0"), "{e:?}");
    }
}

// @spec NC-GYM-CARD-PROOF-1243
#[test]
fn a_decision_of_the_limit_is_reported_by_its_name() {
    let (dir, _) = finished(5);
    let e = on_dir(dir, "report decisions {}");
    assert_eq!(e.code, Some(0), "{e:?}");
    let used = approvals(dir);
    assert_eq!(e.out.lines().count(), used.len());
    let named = e.out.lines().filter(|l| l.contains(" DECLINED_LIMIT DECLINED ")).count();
    assert_eq!(named, used.iter().filter(|a| a.0 == 5).count());
    assert!(!e.out.contains('?'), "a code or a state without a name");
    let summary = on_dir(dir, "report summary {}");
    assert!(!summary.out.contains('?') && summary.line("responses").contains("DECLINED_LIMIT:"), "{summary:?}");
}

/// What a version does not have is named by no command over a stream of it.
// @spec NC-GYM-CARD-PROOF-1195, NC-GYM-CARD-PROOF-1241
#[test]
fn no_command_over_a_lower_version_names_what_a_higher_one_adds() {
    let parent = scratch("older-names");
    for version in 1..=4 {
        let e = card_year(&parent, &split(&format!("run --rules-version {version} --accounts 4 --end-date 2028-02-20 --dir d{version}")));
        assert_eq!(e.code, Some(0), "{e:?}");
        let dir = parent.join(format!("d{version}"));
        let mut said = e.out;
        for line in ["report statements {}", "report decisions {}", "report summary {}", "compare {}", "check {}"] {
            said += &on_dir(&dir, line).out;
        }
        let absent: &[&str] = if version == 4 { &["DECLINED_LIMIT", "VL1", "VL2", "VL3", "VL4", "VL5"] } else { &["DECLINED_LIMIT", "VL1", "VL5", "EXPIRED", "AFTER_END"] };
        for name in absent {
            assert!(!said.contains(name), "version {version} names {name}:\n{said}");
        }
        assert_eq!(said.contains("EXPIRED:"), version == 4);
        let told = format!("\nrules      {version}\n");
        assert_eq!(said.contains(&told), version > 1, "version {version}:\n{said}");
    }
}

// ---- a changed year ----

// @spec NC-GYM-CARD-PROOF-1245, NC-GYM-CARD-PROOF-1249, NC-GYM-CARD-PROOF-1251
// @spec NC-GYM-CARD-RULES-SWITCH-003, NC-GYM-CARD-RULES-SWITCH-004, NC-GYM-CARD-RULES-SWITCH-039
#[test]
fn a_year_that_changes_its_rules_at_a_savepoint_has_the_digest_of_one_that_did_not() {
    let (last, _) = around_the_first_limit();
    let m = manifest_of(stream(5));
    for (epoch, first, second) in [(1, "", ""), (9, " --partition 2,1", " --partition 1,3"), (last, " --partition 1,1,1 --batch 7", " --partition 1,1,1,1 --ring 1")] {
        let dir = copy(stream(5), "changed");
        let e = on_dir(&dir, &format!("run --dir {{}} --apply-rules 4 --stop-at-epoch {epoch}{first}"));
        assert_eq!((e.code, e.err.as_str()), (Some(0), ""), "{e:?}");
        let want = format!("identity   {}\nrules      5\nstart      fresh\nstopped    at epoch {epoch}, rules 4 applied\n", hex(&m.identity()));
        assert_eq!(e.out, want);
        assert!(!dir.join("export.bin").exists() && !dir.join("digest.txt").exists(), "a part has no result");
        for file in ["ingress.bin", "ingress.manifest"] {
            assert!(read(dir.join(file)) == read(stream(5).join(file)), "{file}");
        }
        assert_eq!(tsv(&dir, "epoch").len() as u64, epoch);
        assert_eq!(tsv(&dir, "applied"), [["applied", "0", "4"]]);
        assert!(text(dir.join("epochs.tsv")).starts_with("format 1\nlife\t0\t0\t0\napplied\t0\t4\nepoch\tclosed\t0\t1\t"), "the line stands behind that of its life");
        let e = on_dir(&dir, &format!("run --dir {{}}{second}"));
        assert_eq!((e.code, e.err.as_str()), (Some(0), ""), "{e:?}");
        assert_eq!(e.line("digest"), finished(5).1.line("digest"), "changed at epoch {epoch}");
        assert!(e.line("start").starts_with(&format!("resumed from epoch {epoch} at record ")), "{e:?}");
        assert_eq!(tsv(&dir, "applied").len(), 1, "the second life applies the version of the manifest");
        assert_eq!(Epochs::read(&dir).unwrap().applied, [AppliedLine { life: 0, version: 4 }]);
        // Of every epoch the same state, whichever life committed it.
        let states = |dir: &Path| -> Vec<Vec<String>> { tsv(dir, "epoch").into_iter().map(|line| line[3..].to_vec()).collect() };
        assert_eq!(states(&dir), states(&finished(5).0), "changed at epoch {epoch}");
        let compared = on_dir(&dir, "compare {} --epochs all");
        assert_eq!((compared.code, compared.err.as_str()), (Some(0), ""), "{compared:?}");
    }
}

// @spec NC-GYM-CARD-PROOF-1248, NC-GYM-CARD-PROOF-1249, NC-GYM-CARD-RULES-SWITCH-053
#[test]
fn a_first_part_asked_for_again_at_its_barrier_applies_nothing_and_ends_as_at_the_barrier() {
    let dir = copy(stream(5), "again");
    let first = first_part(&dir, 6);
    let before = tree(&dir);
    let again = first_part(&dir, 6);
    assert_eq!(again.out, first.out.replace("start      fresh\n", ""));
    assert_eq!(tree(&dir), before);
    let e = run_life(&life(&dir, Some(4), Some(6)));
    assert_eq!((e.code, e.out.as_str(), e.err.as_str()), (Some(0), "", ""), "{e:?}");
    assert_eq!(tree(&dir), before);
    // A later barrier of the same part goes on from there.
    let on = first_part(&dir, 8);
    assert!(on.line("start").starts_with("resumed from epoch 6 at record "), "{on:?}");
    assert_eq!(tsv(&dir, "applied"), [["applied", "0", "4"], ["applied", "1", "4"]]);
    // A life does the same as the command, and leaves the same.
    let by_life = copy(stream(5), "again-by-life");
    for epoch in [6, 8] {
        let e = run_life(&life(&by_life, Some(4), Some(epoch)));
        assert_eq!(e.code, Some(0), "{e:?}");
    }
    for file in ["epochs.tsv", "egress.bin", "dlq.bin", "sp.a", "sp.b"] {
        assert!(read(dir.join(file)) == read(by_life.join(file)), "{file}");
    }
    let e = run_life(&life(&by_life, None, None));
    assert_eq!(e.code, Some(0), "{e:?}");
    assert!(read(by_life.join("egress.bin")) == read(finished(5).0.join("egress.bin")));
}

/// Forty days make 41 epochs. What a part checked is counted over its own epochs; the rest was not asked of it or is done.
// @spec NC-GYM-CARD-PROOF-684, NC-GYM-CARD-PROOF-195
#[test]
fn a_first_part_that_checks_the_invariants_gives_the_stop_as_the_reason_for_the_epochs_it_left() {
    let dir = copy(stream(5), "first-part-checked");
    for (flags, checked, why) in [
        (" --apply-rules 4 --stop-at-epoch 10", 10, "the run was told to stop at epoch 10"),
        (" --apply-rules 4 --stop-at-epoch 12", 2, "the run was told to stop at epoch 12, and an earlier run committed the epochs up to 10"),
    ] {
        let e = on_dir(&dir, &format!("run --dir {{}} --check-invariants{flags}"));
        let line = format!("not done: invariants were asked for at 41 epochs and checked at {checked}; {why}\n");
        assert_eq!((e.code, e.err), (Some(2), line), "{flags}");
    }
}

// @spec NC-GYM-CARD-PROOF-1247, NC-GYM-CARD-ENGINE-RUN-216
#[test]
fn a_version_or_a_stop_that_the_engine_refuses_ends_run_and_life_with_its_code_and_changes_nothing() {
    let (_, after) = around_the_first_limit();
    let dir = copy(stream(5), "refused-change");
    first_part(&dir, 6);
    let before = tree_but_locks(&dir);
    for (version, stop, exit, code) in [
        (3, 9, 64, "CARD-E-VERSION"),
        (6, 9, 64, "CARD-E-VERSION"),
        (4, 700, 64, "CARD-E-VERSION"),
        (4, after, 64, "CARD-E-VERSION"),
        (4, 5, 64, "NC-E-USAGE"),
        (4, 0, 64, "NC-E-USAGE"),
    ] {
        let e = on_dir(&dir, &format!("run --dir {{}} --apply-rules {version} --stop-at-epoch {stop}"));
        assert_eq!((e.code, e.out.as_str()), (Some(exit), ""), "{version} up to {stop}: {e:?}");
        assert!(e.last_error_line().contains(code), "{version} up to {stop}: {e:?}");
        assert_eq!(tree_but_locks(&dir), before, "{version} up to {stop}");
        let e = run_life(&life(&dir, Some(version), Some(stop)));
        assert_eq!(e.code, Some(exit), "{version} up to {stop}: {e:?}");
        assert!(e.err.contains(code), "{version} up to {stop}: {e:?}");
        assert_eq!(tree_but_locks(&dir), before, "{version} up to {stop}");
    }
    // A stream of version 4 admits version 4 alone, and one that is yet to be made is not made for a version it lacks.
    let old = copy(stream(4), "refused-change-of-4");
    let e = on_dir(&old, "run --dir {} --apply-rules 3 --stop-at-epoch 6");
    assert!(e.code == Some(64) && e.last_error_line().contains("CARD-E-VERSION"), "{e:?}");
    refused_before_anything_exists("change-of-nothing", &["run --dir d --rules-version 4 --apply-rules 3 --stop-at-epoch 6", "run --dir d --rules-version 5 --apply-rules 4 --stop-at-epoch 6 --partition 2,2"]);
}

// @spec NC-GYM-CARD-PROOF-1246
#[test]
fn a_version_without_a_stop_a_stop_without_a_version_and_either_beside_another_way_to_run_are_usage_errors() {
    let plan = "commit:2:9:57@1,2/b7/r2/v1+0,0,0x0000000000000000";
    let both = "--apply-rules 4 --stop-at-epoch 6";
    let mut lines = vec![
        "run --dir d --apply-rules 4".to_owned(),
        "run --dir d --stop-at-epoch 6".into(),
        "run --dir d --stop-at-epoch 6 --unchecked-change".into(),
        "run --dir d --apply-rules x --stop-at-epoch 6".into(),
        "run --dir d --apply-rules 4 --stop-at-epoch".into(),
        format!("run --dir d {both} --apply-rules 4"),
        format!("run --dir d {both} --unchecked-change --unchecked-change"),
        "generate --dir d --apply-rules 4".into(),
    ];
    for given in [both, "--apply-rules 4 --unchecked-change"] {
        for other in ["--kill-seed 1", "--kill-seed 1 --kills 2", &format!("--kill-at {plan}"), "--fresh", "--keep-images all", "--keep-images 3", "--pause-at 9"] {
            lines.push(format!("run --dir d {given} {other}"));
            lines.push(format!("run {other} --dir d {given}"));
        }
    }
    for line in &lines {
        assert_eq!(cli::parse(&split(line)).map(|_| ()).unwrap_err().exit, 64, "{line}");
    }
    let dir = copy(stream(5), "change-usage");
    first_part(&dir, 6);
    let before = tree_but_locks(&dir);
    for line in &lines {
        let e = on_dir(&dir, &line.replace("--dir d", "--dir {}"));
        assert_eq!(e.code, Some(64), "{line}: {e:?}");
        assert_eq!(tree_but_locks(&dir), before, "{line}");
    }
}

// @spec NC-GYM-CARD-PROOF-1245, NC-GYM-CARD-PROOF-1250
#[test]
fn the_flags_of_a_change_reach_the_options_of_the_engine() {
    let options = |line: &str| match cli::parse(&split(line)) {
        Ok(Command::Run(args)) => args.options(),
        other => panic!("`{line}`: {other:?}"),
    };
    let told = |o: &Options| (o.apply_version, o.stop_at_epoch, o.unchecked_change);
    assert_eq!(told(&options("run")), (None, None, false));
    assert_eq!(told(&options("run --apply-rules 4 --stop-at-epoch 17")), (Some(4), Some(17), false));
    assert_eq!(told(&options("run --stop-at-epoch 17 --unchecked-change --apply-rules 4")), (Some(4), Some(17), true));
    assert_eq!(told(&options("run --apply-rules 4 --unchecked-change")), (Some(4), None, true));
    assert_eq!(told(&options("run --unchecked-change")), (None, None, true));
    assert_eq!(options("run --partition 1,2 --batch 5 --apply-rules 4 --stop-at-epoch 17").topology.partition, Some(vec![1, 2]));
    // What a life is told is read back as it was written.
    for (apply_rules, stop, unchecked_change) in [(None, None, true), (Some(4), Some(17), false), (Some(4), None, true)] {
        let args = LifeArgs { unchecked_change, ..life(Path::new("d"), apply_rules, stop) };
        assert_eq!(LifeArgs::parse(&args.to_args()).unwrap(), args);
    }
}

// @spec NC-GYM-CARD-PROOF-1250, NC-GYM-CARD-RULES-SWITCH-043
#[test]
fn unchecked_change_lets_version_4_pass_the_first_limit_and_changes_no_other_run() {
    let (last, after) = around_the_first_limit();
    // Without the two other flags, and with a barrier that is offered: what the run without it does.
    let dir = copy(stream(5), "unchecked-throughout");
    let e = on_dir(&dir, "run --dir {} --unchecked-change");
    assert_eq!((e.code, e.line("digest")), (Some(0), finished(5).1.line("digest")), "{e:?}");
    assert!(tsv(&dir, "applied").is_empty());
    let dir = copy(stream(5), "unchecked-offered");
    let e = on_dir(&dir, &format!("run --dir {{}} --apply-rules 4 --stop-at-epoch {last} --unchecked-change"));
    let checked = copy(stream(5), "checked-offered");
    assert_eq!(e.out, first_part(&checked, last).out);
    for file in ["epochs.tsv", "egress.bin", "dlq.bin", "sp.a", "sp.b"] {
        assert!(read(dir.join(file)) == read(checked.join(file)), "{file}");
    }
    // Past the limit: refused without the flag, and with it the limit is a dead letter.
    let e = on_dir(&dir, &format!("run --dir {{}} --apply-rules 4 --stop-at-epoch {after} --unchecked-change"));
    assert_eq!(e.code, Some(0), "{e:?}");
    assert!(records(&read(dir.join("dlq.bin"))).iter().any(|r| r.category_code == 6));
    // To the end, where the numbers the manifest gives for version 5 are not asked of it.
    let dir = copy(stream(5), "unchecked-to-the-end");
    let e = on_dir(&dir, "run --dir {} --apply-rules 4 --unchecked-change");
    assert_eq!(e.code, Some(0), "{e:?}");
    assert_ne!(e.line("digest"), finished(5).1.line("digest"));
    assert_eq!(tsv(&dir, "applied"), [["applied", "0", "4"]]);
    // A life is told the same.
    let dir = copy(stream(5), "unchecked-life");
    let e = run_life(&LifeArgs { unchecked_change: true, ..life(&dir, Some(4), Some(after)) });
    assert_eq!(e.code, Some(0), "{e:?}");
    assert_eq!(run_life(&life(&copy(stream(5), "checked-life"), Some(4), Some(after))).code, Some(64));
}

/// The files change after the part has run and before the command compares them with what it wrote.
// @spec NC-GYM-CARD-PROOF-677
#[test]
fn a_first_part_whose_files_changed_under_it_ends_with_65_and_marks_the_directory() {
    let (last, _) = around_the_first_limit();
    let part = |name: &str, change: fn(&Path)| {
        let dir = copy(stream(5), name);
        let line = split(&format!("run --dir {} --apply-rules 4 --stop-at-epoch {last}", dir.display()));
        let Ok(Command::Run(args)) = cli::parse(&line) else { panic!("{line:?}") };
        let mut out = Vec::new();
        let end = nc_gym_card::proof::run_cmd::run_with(&args, &mut out, &mut Interfering::new(change, |_| ()));
        (dir, end.map(|end| end.exit_code()), String::from_utf8(out).unwrap())
    };
    let (dir, end, out) = part("part-left-alone", |_| ());
    assert_eq!((end.unwrap(), tsv(&dir, "changed").len()), (0, 0));
    assert!(out.ends_with(&format!("stopped    at epoch {last}, rules 4 applied\n")), "{out}");
    let changes: [(&str, fn(&Path)); 4] = [
        ("part-egress-longer", |d| append(d.join("egress.bin"), &[7; 10])),
        ("part-dead-letter", |d| append(d.join("dlq.bin"), &[7; 128])),
        ("part-egress-gone", |d| lose(d, &["egress.bin"])),
        ("part-newest-image", |d| flip(newest_image(d), 5_000)),
    ];
    for (name, change) in changes {
        let (dir, end, out) = part(name, change);
        let e = end.expect_err(name);
        assert_eq!((e.exit, e.code, out.as_str()), (65, Some("CARD-E-CHANGED"), ""), "{name}: {e}");
        assert!(text(dir.join("epochs.tsv")).ends_with("\nchanged\n"), "{name}");
        let next = on_dir(&dir, "run --dir {}");
        assert_eq!((next.code, next.out.as_str()), (Some(65), ""), "{name}: {next:?}");
        assert!(next.last_error_line().contains("CARD-E-CHANGED"), "{name}: {next:?}");
    }
}

/// The partition is judged by the version the process applies to the stream that is there, not by that of the flags.
// @spec NC-GYM-CARD-PROOF-530, NC-GYM-CARD-PROOF-711, NC-GYM-CARD-ENGINE-RUN-225
#[test]
fn a_partition_is_judged_by_the_version_applied_to_the_stream_of_the_directory() {
    let plan = |partition: &str| format!("run --dir {{}} --kill-at commit:2:9:-@{partition}/b7/r2/v1+0,0,0x0000000000000000");
    let part = "--apply-rules 4 --stop-at-epoch 6";
    for (version, line, exit) in [
        (5, "run --dir {} --partition 2,2".to_owned(), 0),
        (5, "run --dir {} --partition 4 --fresh".into(), 0),
        (5, "run --dir {} --partition 1,1,1".into(), 64),
        (5, "run --dir {} --partition 1,1,1 --fresh".into(), 64),
        (5, plan("1,2"), 64),
        (5, plan("1,2,1"), 0),
        (5, format!("run --dir {{}} {part} --partition 1,1,1"), 0),
        (5, format!("run --dir {{}} {part} --partition 2,2"), 64),
        (4, "run --dir {} --partition 2,2".into(), 64),
        (4, "run --dir {} --partition 1,2".into(), 0),
        (4, plan("2,2"), 64),
    ] {
        let dir = copy(stream(version), "partition-of-the-stream");
        let before = tree(&dir);
        let e = on_dir(&dir, &line);
        assert_eq!(e.code, Some(exit), "version {version}, `{line}`: {e:?}");
        if exit == 64 {
            assert!(e.last_error_line().contains("NC-E-USAGE") || e.last_error_line().contains("partition"), "{e:?}");
            assert_eq!(tree(&dir), before, "version {version}, `{line}`: not even a lock file");
        }
    }
}

/// A run of version 5 killed at several points, each resumed, ends as the uninterrupted one.
// @spec NC-GYM-CARD-PROOF-1237, NC-GYM-CARD-ENGINE-RUN-144
#[test]
fn a_kill_run_of_version_5_has_the_digest_of_the_run_without_a_kill() {
    let dir = copy(stream(5), "killed");
    let e = on_dir(&dir, "run --dir {} --kill-seed 5 --kills 6");
    assert_eq!(e.code, Some(0), "{e:?}");
    assert!(e.out.lines().any(|l| l == format!("digest     {}", finished(5).1.line("digest"))), "{e:?}");
}

// ---- the line `applied` ----

// @spec NC-GYM-CARD-PROOF-1251, NC-GYM-CARD-PROOF-1252
#[test]
fn an_applied_line_is_written_behind_its_life_and_read_only_there() {
    let dir = copy(stream(5), "applied");
    let lines = [LifeLine { life: 0, epoch_id: 0, ingress: 0 }, LifeLine { life: 1, epoch_id: 2, ingress: 20 }];
    let mut w = EpochsWriter::open(&dir).unwrap();
    w.life(&lines[0], Some(4)).unwrap();
    w.life(&lines[1], None).unwrap();
    assert_eq!(text(dir.join("epochs.tsv")), "format 1\nlife\t0\t0\t0\napplied\t0\t4\nlife\t1\t2\t20\n");
    let read = Epochs::read(&dir).unwrap();
    assert_eq!((read.lives, read.applied), (lines.to_vec(), vec![AppliedLine { life: 0, version: 4 }]));
    let (life, epoch) = ("life\t0\t0\t0\n", epoch_text("closed", 0, 1));
    let of_4 = copy(stream(4), "applied-beside-4");
    for (what, dir, body, line) in [
        ("before any life", &dir, "applied\t0\t4\n".to_owned(), 2),
        ("of another life", &dir, format!("{life}applied\t1\t4\n"), 3),
        ("behind an epoch", &dir, format!("{life}{epoch}applied\t0\t4\n"), 4),
        ("a second one", &dir, format!("{life}applied\t0\t4\napplied\t0\t4\n"), 4),
        ("the version of the manifest", &dir, format!("{life}applied\t0\t5\n"), 3),
        ("version 3", &dir, format!("{life}applied\t0\t3\n"), 3),
        ("version 6", &dir, format!("{life}applied\t0\t6\n"), 3),
        ("no number", &dir, format!("{life}applied\t0\t04x\n"), 3),
        ("a field more", &dir, format!("{life}applied\t0\t4\t\n"), 3),
        ("beside a manifest of version 4", &of_4, format!("{life}applied\t0\t4\n"), 3),
    ] {
        std::fs::write(dir.join("epochs.tsv"), format!("format 1\n{body}")).unwrap();
        let e = Epochs::read(dir).unwrap_err();
        assert_eq!((e.exit, e.code), (65, Some("CARD-E-EVIDENCE")), "{what}: {e}");
        assert!(e.message.contains(&format!("line {line} ")), "{what}: {e}");
    }
}

/// Each command that reads `epochs.tsv` refuses the line where it does not belong.
// @spec NC-GYM-CARD-PROOF-1252
#[test]
fn every_command_that_reads_the_evidence_refuses_a_misplaced_applied_line() {
    for version in [4, 5] {
        let dir = copy(&finished(version).0, "applied-commands");
        let known = text(dir.join("epochs.tsv"));
        let spoilt = if version == 4 { known.replacen("life\t0\t0\t0\n", "life\t0\t0\t0\napplied\t0\t4\n", 1) } else { format!("{known}applied\t0\t4\n") };
        assert_ne!(spoilt, known);
        std::fs::write(dir.join("epochs.tsv"), spoilt).unwrap();
        let before = tree_but_locks(&dir);
        for line in ["run --dir {}", "compare {}", "check {}", "report summary {}", "export {}"] {
            let e = on_dir(&dir, line);
            assert_eq!(e.code, Some(65), "version {version}, {line}: {e:?}");
            assert!(e.last_error_line().contains("CARD-E-EVIDENCE"), "version {version}, {line}: {e:?}");
            assert_eq!(tree_but_locks(&dir), before, "version {version}, {line}");
        }
    }
}
