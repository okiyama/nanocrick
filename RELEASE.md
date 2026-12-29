# Releasing nanocrick 0.1.0

A release publishes the Rust crates `nanocrick-abi`, `nanocrick-core`, `nanocrick` (the facade) and
`nanocrick-datagen` to crates.io at one version, from one tagged commit of `main`
(`docs/intent/core/runtime/runtime-design.md` §6.2). `nanocrick-ingress` and `nanocrick-dst` join
the same release train when they are released; they are not part of 0.1.0. Every command below is
for Julian to run; none of them has been run yet.

## What 0.1 is and is not

**It is:**

- A Rust library for deterministic stream processing over fixed-width records: 128-byte records with
  a validated envelope, 64-byte keyed state slots indexed by entity, operator chains whose operators
  own disjoint slot bytes and can be split into one to three stages joined by bounded rings, dead
  letters with exact reason codes, and egress and dead letters written in input order.
- Crash-safe: state is committed at CHECKPOINT records into alternating A/B savepoint images checked
  by a SHA-256 Merkle tree, and a process killed with `kill -9` at any point resumes from the last
  committed epoch with byte-identical output.
- Usable for a program's own data: application layout ids (`0x80..=0xFF`) and profile ids
  (`0x8000..=0xFFFF`) carry a program's own payload and slot contents as opaque bytes, with typed
  little-endian accessors and `Pod` views (`SlotRef::get_*`/`set_*`/`update`,
  `WireRecord::payload_*`).
- Checked: the layout cross-check of the ABI (C11, Rust, and GnuCOBOL fixed and free form when
  `cobc` is installed), the topology matrix (partitions × batch sizes × ring capacities × ownership
  checks × native and C operators, on the fraud fixtures `G1`–`G3` and the application chain `A1`)
  and the `kill -9` crash harness, all green on the release commit. The deterministic simulation
  harness joins these gates with `nanocrick-dst`.

**It is not:**

- **Tuned.** Its measured throughput is recorded in `gym/fraud-velocity/RESULTS.md`; the hardware
  performance pass is designed but not built.
- **Portable everywhere.** The default `fs` feature (file sources and sinks, the A/B store, the
  threaded pipeline) needs a Unix target (it uses `std::os::unix`); it is developed and tested on
  Linux x86-64 (WSL2) only. Without `fs` the crates build for `wasm32-unknown-unknown` and other
  targets. Little-endian targets only. No minimum Rust version has been determined; it is built
  and tested with rustc 1.99.1.
- **Shown to survive a real loss of power.** `kill -9` is tested on real processes. For a loss of
  power the claim covers the two savepoint images on local ext4 with its journal, XFS, btrfs and
  F2FS, and rests on an assumed model of them that is tested in memory (state LLD §5.1). The names
  of the egress and dead-letter files are not covered.
- **Distributed or connected.** One process, file (or user-written) sources and sinks; no network,
  no broker connectors, no cluster. Parquet and JSONL ingress arrive with `nanocrick-ingress`.
- **Multi-language.** It is a Rust library. The copybooks and the C header define every byte of its
  files, so another language can read them, but no other language can run a pipeline.
- **Schema-managing.** Application ids are not registered: two programs that pick the same profile
  id can read each other's savepoints, and a profile's slot layout has no version of its own
  (change the layout, pick a new id). The Tier-2 wasm operator sandbox, the sparse key directory,
  record-emitting operators (ABI v2) and the windowed fraud rule are deferred.
- **Stable.** `0.x`: the next minor version may change the API. `nc-rust` (package `nc-cli`) is a
  reference and conformance CLI that runs only the built-in reference chains; it is not published.

## Decisions to make before publishing

1. **License.** The crates are `MIT OR Apache-2.0` (`LICENSE-MIT`, `LICENSE-APACHE` at the root,
   linked into each package; MIT copyright line "The nanocrick authors"). To choose otherwise, change
   `license` in the root `Cargo.toml` (`[workspace.package]`) and in
   `crates/nanocrick-datagen/Cargo.toml`, and the license files.
2. **Names.** `nanocrick`, `nanocrick-abi`, `nanocrick-core` and `nanocrick-datagen` were unused on
   crates.io on 2026-11-04; check again (`cargo search nanocrick`), together with
   `nanocrick-ingress` and `nanocrick-dst`, which a later release takes.
3. **Accounts.** A crates.io API token (`cargo login`). The GitHub repository `okiyama/nanocrick`
   already exists: it holds the pre-split monorepo `main` (`32d1403`), which this `main` descends
   from, so publishing it is a plain fast-forward push.

## Steps

1. **Merge.** Merge `cc/release` into `main` (fast-forward or merge commit, as `AGENTS.md`, Parallel
   Agent Sessions, describes), and in `~/projects/nanocrick-main` date the release in
   `CHANGELOG.md` (`## [0.1.0] - YYYY-MM-DD`) in a commit of its own.
