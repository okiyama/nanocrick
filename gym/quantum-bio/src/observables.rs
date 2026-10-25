//! Coherence, entanglement and backflow measures (design §5, [G1] App. C). Density matrices
//! are `(N + 1) × (N + 1)` with index 0 the ground state and site `a` at index `a + 1`.
use crate::linalg::{self, to_c};
use crate::Mat;
use nalgebra::DMatrix;
use num_complex::Complex64;

/// `Σ_{i≠j} |ρ_ij|` over the site block (ground state excluded).
// @spec NC-GYM-QUGB-013
pub fn cl1(rho: &Mat) -> f64 {
    let all: Vec<usize> = (0..rho.n - 1).collect();
    cl1_on(rho, &all)
}

/// `C_l1` of the reduced state on site set `x`: its site block plus a vacuum element with
/// no coherence to it, so only the off-diagonal site-block elements count.
fn cl1_on(rho: &Mat, x: &[usize]) -> f64 {
    let mut s = 0.0;
    for &i in x {
        for &j in x {
            if i != j {
                s += to_c(rho.at(i + 1, j + 1)).norm();
            }
        }
    }
    s
}

/// Eigenstate probability `P = ⟨φ|ρ|φ⟩` over the site block for a site-basis vector `φ`
/// (a normalized right eigenvector of `H_eff`; design §5).
// @spec NC-GYM-QUGB-013
pub fn eigenstate_probability(rho: &Mat, phi: &[crate::C64]) -> f64 {
    let n = phi.len();
    let mut p = Complex64::new(0.0, 0.0);
    for i in 0..n {
        for j in 0..n {
            p += to_c(phi[i]).conj() * to_c(rho.at(i + 1, j + 1)) * to_c(phi[j]);
        }
    }
    p.re
}

/// Pairwise `C_l1 = 2|ρ_ab|` for sites `a`, `b` (0-based site indices).
// @spec NC-GYM-QUGB-013
pub fn pairwise_cl1(rho: &Mat, a: usize, b: usize) -> f64 {
    2.0 * to_c(rho.at(a + 1, b + 1)).norm()
}

/// Pairwise logarithmic negativity `E_N = log₂(2𝒩 + 1)` on the two-site reduced state in
/// the basis `{|00⟩, |10⟩, |01⟩}` (`|11⟩` empty), with `𝒩` the sum of the magnitudes of
/// the negative eigenvalues of its partial transpose.
// @spec NC-GYM-QUGB-013
pub fn pairwise_en(rho: &Mat, a: usize, b: usize) -> f64 {
    let (paa, pbb) = (rho.at(a + 1, a + 1).re, rho.at(b + 1, b + 1).re);
    let cab = to_c(rho.at(a + 1, b + 1));
    let z = Complex64::new(0.0, 0.0);
    // Two-qubit basis |q_a q_b⟩ = |00⟩, |01⟩, |10⟩, |11⟩ (indices 0..3); |10⟩ is site a.
    let mut r = [[z; 4]; 4];
    r[0][0] = Complex64::new(1.0 - paa - pbb, 0.0);
    r[2][2] = Complex64::new(paa, 0.0);
    r[1][1] = Complex64::new(pbb, 0.0);
    r[2][1] = cab;
    r[1][2] = cab.conj();
    // Partial transpose on qubit b: ⟨i_a i_b|ρ^T_b|j_a j_b⟩ = ⟨i_a j_b|ρ|j_a i_b⟩.
    let pt = DMatrix::from_fn(4, 4, |i, j| {
        let (ia, ib, ja, jb) = (i >> 1, i & 1, j >> 1, j & 1);
        r[(ia << 1) | jb][(ja << 1) | ib]
    });
    let neg: f64 = linalg::hermitian_eigenvalues(pt).iter().filter(|&&l| l < 0.0).map(|l| -l).sum();
    (2.0 * neg + 1.0).log2()
}

/// Correlated coherence `C_l1(ρ_AB) − C_l1(ρ_A) − C_l1(ρ_B)` between site sets `a` and `b`.
// @spec NC-GYM-QUGB-013
pub fn c_corr(rho: &Mat, a: &[usize], b: &[usize]) -> f64 {
    let mut ab: Vec<usize> = a.iter().chain(b).copied().collect();
    ab.sort_unstable();
    ab.dedup();
    cl1_on(rho, &ab) - cl1_on(rho, a) - cl1_on(rho, b)
}

/// Trace distance `½‖ρ⁽¹⁾_X − ρ⁽²⁾_X‖₁` between the reduced states on site set `x`: the
/// `|x| × |x|` site block plus the vacuum element `1 − Tr` of that block (design §5).
// @spec NC-GYM-QUGB-007
pub fn trace_distance_reduced(rho1: &Mat, rho2: &Mat, x: &[usize]) -> f64 {
    let m = x.len();
    let diff = DMatrix::from_fn(m, m, |i, j| to_c(rho1.at(x[i] + 1, x[j] + 1)) - to_c(rho2.at(x[i] + 1, x[j] + 1)));
    reduced_trace_distance(diff)
}

/// `½(|Δvac| + ‖Δ_block‖₁)` from the site-block difference; `Δvac = −Tr Δ_block`.
pub(crate) fn reduced_trace_distance(diff: DMatrix<Complex64>) -> f64 {
    let dvac = -diff.trace().re;
    let s: f64 = linalg::hermitian_eigenvalues(diff).iter().map(|l| l.abs()).sum();
    0.5 * (dvac.abs() + s)
}

/// `𝒩` from `D(t_i)` sampled at 1 ps (design §5): centred differences inside, 2-point
/// one-sided differences at both ends, positive parts summed times 1 ps.
// @spec NC-GYM-QUGB-007
pub fn backflow(d: &[f64]) -> f64 {
    backflow_dt(d, 1.0)
}

/// `backflow` on a uniform grid of spacing `dt` ps (`D` in the same units).
pub(crate) fn backflow_dt(d: &[f64], dt: f64) -> f64 {
    let n = d.len();
    if n < 2 {
        return 0.0;
    }
    let deriv = |i: usize| match i {
        0 => (d[1] - d[0]) / dt,
        _ if i == n - 1 => (d[n - 1] - d[n - 2]) / dt,
        _ => (d[i + 1] - d[i - 1]) / (2.0 * dt),
    };
    (0..n).map(|i| deriv(i).max(0.0)).sum::<f64>() * dt
}
