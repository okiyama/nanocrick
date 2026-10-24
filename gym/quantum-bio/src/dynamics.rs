use crate::geometry::Site;
use crate::linalg::{self, from_c, to_c};
use crate::model::{self, CM_TO_PER_PS, LAMBDA0_NM};
use crate::{Mat, C64};
use nalgebra::DMatrix;
use num_complex::Complex64;

/// Initial preparations of [G1].
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Prep {
    Superradiant,
    Subradiant,
    Coherent,
    Mixed,
    Site(usize),
}

/// Relative tolerance of the adaptive integrator (design §5).
pub const RTOL: f64 = 1e-8;
/// Absolute tolerance of the adaptive integrator (design §5).
pub const ATOL: f64 = 1e-10;

/// `ν̃₀ = 1/λ₀` in cm⁻¹.
fn omega0_cm() -> f64 {
    1e7 / LAMBDA0_NM
}

/// The initial density matrix on the `N + 1`-dimensional space (index 0 = ground state).
/// Eigenstate preparations use the right eigenvectors of `H_eff` (design §5), normalized
/// to `⟨ψ|ψ⟩ = 1`.
// @spec NC-GYM-QUGB-006
pub fn initial_state(sites: &[Site], prep: Prep) -> Mat {
    let n = sites.len();
    let pure = |psi: &[Complex64]| {
        let mut m = Mat::zeros(n + 1);
        for i in 0..n {
            for j in 0..n {
                m.data[(i + 1) * (n + 1) + j + 1] = from_c(psi[i] * psi[j].conj());
            }
        }
        m
    };
    match prep {
        Prep::Superradiant | Prep::Subradiant => {
            let (d, g) = model::coupling_real(sites);
            let (vals, vecs) = linalg::eigen(model::h_eff(&vec![0.0; n], &d, &g));
            let rate = |k: usize| -2.0 * vals[k].im;
            let pick = (0..n).max_by(|&a, &b| {
                let o = rate(a).partial_cmp(&rate(b)).unwrap();
                if prep == Prep::Superradiant {
                    o
                } else {
                    o.reverse()
                }
            });
            let k = pick.expect("at least one site");
            let psi: Vec<Complex64> = vecs.column(k).iter().copied().collect();
            pure(&psi)
        }
        Prep::Coherent => pure(&vec![Complex64::new(1.0 / (n as f64).sqrt(), 0.0); n]),
        Prep::Mixed => {
            let mut m = Mat::zeros(n + 1);
            for i in 1..=n {
                m.data[i * (n + 1) + i] = C64 { re: 1.0 / n as f64, im: 0.0 };
            }
            m
        }
        Prep::Site(k) => {
            assert!(k < n, "site {k} out of range");
            let mut psi = vec![Complex64::new(0.0, 0.0); n];
            psi[k] = Complex64::new(1.0, 0.0);
            pure(&psi)
        }
    }
}

/// The generator of the single-excitation block, `M = −i·2πc·(H − (i/2) G₊)` in ps⁻¹,
/// with `H = H₀ + Δ` relative to `ω₀` and `G₊ = V max(Λ, 0) Vᵀ` (design §5: negative
/// eigenvalues of `G` are clamped to 0).
pub(crate) struct Generator {
    n: usize,
    m: DMatrix<Complex64>,
}

impl Generator {
    pub(crate) fn new(sites: &[Site], offsets_cm: &[f64]) -> Generator {
        let n = sites.len();
        let (d, g) = model::coupling_real(sites);
        let g_plus = clamp_psd(n, &g);
        let m = DMatrix::from_fn(n, n, |i, j| {
            let h = d[i * n + j] + if i == j { offsets_cm[i] } else { 0.0 };
            // −i (h − i g/2) = −g/2 − i h
            Complex64::new(-0.5 * g_plus[i * n + j], -h) * CM_TO_PER_PS
        });
        Generator { n, m }
    }

