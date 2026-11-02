//! Bulk tube: the periodic closure of an assembly along the protofilament axis and its
//! block-circulant solver (design §5, §9).
use crate::geometry::Site;
use crate::model::{self, Spectrum};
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
    /// The stored blocks (`16·B²·M` bytes) would exceed `STORAGE_LIMIT_BYTES`.
    Storage { bytes: u64 },
}

/// Largest block storage a bulk tube may need, `16·B²·M` bytes: 8 GiB, half the host memory of
/// the reference machine (design §9).
pub const STORAGE_LIMIT_BYTES: u64 = 8 << 30;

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
        if copies < 2 {
            return Err(BulkError::TooFewCopies(copies));
        }
        if spirals == 0 || spirals > MAX_SUPERCELL_SPIRALS {
            return Err(BulkError::SupercellSpirals(spirals));
        }
        if sites.len() != offsets_cm.len() {
            return Err(BulkError::Lengths { sites: sites.len(), offsets: offsets_cm.len() });
        }
        let bytes = 16 * (sites.len() as u64).pow(2) * copies as u64;
        if bytes > STORAGE_LIMIT_BYTES {
            return Err(BulkError::Storage { bytes });
        }
        Ok(BulkTube { sites, offsets_cm, spirals, copies })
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
    ///
    /// Each unordered pair is evaluated once and mirrored, so `B_0` and (for even `M`)
    /// `B_{M/2}` are exactly symmetric and `B_{M−d} = B_dᵀ` holds bitwise.
    // @spec NC-GYM-QUGB-023
    pub fn blocks(&self) -> Vec<Vec<Complex64>> {
        let (b, m) = (self.block_order(), self.copies);
        let flat = self.entry_major_blocks();
        (0..m).map(|d| (0..b * b).map(|e| flat[e * m + d]).collect()).collect()
    }

    /// The blocks in one flat array of entry-major order, `flat[(i·B + j)·M + d] = B_d[i][j]`,
    /// so that the transform along `d` runs over contiguous memory. The rows `i` are built in
    /// parallel for `d <= M/2` (for the symmetric blocks `B_0` and `B_{M/2}` only `j >= i`);
    /// a sequential pass then mirrors those and fills `d > M/2` from `B_{M−d}ᵀ`.
    // @spec NC-GYM-QUGB-023
    fn entry_major_blocks(&self) -> Vec<Complex64> {
        let (b, m) = (self.block_order(), self.copies);
        let mut flat = vec![Complex64::new(0.0, 0.0); b * b * m];
        if b == 0 {
            return flat;
        }
        let half = m / 2;
        let symmetric = |d: usize| d == 0 || 2 * d == m;
        let rows_per_thread = b.div_ceil(thread_count());
        std::thread::scope(|scope| {
            for (c, chunk) in flat.chunks_mut(rows_per_thread * b * m).enumerate() {
                scope.spawn(move || {
                    let l = self.period_nm();
                    let (gamma, k0) = (model::gamma_cm(), model::k0_per_nm());
                    for (r, row) in chunk.chunks_mut(b * m).enumerate() {
                        let i = c * rows_per_thread + r;
                        for (j, entry) in row.chunks_mut(m).enumerate() {
                            for (d, slot) in entry.iter_mut().enumerate().take(half + 1) {
                                if symmetric(d) && j < i {
                                    continue;
                                }
                                *slot = if d == 0 && j == i {
                                    Complex64::new(self.offsets_cm[i], -0.5 * gamma)
                                } else {
                                    let mut image = self.sites[j];
                                    image.pos_nm[0] += (d * self.spirals) as f64 * SPIRAL_PITCH_NM;
                                    let (delta, g) = kernel_periodic(gamma, k0, &self.sites[i], &image, l);
                                    Complex64::new(delta, -0.5 * g)
                                };
                            }
                        }
                    }
                });
            }
        });
        for i in 0..b {
            for j in 0..b {
                if j < i {
                    for d in (0..=half).filter(|&d| symmetric(d)) {
                        flat[(i * b + j) * m + d] = flat[(j * b + i) * m + d];
                    }
                }
                for d in half + 1..m {
                    flat[(i * b + j) * m + d] = flat[(j * b + i) * m + (m - d)];
                }
            }
        }
        flat
    }

    /// The dense `(M·B) × (M·B)` bulk `H_eff − ω₀`, row-major, built pair by pair from the
    /// translated copies with the §5 minimum-image rule, independently of `blocks()`: the oracle
    /// of the block decomposition.
    // @spec NC-GYM-QUGB-023
    pub fn dense_h_eff(&self) -> Vec<Complex64> {
        let (b, m) = (self.block_order(), self.copies);
        let n = b * m;
        let l = self.period_nm();
        let (gamma, k0) = (model::gamma_cm(), model::k0_per_nm());
        let placed: Vec<Site> = (0..m)
            .flat_map(|a| {
                self.sites.iter().map(move |s| {
                    let mut t = *s;
                    t.pos_nm[0] += (a * self.spirals) as f64 * SPIRAL_PITCH_NM;
                    t
                })
            })
            .collect();
        let mut h = vec![Complex64::new(0.0, 0.0); n * n];
        for p in 0..n {
            h[p * n + p] = Complex64::new(self.offsets_cm[p % b], -0.5 * gamma);
            for q in p + 1..n {
                let (delta, g) = kernel_periodic(gamma, k0, &placed[p], &placed[q], l);
                let z = Complex64::new(delta, -0.5 * g);
                h[p * n + q] = z;
                h[q * n + p] = z;
            }
        }
        h
    }

    /// The pooled spectrum through the real cosine/sine block decomposition; blocks of order
    /// 2,000 and above go to the GPU worker when one is available.
    // @spec NC-GYM-QUGB-024
    pub fn spectrum(&self) -> Spectrum {
        self.pooled_spectrum(model::symmetric_eigenvalues)
    }

    /// `spectrum` with every block reduced on the CPU.
    // @spec NC-GYM-QUGB-024
    pub fn spectrum_cpu(&self) -> Spectrum {
        self.pooled_spectrum(model::symmetric_eigenvalues_cpu)
    }

    /// The block decomposition of the bulk `H_eff` (design §9): the blocks are transformed in
    /// place along the copy index into `T_k = Σ_d B_d e^{i·2πkd/M}`; each real block
    /// `K_k` (`K_0`, `K_{M/2}` of order `B`, the others of order `2B`) is assembled on its own,
    /// reduced with `reduce` and dropped, and the eigenvalues are pooled in `k` order. The pool
    /// is the spectrum of the tube, whatever supercell it was cut into.
    // @spec NC-GYM-QUGB-024, NC-GYM-QUGB-025
    fn pooled_spectrum(&self, reduce: fn(Vec<Complex64>, usize) -> Vec<Complex64>) -> Spectrum {
        let (b, m) = (self.block_order(), self.copies);
        let mut blocks = self.entry_major_blocks();
        fourier_over_copies(&mut blocks, m);
        let half = m / 2;
        let mut per_k: Vec<Vec<Complex64>> = vec![Vec::new(); half + 1];
        if 2 * b < PARALLEL_BELOW_ORDER {
            let per_thread = per_k.len().div_ceil(thread_count());
            std::thread::scope(|scope| {
                for (c, chunk) in per_k.chunks_mut(per_thread).enumerate() {
                    let blocks = &blocks;
                    scope.spawn(move || {
                        for (t, slot) in chunk.iter_mut().enumerate() {
                            let (k_block, order) = assemble_block(blocks, b, m, c * per_thread + t);
                            *slot = reduce(k_block, order);
                        }
                    });
                }
            });
        } else {
            for (k, slot) in per_k.iter_mut().enumerate() {
                let (k_block, order) = assemble_block(&blocks, b, m, k);
                *slot = reduce(k_block, order);
            }
        }
        let pool: Vec<Complex64> = per_k.into_iter().flatten().collect();
        Spectrum { energies_cm: pool.iter().map(|z| z.re).collect(), gammas_cm: pool.iter().map(|z| -2.0 * z.im).collect() }
    }
}

