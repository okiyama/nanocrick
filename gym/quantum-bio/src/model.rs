use crate::geometry::Site;
use crate::linalg;
use crate::v3;
use crate::{Mat, C64};
use nalgebra::DMatrix;
use num_complex::Complex64;

/// Speed of light, m/s.
const C_M_S: f64 = 2.997_924_58e8;
/// Reduced Planck constant, J·s.
const HBAR: f64 = 1.054_571_817e-34;
/// Vacuum permittivity, F/m.
const EPS0: f64 = 8.854_187_812_8e-12;
/// 1 debye in C·m (design §5).
const DEBYE: f64 = 3.335_64e-30;
/// Transition dipole |μ| in debye (design §3).
pub const MU_DEBYE: f64 = 6.0;
/// Transition wavelength λ₀ in nm (design §3).
pub const LAMBDA0_NM: f64 = 280.0;
/// Boltzmann constant in cm⁻¹ K⁻¹ (design §5).
pub const KB_CM_PER_K: f64 = 0.695_034_8;
/// Free-tryptophan quantum yield in BRB80 (design §5).
pub const QY_TRP: f64 = 0.124;
/// Boltzmann temperature of the thermal QY (design §5, §7).
pub const T_KELVIN: f64 = 298.0;
/// `2πc` in cm ps⁻¹: a rate of `x` cm⁻¹ is `x · CM_TO_PER_PS` ps⁻¹.
pub const CM_TO_PER_PS: f64 = 2.0 * std::f64::consts::PI * C_M_S * 100.0 * 1e-12;
/// Golden-ratio increment of the SplitMix64 draws (design §5a, §8).
pub const GOLDEN: u64 = 0x9E37_79B9_7F4A_7C15;

/// `k₀ = 2π/λ₀` in nm⁻¹.
fn k0_per_nm() -> f64 {
    2.0 * std::f64::consts::PI / LAMBDA0_NM
}

/// Single-site radiative rate γ in cm⁻¹ (design §5):
/// `γ = ω₀³ |μ|² / (3π ε₀ ħ c³)`, converted from s⁻¹ by `2πc`.
// @spec NC-GYM-QUGB-004
pub fn gamma_cm() -> f64 {
    let omega0 = 2.0 * std::f64::consts::PI * C_M_S / (LAMBDA0_NM * 1e-9);
    let mu = MU_DEBYE * DEBYE;
    let gamma_s = omega0.powi(3) * mu * mu / (3.0 * std::f64::consts::PI * EPS0 * HBAR * C_M_S.powi(3));
    gamma_s / (2.0 * std::f64::consts::PI * C_M_S * 100.0)
}
/// Non-radiative rate `γ(1 − 0.124)/0.124` in cm⁻¹.
pub fn gamma_nr_cm() -> f64 {
    gamma_cm() * (1.0 - QY_TRP) / QY_TRP
}

/// The two dipole kernels at `α = k₀ r` and the pair geometry, as `(Δ_nm, G_nm)` in units
/// of γ (design §5). `G`'s bracket is evaluated by its Taylor series below `α = 0.02`,
/// where the closed form loses digits to cancellation (its limit `2/3·μ̂_n·μ̂_m` makes
/// `G_nm → γ` for coincident parallel dipoles).
fn kernels(a: f64, mm: f64, mr: f64) -> (f64, f64) {
    let (s, c) = (a.sin(), a.cos());
    let d = 0.75 * ((-c / a + s / a.powi(2) + c / a.powi(3)) * mm - (-c / a + 3.0 * s / a.powi(2) + 3.0 * c / a.powi(3)) * mr);
    let g = if a < 0.02 {
        let a2 = a * a;
        let f1 = 2.0 / 3.0 - a2 * (2.0 / 15.0) + a2 * a2 / 140.0 - a2 * a2 * a2 / 5670.0;
        let f2 = -a2 / 15.0 + a2 * a2 / 210.0 - a2 * a2 * a2 / 7560.0;
        1.5 * (f1 * mm - f2 * mr)
    } else {
        1.5 * ((s / a + c / a.powi(2) - s / a.powi(3)) * mm - (s / a + 3.0 * c / a.powi(2) - 3.0 * s / a.powi(3)) * mr)
    };
    (d, g)
}

