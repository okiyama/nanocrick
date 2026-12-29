# nanocrick

nanocrick is the DuckDB / SQLite of stream processing: an embeddable, zero-allocation Rust crate and CLI for stateful stream pipelines on one machine. Use it to scale a risk engine, matcher or feature pipeline up on one box instead of out across a cluster, to replay and backtest yesterday's production data on a laptop with crash-safe resumption, and to drive deterministic simulations whose state you can render straight from memory.

- **Cache-line native streaming.** Every record is a 128-byte `WireRecord` and every unit of keyed state a 64-byte `StateSlot`, `#[repr(C, align(64))]` plain-old-data structs mutated in place through `bytemuck`, with no serialization and no steady-state allocation. An operator chain runs in one to three stages joined by bounded single-producer single-consumer rings; bad records go to a dead-letter file with an exact reason code, and output and dead letters come out in input order.
- **Entity-indexed savepoints that survive topology changes.** State is indexed by the entity (`domain_id`), not by the operator, and a CHECKPOINT drains every stage before it commits, so a savepoint carries no trace of how the pipeline was split. Split a one-stage pipeline into three, or add an operator that claims a slot's spare bytes, and it restores from the same savepoint. Commits alternate between two images checked by a SHA-256 Merkle tree, so a process killed with `kill -9` at any instruction resumes from the last committed epoch, and every stage split, batch size and ring capacity produces byte-identical output.
- **Zero-ETL ingress with the coat check** (`nanocrick-ingress`, in development). A YAML mapping packs Parquet, JSONL and JSON fields into records at the boundary. Variable-length strings are hashed into integer fields or checked into a sidecar slab like coats, leaving a 16-byte ticket in the record; only an alert reads its blob back, and crash recovery cuts the slab back with the savepoint.
- **Deterministic simulation testing** (`nanocrick-dst`, in development). A seeded harness tears header writes, flips bits and stalls sinks in an in-memory file system and checks the engine against a plain `HashMap` oracle, so every reliability claim is a `cargo test` that runs on a laptop.

