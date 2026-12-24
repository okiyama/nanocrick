// lane: proof-core
//! Images and manifests made by hand, read with the layouts and the run constants of the sibling leaves, and
//! `report` over them. No pipeline runs here.
use crate::support::*;
use nc_gym_card::proof::digest::StateCounts;
use nc_gym_card::proof::image::{check_belongs, Image, RunTag, UNTAGGED};
use nc_gym_card::run::run_constants;
use nc_gym_card::world::{Derivation, Manifest};
use std::path::PathBuf;

const AT: At = At { epoch: 4, ingress: 40, egress: 8, dlq: 1 };

/// 3 accounts, 2 statements and 4 approvals each: STATEMENT(a, c) = 7 + 2a + c, APPROVAL(a, n) = 13 + 4a + n.
fn world() -> Manifest {
    manifest(small_params(40), 41, Derivation::None, &[0; 5_120])
}

fn tag_of(m: &Manifest) -> u64 {
    u64::from_le_bytes(sha256(&m.to_bytes())[..8].try_into().unwrap())
}

/// The slots of `world()` with this run tag. Offsets are those of `rules-design.md` §4, written out.
fn slots(tag: u64) -> Vec<(u32, [u8; 64])> {
    let mut v = Vec::new();
    let mut set = |id: u32, fields: &[(usize, &[u8])]| {
        let mut s = [0; 64];
        for (offset, bytes) in fields {
            put(&mut s, *offset, bytes);
        }
        v.push((id, s));
    };
    set(0, &[(0, &tag.to_le_bytes()), (24, &8u32.to_le_bytes()), (28, &7u32.to_le_bytes())]);
    for (id, posted, held) in [(4, -50i64, 0i64), (5, 700, 300), (6, 1_000, 20)] {
        set(id, &[(0, &posted.to_le_bytes()), (8, &held.to_le_bytes())]);
    }
    // purchases, new balance, closing day, cycle, status 1
    for (id, purchases, balance, closing, cycle) in [(9, 1_234i64, 5_678i64, 21_198u32, 0u16), (10, 4_321, 8_765, 21_229, 1), (11, 77, 88, 21_190, 0)] {
        set(id, &[(8, &purchases.to_le_bytes()), (16, &balance.to_le_bytes()), (24, &closing.to_le_bytes()), (38, &cycle.to_le_bytes()), (40, &[1])]);
    }
    // legs, state, response, flags; account 1's request 3 and most others were never made
    for (id, legs, state, response, flags) in [(13, 2, 2, 0, 1), (17, 3, 2, 1, 0), (18, 1, 3, 2, 0), (19, 1, 1, 1, 0), (22, 1, 0, 15, 0), (24, 3, 2, 1, 2)] {
        set(id, &[(0, &[legs]), (48, &[state, response, flags])]);
    }
    v
}

const LINES: &str = "responses  NONE:1 APPROVED:3 DECLINED_FUNDS:1 DECLINED_NOT_OPEN:0 DECLINED_NO_ROUTE:0 UNLOGGED:1
states     PENDING:1 OPEN:1 CLEARED:3 DECLINED:1
flags      NO_APPROVAL:1 OVER_CLEARED:1
statements 3 cut
balances   1650 posted, 320 held
world      recon_breaks:7 ticks_ignored:8
";

// FORK: approvals are counted when their slot holds anything, so the unused slots do not appear as NONE and PENDING.
// @spec NC-GYM-CARD-PROOF-042, NC-GYM-CARD-PROOF-043
#[test]
#[ignore = "needs lanes wire, world-params, run-assemble"]
fn the_counts_of_the_text_are_read_from_the_slots_of_an_image() {
    let m = world();
    let image = Image::from_bytes(&image_bytes(25, PROFILE, AT, &slots(1))).unwrap();
    assert_eq!(StateCounts::of(&image, &run_constants(&m).unwrap()).render(), LINES);
}

// @spec NC-GYM-CARD-PROOF-536, NC-GYM-CARD-PROOF-537, NC-GYM-CARD-PROOF-538
#[test]
#[ignore = "needs lanes wire, world-params, run-assemble"]
fn an_image_belongs_to_a_manifest_by_its_slot_count_its_profile_and_its_run_tag() {
    let m = world();
    let tag = tag_of(&m);
    for (name, slot_count, profile, run_tag, want) in [
        ("its own", 25, PROFILE, tag, Some(RunTag::Own)),
        ("no tag", 25, PROFILE, 0, Some(RunTag::Absent)),
        ("another run's tag", 25, PROFILE, tag ^ 1, None),
        ("a tag that differs in its last byte", 25, PROFILE, tag ^ 1 << 56, None),
        ("one slot more", 26, PROFILE, tag, None),
        ("another profile", 25, PROFILE + 1, tag, None),
        ("one slot more and no tag", 26, PROFILE, 0, None),
        ("another profile and no tag", 25, PROFILE + 1, 0, None),
    ] {
        let image = Image::from_bytes(&image_bytes(slot_count, profile, AT, &slots(run_tag))).unwrap();
        match (check_belongs(&image, &m), want) {
            (Ok(got), Some(want)) => assert_eq!(got, want, "{name}"),
            (Err(e), None) => assert_eq!((e.exit, e.code), (65, Some("CARD-E-IMAGE-FOREIGN")), "{name}"),
            (got, _) => panic!("{name}: {got:?}"),
        }
    }
}

