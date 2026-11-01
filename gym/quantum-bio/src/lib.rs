//! Tryptophan-network parity harness (`NC-GYM-QUGB`, `docs/intent/gym/quantum-bio/`).
//! The solver uses IEEE-754 arithmetic under the HLD floating-point exemption; only the
//! integer dimer configuration (profile 4) enters engine state.

pub type Vec3 = [f64; 3];

/// A complex number (the solver's numeric type).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct C64 {
    pub re: f64,
    pub im: f64,
}

/// A dense square matrix in row-major order.
#[derive(Clone, Debug, PartialEq)]
pub struct Mat {
    pub n: usize,
    pub data: Vec<C64>,
}

impl Mat {
    pub fn zeros(n: usize) -> Mat {
        Mat { n, data: vec![C64::default(); n * n] }
    }
    pub fn at(&self, i: usize, j: usize) -> C64 {
        self.data[i * self.n + j]
    }
}

mod csym;
pub use csym::QlFailure;
mod linalg;
mod v3;

/// Structures, site model and assembly (design §3–4).
pub mod geometry;
/// Out-of-band GPU worker for the tridiagonal reduction (design §9).
pub mod gpu;

/// Hamiltonian, spectrum and quantum yield (design §5).
pub mod model;

/// Bulk tube: periodic closure of an assembly and its block solver (design §5, §9).
pub mod bulk;

/// Lindblad dynamics and observables (design §5).
pub mod dynamics;

pub mod observables;

/// Dimer configuration slots, seeds and savepoints (design §5a, §8).
pub mod config;

/// Reference curves and fixture checks (design §6, §9).
pub mod reference;

/// Parity targets (design §6). Each returns `Err` listing every failing point, judged by
/// the design §6 tolerances; all run on the CPU (`NC-GYM-QUGB-017`).
pub mod parity;
