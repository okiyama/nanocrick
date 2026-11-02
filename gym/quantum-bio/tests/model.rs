//! Model, configuration and reference-data tests for NC-GYM-QUGB (fast; run by default).
use nalgebra::DMatrix;
use nc_quantum_bio::config::{self, SlotError};
use nc_quantum_bio::gpu;
use nc_quantum_bio::dynamics::{self, Prep};
use nc_quantum_bio::geometry::{self, Perturbation, Site};
use nc_quantum_bio::model::{self, Spectrum};
use nc_quantum_bio::observables as obs;
use nc_quantum_bio::reference::{self, RefError};
use nc_quantum_bio::{Mat, Vec3, C64};
use num_complex::Complex64;
use std::path::{Path, PathBuf};

fn reference() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("reference")
}

fn sub(a: Vec3, b: Vec3) -> Vec3 {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}
fn dot(a: Vec3, b: Vec3) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}
fn cross(a: Vec3, b: Vec3) -> Vec3 {
    [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
}
fn norm(a: Vec3) -> f64 {
    dot(a, a).sqrt()
}
fn unit(a: Vec3) -> Vec3 {
    let n = norm(a);
    [a[0] / n, a[1] / n, a[2] / n]
}

/// Independent oracle: (chain, resseq, atom) -> position in nm, from 1JFF.pdb ATOM records.
fn oracle_atom(chain: char, res: i32, atom: &str) -> Vec3 {
    let pdb = std::fs::read_to_string(reference().join("1JFF.pdb")).unwrap();
    for l in pdb.lines().filter(|l| l.starts_with("ATOM")) {
        let name = l[12..16].trim();
        let alt = l.as_bytes()[16] as char;
        let ch = l.as_bytes()[21] as char;
        let seq: i32 = l[22..26].trim().parse().unwrap();
        if ch == chain && seq == res && name == atom && (alt == ' ' || alt == 'A') {
            let f = |a: usize, b: usize| l[a..b].trim().parse::<f64>().unwrap() / 10.0;
            return [f(30, 38), f(38, 46), f(46, 54)];
        }
    }
    panic!("{chain}{res} {atom} not found")
}

const TRPS: [(char, i32); 8] = [('A', 21), ('A', 346), ('A', 388), ('A', 407), ('B', 21), ('B', 103), ('B', 346), ('B', 407)];

fn site(label: u8, pos: Vec3, dipole: Vec3) -> Site {
    Site { label, dimer: 0, pos_nm: pos, dipole }
}

fn c(re: f64) -> C64 {
    C64 { re, im: 0.0 }
}

/// A density matrix on {ground, site 0, site 1, ...} from a pure state vector.
fn pure(v: &[f64]) -> Mat {
    let n = v.len();
    let mut data = vec![C64::default(); n * n];
    for i in 0..n {
        for j in 0..n {
            data[i * n + j] = c(v[i] * v[j]);
        }
    }
    Mat { n, data }
}

// @spec NC-GYM-QUGB-001
#[test]
fn dimer_sites_follow_the_1jff_site_model() {
    let g = geometry::read_pdb(&reference().join("1JFF.pdb")).unwrap();
    let sites = geometry::dimer_sites(&g);
    for (k, &(ch, res)) in TRPS.iter().enumerate() {
        let s = sites[k];
        assert_eq!(s.label as usize, k + 1);
        let cd1 = oracle_atom(ch, res, "CD1");
        let cd2 = oracle_atom(ch, res, "CD2");
        let ce2 = oracle_atom(ch, res, "CE2");
        let ne1 = oracle_atom(ch, res, "NE1");
        let mid = [(cd2[0] + ce2[0]) / 2.0, (cd2[1] + ce2[1]) / 2.0, (cd2[2] + ce2[2]) / 2.0];
        assert!(norm(sub(s.pos_nm, mid)) < 1e-9, "Trp{} position is the CD2–CE2 midpoint", k + 1);
        let u = unit(sub(cd1, mid));
        let w = sub(ne1, mid);
        let n = unit(cross(u, w));
        let wperp = sub(w, [dot(w, u) * u[0], dot(w, u) * u[1], dot(w, u) * u[2]]);
        assert!((norm(s.dipole) - 1.0).abs() < 1e-12, "unit dipole");
        assert!(dot(s.dipole, n).abs() < 1e-9, "Trp{} dipole lies in the plane of CD1, M and NE1", k + 1);
        assert!((dot(s.dipole, u).acos().to_degrees() - 46.2).abs() < 1e-6, "46.2° from the M → CD1 axis");
        assert!(dot(s.dipole, wperp) > 0.0, "rotated toward NE1");
    }
}

/// Right-handed rotation by `deg` about the x axis.
fn rot_x(v: Vec3, deg: f64) -> Vec3 {
    let (sn, cs) = deg.to_radians().sin_cos();
    [v[0], cs * v[1] - sn * v[2], sn * v[1] + cs * v[2]]
}

/// Independent oracle for design §4: position of a 1JFF point after placement as dimer `m` of spiral `j`.
fn oracle_place(p: Vec3, m: usize, j: usize) -> Vec3 {
    let cd2 = rot_x(oracle_atom('B', 346, "CD2"), 55.38);
    let q = sub(rot_x(sub(rot_x(p, 55.38), cd2), -11.7), [-cd2[0], -cd2[1], -cd2[2]]);
    let q = [q[0], q[1] + 11.2, q[2] + 0.3];
    let q = rot_x(q, -27.69 * (m - 1) as f64);
    [q[0] + 0.9 * (m - 1) as f64 + 8.0 * j as f64, q[1], q[2]]
}

// @spec NC-GYM-QUGB-002
#[test]
fn assembly_is_a_left_handed_13_dimer_helix_built_in_the_1jff_frame() {
    let g = geometry::read_pdb(&reference().join("1JFF.pdb")).unwrap();
    for s in [1usize, 2] {
        let dimers = vec![g.clone(); 13 * s];
        let a = geometry::assemble(&dimers, &vec![Perturbation::default(); 13 * s], s);
        assert_eq!(a.sites.len(), 104 * s);
        assert_eq!(a.dimer_centroids.len(), 13 * s);
        let r0 = a.dimer_centroids[0][1].hypot(a.dimer_centroids[0][2]);
        assert!((r0 - 11.1).abs() < 0.3, "radius ≈ 11.1 nm, got {r0}");
        for j in 0..s {
            for m in 1..=13usize {
                let d = 13 * j + (m - 1);
                let p = a.dimer_centroids[d];
                assert!((p[1].hypot(p[2]) - r0).abs() < 1e-9, "every dimer at the same radius");
                let dx = p[0] - a.dimer_centroids[0][0];
                assert!((dx - (0.9 * (m - 1) as f64 + 8.0 * j as f64)).abs() < 1e-9, "axial position of dimer {d}");
                let ang = p[2].atan2(p[1]) - a.dimer_centroids[0][2].atan2(a.dimer_centroids[0][1]);
                let want = (-27.69 * (m - 1) as f64).to_radians();
                let diff = (ang - want).rem_euclid(std::f64::consts::TAU);
                assert!(diff < 1e-9 || (std::f64::consts::TAU - diff) < 1e-9, "azimuth of dimer {d} turns by −27.69° per step");
                // Every site is the §4 image of its 1JFF CD2–CE2 midpoint.
                for (k, &(ch, res)) in TRPS.iter().enumerate() {
                    let (cd2, ce2) = (oracle_atom(ch, res, "CD2"), oracle_atom(ch, res, "CE2"));
                    let want = oracle_place([(cd2[0] + ce2[0]) / 2.0, (cd2[1] + ce2[1]) / 2.0, (cd2[2] + ce2[2]) / 2.0], m, j);
                    assert!(norm(sub(a.sites[8 * d + k].pos_nm, want)) < 1e-9, "Trp{} of dimer {d}", k + 1);
                }
            }
        }
    }
    // Published site table of the cited construction code (Patwa et al. 2024,
    // trp_positions_dipoles_10_spiral.txt, Å and unit dipoles): rows 1 and 9.
    let a = geometry::assemble(&vec![g.clone(); 13], &[Perturbation::default(); 13], 1);
    for (i, pos_a, dip) in [(0usize, [39.057, 102.340, 17.914], [-0.016, -0.505, 0.863]), (8, [48.057, 98.945, -31.694], [-0.016, -0.046, 0.999])] {
        let s = a.sites[i];
        assert!(norm(sub(s.pos_nm, [pos_a[0] / 10.0, pos_a[1] / 10.0, pos_a[2] / 10.0])) < 2e-4, "site {i} matches the published table");
        assert!(norm(sub(s.dipole, dip)) < 1.5e-3, "site {i} dipole {:?} matches the published table {dip:?}", s.dipole);
    }
}

// @spec NC-GYM-QUGB-003
#[test]
fn coupling_matrices_follow_the_dipole_kernels() {
    let gamma = model::gamma_cm();
    let sites = [site(1, [0.0, 0.0, 0.0], [0.0, 0.0, 1.0]), site(2, [1e-4, 0.0, 0.0], [0.0, 0.0, 1.0]), site(3, [2.0, 1.0, 0.5], unit([1.0, 1.0, 0.0]))];
    let (delta, g) = model::coupling(&sites);
    for i in 0..3 {
        assert!(delta.data[i * 3 + i].re.abs() < 1e-15 && (g.data[i * 3 + i].re - gamma).abs() < 1e-15, "Δ has no diagonal; G's diagonal is γ");
        for j in 0..3 {
            assert!((delta.data[i * 3 + j].re - delta.data[j * 3 + i].re).abs() < 1e-15, "Δ symmetric");
            assert!((g.data[i * 3 + j].re - g.data[j * 3 + i].re).abs() < 1e-15, "G symmetric");
            assert!(delta.data[i * 3 + j].im == 0.0 && g.data[i * 3 + j].im == 0.0, "real kernels");
        }
    }
    assert!((g.data[1].re - gamma).abs() / gamma < 1e-6, "G_nm → γ for coincident parallel dipoles");
    // Oracle for the far pair (sites 1 and 3).
    let k0 = 2.0 * std::f64::consts::PI / 280.0; // nm⁻¹
    let r = sub(sites[0].pos_nm, sites[2].pos_nm);
    let a = k0 * norm(r);
    let rh = unit(r);
    let (mm, mr) = (dot(sites[0].dipole, sites[2].dipole), dot(sites[0].dipole, rh) * dot(sites[2].dipole, rh));
    let want_d = 0.75 * gamma * ((-a.cos() / a + a.sin() / a.powi(2) + a.cos() / a.powi(3)) * mm - (-a.cos() / a + 3.0 * a.sin() / a.powi(2) + 3.0 * a.cos() / a.powi(3)) * mr);
    let want_g = 1.5 * gamma * ((a.sin() / a + a.cos() / a.powi(2) - a.sin() / a.powi(3)) * mm - (a.sin() / a + 3.0 * a.cos() / a.powi(2) - 3.0 * a.sin() / a.powi(3)) * mr);
    assert!((delta.data[2].re - want_d).abs() < 1e-12 * want_d.abs().max(1e-30) + 1e-18);
    assert!((g.data[2].re - want_g).abs() < 1e-12 * want_g.abs().max(1e-30) + 1e-18);
}

// @spec NC-GYM-QUGB-003
#[test]
fn ordered_dimer_spectrum_matches_the_g1_collective_rates() {
    let g = geometry::read_pdb(&reference().join("1JFF.pdb")).unwrap();
    let sites = geometry::dimer_sites(&g);
    let spec = model::spectrum(&sites, &[0.0; 8]);
    let gamma = model::gamma_cm();
    let mut ratios: Vec<f64> = spec.gammas_cm.iter().map(|x| x / gamma).collect();
    ratios.sort_by(|a, b| b.partial_cmp(a).unwrap());
    let want = [2.039, 1.399, 1.204, 1.134, 0.944, 0.728, 0.442, 0.109];
    assert!((ratios.iter().sum::<f64>() - 8.0).abs() < 1e-9, "Σ Γ_j/γ = 8");
    for (k, (&got, &w)) in ratios.iter().zip(&want).enumerate() {
        assert!((got - w).abs() <= 0.005, "Γ_{}/γ = {got:.4}, [G1] {w}", k + 1);
    }
}

// @spec NC-GYM-QUGB-003
#[test]
fn disorder_offsets_use_the_fixed_site_index_draw() {
    let seed = 0x1234_5678_9ABC_DEF0u64;
    let w = 200.0;
    let labels = [1u8, 2, 4, 5, 6, 7, 8, 9]; // Trp3 removed; added Trp (label 9) is n = 8
    let got = model::disorder_offsets(seed, w, &labels);
    for (i, &l) in labels.iter().enumerate() {
        let n = (l - 1) as u64;
        let x = nc_datagen::splitmix64_once(seed.wrapping_add(0x9E37_79B9_7F4A_7C15u64.wrapping_mul(n + 1)));
        let u = (x >> 11) as f64 * (1.0 / (1u64 << 53) as f64);
        assert_eq!(got[i], w * (u - 0.5), "label {l}");
    }
}

// @spec NC-GYM-QUGB-004
#[test]
fn quantum_yield_uses_derived_gamma_free_trp_gamma_nr_and_298_k() {
    let g = model::gamma_cm();
    assert!((g - 2.7304e-3).abs() < 2e-7, "γ = 2.730e-3 cm⁻¹, got {g}");
    assert!((model::gamma_nr_cm() - g * (1.0 - 0.124) / 0.124).abs() < 1e-15);
    let one = model::spectrum(&[site(1, [0.0; 3], [1.0, 0.0, 0.0])], &[0.0]);
    assert!((model::thermal_qy(&one, 300.0) - 0.124).abs() < 1e-12, "an isolated site has QY = 0.124");
    assert_eq!(model::T_KELVIN, 298.0, "the harness evaluates the thermal QY at 298 K");
    // Boltzmann weighting over all eigenstates, energies relative to ω₀.
    let spec = Spectrum { energies_cm: vec![-50.0, 0.0, 120.0], gammas_cm: vec![2.0 * g, g, 0.1 * g] };
    let beta = 1.0 / (0.6950348 * 300.0);
    let wts: Vec<f64> = spec.energies_cm.iter().map(|e| (-beta * e).exp()).collect();
    let gth = wts.iter().zip(&spec.gammas_cm).map(|(w, x)| w * x).sum::<f64>() / wts.iter().sum::<f64>();
    let want = gth / (gth + model::gamma_nr_cm());
    assert!((model::thermal_qy(&spec, 300.0) - want).abs() < 1e-14);
}

// @spec NC-GYM-QUGB-005, NC-GYM-QUGB-015
#[test]
fn configuration_round_trips_through_an_integer_profile_4_savepoint() {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join("qugb-savepoint");
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let master = config::master_seed(&reference().join("seeds.toml"), "NC-GYM-QUGB-009").unwrap();
    assert_eq!(master, 0x7ba5_1570_85aa_d3f1);
    let slots: Vec<nc_abi::TubulinDimerState> = (0..13u64)
        .map(|d| {
            let (frame_index, disorder_seed) = config::derive(master, 3, d);
            let mut s: nc_abi::TubulinDimerState = nc_abi::bytemuck::Zeroable::zeroed();
            s.disorder_seed = disorder_seed;
            s.frame_index = frame_index;
            s.site_present = [1; 8];
            s
        })
        .collect();
    config::write_savepoint(&dir.join("sp"), &slots, 4).unwrap();
    let export = dir.join("export.bin");
    let h = nc_core::savepoint::export(&dir.join("sp"), &export).unwrap();
    assert_eq!((h.profile_id, h.epoch_id, h.slot_count), (4, 4, 13));
    assert_eq!((h.ingress_record_offset, h.egress_record_offset, h.dlq_record_offset, h.barrier_timestamp_ns), (0, 0, 0, 0));
    assert_eq!(config::read_export(&export).unwrap(), slots);
}

// @spec NC-GYM-QUGB-012
#[test]
fn lindblad_single_site_decays_into_the_ground_state() {
    let sites = [site(1, [0.0; 3], [1.0, 0.0, 0.0])];
    let rho0 = dynamics::initial_state(&sites, Prep::Site(0));
    let times = [0.0, 500.0, 2000.0];
    let out = dynamics::evolve(&sites, &rho0, &times);
    let rate_per_ps = model::gamma_cm() * 0.188_365_157; // 2πc in cm/ps
    for (t, rho) in times.iter().zip(&out) {
        let p = rho.data[1 * 2 + 1].re;
        let ground = rho.data[0].re;
        assert!((p - (-rate_per_ps * t).exp()).abs() < 1e-6, "excited population at {t} ps");
        assert!((p + ground - 1.0).abs() < 1e-9, "trace preserved");
    }
}

// @spec NC-GYM-QUGB-012
#[test]
fn lindblad_dipole_coupling_moves_the_excitation_and_matches_the_exact_propagator() {
    // Two sites 2 nm apart, dipoles 50° apart and both perpendicular to the separation: the
    // near-field Δ₁₂ is thousands of times γ, so the excitation changes site long before it decays.
    let (sn, cs) = 50f64.to_radians().sin_cos();
    let sites = [site(1, [0.0; 3], [0.0, 0.0, 1.0]), site(2, [2.0, 0.0, 0.0], [0.0, sn, cs])];
    let (delta, g) = model::coupling(&sites);
    let (d12, g12) = (delta.at(0, 1).re, g.at(0, 1).re);
    assert!(d12.abs() > 1000.0 * model::gamma_cm(), "setup: Δ₁₂ = {d12} cm⁻¹ is far above γ = {} cm⁻¹", model::gamma_cm());
    // With ε = 0 the rotating frame leaves H = Δ, which carries the excitation across at 2πc·Δ₁₂·t = π/2.
    let t_swap = std::f64::consts::FRAC_PI_2 / (model::CM_TO_PER_PS * d12.abs());
    let times: Vec<f64> = [0.0, 0.5, 1.0, 2.0, 3.0, 10.0].iter().map(|k| k * t_swap).collect();
    let out = dynamics::evolve(&sites, &dynamics::initial_state(&sites, Prep::Site(0)), &times);
    // (i) Without Δ only G couples the sites, and |ψ₂(t)| ≤ |G₁₂|·2πc·t/2 (|ψ| never grows).
    let p2 = out[2].at(2, 2).re;
    let p2_without_delta = (0.5 * g12.abs() * model::CM_TO_PER_PS * times[2]).powi(2);
    assert!(p2_without_delta < 1e-6, "setup: with Δ = 0 site 2 would hold at most {p2_without_delta:e}");
    assert!(p2 > 0.99, "site 2 holds {p2} at t = {} ps; with Δ = 0 it could not exceed {p2_without_delta:e}", times[2]);
    // (ii) The jump terms only feed |0⟩, so the excited block is ρ_ee(t) = U ρ_ee(0) U† with
    // U = exp(−i H_eff t) and H_eff = Δ − (i/2) G in ps⁻¹ (ε = 0; ω₀ is the rotating frame's).
    let h_eff = DMatrix::from_fn(2, 2, |i, j| Complex64::new(delta.at(i, j).re, -0.5 * g.at(i, j).re) * model::CM_TO_PER_PS);
    for (&t, rho) in times.iter().zip(&out) {
        let u = (&h_eff * Complex64::new(0.0, -t)).exp();
        let mut trace = 0.0;
        for a in 0..2 {
            for b in 0..2 {
                let want = u[(a, 0)] * u[(b, 0)].conj();
                let got = Complex64::new(rho.at(a + 1, b + 1).re, rho.at(a + 1, b + 1).im);
                assert!((got - want).norm() < 1e-6, "ρ_ee[{a}][{b}](t = {t} ps) = {got}, exact propagator {want}");
            }
            trace += u[(a, 0)].norm_sqr();
        }
        assert!((rho.at(0, 0).re - (1.0 - trace)).abs() < 1e-6, "ground population at t = {t} ps is what has decayed");
        for a in 1..3 {
            assert!(rho.at(0, a).re.hypot(rho.at(0, a).im) < 1e-12 && rho.at(a, 0).re.hypot(rho.at(a, 0).im) < 1e-12, "no ground coherence is created");
        }
    }
}

// @spec NC-GYM-QUGB-013
#[test]
fn eigenstate_probability_projects_onto_normalized_h_eff_eigenvectors() {
    let g = geometry::read_pdb(&reference().join("1JFF.pdb")).unwrap();
    let sites = geometry::dimer_sites(&g);
    let eig = model::eigenstates(&sites, &[0.0; 8]);
    assert_eq!(eig.len(), 8);
    let spec = model::spectrum(&sites, &[0.0; 8]);
    let mut got: Vec<f64> = eig.iter().map(|e| e.gamma_ratio).collect();
    let mut want: Vec<f64> = spec.gammas_cm.iter().map(|x| x / model::gamma_cm()).collect();
    got.sort_by(|a, b| a.partial_cmp(b).unwrap());
    want.sort_by(|a, b| a.partial_cmp(b).unwrap());
    for (a, b) in got.iter().zip(&want) {
        assert!((a - b).abs() < 1e-9, "eigenstates carry the spectrum's Γ_j/γ");
    }
    let rho = dynamics::initial_state(&sites, Prep::Site(0));
    for e in &eig {
        let norm: f64 = e.vector.iter().map(|z| z.re * z.re + z.im * z.im).sum();
        assert!((norm - 1.0).abs() < 1e-12, "normalized right eigenvector");
        let want = e.vector[0].re * e.vector[0].re + e.vector[0].im * e.vector[0].im;
        assert!((obs::eigenstate_probability(&rho, &e.vector) - want).abs() < 1e-12, "⟨φ|1⟩⟨1|φ⟩ for Trp1");
    }
    // [G1] Fig. 6a: Trp1 starts with ≈ 0.80 in the Γ/γ = 0.728 mode and ≈ 0.19 in 0.944.
    let p = |r: f64| eig.iter().find(|e| (e.gamma_ratio - r).abs() < 0.005).map(|e| obs::eigenstate_probability(&rho, &e.vector)).unwrap();
    assert!((p(0.728) - 0.80).abs() < 0.01 && (p(0.944) - 0.19).abs() < 0.01);
}

// @spec NC-GYM-QUGB-013
#[test]
fn coherence_entanglement_and_backflow_measures() {
    let s = 0.5f64.sqrt();
    let bell = pure(&[0.0, s, s]); // (|1⟩ + |2⟩)/√2 with ground index 0
    assert!((obs::cl1(&bell) - 1.0).abs() < 1e-12);
    assert!((obs::pairwise_cl1(&bell, 0, 1) - 1.0).abs() < 1e-12);
    assert!((obs::pairwise_en(&bell, 0, 1) - 1.0).abs() < 1e-12, "E_N = log2(2·0.5 + 1)");
    assert!((obs::c_corr(&bell, &[0], &[1]) - 1.0).abs() < 1e-12);
    let mixed = Mat { n: 3, data: vec![c(0.0), c(0.0), c(0.0), c(0.0), c(0.5), c(0.0), c(0.0), c(0.0), c(0.5)] };
    assert!(obs::pairwise_cl1(&mixed, 0, 1).abs() < 1e-12 && obs::pairwise_en(&mixed, 0, 1).abs() < 1e-12);
    let a = pure(&[0.0, 1.0, 0.0]);
    let b = pure(&[0.0, 0.0, 1.0]);
    assert!((obs::trace_distance_reduced(&a, &b, &[0, 1]) - 1.0).abs() < 1e-12);
    assert!((obs::trace_distance_reduced(&a, &b, &[0]) - 1.0).abs() < 1e-12, "population outside X counts as vacuum");
    assert!((obs::backflow(&[0.5, 0.3, 0.4, 0.6]) - 0.35).abs() < 1e-12, "centred differences, one-sided endpoints");
}

// @spec NC-GYM-QUGB-014
#[test]
fn invalid_dimer_slots_are_rejected() {
    let ok = || {
        let mut s: nc_abi::TubulinDimerState = nc_abi::bytemuck::Zeroable::zeroed();
        s.site_present = [1; 8];
        s
    };
    assert_eq!(config::validate_slot(&ok()), Ok(()));
    let mut s = ok();
    s.frame_index = 0xFFFF_FFFF;
    assert_eq!(config::validate_slot(&s), Ok(()));
    let cases: Vec<(Box<dyn Fn(&mut nc_abi::TubulinDimerState)>, SlotError)> = vec![
        (Box::new(|s| s.frame_index = 3100), SlotError::FrameIndex),
        (Box::new(|s| s.site_present[3] = 2), SlotError::SitePresent),
        (Box::new(|s| s.dimer_flags = 0b10), SlotError::DimerFlags),
        (Box::new(|s| s._reserved[42] = 1), SlotError::Reserved),
    ];
    for (f, want) in cases {
        let mut s = ok();
        f(&mut s);
        assert_eq!(config::validate_slot(&s), Err(want));
    }
}

// @spec NC-GYM-QUGB-015
#[test]
fn realization_seeds_and_modified_dimers_follow_the_master_seed_streams() {
    let m = 0x0123_4567_89AB_CDEFu64;
    let g = 0x9E37_79B9_7F4A_7C15u64;
    for (r, d) in [(0u64, 0u64), (3, 12), (19, 1299)] {
        let k = r * 1300 + d;
        let frame = (nc_datagen::splitmix64_once(m.wrapping_add(g.wrapping_mul(3 * k + 1))) % 3100) as u32;
        let seed = nc_datagen::splitmix64_once(m.wrapping_add(g.wrapping_mul(3 * k + 2)));
        assert_eq!(config::derive(m, r, d), (frame, seed));
    }
    for (s, f) in [(1usize, 0.25), (10, 0.25), (10, 1.0)] {
        let flags = config::modified(m, 5, s, f);
        let k = ((f * 13.0 * s as f64) + 0.5).floor() as usize;
        assert_eq!(flags.len(), 13 * s);
        assert_eq!(flags.iter().filter(|&&x| x).count(), k);
        let mut keys: Vec<(u64, usize)> = (0..13 * s).map(|d| (nc_datagen::splitmix64_once(m.wrapping_add(g.wrapping_mul(3 * (5 * 1300 + d as u64) + 3))), d)).collect();
        keys.sort();
        for &(_, d) in &keys[..k] {
            assert!(flags[d], "dimer {d} has one of the K smallest keys");
        }
    }
}

// @spec NC-GYM-QUGB-016
#[test]
fn reference_data_is_rejected_without_headers_or_digests() {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join("qugb-ref");
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("pending.csv"), "# source: x\n# digitization-tool: pending\n# axis-calibration: pending\nt,v\n").unwrap();
    match reference::load_curve(&dir.join("pending.csv")) {
        Err(RefError::NotDigitized) => {}
        other => panic!("an undigitized template is reported as such, got {other:?}"),
    }
    let c = reference::load_curve(&reference().join("curves/g2-scalars.csv")).unwrap();
    assert_eq!(c.columns, vec!["target", "value"]);
    // Each of the three header fields is required on its own: the file carrying all three
    // loads, and a file lacking exactly one is reported by the name of that field.
    let fields = [("source", "# source: Fig. 6a\n"), ("digitization-tool", "# digitization-tool: WebPlotDigitizer\n"), ("axis-calibration", "# axis-calibration: t 0-5 ns, P 0-1\n")];
    let write_csv = |name: &str, lacking: Option<usize>| {
        let header: String = fields.iter().enumerate().filter(|(i, _)| Some(*i) != lacking).map(|(_, (_, line))| *line).collect();
        std::fs::write(dir.join(name), format!("{header}t,v\n1,2\n")).unwrap();
        dir.join(name)
    };
    let full = reference::load_curve(&write_csv("full.csv", None)).unwrap();
    assert_eq!((full.source.as_str(), full.tool.as_str(), full.calibration.as_str()), ("Fig. 6a", "WebPlotDigitizer", "t 0-5 ns, P 0-1"));
    for (i, &(field, _)) in fields.iter().enumerate() {
        let path = write_csv(&format!("lacks-{field}.csv"), Some(i));
        match reference::load_curve(&path) {
            Err(e) => assert_eq!(e, RefError::MissingHeader(field), "a CSV without `{field}`"),
            Ok(c) => panic!("a CSV without `{field}` must not load, got {c:?}"),
        }
    }
    let md = dir.join("md-frames");
    std::fs::create_dir_all(&md).unwrap();
    let _ = std::fs::remove_file(md.join("provenance.toml"));
    assert!(reference::verify_md_frames(&md).is_err(), "no provenance.toml");
    std::fs::write(md.join("provenance.toml"), "protocol = \"x\"\n").unwrap();
    assert!(matches!(reference::verify_md_frames(&md), Err(RefError::DigestMismatch(_))), "frames not listed");
}