    /// Integrates `X' = M X` (each column one factor of `ρ_ee = Ψ Ψ†`, or the
    /// ground-coherence column) with Dormand–Prince 5(4) at `RTOL`/`ATOL`, calling
    /// `sample(i, X(t_i))` at each requested time. Sample times are served by the
    /// method's continuous extension and never shorten a step; only the final time
    /// ends the last step. Returns the number of accepted and rejected steps.
    pub(crate) fn propagate(&self, x0: &DMatrix<Complex64>, times: &[f64], mut sample: impl FnMut(usize, &DMatrix<Complex64>)) -> (usize, usize) {
        assert_eq!(x0.nrows(), self.n);
        assert!(times.windows(2).all(|w| w[0] <= w[1]), "sample times ascending");
        assert!(times.first().is_none_or(|&t| t >= 0.0), "sample times start at t >= 0");
        let Some(&t_end) = times.last() else { return (0, 0) };
        let mut next = 0;
        let mut t = 0.0f64;
        while next < times.len() && times[next] <= t {
            sample(next, x0);
            next += 1;
        }
        if next == times.len() {
            return (0, 0);
        }
        let f = |x: &DMatrix<Complex64>| &self.m * x;
        let mut x = x0.clone();
        let mut k1 = f(&x);
        let norm_m = self.m.iter().map(|z| z.norm()).fold(0.0, f64::max) * self.n as f64;
        let mut h = (0.01 / norm_m.max(1e-12)).min(t_end);
        let mut rejected = false;
        let (mut n_acc, mut n_rej) = (0, 0);
        let len = (x.len() as f64).max(1.0);
        loop {
            if t + 1.01 * h >= t_end {
                h = t_end - t;
            }
            let k2 = f(&(&x + &k1 * c(h * A21)));
            let k3 = f(&(&x + &k1 * c(h * A31) + &k2 * c(h * A32)));
            let k4 = f(&(&x + &k1 * c(h * A41) + &k2 * c(h * A42) + &k3 * c(h * A43)));
            let k5 = f(&(&x + &k1 * c(h * A51) + &k2 * c(h * A52) + &k3 * c(h * A53) + &k4 * c(h * A54)));
            let k6 = f(&(&x + &k1 * c(h * A61) + &k2 * c(h * A62) + &k3 * c(h * A63) + &k4 * c(h * A64) + &k5 * c(h * A65)));
            let x_new = &x + &k1 * c(h * A71) + &k3 * c(h * A73) + &k4 * c(h * A74) + &k5 * c(h * A75) + &k6 * c(h * A76);
            let k7 = f(&x_new);
            let err_vec = &k1 * c(h * E1) + &k3 * c(h * E3) + &k4 * c(h * E4) + &k5 * c(h * E5) + &k6 * c(h * E6) + &k7 * c(h * E7);
            let mut acc = 0.0;
            for ((e, a), b) in err_vec.iter().zip(x.iter()).zip(x_new.iter()) {
                let sc = ATOL + RTOL * a.norm().max(b.norm());
                acc += (e.norm() / sc).powi(2);
            }
            let err = (acc / len).sqrt();
            if err <= 1.0 {
                n_acc += 1;
                let t_new = if h == t_end - t { t_end } else { t + h };
                while next < times.len() && times[next] <= t_new {
                    if times[next] == t_new {
                        sample(next, &x_new);
                    } else {
                        let theta = (times[next] - t) / h;
                        sample(next, &dense(&x, &x_new, &k1, &k3, &k4, &k5, &k6, &k7, h, theta));
                    }
                    next += 1;
                }
                if next == times.len() {
                    return (n_acc, n_rej);
                }
                t = t_new;
                x = x_new;
                k1 = k7;
                let fac = if err == 0.0 { 10.0 } else { (0.9 * err.powf(-0.2)).clamp(0.2, 10.0) };
                h *= if rejected { fac.min(1.0) } else { fac };
                rejected = false;
            } else {
                n_rej += 1;
                h *= (0.9 * err.powf(-0.2)).clamp(0.2, 1.0);
                rejected = true;
                assert!(h > 1e-14 * t.max(1.0), "step size underflow at t = {t} ps");
            }
        }
    }
}