/// Block orders below this are reduced concurrently over `k`; larger ones one after another,
/// since their reductions are internally parallel or run on the GPU worker.
const PARALLEL_BELOW_ORDER: usize = 2_000;

fn thread_count() -> usize {
    std::thread::available_parallelism().map_or(16, |n| n.get())
}

/// `(Δ, G)` of `coupling_periodic` for a precomputed `gamma` and `k0`. Negating `dx` negates
/// `k` and `m` exactly and the kernel is even, so the result is bitwise independent of the
/// order of the arguments.
fn kernel_periodic(gamma: f64, k0: f64, a: &Site, b: &Site, l_nm: f64) -> (f64, f64) {
    let dx = a.pos_nm[0] - b.pos_nm[0];
    let (dy, dz) = (a.pos_nm[1] - b.pos_nm[1], a.pos_nm[2] - b.pos_nm[2]);
    let m = dx + (-dx / l_nm).round() * l_nm;
    let (d1, g1) = model::pair_coupling(gamma, k0, a.dipole, b.dipole, [m, dy, dz]);
    if (m.abs() - 0.5 * l_nm).abs() <= TIE_TOL_NM {
        let (d2, g2) = model::pair_coupling(gamma, k0, a.dipole, b.dipole, [m - l_nm * m.signum(), dy, dz]);
        (0.5 * (d1 + d2), 0.5 * (g1 + g2))
    } else {
        (d1, g1)
    }
}