/// Copies `provenance.toml` and every `frame-NNNN.csv` of the committed `reference/md-frames/` into a fresh `dir`.
fn copy_md_frames(dir: &Path) {
    let _ = std::fs::remove_dir_all(dir);
    std::fs::create_dir_all(dir).unwrap();
    let src = reference().join("md-frames");
    for e in std::fs::read_dir(&src).unwrap() {
        let name = e.unwrap().file_name();
        let n = name.to_string_lossy();
        if n == "provenance.toml" || (n.starts_with("frame-") && n.ends_with(".csv")) {
            std::fs::copy(src.join(&name), dir.join(&name)).unwrap();
        }
    }
}

// @spec NC-GYM-QUGB-016
#[test]
fn an_md_frame_that_differs_from_its_provenance_digest_is_rejected() {
    // The provenance file lists all 3,100 frames and the check requires every one of them to be
    // present, so the copy holds the whole committed set.
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join("qugb-md-tamper");
    copy_md_frames(&dir);
    assert_eq!(reference::verify_md_frames(&dir), Ok(3100), "the unmodified copy verifies");
    // One coordinate digit of one frame changes. The frame still parses, so only its digest can reject it.
    let frame = dir.join("frame-1234.csv");
    let mut bytes = std::fs::read(&frame).unwrap();
    let last_digit = bytes.iter().rposition(|b| b.is_ascii_digit()).unwrap();
    bytes[last_digit] = if bytes[last_digit] == b'9' { b'0' } else { bytes[last_digit] + 1 };
    std::fs::write(&frame, bytes).unwrap();
    assert!(geometry::read_frame_fixture(&frame).is_ok(), "the edited frame is still a well-formed fixture");
    match reference::verify_md_frames(&dir) {
        Err(RefError::DigestMismatch(m)) => assert!(m.contains("frame-1234.csv") && m.contains("sha256"), "the digest mismatch names the edited frame and its digests, got {m:?}"),
        other => panic!("a frame whose bytes differ from its provenance digest must be rejected, got {other:?}"),
    }
}

