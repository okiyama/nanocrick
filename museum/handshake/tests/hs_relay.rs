//! NC-MUSEUM-HS-020..028: the relay legs, their scratch directory and the files the harness leaves alone.
mod common;
use common::*;
use std::collections::BTreeSet;
use std::fs;
use std::path::PathBuf;

fn legs(env: &Env, fx: &str) -> Vec<Call> {
    env.runs().into_iter().filter(|c| c.fx == fx && c.dir.starts_with("leg")).collect()
}

// @spec NC-MUSEUM-HS-020
#[test]
fn all_relay_legs_of_a_fixture_run_in_one_scratch_directory_separate_from_every_reference_run() {
    let env = Env::new("hs020");
    env.run().assert_code(0);
    let runs = env.runs();
    let mut ref_dirs = BTreeSet::new();
    let mut relay_dirs = BTreeSet::new();
    for fx in FIXTURES {
        let dirs: BTreeSet<PathBuf> = legs(&env, fx).iter().map(scratch_of).collect();
        assert_eq!(dirs.len(), 1, "{fx}: one relay directory for the three legs");
        relay_dirs.extend(dirs);
        ref_dirs.extend(runs.iter().filter(|c| c.fx == fx && c.dir.starts_with("ref-")).map(scratch_of));
    }
    assert_eq!(relay_dirs.len(), 3, "a relay directory per fixture");
    assert!(relay_dirs.is_disjoint(&ref_dirs), "the relay shares no directory with a reference run");
}

// @spec NC-MUSEUM-HS-021
#[test]
fn every_leg_of_a_fixture_gets_the_same_savepoint_base_egress_and_dlq_paths() {
    let env = Env::new("hs021");
    env.run().assert_code(0);
    for fx in FIXTURES {
        let l = legs(&env, fx);
        assert_eq!(l.len(), 3);
        for flag in ["--savepoint", "--out", "--dlq"] {
            let values: BTreeSet<&str> = l.iter().map(|c| c.value(flag).unwrap()).collect();
            assert_eq!(values.len(), 1, "{fx}: {flag} differs between legs: {values:?}");
        }
    }
}

// @spec NC-MUSEUM-HS-022
#[test]
fn leg_1_is_nc_elixir_with_partition_3_and_stop_at_epoch_1_starting_from_no_savepoint_files() {
    let env = Env::new("hs022");
    env.run().assert_code(0);
    for fx in FIXTURES {
        let c = &legs(&env, fx)[0];
        assert_eq!((c.dir.as_str(), c.role.as_str()), ("leg1", "nc-elixir"));
        assert_eq!(c.value("--partition"), Some("3"));
        assert_eq!(c.value("--stop-at-epoch"), Some("1"));
        assert!(!c.has("--operator-impl"), "nc-elixir runs its native operators");
        assert_eq!(c.state, "a=- b=- egress=- dlq=-", "{fx}: leg 1 starts from no savepoint, egress or DLQ file");
    }
}

// @spec NC-MUSEUM-HS-023
#[test]
fn leg_2_is_nc_go_with_partition_2_1_and_stop_at_epoch_2() {
    let env = Env::new("hs023");
    env.run().assert_code(0);
    for fx in FIXTURES {
        let c = &legs(&env, fx)[1];
        assert_eq!((c.dir.as_str(), c.role.as_str()), ("leg2", "nc-go"));
        assert_eq!(c.value("--partition"), Some("2,1"));
        assert_eq!(c.value("--stop-at-epoch"), Some("2"));
        assert!(!c.has("--operator-impl"), "nc-go runs its native operators");
    }
}

// @spec NC-MUSEUM-HS-024
#[test]
fn leg_3_is_nc_rust_with_the_c_operators_partition_1_1_1_and_no_stop_epoch() {
    let env = Env::new("hs024");
    env.run().assert_code(0);
    for fx in FIXTURES {
        let c = &legs(&env, fx)[2];
        assert_eq!((c.dir.as_str(), c.role.as_str()), ("leg3", "nc-rust"));
        assert_eq!(c.value("--partition"), Some("1,1,1"));
        assert!(!c.has("--stop-at-epoch"), "leg 3 runs to END_OF_STREAM");
        assert_eq!(c.value("--operator-impl"), Some("c-ffi"));
    }
}