/// `G₊ = V max(Λ, 0) Vᵀ` for the real symmetric `g` (row-major `n × n`).
fn clamp_psd(n: usize, g: &[f64]) -> Vec<f64> {
    let eig = nalgebra::linalg::SymmetricEigen::new(DMatrix::from_row_slice(n, n, g));
    if eig.eigenvalues.iter().all(|&l| l >= 0.0) {
        return g.to_vec();
    }
    let lam = eig.eigenvalues.map(|l| l.max(0.0));
    let v = &eig.eigenvectors;
    let r = v * DMatrix::from_diagonal(&lam) * v.transpose();
    let mut out = vec![0.0; n * n];
    for i in 0..n {
        for j in 0..n {
            out[i * n + j] = r[(i, j)];
        }
    }
    out
}

fn c(x: f64) -> Complex64 {
    Complex64::new(x, 0.0)
}

// Dormand–Prince 5(4) tableau.
const A21: f64 = 1.0 / 5.0;
const A31: f64 = 3.0 / 40.0;
const A32: f64 = 9.0 / 40.0;
const A41: f64 = 44.0 / 45.0;
const A42: f64 = -56.0 / 15.0;
const A43: f64 = 32.0 / 9.0;
const A51: f64 = 19372.0 / 6561.0;
const A52: f64 = -25360.0 / 2187.0;
const A53: f64 = 64448.0 / 6561.0;
const A54: f64 = -212.0 / 729.0;
const A61: f64 = 9017.0 / 3168.0;
const A62: f64 = -355.0 / 33.0;
const A63: f64 = 46732.0 / 5247.0;
const A64: f64 = 49.0 / 176.0;
const A65: f64 = -5103.0 / 18656.0;
const A71: f64 = 35.0 / 384.0;
const A73: f64 = 500.0 / 1113.0;
const A74: f64 = 125.0 / 192.0;
const A75: f64 = -2187.0 / 6784.0;
const A76: f64 = 11.0 / 84.0;
const E1: f64 = 71.0 / 57600.0;
const E3: f64 = -71.0 / 16695.0;
const E4: f64 = 71.0 / 1920.0;
const E5: f64 = -17253.0 / 339200.0;
const E6: f64 = 22.0 / 525.0;
const E7: f64 = -1.0 / 40.0;
// Continuous extension (Hairer, Nørsett & Wanner, `dopri5` CONTD5).
const D1: f64 = -12715105075.0 / 11282082432.0;
const D3: f64 = 87487479700.0 / 32700410799.0;
const D4: f64 = -10690763975.0 / 1880347072.0;
const D5: f64 = 701980252875.0 / 199316789632.0;
const D6: f64 = -1453857185.0 / 822651844.0;
const D7: f64 = 69997945.0 / 29380423.0;

#[allow(clippy::too_many_arguments)]
fn dense(
    x: &DMatrix<Complex64>,
    x_new: &DMatrix<Complex64>,
    k1: &DMatrix<Complex64>,
    k3: &DMatrix<Complex64>,
    k4: &DMatrix<Complex64>,
    k5: &DMatrix<Complex64>,
    k6: &DMatrix<Complex64>,
    k7: &DMatrix<Complex64>,
    h: f64,
    theta: f64,
) -> DMatrix<Complex64> {
    let ydiff = x_new - x;
    let bspl = k1 * c(h) - &ydiff;
    let r4 = &ydiff - k7 * c(h) - &bspl;
    let r5 = (k1 * c(D1) + k3 * c(D3) + k4 * c(D4) + k5 * c(D5) + k6 * c(D6) + k7 * c(D7)) * c(h);
    let t1 = 1.0 - theta;
    x + (ydiff + (bspl + (r4 + r5 * c(t1)) * c(theta)) * c(t1)) * c(theta)
}

