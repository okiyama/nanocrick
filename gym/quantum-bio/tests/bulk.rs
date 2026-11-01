//! Bulk-tube tests (NC-GYM-QUGB-023…025, 028; 022 for blocks). The fast cases run by default;
//! the full `s <= 20` enumerations run with `--ignored` (nightly).
use nc_quantum_bio::bulk::{self, BulkError, BulkTube};
use nc_quantum_bio::config;
use nc_quantum_bio::geometry::{self, DimerGeometry, Site};
use nc_quantum_bio::model::{self, Spectrum};
use nc_quantum_bio::parity;
use nc_quantum_bio::Vec3;
use num_complex::Complex64;
use std::path::{Path, PathBuf};

fn reference() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("reference")
}

fn jff() -> DimerGeometry {
    geometry::read_pdb(&reference().join("1JFF.pdb")).unwrap()
}

/// Sites of an ordered supercell of `p` spirals (design §4).
fn supercell(p: usize) -> Vec<Site> {
    let g = jff();
    geometry::assemble(&vec![g; 13 * p], &vec![Default::default(); 13 * p], p).sites
}

/// Static-disorder offsets at `W = 200 cm⁻¹` of realization 0 under the NC-GYM-QUGB-024 master
/// seed, derived per dimer `d < 13·p` (design §5a).
fn disorder_offsets(sites: &[Site]) -> Vec<f64> {
    let master = config::master_seed(&reference().join("seeds.toml"), "NC-GYM-QUGB-024").unwrap();
    sites
        .iter()
        .map(|s| {
            let (_, seed) = config::derive(master, 0, s.dimer as u64);
            model::disorder_offsets(seed, 200.0, &[s.label])[0]
        })
        .collect()
}

fn unit(a: Vec3) -> Vec3 {
    let n = (a[0] * a[0] + a[1] * a[1] + a[2] * a[2]).sqrt();
    [a[0] / n, a[1] / n, a[2] / n]
}

/// Open `(Δ, G)` of two sites, cm⁻¹.
fn pair(a: &Site, b: &Site) -> (f64, f64) {
    let (d, g) = model::coupling(&[*a, *b]);
    (d.at(0, 1).re, g.at(0, 1).re)
}

/// Agreement within `rel` relative, with an absolute floor of 10⁻¹⁴ cm⁻¹ for couplings near a
/// zero crossing of the kernel, where one rounding of the separation moves the value by more
/// than `rel` of itself (the couplings of nearby sites are of order 1–100 cm⁻¹).
fn close(x: f64, y: f64, rel: f64) -> bool {
    (x - y).abs() <= rel * x.abs().max(y.abs()) + 1e-14
}

fn scale(v: &[Complex64]) -> f64 {
    v.iter().map(|z| z.norm()).fold(0.0, f64::max)
}

/// `λ_j = E_j − (i/2)Γ_j` of a spectrum.
fn eig(spec: &Spectrum) -> Vec<Complex64> {
    spec.energies_cm.iter().zip(&spec.gammas_cm).map(|(e, g)| Complex64::new(*e, -0.5 * g)).collect()
}

/// Largest paired distance of a greedy one-to-one pairing of two eigenvalue lists (the pairing
/// rule of design §6.2; a pairing found within the tolerance proves the multisets equal).
fn multiset_distance(a: &[Complex64], b: &[Complex64]) -> f64 {
    assert_eq!(a.len(), b.len(), "eigenvalue counts differ");
    let mut free: Vec<Option<Complex64>> = b.iter().copied().map(Some).collect();
    let mut worst = 0.0f64;
    for z in a {
        let (idx, d) = free.iter().enumerate().filter_map(|(i, w)| w.map(|w| (i, (w - z).norm()))).min_by(|x, y| x.1.partial_cmp(&y.1).unwrap()).unwrap();
        free[idx] = None;
        worst = worst.max(d);
    }
    worst
}

