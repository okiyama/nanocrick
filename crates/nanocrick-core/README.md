# nanocrick-core

The engine of nanocrick, a deterministic micro stream processor:

- host validation of ingress records in the normative order, with exact dead-letter reasons;
- the dead-letter and egress record forms;
- the live state table (`StateTable`) with private 4 KiB dirty bitmaps;
- A/B savepoint files with a domain-separated SHA-256 Merkle tree: commit, restore, verify,
  inspect, export, in-memory images and layout migration; the store performs every file
  operation through the `savepoint::Storage` trait (`FsStorage` by default, or any storage given
  to `PipelineBuilder::storage`, such as a fault-injecting simulation);
- the operator pipeline: `Pipeline::builder()...build()?.run()`, the `Operator` and `TickHandler`
  traits, `Source` / `Sink` (a source may keep a sidecar file, whose committed length the
  savepoint header carries as `slab_write_offset`), contiguous stage partitions joined by SPSC
  rings, terminal-stage egress and DLQ writing in ingress order;
- the barrier injector for production write budgets.

The `fs` feature (default) holds everything that needs a file system or threads; without it the
crate builds for `wasm32-unknown-unknown` with the in-memory subset.

Most programs should depend on the [`nanocrick`](https://crates.io/crates/nanocrick) crate, which
re-exports this one. The library name of this package is `nc_core` (`use nc_core::pipeline::Pipeline;`).

License: MIT OR Apache-2.0.
