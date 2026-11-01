---
node: gym/quantum-bio
---

# Decision: Bulk-tube solver for scale beyond the published assemblies

## Context

`gym/quantum-bio/` reproduces the thermal quantum yield of [G2] for open assemblies of 1 to 100 spirals (`quantum-bio-design.md` §2, §6). The quantity is a Boltzmann-weighted average over all `N = 104·s` eigenvalues of the complex-symmetric `H_eff`, and the harness computes them by a dense complex-orthogonal Householder reduction to tridiagonal form, which costs `O(N³)` time and holds one `N × N` double-precision complex matrix (`16 N²` bytes) on the device that reduces it (§9). The questions a larger tube answers are whether the yield saturates and how the superradiant enhancement `η_SR` grows once the tube is longer than several optical wavelengths; both need tubes of thousands of spirals, not hundreds.

The harness runs on one workstation: an RTX 3080 with 12 GB of memory and a WSL2 host that sees 15 GB of RAM. The dense matrix is 1.7 GB at `s = 100` and 6.9 GB at `s = 200`; at `s = 300` it is 15.6 GB and fits neither device. The measured GPU reduction takes 34 s at `s = 100`, and the cubic law puts `s = 300` near twenty minutes and `s = 400` near three quarters of an hour. The decision is which instrument reaches thousands of spirals on this machine while the published-scale parity stays the anchor for anything it reports. A wrong choice gives either results that cannot be tied back to the published model or a solver that does not run on the box.

## Decision Elements

**Gates**

- **G1, eigenvalue agreement (inherited from NC-GYM-QUGB-022).** Two reductions of the same matrix must agree within `10⁻⁷` of the largest `|λ_j|`. A method whose own rounding exceeds that is out.
- **G2, the full spectrum (doc-local).** The thermal average weights each eigenvalue by `Γ_j e^{−βE_j}` with `E_j = Re λ_j` and `Γ_j = −2 Im λ_j`. That weight is not an analytic function of `λ_j`, so no trace, resolvent or time-propagation functional of `H_eff` yields it; every eigenvalue is needed. A method that computes part of the spectrum, or an analytic functional of it, is out.
- **G3, self-contained build (inherited from the HLD and the dependency rules).** The solver builds and runs from the repository with the allowed numerics stack (`nalgebra`, `ndarray`, `num-complex`, and CuPy inside the `nc-md` environment for the out-of-band worker). An external GPU eigensolver library is out.

**Weighted criteria**

- **C1, reach in `s` on the local machine** — major. The purpose of the change.
- **C2, fidelity to the finite open tube** — major. It turns on the segment's guiding rule, *parity before scale* (`quantum-bio-design.md` §1): a result at a new scale must be anchored to the model whose published results the harness reproduces.
- **C3, wall time per run at the new scale** — moderate. Runs that take hours cannot be part of any suite.
- **C4, static disorder and MD-frame geometry** — moderate. The published ensembles (§5a) must remain expressible at scale.
- **C5, implementation size and risk** — moderate. New CUDA kernels and new numerical algorithms carry validation cost that the parity suite then has to absorb.

## Options in the Domain

### A. Dense open solver, packed and out-of-core

**Description.** Keep the open-tube model and the Householder reduction. Store one triangle of the complex-symmetric matrix (`8 N²` bytes), form `H_eff` tile by tile from the site list instead of through separate `Δ` and `G` matrices, and replace the one-reflector-at-a-time reduction with a blocked two-stage scheme: dense to band on the GPU, with tiles staged from pinned host memory when the matrix exceeds the GPU, then band to tridiagonal on the CPU. Packed storage fits `N ≈ 35,000` (`s ≈ 330`) in 12 GB; host staging moves the bound to the 15 GB of RAM, about `s = 400`.

**Analysis.**
- G1: **passes** (double precision throughout).
- G2: **passes** (full spectrum).
- G3: **passes** (hand-written kernels in the existing worker).
- C1: **weak** — `s ≤ 400`, a factor of four over the published range.
- C2: **strong** — the same model, so every existing parity target is a regression test.
- C3: **weak** — cubic: tens of minutes at `s = 300`, about an hour at `s = 400`; the CPU path, which NC-GYM-QUGB-017 requires, takes many hours.
- C4: **strong** — any geometry and any disorder, as today.
- C5: **weak** — a blocked two-stage reduction with host staging is a substantial new kernel set, validated only against itself at sizes the current solver cannot reach.

**Summary.** The exact finite tube, four times larger, at cubic cost and considerable kernel work.

### B. Bulk tube: periodic closure solved through its supercell blocks

**Description.** Close the assembly along the protofilament axis with period `8.0 nm·s`, each pair interacting through its minimum image (ties averaged). The closed tube is invariant under translation by one supercell of `p` spirals, so `H_eff` is block-circulant with `B = 104·p` blocks and `B_{M−d} = B_dᵀ`. A real orthogonal cosine/sine transform over the supercell index splits it into complex-symmetric blocks of order `B` (`q = 0`, and `q = π` for even `M`) and `2B` (one per pair `±q_k`), each reduced by the existing CPU or GPU path. The ordered tube uses `p = 1`: blocks of order 104 at `q = 0` and `q = π` and of order 208 for every other `q`; disorder and MD frames enter through a supercell of `p` spirals configured exactly as an open assembly of `p` spirals, repeated `M` times. The open solver, streaming rows to the reducing device so that the host holds no `N × N` array, remains the anchor up to `s = 200`, and the two are tied together by convergence checks (`quantum-bio-design.md` §6.2).