// @spec NC-GYM-QUGB-023
#[test]
fn a_bulk_tube_needs_two_copies_and_a_supercell_of_at_most_100_spirals() {
    let sites = supercell(1);
    let off = vec![0.0; sites.len()];
    assert_eq!(BulkTube::new(&sites, &off, 1, 1).err(), Some(BulkError::TooFewCopies(1)));
    assert_eq!(BulkTube::new(&sites, &off, 1, 0).err(), Some(BulkError::TooFewCopies(0)));
    assert_eq!(BulkTube::new(&sites, &off, 0, 2).err(), Some(BulkError::SupercellSpirals(0)));
    assert_eq!(BulkTube::new(&sites, &off, 101, 2).err(), Some(BulkError::SupercellSpirals(101)));
    assert_eq!(BulkTube::new(&sites, &off[..10], 1, 2).err(), Some(BulkError::Lengths { sites: 104, offsets: 10 }));
    let t = BulkTube::new(&sites, &off, 1, 2).unwrap();
    assert_eq!((t.block_order(), t.site_count(), t.period_nm()), (104, 208, 16.0));
    // The stored blocks are 16·B²·M bytes; a 100-spiral supercell repeated 5 times needs 8.65 GB.
    let big = supercell(100);
    let off = vec![0.0; big.len()];
    assert_eq!(BulkTube::new(&big, &off, 100, 5).err(), Some(BulkError::Storage { bytes: 16 * 10_400u64.pow(2) * 5 }));
    assert!(BulkTube::new(&big, &off, 100, 4).is_ok(), "6.9 GB is within the limit");
}

// @spec NC-GYM-QUGB-023
#[test]
fn pairs_within_half_a_period_keep_their_open_coupling_and_farther_pairs_wrap() {
    // Two spirals span about 19 nm along x; with M = 2 the period is 32 nm, so pairs on both
    // sides of L/2 = 16 nm exist.
    let sites = supercell(2);
    let l = bulk::SPIRAL_PITCH_NM * 2.0 * 2.0;
    let (delta, g) = model::coupling(&sites);
    let n = sites.len();
    let (mut kept, mut wrapped) = (0, 0);
    for i in 0..n {
        for j in i + 1..n {
            let dx = sites[j].pos_nm[0] - sites[i].pos_nm[0];
            let (d, gg) = bulk::coupling_periodic(&sites[i], &sites[j], l);
            if dx.abs() < l / 2.0 - 1e-6 {
                assert!(close(d, delta.at(i, j).re, 1e-12) && close(gg, g.at(i, j).re, 1e-12), "pair ({i}, {j}) at |Δx| = {} nm keeps its open coupling", dx.abs());
                kept += 1;
            } else if dx.abs() > l / 2.0 + 1e-6 {
                let mut image = sites[j];
                image.pos_nm[0] -= l * dx.signum();
                let (od, og) = pair(&sites[i], &image);
                assert!(close(d, od, 1e-12) && close(gg, og, 1e-12), "pair ({i}, {j}) at |Δx| = {} nm couples through its image", dx.abs());
                wrapped += 1;
            }
        }
    }
    assert!(kept > 1000 && wrapped > 100, "kept {kept}, wrapped {wrapped}");
}

// @spec NC-GYM-QUGB-023
#[test]
fn tied_images_are_averaged_and_a_near_tie_is_not() {
    // A synthetic pair at axial separation exactly L/2 with a transverse offset: both images have
    // the same length but different direction factors, so the average is not either image.
    let l = 40.0;
    let a = Site { label: 1, dimer: 0, pos_nm: [0.0, 0.0, 0.0], dipole: unit([0.3, 0.8, 0.5]) };
    let b = Site { label: 2, dimer: 1, pos_nm: [l / 2.0, 1.5, -0.7], dipole: unit([-0.6, 0.2, 0.75]) };
    let mut minus = b;
    minus.pos_nm[0] = -l / 2.0;
    let ((dp, gp), (dm, gm)) = (pair(&a, &b), pair(&a, &minus));
    let differ = |x: f64, y: f64| (x - y).abs() > 1e-6 * x.abs().max(y.abs());
    assert!(differ(dp, dm) && differ(gp, gm), "the two images must differ for this test to mean anything");
    let (d, g) = bulk::coupling_periodic(&a, &b, l);
    assert!(close(d, 0.5 * (dp + dm), 1e-12), "Δ {d} is not the image average {}", 0.5 * (dp + dm));
    assert!(close(g, 0.5 * (gp + gm), 1e-12), "G {g} is not the image average {}", 0.5 * (gp + gm));
    // 2 nm·10⁻⁹ short of L/2 the pair is no tie: the nearer image (k = 0) alone counts.
    let mut near = b;
    near.pos_nm[0] = l / 2.0 - 2e-9;
    let (dn, gn) = pair(&a, &near);
    let (d2, g2) = bulk::coupling_periodic(&a, &near, l);
    assert!(close(d2, dn, 1e-12) && close(g2, gn, 1e-12), "a near tie takes the nearer image alone");
    // Half a nanometre·10⁻⁹ short of L/2 is still a tie: averaged like the exact one.
    let mut inside = b;
    inside.pos_nm[0] = l / 2.0 - 5e-10;
    let (d4, g4) = bulk::coupling_periodic(&a, &inside, l);
    assert!(close(d4, 0.5 * (dp + dm), 1e-8) && close(g4, 0.5 * (gp + gm), 1e-8), "a separation within TIE_TOL_NM of L/2 is averaged");
    // Mirror pair: the coupling is symmetric in the two sites.
    let (d3, g3) = bulk::coupling_periodic(&b, &a, l);
    assert_eq!((d3, g3), (d, g));
}

