# Changelog

Changes to the published Rust crates (`nanocrick`, `nanocrick-abi`, `nanocrick-core`,
`nanocrick-datagen`, and `nanocrick-ingress` and `nanocrick-dst` once released), the ABI they implement, and anything a consumer pinned to a revision of this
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
    its fixture `A1` in 48 cells.
  - `nanocrick-datagen`: `a1()`, `A1_SEED`, `A1_LAYOUT`, `A1_SLOTS`, and `nc-datagen emit a1`.
- `examples/quickstart.rs` in the facade: a pipeline over an application layout and profile, a
  committed savepoint and a restart from it.
- Package metadata, READMEs, rustdoc on every public item of `nanocrick-abi` and `nanocrick-core`,
  and the licenses: MIT OR Apache-2.0.
- `nanocrick-core`: `nc_core::phases` (with `fs`), timers of where a pipeline run spends its time
  (`enable`, `snapshot`, `reset`, `Phase`, `PHASES`). Off unless enabled; `nc-rust run` enables them
  when `NC_PHASE_TIMERS` is set and writes a `phases_ns` line to stderr before its stop line.

### Changed
- **A savepoint image of unknown content is replaced, never overwritten in place** (`nanocrick-core`,
  state LLD §5 step 2 and §5.1). The first commit after a restore, the first commit to each file
  after a migrating restore, and the commit after a failed one write `B.x.tmp`, sync it, rename it
  over `B.x` and sync the directory. Before, such a commit cut the file and rewrote it, so a power
  cut during the first commit after an interrupted run could leave no valid image and the next start
  failed with `NC-E-SAVEPOINT-INVALID`. No byte of the format changes.
  - What is claimed: under the loss model of state LLD §5.1 a loss of power leaves a valid image of
    the last completed commit or of a later one. The model is assumed of local ext4 with its
    journal, XFS, btrfs and F2FS. It is not claimed for ext2, ext4 without a journal, FAT, exFAT,
    FUSE, 9p (`/mnt/c` under WSL2) or network file systems. The evidence is a test over storage in
    memory that implements the model; no power was cut on a device. The names of the egress and DLQ
    files are not covered. What holds for `kill -9` is unchanged.
  - **Disk space.** Leave room for three images on the disk whenever a run may start from a
    savepoint. A run that starts fresh has two, so a shortage shows first at a restart: its
    first commit fails with `NC-E-IO` (the message names the image, not the temporary file), both
    images stay as they were and nothing is lost, and every restart ends the same way until there
    is room.
  - **The image is a new file after each restart.** Its mode and owner are those of a newly created
    file, a symbolic link at `B.a` or `B.b` becomes a plain file, and another hard link keeps the
    old image. The process must be allowed to create files in the directory. An image bound into a
    container as a single file cannot be replaced (`NC-E-IO`): bind its directory.
  - **Readers must open the path again.** A reader that keeps an image open or mapped stays on the
    old image after the writer restarts, and nothing tells it so. The old image keeps its disk
    space until the reader closes it.
  - **API.** `CommitStats::truncated` is removed: drop any use of it, in struct literals and in
    patterns too. `CommitStats::created` is now also true when the commit replaced an existing
    file, not only when the target was absent.
  - **`nanocrick-dst`.** In the first commit of a restarted run aim faults at `Point::TmpWritten`,
    `TmpSynced`, `Renamed` or `DirSynced`. `PayloadPartial`, `HeaderWritten` and `Synced` do not
    occur in it, and a trigger that names one there does not fire. The indices of `Trigger::Op`
    shift from that commit on. `scenario::order_violations` reports a new kind of violation: a
    commit in place that does not follow a completed commit to the other image in the same run.
  - An own `Storage` must let `rename` replace an existing file, in one step; a restart now relies
    on it.
- `NC-CORE-RT-083` (tick handlers): the determinism contract now states explicitly that derived memory a handler keeps between calls (an index of slots, a spatial grid) must equal a rebuild from the table at the start of every call, and that a hint naming slots to re-read may only change when that memory is updated. No code change; `zoo/petri` relies on it.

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
  pages, and each run of touched trailer pages, with one `pwrite`, and never cuts the file first.
  The bytes written, their order
  relative to each `fdatasync`, the file contents and the crash points are unchanged; at 1M slots
  under uniform keys a commit makes 4 write calls instead of about 15,630.
- **Merkle hashing (`nanocrick-core`).** With the `fs` feature, a commit, `image`, `merkle_leaves`
  and savepoint validation hash the 64 KiB chunks on up to 8 threads (one per 16 chunks at most;
  SHA-NI where the CPU has it, through `sha2`). Leaves, roots, file bytes, the system calls on the
  savepoint files and their order are unchanged; without `fs` hashing stays on the calling thread.