// @spec NC-MUSEUM-HS-025
#[test]
fn a_missing_savepoint_before_leg_2_fails_with_exit_1_and_starts_no_leg_2() {
    let env = Env::new("hs025-leg2");
    env.flag("g1", "leg1", "export-delete-base");
    let o = env.run();
    o.assert_code(1);
    o.assert_stderr_has("FAIL fixture=G1 run=leg2: neither B.a nor B.b exists at ");
    assert_eq!(env.trace().last().map(String::as_str), Some("export g1/leg1"));
}

// @spec NC-MUSEUM-HS-025
#[test]
fn a_missing_savepoint_before_leg_3_fails_with_exit_1_and_starts_no_leg_3() {
    let env = Env::new("hs025-leg3");
    env.flag("g1", "leg2", "export-delete-base");
    let o = env.run();
    o.assert_code(1);
    o.assert_stderr_has("FAIL fixture=G1 run=leg3: neither B.a nor B.b exists at ");
    assert_eq!(env.trace().last().map(String::as_str), Some("export g1/leg2"));
}

// @spec NC-MUSEUM-HS-025
#[test]
fn either_savepoint_file_alone_is_enough_to_resume() {
    // Before leg 2 only B.a exists (epoch 1); before leg 3 only B.b exists once B.a is removed.
    let env = Env::new("hs025-either");
    env.flag("g1", "leg2", "export-delete-a");
    let o = env.run();
    o.assert_code(0);
    let before_leg3 = &legs(&env, "g1")[2];
    assert!(before_leg3.state.starts_with("a=- b="), "{}", before_leg3.state);
    assert!(!before_leg3.state.starts_with("a=- b=-"), "{}", before_leg3.state);
}

// @spec NC-MUSEUM-HS-026
#[test]
fn each_leg_is_exported_by_nc_rust_to_leg_n_export_before_the_next_leg_starts() {
    let env = Env::new("hs026");
    env.run().assert_code(0);
    let calls: Vec<Call> = env.calls().into_iter().filter(|c| c.fx == "g1" && (c.kind == "run" || c.kind == "export") && c.dir.starts_with("leg")).collect();
    assert_eq!(calls.len(), 6);
    for n in 1..=3 {
        let run = &calls[2 * (n - 1)];
        let export = &calls[2 * (n - 1) + 1];
        assert_eq!((run.kind.as_str(), run.dir.clone()), ("run", format!("leg{n}")));
        assert_eq!((export.kind.as_str(), export.dir.clone()), ("export", format!("leg{n}")));
        assert_eq!(export.role, "nc-rust", "exports are always made by nc-rust");
        let want = vec!["export".to_string(), run.value("--savepoint").unwrap().to_string(), "--out".to_string(), scratch_of(run).join(format!("leg{n}.export")).display().to_string()];
        assert_eq!(export.args, want);
    }
}

// @spec NC-MUSEUM-HS-027
#[test]
fn each_legs_egress_and_dlq_are_copied_to_leg_n_egress_and_leg_n_dlq() {
    let env = Env::new("hs027");
    env.flip("g1", "leg3", "dlq", 5);
    let o = env.run();
    o.assert_code(1);
    let relay = o.kept_dirs().into_iter().find(|d| d.join("leg1.export").exists()).expect("a kept relay directory");
    for (n, dir) in [(1, "leg1"), (2, "leg2"), (3, "leg3")] {
        for artifact in ["export", "egress", "dlq"] {
            let got = fs::read(relay.join(format!("leg{n}.{artifact}"))).unwrap_or_else(|e| panic!("leg{n}.{artifact}: {e}"));
            assert!(got == env.get("g1", dir, artifact), "leg{n}.{artifact} holds what leg {n} left behind");
        }
    }
}

// @spec NC-MUSEUM-HS-028
#[test]
fn the_harness_leaves_the_relays_savepoint_egress_and_dlq_files_untouched_between_legs() {
    let env = Env::new("hs028");
    env.run().assert_code(0);
    let calls: Vec<Call> = env.calls().into_iter().filter(|c| c.fx == "g1" && c.dir.starts_with("leg") && (c.kind == "run" || c.kind == "run-end")).collect();
    assert_eq!(calls.len(), 6);
    for n in 1..3 {
        let end_of_leg = &calls[2 * (n - 1) + 1];
        let start_of_next = &calls[2 * n];
        assert_eq!((end_of_leg.kind.as_str(), start_of_next.kind.as_str()), ("run-end", "run"));
        assert_eq!(end_of_leg.state, start_of_next.state, "state of B.a, B.b, egress and DLQ between leg {n} and leg {}", n + 1);
    }
}