// @spec NC-GYM-QUGB-023, NC-GYM-QUGB-028
#[test]
fn the_dense_bulk_matrix_is_complex_symmetric_and_block_circulant_with_a_periodic_diagonal() {
    let sites = supercell(2);
    let (p, m) = (2, 3);
    let offsets = disorder_offsets(&sites);
    let tube = BulkTube::new(&sites, &offsets, p, m).unwrap();
    let (b, n) = (tube.block_order(), tube.site_count());
    assert_eq!((b, n), (208, 624));
    let h = tube.dense_h_eff();
    assert_eq!(h.len(), n * n);
    let blocks = tube.blocks();
    assert_eq!(blocks.len(), m);
    let gamma = model::gamma_cm();
    for a in 0..m {
        for c in 0..m {
            let d = (c + m - a) % m;
            for i in 0..b {
                for j in 0..b {
                    let z = h[(a * b + i) * n + c * b + j];
                    assert_eq!(z, h[(c * b + j) * n + a * b + i], "symmetry at copies ({a}, {c}) sites ({i}, {j})");
                    // The dense matrix places every copy explicitly, the blocks translate one site: equal up to rounding.
                    let w = blocks[d][i * b + j];
                    assert!(close(z.re, w.re, 1e-12) && close(z.im, w.im, 1e-12), "block-circulant at copies ({a}, {c}) sites ({i}, {j}): {z} vs {w}");
                    if d == 0 && i == j {
                        assert_eq!(z, Complex64::new(offsets[i], -0.5 * gamma), "diagonal of copy {a}, site {i}");
                        assert_eq!(w, z, "block diagonal of site {i}");
                    }
                }
            }
        }
    }
    for d in 0..m {
        for i in 0..b {
            for j in 0..b {
                assert_eq!(blocks[(m - d) % m][i * b + j], blocks[d][j * b + i], "B_(M−d) = B_dᵀ at d = {d}");
            }
        }
    }
}

// @spec NC-GYM-QUGB-024
fn blocks_match_dense(s: usize, p: usize, disorder: bool) {
    let m = s / p;
    let sites = supercell(p);
    let offsets = if disorder { disorder_offsets(&sites) } else { vec![0.0; sites.len()] };
    let tube = BulkTube::new(&sites, &offsets, p, m).unwrap();
    let n = tube.site_count();
    let dense = model::symmetric_eigenvalues_cpu(tube.dense_h_eff(), n);
    let pooled = eig(&tube.spectrum_cpu());
    assert_eq!((dense.len(), pooled.len()), (n, n), "s = {s}, p = {p}");
    let tol = 1e-7 * scale(&dense);
    let dist = multiset_distance(&pooled, &dense);
    assert!(dist <= tol, "s = {s}, p = {p}, W = {}: the block and dense eigenvalue multisets differ by {dist:e} (tolerance {tol:e})", if disorder { 200 } else { 0 });
}

// @spec NC-GYM-QUGB-024
#[test]
fn block_decomposition_matches_the_dense_bulk_matrix() {
    for (s, p) in [(2, 1), (3, 1), (4, 1), (4, 2), (5, 1), (6, 1), (6, 2), (7, 1), (8, 1), (8, 2), (10, 1), (10, 2), (10, 5), (11, 1)] {
        for disorder in [false, true] {
            blocks_match_dense(s, p, disorder);
        }
    }
}

