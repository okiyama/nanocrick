# nanocrick

A small, deterministic stream-processing and state engine ("micro Apache Flink"), built for exact,
repeatable behavior:

- **Fixed-width records and state.** Every record is 128 bytes and every keyed state slot 64 bytes.
  The envelope and the catalogue layouts are defined once (COBOL copybooks mirrored by a C header
  and checked against them field by field); a program defines its own payload and slot contents
  under application ids.
- **Operator chains with disjoint ownership.** Each operator declares the slot bytes and scratch
  bytes it owns; a chain can be split into one, two or three stages joined by bounded rings, and
  every split gives the same output.
- **Ordered dead letters.** Invalid records go to a dead-letter file with an exact reason code;
  egress and dead letters are written in input order.
- **Crash-safe savepoints.** State is committed at CHECKPOINT records into alternating A/B files
  checked by a SHA-256 Merkle tree; a process killed at any point resumes from the last committed
  epoch and produces the same bytes as an uninterrupted run. A run that may start from a savepoint
  needs disk room for three images: its first commit writes a whole new file beside the two and
  renames it over the older one, and fails with `NC-E-IO`, losing nothing, while there is no room.
  Surviving a loss of power is claimed only for local ext4 with its journal, XFS, btrfs and F2FS,
  under an assumed model of them (`Store` in the `nanocrick-core` documentation).

## Quickstart

```toml
[dependencies]
nanocrick = "0.1"
bytemuck = { version = "1", features = ["derive"] }
```

A program brings its own records and state: it picks an application layout id (`0x80..=0xFF`) for its record payload and an application profile id (`0x8000..=0xFFFF`) for its 64-byte slots, and nanocrick carries both as opaque bytes under its envelope validation, ownership rules, ordered dead letters and savepoints. An operator declares the layout and profile it handles and the slot bytes it owns, and returns a verdict per record:

```rust,no_run
use bytemuck::{Pod, Zeroable};
use nanocrick::abi::{layout, profile, NC_ABI_VERSION};
use nanocrick::prelude::*;

const ORDERS: u8 = layout::APP_FIRST; // record payload bytes 0..4: units ordered (u32)
const CUSTOMER: u16 = profile::APP_FIRST; // slot contents: `Customer`

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct Customer {
    orders: u64,
    units: u64,
    _unused: [u8; 48],
}

/// Counts each customer's orders and units; emits the order that takes them past 100 units.
struct Loyalty;

impl Operator for Loyalty {
    fn info(&self) -> OpInfo {
        OpInfo {
            name: "example.loyalty",
            abi_version: NC_ABI_VERSION,
            layout_id: ORDERS,
            profile_id: CUSTOMER,
            owned_slot_bytes: 0xFFFF, // slot bytes 0..16: `orders` and `units`
            owned_scratch_bytes: 0,
            algebra: Algebra::default(),
        }
    }

    fn apply(&mut self, _ctx: &OpCtx, rec: &mut WireRecord, slot: SlotRef<'_>) -> Verdict {
        let units = u64::from(rec.payload_u32(0));
        let crossed = slot.update(|c: &mut Customer| {
            c.orders += 1;
            c.units += units;
            c.units > 100 && c.units - units <= 100
        });
        if crossed { EMIT } else { DROP }
    }
}

fn main() -> Result<(), NcError> {
    let report = Pipeline::builder()
        .source(FileSource::open("in.bin".as_ref())?)
        .sink(FileSink::open("egress.bin".as_ref())?)
        .dlq(FileSink::open("dlq.bin".as_ref())?)
        .savepoint("sp")
        .layout(ORDERS)
        .profile(CUSTOMER)
        .slot_count(1024)
        .operators(vec![Box::new(Loyalty)])
        .build()?
        .run()?;
    println!("{report:?}");
    Ok(())
}
```

`examples/quickstart.rs` writes an input file, runs this pipeline, verifies the committed savepoint
and restarts from it: `cargo run --example quickstart`. `SlotRef` also offers typed little-endian
`get_*`/`set_*` accessors by offset, and `WireRecord` `payload_*` ones.

## Crates

| Package | Library name | Contents |
|---|---|---|
| `nanocrick` | `nanocrick` | This facade: the ABI and core crates under one path, plus `prelude` |
| `nanocrick-abi` | `nc_abi` | The ABI structs and constants (`no_std`), as `nanocrick::abi` |
| `nanocrick-core` | `nc_core` | Validation, state, savepoints, the pipeline |
| `nanocrick-datagen` | `nc_datagen` | Seeded SplitMix64 record streams and the golden fixtures (a separate dependency) |

The `fs` feature (default) holds the file-backed savepoint store, file sources and sinks and the
threaded pipeline, and needs a Unix target (it is developed and tested on Linux x86-64); with
`default-features = false` the crate builds for `wasm32-unknown-unknown` and other targets.

The design and the requirements live in the repository, <https://github.com/okiyama/nanocrick>.

## License

MIT OR Apache-2.0, at your option.
