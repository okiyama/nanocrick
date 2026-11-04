---
node: high-level-design
---

# Decision: Release the Rust crates; keep Go and Elixir as unreleased reference runtimes

## Context

nanocrick has three host runtimes, `nc-rust`, `nc-go` and `nc-elixir`, that pass one conformance matrix, one crash harness and one cross-runtime handshake: for the built-in layouts they write byte-identical egress, dead letters and savepoint exports, and a run can stop in one runtime and continue in another. None of them had been packaged as a library that people outside this repository can depend on.

Julian, 2026-11-04: "I was pretty happy with nanocrick conceptually but it never got packaged into a proper, usable library. I think that getting nanocrick released would be ONE of MANY things we should focus on." And, on the scope of the first release: "We should focus in on just Rust for now, if it gets purchase, we can release for other languages."

Releasing a runtime means a package with versioned, documented API, a publishing procedure, and every later feature implemented and kept conformant in it. The question is which runtimes the first release covers, and what happens to the others.

## Decision Elements

**Gates**

- **G1, the byte-identity evidence stays.** The record and savepoint formats are claimed to be byte-identical across languages; whatever is chosen must leave a check that proves it for the formats that ship.
- **G2, no shipped divergence.** No released package may behave differently from another on the same input.

**Weighted criteria**

- **C1, cost of the first release** — major. The work between today and a usable 0.1.
- **C2, cost of every later feature** — major. How many implementations a new feature needs before it ships.
- **C3, option to release another language later** — moderate. How much work a later Go or Elixir release would start from.

## Options

### A. Release all three runtimes

A crate, a Go module and a Hex package at 0.1. **G1, G2: pass. C1: weak** — three packaging and publishing procedures, three public APIs to document. **C2: weak** — every feature, starting with the application layouts and profiles of 0.1, lands three times before it ships. **C3: strong.**

### B. Release Rust; archive Go and Elixir

Delete `nc-go` and `nc-elixir` from the tree, leaving them reachable from an archive tag. **G1: fails** — the conformance matrix, the handshake and the layout check lose every second and third language, so the cross-language claim of the formats would rest on nothing. **C1, C2: strong. C3: weak** — a revival re-ports every feature added meanwhile and rebuilds the checks.

### C. Release Rust; keep Go and Elixir as unreleased reference runtimes

Publish the Rust crates. `nc-go` and `nc-elixir` stay in the tree, unreleased, and keep passing every existing gate on the built-in layouts; new features land in Rust first, with their Go and Elixir requirements deferred (`[D]`). **G1: pass** — the existing checks keep proving the built-in formats across three languages. **G2: pass** — one package is released. **C1, C2: strong** — one package, one implementation per feature. **C3: moderate** — a later release starts from runtimes that still pass every built-in check and implements the deferred rows.

## Selection

**C.** It ships one package now without giving up the evidence that the formats are language-neutral.

**What this obligates.** The released form of nanocrick is the Rust crates (`nanocrick`, `nanocrick-abi`, `nanocrick-core`, `nanocrick-datagen`; runtime LLD §6.4). `nc-go` and `nc-elixir` keep their code and their gates in `AGENTS.md`, and they stay green on the built-in layouts and profiles. A feature's Go and Elixir requirements are written as `[D]` rows with the reason "unreleased reference runtimes; the extension point lands in Rust first" (or the feature's own wording of it), never left out, so a later release finds the gap in the specs. The README and the release procedure present nanocrick as a Rust crate.

**What this forecloses.** Go and Elixir programs cannot depend on a released nanocrick package, and the newest features (application layouts and profiles first) exist only in Rust until a release of another language is decided.