/// Evolves `rho0` under the design §5 Lindblad equation, returning `ρ(t)` at each time (ps).
///
/// The equation is integrated in its exact factorized form: the jump terms only feed
/// `|0⟩⟨0|`, so the excited block stays `ρ_ee(t) = Ψ(t)Ψ(t)†` with `Ψ' = −iH_eff Ψ`
/// (`Ψ(0)` from the eigendecomposition of `ρ_ee(0)`), the ground coherences obey the same
/// equation (times `e^{−iω₀t}` for the `ω₀` the rotating frame removes), and
/// `ρ₀₀ = Tr ρ(0) − Tr ρ_ee(t)` because the dissipator moves exactly the decayed
/// population into `|0⟩` (`Σ_j L_j†L_j = G₊`).
// @spec NC-GYM-QUGB-012
pub fn evolve(sites: &[Site], rho0: &Mat, times_ps: &[f64]) -> Vec<Mat> {
    let n = sites.len();
    assert_eq!(rho0.n, n + 1, "ρ is (N + 1) × (N + 1)");
    let gen = Generator::new(sites, &vec![0.0; n]);
    let (x0, rank) = factor(rho0);
    let trace0: f64 = (0..=n).map(|i| rho0.at(i, i).re).sum();
    let w0 = omega0_cm() * CM_TO_PER_PS;
    let mut out = vec![Mat::zeros(n + 1); times_ps.len()];
    gen.propagate(&x0, times_ps, |i, x| {
        let t = times_ps[i];
        let m = &mut out[i];
        let mut tr_ee = 0.0;
        for a in 0..n {
            for b in 0..n {
                let mut z = Complex64::new(0.0, 0.0);
                for k in 0..rank {
                    z += x[(a, k)] * x[(b, k)].conj();
                }
                if a == b {
                    tr_ee += z.re;
                }
                m.data[(a + 1) * (n + 1) + b + 1] = from_c(z);
            }
        }
        let phase = Complex64::from_polar(1.0, -w0 * t);
        for a in 0..n {
            let z = x[(a, rank)] * phase;
            m.data[(a + 1) * (n + 1)] = from_c(z);
            m.data[a + 1] = from_c(z.conj());
        }
        m.data[0] = C64 { re: trace0 - tr_ee, im: 0.0 };
    });
    out
}

/// `[Ψ | ρ_e0]` for `ρ(0)`: `rank` columns with `ρ_ee = ΨΨ†`, then the ground-coherence column.
fn factor(rho0: &Mat) -> (DMatrix<Complex64>, usize) {
    let n = rho0.n - 1;
    let ee = DMatrix::from_fn(n, n, |i, j| to_c(rho0.at(i + 1, j + 1)));
    let eig = nalgebra::linalg::SymmetricEigen::new(ee);
    let lmax = eig.eigenvalues.iter().copied().fold(0.0, f64::max);
    let keep: Vec<usize> = (0..n).filter(|&k| eig.eigenvalues[k] > 1e-15 * lmax.max(1e-300)).collect();
    let rank = keep.len();
    let mut x = DMatrix::<Complex64>::zeros(n, rank + 1);
    for (col, &k) in keep.iter().enumerate() {
        let s = Complex64::new(eig.eigenvalues[k].sqrt(), 0.0);
        for i in 0..n {
            x[(i, col)] = eig.eigenvectors[(i, k)] * s;
        }
    }
    for i in 0..n {
        x[(i, rank)] = to_c(rho0.at(i + 1, 0));
    }
    (x, rank)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::geometry;

    /// The adaptive integration (including dense-output samples) agrees with the exact
    /// propagator `P e^{Λt} P⁻¹` on the ordered dimer.
    #[test]
    fn integrator_matches_exact_propagator() {
        let g = geometry::read_pdb(&std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("reference/1JFF.pdb")).unwrap();
        let sites = geometry::dimer_sites(&g);
        let n = 8;
        let gen = Generator::new(&sites, &[0.0; 8]);
        let (vals, p) = linalg::eigen(gen.m.clone());
        let p_inv = p.clone().try_inverse().unwrap();
        let psi0 = DMatrix::from_fn(n, 1, |i, _| Complex64::new(if i < 4 { 0.5 } else { 0.0 }, 0.0));
        let times = [0.0, 0.37, 13.3, 250.0, 1000.0];
        let mut worst = 0.0f64;
        let steps = gen.propagate(&psi0, &times, |i, x| {
            let e = DMatrix::from_diagonal(&nalgebra::DVector::from_iterator(n, vals.iter().map(|l| (l * times[i]).exp())));
            let exact = &p * e * &p_inv * &psi0;
            let dev = (x - exact).norm();
            eprintln!("t = {} ps: |ψ − ψ_exact| = {dev:.3e}", times[i]);
            worst = worst.max(dev);
        });
        eprintln!("steps (accepted, rejected) = {steps:?}");
        assert!(worst < 1e-4, "max deviation {worst}");
    }
}