On the development machine (WSL2 on an i5-12600K), the Rust runtime `nc-rust` runs the reference fraud chain at about 3 million records per second end to end on one stage (uniform keys, an fsync'd 64 MiB savepoint every 250,000 records) and in 84 to 171 ns per record with the files taken away (`gym/fraud-velocity/RESULTS.md`); the hardware performance pass is designed but not built.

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

A complete program that writes its input, runs, verifies the committed savepoint and restarts from it: `crates/nanocrick/examples/quickstart.rs` (`cargo run -p nanocrick --example quickstart` from the repository root). `SlotRef` also has typed little-endian `get_*`/`set_*` accessors by offset and `WireRecord` `payload_*` ones; the catalogue layouts and profiles of the ABI (such as the fraud `ACCOUNT` profile behind the reference chain) work the same way. The crate documentation (`cargo doc -p nanocrick --open`) covers the rest of the API.

## Crates

| Package | Library name | Contents |
|---|---|---|
| `nanocrick` | `nanocrick` | The facade to depend on: the two crates below under one path, plus `prelude` |
| `nanocrick-abi` | `nc_abi` | The ABI: records, slots, savepoint headers, constants, CRC (`no_std`) |
| `nanocrick-core` | `nc_core` | Validation, live state and dirty tracking, A/B Merkle savepoints, the pipeline |
| `nanocrick-datagen` | `nc_datagen` | Seeded SplitMix64 record streams and the golden conformance fixtures |
| `nanocrick-ingress` | `nc_ingress` | YAML-mapped Parquet and JSONL ingress and the coat-check slab (in development, not yet released) |
| `nanocrick-dst` | `nc_dst` | The deterministic simulation harness (in development, not yet released) |

The record, slot and header layouts are fixed byte for byte: the copybooks in `crates/nanocrick-abi/copybooks/` are the canonical referee, and the Rust structs and the C header `crates/nanocrick-abi/include/nanocrick_abi.h` are checked against them field by field, so any language can read the files nanocrick writes.

The default `fs` feature (file sources and sinks, the A/B savepoint store, the threaded pipeline) needs a Unix target; nanocrick is developed and tested on Linux x86-64. With `default-features = false` the crates build for `wasm32-unknown-unknown` and other targets. `RELEASE.md` says what 0.1 is and is not.

What a savepoint asks of the disk:

- **Room for three images** (64 bytes per slot each, and a little more) whenever a run may start from a savepoint. The first commit after a restart writes a whole new image beside the two. Without the room it fails with `NC-E-IO`; nothing is lost, and every restart ends the same way until there is room.
- **A file it may replace.** That commit renames the new image over `B.a` or `B.b`, so mode and owner are reset, a symbolic link there becomes a plain file, and a hard link keeps the old image. A reader that keeps an image open or mapped stays on the old one and must open the path again. In a container, mount the directory of the savepoint, not the single files: a mount point cannot be replaced.
- **A local journaling file system, if the savepoint is to survive a loss of power.** Surviving `kill -9` needs no such thing. For a loss of power the claim covers the two images on ext4 with its journal, XFS, btrfs and F2FS, and rests on an assumed model of those file systems that is tested in memory; no power was cut on a device. ext2, ext4 without a journal, FAT, exFAT, FUSE, 9p (`/mnt/c` under WSL2) and network file systems are not covered (`docs/intent/core/state/state-design.md` §5.1).

`nc-rust` (package `nc-cli`, `cargo install --git https://github.com/okiyama/nanocrick nc-cli`) is the command-line host: `nc-rust run` executes the reference fraud chain, and `nc-rust savepoint verify|inspect|export` checks and exports savepoint files.

## Showpiece: the card year

`gym/card-year` runs synthetic US credit card accounts through the payment path in one process on nanocrick: authorization, the issuer's decision, clearing and monthly statements, from a seeded stream that can be replayed. It exists to be attacked, with seeded kills, simulated storage faults, hostile streams and an independent oracle that shares no code with the engine. There are no real banks, networks or data in it.

The first command runs January 2028 for 1,000 accounts and prints a digest of all output and final state. The second kills the same run 25 times on a seeded schedule, resumes it each time, and prints the same digest:

```sh
cargo run --release -p nc-gym-card --bin card-year -- run --dir target/card-year/demo
cargo run --release -p nc-gym-card --bin card-year -- run --kill-seed 7 --dir target/card-year/demo
```

[`gym/card-year/README.md`](gym/card-year/README.md) explains the output, the attack suites and what was not attacked; `gym/card-year/BREAKS.md` lists every break found.

## Layout

One Cargo workspace (the root `Cargo.toml`):

- `crates/`: the library crates above and the `nc-rust` CLI (`crates/nanocrick-cli`).
- `conformance/`: the layout cross-check (C11, Rust, and GnuCOBOL when `cobc` is installed), the topology matrix runner, the `kill -9` crash harness, the C reference operators and the golden fixture digests.
- `gym/`: benchmarks of the crate in isolation; `gym/fraud-velocity/RESULTS.md` holds the measurements.
- `zoo/`: the showcase, two simulations rendered from the state array: `zoo/ants`, a war between two ant colonies, and `zoo/petri`, a dish of one cell per screen pixel that fills over hours (in development).

Design and process:

- `docs/high-level-design.md`: goals, non-goals and the design; `docs/intent/`: each component's design and EARS requirements; `CHANGELOG.md`: what each release changed.
- `AGENTS.md`: how work is done here (design process, test gates, machine environment).
- Applications built on nanocrick live in their own repositories and pin a revision of this one: `murmuration` (a flocking exhibit) and `quantum-bio` (a quantum-yield parity harness).

## License

MIT OR Apache-2.0, at your option (`LICENSE-MIT`, `LICENSE-APACHE`).
