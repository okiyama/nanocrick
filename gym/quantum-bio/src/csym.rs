//! Eigenvalues of a large complex-symmetric matrix (`Aᵀ = A`, not Hermitian).
//!
//! `H_eff = H₀ + Δ − (i/2)G` is complex symmetric because `Δ` and `G` are real symmetric.
//! It is reduced to complex-symmetric tridiagonal form by complex-orthogonal Householder
//! reflectors `P = I − τ v vᵀ` (`PᵀP = I`, so the reduction is a similarity and keeps the
//! eigenvalues), then the tridiagonal eigenvalues come from implicit QL with complex
//! rotations `c² + s² = 1`. Complex-orthogonal reflectors are well conditioned only while
//! `|vᵀv|` stays comparable to `‖v‖²`; that holds when the anti-Hermitian part is small
//! relative to the Hermitian part, as it is here (`G ~ γ`, `Δ ≫ γ`). A reflector with
//! `|vᵀv| < 10⁻⁶‖v‖²` aborts the reduction and the caller falls back to the general
//! (unitary) Schur solver.
//!
//! The dense reduction is parallelized over rows with `std::thread::scope`.
use num_complex::Complex64;

const ZERO: Complex64 = Complex64::new(0.0, 0.0);

/// A reflector with `|vᵀv|` below this fraction of `‖v‖²` is near-isotropic and the reduction
/// declines (design §9); `QUGB_CSYM_MIN_RATIO` overrides the default `1e-6` for diagnostics.
fn min_ratio() -> f64 {
    static R: std::sync::OnceLock<f64> = std::sync::OnceLock::new();
    *R.get_or_init(|| std::env::var("QUGB_CSYM_MIN_RATIO").ok().and_then(|s| s.parse().ok()).unwrap_or(1e-6))
}

fn threads() -> usize {
    std::thread::available_parallelism().map(|n| n.get()).unwrap_or(1)
}

/// Splits rows `lo..n` of `a` (row-major, `n × n`) into contiguous chunks, one per thread,
/// and runs `f(row_index, row)` on every row.
fn par_rows<F>(a: &mut [Complex64], n: usize, lo: usize, f: F)
where
    F: Fn(usize, &mut [Complex64]) + Sync,
{
    let rows = n - lo;
    // One thread per 32,768 elements of the trailing rows: a small matrix (a bulk-tube block of
    // order 208, for instance) is reduced on the calling thread, which may itself be one of many.
    let t = threads().min(rows * n / 32_768).max(1);
    let tail = &mut a[lo * n..];
    if t == 1 {
        for (r, row) in tail.chunks_mut(n).enumerate() {
            f(lo + r, row);
        }
        return;
    }
    let per = rows.div_ceil(t);
    std::thread::scope(|s| {
        for (c, chunk) in tail.chunks_mut(per * n).enumerate() {
            let f = &f;
            s.spawn(move || {
                for (r, row) in chunk.chunks_mut(n).enumerate() {
                    f(lo + c * per + r, row);
                }
            });
        }
    });
}

