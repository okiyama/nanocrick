# quantum-bio — EARS Specs (`NC-GYM-QUGB`)

Design: `quantum-bio-design.md`. Markers: `[x]` implemented, `[ ]` active gap, `[D]` deferred.

"[G1]" is arXiv:2602.02868 and "[G2]" is arXiv:2604.18604. Digitized reference curves and integrals are the CSV files in `gym/quantum-bio/reference/` (`quantum-bio-design.md` §6).

## Model

- [ ] **NC-GYM-QUGB-001** — The quantum-bio harness shall model one tubulin dimer as the 8 tryptophan sites of PDB 1JFF numbered Trp1–Trp8 as α21, α346, α388, α407, β21, β103, β346, β407, each positioned at its indole ring centroid with a 6 D transition dipole in the indole plane rotated 46.2° from the CD2–CE2-midpoint → CD1 axis toward NE1.
- [ ] **NC-GYM-QUGB-002** — The quantum-bio harness shall build an assembly of `s` spirals (`1 <= s <= 100`) from `13·s` dimers using the transformation sequence of `quantum-bio-design.md` §4 (−55.38° about the long axis, 11.7° about the β-Trp346 CD2 → CE2 bond axis through CD2, translation 11.2 nm `y` and 0.3 nm `z`, per-dimer 27.69° about `x` with 0.9 nm along `x`, 8.0 nm between spirals), giving exactly `104·s` sites.
- [ ] **NC-GYM-QUGB-003** — The quantum-bio harness shall compute the single-excitation effective Hamiltonian `H_eff = H₀ + Δ − (i/2) G` from site positions, dipoles and `λ₀ = 280 nm`, with diagonal static disorder `ε_n = W · (u_n − 1/2)` drawn from each dimer's `disorder_seed` as defined in `quantum-bio-design.md` §8.
- [ ] **NC-GYM-QUGB-004** — The quantum-bio harness shall compute the thermal quantum yield as `⟨Γ⟩_th / (⟨Γ⟩_th + Γ_nr)` at 310 K, using a single-site radiative rate γ derived from `|μ| = 6 D` and `λ₀ = 280 nm` and a single `Γ_nr` calibrated so that the ordered 1JFF dimer gives QY = 0.1425.
- [ ] **NC-GYM-QUGB-005** — The quantum-bio harness shall store each dimer's configuration in a 64-byte `TubulinDimerSlot` holding only integer fields (`disorder_seed`, `frame_index`, eight per-site flag bytes, zero reserved bytes), and shall never write floating-point values, amplitudes, Hamiltonians or density matrices to engine state or savepoint files.

## Phase 5 parity suite

- [ ] **NC-GYM-QUGB-006** — For the 8-site dimer and each of the five [G1] preparations (superradiant eigenstate, most subradiant eigenstate, maximally coherent uniform superposition, maximally mixed uniform state, and each single-site excitation Trp1–Trp8), the parity suite shall match every digitized [G1] `C_l1(t)` and `E_N(t)` point over the 0–5 ns and 0–80 ns windows within ±5 % relative error or ±0.005 absolute, whichever is looser.
- [ ] **NC-GYM-QUGB-007** — For the one-spiral network with neighbor indices `k = 2…13`, the parity suite shall find at least one interval of increase (a revival) in every trace distance `D_k(t)` and shall match every published integrated backflow `𝒩(k)` within ±10 % relative error.
- [ ] **NC-GYM-QUGB-008** — For the random 10-spiral assembly over the 3,100-frame 310 K MD ensemble read from the `gym/quantum-bio/reference/md-frames/` fixtures, the parity suite shall reproduce QY = 0.1417 within ±0.002 absolute.
- [ ] **NC-GYM-QUGB-009** — For every spiral count `s` in `{1, 5, 10, 20, 30, 40, 50, 60, 70, 80, 90, 100}` (`N = 104·s` sites) over the MD ensemble read from the `gym/quantum-bio/reference/md-frames/` fixtures, the parity suite shall reproduce the [G2] Fig. 1 QY plateau of 0.142 within ±0.002 absolute.
- [ ] **NC-GYM-QUGB-010** — For static disorder `W ∈ {0, 100, 200, 500, 1000} cm⁻¹`, the parity suite shall match every digitized [G2] Fig. 3 QY point within ±0.002 absolute.
- [ ] **NC-GYM-QUGB-011** — The parity suite shall reproduce the [G2] network perturbations: Trp3 (α388) removal giving ΔQY = +3.5 % within ±0.5 percentage points, and added-tryptophan binding-pocket modification giving ΔQY = −1.6 % at 25 % and −8.9 % at 100 % modification, each within ±1.0 percentage point.
