use crate::Mat;

/// `Σ_{i≠j} |ρ_ij|` over the site block (ground state excluded).
pub fn cl1(_rho: &Mat) -> f64 {
    todo!("NC-GYM-QUGB-013")
}
/// Pairwise `C_l1 = 2|ρ_ab|` for sites `a`, `b` (0-based site indices).
pub fn pairwise_cl1(_rho: &Mat, _a: usize, _b: usize) -> f64 {
    todo!("NC-GYM-QUGB-013")
}
/// Pairwise logarithmic negativity on the two-site reduced state.
pub fn pairwise_en(_rho: &Mat, _a: usize, _b: usize) -> f64 {
    todo!("NC-GYM-QUGB-013")
}
/// Correlated coherence between site sets `a` and `b`.
pub fn c_corr(_rho: &Mat, _a: &[usize], _b: &[usize]) -> f64 {
    todo!("NC-GYM-QUGB-013")
}
/// Trace distance between the 17-dimensional reduced states of two density matrices on
/// the site set `x`.
pub fn trace_distance_reduced(_rho1: &Mat, _rho2: &Mat, _x: &[usize]) -> f64 {
    todo!("NC-GYM-QUGB-007")
}
/// `𝒩` from `D(t_i)` sampled at 1 ps (design §5 centred-difference rule).
pub fn backflow(_d: &[f64]) -> f64 {
    todo!("NC-GYM-QUGB-007")
}