// @spec NC-GYM-QUGB-016
#[test]
fn a_missing_1jff_or_seeds_file_is_reported_by_name() {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join("qugb-ref-inputs");
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    // The error must name the file that is absent (and not the one that is present).
    let missing = |name: &str, present: &str| {
        let e = reference::require_inputs(&dir).expect_err("an input file is absent");
        let text = format!("{e:?}");
        assert!(text.contains(name) && !text.contains(present), "absent {name} (present: {present}) is reported as {text}");
    };
    let e = reference::require_inputs(&dir).expect_err("an empty reference directory has neither input");
    assert!(format!("{e:?}").contains("1JFF.pdb"), "an empty directory is reported as missing 1JFF.pdb, got {e:?}");
    std::fs::write(dir.join("seeds.toml"), "").unwrap();
    missing("1JFF.pdb", "seeds.toml");
    std::fs::write(dir.join("1JFF.pdb"), "").unwrap();
    assert_eq!(reference::require_inputs(&dir), Ok(()), "both inputs present");
    std::fs::remove_file(dir.join("seeds.toml")).unwrap();
    missing("seeds.toml", "1JFF.pdb");
    assert_eq!(reference::require_inputs(&reference()), Ok(()), "the committed reference directory has both");
}

// @spec NC-GYM-QUGB-016, NC-GYM-QUGB-021
#[test]
fn the_committed_md_frames_match_their_digests_and_stay_within_the_1jff_tolerances() {
    let jff = geometry::read_pdb(&reference().join("1JFF.pdb")).unwrap();
    let frames = reference().join("md-frames");
    assert_eq!(reference::verify_md_frames(&frames), Ok(3100), "all 3,100 committed frames are listed and match their digests");
    assert_eq!(reference::check_md_frames(&frames, &jff), Ok(3100), "all 3,100 committed frames pass the 1JFF bond and axis check");
}