- **CRC.** `nanocrick-abi`'s `crc32_iso_hdlc` and `record_crc32` fold eight bytes per step
  (slicing-by-8) instead of one; same results. `nanocrick-core` validates and seals records with
  the `crc32fast` crate (new dependency; PCLMULQDQ where the CPU has it), again the same values.
- **Workspace layout.** The repository is one Cargo workspace with its manifest at the root and one
  `target/`. The crates live in `crates/` (`crates/nanocrick-abi`, `crates/nanocrick-core`,
  `crates/nanocrick`, `crates/nanocrick-cli`, `crates/nanocrick-datagen`), the copybooks and the C
  header inside `crates/nanocrick-abi/` (`copybooks/`, `include/nanocrick_abi.h`), and the
  conformance tools in `conformance/`. Git dependencies name packages, so a consumer's dependency
  lines are unaffected; a local `[patch]` override names the new directories, for example
  `path = "…/crates/nanocrick-abi"`.
- **Rust only.** nanocrick is a Rust library and CLI; the last commit that holds the Go and Elixir
  reference runtimes and the cross-runtime handshake is tagged `polyglot-final`
  (`docs/decisions/embeddable-rust-pivot.md`). The record, slot and savepoint formats are
  unchanged and stay defined by the copybooks and the C header.
- **Requirement ids.** The EARS ids and `@spec` annotations of the library use the prefixes
  `NC-CORE-ABI`, `NC-CORE-STATE` and `NC-CORE-RT` (formerly `NC-LIB-ABI`, `NC-LIB-STATE`,
  `NC-LIB-RT`), and the conformance requirements `NC-DST-CONF` (formerly `NC-LIB-CONF`), with every
  number unchanged.
- **ABI: `SavepointHeader.slab_write_offset` (consumers must check their header code).** Header
  bytes `104..111`, reserved and verified zero until now, carry `slab_write_offset: u64`
  (`SH-SLAB-WRITE-OFFSET` in `NCSVPT.cpy`, `slab_write_offset` in `nanocrick_abi.h` and the Rust
  struct): the committed byte length of the source's sidecar slab at the barrier, `0` when the
  source has none. The reserved bytes shrink to 12 at `112..123` (`_reserved: [u8; 12]`) and are
  still verified zero. `layout_version` stays `1` and every existing savepoint is still valid.
  Code that names the header's `_reserved` field changes with it, and a reader built before this
  change rejects a savepoint whose `slab_write_offset` is not zero. `savepoint inspect` prints the
  field.
- **API additions (`nanocrick-core`).**
  - `Storage`, the trait through which the A/B savepoint store performs every file operation
    (open or create, `set_len`, `write_at`, `read_at`, `sync_data`, `rename`, `sync_dir`, `remove`,
    `len`), with `FsStorage` over `std::fs` as the default. The system calls of a commit and their
    order are unchanged.
  - `Source::sidecar_offset` and `Source::restore_sidecar`, two methods with default bodies
    (`0` and `Ok(())`), so existing sources compile unchanged. The pipeline reads the sidecar
    cursor at each CHECKPOINT and commits it as `slab_write_offset`, and restore hands the
    committed value back after truncating egress and DLQ, so a source can cut its sidecar back to
    the committed epoch.
  - `PipelineBuilder::storage(impl Storage)` selects the storage the A/B store uses; `Store` is now
    `Store<S = FsStorage>` with `Store::open_with`, and `OpenMode` names the open modes. A struct
    literal of `CommitHeader` must now set `slab_write_offset`.
  - `NcError::after_restore` (with the `fs` feature) tells a caller whether a failed run got past
    restore; `nc-rust run` writes its `phases_ns` line exactly in that case.
  - `phases::PHASES` has fourteen entries: `Phase::Restore` (key `restore`, last) times the restore
    procedure. `savepoint::Invalid::HeaderReserved` now covers header bytes `112..123` only.
- **API additions (`nanocrick-abi`).** `SavepointHeader::slab_write_offset` (`u64`, offset 104) and
  `_reserved: [u8; 12]`; `layout_listing()` carries the matching `fields.txt` row.

### Removed

- The Go (`nc-go`) and Elixir (`nc-elixir`) reference runtimes, their bindings and their legs of
  the layout cross-check, conformance matrix and crash harness; the layout cross-check covers C11,
  Rust and, when `cobc` is installed, GnuCOBOL.
- The museum: the cross-runtime savepoint handshake (`museum/handshake/`) and the design-only cold
  path and infrastructure exhibits.
- The runner variables `NC_GO_BIN`, `NC_GO_FAULT_BIN`, `NC_ELIXIR_BIN` and `NC_ELIXIR_FAULT_BIN`.
