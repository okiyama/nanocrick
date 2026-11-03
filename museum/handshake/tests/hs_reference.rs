//! NC-MUSEUM-HS-010..015: the reference runs, their exports and the golden check.
mod common;
use common::*;
use std::collections::BTreeSet;
use std::path::PathBuf;

/// Runs the healthy scenario with the stop line of reference run `dir` (fixture g1) edited, expecting exit 1 at
/// that run, before its export and before any relay leg.
fn expect_reference_stop_line_failure(name: &str, dir: &str, edit: impl Fn(&str) -> String, needle: &str) {
    let env = Env::new(name);
    let line = String::from_utf8(env.get("g1", dir, "stderr")).unwrap();
    env.set_stop_line("g1", dir, edit(&line).trim_end());
    let o = env.run();
    o.assert_code(1);
    o.assert_stderr_has(&format!("handshake: FAIL fixture=G1 run={dir}: {needle}"));
    assert_eq!(env.runs().last().unwrap().dir, dir, "no run starts after the failing stop-line check\n{}", o.all());
    assert!(env.runs().iter().all(|c| !c.dir.starts_with("leg")), "no relay leg starts\n{}", o.all());
    assert_ne!(env.calls().last().unwrap().kind, "export", "a reference run whose stop line fails is not exported\n{}", o.all());
}

fn runs_named(env: &Env, dir: &str) -> Vec<Call> {
    env.runs().into_iter().filter(|c| c.dir == dir).collect()
}

// @spec NC-MUSEUM-HS-010
#[test]
fn each_reference_run_starts_in_its_own_newly_created_scratch_directory() {
    let env = Env::new("hs010");
    env.run().assert_code(0);
    let refs: Vec<Call> = env.runs().into_iter().filter(|c| c.dir.starts_with("ref-")).collect();
    assert_eq!(refs.len(), 9);
    let dirs: BTreeSet<PathBuf> = refs.iter().map(scratch_of).collect();
    assert_eq!(dirs.len(), 9, "one scratch directory per reference run");
    for c in &refs {
        let d = scratch_of(c);
        assert_eq!(c.path("--out").parent(), Some(d.as_path()), "egress file beside the savepoint base");
        assert_eq!(c.path("--dlq").parent(), Some(d.as_path()), "DLQ file beside the savepoint base");
        assert_eq!(c.state, "a=- b=- egress=- dlq=-", "{}/{} starts with no savepoint, egress or DLQ file", c.fx, c.dir);
    }
}

// @spec NC-MUSEUM-HS-011
#[test]
fn ref_e1_is_nc_rust_with_partition_3_and_stop_at_epoch_1() {
    let env = Env::new("hs011");
    env.run().assert_code(0);
    let runs = runs_named(&env, "ref-e1");
    assert_eq!(runs.len(), 3);
    for c in runs {
        assert_eq!(c.role, "nc-rust");
        assert_eq!(c.value("--partition"), Some("3"));
        assert_eq!(c.value("--stop-at-epoch"), Some("1"));
    }
}

// @spec NC-MUSEUM-HS-012
#[test]
fn ref_e2_is_nc_rust_with_partition_3_and_stop_at_epoch_2() {
    let env = Env::new("hs012");
    env.run().assert_code(0);
    let runs = runs_named(&env, "ref-e2");
    assert_eq!(runs.len(), 3);
    for c in runs {
        assert_eq!(c.role, "nc-rust");
        assert_eq!(c.value("--partition"), Some("3"));
        assert_eq!(c.value("--stop-at-epoch"), Some("2"));
    }
}

// @spec NC-MUSEUM-HS-013
#[test]
fn ref_full_is_nc_rust_with_partition_3_and_no_stop_epoch() {
    let env = Env::new("hs013");
    env.run().assert_code(0);
    let runs = runs_named(&env, "ref-full");
    assert_eq!(runs.len(), 3);
    for c in runs {
        assert_eq!(c.role, "nc-rust");
        assert_eq!(c.value("--partition"), Some("3"));
        assert!(!c.has("--stop-at-epoch"), "ref-full runs to END_OF_STREAM");
    }
}

// @spec NC-MUSEUM-HS-014
#[test]
fn a_reference_run_is_exported_by_nc_rust_before_any_other_run_starts() {
    let env = Env::new("hs014");
    env.run().assert_code(0);
    let calls: Vec<Call> = env.calls().into_iter().filter(|c| c.kind == "run" || c.kind == "export").collect();
    let mut checked = 0;
    for (i, c) in calls.iter().enumerate() {
        if c.kind == "run" && c.dir.starts_with("ref-") {
            let next = &calls[i + 1];
            assert_eq!(next.kind, "export", "the export follows {}/{} immediately", c.fx, c.dir);
            assert_eq!(next.role, "nc-rust");
            assert_eq!(next.args.len(), 4, "{:?}", next.args);
            assert_eq!(next.args[0], "export");
            assert_eq!(next.args[1], c.value("--savepoint").unwrap(), "exports the base of the run it follows");
            assert_eq!(next.args[2], "--out");
            assert_eq!(PathBuf::from(&next.args[3]).parent(), Some(scratch_of(c).as_path()), "the export lands in the run's scratch directory");
            checked += 1;
        }
    }
    assert_eq!(checked, 9);
}