/// `(Δ_nm, G_nm)` in cm⁻¹ of a pair of distinct sites under the axial period `l_nm`: the
/// kernels of design §5 at the pair's minimum image, averaged over the two images where the
/// axial separation is within `TIE_TOL_NM` of `l_nm / 2` modulo `l_nm`.
// @spec NC-GYM-QUGB-023
pub fn coupling_periodic(a: &Site, b: &Site, l_nm: f64) -> (f64, f64) {
    kernel_periodic(model::gamma_cm(), model::k0_per_nm(), a, b, l_nm)
}

/// The order-`B` (`k = 0`, and `k = M/2` for even `M`) or order-`2B` block `K_k` of the
/// transformed blocks `T_k` (entry-major, `T_k[i][j] = t[(i·B + j)·M + k]`), row-major, with
/// its order: `K_k = [[C_k, S_k], [−S_k, C_k]]`, `C_k = (T_k + T_{M−k})/2`,
/// `S_k = (T_k − T_{M−k})/(2i)`.
// @spec NC-GYM-QUGB-024
fn assemble_block(t: &[Complex64], b: usize, m: usize, k: usize) -> (Vec<Complex64>, usize) {
    if k == 0 || 2 * k == m {
        return ((0..b * b).map(|e| t[e * m + k]).collect(), b);
    }
    let order = 2 * b;
    let mut out = vec![Complex64::new(0.0, 0.0); order * order];
    for i in 0..b {
        for j in 0..b {
            let (x, y) = (t[(i * b + j) * m + k], t[(i * b + j) * m + (m - k)]);
            let c = (x + y) * 0.5;
            let diff = x - y;
            let s = Complex64::new(0.5 * diff.im, -0.5 * diff.re);
            out[i * order + j] = c;
            out[i * order + b + j] = s;
            out[(b + i) * order + j] = -s;
            out[(b + i) * order + b + j] = c;
        }
    }
    (out, order)
}

/// Replaces every run `flat[e·m .. (e+1)·m]` (one entry over the `m` copies) by its transform
/// `T_k = Σ_d B_d e^{i·2πkd/M}`, in place.
// @spec NC-GYM-QUGB-024
fn fourier_over_copies(flat: &mut [Complex64], m: usize) {
    if m < 2 || flat.is_empty() {
        return;
    }
    let entries = flat.len() / m;
    let twiddle: Vec<Complex64> = (0..m).map(|j| Complex64::from_polar(1.0, 2.0 * std::f64::consts::PI * j as f64 / m as f64)).collect();
    let factors = prime_factors(m);
    let per_thread = entries.div_ceil(thread_count());
    std::thread::scope(|scope| {
        let (twiddle, factors) = (&twiddle, &factors);
        for chunk in flat.chunks_mut(per_thread * m) {
            scope.spawn(move || {
                let mut out = vec![Complex64::new(0.0, 0.0); m];
                let mut tmp = vec![Complex64::new(0.0, 0.0); factors.iter().copied().max().unwrap_or(1)];
                for entry in chunk.chunks_exact_mut(m) {
                    fft(entry, 0, 1, &mut out, factors, twiddle, &mut tmp);
                    entry.copy_from_slice(&out);
                }
            });
        }
    });
}