2. **Gates on that commit.** Every gate of `AGENTS.md` (Parallel Agent Sessions and Environment),
   from the repository root, including the packaging check:

   ```sh
   cd ~/projects/nanocrick-main
   cargo test --workspace && cargo test -p nc-cli --features fault-inject
   cargo run -p nanocrick --example quickstart
   cargo test -p nc-conformance -p nc-layout             # GnuCOBOL leg needs cobc on PATH
   cargo test -p nc-gym-fraud
   rm -rf ~/.cargo/registry/src/-*/nanocrick-*          # earlier dry runs of 0.1.0 are cached
   cargo publish --workspace --dry-run --target-dir "$(mktemp -d)"
   ```

   The dry run packages and builds every published crate of the workspace against the others, in
   dependency order.
3. **Push to GitHub.**

   ```sh
   cd /mnt/c/Users/Julian/Projects/nanocrick     # the clone with the GitHub `origin`
   git fetch ~/projects/nanocrick main && git update-ref refs/heads/main FETCH_HEAD "$(git rev-parse main)"
   git fetch ~/projects/nanocrick tag polyglot-final
   git push origin main                          # fast-forward from 32d1403
   git push origin polyglot-final
   ```

   The ext4 git home `~/projects/nanocrick` has no remotes; the Windows clone mirrors its `main`
   (AGENTS.md) and carries the `origin` remote. Pushing `main` publishes the repository split: the
   trees of the applications that moved to their own repositories disappear from the tip but stay in
   the history. The tag `polyglot-final` names the last commit holding the retired runtimes
   (`docs/decisions/embeddable-rust-pivot.md`), so pushing it keeps that commit reachable on GitHub.

   `main` contains `1b89bff`, the revision `murmuration` and `quantum-bio` pin, so their pin is
   reachable on GitHub too.
4. **Tag.** One tag for the crates:

   ```sh
   git tag -a v0.1.0 -m "nanocrick 0.1.0"
   git push origin v0.1.0
   ```

5. **Publish**, in dependency order (`--workspace` orders the published crates and skips the
   packages marked `publish = false`):

   ```sh
   cd ~/projects/nanocrick-main
   rm -rf ~/.cargo/registry/src/-*/nanocrick-*
   cargo publish --workspace --target-dir "$(mktemp -d)"   # nanocrick-abi, nanocrick-core, nanocrick, nanocrick-datagen
   ```

   docs.rs builds the documentation on its own. Publishing cannot be undone (only yanked), so check
   the dry run's file lists first (`cargo package --list -p nanocrick`). The fresh target directory
   and the removed extractions matter: cargo treats a packaged crate of an unchanged version as
   immutable, so it would otherwise verify against the packages of an earlier dry run.
6. **Mirror.** Update the Windows checkout's `main` as `AGENTS.md` describes.

## Moving the consumers to 0.1.0

`murmuration` and `quantum-bio` pin `1b89bff` and keep building there until they move. Moving is a
commit in each consumer's own repository, made from that repository's session:

1. In `murmuration/zoo/sim/Cargo.toml`, name the renamed packages and the new revision (the library
   names, and so the code, are unchanged):

   ```toml
   nc-abi = { package = "nanocrick-abi", git = "https://github.com/okiyama/nanocrick", rev = "<release commit>" }
   nc-core = { package = "nanocrick-core", git = "https://github.com/okiyama/nanocrick", rev = "<release commit>", default-features = false }
   nc-datagen = { package = "nanocrick-datagen", git = "https://github.com/okiyama/nanocrick", rev = "<release commit>" }
   ```

   and the same three lines, with `nc-core`'s `default-features = false` left out, in
   `quantum-bio/gym/quantum-bio/Cargo.toml`. Once the crates are published,
   `nc-abi = { package = "nanocrick-abi", version = "0.1" }` (and likewise) replaces the git source.
   Feature references such as `native = ["nc-core/fs"]` keep working, because they name the
   dependency key.
2. Build: cargo re-resolves the three changed lines and rewrites `Cargo.lock` (commit it with the
   bump; `cargo update -p nanocrick-abi` does not apply yet, since the old lock names the old
   packages). Then run the consumer's own gates. The catalogue layouts and profiles, host
   validation, record forms, the state table, savepoint images, the A/B store and
   `verify`/`export` behave as at `1b89bff` for every input a consumer gives them. Two changes are
   visible: `PipelineBuilder::build` returns `NC-E-USAGE` for a layout or profile id outside the
   catalogue and application ranges, which does not apply to layout 3, profile 2 or profile 4; and
   the savepoint header carries `slab_write_offset` at bytes `104..111`, which a reader at
   `1b89bff` verifies as zero, so a savepoint committed with an ingress sidecar fails validation in
   a consumer that has not moved, while a savepoint committed without one is byte-identical.
3. Co-development against a library worktree patches the package names
   (`[patch."<source>"] nanocrick-abi = { path = "…/crates/nanocrick-abi" }`, `AGENTS.md`,
   Downstream Repositories); a consumer still pinned to `1b89bff` moves its pin first.