/// Real symmetric `Δ` and `G` (cm⁻¹), row-major `N × N`.
pub(crate) fn coupling_real(sites: &[Site]) -> (Vec<f64>, Vec<f64>) {
    let n = sites.len();
    let gamma = gamma_cm();
    let k0 = k0_per_nm();
    let mut delta = vec![0.0; n * n];
    let mut g = vec![0.0; n * n];
    for i in 0..n {
        g[i * n + i] = gamma;
        for j in i + 1..n {
            let r = v3::sub(sites[i].pos_nm, sites[j].pos_nm);
            let rh = v3::unit(r);
            let mm = v3::dot(sites[i].dipole, sites[j].dipole);
            let mr = v3::dot(sites[i].dipole, rh) * v3::dot(sites[j].dipole, rh);
            let (d, gg) = kernels(k0 * v3::norm(r), mm, mr);
            delta[i * n + j] = gamma * d;
            delta[j * n + i] = gamma * d;
            g[i * n + j] = gamma * gg;
            g[j * n + i] = gamma * gg;
        }
    }
    (delta, g)
}

fn real_mat(n: usize, v: &[f64]) -> Mat {
    Mat { n, data: v.iter().map(|&re| C64 { re, im: 0.0 }).collect() }
}

/// `(Δ, G)` for the sites, in cm⁻¹.
// @spec NC-GYM-QUGB-003
pub fn coupling(sites: &[Site]) -> (Mat, Mat) {
    let (d, g) = coupling_real(sites);
    (real_mat(sites.len(), &d), real_mat(sites.len(), &g))
}

/// Static-disorder offsets `ε_n` (cm⁻¹) for one dimer's sites: `ε_n = W·(u_n − 1/2)` with
/// `u_n = (splitmix64_once(seed + GOLDEN·(n + 1)) >> 11)·2⁻⁵³` and `n = label − 1`.
// @spec NC-GYM-QUGB-003
pub fn disorder_offsets(disorder_seed: u64, w_cm: f64, labels: &[u8]) -> Vec<f64> {
    labels
        .iter()
        .map(|&l| {
            let n = (l - 1) as u64;
            let x = nc_datagen::splitmix64_once(disorder_seed.wrapping_add(GOLDEN.wrapping_mul(n + 1)));
            let u = (x >> 11) as f64 * (1.0 / (1u64 << 53) as f64);
            w_cm * (u - 0.5)
        })
        .collect()
}

/// Eigen-spectrum of `H_eff`: energies `E_j` (relative to ω₀) and rates `Γ_j`, both cm⁻¹.
#[derive(Clone, Debug)]
pub struct Spectrum {
    pub energies_cm: Vec<f64>,
    pub gammas_cm: Vec<f64>,
}

/// `H_eff − ω₀ = diag(ε) + Δ − (i/2) G` (cm⁻¹), with `G` as given.
pub(crate) fn h_eff(offsets_cm: &[f64], delta: &[f64], g: &[f64]) -> DMatrix<Complex64> {
    let n = offsets_cm.len();
    DMatrix::from_fn(n, n, |i, j| {
        let re = delta[i * n + j] + if i == j { offsets_cm[i] } else { 0.0 };
        Complex64::new(re, -0.5 * g[i * n + j])
    })
}

/// Size above which `H_eff`'s eigenvalues come from the complex-symmetric solver.
const CSYM_MIN_N: usize = 64;

/// Where the tridiagonal reduction of a large `H_eff` runs (design §9).
enum Reduction<'a> {
    /// The `QUGB_GPU_SOLVER` worker for `N ≥ gpu::GPU_MIN_N` when one is available, else the CPU.
    Auto,
    Cpu,
    Gpu(&'a mut crate::gpu::Bridge),
}