/// Prime factors of `n` with multiplicity, ascending.
fn prime_factors(mut n: usize) -> Vec<usize> {
    let mut factors = Vec::new();
    let mut p = 2;
    while p * p <= n {
        while n.is_multiple_of(p) {
            factors.push(p);
            n /= p;
        }
        p += 1;
    }
    if n > 1 {
        factors.push(n);
    }
    factors
}

/// Mixed-radix Cooley–Tukey transform `out[K] = Σ_j x[j] e^{+i·2πjK/n}` of the `n` elements
/// `x[offset + j·stride]`, where `n` is the product of `factors` and divides the length of the
/// table `tw[j] = e^{i·2πj/M}`. A prime factor is combined by its direct `O(p²)` sum.
// @spec NC-GYM-QUGB-024
fn fft(x: &[Complex64], offset: usize, stride: usize, out: &mut [Complex64], factors: &[usize], tw: &[Complex64], tmp: &mut [Complex64]) {
    let n = out.len();
    let Some((&p, rest)) = factors.split_first() else {
        out[0] = x[offset];
        return;
    };
    let q = n / p;
    for r in 0..p {
        fft(x, offset + r * stride, stride * p, &mut out[r * q..(r + 1) * q], rest, tw, tmp);
    }
    let (step_n, step_p) = (tw.len() / n, tw.len() / p);
    for k in 0..q {
        for r in 0..p {
            tmp[r] = out[r * q + k] * tw[r * k * step_n];
        }
        for s in 0..p {
            let mut acc = tmp[0];
            for (r, t) in tmp.iter().enumerate().take(p).skip(1) {
                acc += *t * tw[(r * s % p) * step_p];
            }
            out[s * q + k] = acc;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // @spec NC-GYM-QUGB-024
    #[test]
    fn prime_factors_are_ascending_with_multiplicity() {
        assert_eq!(prime_factors(1), Vec::<usize>::new());
        assert_eq!(prime_factors(2), vec![2]);
        assert_eq!(prime_factors(12), vec![2, 2, 3]);
        assert_eq!(prime_factors(97), vec![97]);
        assert_eq!(prime_factors(360), vec![2, 2, 2, 3, 3, 5]);
        assert_eq!(prime_factors(10_000), vec![2, 2, 2, 2, 5, 5, 5, 5]);
        for n in 2..=300 {
            let f = prime_factors(n);
            assert_eq!(f.iter().product::<usize>(), n);
            assert!(f.windows(2).all(|w| w[0] <= w[1]), "{f:?}");
            assert!(f.iter().all(|&p| p >= 2 && (2..p).all(|d| p % d != 0)), "{f:?}");
        }
    }

    /// `fourier_over_copies` equals the direct sum `T_k = Σ_d B_d e^{+i·2πkd/M}` entry by entry,
    /// for every `M <= 32` and for larger `M` with repeated, mixed and prime factors.
    // @spec NC-GYM-QUGB-024
    #[test]
    fn the_transform_over_copies_matches_the_direct_sum() {
        let entries = 3;
        for m in (1..=32).chain([60, 97, 128, 210, 1_000]) {
            let mut state = 0x9e37_79b9_7f4a_7c15u64 ^ m as u64;
            let mut draw = || {
                state = nc_datagen::splitmix64_once(state);
                (state >> 11) as f64 / (1u64 << 53) as f64 * 2.0 - 1.0
            };
            let mut x: Vec<Complex64> = (0..entries * m).map(|_| Complex64::new(draw(), draw())).collect();
            let want: Vec<Complex64> = (0..entries)
                .flat_map(|e| {
                    let x = &x;
                    (0..m).map(move |k| (0..m).map(|d| x[e * m + d] * Complex64::from_polar(1.0, 2.0 * std::f64::consts::PI * (k * d % m) as f64 / m as f64)).sum::<Complex64>())
                })
                .collect();
            fourier_over_copies(&mut x, m);
            let bound = 1e-13 * m as f64;
            for (i, (g, w)) in x.iter().zip(&want).enumerate() {
                assert!((g - w).norm() <= bound, "M = {m}, element {i}: {g} vs {w}");
            }
        }
    }
}
