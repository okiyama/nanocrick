# Changelog

Changes to the published Rust crates (`nanocrick`, `nanocrick-abi`, `nanocrick-core`,
`nanocrick-datagen`), the ABI they implement, and anything a consumer pinned to a revision of this
repository must change. Format: [Keep a Changelog](https://keepachangelog.com/en/1.1.0/); versions
follow [Semantic Versioning](https://semver.org/) (before 1.0, a minor version may break the API).

## [0.1.0] - Unreleased

The first release: the reference implementation packaged as a library.

### Added

- `nanocrick`, a facade crate re-exporting `nanocrick-abi` as `nanocrick::abi` and the
  `nanocrick-core` modules under their own names, with the pipeline types at its root and a
  `prelude`. Its `fs` feature (default) holds the file-backed store and the threaded pipeline;
  without it the crate builds for `wasm32-unknown-unknown`.
- `examples/quickstart.rs` in the facade: a pipeline with a custom operator, a committed savepoint
  and a restart from it.
- Package metadata, READMEs, rustdoc on every public item of `nanocrick-abi` and `nanocrick-core`,
  and the licenses: MIT OR Apache-2.0.

### Changed

- **Package names (consumers must change their manifests).** The library packages are now
  `nanocrick-abi`, `nanocrick-core` and `nanocrick-datagen` (formerly `nc-abi`, `nc-core`,
  `nc-datagen`). Their library names are unchanged (`nc_abi`, `nc_core`, `nc_datagen`), so no code
  changes: a consumer moving its pin to this release adds `package = "nanocrick-…"` to each
  dependency line, for example
  `nc-abi = { package = "nanocrick-abi", git = "https://github.com/okiyama/nanocrick", rev = "<commit>" }`,
  or `nc-abi = { package = "nanocrick-abi", version = "0.1" }` once the crates are on crates.io.
  Feature references such as `nc-core/fs` keep working because they name the dependency key.
- The repository-internal packages (`nc-cli`, `nc-layout`, `nc-conformance`, `nc-gym-fraud`) are
  marked `publish = false`. `nc-cli` (the `nc-rust` binary) is installed from the repository.
