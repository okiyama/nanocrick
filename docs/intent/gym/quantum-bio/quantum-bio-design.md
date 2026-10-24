---
parent: gym
prefix: NC-GYM-QUGB
---

# quantum-bio — Tryptophan Network Parity Harness (`NC-GYM-QUGB`)

## 1. Context and Design Philosophy

`gym/quantum-bio/` reproduces published excitonic models of the tryptophan (Trp) network in microtubules before attempting anything larger. Two preprints define the reference results:

- **[G1]** L. Gassab, O. Pusuluk, T. J. A. Craddock, *Quantum Information Flow in Microtubule Tryptophan Networks*, arXiv:2602.02868 (2026); Entropy 28(2), 204. It covers Lindblad dynamics of single-dimer, spiral and filament networks: coherence, entanglement and non-Markovianity.
- **[G2]** L. Gassab, T. J. A. Craddock, *Engineering quantum optical responses of microtubules through tryptophan-network simulations and ultraviolet spectroscopy*, arXiv:2604.18604 (2026). It covers the thermal quantum yield of assemblies of 1 to 100 spirals under MD structural variability and static disorder, plus network perturbations.

The guiding rule is **parity before scale**: no result at a new scale counts until the harness reproduces the published curves and scalars at the published scales, within the tolerances of §6.

**Floating-point boundary.** This harness is the one place in the repository where IEEE-754 arithmetic is allowed (HLD Non-Goals, floating-point exemption). The exemption covers only the solver: Hamiltonians, eigendecompositions, density matrices and observables, all in ephemeral RAM or GPU buffers. Engine state, records and savepoint files stay integer-only. The per-dimer configuration (§8) is the only part of the harness that enters engine state, and it is integer.

## 2. Scale hierarchy

| Level | Composition | Trp sites `N` | Source |
|---|---|---|---|
| Dimer | αβ-tubulin, PDB 1JFF | 8 | [G1] Fig. 1; [G2] Methods |
| Spiral | 13 dimers (one circumferential turn) | 104 | [G1] §III.7.1, App. A.1 |
| Filament subsystem | 100 tubulins along one protofilament | 800 | [G1] §III.7.1 |
| Maximum assembly | 100 spirals = 1,300 dimers | 10,400 | [G1] App. A.2; [G2] Results |

An assembly of `s` spirals has `13·s` dimers and `N(s) = 104·s` sites. The checkpoint set is `S = {1, 5, 10, 20, 30, 40, 50, 60, 70, 80, 90, 100}`, which gives `N ∈ {104, 520, 1040, …, 10400}`; the single dimer (`N = 8`) is checked separately.

## 3. Site model

- **Sites.** The 8 Trp residues of PDB 1JFF, numbered Trp1–Trp8 in chain order:

| Trp | 1 | 2 | 3 | 4 | 5 | 6 | 7 | 8 |
|---|---|---|---|---|---|---|---|---|
| Chain / residue | α (A) 21 | α 346 | α 388 | α 407 | β (B) 21 | β 103 | β 346 | β 407 |

  Trp3 is α388, matching [G2] Fig. 4.
- **Site position.** The midpoint of atoms CD2 and CE2 of the residue ([G2] Methods), in the structure frame: 1JFF for the ordered reference, or each MD frame.
- **Transition dipole.** The ¹Lₐ transition, |μ| = 6 D. The unit vector lies in the indole plane, rotated 46.2° from the axis running from the midpoint of CD2–CE2 to CD1, toward NE1 ([G2] Methods; Callis 1997). Concretely:
  - `u = (CD1 − mid(CD2, CE2)) / |…|`;
  - `n` is the indole-plane normal, with its sign chosen so that the rotation of `u` by +46.2° about `n` (right-handed) brings it toward NE1, meaning the rotated vector has a positive projection on `NE1 − mid(CD2, CE2)` orthogonal to `u`.
- **Transition energy.** λ₀ = 280 nm, so ν̃₀ = 1/λ₀ ≈ 3.571 × 10⁴ cm⁻¹ ([G1] Eq. 2).

## 4. Assembly construction ([G1] App. A.1, [G2] Methods)

Dimers start with the α and β chains along the protofilament direction, the `x` axis: the dimer's long axis, the vector from the α-chain centroid to the β-chain centroid (all atoms), is aligned with `+x`, and the dimer centroid is placed at the origin. Each dimer is then transformed, in order; every rotation pivots on the dimer's current centroid, and every axis is evaluated on the structure as it stands after the previous step:

1. rotate −55.38° about its own long axis;
2. rotate 11.7° about the axis through atom CD2 of β-tubulin Trp346 directed along the unit bond vector CD2 → CE2 of the same residue (right-handed);
3. translate 11.2 nm in `y` and 0.3 nm in `z`.

The `n`-th dimer of a turn (`1 <= n <= 13`) additionally gets a rotation of `27.69°·(n−1)` about the `x` axis and a shift of `0.9 nm·(n−1)` along `x`, which closes one 13-dimer turn of about 22.4 nm diameter. The sign of the 27.69° rotation (right-handed about `+x`, or its inverse) is whichever makes the turn left-handed together with the `+0.9 nm` shift along `+x`, as [G1] and [G2] state. Spiral `j` (`0 <= j < s`) is shifted by `8.0 nm·j` along `x`.

## 5. Models

Units: energies and rates in cm⁻¹ with ħ = 1, so a rate `x` cm⁻¹ is `2πc·x` s⁻¹ (`2πc = 1.8837 × 10¹¹ cm s⁻¹`, so 1 cm⁻¹ = 0.18837 ps⁻¹), and time in ps.

**Single-site radiative rate.** `γ = ω₀³ |μ|² / (3π ε₀ ħ c³)` with `|μ| = 6 D` (1 D = 3.33564 × 10⁻³⁰ C·m) and `ω₀ = 2πc/λ₀`, `λ₀ = 280 nm`. This gives `γ = 5.143 × 10⁸ s⁻¹ = 2.730 × 10⁻³ cm⁻¹` (lifetime 1.944 ns).

**Effective non-Hermitian Hamiltonian** ([G1] Eq. 1; [G2] Supplement), in the single-excitation manifold of `N` sites:

`H_eff = H₀ + Δ − (i/2) G`, with `H₀ = Σ_n (ω₀ + ε_n) |n⟩⟨n|`, `Δ = Σ_{n≠m} Δ_nm |n⟩⟨m|`, `G = Σ_n γ |n⟩⟨n| + Σ_{n≠m} G_nm |n⟩⟨m|`.

For `n ≠ m`, let `r_nm = |r_n − r_m|`, `r̂_nm = (r_n − r_m)/r_nm`, `μ̂_n` the unit dipole of site `n`, and `α = k₀ r_nm` with `k₀ = 2π/λ₀`. Then:

- `Δ_nm = (3γ/4) [ (−cos α/α + sin α/α² + cos α/α³)(μ̂_n·μ̂_m) − (−cos α/α + 3 sin α/α² + 3 cos α/α³)(μ̂_n·r̂_nm)(μ̂_m·r̂_nm) ]`
- `G_nm = (3γ/2) [ (sin α/α + cos α/α² − sin α/α³)(μ̂_n·μ̂_m) − (sin α/α + 3 cos α/α² − 3 sin α/α³)(μ̂_n·r̂_nm)(μ̂_m·r̂_nm) ]`

Diagonalizing `H_eff` gives eigenvalues `E_j − (i/2) Γ_j` and right eigenvectors `|ψ_j⟩`, each normalized to `⟨ψ_j|ψ_j⟩ = 1`. The superradiant eigenstate is the `|ψ_j⟩` with the largest `Γ_j` and the most subradiant one has the smallest; the enhancement factor is `η_SR = max_j Γ_j / γ`.

**Thermal quantum yield** ([G2] Supplement): `⟨Γ⟩_th = (1/Z) Σ_j Γ_j e^{−β E_j}` with `Z = Σ_j e^{−β E_j}`, `β = 1/(k_B T)` and `k_B = 0.6950348 cm⁻¹ K⁻¹`, summed over all `N` eigenstates at `T = 300 K` (`k_B T = 208.5 cm⁻¹`; the MD frames themselves were equilibrated at 310 K). Energies are taken relative to `ω₀`, which leaves the ratio unchanged. Then `QY = ⟨Γ⟩_th / (⟨Γ⟩_th + Γ_nr)` with `Γ_nr = γ (1 − QY_Trp)/QY_Trp`, where `QY_Trp = 0.124` is the measured quantum yield of free tryptophan in BRB80 (Patwa et al. 2024). `Γ_nr` is the same for every site, assembly and perturbation.