/// Reduces `a` (row-major `n × n`, complex symmetric) to tridiagonal `(d, e)` with
/// `e[i]` coupling `i` and `i + 1`. `None` on a near-isotropic reflector.
pub(crate) fn tridiagonalize(a: &mut [Complex64], n: usize) -> Option<(Vec<Complex64>, Vec<Complex64>)> {
    let mut d = vec![ZERO; n];
    let mut e = vec![ZERO; n];
    let mut v = vec![ZERO; n];
    let mut p = vec![ZERO; n];
    for k in 0..n.saturating_sub(1) {
        d[k] = a[k * n + k];
        let lo = k + 1;
        // Column k below the diagonal equals row k right of it (symmetry).
        let x: Vec<Complex64> = a[k * n + lo..k * n + n].to_vec();
        let tail_norm2: f64 = x[1..].iter().map(|z| z.norm_sqr()).sum();
        if tail_norm2 == 0.0 {
            e[k] = x[0];
            continue;
        }
        let xtx: Complex64 = x.iter().map(|z| z * z).sum();
        let mut alpha = xtx.sqrt();
        if (x[0].conj() * alpha).re > 0.0 {
            alpha = -alpha;
        }
        v[lo..n].copy_from_slice(&x);
        v[lo] -= alpha;
        let vtv: Complex64 = v[lo..n].iter().map(|z| z * z).sum();
        let vnorm2: f64 = v[lo..n].iter().map(|z| z.norm_sqr()).sum();
        if vtv.norm() < min_ratio() * vnorm2 {
            return None;
        }
        let tau = Complex64::new(2.0, 0.0) / vtv;
        e[k] = alpha;
        // p = τ A' v over the trailing block.
        {
            let vv = &v;
            let pp: Vec<Complex64> = {
                let mut out = vec![ZERO; n - lo];
                let a_ro: &[Complex64] = a;
                let t = threads().min((n - lo) * (n - lo) / 32_768).max(1);
                let per = (n - lo).div_ceil(t);
                std::thread::scope(|s| {
                    for (c, chunk) in out.chunks_mut(per).enumerate() {
                        s.spawn(move || {
                            for (r, o) in chunk.iter_mut().enumerate() {
                                let i = lo + c * per + r;
                                let row = &a_ro[i * n + lo..i * n + n];
                                *o = tau * row.iter().zip(&vv[lo..n]).map(|(x, y)| x * y).sum::<Complex64>();
                            }
                        });
                    }
                });
                out
            };
            p[lo..n].copy_from_slice(&pp);
        }
        let vtp: Complex64 = v[lo..n].iter().zip(&p[lo..n]).map(|(x, y)| x * y).sum();
        let kk = tau * vtp * 0.5;
        for i in lo..n {
            p[i] -= kk * v[i];
        }
        // A' ← A' − v wᵀ − w vᵀ with w = p.
        let (vv, ww) = (&v, &p);
        par_rows(a, n, lo, |i, row| {
            let (vi, wi) = (vv[i], ww[i]);
            for j in lo..n {
                row[j] -= vi * ww[j] + wi * vv[j];
            }
        });
        // Row and column k are now (…, α, 0, …); the trailing block no longer references them.
    }
    if n > 0 {
        d[n - 1] = a[(n - 1) * n + n - 1];
    }
    Some((d, e))
}

/// Where implicit QL stopped converging: the eigenvalue index `l` it was working on, the end
/// `m` of the unreduced block, and the iterations spent on it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct QlFailure {
    pub l: usize,
    pub m: usize,
    pub iterations: usize,
}

/// Eigenvalues of a complex-symmetric tridiagonal matrix by implicit QL, or where QL gave up.
pub(crate) fn tridiagonal_eigenvalues_checked(mut d: Vec<Complex64>, mut e: Vec<Complex64>) -> Result<Vec<Complex64>, QlFailure> {
    let n = d.len();
    if n == 0 {
        return Ok(d);
    }
    e[n - 1] = ZERO;
    let one = Complex64::new(1.0, 0.0);
    for l in 0..n {
        let mut iter = 0;
        loop {
            let mut m = l;
            while m < n - 1 {
                let dd = d[m].norm() + d[m + 1].norm();
                if e[m].norm() <= f64::EPSILON * dd {
                    break;
                }
                m += 1;
            }
            if m == l {
                break;
            }
            iter += 1;
            if iter > 100 {
                return Err(QlFailure { l, m, iterations: iter });
            }
            let mut g = (d[l + 1] - d[l]) / (e[l] * 2.0);
            let mut r = (g * g + one).sqrt();
            if (g - r).norm() > (g + r).norm() {
                r = -r;
            }
            g = d[m] - d[l] + e[l] / (g + r);
            let (mut s, mut c, mut p) = (one, one, ZERO);
            let mut i = m;
            let mut early = false;
            while i > l {
                i -= 1;
                let f = s * e[i];
                let b = c * e[i];
                r = (f * f + g * g).sqrt();
                e[i + 1] = r;
                if r.norm() == 0.0 {
                    d[i + 1] -= p;
                    e[m] = ZERO;
                    early = true;
                    break;
                }
                s = f / r;
                c = g / r;
                g = d[i + 1] - p;
                r = (d[i] - g) * s + c * b * 2.0;
                p = s * r;
                d[i + 1] = g + p;
                g = c * r - b;
            }
            if early {
                continue;
            }
            d[l] -= p;
            e[l] = g;
            e[m] = ZERO;
        }
    }
    Ok(d)
}

#[cfg(test)]
/// Eigenvalues of the complex-symmetric `a` (row-major `n × n`); `None` when the
/// complex-orthogonal reduction is ill-conditioned or QL does not converge.
pub fn eigenvalues(mut a: Vec<Complex64>, n: usize) -> Option<Vec<Complex64>> {
    let (d, e) = tridiagonalize(&mut a, n)?;
    drop(a);
    tridiagonal_eigenvalues_checked(d, e).ok()
}
