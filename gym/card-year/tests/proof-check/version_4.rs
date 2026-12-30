// lane: proof-check
//! Rules version 4 before the checker follows it: a run is made and its images are judged by no invariant. Every
//! command that was asked for the invariants names them as skipped and ends with 2, never with a pass.
use super::*;
use nc_gym_card::proof::check::NOT_FOLLOWED;
use nc_gym_card::wire::{state, ApprovalSlot};

/// The names of version 4, in the order of the output.
fn names() -> Vec<String> {
    let numbered = (1..=30).map(|n| format!("V{n}"));
    numbered.chain(["INV-029", "recon_breaks", "ticks_ignored", "approval_flags"].map(str::to_owned)).collect()
}

/// A stream of version 4 in which holds end by time: the set `expiry` with fewer accounts and days.
fn stream_of_4(name: &str) -> (PathBuf, u64) {
    let d = scratch(name).join("run");
    let manifest = generate(&WorldParams { accounts: 4, end_date: 21_198, ..WorldParams::expiry() }, &d).unwrap();
    assert_eq!(manifest.rules_version(), 4);
    (d, manifest.records.checkpoint)
}

fn stdout(o: &Output) -> String {
    String::from_utf8_lossy(&o.stdout).into_owned()
}

/// What `check` printed: nothing evaluated, all 34 skipped for the version, no violation, and why it is no pass.
#[track_caller]
fn judges_nothing(o: &Output) {
    ends(o, 2);
    let out = stdout(o);
    assert!(out.lines().any(|l| l == "evaluated  none"), "{out}");
    let skipped: Vec<&str> = out.lines().filter(|l| l.starts_with("skipped")).collect();
    assert_eq!(skipped, names().iter().map(|n| format!("skipped    {n}: {NOT_FOLLOWED}")).collect::<Vec<_>>());
    assert!(out.lines().any(|l| l == "violations 0"), "{out}");
    let err = String::from_utf8_lossy(&o.stderr);
    assert!(err.contains(&format!("not done: no invariant was evaluated; {NOT_FOLLOWED}")), "{err}");
}

// @spec NC-GYM-CARD-PROOF-188, NC-GYM-CARD-PROOF-015
#[test]
fn check_names_every_invariant_of_version_4_as_skipped_and_does_not_pass() {
    let (d, _) = stream_of_4("version-4");
    ends(&card(&["run", "--dir", s(&d), "--keep-images", "all"]), 0);
    let (h, slots) = read(&newest(&d));
    let expired = slots.chunks_exact(64).skip(1).filter(|slot| ApprovalSlot(<&[u8; 64]>::try_from(*slot).unwrap()).state() == state::EXPIRED).count();
    assert!(expired > 0, "no hold ended by time");

    judges_nothing(&card(&["check", s(&d)]));
    let earlier = kept(&d, h.epoch_id - 2);
    judges_nothing(&card(&["check", s(&d), "--previous", s(&earlier)]));
    judges_nothing(&check_image(&d, &newest(&d), &[]));
    judges_nothing(&check_image(&d, &newest(&d), &["--previous", s(&earlier)]));

    // What the command judges beside the invariants still fails it.
    let egress = std::fs::read(d.join("egress.bin")).unwrap();
    std::fs::write(d.join("egress.bin"), &egress[..egress.len() - 128]).unwrap();
    let o = card(&["check", s(&d)]);
    ends(&o, 1);
    assert!(text(&o).contains("records of egress.bin"), "{}", text(&o));
}

// @spec NC-GYM-CARD-PROOF-194, NC-GYM-CARD-PROOF-195, NC-GYM-CARD-PROOF-188
#[test]
fn a_run_of_version_4_asked_for_the_invariants_counts_no_epoch_as_checked() {
    let (d, epochs) = stream_of_4("version-4-run");
    for more in [&[][..], &["--kill-seed", "1", "--kills", "2"]] {
        let o = card(&[&["run", "--dir", s(&d), "--check-invariants"], more].concat());
        ends(&o, 2);
        assert_eq!(checked_line(&o), format!("checked    0 of {epochs} epochs incomplete, exit 2"));
        let all = text(&o);
        assert!(all.contains(&format!("V1 to V30, INV-029, recon_breaks, ticks_ignored and approval_flags are skipped: {NOT_FOLLOWED}")), "{all}");
        assert!(!all.contains("failed:") && !all.contains("an earlier run committed"), "{all}");
    }
    ends(&card(&["compare", s(&d), "--epochs", "last"]), 0);
}