fn write_frame(dir: &Path, f: usize, g: &geometry::DimerGeometry) {
    let mut t = format!("# frame: {f:04}\n");
    for (k, atoms) in g.trp.iter().enumerate() {
        for (a, p) in geometry::TRP_ATOMS.iter().zip(atoms) {
            t += &format!("{},{a},{:.4},{:.4},{:.4}\n", k + 1, p[0] * 10.0, p[1] * 10.0, p[2] * 10.0);
        }
    }
    for (label, p) in [("alpha", g.alpha_centroid), ("beta", g.beta_centroid)] {
        t += &format!("centroid,{label},{:.4},{:.4},{:.4}\n", p[0] * 10.0, p[1] * 10.0, p[2] * 10.0);
    }
    std::fs::write(dir.join(format!("frame-{f:04}.csv")), t).unwrap();
}

/// Writes `frames` as `frame-0000.csv`, `frame-0001.csv`, … of a fresh directory `name` and checks them against `jff`.
fn check_frames(name: &str, jff: &geometry::DimerGeometry, frames: &[geometry::DimerGeometry]) -> Result<usize, RefError> {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join(name);
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    for (f, g) in frames.iter().enumerate() {
        write_frame(&dir, f, g);
    }
    reference::check_md_frames(&dir, jff)
}

