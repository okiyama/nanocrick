---
node: high-level-design
---

# Decision: Release the Rust crates; keep Go and Elixir as unreleased reference runtimes

## Context

nanocrick has three host runtimes, `nc-rust`, `nc-go` and `nc-elixir`, that pass one conformance matrix, one crash harness and one cross-runtime handshake: for the catalogue layouts and profiles (the ones the copybooks define, `abi-design.md` §7–§8) they write byte-identical egress, dead letters and savepoint exports, and a run can stop in one runtime and continue in another. Releasing a runtime means packaging it as a library that programs outside this repository depend on, at a version a release tag names; the first release is version `0.1.0`.

Julian, 2026-11-04: "I was pretty happy with nanocrick conceptually but it never got packaged into a proper, usable library. I think that getting nanocrick released would be ONE of MANY things we should focus on." And, on the scope of the first release: "We should focus in on just Rust for now, if it gets purchase, we can release for other languages."

A released runtime needs a package with versioned, documented API, a publishing procedure, and every later feature implemented and kept conformant in it. The question is which runtimes the first release covers, and what happens to the others.

## Decision Elements

**Gates**

- **G1, the byte-identity evidence stays.** The record and savepoint formats are claimed to be byte-identical across languages; whatever is chosen must leave a check that proves it for the formats that ship.

**Weighted criteria**

- **C1, cost of the first release** — major. The work to package, document and publish `0.1.0`.
- **C2, cost of every later feature** — major. How many implementations a new feature needs before it ships, and what keeping the other runtimes working costs.
- **C3, option to release another language later** — moderate. How much work a later Go or Elixir release would start from.

## Options

### A. Release all three runtimes

A crate, a Go module and a Hex package at `0.1.0`. **G1: pass. C1: weak** — three packaging and publishing procedures, three public APIs to document. **C2: weak** — every feature, starting with the application layouts and profiles of `0.1.0` (record payloads and slot contents that a program defines itself), lands three times before it ships. **C3: strong.**

### B. Release Rust; archive Go and Elixir

Delete `nc-go` and `nc-elixir` from the tree, leaving them reachable from an archive tag. **G1: fails** — the conformance matrix, the handshake and the layout check lose every second and third language, so the cross-language claim of the formats would rest on nothing. **C1, C2: strong. C3: weak** — a revival re-ports every feature added meanwhile and rebuilds the checks.

### C. Release Rust; keep Go and Elixir as unreleased reference runtimes

Publish the Rust crates. `nc-go` and `nc-elixir` stay in the tree, unreleased, and keep passing every existing gate on the catalogue layouts and profiles; new features land in Rust first, with their Go and Elixir requirements deferred (`[D]`). **G1: pass** — the existing checks keep proving the catalogue formats across three languages. **C1: strong** — one package. **C2: moderate** — one implementation per feature, plus a Go and an Elixir build and test run on every change, and a port whenever a change touches a catalogue format they implement. **C3: moderate** — a later release starts from runtimes that still pass every catalogue check and implements the deferred rows.

## Selection

**C.** It ships one package now without giving up the evidence that the formats are language-neutral.

**What this obligates.** A release publishes the Rust crates (`nanocrick`, `nanocrick-abi`, `nanocrick-core`, `nanocrick-datagen`; runtime LLD §6.4). `nc-go` and `nc-elixir` keep their code and their gates in `AGENTS.md` (`go test`, `mix test`, and the conformance runner, layout check and handshake cells that run them): every `NC-CORE` requirement that names `nc-go` or `nc-elixir` is either checked by those gates or marked `[D]`. A feature's Go and Elixir requirements are written as `[D]` rows giving the reason (for the application layouts and profiles: "unreleased reference runtimes; the extension point lands in Rust first"), never left out, so a later release finds the gap in the specs. The README and the release procedure present nanocrick as a Rust crate.

**What this forecloses.** Go and Elixir programs cannot depend on a released nanocrick package, and the newest features (application layouts and profiles first) exist only in Rust until a release of another language is decided.
