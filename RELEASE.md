# Releasing nanocrick 0.1.0

A release publishes the Rust crates `nanocrick-abi`, `nanocrick-core`, `nanocrick` (the facade) and
`nanocrick-datagen` to crates.io at one version, from one tagged commit of `main`
(`docs/intent/libraries/runtime/runtime-design.md` §6.4). The Go and Elixir runtimes are not
released (`docs/decisions/rust-first-release.md`). Every command below is for Julian to run; none of
them has been run yet.

## What 0.1 is and is not

**It is:**

- A Rust library for deterministic stream processing over fixed-width records: 128-byte records with
  a validated envelope, 64-byte keyed state slots, operator chains whose operators own disjoint slot
  bytes and can be split into one to three stages joined by bounded rings, dead letters with exact
  reason codes, and egress and dead letters written in input order.
- Crash-safe: state is committed at CHECKPOINT records into alternating A/B savepoint files checked
  by a SHA-256 Merkle tree, and a process killed with `kill -9` at any point resumes from the last
  committed epoch with byte-identical output.
- Usable for a program's own data: application layout ids (`0x80..=0xFF`) and profile ids
  (`0x8000..=0xFFFF`) carry a program's own payload and slot contents as opaque bytes, with typed
  little-endian accessors and `Pod` views (`SlotRef::get_*`/`set_*`/`update`,
  `WireRecord::payload_*`).
- Checked: a 480-cell conformance matrix (topologies × batch sizes × ring capacities × ownership
  checks, including the application chain `A1` in native and C operators), a `kill -9` crash
  harness, a six-way layout check of the ABI (C, GnuCOBOL fixed and free, Rust, Go, Elixir), and a
  cross-runtime savepoint handshake, all green on the release commit.

**It is not:**

- **Tuned.** It measures roughly one million records per second per pipeline on the development
  machine before any optimization (`gym/fraud-velocity/RESULTS.md`); the hardware performance pass
  (M5) is designed but not built.
- **Portable everywhere.** The default `fs` feature (file sources and sinks, the A/B store, the
  threaded pipeline) needs a Unix target (it uses `std::os::unix`); it is developed and tested on
  Linux x86-64 (WSL2) only. Without `fs` the crates build for `wasm32-unknown-unknown` and other
  targets. Little-endian targets only. No minimum Rust version has been determined; it is built
  and tested with rustc 1.99.1.
- **Distributed or connected.** One process, file (or user-written) sources and sinks; no network,
  no broker connectors, no cluster.
- **Polyglot as a package.** The Go and Elixir runtimes stay in the repository as unreleased
  reference runtimes; they do not implement application layouts and profiles.
- **Schema-managing.** Application ids are not registered: two programs that pick the same profile
  id can read each other's savepoints, and a profile's slot layout has no version of its own
  (change the layout, pick a new id). The Tier-2 wasm operator sandbox, the sparse key directory,
  record-emitting operators (ABI v2) and the windowed fraud rule are deferred.
- **Stable.** `0.x`: the next minor version may change the API. `nc-rust` (package `nc-cli`) is a
  reference and conformance CLI that runs only the built-in reference chains; it is not published.

## Decisions to make before publishing

1. **License.** The crates are `MIT OR Apache-2.0` (`LICENSE-MIT`, `LICENSE-APACHE` at the root,
   linked into each package; MIT copyright line "The nanocrick authors"). To choose otherwise, change
   `license` in `libraries/runtimes/nc-rust/Cargo.toml` (`[workspace.package]`) and
   `libraries/conformance/datagen/Cargo.toml`, and the license files.
2. **Names.** `nanocrick`, `nanocrick-abi`, `nanocrick-core` and `nanocrick-datagen` were unused on
   crates.io on 2026-11-04; check again (`cargo search nanocrick`).
3. **Accounts.** A crates.io API token (`cargo login`). The GitHub repository `okiyama/nanocrick`
   already exists: it holds the pre-split monorepo `main` (`32d1403`), which this `main` descends
   from, so publishing it is a plain fast-forward push.

## Steps

1. **Merge.** Merge `cc/release` into `main` (fast-forward or merge commit, as `AGENTS.md`, Parallel
   Agent Sessions, describes), and in `~/projects/nanocrick-main` date the release in
   `CHANGELOG.md` (`## [0.1.0] - YYYY-MM-DD`) in a commit of its own.
2. **Gates on that commit.** Every library gate of `AGENTS.md` (Parallel Agent Sessions and
   Environment), including the packaging checks:

   ```sh
   cd ~/projects/nanocrick-main/libraries/runtimes/nc-rust
   cargo test && cargo test -p nc-cli --features fault-inject
   cargo run -p nanocrick --example quickstart
   rm -rf ~/.cargo/registry/src/-*/nanocrick-*          # earlier dry runs of 0.1.0 are cached
   cargo publish --workspace --dry-run --target-dir "$(mktemp -d)"
   cd ../../conformance/datagen
   cargo test
   cargo package --config 'patch.crates-io.nanocrick-abi.path="../../runtimes/nc-rust/nc-abi"'
   ```

   plus `cargo test` in `libraries/conformance/{layout,runner}` (the runner with `NC_GO_BIN`,
   `NC_GO_FAULT_BIN`, `NC_ELIXIR_BIN`, `NC_ELIXIR_FAULT_BIN`), `go test ./...`, `mix test`,
   `gym/fraud-velocity` and `museum/handshake` (`cargo test` and `./verify_handshake.sh`).
3. **Push to GitHub.**

   ```sh
   cd /mnt/c/Users/Julian/Projects/nanocrick     # the clone with the GitHub `origin`
   git fetch ~/projects/nanocrick main && git update-ref refs/heads/main FETCH_HEAD "$(git rev-parse main)"
   git push origin main                          # fast-forward from 32d1403
   ```

   The ext4 git home `~/projects/nanocrick` has no remotes; the Windows clone mirrors its `main`
   (AGENTS.md) and carries the `origin` remote. Pushing `main` publishes the split: `zoo/` and
   `gym/quantum-bio/` disappear from the tip but stay in the history.

   `main` contains `1b89bff`, the revision `murmuration` and `quantum-bio` pin, so their pin is
   reachable on GitHub too.
4. **Tag.** One tag for the crates:

   ```sh
   git tag -a v0.1.0 -m "nanocrick 0.1.0"
   git push origin v0.1.0
   ```

5. **Publish**, in dependency order (`--workspace` orders the three crates of the `nc-rust`
   workspace; `nanocrick-datagen` is its own workspace and needs `nanocrick-abi` on crates.io):

   ```sh
   cd ~/projects/nanocrick-main/libraries/runtimes/nc-rust
   rm -rf ~/.cargo/registry/src/-*/nanocrick-*
   cargo publish --workspace --target-dir "$(mktemp -d)"   # nanocrick-abi, nanocrick-core, nanocrick
   cd ../../conformance/datagen
   cargo publish                      # nanocrick-datagen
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
   packages). Then run the consumer's own gates. Nothing a consumer uses changed behavior: the
   catalogue layouts and profiles, host validation, record forms, the state table, savepoint images,
   the A/B store and `verify`/`export`
   behave as at `1b89bff`. The one new rejection, `PipelineBuilder::build` returning `NC-E-USAGE`
   for a layout or profile id outside the catalogue and application ranges, does not apply to
   layout 3, profile 2 or profile 4.
3. Co-development against a library worktree now patches the package names
   (`[patch."<source>"] nanocrick-abi = { path = "…/nc-abi" }`, `AGENTS.md`, Downstream
   Repositories); a consumer still pinned to `1b89bff` moves its pin first.