/// Eigenvalues of `H_eff − ω₀`. Small systems use the general complex Schur solver; large
/// ones the complex-symmetric tridiagonal solver (`csym`), whose reduction may run on the GPU
/// worker, falling back to Schur if that reduction is ill-conditioned.
fn eigenvalues_h_eff(offsets_cm: &[f64], delta: &[f64], g: &[f64], how: Reduction) -> std::io::Result<Vec<Complex64>> {
    let n = offsets_cm.len();
    if n >= CSYM_MIN_N {
        let mut a = Vec::with_capacity(n * n);
        for i in 0..n {
            for j in 0..n {
                let re = delta[i * n + j] + if i == j { offsets_cm[i] } else { 0.0 };
                a.push(Complex64::new(re, -0.5 * g[i * n + j]));
            }
        }
        let reduced = match how {
            Reduction::Gpu(b) => b.tridiagonalize(&a, n)?,
            Reduction::Auto if n >= crate::gpu::GPU_MIN_N => match crate::gpu::tridiagonalize_shared(&a, n) {
                Some(r) => r,
                None => crate::csym::tridiagonalize(&mut a, n),
            },
            _ => crate::csym::tridiagonalize(&mut a, n),
        };
        drop(a);
        if let Some(v) = reduced.and_then(|(d, e)| crate::csym::tridiagonal_eigenvalues(d, e)) {
            return Ok(v);
        }
    }
    Ok(linalg::eigenvalues(h_eff(offsets_cm, delta, g)))
}

fn spectrum_by(sites: &[Site], offsets_cm: &[f64], how: Reduction) -> std::io::Result<Spectrum> {
    assert_eq!(sites.len(), offsets_cm.len(), "one offset per site");
    let (d, g) = coupling_real(sites);
    let vals = eigenvalues_h_eff(offsets_cm, &d, &g, how)?;
    Ok(Spectrum { energies_cm: vals.iter().map(|z| z.re).collect(), gammas_cm: vals.iter().map(|z| -2.0 * z.im).collect() })
}

/// Eigenvalues `λ_j = E_j − (i/2)Γ_j` of `H_eff` (relative to ω₀). Large networks use the
/// `QUGB_GPU_SOLVER` worker when one is available, else the CPU.
// @spec NC-GYM-QUGB-003, NC-GYM-QUGB-022
pub fn spectrum(sites: &[Site], offsets_cm: &[f64]) -> Spectrum {
    spectrum_by(sites, offsets_cm, Reduction::Auto).expect("the automatic reduction falls back instead of failing")
}

/// `spectrum` with the reduction on the CPU.
pub fn spectrum_cpu(sites: &[Site], offsets_cm: &[f64]) -> Spectrum {
    spectrum_by(sites, offsets_cm, Reduction::Cpu).expect("the CPU reduction does not fail")
}

/// `spectrum` with the reduction of any network of `N ≥ 64` sites on `bridge`.
pub fn spectrum_gpu(bridge: &mut crate::gpu::Bridge, sites: &[Site], offsets_cm: &[f64]) -> std::io::Result<Spectrum> {
    spectrum_by(sites, offsets_cm, Reduction::Gpu(bridge))
}

/// One eigenstate of `H_eff`: its rate ratio `Γ_j/γ` and its right eigenvector, normalized to
/// `⟨φ|φ⟩ = 1` (design §5).
#[derive(Clone, Debug)]
pub struct Eigenstate {
    pub gamma_ratio: f64,
    pub vector: Vec<C64>,
}

/// Every eigenstate of `H_eff` for small networks (the dimer panels of [G1]).
// @spec NC-GYM-QUGB-013
pub fn eigenstates(sites: &[Site], offsets_cm: &[f64]) -> Vec<Eigenstate> {
    assert_eq!(sites.len(), offsets_cm.len(), "one offset per site");
    let (d, g) = coupling_real(sites);
    let (vals, vecs) = linalg::eigen(h_eff(offsets_cm, &d, &g));
    let gamma = gamma_cm();
    (0..vals.len()).map(|k| Eigenstate { gamma_ratio: -2.0 * vals[k].im / gamma, vector: vecs.column(k).iter().map(|&z| linalg::from_c(z)).collect() }).collect()
}

