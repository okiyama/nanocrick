//! Parity suite (NC-GYM-QUGB-006..011, 018, 019). These need the digitized reference
//! curves and MD frame fixtures, and the large assemblies take a nightly CPU budget, so they
//! run with `cargo test --test parity -- --ignored`.
// @spec NC-GYM-QUGB-017
use nc_quantum_bio::parity;
use std::path::{Path, PathBuf};

fn reference() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("reference")
}

fn assert_parity(o: parity::Outcome) {
    if let Err(fails) = o {
        panic!("{} failing points:\n{}", fails.len(), fails.join("\n"));
    }
}

// @spec NC-GYM-QUGB-006
#[test]
#[ignore = "parity suite: needs digitized [G1] curves"]
fn g1_dimer_coherence_and_entanglement() {
    assert_parity(parity::dimer_coherence_entanglement(&reference()));
}

// @spec NC-GYM-QUGB-007
#[test]
#[ignore = "deferred (NC-GYM-QUGB-007 [D]): [G1] backflow evaluation not reproducible from the paper"]
fn g1_spiral_backflow() {
    assert_parity(parity::spiral_backflow(&reference()));
}

// @spec NC-GYM-QUGB-008
#[test]
#[ignore = "parity suite: needs MD frame fixtures"]
fn g2_ten_spiral_md_ensemble_qy() {
    assert_parity(parity::ten_spiral_md_qy(&reference()));
}

// @spec NC-GYM-QUGB-009
#[test]
#[ignore = "parity suite: needs MD frame fixtures and digitized [G2] Fig. 1; nightly"]
fn g2_qy_versus_spiral_count() {
    assert_parity(parity::qy_vs_spirals(&reference()));
}

// @spec NC-GYM-QUGB-010
#[test]
#[ignore = "parity suite: needs MD frame fixtures and digitized [G2] Fig. 3; nightly"]
fn g2_qy_versus_static_disorder() {
    assert_parity(parity::qy_vs_disorder(&reference()));
}

// @spec NC-GYM-QUGB-011
#[test]
#[ignore = "parity suite: needs MD frame fixtures; nightly"]
fn g2_trp3_removal() {
    assert_parity(parity::trp3_removal(&reference()));
}

// @spec NC-GYM-QUGB-018
#[test]
#[ignore = "parity suite: needs MD frame fixtures; nightly"]
fn g2_added_tryptophan_proxy() {
    assert_parity(parity::added_trp(&reference()));
}

// @spec NC-GYM-QUGB-019
#[test]
#[ignore = "parity suite: ordered 1JFF at s = 10 and s = 100 (N = 10,400); nightly"]
fn g2_ordered_reference_qy() {
    assert_parity(parity::ordered_reference_qy(&reference()));
}