**Lindblad dynamics** ([G1] §II and App. B), on the single-excitation manifold plus the ground state `|0⟩`:

`dρ/dt = −i[H, ρ] + Σ_j ( L_j ρ L_j† − ½{L_j† L_j, ρ} )`

- `H = H₀ + Δ`.
- `G = V Λ V†` with `Λ = diag(γ_1 … γ_N)`, and `L_j = √γ_j Σ_n v_n^(j) |0⟩⟨n|`.
- The equation preserves `Tr ρ`; emission moves population into `|0⟩`.
- No dephasing or non-radiative channel is included.

**Observables** ([G1] App. C):

- `C_l1(ρ) = Σ_{i≠j} |ρ_ij|` in the site basis.
- **Pairwise quantities** for a site pair `(a, b)` use the two-site reduced state in the basis `{|00⟩, |10⟩, |01⟩}`: the populations are `ρ_aa` and `ρ_bb`, the coherence is `ρ_ab`, and `|00⟩` holds `1 − ρ_aa − ρ_bb`.
  - The pairwise `C_l1` is `2|ρ_ab|`.
  - `E_N = log₂(2𝒩 + 1)`, where `𝒩` is the sum of the absolute values of the negative eigenvalues of the partial transpose of that two-qubit state.
  - [G1] does not write this embedding out; it is the standard construction for a single-excitation manifold.
- **Correlated coherence:** `C_corr = C_l1(ρ_AB) − C_l1(ρ_A) − C_l1(ρ_B)`.
- **Trace-distance backflow** ([G1] §III.6) on one spiral of 13 dimers `T_1 … T_13`:
  - For each `k = 2…13`, the subsystem `X_k = T_1 ∪ T_k` is studied by tracing out the other 11 dimers.
  - With `|10⟩ = (1/√8) Σ_{s∈T_1} |s⟩` and `|01⟩ = (1/√8) Σ_{r∈T_k} |r⟩`, two initial pairs are propagated: the population-contrast pair `|10⟩` vs `|01⟩`, and the phase-contrast pair `(|10⟩ ± |01⟩)/√2`.
  - `D_k(t) = ½ ‖ρ⁽¹⁾_{X_k}(t) − ρ⁽²⁾_{X_k}(t)‖₁` and `𝒩(k) = ∫_{dD_k/dt > 0} (dD_k/dt) dt`, both reported for both pairs.

**Initial preparations** ([G1] §III), for the 8-site dimer, with their published plotting windows:

| Preparation | State | Window |
|---|---|---|
| Superradiant | `|ψ_j⟩` with the largest `Γ_j` | 0–5 ns |
| Subradiant | `|ψ_j⟩` with the smallest `Γ_j` | 0–80 ns |
| Fully coherent | `(1/√8) Σ_j |j⟩` | 0–15 ns |
| Fully mixed | `(1/8) Σ_j |j⟩⟨j|` | 0–15 ns |
| Site-localized, one per site Trp1…Trp8 | `|j⟩` | 0–15 ns |

That is 4 named preparations plus 8 site-localized runs, 12 runs in all.

## 5a. Ensembles and perturbations

- **Realizations.** Every ensemble target is the mean over `R = 20` independent realizations, as in [G2] Figs. 1, 3 and 4.
- **`splitmix64_once(x)`** is one SplitMix64 step starting from state `x`, as defined in `conformance-design.md` §4.1: add `0x9E3779B97F4A7C15`, then apply the two mixes.
- **Master seed.** Realization `r` of a target derives every dimer's MD frame index and disorder seed from a single recorded master seed `M` through a SplitMix64 stream. For dimer `d` (0-based):
  - `frame_index = splitmix64_once(M + 0x9E3779B97F4A7C15·(2·(r·1300 + d) + 1)) mod 3100`;
  - `disorder_seed = splitmix64_once(M + 0x9E3779B97F4A7C15·(2·(r·1300 + d) + 2))`.
