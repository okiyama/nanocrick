# nanocrick

nanocrick is a small stream-processing and deterministic state engine for Rust, a "micro Apache Flink" built for exact, repeatable behavior. Every record (128 bytes) and state slot (64 bytes) has a fixed binary layout defined by COBOL copybooks and mirrored in a C header. An operator chain runs in one to three pipeline stages joined by bounded rings, routes bad records to a dead-letter file with a reason code, and writes output and dead letters in input order. State is committed at barriers into alternating A/B savepoint files checked by a SHA-256 Merkle tree, so a process killed with `kill -9` at any point resumes from the last committed epoch, and every stage split, batch size and ring capacity produces byte-identical output, dead letters and savepoints. The core is implemented and tested on one development machine (WSL2 on an i5-12600K), where `nc-rust` runs the reference fraud chain at about 3 million records per second end to end on one stage (uniform keys, an fsync'd 64 MiB savepoint every 250,000 records) and in 84 to 171 ns per record with the files taken away (`gym/fraud-velocity/RESULTS.md`); the hardware performance pass is designed but not built.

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

A complete program that writes its input, runs, verifies the committed savepoint and restarts from it: `libraries/runtimes/nc-rust/nanocrick/examples/quickstart.rs` (`cargo run -p nanocrick --example quickstart` in `libraries/runtimes/nc-rust`). `SlotRef` also has typed little-endian `get_*`/`set_*` accessors by offset and `WireRecord` `payload_*` ones; the catalogue layouts and profiles of the ABI (such as the fraud `ACCOUNT` profile behind the reference chain) work the same way. The crate documentation (`cargo doc -p nanocrick --open`) covers the rest of the API.

## Crates

| Package | Library name | Contents |
|---|---|---|
| `nanocrick` | `nanocrick` | The facade to depend on: the two crates below under one path, plus `prelude` |
| `nanocrick-abi` | `nc_abi` | The ABI binding: records, slots, savepoint headers, constants, CRC (`no_std`) |
| `nanocrick-core` | `nc_core` | Validation, live state and dirty tracking, A/B Merkle savepoints, the pipeline |
| `nanocrick-datagen` | `nc_datagen` | Seeded SplitMix64 record streams and the golden conformance fixtures |

The default `fs` feature (file sources and sinks, the A/B savepoint store, the threaded pipeline) needs a Unix target; nanocrick is developed and tested on Linux x86-64. With `default-features = false` the crates build for `wasm32-unknown-unknown` and other targets. `RELEASE.md` says what 0.1 is and is not.

`nc-rust` (package `nc-cli`, `cargo install --git https://github.com/okiyama/nanocrick nc-cli`) is the command-line host: `nc-rust run` executes the reference fraud chain, and `nc-rust savepoint verify|inspect|export` checks and exports savepoint files.

## Repository

- `docs/high-level-design.md`: goals, non-goals and the design; `docs/intent/`: each component's design and EARS requirements; `CHANGELOG.md`: what each release changed.
- `AGENTS.md`: how work is done here (design process, test gates, machine environment).
- `libraries/`: the ABI (`abi/`), the runtimes (`runtimes/nc-rust`, and the unreleased Go and Elixir reference runtimes `runtimes/nc-go` and `runtimes/nc-elixir`, which produce the same bytes for the built-in layouts) and the conformance tooling (`conformance/`).
- `gym/fraud-velocity/RESULTS.md`: measured throughput; `museum/handshake/`: the Elixir → Go → Rust handshake.
- Applications built on nanocrick live in their own repositories and pin a revision of this one: `murmuration` (a flocking exhibit) and `quantum-bio` (a quantum-yield parity harness).

## License

MIT OR Apache-2.0, at your option (`LICENSE-MIT`, `LICENSE-APACHE`).