// @spec NC-MUSEUM-HS-015
#[test]
fn a_ref_full_artifact_differing_from_its_committed_digest_fails_with_exit_1_before_relay_leg_1() {
    for artifact in ["export", "egress", "dlq"] {
        let env = Env::new(&format!("hs015-{artifact}"));
        let wrong = "0".repeat(64);
        env.set_golden("g1", artifact, &wrong);
        let o = env.run();
        o.assert_code(1);
        o.assert_stderr_has(&format!("MISMATCH fixture=G1 run=ref-full artifact={artifact}"));
        o.assert_stderr_has(&format!("expected sha256={wrong} (libraries/conformance/fixtures/g1/{artifact}.sha256)"));
        o.assert_stderr_has(&format!("actual   sha256={} (ref-full {artifact})", sha256(&env.get("g1", "ref-full", artifact))));
        assert_eq!(
            env.trace(),
            ["g1/ref-e1", "export g1/ref-e1", "g1/ref-e2", "export g1/ref-e2", "g1/ref-full", "export g1/ref-full"],
            "no relay leg starts after a reference regression"
        );
    }
}

// @spec NC-MUSEUM-HS-015
#[test]
fn the_golden_check_of_a_later_fixture_uses_that_fixtures_own_committed_digests() {
    let env = Env::new("hs015-g2");
    env.set_golden("g2", "egress", &"f".repeat(64));
    let o = env.run();
    o.assert_code(1);
    o.assert_stderr_has("MISMATCH fixture=G2 run=ref-full artifact=egress");
    let trace = env.trace();
    assert_eq!(trace[..passing_trace(&["g1"]).len()], passing_trace(&["g1"]), "G1 passed completely first");
    assert!(!trace.iter().any(|t| t.contains("g2/leg")), "{trace:?}");
}

// @spec NC-MUSEUM-HS-015
#[test]
fn all_three_digests_of_ref_full_are_checked_and_each_mismatch_is_reported() {
    let env = Env::new("hs015-all");
    for artifact in ["export", "egress", "dlq"] {
        env.set_golden("g1", artifact, &"1".repeat(64));
    }
    let o = env.run();
    o.assert_code(1);
    for artifact in ["export", "egress", "dlq"] {
        o.assert_stderr_has(&format!("MISMATCH fixture=G1 run=ref-full artifact={artifact}"));
    }
}

// @spec NC-MUSEUM-HS-015
#[test]
fn a_matching_golden_check_is_reported_before_the_relay_starts() {
    let env = Env::new("hs015-ok");
    let o = env.run();
    o.assert_code(0);
    let golden = o.stdout.find("handshake: G1 golden ok").expect("golden line");
    let leg1 = o.stdout.find("handshake: G1 leg1 ok").expect("leg 1 line");
    assert!(golden < leg1, "{}", o.all());
}

// @spec NC-MUSEUM-HS-016
#[test]
fn a_reference_run_whose_stop_line_code_is_not_nc_ok_fails_with_exit_1_before_any_relay_leg() {
    for dir in ["ref-e1", "ref-e2", "ref-full"] {
        expect_reference_stop_line_failure(
            &format!("hs016-code-{dir}"),
            dir,
            |l| l.replace("\"code\":\"NC-OK\"", "\"code\":\"NC-E-INVARIANT\""),
            "stop line code is \"NC-E-INVARIANT\", expected \"NC-OK\"",
        );
    }
}

// @spec NC-MUSEUM-HS-016
#[test]
fn a_reference_run_without_a_json_stop_line_fails_with_exit_1_before_any_relay_leg() {
    expect_reference_stop_line_failure("hs016-none", "ref-e2", |_| "nc-rust: finished\n".to_string(), "no JSON stop line on stderr");
}

// @spec NC-MUSEUM-HS-016
#[test]
fn ref_e1_must_report_stop_at_epoch_and_last_epoch_1() {
    expect_reference_stop_line_failure("hs016-e1-stop", "ref-e1", |l| l.replace("\"stop\":\"stop_at_epoch\"", "\"stop\":\"end_of_input\""), "stop line stop is \"end_of_input\", expected \"stop_at_epoch\"");
    expect_reference_stop_line_failure("hs016-e1-epoch", "ref-e1", |l| l.replace("\"last_epoch\":1", "\"last_epoch\":0"), "stop line last_epoch is 0, expected 1");
}

// @spec NC-MUSEUM-HS-016
#[test]
fn ref_e2_must_report_stop_at_epoch_and_last_epoch_2() {
    expect_reference_stop_line_failure("hs016-e2-stop", "ref-e2", |l| l.replace("\"stop\":\"stop_at_epoch\"", "\"stop\":\"end_of_stream\""), "stop line stop is \"end_of_stream\", expected \"stop_at_epoch\"");
    expect_reference_stop_line_failure("hs016-e2-epoch", "ref-e2", |l| l.replace("\"last_epoch\":2", "\"last_epoch\":1"), "stop line last_epoch is 1, expected 2");
}

// @spec NC-MUSEUM-HS-016
#[test]
fn ref_full_must_report_end_of_stream_and_last_epoch_4() {
    expect_reference_stop_line_failure("hs016-full-stop", "ref-full", |l| l.replace("\"stop\":\"end_of_stream\"", "\"stop\":\"end_of_input\""), "stop line stop is \"end_of_input\", expected \"end_of_stream\"");
    expect_reference_stop_line_failure("hs016-full-epoch", "ref-full", |l| l.replace("\"last_epoch\":4", "\"last_epoch\":3"), "stop line last_epoch is 3, expected 4");
}