- **Trp3 removal** ([G2] Methods): site 3 (α388) is deleted from every dimer before assembly, so each dimer has 7 sites.
- **Added tryptophan** ([G2] Methods, following Yousefzadeh et al. 2020): one tryptophan-like dipole near a candidate pocket in α-tubulin, so a modified dimer has 9 sites.
  - A seeded fraction of dimers is modified: 25 %, 50 %, 75 % or all.
  - [G2] took the modified dimers' geometry from a second MD run with L-tryptophan present. That trajectory and the pocket location (Yousefzadeh et al. 2020) are not openly available, so the harness uses a **deterministic geometric proxy**.
  - The added site is placed at `+1.5, −2.0, +1.0 nm` from the α-tubulin chain centroid. Its 6 D dipole is parallel to `+x`.
  - Both the offset and the dipole are expressed in the dimer's aligned frame (long axis on `+x`, before the §4 placement steps), and they move with the dimer.
  - The proxy uses the same baseline MD frame as the rest of the dimer.
  - The proxy is a modelling assumption, not the published pocket. Agreement with [G2]'s ΔQY values tests that assumption, not the published geometry.
- **ΔQY** is the paired relative change `(QY′ − QY)/QY`, from runs that share every frame index and disorder seed.

## 6. Parity targets and tolerances

| Target | Published value | Source | Tolerance |
|---|---|---|---|
| Ordered 1JFF reference QY, `s = 100`, `W = 0` | 0.1425 | [G2] Fig. 2; Patwa et al. 2024 | ±0.002 absolute |
| Random 10-spiral MD ensemble QY | 0.1417 | [G2] Fig. 2 | ±0.002 absolute |
| MD-ensemble mean QY vs `s ∈ S` (rises toward ≈ 0.142) | digitized curve | [G2] Fig. 1 | ±0.002 absolute at every `s` |
| QY vs `W ∈ {0, 100, 200, 500, 1000} cm⁻¹` | digitized curves | [G2] Fig. 3 | ±0.002 absolute per digitized point |
| `C_l1(t)`, `E_N(t)`, five preparations, 8-site dimer | digitized curves | [G1] Figs. 2–4 (0–5 ns and 0–80 ns windows) | per digitized point: within ±5 % relative **or** ±0.005 absolute |
| Trace-distance backflow, one-spiral network (104 sites) | revivals for partner tubulins `k = 2…13`; `𝒩(k)` | [G1] §III.6, App. D.2 | every `D_k(t)` has a revival; `𝒩(k)` within ±10 % relative |
| Trp3 (α388) removal, mean over the plotted `s` | ΔQY = +3.5 % | [G2] Results, Fig. 4 | ±0.5 percentage points |
| Added Trp, 25 % of dimers modified, mean over the plotted `s` | ΔQY = −1.6 % | [G2] Results, Table | ±1.0 percentage point |
| Added Trp, every dimer modified, mean over the plotted `s` | ΔQY = −8.9 % | [G2] Results, Table | ±1.0 percentage point |

Digitized curves and published integrals live in `gym/quantum-bio/reference/`, one CSV per figure panel. Each file carries a header that names the source figure, the digitization tool and the axis calibration.

The experimental microtubule results in [G2] measure a different quantity from the simulated ΔQY: −7.27 % and −11.20 % at 280 nm, and −8.21 % and −16.45 % at 295 nm, for added L-Trp at 0.25 and 1.0. They are reported alongside the simulation results but are not parity targets.

## 7. Parameters the references do not publish

- **Single-site radiative rate γ.** It is derived from |μ| and ν̃₀ (§5), and the derived value is recorded with the results.
- **Non-radiative rate Γ_nr.** It is fixed by the free-tryptophan quantum yield 0.124 (§5), so none of the parity targets is fitted. The ordered reference QY 0.1425 is a check, not a calibration point.
- **Boltzmann temperature.** Neither reference states it. The harness uses 300 K, the room-temperature scale behind [G2]'s `W = 200 cm⁻¹ ≈ k_B T` remark.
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

**Role in the engine.** The harness writes each assembly's dimer slots as a nanocrick savepoint (`NC-LIB-STATE` file format, profile 4, `slot_count = 13·s`, epoch = realization index + 1). This makes every realization reproducible from its savepoint alone. No operator chain runs over profile-4 slots.

One spiral is 13 slots, and the maximum assembly is 1,300 slots (83,200 bytes). The density matrix, `H_eff`, eigenvectors and observables never enter engine state or a savepoint.

## 9. Implementation

