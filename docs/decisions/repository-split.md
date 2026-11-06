---
node: high-level-design
---

# Decision: The library in its own repository; applications pin a revision of it

## Context

`nanocrick` is the stream-processing and state library (`libraries/`, `NC-CORE`) together with the namespaces that measure and prove it: the fraud benchmark (`gym/fraud-velocity/`) and the cross-runtime handshake (`museum/handshake/`). Two applications were built on the library inside the same repository: the murmuration exhibit (`zoo/`, `NC-ZOO`: a flocking simulation compiled natively and for `wasm32`, rendered by the vendored shallot WebGPU engine) and the tryptophan-network parity harness (`gym/quantum-bio/`, `NC-GYM-QUGB`: floating-point quantum-yield numerics over molecular-dynamics fixtures). Each of the three was worked by its own agent sessions, and sharing one repository cost all of them:

- **One `main`, one HLD and one `AGENTS.md` for three lanes.** Every lane edited the same root documents and every merge had to reconcile rows only one lane cared about. The library's HLD carried exemptions from its own rules, floating-point numerics and a browser presentation host, that only the applications needed.
- **Cross-lane breakage.** The applications depended on the library by path, so library work reached them the moment it merged; in the other direction, an application merge (`01088c3`) left a library test (`nc-abi/tests/layout.rs`) uncompilable until `064a3c6` repaired it.
- **Shared build output and disk pressure.** Every lane's worktrees grew their own Rust `target/` directories next to engine checkouts and MD data; the host drive filled and WSL crashed.
- **Three cadences and toolchains.** The library advances through conformance milestones over Rust, Go, Elixir/OTP, GnuCOBOL and strace; the exhibit through visual rounds in Rust for `wasm32`, TypeScript and bun; the harness through numerical research with a conda MD stack and GPU runs of hours. Their gates share nothing but the library's crates.

The question is how to give each project its own lane while the applications keep using the library's crates and the ABI keeps one canonical home.

## Decision Elements

**Gates**

- **G1, one canonical ABI.** The copybooks and `nanocrick_abi.h` live in exactly one repository, and no consumer holds a copy that can drift.
- **G2, stable references.** Every EARS ID, `@spec` annotation, doc path and committed fixture digest stays valid.

**Weighted criteria**

- **C1, lane isolation** — major. A change in one project reaches another project's `main` only when that project takes it.
- **C2, history** — moderate. Each project keeps the history of its own files, and the library keeps all of its own.
- **C3, day-to-day cost** — moderate. Building, merging and co-developing the library with a consumer stay simple.

## Options

### A. One repository with stricter lanes

Per-lane gate lists, HLD sections and merge rules in the existing repository. **G1, G2: pass. C1: weak** — the lanes still share `main` and path dependencies, so a library change reaches a consumer as soon as it merges, which is how the breakage above happened. **C2: strong. C3: partial** — the target-directory and disk pressure stay.

### B. The library as a git submodule of each consumer

**G1, G2: pass. C1: strong** — the submodule pins a commit. **C2: strong. C3: weak** — a second checkout of the library inside every consumer clone and worktree, with its own `target/` and its nested `lid` submodule, kept in step by hand; Cargo would still build it by path, so nothing stops a consumer from editing it in place.

### C. The library copied into each consumer with `git subtree`

**G1: eliminated** — every consumer holds an editable copy of the ABI, and every fix has to be merged back across repositories.

### D. Three repositories; consumers pin a library revision

The library keeps this repository and its whole history. Each application moves to a repository of its own whose history is filtered to the application's paths, with paths and EARS prefixes unchanged, and depends on `nc-abi`, `nc-core` and `nc-datagen` through a git dependency at a pinned commit. **G1: pass** — the ABI stays here. **G2: pass** — paths and prefixes are kept. **C1: strong** — a consumer sees a library change only when it moves its pin. **C2: strong. C3: strong** — Cargo fetches the pinned crates, and co-development uses an uncommitted local `[patch]` override.

## Selection

**D.** It is the only option that isolates the lanes without putting a second checkout of the library inside every consumer.

**Ownership.** The copybooks and `nanocrick_abi.h` stay canonical here for every record, slot and event, including the ones only a consumer uses. Profile 2 `ENTITY`, layout 3 `ECS_COMMAND` and `NC-AUDIO-EVENT` are owned semantically by `NC-ZOO` (murmuration), and profile 4 `TUBULIN_DIMER` by `NC-GYM-QUGB` (quantum-bio). A change to any of them is a library change first, then a pin bump in the owning repository.

**What this obligates here.** The library's own tests check every library requirement, including those an application used to exercise (`NC-CORE-STATE-050`, the `wasm32` build of `nc-core` without its `fs` feature, is checked by `nc-core/tests/wasm_build.rs`). A commit that changes the ABI or the public API of `nc-abi`, `nc-core` or `nc-datagen` says so in its message, and in the changelog once there is one. A commit that a consumer pins stays reachable from a branch. When the library is published at `https://github.com/okiyama/nanocrick`, each consumer changes one URL per dependency (and, from `0.1.0`, names the published package in it: `nc-abi = { package = "nanocrick-abi", … }`). `AGENTS.md` (Downstream Repositories) states these rules for every session.

**What this forecloses.** One commit can no longer change the library and an application together: the library change lands first, and the application takes it by moving its pin.

## Provenance

- **Source**: the monorepo's `main` at commit `32d1403`, split on 2026-11-04.
- **This repository** is the monorepo itself and keeps its history. Commit `1b89bff` removes `zoo/`, the `shallot` submodule, `gym/quantum-bio/`, `docs/intent/zoo/` and `docs/intent/gym/quantum-bio/`; it is the first revision the consumers pin.
- **murmuration** was filtered with `git filter-branch` to `zoo/`, `docs/intent/zoo/`, `shallot`, `lid` and `.gitmodules`; **quantum-bio** to `gym/quantum-bio/`, `docs/intent/gym/quantum-bio/`, `lid` and `.gitmodules`.
- **Kept on purpose**: the consumers keep their monorepo paths (`zoo/…`, `gym/quantum-bio/…`) and the `NC-ZOO` and `NC-GYM-QUGB` prefixes, so nothing that cites them changes. Flattening those paths is a possible later cleanup in those repositories.
