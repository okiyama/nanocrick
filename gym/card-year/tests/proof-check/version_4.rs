// lane: proof-check
//! `check` and `run --check-invariants` on runs of rules version 4 that the generator and the pipeline made.
use super::*;

/// The numbered invariants a line of the output names.
fn numbered(o: &Output, line: &str) -> Vec<u8> {
    names_in(&stdout(o), line).iter().filter_map(|word| word.strip_prefix('V')?.parse().ok()).collect()
}

/// A stream of version 4 in which nothing has reached the end of its term: the set `expiry` with fewer accounts, for three days.
fn stream_of_4(name: &str) -> (PathBuf, u64) {
    let d = scratch(name).join("run");
    let manifest = generate(&WorldParams { accounts: 4, end_date: 21_186, ..WorldParams::expiry() }, &d).unwrap();
    assert_eq!(manifest.rules_version(), 4);
    (d, manifest.records.checkpoint)
}

// @spec NC-GYM-CARD-PROOF-174, NC-GYM-CARD-PROOF-188, NC-GYM-CARD-PROOF-190, NC-GYM-CARD-PROOF-194
#[test]
fn check_and_run_judge_a_run_of_version_4() {
    let (d, epochs) = stream_of_4("version-4");
    let o = card(&["run", "--dir", s(&d), "--check-invariants"]);
    ends(&o, 0);
    assert_eq!(checked_line(&o), format!("checked    {epochs} of {epochs} epochs"));
    let o = card(&["check", s(&d)]);
    ends(&o, 0);
    let evaluated = numbered(&o, "evaluated");
    assert!((1..=25).all(|n| evaluated.contains(&n)), "{}", text(&o));
}
