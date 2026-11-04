# nanocrick

nanocrick is a small stream-processing and deterministic state engine for Rust, a "micro Apache Flink" built for exact, repeatable behavior. Every record (128 bytes) and state slot (64 bytes) has a fixed binary layout defined by COBOL copybooks and mirrored in a C header. An operator chain runs in one to three pipeline stages joined by bounded rings, routes bad records to a dead-letter file with a reason code, and writes output and dead letters in input order. State is committed at barriers into alternating A/B savepoint files checked by a SHA-256 Merkle tree, so a process killed with `kill -9` at any point resumes from the last committed epoch, and every stage split, batch size and ring capacity produces byte-identical output, dead letters and savepoints. The core is implemented and tested on one development machine (WSL2 on an i5-12600K); before any optimization it measures roughly one million records per second, and the hardware performance pass is designed but not built.

## Quickstart

```toml
[dependencies]
nanocrick = "0.1"
```

An operator declares the record layout and slot profile it handles and the slot bytes it owns, and returns a verdict per record; the pipeline validates input, runs the chain, writes egress and dead letters, and commits savepoints at CHECKPOINT records:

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
            owned_slot_bytes: 0x0000_0001_0000_00FF, // total_spend_cents (bytes 0..7), risk_flags[0] (byte 32)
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

A complete program that writes its input, runs, verifies the committed savepoint and restarts from it: `libraries/runtimes/nc-rust/nanocrick/examples/quickstart.rs` (`cargo run -p nanocrick --example quickstart` in `libraries/runtimes/nc-rust`). The crate documentation (`cargo doc -p nanocrick --open`) covers the rest of the API.

## Crates

| Package | Library name | Contents |
|---|---|---|
| `nanocrick` | `nanocrick` | The facade to depend on: the two crates below under one path, plus `prelude` |
| `nanocrick-abi` | `nc_abi` | The ABI binding: records, slots, savepoint headers, constants, CRC (`no_std`) |
| `nanocrick-core` | `nc_core` | Validation, live state and dirty tracking, A/B Merkle savepoints, the pipeline |
| `nanocrick-datagen` | `nc_datagen` | Seeded SplitMix64 record streams and the golden conformance fixtures |

`nc-rust` (package `nc-cli`, `cargo install --git https://github.com/okiyama/nanocrick nc-cli`) is the command-line host: `nc-rust run` executes the reference fraud chain, and `nc-rust savepoint verify|inspect|export` checks and exports savepoint files.

## Repository

- `docs/high-level-design.md`: goals, non-goals and the design; `docs/intent/`: each component's design and EARS requirements; `CHANGELOG.md`: what each release changed.
- `AGENTS.md`: how work is done here (design process, test gates, machine environment).
- `libraries/`: the ABI (`abi/`), the runtimes (`runtimes/nc-rust`, and the unreleased Go and Elixir reference runtimes `runtimes/nc-go` and `runtimes/nc-elixir`, which produce the same bytes for the built-in layouts) and the conformance tooling (`conformance/`).
- `gym/fraud-velocity/RESULTS.md`: measured throughput; `museum/handshake/`: the Elixir → Go → Rust handshake.
- Applications built on nanocrick live in their own repositories and pin a revision of this one: `murmuration` (a flocking exhibit) and `quantum-bio` (a quantum-yield parity harness).

## License

MIT OR Apache-2.0, at your option (`LICENSE-MIT`, `LICENSE-APACHE`).