/// Right-handed rotation of `p` by `deg` about the unit vector `k` through `pivot` (Rodrigues).
fn rotate_about(p: Vec3, pivot: Vec3, k: Vec3, deg: f64) -> Vec3 {
    let (s, c) = deg.to_radians().sin_cos();
    let v = sub(p, pivot);
    let (kv, kxv) = (dot(k, v), cross(k, v));
    std::array::from_fn(|i| pivot[i] + v[i] * c + kxv[i] * s + k[i] * kv * (1.0 - c))
}

/// `g` rigidly rotated by `deg` about the unit vector `k` through its α centroid: every atom and both centroids.
fn turned_about(g: &geometry::DimerGeometry, k: Vec3, deg: f64) -> geometry::DimerGeometry {
    let spin = |p: Vec3| rotate_about(p, g.alpha_centroid, k, deg);
    let mut out = g.clone();
    out.trp.iter_mut().flatten().for_each(|p| *p = spin(*p));
    out.alpha_centroid = spin(g.alpha_centroid);
    out.beta_centroid = spin(g.beta_centroid);
    out
}

// @spec NC-GYM-QUGB-021
#[test]
fn md_frames_are_checked_against_1jff_indole_bonds_and_axis() {
    let jff = geometry::read_pdb(&reference().join("1JFF.pdb")).unwrap();
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join("qugb-frames");
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    // A frame that is 1JFF moved by 0.5 nm and spun 10° about the α→β axis keeps both quantities.
    let axis = unit(sub(jff.beta_centroid, jff.alpha_centroid));
    let spin = |p: Vec3| {
        let r = rotate_about(p, jff.alpha_centroid, axis, 10.0);
        [r[0] + 0.5, r[1] + 0.5, r[2] + 0.5]
    };
    let mut ok = jff.clone();
    ok.trp.iter_mut().flatten().for_each(|p| *p = spin(*p));
    ok.alpha_centroid = spin(jff.alpha_centroid);
    ok.beta_centroid = spin(jff.beta_centroid);
    write_frame(&dir, 0, &jff);
    write_frame(&dir, 1, &ok);
    assert_eq!(reference::check_md_frames(&dir, &jff), Ok(2));
    // A mispaired residue: Trp3's NE1 taken from Trp4.
    let mut swapped = jff.clone();
    swapped.trp[2][3] = jff.trp[3][3];
    write_frame(&dir, 2, &swapped);
    match reference::check_md_frames(&dir, &jff) {
        Err(RefError::Io(m)) => assert!(m.contains("frame-0002.csv") && m.contains("Trp3 CD1-NE1"), "indole bond check, got {m:?}"),
        other => panic!("a mispaired NE1 breaks the indole bonds, got {other:?}"),
    }
    // An unsuperposed frame: the whole dimer turned 90° about z.
    let rz = |p: Vec3| [-p[1], p[0], p[2]];
    let mut turned = jff.clone();
    turned.trp.iter_mut().flatten().for_each(|p| *p = rz(*p));
    turned.alpha_centroid = rz(jff.alpha_centroid);
    turned.beta_centroid = rz(jff.beta_centroid);
    write_frame(&dir, 2, &turned);
    match reference::check_md_frames(&dir, &jff) {
        Err(RefError::Io(m)) => assert!(m.contains("frame-0002.csv") && m.contains("axis"), "α→β axis check, got {m:?}"),
        other => panic!("an unsuperposed frame turns the α→β axis, got {other:?}"),
    }
}

