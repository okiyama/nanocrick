use crate::geometry::Site;
use crate::Mat;

/// Initial preparations of [G1].
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Prep {
    Superradiant,
    Subradiant,
    Coherent,
    Mixed,
    Site(usize),
}

/// The initial density matrix on the `N + 1`-dimensional space (index 0 = ground state).
pub fn initial_state(_sites: &[Site], _prep: Prep) -> Mat {
    todo!("NC-GYM-QUGB-006")
}
/// Evolves `rho0` under the design §5 Lindblad equation, returning `ρ(t)` at each time (ps).
pub fn evolve(_sites: &[Site], _rho0: &Mat, _times_ps: &[f64]) -> Vec<Mat> {
    todo!("NC-GYM-QUGB-012")
}
