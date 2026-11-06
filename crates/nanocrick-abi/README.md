# nanocrick-abi

The Rust binding of the nanocrick ABI v1: the fixed-width little-endian layouts of records, state
slots and savepoints, which the C header `nanocrick_abi.h` shares, as `#[repr(C)]` `bytemuck::Pod`
structs in a `no_std` crate.

- `WireRecord` (128 bytes): a 64-byte envelope (sequence, timestamp, `domain_id`, status, layout,
  two values, CRC, dead-letter fields, 16 `op_scratch` bytes) and a 64-byte payload.
- `StateSlot` (64 bytes) and its profile views (`AccountState`, `EntityState`, ...).
- `SavepointHeader` (128 bytes) and `MerkleLeaf`, the savepoint file format.
- `OpInfoRaw` and `OpCtx`, the Tier-1 operator ABI; the status, layout, profile and dead-letter
  code spaces; CRC-32/ISO-HDLC (`record_crc32`).

The layouts are defined by COBOL copybooks in the nanocrick repository
(`crates/nanocrick-abi/copybooks/`), mirrored by `crates/nanocrick-abi/include/nanocrick_abi.h`, and every field offset of
this crate is asserted at compile time and cross-checked against the C header and GnuCOBOL.

Most programs should depend on the [`nanocrick`](https://crates.io/crates/nanocrick) crate, which
re-exports this one as `nanocrick::abi`. The library name of this package is `nc_abi`
(`use nc_abi::WireRecord;`).

License: MIT OR Apache-2.0.