// @spec NC-GYM-QUGB-021
#[test]
fn md_frame_indole_bonds_must_stay_within_0_15_angstrom_of_1jff() {
    let jff = geometry::read_pdb(&reference().join("1JFF.pdb")).unwrap();
    let dist = |a: Vec3, b: Vec3| norm(sub(a, b));
    // (moved atom, anchor atom, label) in `TRP_ATOMS` order CD1, CD2, CE2, NE1. The moved atom slides along
    // the bond, so that bond changes by the whole shift (an inner atom changes its other bond by about 0.3 of it).
    let bonds = [(0usize, 3usize, "CD1-NE1"), (3, 2, "NE1-CE2"), (1, 2, "CE2-CD2")];
    for k in 0..8 {
        for &(moved, anchor, label) in &bonds {
            for sign in [1.0, -1.0] {
                for (shift_a, within) in [(0.10, true), (0.149, true), (0.151, false), (0.20, false)] {
                    let mut g = jff.clone();
                    let along = unit(sub(jff.trp[k][moved], jff.trp[k][anchor]));
                    g.trp[k][moved] = std::array::from_fn(|i| jff.trp[k][moved][i] + sign * shift_a / 10.0 * along[i]);
                    let change_a = 10.0 * (dist(g.trp[k][moved], g.trp[k][anchor]) - dist(jff.trp[k][moved], jff.trp[k][anchor]));
                    assert!((change_a - sign * shift_a).abs() < 1e-9, "setup: Trp{} {label} changes by {change_a} Å", k + 1);
                    let got = check_frames("qugb-frames-bonds", &jff, &[g]);
                    if within {
                        assert_eq!(got, Ok(1), "Trp{} {label} {:+} Å is within the 0.15 Å tolerance", k + 1, sign * shift_a);
                    } else {
                        match got {
                            Err(RefError::Io(m)) => assert!(m.contains(&format!("Trp{} {label}", k + 1)), "Trp{} {label} {:+} Å, got {m:?}", k + 1, sign * shift_a),
                            other => panic!("Trp{} {label} {:+} Å exceeds the 0.15 Å tolerance, got {other:?}", k + 1, sign * shift_a),
                        }
                    }
                }
            }
        }
    }
}