// @spec NC-GYM-QUGB-024
#[test]
#[ignore = "nightly: every s <= 20 with p in {1, 2, 5}, ordered and W = 200"]
fn block_decomposition_matches_the_dense_bulk_matrix_up_to_20_spirals() {
    for s in 2..=20 {
        for p in [1, 2, 5] {
            if s % p == 0 && s / p >= 2 {
                for disorder in [false, true] {
                    blocks_match_dense(s, p, disorder);
                }
            }
        }
    }
}

// @spec NC-GYM-QUGB-025
fn folding_invariant(s: usize) {
    let one = supercell(1);
    let base = eig(&BulkTube::new(&one, &vec![0.0; one.len()], 1, s).unwrap().spectrum_cpu());
    let tol = 1e-7 * scale(&base);
    let mut checked = 0;
    for p in 2..s {
        if s.is_multiple_of(p) && s / p >= 2 {
            let sites = supercell(p);
            let e = eig(&BulkTube::new(&sites, &vec![0.0; sites.len()], p, s / p).unwrap().spectrum_cpu());
            let dist = multiset_distance(&e, &base);
            assert!(dist <= tol, "s = {s}: (M, p) = ({}, {p}) differs from (s, 1) by {dist:e} (tolerance {tol:e})", s / p);
            checked += 1;
        }
    }
    assert!(checked > 0, "s = {s} has no nontrivial factorization");
}

// @spec NC-GYM-QUGB-025
#[test]
fn supercell_factorization_does_not_change_the_spectrum() {
    for s in [4, 6, 8, 9, 10, 12] {
        folding_invariant(s);
    }
}

// @spec NC-GYM-QUGB-025
#[test]
#[ignore = "nightly: every composite s <= 20"]
fn supercell_factorization_does_not_change_the_spectrum_up_to_20_spirals() {
    for s in [4, 6, 8, 9, 10, 12, 14, 15, 16, 18, 20] {
        folding_invariant(s);
    }
}

// @spec NC-GYM-QUGB-023
#[test]
fn the_pooled_spectrum_has_every_eigenvalue_and_the_trace_of_g() {
    let sites = supercell(1);
    let zeros = vec![0.0; 104];
    let tube = BulkTube::new(&sites, &zeros, 1, 50).unwrap();
    let spec = tube.spectrum_cpu();
    let n = 5200;
    assert_eq!((spec.energies_cm.len(), spec.gammas_cm.len()), (n, n));
    let gamma = model::gamma_cm();
    let sum: f64 = spec.gammas_cm.iter().sum();
    assert!((sum / (n as f64 * gamma) - 1.0).abs() <= 1e-6, "Σ Γ_j / (N γ) − 1 = {:e}", sum / (n as f64 * gamma) - 1.0);
    let qy = model::thermal_qy(&spec, model::T_KELVIN);
    assert!((0.13..0.15).contains(&qy), "bulk QY {qy}");
    assert!(model::eta_sr(&spec) > 100.0, "η_SR {}", model::eta_sr(&spec));
}

// @spec NC-GYM-QUGB-022, NC-GYM-QUGB-024
#[test]
fn bulk_blocks_of_order_2000_use_the_gpu_worker_when_one_is_named() {
    // p = 10: the 2B blocks (order 2,080) reach the worker while the B blocks (1,040) stay on the CPU.
    let sites = supercell(10);
    let offsets = disorder_offsets(&sites);
    let tube = BulkTube::new(&sites, &offsets, 10, 3).unwrap();
    let cpu = eig(&tube.spectrum_cpu());
    let auto = eig(&tube.spectrum());
    if std::env::var("QUGB_GPU_SOLVER").is_err() {
        assert_eq!(auto, cpu, "without a worker every block is reduced on the CPU");
        return;
    }
    let tol = 1e-7 * scale(&cpu);
    let dist = multiset_distance(&auto, &cpu);
    eprintln!("bulk blocks GPU vs CPU: {dist:e} ({:e} of max |λ|)", dist / scale(&cpu));
    assert!(dist <= tol, "GPU and CPU block reductions differ by {dist:e} (tolerance {tol:e})");
}

