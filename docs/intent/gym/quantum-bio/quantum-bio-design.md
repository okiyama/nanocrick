---
parent: gym
prefix: NC-GYM-QUGB
---

# quantum-bio — Tryptophan Network Parity Harness (`NC-GYM-QUGB`)

## 1. Context and Design Philosophy

`gym/quantum-bio/` reproduces published excitonic models of the tryptophan (Trp) network in microtubules before attempting anything larger. Two preprints define the reference results:

- **[G1]** L. Gassab, O. Pusuluk, T. J. A. Craddock, *Quantum Information Flow in Microtubule Tryptophan Networks*, arXiv:2602.02868 (2026); Entropy 28(2), 204. It covers Lindblad dynamics of single-dimer, spiral and filament networks: coherence, entanglement and non-Markovianity.
- **[G2]** L. Gassab, T. J. A. Craddock, *Engineering quantum optical responses of microtubules through tryptophan-network simulations and ultraviolet spectroscopy*, arXiv:2604.18604 (2026). It covers the thermal quantum yield of assemblies of 1 to 100 spirals under MD structural variability and static disorder, plus network perturbations.

The guiding rule is **parity before scale**: no result at a new scale counts until the harness reproduces the published curves and scalars at the published scales, within the tolerances of §6. Scale beyond the published assemblies is reached through the bulk tube of §5, a periodic closure of the same model, anchored to the open assemblies by the cross-checks of §6.2.

**Floating-point boundary.** This harness is the one place in the repository where IEEE-754 arithmetic is allowed (HLD Non-Goals, floating-point exemption). The exemption covers only the solver: Hamiltonians, eigendecompositions, density matrices and observables, all in ephemeral RAM or GPU buffers. Engine state, records and savepoint files stay integer-only. The per-dimer configuration (§8) is the only part of the harness that enters engine state, and it is integer.

## 2. Scale hierarchy

| Level | Composition | Trp sites `N` | Source |
|---|---|---|---|
| Dimer | αβ-tubulin, PDB 1JFF | 8 | [G1] Fig. 1; [G2] Methods |
| Spiral | 13 dimers (one circumferential turn) | 104 | [G1] §III.7.1, App. A.1 |
| Filament subsystem | 100 tubulins along one protofilament | 800 | [G1] §III.7.1 |
| Largest published assembly | 100 spirals = 1,300 dimers | 10,400 | [G1] App. A.2; [G2] Results |
| Largest open assembly | 200 spirals = 2,600 dimers, the cross-check anchor | 20,800 | §6.2 |
| Bulk tube | `M` supercells of `p` spirals, closed along the axis | `104·p·M` | §5, §9 |

An open assembly of `s` spirals (`1 <= s <= 200`) has `13·s` dimers and `N(s) = 104·s` sites. The checkpoint set is the spiral counts plotted in [G2] Figs. 1, 3 and 5, `S = {1, 2, 5, 10, 20, 40, 60, 80, 100}`, which gives `N ∈ {104, 208, 520, 1040, 2080, 4160, 6240, 8320, 10400}`; the single dimer (`N = 8`) is checked separately. `s = 200` is the cross-check anchor of §6.2, and a bulk tube of `M` supercells of `p` spirals (§5) has `s = M·p` and `104·s` sites.

## 3. Site model

- **Sites.** The 8 Trp residues of PDB 1JFF, numbered Trp1–Trp8 in chain order:

| Trp | 1 | 2 | 3 | 4 | 5 | 6 | 7 | 8 |
|---|---|---|---|---|---|---|---|---|
| Chain / residue | α (A) 21 | α 346 | α 388 | α 407 | β (B) 21 | β 103 | β 346 | β 407 |

  Trp3 is α388, matching [G2] Fig. 4.
- **Site position.** The midpoint of atoms CD2 and CE2 of the residue ([G2] Methods), in the structure frame: 1JFF for the ordered reference, or each MD frame.
- **Transition dipole.** The ¹Lₐ transition, |μ| = 6 D. The unit vector is rotated 46.2° from the axis running from the midpoint `M` of CD2–CE2 to CD1, toward NE1 ([G2] Methods; Callis 1997), following the construction code [G1] and [G2] cite (Patwa et al. 2024). Concretely:
  - `u = (CD1 − M) / |CD1 − M|`;
  - `n = u × (NE1 − M)`, normalized;
  - the dipole direction is `u` rotated by +46.2° (right-handed) about `n`, which turns `u` toward NE1 within the plane through CD1, `M` and NE1.
- **Transition energy.** λ₀ = 280 nm, so ν̃₀ = 1/λ₀ ≈ 3.571 × 10⁴ cm⁻¹ ([G1] Eq. 2).

## 4. Assembly construction ([G1] App. A.1, [G2] Methods)

**Source frame.** Each dimer starts from its source structure's own coordinates: 1JFF in its PDB frame, or an MD frame superposed onto 1JFF (§9). In that frame the protofilament direction is the `x` axis, and the α-chain centroid → β-chain centroid axis points along `−x` (within 2° for 1JFF). Coordinates are read in Å (PDB and cpptraj convention) and converted to nm (1 nm = 10 Å); all placement constants are in nm. Chain centroids, used by the added-tryptophan proxy (§5a) and to report each dimer's placed position, are unweighted centroids of the chain's protein heavy atoms: `ATOM` records of chain A (α) or B (β), excluding hydrogens, with altloc blank or `A`. HETATM groups (nucleotides, ions, taxol) and water are excluded. The dimer centroid is the midpoint of the α and β chain centroids.

**Placement.** Each dimer is transformed in this order. Every rotation is right-handed and about an axis parallel to `x`:

1. Rotate +55.38° about the `x` axis through the origin of the source frame.
2. Rotate −11.7° about the line parallel to `x` through the CD2 atom of β-tubulin Trp346 (Trp7), as placed by step 1.
3. Translate by `(0, +11.2, +0.3)` nm, placing the dimer at the microtubule radius (dimer centroids lie 11.08 nm from the axis for 1JFF).
4. For the `m`-th dimer of a spiral (`1 <= m <= 13`), rotate by `−27.69°·(m−1)` about the global `x` axis through the origin and shift by `0.9 nm·(m−1)` along `+x`. A negative rotation combined with a positive advance along `+x` makes the turn a left-handed helix ([G1], [G2]). The 13 dimers close one turn of about 22.4 nm diameter.
5. For spiral `j` (`0 <= j < s`), shift by `8.0 nm·j` along `+x`.

This is the construction of the code [G1] and [G2] cite (Patwa et al. 2024, `create_spiral.py` and `create_table.py`). Applied to 1JFF it reproduces that code's published 10-spiral site table to within the table's rounding (0.001 Å in position, 0.0015 in dipole components).

## 5. Models

Units: energies and rates in cm⁻¹ with ħ = 1, so a rate `x` cm⁻¹ is `2πc·x` s⁻¹ (`2πc = 1.8837 × 10¹¹ cm s⁻¹`, so 1 cm⁻¹ = 0.18837 ps⁻¹), and time in ps.

**Single-site radiative rate.** `γ = ω₀³ |μ|² / (3π ε₀ ħ c³)` with `|μ| = 6 D` (1 D = 3.33564 × 10⁻³⁰ C·m) and `ω₀ = 2πc/λ₀`, `λ₀ = 280 nm`. This gives `γ = 5.143 × 10⁸ s⁻¹ = 2.730 × 10⁻³ cm⁻¹` (lifetime 1.944 ns).

**Effective non-Hermitian Hamiltonian** ([G1] Eq. 1; [G2] Supplement), in the single-excitation manifold of `N` sites:

`H_eff = H₀ + Δ − (i/2) G`, with `H₀ = Σ_n (ω₀ + ε_n) |n⟩⟨n|`, `Δ = Σ_{n≠m} Δ_nm |n⟩⟨m|`, `G = Σ_n γ |n⟩⟨n| + Σ_{n≠m} G_nm |n⟩⟨m|`.

For `n ≠ m`, let `r_nm = |r_n − r_m|`, `r̂_nm = (r_n − r_m)/r_nm`, `μ̂_n` the unit dipole of site `n`, and `α = k₀ r_nm` with `k₀ = 2π/λ₀`. Then:

