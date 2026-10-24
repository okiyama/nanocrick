//! Dense linear algebra on top of nalgebra (complex `f64`).
use crate::{Mat, C64};
use nalgebra::{DMatrix, DVector};
use num_complex::Complex64;

pub fn to_c(z: C64) -> Complex64 {
    Complex64::new(z.re, z.im)
}
pub fn from_c(z: Complex64) -> C64 {
    C64 { re: z.re, im: z.im }
}

pub fn to_dmatrix(m: &Mat) -> DMatrix<Complex64> {
    DMatrix::from_fn(m.n, m.n, |i, j| to_c(m.data[i * m.n + j]))
}

/// Complex Schur form `A = Q T Q†` (nalgebra, implicit double-shift QR).
fn schur(a: DMatrix<Complex64>) -> (DMatrix<Complex64>, DMatrix<Complex64>) {
    let n = a.nrows();
    nalgebra::linalg::Schur::try_new(a, 1e-15, 1000 * n.max(10)).expect("complex Schur decomposition did not converge").unpack()
}

/// Eigenvalues of a general complex matrix.
pub fn eigenvalues(a: DMatrix<Complex64>) -> Vec<Complex64> {
    let (_, t) = schur(a);
    (0..t.nrows()).map(|i| t[(i, i)]).collect()
}

/// Eigenvalues and right eigenvectors (columns, each of unit 2-norm) of a general complex
/// matrix with distinct eigenvalues, by back-substitution on the Schur form.
pub fn eigen(a: DMatrix<Complex64>) -> (Vec<Complex64>, DMatrix<Complex64>) {
    let n = a.nrows();
    let scale = a.iter().map(|z| z.norm()).fold(0.0, f64::max).max(f64::MIN_POSITIVE);
    let (q, t) = schur(a);
    let vals: Vec<Complex64> = (0..n).map(|i| t[(i, i)]).collect();
    let mut vecs = DMatrix::<Complex64>::zeros(n, n);
    for k in 0..n {
        let lam = vals[k];
        let mut y = DVector::<Complex64>::zeros(n);
        y[k] = Complex64::new(1.0, 0.0);
        for i in (0..k).rev() {
            let mut s = Complex64::new(0.0, 0.0);
            for j in i + 1..=k {
                s += t[(i, j)] * y[j];
            }
            let mut d = t[(i, i)] - lam;
            if d.norm() < 1e-14 * scale {
                d = Complex64::new(1e-14 * scale, 0.0);
            }
            y[i] = -s / d;
        }
        let x = &q * y;
        let nrm = x.norm();
        vecs.set_column(k, &(x / Complex64::new(nrm, 0.0)));
    }
    (vals, vecs)
}

/// Eigenvalues of a Hermitian matrix.
pub fn hermitian_eigenvalues(a: DMatrix<Complex64>) -> Vec<f64> {
    nalgebra::linalg::SymmetricEigen::new(a).eigenvalues.iter().copied().collect()
}