- **Language and numerics.** Rust with `nalgebra` or `ndarray` for dense linear algebra and `num-complex` for complex arithmetic. These dependencies are allowed for `gym/quantum-bio/` only.
- **Scale.** The solver interface allows GPU offload of the dense kernels, through `wgpu` compute shaders or an out-of-band JAX bridge, and also runs on the CPU. The `N = 10,400` assemblies run on the CPU in the nightly suite. Floating-point results may differ slightly across platforms and thread counts, so parity is defined by the §6 tolerances, never by bitwise equality.
- **MD ensemble.** Regenerated locally with a scripted AMBER 22 (`pmemd`) protocol:
  - PDB 1TVK, missing residues rebuilt with SWISS-MODEL, protonation at pH 7 with H++ (histidines refined with PROPKA);
  - ff14SB, TIP3P water box with a 25 Å buffer, neutralized in LEaP;
  - SHAKE with a 2 fs step, minimization and equilibration;
  - a 6.2 ns NPT production run at 310 K with Berendsen coupling;
  - coordinates every 1,000 steps (2 ps), giving 3,100 frames, aligned and extracted with cpptraj.
- **MD frame fixtures.** The parity suite reads MD frames only from pre-extracted fixtures in `gym/quantum-bio/reference/md-frames/`: per-frame Trp atom coordinates (CG, CD1, NE1, CE2, CD2, CE3, CZ2, CZ3, CH2 of the 8 sites), each set with a provenance file naming the generating protocol and its digest. The AMBER protocol above is the authoritative way to produce these fixtures; the suite never runs MD itself, so it is deterministic and runs on machines without AMBER or a GPU.

## 10. Decisions & Alternatives

| Decision | Chosen | Alternatives Considered | Rationale |
|---|---|---|---|
| Floating point | A documented exemption for this harness's solver only; engine state stays integer | No exemption (fixed-point quantum dynamics); hosting outside the repository | Lindblad evolution and non-Hermitian eigendecomposition need complex floating point; the engine's bit-exactness guarantees concern engine state, which is unaffected. |
| Placement | `gym/quantum-bio/` | `zoo/`; a new top-level namespace | `gym/` holds isolated academic proving grounds; `zoo/` is the ECS showcase. |
| Numerics stack | Rust `nalgebra`/`ndarray` + `num-complex`, GPU offload assumed | Python/NumPy or JAX as the main runtime | Keeps the build self-contained in the repository's main language; GPU or JAX is an accelerator, not a dependency of the core build. |
| Order of work | Parity at the published scales before any larger scale | Scale first, compare later | A new-scale result means nothing until the model reproduces the published ones. |
| γ | Derived from \|μ\| and ν̃₀ | Fitted to targets | A derived value adds no free parameter. |
| Γ_nr | `γ(1 − 0.124)/0.124` from the measured free-tryptophan QY | Calibrating on the ordered 1JFF QY; fitting per target | Matches Patwa et al. 2024 and leaves every QY target, including 0.1425, as an independent check. |
| Boltzmann temperature | 300 K | 310 K (the MD temperature) | Matches the room-temperature disorder scale [G2] cites; the MD temperature describes the structures, not the emission. |
| Added-tryptophan geometry | Fixed proxy offset (+1.5, −2.0, +1.0) nm from the α centroid, dipole along `+x`, on the baseline frames | Running MD with L-tryptophan; a docked pocket | The authors' trajectory is not published; the proxy is reproducible and keeps the suite free of MD. |
| MD ensemble | Regenerated with the published protocol | Requesting the authors' trajectory | Reproducible from the repository alone; parity at ensemble scale is statistical and the tolerances reflect that. |
| Dipole orientation | Callis ¹Lₐ: 46.2° from the CD2–CE2 → CD1 axis, toward NE1 | Other ¹Lₐ conventions | Matches [G2] Methods. |
| MD frames in the suite | Pre-extracted coordinate fixtures; AMBER protocol as their source | Running MD inside the suite | The suite stays deterministic and runs without AMBER or a GPU; the protocol remains reproducible. |
| 11.7° rotation axis | β-Trp346 CD2 → CE2 bond axis through CD2 | Axis taken from the cited construction code | A geometric axis defined from the structure itself, independent of external code. |
| Curve tolerance | ±5 % relative or ±0.005 absolute, whichever is looser | Relative only | A relative bound alone is unattainable where decay curves approach zero. |
| Dimer configuration | Integer seed, frame index and site flags in a 64-byte slot | Per-site floating-point offsets or coordinates in slots | Keeps engine state bit-exact; the solver derives everything else. |