/// `i.img`, an image with this tag, and `m`, its manifest, in a new directory.
fn beside(name: &str, run_tag: impl Fn(u64) -> u64, slot_count: u64) -> PathBuf {
    let dir = scratch(name);
    let m = world();
    std::fs::write(dir.join("m"), m.to_bytes()).unwrap();
    std::fs::write(dir.join("i.img"), image_bytes(slot_count, PROFILE, AT, &slots(run_tag(tag_of(&m))))).unwrap();
    dir
}

// @spec NC-GYM-CARD-PROOF-536, NC-GYM-CARD-PROOF-537, NC-GYM-CARD-PROOF-538
#[test]
#[ignore = "needs lanes wire, world-params, run-assemble, proof-check"]
fn report_and_check_refuse_a_foreign_image_and_say_when_one_carries_no_tag() {
    let commands = [&["report", "statements"][..], &["report", "decisions"], &["report", "summary"], &["check"]];
    for command in commands {
        let run = |dir: &PathBuf| card_year(dir, &[command, &["i.img", "--manifest", "m"]].concat());
        for (name, dir) in [("tag", beside("foreign-tag", |t| t ^ 1, 25)), ("slot count", beside("foreign-count", |t| t, 26))] {
            let e = run(&dir);
            assert_eq!(e.code, Some(65), "{command:?}, {name}: {e:?}");
            assert!(e.last_error_line().contains("CARD-E-IMAGE-FOREIGN"), "{command:?}, {name}: {e:?}");
        }
        let untagged = run(&beside("no-tag", |_| 0, 25));
        assert_ne!(untagged.code, Some(65), "{command:?}: {untagged:?}");
        assert!(format!("{}{}", untagged.out, untagged.err).contains(UNTAGGED), "{command:?}: {untagged:?}");
        let own = run(&beside("own-tag", |t| t, 25));
        assert_ne!(own.code, Some(65), "{command:?}: {own:?}");
        assert!(!format!("{}{}", own.out, own.err).contains(UNTAGGED), "{command:?}: {own:?}");
    }
    // The image given with `--previous` is judged like the first.
    let dir = beside("foreign-previous", |t| t, 25);
    std::fs::copy(beside("foreign-tag", |t| t ^ 1, 25).join("i.img"), dir.join("j.img")).unwrap();
    let e = card_year(&dir, &["check", "i.img", "--manifest", "m", "--previous", "j.img"]);
    assert_eq!(e.code, Some(65), "{e:?}");
    assert!(e.last_error_line().contains("CARD-E-IMAGE-FOREIGN"), "{e:?}");
}

/// The lines of a report that begin with this word.
fn entries<'a>(e: &'a Ended, word: &str) -> Vec<&'a str> {
    e.out.lines().filter(|l| l.split(' ').next() == Some(word)).collect()
}

// @spec NC-GYM-CARD-PROOF-010, NC-GYM-CARD-PROOF-011, NC-GYM-CARD-PROOF-012
#[test]
#[ignore = "needs lanes wire, world-params, run-assemble"]
fn reports_print_an_entry_per_cut_statement_and_per_recorded_request_of_the_account_asked_for() {
    let dir = beside("report", |t| t, 25);
    let report = |kind: &str, account: &[&str]| {
        let e = card_year(&dir, &[&["report", kind, "i.img", "--manifest", "m"], account].concat());
        assert_eq!(e.code, Some(0), "{e:?}");
        e
    };
    let one = report("statements", &["--account", "1"]);
    let lines = entries(&one, "statement");
    assert_eq!(lines.len(), 2, "{one:?}");
    for (line, parts) in lines.iter().zip([["account 1", "cycle 0", "1234", "5678", "2028-01-15"], ["account 1", "cycle 1", "4321", "8765", "2028-02-15"]]) {
        for part in parts {
            assert!(line.contains(part), "{part} is missing from: {line}");
        }
    }
    assert_eq!(entries(&report("statements", &["--account", "0"]), "statement").len(), 0);
    assert_eq!(entries(&report("statements", &[]), "statement").len(), 3);

    let one = report("decisions", &["--account", "1"]);
    let lines = entries(&one, "request");
    assert_eq!(lines.len(), 3, "a request that was never made has no entry: {one:?}");
    for (line, words) in lines.iter().zip([["0", "APPROVED", "CLEARED"], ["1", "DECLINED_FUNDS", "DECLINED"], ["2", "APPROVED", "OPEN"]]) {
        let have: Vec<&str> = line.split_whitespace().collect();
        assert!(line.contains("account 1") && words.iter().all(|w| have.contains(w)), "{words:?}: {line}");
    }
    assert_eq!(entries(&report("decisions", &["--account", "0"]), "request").len(), 1);
    assert_eq!(entries(&report("decisions", &[]), "request").len(), 6);

    assert_eq!(report("summary", &[]).out, LINES);
}

// @spec NC-GYM-CARD-PROOF-534
#[test]
#[ignore = "needs lanes run-start, proof-check, proof-compare"]
fn a_run_directory_that_does_not_exist_is_a_missing_input_and_is_not_created() {
    let cwd = scratch("absent");
    for command in [&["report", "statements"][..], &["report", "decisions"], &["report", "summary"], &["check"], &["compare"]] {
        let e = card_year(&cwd, &[command, &["nowhere"]].concat());
        assert_eq!(e.code, Some(66), "{command:?}: {e:?}");
        assert!(e.last_error_line().contains("NC-E-INPUT-MISSING"), "{command:?}: {e:?}");
        assert!(tree(&cwd).is_empty(), "{command:?} created something");
    }
}
