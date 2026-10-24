use crate::geometry::Site;
use crate::Mat;

/// Single-site radiative rate γ in cm⁻¹ (design §5).
pub fn gamma_cm() -> f64 {
    todo!("NC-GYM-QUGB-004")
}
/// Non-radiative rate `γ(1 − 0.124)/0.124` in cm⁻¹.
pub fn gamma_nr_cm() -> f64 {
    todo!("NC-GYM-QUGB-004")
}
/// `(Δ, G)` for the sites, in cm⁻¹.
pub fn coupling(_sites: &[Site]) -> (Mat, Mat) {
    todo!("NC-GYM-QUGB-003")
}
/// Static-disorder offsets `ε_n` (cm⁻¹) for one dimer's sites.
pub fn disorder_offsets(_disorder_seed: u64, _w_cm: f64, _labels: &[u8]) -> Vec<f64> {
    todo!("NC-GYM-QUGB-003")
}
/// Eigen-spectrum of `H_eff`: energies `E_j` (relative to ω₀) and rates `Γ_j`, both cm⁻¹.
#[derive(Clone, Debug)]
pub struct Spectrum {
    pub energies_cm: Vec<f64>,
    pub gammas_cm: Vec<f64>,
}
pub fn spectrum(_sites: &[Site], _offsets_cm: &[f64]) -> Spectrum {
    todo!("NC-GYM-QUGB-003")
}
/// Thermal quantum yield at `t_kelvin`.
pub fn thermal_qy(_spec: &Spectrum, _t_kelvin: f64) -> f64 {
    todo!("NC-GYM-QUGB-004")
}