- `Δ_nm = (3γ/4) [ (−cos α/α + sin α/α² + cos α/α³)(μ̂_n·μ̂_m) − (−cos α/α + 3 sin α/α² + 3 cos α/α³)(μ̂_n·r̂_nm)(μ̂_m·r̂_nm) ]`
- `G_nm = (3γ/2) [ (sin α/α + cos α/α² − sin α/α³)(μ̂_n·μ̂_m) − (sin α/α + 3 cos α/α² − 3 sin α/α³)(μ̂_n·r̂_nm)(μ̂_m·r̂_nm) ]`

Diagonalizing `H_eff` gives eigenvalues `λ_j = E_j − (i/2) Γ_j`, so `Γ_j = −2 Im λ_j`, and right eigenvectors `|ψ_j⟩`, each normalized to `⟨ψ_j|ψ_j⟩ = 1`. The superradiant eigenstate is the `|ψ_j⟩` with the largest `Γ_j` and the most subradiant one has the smallest; the enhancement factor `η_SR = max_j Γ_j / γ` is reported with results but is not a parity target.

**Thermal quantum yield** ([G2] Supplement): `⟨Γ⟩_th = (1/Z) Σ_j Γ_j e^{−β E_j}` with `Z = Σ_j e^{−β E_j}`, `β = 1/(k_B T)` and `k_B = 0.6950348 cm⁻¹ K⁻¹`, summed over all `N` eigenstates at `T = 298 K` (`k_B T = 207.1 cm⁻¹`; the MD frames themselves were equilibrated at 310 K). Energies are taken relative to `ω₀`, which leaves the ratio unchanged. Then `QY = ⟨Γ⟩_th / (⟨Γ⟩_th + Γ_nr)` with `Γ_nr = γ (1 − QY_Trp)/QY_Trp`, where `QY_Trp = 0.124` is the measured quantum yield of free tryptophan in BRB80 (Patwa et al. 2024). `Γ_nr` is the same for every site, assembly and perturbation.

