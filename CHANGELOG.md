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
- **Application layouts and profiles**: a program brings its own records and state without a
  copybook change. `layout_id` `0x80..=0xFF` and `profile_id` `0x8000..=0xFFFF` are reserved for
  applications (`nc_abi::layout::is_application`, `nc_abi::profile::is_application`, the
  `APP_FIRST`/`APP_LAST` constants, `NC_LAYOUT_APP_*`/`NC_PROFILE_APP_*` in the C header, and
  condition names on the id fields of the copybooks). The host treats their payload and slot bytes
  as opaque while every envelope rule, the ownership masks, dead-letter ordering and savepoints
  apply as for the catalogue layouts.
  - `PipelineBuilder::layout`/`profile` accept application ids; an id outside both the catalogue
    and the application ranges (for example layout `0` or `99`) is now `NC-E-USAGE` at `build()`.
  - In a pipeline of application layout `L`, a record of layout `L` passes the layout checks, a
    catalogue layout is `LAYOUT_MISMATCH` and any other application layout `UNKNOWN_LAYOUT`.
    Catalogue pipelines dead-letter exactly as before.
  - `SlotRef`: typed little-endian `get_*`/`set_*` accessors by slot offset (`u8` to `i64`, any
    alignment), `owned()`, and `load`/`store`/`update` of a 64-byte `bytemuck::Pod` view copied
    under the operator's owned mask.
  - `WireRecord`: `payload_*`/`set_payload_*` accessors and `payload_view`/`set_payload_view`.
  - `nc-rust` accepts `--layout 128..255`, `--profile 32768..65535` and the conformance
    application chain `tally.count,tally.limit` (native and Tier-1 C); the conformance matrix runs
    its fixture `A1` in 48 cells. Go and Elixir do not implement application ids.
  - `nanocrick-datagen`: `a1()`, `A1_SEED`, `A1_LAYOUT`, `A1_SLOTS`, and `nc-datagen emit a1`.
- `examples/quickstart.rs` in the facade: a pipeline over an application layout and profile, a
  committed savepoint and a restart from it.
- Package metadata, READMEs, rustdoc on every public item of `nanocrick-abi` and `nanocrick-core`,
  and the licenses: MIT OR Apache-2.0.
- `nanocrick-core`: `CommitStats::truncated`, set when a commit cut a target of unknown content to
  0 bytes before rewriting it (state LLD §5 step 1).
- `nanocrick-core`: `nc_core::phases` (with `fs`), timers of where a pipeline run spends its time
  (`enable`, `snapshot`, `reset`, `Phase`, `PHASES`). Off unless enabled; `nc-rust run` enables them
  when `NC_PHASE_TIMERS` is set and writes a `phases_ns` line to stderr before its stop line.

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
- **Commit I/O (`nanocrick-core`).** An in-place commit writes each run of consecutive dirty slot
  pages, and each run of touched trailer pages, with one `pwrite`, and truncates a target before a
  full rewrite only when its content is unknown (no leaf cache). The bytes written, their order
  relative to each `fdatasync`, the file contents and the crash points are unchanged; at 1M slots
  under uniform keys a commit makes 4 write calls instead of about 15,630.
- **Merkle hashing (`nanocrick-core`).** With the `fs` feature, a commit, `image`, `merkle_leaves`
  and savepoint validation hash the 64 KiB chunks on up to 8 threads (one per 16 chunks at most;
  SHA-NI where the CPU has it, through `sha2`). Leaves, roots, file bytes, the system calls on the
  savepoint files and their order are unchanged; without `fs` hashing stays on the calling thread.
- **CRC.** `nanocrick-abi`'s `crc32_iso_hdlc` and `record_crc32` fold eight bytes per step
  (slicing-by-8) instead of one; same results. `nanocrick-core` validates and seals records with
  the `crc32fast` crate (new dependency; PCLMULQDQ where the CPU has it), again the same values.