/// Thermal quantum yield at `t_kelvin`: `⟨Γ⟩_th / (⟨Γ⟩_th + Γ_nr)` with Boltzmann weights
/// over every eigenstate (design §5). Weights are shifted by the lowest energy, which
/// leaves the ratio unchanged.
// @spec NC-GYM-QUGB-004
pub fn thermal_qy(spec: &Spectrum, t_kelvin: f64) -> f64 {
    let beta = 1.0 / (KB_CM_PER_K * t_kelvin);
    let e_min = spec.energies_cm.iter().copied().fold(f64::INFINITY, f64::min);
    let (mut num, mut z) = (0.0, 0.0);
    for (e, g) in spec.energies_cm.iter().zip(&spec.gammas_cm) {
        let w = (-beta * (e - e_min)).exp();
        num += w * g;
        z += w;
    }
    let gth = num / z;
    gth / (gth + gamma_nr_cm())
}

/// Row `i` of the open `H_eff − ω₀` (design §5), formed from the sites and offsets alone.
// @spec NC-GYM-QUGB-029
pub fn h_eff_row(sites: &[Site], offsets_cm: &[f64], i: usize, row: &mut [Complex64]) {
    let _ = (sites, offsets_cm, i, row);
    todo!("NC-GYM-QUGB-029")
}

/// Eigenvalues of a complex-symmetric row-major `n × n` matrix by the reduction its order
/// selects (design §9): Schur below 64, the complex-symmetric reduction from 64 with the GPU
/// worker from 2,000 when one is available, and Schur as the fallback.
// @spec NC-GYM-QUGB-024
pub fn symmetric_eigenvalues(a: Vec<Complex64>, n: usize) -> Vec<Complex64> {
    let _ = (a, n);
    todo!("NC-GYM-QUGB-024")
}

/// `symmetric_eigenvalues` with the reduction on the CPU.
// @spec NC-GYM-QUGB-024
pub fn symmetric_eigenvalues_cpu(a: Vec<Complex64>, n: usize) -> Vec<Complex64> {
    let _ = (a, n);
    todo!("NC-GYM-QUGB-024")
}

/// Superradiant enhancement `η_SR = max_j Γ_j / γ` (design §5).
pub fn eta_sr(spec: &Spectrum) -> f64 {
    spec.gammas_cm.iter().copied().fold(0.0, f64::max) / gamma_cm()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::geometry;

    /// The complex-symmetric solver agrees with the general Schur solver on ordered
    /// 1JFF assemblies, eigenvalue by eigenvalue.
    #[test]
    fn csym_solver_matches_schur() {
        let g = geometry::read_pdb(&std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("reference/1JFF.pdb")).unwrap();
        for s in [1usize, 2] {
            let a = geometry::assemble(&vec![g.clone(); 13 * s], &vec![Default::default(); 13 * s], s);
            let n = a.sites.len();
            let (d, gg) = coupling_real(&a.sites);
            let w = disorder_offsets(42, 200.0, &a.sites.iter().map(|x| x.label).collect::<Vec<_>>());
            for offs in [vec![0.0; n], w] {
                let mut x = linalg::eigenvalues(h_eff(&offs, &d, &gg));
                let mut y = crate::csym::eigenvalues(h_eff(&offs, &d, &gg).transpose().as_slice().to_vec(), n).expect("csym");
                let key = |z: &Complex64| (z.re, z.im);
                x.sort_by(|a, b| key(a).partial_cmp(&key(b)).unwrap());
                y.sort_by(|a, b| key(a).partial_cmp(&key(b)).unwrap());
                for (p, q) in x.iter().zip(&y) {
                    assert!((p - q).norm() < 1e-9, "{p} vs {q}");
                }
            }
        }
    }
}