// @spec NC-GYM-QUGB-021
#[test]
fn md_frame_axis_must_stay_within_15_degrees_of_1jff() {
    let jff = geometry::read_pdb(&reference().join("1JFF.pdb")).unwrap();
    let axis = unit(sub(jff.beta_centroid, jff.alpha_centroid));
    // Two rotation axes perpendicular to α→β: turning the frame about either through the α centroid
    // moves the β centroid and leaves every bond alone, so the α→β axis turns by exactly the angle.
    let e = if axis[0].abs() < 0.9 { [1.0, 0.0, 0.0] } else { [0.0, 1.0, 0.0] };
    let n1 = unit(cross(axis, e));
    let n2 = cross(axis, n1);
    for n in [n1, n2] {
        assert!(dot(n, axis).abs() < 1e-12 && (norm(n) - 1.0).abs() < 1e-12, "setup: unit rotation axis perpendicular to α→β");
        for sign in [1.0, -1.0] {
            for (deg, within) in [(10.0, true), (14.9, true), (15.1, false), (20.0, false)] {
                let g = turned_about(&jff, n, sign * deg);
                let turn = dot(unit(sub(g.beta_centroid, g.alpha_centroid)), axis).clamp(-1.0, 1.0).acos().to_degrees();
                assert!((turn - deg).abs() < 1e-9, "setup: the α→β axis turns by {turn}°, not {deg}°");
                let got = check_frames("qugb-frames-axis", &jff, &[g]);
                if within {
                    assert_eq!(got, Ok(1), "an axis {deg}° from 1JFF's is within the 15° tolerance");
                } else {
                    match got {
                        Err(RefError::Io(m)) => assert!(m.contains("axis"), "{deg}° off, got {m:?}"),
                        other => panic!("an axis {deg}° from 1JFF's exceeds the 15° tolerance, got {other:?}"),
                    }
                }
            }
        }
    }
}

fn sorted(v: &[f64]) -> Vec<f64> {
    let mut v = v.to_vec();
    v.sort_by(|a, b| a.partial_cmp(b).unwrap());
    v
}

// @spec NC-GYM-QUGB-022
#[test]
fn gpu_reduction_matches_the_cpu_and_falls_back_without_a_worker() {
    assert!(gpu::Bridge::spawn("/nonexistent/qugb-gpu-worker").is_err(), "a missing worker is reported, not used");
    let g = geometry::read_pdb(&reference().join("1JFF.pdb")).unwrap();
    let a = geometry::assemble(&vec![g; 13 * 20], &vec![Default::default(); 13 * 20], 20);
    let n = a.sites.len();
    assert!(n >= 2000);
    let offsets: Vec<f64> = (0..n).map(|i| 200.0 * (((i * 7919) % 1000) as f64 / 1000.0 - 0.5)).collect();
    let cpu = model::spectrum_cpu(&a.sites, &offsets);
    let scale = cpu.energies_cm.iter().zip(&cpu.gammas_cm).map(|(e, g)| e.hypot(0.5 * g)).fold(0.0, f64::max);
    let Ok(cmd) = std::env::var("QUGB_GPU_SOLVER") else {
        let auto = model::spectrum(&a.sites, &offsets);
        assert_eq!(auto.energies_cm, cpu.energies_cm, "without a worker the CPU reduction is used");
        return;
    };
    let mut bridge = gpu::Bridge::spawn(&cmd).expect("QUGB_GPU_SOLVER starts");
    let gpu = model::spectrum_gpu(&mut bridge, &a.sites, &offsets).expect("the worker answers");
    for (x, y) in [(&cpu.energies_cm, &gpu.energies_cm), (&cpu.gammas_cm, &gpu.gammas_cm)] {
        let dev = sorted(x).iter().zip(sorted(y)).map(|(p, q)| (p - q).abs()).fold(0.0, f64::max);
        eprintln!("GPU vs CPU: largest eigenvalue difference {dev:e}, {:e} of max |λ|", dev / scale);
        assert!(dev <= 1e-7 * scale, "GPU and CPU eigenvalues differ by {dev:e} (scale {scale:e})");
    }
    // Far inside the ±0.002 QY tolerance of every target.
    let (qc, qg) = (model::thermal_qy(&cpu, model::T_KELVIN), model::thermal_qy(&gpu, model::T_KELVIN));
    assert!((qc - qg).abs() < 1e-6, "QY {qc} vs {qg}");
}

/// A two-spiral assembly with a deterministic non-zero disorder pattern (N = 208 >= 64).
fn two_spirals_with_offsets() -> (Vec<Site>, Vec<f64>) {
    let g = geometry::read_pdb(&reference().join("1JFF.pdb")).unwrap();
    let a = geometry::assemble(&vec![g; 26], &[Perturbation::default(); 26], 2);
    let n = a.sites.len();
    let offsets = (0..n).map(|i| 200.0 * (((i * 7919) % 1000) as f64 / 1000.0 - 0.5)).collect();
    (a.sites, offsets)
}

// @spec NC-GYM-QUGB-029
#[test]
fn h_eff_rows_match_the_dense_matrix() {
    let (sites, offsets) = two_spirals_with_offsets();
    let n = sites.len();
    let (d, g) = model::coupling(&sites);
    let mut row = vec![Complex64::default(); n];
    for i in 0..n {
        model::h_eff_row(&sites, &offsets, i, &mut row);
        for (j, got) in row.iter().enumerate() {
            let want = Complex64::new(d.at(i, j).re + if i == j { offsets[i] } else { 0.0 }, -0.5 * g.at(i, j).re);
            assert_eq!(*got, want, "row {i}, column {j}");
        }
    }
}

