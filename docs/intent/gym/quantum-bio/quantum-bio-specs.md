# quantum-bio — EARS Specs (`NC-GYM-QUGB`)

Design: `quantum-bio-design.md`. Markers: `[x]` implemented, `[ ]` active gap, `[D]` deferred.

Status: **draft**. Every line is `[D]` until the design's Open Decisions are ruled. "[G1]" is arXiv:2602.02868 and "[G2]" is arXiv:2604.18604. "Tolerance" refers to the per-target tolerances in `quantum-bio-design.md` §6.

## Model

- [D] **NC-GYM-QUGB-001** — The harness shall model one tubulin dimer as the 8 tryptophan sites of PDB 1JFF (α W21, W346, W388, W407; β W21, W101, W344, W397, numbered Trp1–Trp8 in that order), each with a ¹Lₐ transition dipole of 6 D in the indole plane at 46.2° from the axis from the midpoint of CD2–CE2 to CD1, positioned at the indole ring centroid.
- [D] **NC-GYM-QUGB-002** — The harness shall build an assembly of `s` spirals (`1 <= s <= 100`) from `13 · s` dimers using the lattice construction recorded in `quantum-bio-design.md` §3, giving exactly `104 · s` sites (10,400 at `s = 100`).
- [D] **NC-GYM-QUGB-003** — The harness shall compute the single-excitation effective Hamiltonian `H_eff = H₀ + Δ − (i/2) G` from site positions, dipoles and `ν̃₀ = 1/280 nm`, and diagonal static disorder drawn from `U[−W/2, W/2]` with a recorded seed.
- [D] **NC-GYM-QUGB-004** — The harness shall compute the thermal quantum yield as `⟨Γ⟩_th / (⟨Γ⟩_th + Γ_nr)`, with `⟨Γ⟩_th` the Boltzmann-weighted mean of the collective radiative rates at the configured temperature and `Γ_nr` the single value calibrated so the ordered 1JFF dimer gives QY = 0.1425.
- [D] **NC-GYM-QUGB-005** — The harness shall store each dimer's per-site static-disorder offset, presence/removal/addition flags and MD frame index in a 64-byte `TubulinDimerSlot` (8 bytes per site) using integer fields only, and shall never store floating-point values, amplitudes or the density matrix in engine state.

## Phase 5 parity suite

- [D] **NC-GYM-QUGB-006** — For the single 8-site dimer, the parity suite shall evolve each of the five [G1] preparations (superradiant eigenstate, most subradiant eigenstate, maximally coherent uniform superposition, maximally mixed uniform state, and each single-site excitation Trp1–Trp8) under the [G1] Lindblad dynamics and match the [G1] `C_l1(t)` and `E_N(t)` curves within tolerance.
- [D] **NC-GYM-QUGB-007** — For the single 8-site dimer, the parity suite shall compute the trace-distance backflow `𝒩(k)` for the [G1] preparation pairs and match the published values within tolerance.
- [D] **NC-GYM-QUGB-008** — For the ordered 1JFF structure and for the regenerated 310 K MD ensemble (3,100 frames), the parity suite shall reproduce QY = 0.1425 (ordered) and QY = 0.1417 (random 10-spiral ensemble) within tolerance.
- [D] **NC-GYM-QUGB-009** — For every spiral count in the checkpoint set (`1 <= s <= 100`, `N = 104 · s`), the parity suite shall reproduce the [G2] Fig. 1 MD-ensemble QY plateau of ≈ 0.142 within tolerance.
- [D] **NC-GYM-QUGB-010** — For static disorder `W ∈ {0, 100, 200, 500, 1000} cm⁻¹`, the parity suite shall reproduce the [G2] Fig. 3 QY curves within tolerance.
- [D] **NC-GYM-QUGB-011** — The parity suite shall reproduce the [G2] perturbation results within tolerance: Trp3 (α388) removal ΔQY ≈ +3.5 %, and added-tryptophan binding-pocket quenching ΔQY = −1.6 % at 25 % and −8.9 % at 100 % modification.
