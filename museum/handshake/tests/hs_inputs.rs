//! NC-MUSEUM-HS-001..004: the fixtures, the common flags and the operator implementation of every run.
mod common;
use common::*;
use std::collections::BTreeSet;
use std::path::PathBuf;

// @spec NC-MUSEUM-HS-001
#[test]
fn the_handshake_runs_reference_runs_and_relay_for_g1_then_g2_then_g3_in_that_order() {
    let env = Env::new("hs001");
    let o = env.run();
    o.assert_code(0);
    assert_eq!(env.trace(), passing_trace(&["g1", "g2", "g3"]), "{}", o.all());
    let streams: Vec<String> = env.calls().iter().filter(|c| c.kind == "datagen").map(|c| c.fx.clone()).collect();
    assert_eq!(streams, ["g1", "g2", "g3"]);
}

// @spec NC-MUSEUM-HS-001
#[test]
fn each_fixture_stream_is_written_with_nc_datagen_emit_and_fed_to_every_run_of_its_fixture() {
    let env = Env::new("hs001-emit");
    env.run().assert_code(0);
    let emitted: Vec<(String, PathBuf)> = env
        .calls()
        .iter()
        .filter(|c| c.kind == "datagen")
        .map(|c| {
            assert_eq!(c.args[0], "emit");
            assert_eq!(c.args[2], "--out");
            (c.fx.clone(), PathBuf::from(&c.args[3]))
        })
        .collect();
    assert_eq!(emitted.len(), 3);
    for run in env.runs() {
        let want = &emitted.iter().find(|(fx, _)| *fx == run.fx).unwrap().1;
        assert_eq!(&run.path("--in"), want, "{}/{} reads its fixture's stream", run.fx, run.dir);
    }
}

// @spec NC-MUSEUM-HS-002
#[test]
fn every_reference_run_and_relay_leg_passes_the_common_flags() {
    let env = Env::new("hs002");
    env.run().assert_code(0);
    let runs = env.runs();
    assert_eq!(runs.len(), 18);
    for c in &runs {
        for (flag, want) in [
            ("--slots", "3000"),
            ("--profile", "account"),
            ("--layout", "fraud_auth"),
            ("--operators", "fraud.spend,fraud.velocity,fraud.geo"),
        ] {
            assert_eq!(c.value(flag), Some(want), "{flag} of {}/{}", c.fx, c.dir);
        }
        assert!(c.has("--verify-ownership"), "--verify-ownership of {}/{}", c.fx, c.dir);
    }
}

// @spec NC-MUSEUM-HS-003
#[test]
fn no_reference_run_or_relay_leg_passes_a_batch_size_or_ring_capacity_flag() {
    let env = Env::new("hs003");
    env.run().assert_code(0);
    for c in env.runs() {
        for flag in ["--batch", "--ring"] {
            assert!(!c.has(flag), "{flag} passed to {}/{}", c.fx, c.dir);
        }
    }
}

// @spec NC-MUSEUM-HS-004
#[test]
fn nc_rust_runs_the_c_operators_and_nc_go_and_nc_elixir_get_no_operator_impl_flag() {
    let env = Env::new("hs004");
    env.run().assert_code(0);
    let mut rust = 0;
    for c in env.runs() {
        if c.role == "nc-rust" {
            rust += 1;
            assert_eq!(c.value("--operator-impl"), Some("c-ffi"), "{}/{}", c.fx, c.dir);
        } else {
            assert!(!c.has("--operator-impl"), "{} {}/{} must not get --operator-impl", c.role, c.fx, c.dir);
        }
    }
    assert_eq!(rust, 12, "ref-e1, ref-e2, ref-full and leg 3, for three fixtures");
    let roles: BTreeSet<String> = env.runs().iter().map(|c| c.role.clone()).collect();
    assert_eq!(roles.into_iter().collect::<Vec<_>>(), ["nc-elixir", "nc-go", "nc-rust"]);
}