// @spec NC-GYM-QUGB-029, NC-GYM-QUGB-030, NC-GYM-QUGB-022
#[test]
fn the_worker_receives_h_eff_row_by_row_and_declined_reductions_retry_in_other_orders_then_fall_back() {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join("qugb-fake-worker");
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let dump = dir.join("received.bin");
    let script = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests").join("support").join("fake_worker.py");
    let mut bridge = gpu::Bridge::spawn(&format!("python3 {} {}", script.display(), dump.display())).expect("python3 runs the fake worker");
    let (sites, offsets) = two_spirals_with_offsets();
    let n = sites.len();
    let spec = model::spectrum_gpu(&mut bridge, &sites, &offsets).expect("the fake worker answers");
    let cpu = model::spectrum_cpu(&sites, &offsets);
    let scale = cpu.energies_cm.iter().zip(&cpu.gammas_cm).map(|(e, g)| e.hypot(0.5 * g)).fold(0.0, f64::max);
    for (x, y) in [(&spec.energies_cm, &cpu.energies_cm), (&spec.gammas_cm, &cpu.gammas_cm)] {
        let dev = sorted(x).iter().zip(sorted(y)).map(|(p, q)| (p - q).abs()).fold(0.0, f64::max);
        assert!(dev <= 1e-7 * scale, "after every order declined, N = {n} < SCHUR_MAX_N falls back to Schur: deviation {dev:e}");
    }
    // The worker was asked once per site order of ORDER_SEEDS (seeds 1, 2, 3, then the natural order).
    let requests = (0..).take_while(|k| dir.join(format!("received.bin.{k}")).exists()).count();
    assert_eq!(requests, model::ORDER_SEEDS.len(), "one request per site order");
    assert_eq!(model::ORDER_SEEDS, [1, 2, 3, 0]);
    assert_eq!(model::site_order(n, 0), (0..n).collect::<Vec<_>>(), "seed 0 is the natural order");
    assert_ne!(model::site_order(n, 1), (0..n).collect::<Vec<_>>(), "seed 1 reorders the sites");
    assert_ne!(model::site_order(n, 1), model::site_order(n, 2), "seeds 1 and 2 differ");
    // Request k streams H_eff in the order of seed ORDER_SEEDS[k], row by row, little-endian (re, im) pairs.
    let mut row = vec![Complex64::default(); n];
    for (k, &seed) in model::ORDER_SEEDS.iter().enumerate() {
        let order = model::site_order(n, seed);
        let bytes = std::fs::read(dir.join(format!("received.bin.{k}"))).unwrap();
        assert_eq!(bytes.len(), n * n * 16);
        for i in 0..n {
            model::h_eff_row(&sites, &offsets, order[i], &mut row);
            for (j, &oj) in order.iter().enumerate() {
                let p = (i * n + j) * 16;
                let z = Complex64::new(f64::from_le_bytes(bytes[p..p + 8].try_into().unwrap()), f64::from_le_bytes(bytes[p + 8..p + 16].try_into().unwrap()));
                assert_eq!(z, row[oj], "request {k} (seed {seed}), entry ({i}, {j})");
            }
        }
    }
}

// @spec NC-GYM-QUGB-002
#[test]
fn an_assembly_of_200_spirals_has_20800_sites() {
    let g = geometry::read_pdb(&reference().join("1JFF.pdb")).unwrap();
    let a = geometry::assemble(&vec![g; 2600], &vec![Perturbation::default(); 2600], 200);
    assert_eq!((a.sites.len(), a.dimer_centroids.len()), (20_800, 2_600));
    let dx = a.dimer_centroids[13 * 199][0] - a.dimer_centroids[0][0];
    assert!((dx - 8.0 * 199.0).abs() < 1e-9, "spiral 199 sits 8.0 nm · 199 along +x, got {dx}");
}

// @spec NC-GYM-QUGB-002
#[test]
#[should_panic(expected = "1 to 200 spirals, not 0")]
fn an_assembly_of_no_spirals_is_rejected() {
    geometry::assemble(&[], &[], 0);
}

// @spec NC-GYM-QUGB-002
#[test]
#[should_panic(expected = "1 to 200 spirals, not 201")]
fn an_assembly_of_201_spirals_is_rejected() {
    assert_eq!(geometry::MAX_SPIRALS, 200);
    let g = geometry::read_pdb(&reference().join("1JFF.pdb")).unwrap();
    geometry::assemble(&vec![g; 13 * 201], &vec![Perturbation::default(); 13 * 201], 201);
}

// @spec NC-GYM-QUGB-030
#[test]
fn a_reduction_declined_in_every_order_above_4000_is_reported_instead_of_solved_by_schur() {
    let script = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests").join("support").join("fake_worker.py");
    let mut bridge = gpu::Bridge::spawn(&format!("python3 {} -", script.display())).expect("python3 runs the fake worker");
    let g = geometry::read_pdb(&reference().join("1JFF.pdb")).unwrap();
    let a = geometry::assemble(&vec![g; 13 * 40], &vec![Perturbation::default(); 13 * 40], 40);
    let n = a.sites.len();
    assert_eq!((n, model::SCHUR_MAX_N), (4_160, 4_000));
    match model::spectrum_gpu(&mut bridge, &a.sites, &vec![0.0; n]) {
        Err(model::SolverError::Declined { n: m, orders }) => {
            assert_eq!((m, orders), (n, model::ORDER_SEEDS.len() as u64), "every order was tried");
            let msg = model::SolverError::Declined { n: m, orders }.to_string();
            assert!(msg.contains("order-4160") && msg.contains("4 site orders") && msg.contains("above order 4000"), "{msg}");
        }
        Err(e) => panic!("a declined reduction is reported as Declined, not as {e}"),
        Ok(_) => panic!("an order-{n} matrix declined in every order must not be handed to the Schur solver"),
    }
}

// @spec NC-GYM-QUGB-030, NC-GYM-QUGB-022
#[test]
fn the_real_worker_declines_a_near_isotropic_reflector_and_the_harness_falls_back() {
    let Ok(cmd) = std::env::var("QUGB_GPU_SOLVER") else {
        eprintln!("skipped: QUGB_GPU_SOLVER is unset");
        return;
    };
    // With the threshold raised to 1e30 every reflector is near-isotropic, so the worker declines
    // each of the four site orders and the harness falls back to Schur (N = 208 < 4,000).
    let mut bridge = gpu::Bridge::spawn(&format!("env QUGB_CSYM_MIN_RATIO=1e30 {cmd}")).expect("QUGB_GPU_SOLVER starts");
    let (sites, offsets) = two_spirals_with_offsets();
    let cpu = model::spectrum_cpu(&sites, &offsets);
    let gpu = model::spectrum_gpu(&mut bridge, &sites, &offsets).expect("the worker answers status 0, not an error");
    let scale = cpu.energies_cm.iter().zip(&cpu.gammas_cm).map(|(e, g)| e.hypot(0.5 * g)).fold(0.0, f64::max);
    for (x, y) in [(&cpu.energies_cm, &gpu.energies_cm), (&cpu.gammas_cm, &gpu.gammas_cm)] {
        let dev = sorted(x).iter().zip(sorted(y)).map(|(p, q)| (p - q).abs()).fold(0.0, f64::max);
        assert!(dev <= 1e-7 * scale, "Schur after four declined orders differs from the CPU reduction by {dev:e}");
    }
}
