//! NC-MUSEUM-HS-040..043: the per-leg digest comparisons against the reference runs, through exports only.
mod common;
use common::*;

const ARTIFACTS: [&str; 3] = ["export", "egress", "dlq"];

/// Corrupts one artifact of `leg` and checks the comparison against `reference` names exactly that artifact.
fn expect_mismatch(name: &str, leg: &str, reference: &str) {
    for artifact in ARTIFACTS {
        let env = Env::new(&format!("{name}-{artifact}"));
        let offset = if artifact == "export" { 100 } else { 0 };
        env.flip("g1", leg, artifact, offset);
        let o = env.run();
        o.assert_code(1);
        o.assert_stderr_has(&format!("MISMATCH fixture=G1 run={leg} artifact={artifact}"));
        o.assert_stderr_has(&format!("expected sha256={} ({reference} {artifact})", sha256(&env.get("g1", reference, artifact))));
        o.assert_stderr_has(&format!("actual   sha256={} ({leg}.{artifact})", sha256(&env.get("g1", leg, artifact))));
        for other in ARTIFACTS.iter().filter(|a| **a != artifact) {
            assert!(!o.stderr.contains(&format!("artifact={other}")), "only the {artifact} differs\n{}", o.all());
        }
        assert_eq!(env.runs().last().unwrap().dir, leg, "no leg starts after a failed comparison");
    }
}

// @spec NC-MUSEUM-HS-040
#[test]
fn leg_1_export_egress_and_dlq_must_match_those_of_ref_e1() {
    expect_mismatch("hs040", "leg1", "ref-e1");
}

// @spec NC-MUSEUM-HS-041
#[test]
fn leg_2_export_egress_and_dlq_must_match_those_of_ref_e2() {
    expect_mismatch("hs041", "leg2", "ref-e2");
}

// @spec NC-MUSEUM-HS-042
#[test]
fn leg_3_export_egress_and_dlq_must_match_those_of_ref_full() {
    expect_mismatch("hs042", "leg3", "ref-full");
}

// @spec NC-MUSEUM-HS-040
#[test]
fn a_comparison_reports_every_differing_artifact_in_the_order_export_egress_dlq() {
    let env = Env::new("hs040-all");
    env.flip("g1", "leg1", "dlq", 3);
    env.flip("g1", "leg1", "export", 200);
    env.flip("g1", "leg1", "egress", 7);
    let o = env.run();
    o.assert_code(1);
    let at = |a: &str| o.stderr.find(&format!("artifact={a}")).unwrap_or_else(|| panic!("{a} missing\n{}", o.all()));
    assert!(at("export") < at("egress") && at("egress") < at("dlq"), "{}", o.all());
}

// @spec NC-MUSEUM-HS-040
#[test]
fn an_artifact_a_leg_left_absent_is_a_difference() {
    let env = Env::new("hs040-absent");
    env.flag("g1", "leg1", "noegress");
    let o = env.run();
    o.assert_code(1);
    o.assert_stderr_has("MISMATCH fixture=G1 run=leg1 artifact=egress");
    o.assert_stderr_has("actual   sha256=missing (leg1.egress)");
}

// @spec NC-MUSEUM-HS-043
#[test]
fn state_is_compared_through_exports_not_through_the_savepoint_files() {
    let env = Env::new("hs043");
    let o = env.run();
    o.assert_code(0);
    // The stubs write runtime-specific bytes into B.a and B.b, so the savepoint files of a reference run and of the
    // relay leg it is compared with differ, while their exports are equal.
    let ends: Vec<Call> = env.calls().into_iter().filter(|c| c.kind == "run-end" && c.fx == "g1").collect();
    let field = |dir: &str, i: usize| ends.iter().find(|c| c.dir == dir).unwrap().state.split(' ').nth(i).unwrap().to_string();
    assert_ne!(field("ref-e1", 0), field("leg1", 0), "B.a of ref-e1 and of leg 1 differ");
    assert_ne!(field("ref-e2", 1), field("leg2", 1), "B.b of ref-e2 and of leg 2 differ");
}

// @spec NC-MUSEUM-HS-043
#[test]
fn equal_savepoint_files_do_not_make_up_for_a_differing_export() {
    let env = Env::new("hs043-export");
    env.flip("g1", "leg2", "export", 5000);
    let o = env.run();
    o.assert_code(1);
    o.assert_stderr_has("MISMATCH fixture=G1 run=leg2 artifact=export");
}
