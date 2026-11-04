# nanocrick

A small, deterministic stream-processing and state engine ("micro Apache Flink"), built for exact,
repeatable behavior:

- **Fixed-width records and state.** Every record is 128 bytes and every keyed state slot 64 bytes,
  with layouts defined once (COBOL copybooks mirrored by a C header and checked against them field
  by field).
- **Operator chains with disjoint ownership.** Each operator declares the slot bytes and scratch
  bytes it owns; a chain can be split into one, two or three stages joined by bounded rings, and
  every split gives the same output.
- **Ordered dead letters.** Invalid records go to a dead-letter file with an exact reason code;
  egress and dead letters are written in input order.
- **Crash-safe savepoints.** State is committed at CHECKPOINT records into alternating A/B files
  checked by a SHA-256 Merkle tree; a process killed at any point resumes from the last committed
  epoch and produces the same bytes as an uninterrupted run.

## Quickstart

```toml
[dependencies]
nanocrick = "0.1"
```

```rust
use nanocrick::abi::{layout, profile, NC_ABI_VERSION};
use nanocrick::prelude::*;

/// Sums each account's spend and emits the record that takes the total past a limit.
struct SpendLimit {
    limit_cents: i64,
}

impl Operator for SpendLimit {
    fn info(&self) -> OpInfo {
        OpInfo {
            name: "example.spend_limit",
            abi_version: NC_ABI_VERSION,
            layout_id: layout::FRAUD_AUTH,
            profile_id: profile::ACCOUNT,
            // `total_spend_cents` (slot bytes 0..7) and `risk_flags[0]` (byte 32).
            owned_slot_bytes: 0x0000_0001_0000_00FF,
            owned_scratch_bytes: 0,
            algebra: Algebra::default(),
        }
    }

    fn apply(&mut self, _ctx: &OpCtx, rec: &mut WireRecord, slot: SlotRef<'_>) -> Verdict {
        let account = slot.account();
        let total = account.total_spend_cents().wrapping_add(rec.primary_value);
        account.set_total_spend_cents(total);
        if total > self.limit_cents && account.risk_flag(0) == 0 {
            account.set_risk_flag(0, 1);
            EMIT
        } else {
            DROP
        }
    }
}

fn main() -> Result<(), NcError> {
    let report = Pipeline::builder()
        .source(FileSource::open("in.bin".as_ref())?)
        .sink(FileSink::open("egress.bin".as_ref())?)
        .dlq(FileSink::open("dlq.bin".as_ref())?)
        .savepoint("sp")
        .layout(layout::FRAUD_AUTH)
        .profile(profile::ACCOUNT)
        .slot_count(1024)
        .operators(vec![Box::new(SpendLimit { limit_cents: 10_000 })])
        .build()?
        .run()?;
    println!("{report:?}");
    Ok(())
}
```

`examples/quickstart.rs` writes an input file, runs this pipeline, verifies the committed savepoint
and restarts from it: `cargo run --example quickstart`.

## Crates

| Package | Library name | Contents |
|---|---|---|
| `nanocrick` | `nanocrick` | This facade: the ABI and core crates under one path, plus `prelude` |
| `nanocrick-abi` | `nc_abi` | The ABI structs and constants (`no_std`), as `nanocrick::abi` |
| `nanocrick-core` | `nc_core` | Validation, state, savepoints, the pipeline |
| `nanocrick-datagen` | `nc_datagen` | Seeded SplitMix64 record streams and the golden fixtures (a separate dependency) |

The `fs` feature (default) holds the file-backed savepoint store, file sources and sinks and the
threaded pipeline; with `default-features = false` the crate builds for `wasm32-unknown-unknown`.

The design and the requirements live in the repository, <https://github.com/okiyama/nanocrick>,
which also holds unreleased Go and Elixir reference runtimes that produce the same bytes for the
built-in layouts.

## License

MIT OR Apache-2.0, at your option.