**Bulk tube (periodic closure).** A bulk tube is given by a supercell of `p` consecutive spirals (`1 <= p <= 100`, the bound of §5a's realization streams), placed by §4, and a count `M >= 2` of copies of it along `+x`, each shifted by `8.0 nm·p` from the last (a pure translation: §4 step 5 adds no rotation between spirals), with the protofilament axis then closed on itself with period `L = 8.0 nm·s`, `s = M·p`. The harness rejects `M < 2`, `p` outside `1 … 100`, and a tube whose stored blocks (`16·B²·M` bytes, §9) would exceed 8 GiB, before building any geometry. Pairs interact through their minimum image: for `n ≠ m` the separation entering `Δ_nm` and `G_nm` is `r_n − r_m + k·L·x̂` for the integer `k` that minimizes its length. When the axial separation `x_n − x_m` is within `10⁻⁹ nm` of `L/2` modulo `L`, so that the two shortest images have equal length (for the ordered geometry, sites of equal label and dimer position in spirals `s/2` apart when `s` is even; in a configured supercell, a site and its copy `M/2` supercells apart when `M` is even; otherwise only by coincidence of coordinates), `Δ_nm` and `G_nm` are the averages of the two images' values. A site does not couple to its own images, so the diagonal stays `ε_n − (i/2)γ` relative to `ω₀`. The `M` copies carry the supercell's slots unchanged (§8), so offsets, frames and perturbations repeat with period `8.0 nm·p`; `p` is the convergence parameter of a disordered or MD-frame bulk tube, and every such result is reported with its `p`. Nothing else changes: `γ`, `Γ_nr`, the thermal average over all `104·s` eigenvalues and `η_SR` are as above. The bulk tube has no ends. A pair whose open separation along `x` is below `L/2` keeps its open coupling; the closure rewires only pairs farther apart, which for `s <= 2` reaches inside a spiral (a spiral spans about 11 nm along `x`), so tubes that small serve the algebraic checks of §6.2 and no physics. §6.2 checks that the open and bulk tubes converge together as `s` grows.

**Lindblad dynamics** ([G1] §II and App. B), on the single-excitation manifold plus the ground state `|0⟩`:

`dρ/dt = −i[H, ρ] + Σ_j ( L_j ρ L_j† − ½{L_j† L_j, ρ} )`

- `H = H₀ + Δ`.
- `G = V Λ V†` with `Λ = diag(γ_1 … γ_N)`, and `L_j = √γ_j Σ_n v_n^(j) |0⟩⟨n|`. Eigenvalues below 0, which come only from rounding, are clamped to 0.
- The equation preserves `Tr ρ`; emission moves population into `|0⟩`.
- No dephasing or non-radiative channel is included.

**Observables** ([G1] App. C):

- `C_l1(ρ) = Σ_{i≠j} |ρ_ij|` in the site basis.
- **Pairwise quantities** for a site pair `(a, b)` use the two-site reduced state in the basis `{|00⟩, |10⟩, |01⟩}`: the populations are `ρ_aa` and `ρ_bb`, the coherence is `ρ_ab`, and `|00⟩` holds `1 − ρ_aa − ρ_bb`.
  - The pairwise `C_l1` is `2|ρ_ab|`.
  - `E_N = log₂(2𝒩 + 1)`, where `𝒩` is the sum of the absolute values of the negative eigenvalues of the partial transpose of that two-qubit state.
  - [G1] does not write this embedding out; it is the standard construction for a single-excitation manifold.
- **Correlated coherence:** `C_corr = C_l1(ρ_AB) − C_l1(ρ_A) − C_l1(ρ_B)`.
- **Eigenstate probability:** `P_j = ⟨φ_j|ρ|φ_j⟩` over the site block, where `φ_j` is the right eigenvector of `H_eff` for `λ_j`, normalized to `⟨φ_j|φ_j⟩ = 1`. A published curve is matched to the eigenstate whose `Γ_j/γ` equals its legend value within 0.005.
- **Trace-distance backflow** ([G1] §III.6) on one spiral of 13 dimers `T_1 … T_13`:
  - For each `k = 2…13`, the subsystem `X_k = T_1 ∪ T_k` is studied by tracing out the other 11 dimers.
  - With `|10⟩ = (1/√8) Σ_{s∈T_1} |s⟩` and `|01⟩ = (1/√8) Σ_{r∈T_k} |r⟩`, two initial pairs are propagated: the population-contrast pair `|10⟩` vs `|01⟩`, and the phase-contrast pair `(|10⟩ ± |01⟩)/√2`.
  - The reduced state of `X_k` is 17-dimensional: the 16×16 block of `ρ` on the sites of `X_k`, plus one vacuum element `1 − Tr ρ_{X_k X_k}`, which collects the ground state and any population outside `X_k`. The coherences between the vacuum element and `X_k` are zero, because the initial pairs and the dissipator create no coherence with the ground state.
  - `D_k(t) = ½ ‖ρ⁽¹⁾_{X_k}(t) − ρ⁽²⁾_{X_k}(t)‖₁` and `𝒩(k) = ∫_{dD_k/dt > 0} (dD_k/dt) dt`, both reported for both pairs.
  - `D_k` is sampled at `t_i = i` ps for `i = 0…5000`, while the master equation is integrated with an adaptive solver at relative tolerance `10⁻⁸` and absolute tolerance `10⁻¹⁰`; sampling does not set the integration step.
  - `dD_k/dt` at interior points is `(D_{i+1} − D_{i−1})/2`, and 2-point one-sided differences `D_1 − D_0` and `D_5000 − D_4999` are used at the endpoints. `𝒩(k) = Σ_{i=0}^{5000} max(0, dD_k/dt(t_i))·(1 ps)`.

**Initial preparations** ([G1] §III), for the 8-site dimer, with their published plotting windows:

| Preparation | State | Window |
|---|---|---|
| Superradiant | `|ψ_j⟩` with the largest `Γ_j` | 0–5 ns |
| Subradiant | `|ψ_j⟩` with the smallest `Γ_j` | 0–80 ns |
| Fully coherent | `(1/√8) Σ_j |j⟩` | 0–15 ns |
| Fully mixed | `(1/8) Σ_j |j⟩⟨j|` | 0–15 ns |
| Site-localized, one per site Trp1…Trp8 | `|j⟩` | 0–15 ns |

That is 4 named preparations plus 8 site-localized runs, 12 runs in all. [G1] publishes pairwise `C_l1` and `E_N` panels for the 4 named preparations and eigenstate-probability panels for the 8 site-localized runs (its Fig. 6, whose caption calls them site populations; the plotted quantity, per its axis and legend, is the probability in each `H_eff` eigenstate).

## 5a. Ensembles and perturbations

- **Realizations.** Every ensemble target is the mean over `R = 20` realizations, `r = 0 … 19`, as in [G2] Figs. 1, 3 and 5.
- **Static disorder.** It applies only to the [G2] Fig. 3 target. The Fig. 1, Fig. 2 and Fig. 5 targets run at `W = 0` (MD structural variability only), and the [G1] Lindblad targets run on the ordered 1JFF geometry at `W = 0`.
- **`splitmix64_once(x)`** is one SplitMix64 step starting from state `x`, as defined in `conformance-design.md` §4.1: add `0x9E3779B97F4A7C15`, then apply the two mixes.
- **Master seed.** The realization streams below index dimers up to `1300`, the dimer count at 100 spirals, so configured assemblies and bulk supercells have at most 100 spirals; larger open assemblies are ordered. Each parity target has one fixed 64-bit master seed `M`, recorded in `gym/quantum-bio/reference/seeds.toml` as a quoted u64 hex string under the target's spec ID (for example `"NC-GYM-QUGB-009" = "0x…"`). Each `W` of NC-GYM-QUGB-010 and of NC-GYM-QUGB-031 has its own key (`"NC-GYM-QUGB-010/W=200"`, `"NC-GYM-QUGB-031/W=200"`), and NC-GYM-QUGB-018 uses one `M` for both modified fractions. Base and perturbed runs of a perturbation target use that target's `M`, which is what makes them paired. Dimers are indexed in spiral-major order `d = 13·j + (m − 1)` for spiral `j` and dimer-in-spiral `m`. For realization `r` and dimer `d`:
  - `frame_index = splitmix64_once(M + 0x9E3779B97F4A7C15·(3·(r·1300 + d) + 1)) mod 3100`;
  - `disorder_seed = splitmix64_once(M + 0x9E3779B97F4A7C15·(3·(r·1300 + d) + 2))`. All arithmetic wraps modulo 2⁶⁴.
- **Trp3 removal** ([G2] Methods): site 3 (α388) is deleted from every dimer before assembly, so each dimer has 7 sites.
- **Added tryptophan** ([G2] Methods, following Yousefzadeh et al. 2020): one tryptophan-like dipole near a candidate pocket in α-tubulin, so a modified dimer has 9 sites.
  - A fraction `f` of dimers is modified (25 %, 50 %, 75 % or all), exactly `K = ⌊f·13·s + 1/2⌋` dimers per assembly. For realization `r`, each dimer `d < 13·s` gets the key `splitmix64_once(M + 0x9E3779B97F4A7C15·(3·(r·1300 + d) + 3))`; the `K` dimers with the smallest keys (ties broken by smaller `d`) are modified, and their `dimer_flags` bit 0 is set.
  - [G2] took the modified dimers' geometry from a second MD run with L-tryptophan present. That trajectory and the pocket location (Yousefzadeh et al. 2020) are not openly available, so the harness uses a **deterministic geometric proxy**.
  - The added site is placed at `(−1.504, −2.106, +0.744)` nm from the α-tubulin chain centroid, with its 6 D dipole along `(−1.000, 0.011, 0.027)` (normalized). Both are expressed in the source frame of §4 (the 1JFF frame) and move with the dimer through the placement steps.
  - This is the point `(+1.5, −2.0, +1.0)` nm from the α centroid, with the dipole along `+x`, in a dimer frame whose α→β axis is turned onto `+x` by the shortest-arc rotation of 1JFF, rewritten as fixed source-frame constants so that the proxy does not depend on that rotation.
  - The proxy uses the same baseline MD frame as the rest of the dimer.
  - The proxy is a modelling assumption, not the published pocket. Agreement with [G2]'s ΔQY values tests that assumption, not the published geometry.
- **Site index for disorder.** Site `n` is the Trp label minus one (`Trp1 = 0 … Trp8 = 7`), and stays the same when Trp3 (`n = 2`) is removed. The added proxy tryptophan is `n = 8`.
- **ΔQY.** For each spiral count `s` and realization `r`, `ΔQY_{s,r} = 100·(QY^pert_{s,r} / QY^base_{s,r} − 1)` %, where the perturbed and base runs share every frame index and disorder seed. The target value is the mean over `r`, then the mean over the plotted `s`.

## 6. Parity targets and tolerances

| Target | Published value | Source | Tolerance |
|---|---|---|---|
| Ordered 1JFF dimer spectrum `Γ_j/γ`, `W = 0` | 2.039, 1.399, 1.204, 1.134, 0.944, 0.728, 0.442, 0.109 | [G1] eigenstate-preparation figure legends | ±0.005 per ratio; sum 8 |
| Ordered 1JFF reference QY, `s = 10`, `W = 0` | 0.1425 | [G2] Fig. 2 (left); Patwa et al. 2024 | ±0.002 absolute |
| Ordered 1JFF reference QY, `s = 100`, `W = 0` | 0.1434 | [G2] Fig. 1, ordered curve | ±0.002 absolute |
| Random 10-spiral MD ensemble QY, `W = 0` — deferred (NC-GYM-QUGB-008) | 0.1417 | [G2] Fig. 2 | ±0.002 absolute |
| MD-ensemble mean QY vs `s ∈ S` (rises toward ≈ 0.142), `W = 0` — deferred (NC-GYM-QUGB-009) | digitized curve | [G2] Fig. 1 | ±0.002 absolute at every `s` |
| QY vs `s ∈ S` for each `W ∈ {0, 100, 200, 500, 1000} cm⁻¹` — deferred (NC-GYM-QUGB-010) | digitized curves | [G2] Fig. 3 | ±0.002 absolute per digitized point |
| Pairwise `C_l1(t)`, `E_N(t)` for the 4 named preparations, and eigenstate probabilities `P_j(t)` for the 8 site-localized runs, ordered 1JFF dimer, `W = 0` | digitized curves; fully coherent: 500 ps window means of pair (3, 8) and its `t = 0` value | [G1] preparation figures (0–5, 0–80 and 0–15 ns windows) and Fig. 6 | per digitized point: within ±5 % relative **or** ±0.005 absolute |
| Trace-distance backflow, ordered 1JFF one-spiral network (104 sites), `W = 0` — deferred (NC-GYM-QUGB-007, -020) | `D_k(t)` for `X_2`, `X_9`, `X_13`; `𝒩(k)` for `k = 2…13`, both initial pairs | [G1] §III.6, backflow figure (top panels and summary) | `D_k(t)` per digitized point as for `C_l1`; `𝒩(k)` within ±10 % relative is deferred (NC-GYM-QUGB-020) — see Decisions & Alternatives |
| Trp3 (α388) removal, mean over the plotted `s`, `W = 0` — deferred (NC-GYM-QUGB-011) | ΔQY = +3.5 % | [G2] Results, Fig. 5 | ±0.5 percentage points |
| Added Trp, 25 % of dimers modified, mean over the plotted `s`, `W = 0` — deferred (NC-GYM-QUGB-018) | ΔQY = −1.6 % | [G2] Results, Fig. 5 | ±1.0 percentage point |
| Added Trp, every dimer modified, mean over the plotted `s`, `W = 0` — deferred (NC-GYM-QUGB-018) | ΔQY = −8.9 % | [G2] Results, Fig. 5 | ±1.0 percentage point |

Two targets run only on demand because they take minutes on the CPU (NC-GYM-QUGB-006, the 0–80 ns Lindblad runs, about three minutes in a release build; NC-GYM-QUGB-019 at `s = 100`, `N = 10,400`, about ten minutes). Their measured results on the committed code: 006 matches every digitized [G1] curve within tolerance, and 019 gives 0.14247 at `s = 10` (target 0.1425) and 0.14338 at `s = 100` (target 0.1434).

Backflow `𝒩(k)` is integrated over 0–5000 ps on a uniform 1 ps grid with centred differences. Digitized curves and published integrals live in `gym/quantum-bio/reference/`, one CSV per figure panel. Each file carries a header that names the source figure, the digitization tool and the axis calibration.

The experimental microtubule results in [G2] measure a different quantity from the simulated ΔQY: −7.27 % and −11.20 % at 280 nm, and −8.21 % and −16.45 % at 295 nm, for added L-Trp at 0.25 and 1.0. They are reported alongside the simulation results but are not parity targets.

### 6.1 MD-ensemble targets: deferred

Every MD-ensemble target (NC-GYM-QUGB-008…011, -018) is deferred because the locally regenerated ensemble of §9 does not reproduce the single-dimer quantum yield that [G2]'s ensemble starts from. The dimer QY is the quantity the assembly targets inherit: the assembly QY sits 0.005–0.008 below the published curve at every `s`, and the perturbation targets (011, 018) are ratios of two such ensembles, so their sign cannot be trusted until the baseline is right.

Single-dimer QY (`W = 0`, 298 K) along the §9 protocol, with the angle between the α407 and β346 transition dipoles, the brightest pair:

| Structure | Dimer QY | α407–β346 angle |
|---|---|---|
| 1JFF (ordered reference) | 0.1337 | 24.6° |
| 1TVK as deposited; [G2] Table S10 gives 0.1354 for its MD start | 0.1358 | 17.0° |
| Prepared system (PDBFixer, PROPKA, `tleap`), before minimization | 0.1358 | 17.0° |
| After minimization | 0.1351 | 19.0° |
| End of equilibration (1.1 ns, restraints released) | 0.1291 | 34.8° |
| Production, 6.2 ns mean (500-frame blocks 0.1298 → 0.1278) | 0.1288 | 50–66° |

Measured against the fixtures: 008 gives 0.1360 (target 0.1417 ± 0.002); 009 gives 0.1287, 0.1326, 0.1351, 0.1360, 0.1365, 0.1368, 0.1369, 0.1369 for `s = 1 … 80`, 0.005–0.008 under the digitized curve at each `s`; 011 gives a Trp3-removal ΔQY of −1.4 % at `s = 5, 10, 20` against +3.5 %. 010 and 018 have no measurement; they build on the same ensemble.

The offset is not sampling noise. The QY autocorrelation in production integrates to about 230 ps, so 6.2 ns holds about 13 effective samples and the standard error of the mean is about 0.0005. The loss happens during the unrestrained half of equilibration and is local: the α/β hinge rotates only 3.6–4.1°, the χ1/χ2 rotamers of α407 and β346 stay within 10–15° of the crystal, yet each indole tilts about 22° within its own subunit frame, which places the change in the backbone of the interface helix caps (the ends of H10 and H11') rather than in a rotamer flip or a domain motion. Restoring one indole at a time to its crystal geometry in each frame (Cα fit of the prepared dimer onto the frame) shows β346 as the consistent single largest contributor (+0.003 to +0.005 of QY) in every control run, with the remainder spread over the other sites; restoring all eight recovers 0.1358 exactly.

Controls of 400 ps each (the §9 heating and equilibration, then 200 production frames), single-dimer production mean over the 200 frames:

| Preparation | seed 20260425 | seed 1 | seed 2 | mean |
|---|---|---|---|---|
| §9 as committed | 0.1288 | 0.1324 | 0.1319 | 0.1310 |
| plus the 1JFF N-site Mg²⁺ placed in the α-GTP pocket | 0.1382 | 0.1326 | 0.1326 | 0.1345 |
| §9 with a Berendsen thermostat (`τ_T = 1 ps`) in place of Langevin, Monte Carlo barostat kept (`run_md.py --coupling berendsen`) | 0.1324 | 0.1300 | 0.1308 | 0.1311 |
| §9 with Cα positional restraints of 1 kcal/mol/Å² kept through production (`run_md.py --production-restraint 1`) | 0.1333 | 0.1321 | 0.1312 | 0.1322 |

Each 400 ps run holds about two decorrelated samples, and the seed spread of 0.004 is that noise. The one high value came from β407 drifting into a geometry brighter than its crystal one (restoring β407 to the crystal lowers that run to 0.1330), 53 Å from the placed ion, and the two other Mg²⁺ seeds match the Mg²⁺-free runs. 1TVK has no Mg²⁺ in its model and the ion is not what the committed protocol lacks. Mg²⁺ is also 24 Å from β346 and 36 Å from α346 in 1JFF; epothilone A, the histidine protonation choices and the rebuilt residues are all farther from the eight indoles than that. The Berendsen thermostat, the coupling [G2] ran under, gives the same mean as Langevin within the seed spread, so the thermostat is not what the committed protocol lacks either: the indole tilt appears under both, during the same unrestrained equilibration.

Holding the protein Cα atoms at their prepared positions with a 1 kcal/mol/Å² restraint through the unrestrained stage and production gives 0.1322, 0.003 below the published 0.1354 and outside 0.135 ± 0.002 in all three seeds' mean; the single-dimer yield also drifts down within the 200 frames in seed 20260425 (0.1336 to 0.1329) and does not return to the start-structure value. Restraining the backbone does not restore the yield either.

What remains different from [G2] cannot be tested without leaving the repository: the Berendsen barostat and the rest of the `pmemd.cuda` integrator, SWISS-MODEL and H++ for preparation, and the nucleotide library behind "standard Amber libraries". The targets return to `[ ]` when a locally reproducible ensemble gives a single-dimer production mean of 0.135 ± 0.002 over at least 6 ns; until then the committed fixtures remain the ensemble the deferred suite reads, so that the frame check (NC-GYM-QUGB-021) and the assembly code stay exercised.

### 6.2 Scaling cross-checks

The bulk tube is not a published model, so its checks are internal: the solver must agree with a direct construction of the same matrix, must not depend on how the tube is cut into supercells, and must converge to the open tube as the ends matter less. Two eigenvalue multisets are equal within a tolerance when the two lists admit a one-to-one pairing with every paired distance below it; eigenvalues are taken relative to `ω₀` (§5) throughout.

| Check | Expectation | Tolerance |
|---|---|---|
| Block decomposition against the dense bulk `H_eff` built directly by the §5 minimum-image rule; `s <= 20`, `p ∈ {1, 2, 5}` dividing `s`; the ordered geometry, and the ordered geometry with `W = 200 cm⁻¹` disorder on the supercell | identical eigenvalue multisets | 10⁻⁷ of the largest `\|λ_j\|` |
| Supercell folding, ordered geometry: `(M, p) = (s/p, p)` against `(s, 1)` for every divisor `p` of `s <= 20` with `s/p >= 2` | identical eigenvalue multisets | 10⁻⁷ of the largest `\|λ_j\|` |
| Open → bulk convergence, ordered geometry, `W = 0`, `s ∈ {10, 20, 40, 100, 200}`, both QY values through the CPU reduction | `\|QY_bulk(s) − QY_open(s)\|` strictly decreasing in `s`; below 0.002 at `s = 100` and `s = 200`. Measured: 9.2 × 10⁻⁴, 5.0 × 10⁻⁴, 2.5 × 10⁻⁴, 1.0 × 10⁻⁴, 5.1 × 10⁻⁵ (the `s = 200` open reduction takes 83 min on the CPU) | as stated |
| Ordered bulk tube at `s = 10,000` (`p = 1`, `M = 10,000`, `N = 1,040,000`) on the CPU, with no `104·s × 104·s` array | `104·s` pooled eigenvalues with `Σ_j Γ_j = 104·s·γ`; measured: QY 0.14349, `η_SR` 589.8, `Σ_j Γ_j/(Nγ) − 1 = 2 × 10⁻¹⁴`, 66 s | `Σ_j Γ_j` within 10⁻⁶ relative |
| Disorder in the bulk tube, ordered geometry, `W ∈ {100, 200, 500, 1000} cm⁻¹`, `s = 100`, realizations `r = 0…19`: the mean QY of the open assembly against the bulk tubes `(p, M) ∈ {(10, 10), (20, 5), (25, 4), (50, 2)}`, the supercell of realization `r` being the first `p` spirals of the open realization, every matrix reduced by the path its order selects (the GPU worker when one is named) | `\|mean QY_bulk(p = 50) − mean QY_open\|` below 0.002 at every `W`. Measured: 1.1 × 10⁻⁴, 1.1 × 10⁻⁴, 2.3 × 10⁻⁴, 6.5 × 10⁻⁵ at `W = 100, 200, 500, 1000` (7.7 h on the GPU worker) | as stated |

The disordered check compares means over realizations, not single tubes: the supercell of realization `r` carries the disorder seeds of the open realization's first `13·p` dimers (the §5a derivation under the same master seed), so the open tube and its bulk counterparts differ in the closure and in the spirals beyond `p` only, and the spread of the realization means is the yardstick for the agreement. The comparison is statistical, so it runs through whichever reduction each matrix order selects and the GPU worker carries the `N ≥ 2,000` blocks and the open `N = 10,400` matrices.

The open-tube curve measured on the committed code (ordered 1JFF, `W = 0`, GPU reduction above `N = 2,000`):

| `s` | 1 | 2 | 5 | 10 | 20 | 40 | 60 | 80 | 100 | 200 |
|---|---|---|---|---|---|---|---|---|---|---|
| `QY_open` | 0.13455 | 0.13875 | 0.14148 | 0.14247 | 0.14298 | 0.14323 | 0.14332 | 0.14335 | 0.14339 | 0.14344 |
| `η_SR` | 14.1 | 21.3 | 64.5 | 156 | 345 | 500 | 547 | 565 | 574 | 586 |

For `s >= 10` the curve follows `QY_∞ − C/s` with `QY_∞ ≈ 0.1435` and `C ≈ 0.011` to within 0.0001, the signature of an end effect proportional to the fraction of sites near the two ends (the CPU reduction gives 0.14338 at `s = 100`; the two differ by rounding). `η_SR` keeps rising slowly, to 586 at 200 spirals, once the tube is longer than the optical wavelength (`λ₀ = 280 nm`, 35 spirals). The convergence check pins the expectation that the bulk tube, having no ends, approaches the same limit from closer in.

The bulk tube measured on the committed code (ordered 1JFF, `W = 0`, `p = 1`, CPU):

| `s` | 10 | 20 | 40 | 100 | 200 | 500 | 1,000 | 10,000 |
|---|---|---|---|---|---|---|---|---|
| `QY_bulk` | 0.14340 | 0.14348 | 0.14349 | 0.14349 | 0.14349 | 0.14349 | 0.14349 | 0.14349 |
| `η_SR` | 219 | 407 | 606 | 585 | 592 | 590 | 590 | 590 |
| wall | 0.1 s | 0.3 s | 0.5 s | 1.3 s | 2.5 s | 6.6 s | 12 s | 66 s |

The disordered check measured on the committed code (ordered 1JFF geometry, `s = 100`, 20 realizations per `W`, GPU reduction; `sd` is the standard deviation of the 20 realization values):

| `W` (cm⁻¹) | `QY_open` mean (sd) | `QY_bulk` mean (sd), `p = 10` | `p = 20` | `p = 25` | `p = 50` | gap at `p = 50` |
|---|---|---|---|---|---|---|
| 100 | 0.14332 (0.00002) | 0.14344 (0.00005) | 0.14343 (0.00003) | 0.14343 (0.00003) | 0.14343 (0.00002) | 1.1 × 10⁻⁴ |
| 200 | 0.14313 (0.00004) | 0.14329 (0.00012) | 0.14324 (0.00007) | 0.14323 (0.00006) | 0.14324 (0.00004) | 1.1 × 10⁻⁴ |
| 500 | 0.14193 (0.00011) | 0.14205 (0.00022) | 0.14196 (0.00019) | 0.14198 (0.00018) | 0.14216 (0.00066) | 2.3 × 10⁻⁴ |
| 1000 | 0.13917 (0.00019) | 0.13923 (0.00048) | 0.13924 (0.00032) | 0.13920 (0.00026) | 0.13923 (0.00024) | 6.5 × 10⁻⁵ |

Disorder lowers the yield of the open tube and of the bulk tube alike, by 0.0002 at `W = 100` and 0.004 at `W = 1000 cm⁻¹`, and the open → bulk gap stays at the `W = 0` value of 1 × 10⁻⁴ or below: the closure costs nothing the realization scatter can resolve, so the periodic supercell stands in for the long disordered tube as it does for the ordered one. The gap at `p = 50`, `W = 500` is the one value above the others, and it comes from a single realization (`r = 0`, bulk 0.14490 against an open 0.14193) in a two-supercell tube; the other three `p` agree with the open mean to 1.2 × 10⁻⁴ or better.

The bulk yield is 0.14349 from 40 spirals on, the limit the open-tube fit extrapolates to, and the open → bulk gap falls as 9.2 × 10⁻⁴, 5.0 × 10⁻⁴, 2.5 × 10⁻⁴, 1.0 × 10⁻⁴ and 5.1 × 10⁻⁵ at `s = 10, 20, 40, 100, 200`: the open tube's deficit is the end effect alone. `η_SR` of the bulk tube overshoots at 40 spirals and settles near 590, while the open tube's climbs to 574 at 100 spirals.

## 7. Parameters the references do not publish

- **Single-site radiative rate γ.** It is derived from |μ| and ν̃₀ (§5), and the derived value is recorded with the results.
- **Non-radiative rate Γ_nr.** It is fixed by the free-tryptophan quantum yield 0.124 (§5), so none of the parity targets is fitted. The ordered reference QY 0.1425 is a check, not a calibration point.
- **Boltzmann temperature.** Neither paper states it. The harness uses 298 K, the value in the construction and quantum-yield code [G1] and [G2] cite (Patwa et al. 2024).
- **Added-tryptophan pocket.** A geometric proxy (§5a).

## 8. Engine mapping: `TubulinDimerSlot` (profile 4)

Each tubulin dimer is one 64-byte state slot of profile 4, `NC_PROFILE_TUBULIN_DIMER` (`NC-LIB-ABI`; copybook `NCSTATE.cpy` `SS-TUBULIN-DIMER`):

| Bytes | Field | Meaning |
|---|---|---|
| 0..7 | `u64 disorder_seed` | seed of the dimer's static-disorder draws |
| 8..11 | `u32 frame_index` | baseline MD frame `0…3099`, or `0xFFFF_FFFF` for the ordered 1JFF geometry |
| 12..19 | `u8 site_present[8]` | Trp1–Trp8: `1` present, `0` removed |
| 20 | `u8 dimer_flags` | bit 0: an added binding-pocket tryptophan is present, placed by the proxy fixture for the same frame (§5a); bits 1–7 zero |
| 21..63 | reserved | zero |

**Validation.** A slot is valid only when all of these hold:
- `frame_index` is in `0…3099` or equals `0xFFFF_FFFF`;
- every `site_present` byte is `0` or `1`;
- `dimer_flags` bits 1–7 are zero;
- every reserved byte is zero.

The harness rejects an invalid slot before building any geometry.

The site offset is `ε_n = W · (u_n − 1/2)` in cm⁻¹, with `u_n = (splitmix64_once(disorder_seed + 0x9E3779B97F4A7C15·(n + 1)) >> 11) · 2⁻⁵³` for 0-based site index `n`. The integer draw is exact; the floating-point offset is computed inside the solver.

**Role in the engine.** The harness writes each assembly's dimer slots as a nanocrick savepoint (`NC-LIB-STATE` file format, profile 4, `slot_count = 13·s`, `epoch_id = r + 1`, every stream cursor and `barrier_timestamp_ns` = 0; ordered runs at `W = 0` use `disorder_seed = 0`). Every assembly the suite builds gets its own savepoint base path `gym/quantum-bio/out/<spec-id>/<variant>/s<s>/r<r>/sp`, where `<variant>` is `base`, `trp3-removed`, `addtrp-25`, `addtrp-100` or `W<w>` as applicable. Ensemble targets write one per `(s, r, variant)`. Bulk-tube runs, ordered or configured, write the supercell's `13·p` slots at `gym/quantum-bio/out/<spec-id>/<variant>/p<p>-M<M>/r<r>/sp` with `slot_count = 13·p`; an ordered bulk run uses `r = 0`, `epoch_id = 1`, `disorder_seed = 0` and `frame_index = 0xFFFF_FFFF`, an ensemble bulk run `epoch_id = r + 1` as above. `M` is a run parameter carried by the path, like `s`, never by state, and a bulk run is reproducible from its export together with the `p<p>-M<M>` of its path. Ordered and single-structure targets write one per assembly with `r = 0`, `epoch_id = 1` and `slot_count` equal to its dimer count (the supercell's, for a bulk tube): 1 for NC-GYM-QUGB-006, 13 for -007, and 130 and 1,300 for the two -019 assemblies. The `savepoint export` of each base path is the archived artifact. The suite rebuilds the dimer configuration from the export and requires it to equal the slots it built. This makes every run reproducible from its savepoint alone. No operator chain runs over profile-4 slots, and the harness never runs engine restore on these files.

One spiral is 13 slots; the largest open assembly is 2,600 slots (166,400 bytes) and a bulk-tube supercell `13·p` slots. The density matrix, `H_eff`, eigenvectors and observables never enter engine state or a savepoint.

## 9. Implementation

- **Language and numerics.** Rust with `nalgebra` or `ndarray` for dense linear algebra and `num-complex` for complex arithmetic. These dependencies are allowed for `gym/quantum-bio/` only.
- **Scale.** QY needs only the eigenvalues of `H_eff`. For `N ≥ 64` they come from a reduction of the complex-symmetric `H_eff` to tridiagonal form by complex-orthogonal Householder reflectors, followed by implicit QL on the tridiagonal (with the general Schur solver as fallback). The reduction costs `O(N³)` and is bounded by memory bandwidth; QL costs `O(N²)`. The reduction can be offloaded out of band to a GPU worker process. When `QUGB_GPU_SOLVER` names its command, the harness starts it once and sends it each `H_eff` with `N ≥ 2,000` over a pipe. The worker is `gym/quantum-bio/gpu/csym_tridiag.py`, which runs CuPy kernels in double precision in the `nc-md` environment. It returns the tridiagonal and QL runs in Rust as before. Without the variable, or if the worker fails to start or answer, the reduction runs on the CPU, so every target, the `N = 10,400` assemblies included, still runs without a GPU. Floating-point results may differ slightly across platforms and thread counts, so parity is defined by the §6 tolerances, never by bitwise equality.
- **Declined reductions.** A complex-orthogonal reflector is near-isotropic when `|vᵀv| < 10⁻⁶ ‖v‖²`; applying it amplifies rounding by `‖v‖²/|vᵀv|`, and at `N = 20,800` a reflector with a ratio of 5 × 10⁻⁹ turns the spectrum to noise (negative yield, `η_SR` in the tens of thousands) while the trace stays exact, so the reduction declines instead: the CPU reduction at that step, the GPU worker within 256 further steps (it reads the flag once per 256 steps to spare the device sync). The isotropy of the row being eliminated is invariant under every complex-orthogonal similarity that keeps the reduced part tridiagonal, so no choice of reflector repairs it; a different site order does, because it changes which vectors the reduction meets. The natural spiral-by-spiral order is the worst conditioned: at `N = 10,400` it meets 1,874 reflectors with a ratio below 10⁻⁴ and a least ratio of 2.5 × 10⁻⁶, while a Fisher–Yates order at `N = 20,800` meets about 200 and a least ratio of 1.5 × 10⁻⁵ (seed 1) or 4.5 × 10⁻⁶ (seed 2), and both seeds give the same yield to five digits. The harness therefore reduces in the order `site_order(N, 1)` (Fisher–Yates driven by `splitmix64_once` from seed 1) and, when a reduction declines or its implicit QL does not converge, retries in the orders of seeds 2 and 3 and then the natural order, the same sequence every run. After every order declined it uses the general Schur solver up to `N = 4,000`, where the three dense matrices Schur needs and its single-threaded `O(N³)` are affordable, and reports the failure above that rather than running for days; a tube whose every order declines therefore costs four reductions before the report.
- **Host memory of the open solver.** For `N >= 64` the open `H_eff` is formed row by row from the site list and the offsets, never through separate `Δ` and `G` matrices. When the reduction runs on the GPU worker, each row is streamed to the worker as it is formed and the host holds no `N × N` array; the worker holds the one `N × N` complex matrix in place. When the reduction runs on the CPU, the host holds at most one `N × N` complex matrix at a time: the Householder copy, dropped before the Schur fallback rebuilds `H_eff` from the sites (Schur, used only below `N = 4,000`, then adds its own Schur and unitary factors), and built from the sites if the worker fails while a matrix is in flight, a failure the harness treats like any other (CPU from then on). The largest open assembly, `s = 200` (`N = 20,800`), therefore needs 6.9 GB on whichever side reduces it; while the worker reduces it, the Rust process peaks at 7 MB resident (measured on the reference RTX 3080 machine, as are the other figures of this section). The `s <= 200` bound of §2 is where one double-precision copy of `H_eff` stops fitting both the 12 GB of the reference RTX 3080 and the host memory of its WSL2 session.
- **Bulk tube solver.** Index the sites of a bulk tube by supercell `a = 0 … M−1` and site `i` within the supercell (`B = 104·p` sites). Translation by `8.0 nm·p` maps supercell `a` to `a + 1 (mod M)`, so `H_eff` is block-circulant: `H_{(a,i),(b,j)} = (B_{(b−a) mod M})_{ij}` with `B × B` blocks `B_d` built by the §5 minimum-image rule, and complex symmetry gives `B_{M−d} = B_dᵀ`. The real orthogonal transform over the supercell index whose vectors are `cos(q_k a)` and `sin(q_k a)`, `q_k = 2πk/M`, block-diagonalizes `H_eff` into complex-symmetric blocks: `K_0 = Σ_d B_d` (`B × B`); `K_{M/2} = Σ_d (−1)^d B_d` when `M` is even (`B × B`); and for `0 < k < M/2` the `2B × 2B` block `K_k = [[C_k, S_k], [−S_k, C_k]]`, where `C_k = Σ_d B_d cos(q_k d)` is symmetric and `S_k = Σ_d B_d sin(q_k d)` antisymmetric, because `B_{M−d} = B_dᵀ` and `q_k·M = 2πk` give `cos(q_k(M−d)) = cos(q_k d)` and `sin(q_k(M−d)) = −sin(q_k d)`. For `M = 2` only `K_0` and `K_1 = K_{M/2}` exist. The block orders add up to `M·B`. Each `2B` block carries the eigenvalues of both `Σ_d B_d e^{±i q_k d}`, which are transposes of each other, so its spectrum is exactly doubly degenerate and every eigenvalue it returns appears twice in the pool. The pooled spectrum is the concatenation of the blocks' eigenvalue lists, and the thermal average and `η_SR` are the §5 formulas over that list. Each block is reduced with the reduction an open `H_eff` of its order gets: Schur below 64, complex-orthogonal Householder plus QL above, the GPU worker from order 2,000 (the block is copied first, so that the Schur fallback has it); a tube whose `B` blocks stay below 2,000 while its `2B` blocks reach it mixes the two reductions within one pool, which the agreement bar of NC-GYM-QUGB-022 bounds. The solver builds the `M` blocks once from the supercell geometry (`O(N·B)` kernel evaluations, `16·M·B²` bytes: 1.7 GB for `p = 1`, `s = 10,000`), transforms them in place along `d` by a mixed-radix discrete Fourier transform (`O(B²·M·Σp)` over the prime factors `p` of `M`, so `M log M` for a smooth `M` such as 10,000 and `M²` for a prime `M`, which is why large tubes use smooth `M`) into `T_k = Σ_d B_d e^{i q_k d}`, assembles each `K_k` from `C_k = (T_k + T_{M−k})/2` and `S_k = (T_k − T_{M−k})/(2i)`, reduces it, pools its eigenvalues and drops it, so that besides the stored blocks and the pool no array larger than `(2B)²` is held and no `104·s × 104·s` matrix ever exists. The reductions cost `O(M·B³)`. For the ordered geometry (`p = 1`) the blocks are `208 × 208` and tubes of ten thousand spirals run on the CPU. A disordered or MD-frame bulk tube takes `p` spirals per supercell; its `208·p` blocks reach the GPU worker from `p = 10`, and its stored blocks bound `M` through the host memory (`16·M·B²` bytes, so `p = 10` allows `M` in the hundreds within 15 GB).
- **MD ensemble.** Regenerated locally from the repository alone by the scripts in `gym/quantum-bio/md/`, which follow the [G2] protocol with locally runnable tools. The scripts run in a conda environment holding AmberTools (`tleap`, `antechamber`, `cpptraj`), OpenMM with CUDA, PDBFixer and pdb2pqr with PROPKA (`md/environment.yml`). That file alone builds the environment; no other setup is needed. Their only inputs are committed files: `reference/1TVK.pdb`, `reference/1JFF.pdb`, and the PDB Chemical Component Dictionary entries `md/ligands/GTP.cif` and `md/ligands/GDP.cif`.
  - **System (`prep.py`).** Start from PDB 1TVK with its GTP (α) and GDP (β), and drop epothilone A. Rebuild the residues missing from the model (α 1, 35–60 and 440; β 1) from the SEQRES records with PDBFixer. Assign protonation states at pH 7 with PROPKA through pdb2pqr. Give GTP⁴⁻ and GDP³⁻ GAFF2 types and AM1-BCC charges, computed with `antechamber` from the dictionary's ideal geometry. Build the topology in `tleap` with ff14SB, solvate it in a rectangular TIP3P box with a 25 Å buffer, and neutralize it with Na⁺/Cl⁻.
  - **Dynamics (`run_md.py`).** OpenMM on CUDA, mixed precision, with deterministic forces and fixed seeds. PME with a 10 Å cutoff, hydrogen-bond constraints and a 2 fs step. Minimize, then heat to 310 K over 100 ps (NVT) with protein and nucleotide heavy atoms restrained at 10 kcal mol⁻¹ Å⁻². Equilibrate at NPT (1 bar) for 500 ps with the restraint stepped down through 10, 5, 2, 1 and 0.5 kcal mol⁻¹ Å⁻², then for 500 ps unrestrained. Production is 6.2 ns of NPT at 310 K with a Langevin thermostat (1 ps⁻¹) and a Monte Carlo barostat. It saves protein and nucleotide coordinates every 1,000 steps (2 ps), giving 3,100 frames, written in resumable chunks of 100 frames.
  - **Fixtures (`extract.py`).** Pair each MD residue with the residue resolved in 1JFF by sequence position within its chain. 1JFF and 1TVK resolve the same residues, but 1JFF numbers chain B with gaps (45–46 and 361–368 are skipped) and the MD topology numbers residues 1…N, so residue numbers do not correspond. Superpose every frame with cpptraj onto 1JFF by least squares over the paired Cα atoms. Then extract the fixture of each frame.
- **MD frame fixtures.** The parity suite reads MD frames only from pre-extracted fixtures in `gym/quantum-bio/reference/md-frames/`. Each frame holds the coordinates of atoms CD1, CD2, CE2 and NE1 of the 8 tryptophans, plus the α and β chain centroids. Each centroid is taken over the heavy atoms the §4 rule counts in 1JFF, matched by the residue pairing and atom name, so that MD and ordered centroids cover the same atoms even though the MD model also contains the rebuilt residues. A provenance file names the generating protocol, the tool versions, the seed and the digests of the inputs and of every frame. The ordered geometry comes from `gym/quantum-bio/reference/1JFF.pdb`. Before any MD-ensemble target runs, the suite checks each frame against 1JFF: the indole bond lengths of every tryptophan, which a residue mispairing would break, and the direction of the α → β centroid axis, which a missing superposition would turn. The bond tolerance is 0.15 Å: a mispairing changes a distance by whole bonds, while the committed frames stay within 0.13 Å of 1JFF. The axis tolerance is 15°: a missing superposition turns the axis by tens of degrees, while the committed frames stay within 1.3°. GPU dynamics are not bitwise reproducible across hardware, so the committed fixtures, not a rerun, are the reference ensemble. The suite never runs MD itself, so it is deterministic and runs on machines without AmberTools or a GPU.

## 10. Decisions & Alternatives

| Decision | Chosen | Alternatives Considered | Rationale |
|---|---|---|---|
| Floating point | A documented exemption for this harness's solver only; engine state stays integer | No exemption (fixed-point quantum dynamics); hosting outside the repository | Lindblad evolution and non-Hermitian eigendecomposition need complex floating point; the engine's bit-exactness guarantees concern engine state, which is unaffected. |
| Placement | `gym/quantum-bio/` | `zoo/`; a new top-level namespace | `gym/` holds isolated academic proving grounds; `zoo/` is the ECS showcase. |
| Numerics stack | Rust `nalgebra`/`ndarray` + `num-complex`, GPU offload assumed | Python/NumPy or JAX as the main runtime | Keeps the build self-contained in the repository's main language; GPU or JAX is an accelerator, not a dependency of the core build. |
| Order of work | Parity at the published scales before any larger scale | Scale first, compare later | A new-scale result means nothing until the model reproduces the published ones. |
| γ | Derived from \|μ\| and ν̃₀ | Fitted to targets | A derived value adds no free parameter. |
| Γ_nr | `γ(1 − 0.124)/0.124` from the measured free-tryptophan QY | Calibrating on the ordered 1JFF QY; fitting per target | Matches Patwa et al. 2024 and leaves every QY target, including 0.1425, as an independent check. |
| Boltzmann temperature | 298 K | 300 K; 310 K (the MD temperature) | The cited quantum-yield code uses 298 K, and with it the ordered QY matches [G2] Fig. 1 within 0.00003 at 1 and 10 spirals, against a 0.0001 shortfall at 300 K. The MD temperature describes the structures, not the emission. |
| Added-tryptophan geometry | Fixed proxy offset from the α centroid and fixed dipole, as source-frame constants (§5a), on the baseline frames | Running MD with L-tryptophan; a docked pocket; defining the proxy in an α→β-aligned dimer frame | The authors' trajectory is not published; the proxy is reproducible and keeps the suite free of MD. Source-frame constants avoid the near-180° alignment rotation, which is ill-conditioned when the α→β axis is close to `−x`. |
| MD ensemble | Regenerated locally from committed inputs by the `md/` scripts | Requesting the authors' trajectory | The repository stays self-contained and reproducible without external requests. An independent trajectory agrees with the published one only statistically, as does the seeded frame choice per dimer, and the ensemble tolerances reflect that. |
| MD engine and coupling | OpenMM on CUDA with a Langevin thermostat and a Monte Carlo barostat, on the `tleap` AMBER topology | AMBER `pmemd.cuda` with Berendsen coupling, as in [G2]; CPU `sander` | `pmemd.cuda` is not available locally and `sander` is too slow for a 6.2 ns run of about 233,000 atoms. OpenMM runs the same force field and topology on the local GPU. Langevin/Monte Carlo coupling samples the NPT ensemble that Berendsen only approximates; a Berendsen thermostat is available as `run_md.py --coupling berendsen` for controls (§6.1) and changes nothing within the seed spread. |
| Structure preparation | PDBFixer for the missing residues, PROPKA through pdb2pqr for protonation | SWISS-MODEL and H++, as in [G2] | Both are web services, which the self-contained rule excludes. The rebuilt α 35–60 loop and the protonation pattern are far from the eight tryptophans, whose indole geometry is what the fixtures keep. |
| Nucleotide parameters | GAFF2 types and AM1-BCC charges from `antechamber` on the dictionary's ideal geometry, with GTP⁴⁻ and GDP³⁻ | Published nucleotide libraries (Meagher et al.) | AmberTools ships no all-atom GTP or GDP library, and fetching one is an external request. AM1-BCC is the standard AmberTools route for ligands. |
| Dipole orientation | Callis ¹Lₐ: 46.2° from the `M` → CD1 axis toward NE1, rotated about `(CD1 − M) × (NE1 − M)` | Rotating within the ring plane through CD1, CD2 and CE2 | Matches [G2] Methods and the construction code, which reproduces the published dimer rates `Γ_j/γ` to within 0.0013; the ring is slightly non-planar, so the two planes differ by about 0.15°. |
| GPU offload | The tridiagonal reduction only, in an out-of-band CuPy worker over a pipe, with fallback to the CPU | A full GPU eigensolver (cuSOLVER, JAX, PyTorch); `wgpu` compute shaders; GPU crates in Rust | Library GPU eigensolvers are Hermitian-only, or run general matrices through CPU or hybrid paths. `wgpu` shaders have no portable double precision. Offloading only the bandwidth-bound reduction keeps one QL implementation and a two-number-per-site reply, and adds no Rust dependency. The two reductions differ by rounding only. On a 2,080-site network with disorder, the GPU reduction is closer to the general Schur eigenvalues than the CPU one (1.8 × 10⁻⁷ against 1.3 × 10⁻⁶ cm⁻¹), because its tree reductions accumulate less rounding error. |
| MD frames in the suite | Pre-extracted coordinate fixtures; the `md/` scripts as their source | Running MD inside the suite | The suite stays deterministic and runs without an MD toolchain or a GPU; the protocol remains reproducible. |
| Assembly construction | The transforms of the construction code [G1] and [G2] cite, applied in the source structure's own frame (§4) | Centring each dimer on its centroid and turning its α→β axis onto `+x` before the stated rotations, with either rotation sense | The papers' prose gives the angles but not the frame they act in. In 1JFF's frame the α→β axis points along `−x`, so turning it onto `+x` first is a near-180° rotation that changes what every later rotation does, and neither sense then reproduces the published results. The code's construction reproduces its own published site table (0.001 Å) and the published ordered results: QY 0.13455 vs 0.13458 at 1 spiral and 0.14247 vs 0.14244 at 10 ([G2] Fig. 1), and `Γ_max/γ` 14.1 vs 14.0 at 1 spiral ([G1] lifetimes figure). |
| Fully coherent curves | 500 ps window means of the top-drawn pair (3, 8), compared with the model's 1 ps-sampled mean over the same window, plus the `t = 0` value | Point-by-point values; window envelope midpoints; 100 or 250 ps windows; all four plotted pairs | The published curves oscillate with 2.5–9 ps periods, faster than one pixel column (≈ 22 ps), so a point value cannot be read. On pair (3, 8) the window mean matches the model within 0.0045 at 500 ps, while envelope midpoints and shorter windows leave misses of up to 0.035. Pairs (2, 8), (2, 6) and (4, 6) are drawn beneath (3, 8) and largely hidden, which biases any band statistic. |
| `D_k(t)` parity | Deferred (NC-GYM-QUGB-007) | Window-mean comparison as for the coherent curves | Window means of the published `D_k(t)` panels, read from the figure (the panels are not digitized: `reference/curves/g1-backflow-dk.csv` holds only its header), disagree with the model by more than the tolerance at every window size, also with the published construction (§4): mean `D_13` over 1–5 ns is 0.18 for the population pair (0.20 for the phase pair) against a published 0.14. No relabelling of the neighbours `T_k` fits the three published panels, and no other reading of the reduced state does either: the 16×16 block without the vacuum element gives 0.16, the vacuum element taken as the true ground-state population alone 0.17, the block renormalized to unit trace 0.96, and a closed 17-level model of the two tubulins 0.35 with no backflow at all, while every open-system reading keeps `𝒩(13)` at 21–22 on the 1 ps grid. The difference lies in how [G1] evaluated the backflow, which it does not state. |
| MD frame superposition | Least-squares fit of each frame onto 1JFF over the Cα atoms of residues paired by sequence position | Building from each frame's raw MD coordinates; aligning on chain centroids; pairing residues by chain and residue number | §4 acts in the source frame, so every frame must share 1JFF's frame for its placement to mean the same thing. A Cα fit is the standard cpptraj alignment and uses only atoms both structures contain. Residue numbers do not pair the chains: 1JFF numbers β with gaps, so pairing by number would match β residues 2 to 10 positions apart. |
| MD centroid atoms | The heavy atoms 1JFF's centroid counts, matched by residue pairing and atom name | All heavy atoms of the MD model | The MD model includes rebuilt residues that 1JFF lacks, which would shift its centroids relative to 1JFF's. The proxy tryptophan (§5a) is placed from the α centroid, so the two must measure the same thing. |
| MD-ensemble parity | Deferred (NC-GYM-QUGB-008…011, -018); the §9 fixtures stay committed and the frame check (021) stays active | Widening the tolerances to the measured offset; adding the 1JFF Mg²⁺ to the preparation; fetching published nucleotide libraries or a QM suite; emailing the authors for their trajectory | The local ensemble's single-dimer QY is 0.129–0.132 against 0.135 for the crystal and for [G2]'s ensemble, and every measured MD target misses by that offset (§6.1). Widening tolerances would turn a parity target into a fit. Three seeds with the N-site Mg²⁺ average 0.1345 against 0.1310 without it, within seed noise, and the one high run owes its value to a site 53 Å from the ion. External parameter files, web services and author requests break the self-contained rule. |
| `𝒩(k)` parity | Deferred (NC-GYM-QUGB-020); `D_k(t)` curves are the backflow parity target | A coarser evaluation grid or smoothing chosen to match the published values; a finer grid | On the 1 ps centred-difference grid `𝒩(k)` is 15–51, against published values near 1: `D_k(t)` oscillates on sub-picosecond scales and every oscillation adds to the positive variation, so a finer grid raises the total (20–61 at 0.1 ps). [G1] states no evaluation rule, and a grid picked to match the six legend values would be a fit. Reinstate the target when the published rule is known. |
| 11.7° rotation axis | The line parallel to `x` through β-Trp346 CD2 | The CD2 → CE2 bond axis through CD2 | The construction code rotates about `x` through that atom; the bond-axis reading of the prose does not reproduce the published geometry. |
| Curve tolerance | ±5 % relative or ±0.005 absolute, whichever is looser | Relative only | A relative bound alone is unattainable where decay curves approach zero. |
| Dimer configuration | Integer seed, frame index and site flags in a 64-byte slot | Per-site floating-point offsets or coordinates in slots | Keeps engine state bit-exact; the solver derives everything else. |
| Scale beyond the published assemblies | The bulk tube: periodic closure of the §4 assembly along the axis, solved through its supercell block structure (§5, §9); the open solver, streaming `H_eff` to the reducing device, anchors it up to `s = 200`. See [`decisions/bulk-tube-solver.md`](decisions/bulk-tube-solver.md) | The open solver with packed storage and a two-stage out-of-core reduction (about `s = 400` by memory, with a cubic run time that the measured 34 s GPU reduction at `s = 100` extrapolates to about an hour there); single precision in the GPU worker; partial-spectrum or contour methods; hierarchical (HSS) eigensolvers | One double-precision `H_eff` stops fitting the local GPU and host memory near `s = 200`. Translation symmetry is exact for the ordered geometry and makes the bulk tube's cost linear in `M` with memory linear in `M·B²`. The bulk tube is a second model variant, declared as such and anchored to the open tube by the §6.2 checks rather than treated as the same model. Single precision cannot meet the 10⁻⁷ agreement of NC-GYM-QUGB-022. The thermal weights `Γ_j e^{−βE_j}` are not analytic in `λ_j`, so no trace or resolvent functional avoids the full spectrum. No off-the-shelf HSS eigensolver exists for complex-symmetric matrices. |
| Block decomposition basis | The real cosine/sine transform over the supercell index, giving complex-symmetric blocks of order `B` and `2B` | The complex Fourier transform `e^{i q_k a}` | The Fourier blocks `Σ_d B_d e^{i q_k d}` are neither Hermitian nor complex symmetric (`B_{M−d} = B_dᵀ ≠ B_d`, so the transpose of the block at `q_k` is the block at `−q_k`), which the complex-symmetric reduction cannot take; the real transform pairs `q_k` with `−q_k` in one block that is complex symmetric, so the existing CPU and GPU reductions serve unchanged. |
| Periodic image rule | The minimum image per pair, averaging the two images where they tie | The full lattice sum over all images; odd `M` only; nearest image with an arbitrary tie-break | The lattice sum of the radiative `1/r` terms is only conditionally convergent and defines a different model from the finite tube the open solver computes. Restricting to odd `M` forbids half the spiral counts, including the checkpoint set. An arbitrary tie-break breaks the symmetry `B_{M−d} = B_dᵀ` and with it the complex symmetry the reduction relies on; averaging is the only tie-break that keeps it. |
| Disorder in the bulk tube | A supercell of `p` spirals configured as an open assembly of `p` spirals (§5a, §8), repeated `M` times | Independent disorder on every spiral of the tube | Independent disorder breaks translation symmetry and brings back the dense `104·s` problem. Periodic disorder is the standard supercell approximation; its artificial period `8.0 nm·p` is declared, and `p` is the convergence parameter. Its convergence is checked at `s = 100`, the largest configured assembly, by `p ∈ {10, 20, 25, 50}` against the open disordered tube (§6.2). |
| Open-tube range | `1 <= s <= 200` | The published range `1 <= s <= 100`; `s` up to about 400 with packed out-of-core storage | `s = 200` needs no new kernel once `H_eff` is streamed to the reducing device, and it gives the convergence check one point beyond the published range. The out-of-core design is the route if finite open tubes beyond 200 spirals become a deliverable in their own right. |
| Declined reductions | Reduce in the seed-1 Fisher–Yates site order; on a decline retry in seeds 2 and 3 and the natural order, then Schur up to `N = 4,000`, then report | Relaxing the isotropy threshold; perturbing the isotropic column; a unitary Hessenberg reduction with Hessenberg QR; running Schur at any `N` | A forced reduction through a 5 × 10⁻⁹ reflector destroys the spectrum, and perturbing the column enough to lift the ratio moves eigenvalues by more than the parity tolerances. The unitary route never breaks down but needs a dense Hessenberg QR of its own, far beyond the two-number-per-site reduction the GPU worker provides. Schur at `N = 20,800` holds three 6.9 GB matrices and runs single-threaded for days, so above 4,000 a reported failure is the honest outcome. Reordering costs one more reduction per attempt and changes the result by rounding only; the natural order goes last because it is the worst conditioned of the four. |