**Demonstration.** An ordered tube of 10,000 spirals (1,040,000 sites) is 5,000 blocks of order 208 and one list of a million eigenvalues; it never holds a matrix larger than `208 × 208`.

**Analysis.**
- G1: **passes** (the same reductions, block by block).
- G2: **passes** (every eigenvalue, pooled over the blocks).
- G3: **passes** (block assembly and a real transform in Rust; no new dependency).
- C1: **strong** — memory is constant in `M` and time linear in `M`; `s` is bounded only by the pooled eigenvalue list.
- C2: **partial** — a tube without ends is a different model from the published finite tube. The open curve measured up to `s = 100` follows `QY_∞ − C/s` with `C ≈ 0.011`, an end effect, so the two models should converge together; the §6.2 checks make that a tested statement rather than an assumption, and bulk results are reported as bulk results.
- C3: **strong** — the ordered tube at `s = 10,000` is seconds of block reductions on the CPU.
- C4: **partial** — disorder and MD frames are periodic with the supercell, an artificial correlation declared in the model; `p` becomes a convergence parameter that every disordered bulk result must report, and supercells of `p ≥ 10` spirals send their blocks to the GPU worker.
- C5: **partial** — new block assembly, the transform and the pooling, all testable against the dense bulk matrix at small `s`; no new kernel.

**Summary.** Unbounded reach and constant memory in exchange for a declared change of model, the ends.

### C. Single precision in the GPU worker

**Description.** Run the existing worker in complex single precision, optionally with packed storage (`4 N²` to `8 N²` bytes), so that `s = 400` fits the GPU without new algorithms. Validate the yield against the double-precision result at `s ≤ 100`.

**Analysis.**
- G1: **eliminated** — a single-precision reduction over `O(N³)` operations carries rounding of order `10⁻⁷` per step, so its eigenvalues cannot meet the `10⁻⁷` agreement the suite requires between reductions.
- G2, G3: **pass**.
- C1: **partial** (`s ≤ 400`); C2: **strong**; C3: **weak** (cubic); C4: **strong**; C5: **strong** (a type change).

**Summary.** The cheapest change, ruled out by the agreement bar before any reach question arises.

### D. Partial-spectrum and functional methods

**Description.** Compute only what the yield needs: Krylov or contour-integration eigensolvers for eigenvalues in a window, stochastic trace estimates of `Tr f(H_eff)`, or time propagation of a thermal state with a matrix-free `O(N²)` or `O(N log N)` product.

**Analysis.**
- G2: **eliminated** — the Boltzmann weight is not analytic in `λ_j`, so no `Tr f(H_eff)` or propagation reproduces it, and windowing the complex plane into `O(N)` contours restores cubic total cost.
- G1, G3: **pass**; C1: **strong** in memory; C5: **weak**.

**Summary.** Attractive for Hermitian problems; the thermal weight of a non-Hermitian spectrum closes the door.

### E. Hierarchical (HSS) eigensolvers

**Description.** Compress the far-field dipole blocks between well-separated spirals, which are numerically low-rank, into a hierarchically semiseparable matrix, and apply a structured eigensolver with cost near `O(N²)`.

**Analysis.**
- G1, G2, G3: **pass** in principle.
- C1: **strong**; C2: **strong**; C3: **partial**.
- C5: **weak** — structured eigensolvers exist for real symmetric and Hermitian matrices; none for complex-symmetric matrices is available to build on, so this is a research project rather than an implementation.

**Summary.** The exact finite tube at near-quadratic cost, if the algorithm existed.

## Selection

**B, the bulk tube, with the host-memory part of A folded in.** B is the only option that is strong on C1 and C3 at once, passes every gate, and adds no kernel. Its weakness, C2, is answered structurally rather than argued away: the open solver stays the model of record and is extended to `s = 200` by streaming `H_eff` to the reducing device, which is the part of A that costs nothing and changes no result; the bulk tube is declared a second model variant in `quantum-bio-design.md` §5; and NC-GYM-QUGB-024…026 require the bulk solver to agree with a direct construction of its own matrix, to be independent of the supercell cut, and to converge to the open tube across `s = 10 … 200`. The decision therefore turns *with* the guiding rule *parity before scale* — a bulk result is never quoted as a finite-tube result, and the finite tube remains checked at every scale the machine reaches — and *against* the strictest reading of it, under which only the finite tube is the model and no larger scale exists until the dense solver reaches it.

The rest of A, the packed two-stage out-of-core reduction, is the route if finite open tubes beyond 200 spirals become a deliverable in their own right; the LLD records it among the rejected alternatives. C fails G1 and is rejected. D fails G2. E is not pursued.

**What this forecloses.** Results for disordered or MD-frame tubes at scale are periodic-supercell results; the artificial period `8.0 nm·p` is part of the model and `p` must be reported with every such value. Finite-tube properties that live at the ends themselves (end-localized modes, the end effect's own magnitude beyond `s = 200`) are out of reach of the bulk solver by construction.

**What this obligates.** NC-GYM-QUGB-002 gives the open range `1 <= s <= 200`; NC-GYM-QUGB-017 and -022 cover the new nightly sizes and the bulk blocks; NC-GYM-QUGB-023…029 define the bulk tube, its decomposition, the cross-checks and the streaming build. The §6.2 table records the measured bulk values, and any disordered bulk result must come with its convergence in `p`.