// @spec NC-GYM-QUGB-028
#[test]
fn a_bulk_savepoint_holds_the_supercell_at_the_bulk_base_path_and_its_copies_repeat_it() {
    let out = Path::new(env!("CARGO_TARGET_TMPDIR")).join("qugb-bulk-sp");
    let base = config::bulk_base(&out, "NC-GYM-QUGB-028", "base", 2, 3, 0);
    assert!(base.ends_with("NC-GYM-QUGB-028/base/p2-M3/r0/sp"), "{}", base.display());
    // Ordered supercell of p = 2: 26 slots, r = 0, epoch 1.
    let slots: Vec<_> = (0..26).map(|_| config::slot(config::FRAME_ORDERED, 0)).collect();
    let export = config::archive(&base, &slots, 1).unwrap();
    assert_eq!(config::read_export(&export).unwrap(), slots);
    // Configured supercell: seeds derived per dimer d < 13·p for r = 0 (ordered geometry, W = 200).
    let master = config::master_seed(&reference().join("seeds.toml"), "NC-GYM-QUGB-024").unwrap();
    let configured: Vec<_> = (0..26u64).map(|d| config::slot(config::FRAME_ORDERED, config::derive(master, 0, d).1)).collect();
    let base2 = config::bulk_base(&out, "NC-GYM-QUGB-024", "W200", 2, 3, 0);
    assert_eq!(config::read_export(&config::archive(&base2, &configured, 1).unwrap()).unwrap(), configured);
    // The copies carry the slots unchanged: every copy's diagonal repeats the supercell's.
    let sites = supercell(2);
    let offsets: Vec<f64> = sites.iter().map(|s| model::disorder_offsets(configured[s.dimer].disorder_seed, 200.0, &[s.label])[0]).collect();
    assert!(offsets.iter().any(|o| o.abs() > 1.0), "the disorder is non-trivial");
    let tube = BulkTube::new(&sites, &offsets, 2, 3).unwrap();
    let h = tube.dense_h_eff();
    let (b, n) = (tube.block_order(), tube.site_count());
    for a in 1..3 {
        for i in 0..b {
            assert_eq!(h[(a * b + i) * n + a * b + i], h[i * n + i], "copy {a}, site {i}");
        }
    }
}

// @spec NC-GYM-QUGB-028, NC-GYM-QUGB-014
#[test]
fn a_configured_bulk_tube_validates_and_archives_its_supercell_before_any_geometry() {
    let master = config::master_seed(&reference().join("seeds.toml"), "NC-GYM-QUGB-024").unwrap();
    let (p, m, r) = (2usize, 3usize, 0u64);
    let mut slots: Vec<_> = (0..13 * p as u64).map(|d| config::slot(config::FRAME_ORDERED, config::derive(master, r, d).1)).collect();
    // An invalid slot is rejected before the tube is built or archived.
    slots[5].dimer_flags = 0x80;
    let run = parity::BulkRun { spec: "NC-GYM-QUGB-028", variant: "W200", spirals: p, copies: m, realization: r, w_cm: 200.0 };
    let err = parity::bulk_spectrum_cpu(&reference(), &run, &slots).unwrap_err();
    assert!(err.contains("dimer 5") && err.contains("DimerFlags"), "{err}");
    slots[5].dimer_flags = 0;
    // A wrong slot count is not a supercell of p spirals.
    assert!(parity::bulk_spectrum_cpu(&reference(), &run, &slots[..13]).is_err());
    let spec = parity::bulk_spectrum_cpu(&reference(), &run, &slots).unwrap();
    assert_eq!(spec.energies_cm.len(), 104 * p * m);
    let qy = model::thermal_qy(&spec, model::T_KELVIN);
    assert!((0.12..0.16).contains(&qy), "QY {qy}");
    // The supercell savepoint sits at out/<spec>/<variant>/p<p>-M<M>/r<r>/sp with epoch r + 1 and 13·p slots.
    let export = reference().parent().unwrap().join("out").join("NC-GYM-QUGB-028").join("W200").join("p2-M3").join("r0").join("sp.export");
    let written = config::read_export(&export).unwrap();
    assert_eq!(written, slots);
    assert_eq!(nc_core::savepoint::verify(&export).unwrap().epoch_id, r + 1);
}

// @spec NC-GYM-QUGB-030
#[test]
fn the_site_orders_are_the_seeded_fisher_yates_shuffles() {
    assert_eq!(model::site_order(208, 0), (0..208).collect::<Vec<_>>());
    assert_eq!(&model::site_order(208, 1)[..8], &[199, 126, 90, 100, 157, 156, 91, 171]);
    assert_eq!(&model::site_order(208, 2)[..8], &[191, 28, 170, 124, 134, 84, 36, 0]);
    let mut sorted = model::site_order(208, 3);
    sorted.sort_unstable();
    assert_eq!(sorted, (0..208).collect::<Vec<_>>(), "a permutation");
}
