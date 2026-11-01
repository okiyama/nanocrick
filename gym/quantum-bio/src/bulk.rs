//! Bulk tube: the periodic closure of an assembly along the protofilament axis and its
//! block-circulant solver (design §5, §9).
use crate::geometry::Site;
use crate::model::Spectrum;
use num_complex::Complex64;

/// Spiral pitch along `x`, nm (design §4 step 5).
pub const SPIRAL_PITCH_NM: f64 = 8.0;
/// Largest supercell, in spirals (design §5, §5a).
pub const MAX_SUPERCELL_SPIRALS: usize = 100;
/// Axial separations within this of `L/2` modulo `L` are ties (design §5).
pub const TIE_TOL_NM: f64 = 1e-9;

/// Why a bulk tube cannot be built.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum BulkError {
    /// Fewer than two copies of the supercell.
    TooFewCopies(usize),
    /// A supercell outside `1 … 100` spirals.
    SupercellSpirals(usize),
    /// Sites and offsets of different lengths.
    Lengths { sites: usize, offsets: usize },
}

/// A bulk tube (design §5): a supercell of `spirals` spirals (its sites placed by design §4)
/// repeated `copies` times along `+x`, closed with period `8.0 nm · spirals · copies`.
#[derive(Clone, Debug)]
pub struct BulkTube<'a> {
    pub sites: &'a [Site],
    pub offsets_cm: &'a [f64],
    pub spirals: usize,
    pub copies: usize,
}

impl<'a> BulkTube<'a> {
    /// Rejects `copies < 2` and `spirals` outside `1 … 100` before any geometry is built.
    // @spec NC-GYM-QUGB-023
    pub fn new(sites: &'a [Site], offsets_cm: &'a [f64], spirals: usize, copies: usize) -> Result<BulkTube<'a>, BulkError> {
        let _ = (sites, offsets_cm, spirals, copies);
        todo!("NC-GYM-QUGB-023")
    }

    /// The axial period `L` in nm.
    pub fn period_nm(&self) -> f64 {
        SPIRAL_PITCH_NM * (self.spirals * self.copies) as f64
    }

    /// Order `B` of one block: the sites of the supercell.
    pub fn block_order(&self) -> usize {
        self.sites.len()
    }

    /// Sites of the whole tube, `M · B`.
    pub fn site_count(&self) -> usize {
        self.sites.len() * self.copies
    }

    /// The blocks `B_d`, `d = 0 … M−1`, each `B × B` row-major: the coupling between site `i`
    /// of copy 0 and site `j` of copy `d` under the minimum-image rule.
    // @spec NC-GYM-QUGB-023
    pub fn blocks(&self) -> Vec<Vec<Complex64>> {
        todo!("NC-GYM-QUGB-023")
    }

    /// The dense `(M·B) × (M·B)` bulk `H_eff − ω₀`, row-major, built directly from the blocks.
    // @spec NC-GYM-QUGB-023
    pub fn dense_h_eff(&self) -> Vec<Complex64> {
        todo!("NC-GYM-QUGB-023")
    }

    /// The pooled spectrum through the real cosine/sine block decomposition; blocks of order
    /// 2,000 and above go to the GPU worker when one is available.
    // @spec NC-GYM-QUGB-024
    pub fn spectrum(&self) -> Spectrum {
        todo!("NC-GYM-QUGB-024")
    }

    /// `spectrum` with every block reduced on the CPU.
    // @spec NC-GYM-QUGB-024
    pub fn spectrum_cpu(&self) -> Spectrum {
        todo!("NC-GYM-QUGB-024")
    }
}

/// `(Δ_nm, G_nm)` in cm⁻¹ of a pair of distinct sites under the axial period `l_nm`: the
/// kernels of design §5 at the pair's minimum image, averaged over the two images where the
/// axial separation is within `TIE_TOL_NM` of `l_nm / 2` modulo `l_nm`.
// @spec NC-GYM-QUGB-023
pub fn coupling_periodic(a: &Site, b: &Site, l_nm: f64) -> (f64, f64) {
    let _ = (a, b, l_nm);
    todo!("NC-GYM-QUGB-023")
}
