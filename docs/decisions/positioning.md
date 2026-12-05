---
node: high-level-design
---

# Positioning: what nanocrick adds to a team that already runs Flink

## Context

nanocrick's users are teams whose data fits one machine, who replay production data locally, or who drive fixed-rate deterministic simulations (`docs/high-level-design.md`, *Target Users*). Many of them already run Apache Flink in production, and Flink ships local tooling of its own: `MiniClusterWithClientResource`, `LocalStreamEnvironment` and the operator test harnesses. This record states what that tooling does and does not give such a team, who else serves the same use case, how the use case is handled without a dedicated tool, and where nanocrick is and is not better. It is the evidence behind the HLD's problem statement and non-goals, with sources as of December 2026; it chooses nothing by itself.

## Flink's local tooling

Flink's testing page documents the operator harnesses (`OneInputStreamOperatorTestHarness` and relatives: push records and watermarks, control processing time, assert on outputs; "currently not part of the public API") and `MiniClusterWithClientResource`, an embedded local cluster for whole jobs, with recovery tested by enabling checkpointing and throwing from a test function so the job restarts ([testing docs](https://nightlies.apache.org/flink/flink-docs-stable/docs/dev/datastream/testing/)). That is enough to unit-test an operator and to integration-test a job graph. It leaves four things out:

1. **Run-to-run determinism.** Flink's own determinism page lists non-deterministic functions, source back-reads, processing-time semantics and TTL / interval / temporal-join state cleanup as sources of non-deterministic results ([determinism concepts](https://nightlies.apache.org/flink/flink-docs-master/docs/dev/table/concepts/determinism)); watermark idleness interacts with parallelism and backpressure ([FLINK-35886](https://issues.apache.org/jira/browse/FLINK-35886)). A MiniCluster run at parallelism above one is not a reproducible artifact.
2. **State that survives a refactor.** Savepoint state is keyed by operator ID: "modified applications can only be started from a savepoint if the operator IDs have been explicitly specified", a removed stateful operator loses its state, and changing a stateful operator's types breaks compatibility ([upgrading](https://nightlies.apache.org/flink/flink-docs-stable/docs/ops/upgrading/)); moving state between operators is a State Processor API job ([state processor API](https://nightlies.apache.org/flink/flink-docs-master/docs/libs/state_processor_api)).
3. **Storage-layer fault injection.** No documented way to tear a checkpoint write at a chosen byte, flip a bit in a checkpoint, or stall a sink for a chosen number of ticks; the recovery test is "throw an exception".
4. **Embedding without a JVM.** PyFlink drives a JVM through Py4J and runs UDFs in a separate Python worker or in-JVM thread mode ([Python execution mode](https://nightlies.apache.org/flink/flink-docs-master/docs/dev/python/python_execution_mode/)). Flink 2.0's disaggregated state (ForSt) moves primary state to remote storage for cloud elasticity ([2.0 release notes](https://apache.googlesource.com/flink/+show/master/docs/content/release-notes/flink-2.0.md)), which points away from, not toward, the single-node case.

Official MiniCluster start-up time and memory figures were not found and are not claimed here.

## How the use case is handled today

- **Replay and backtesting.** History is kept as Parquet and replayed through the same handler the live system runs: market-data replay ([Databento](https://databento.com/blog/backtesting-market-replay)), Polars/Parquet backtesters, Nautilus Trader's backtest engine, and the advice to replay captured production streams rather than mock the broker. Otherwise batch SQL over the dump (DuckDB, `clickhouse-local`), `TopologyTestDriver` for Kafka Streams, MiniCluster with file sources, or Spark's `MemoryStream`. None of these resumes a crashed replay from a verified savepoint, and the batch routes do not run the production operator code.
- **Proving crash safety.** Restart-on-exception in MiniCluster; Jepsen; Antithesis (a commercial deterministic hypervisor); or a hand-built deterministic simulator in the TigerBeetle / FoundationDB style ([VOPR](https://docs.tigerbeetle.com/about/vopr), [FoundationDB simulation](https://apple.github.io/foundationdb/testing.html)). Among stream processors, storage-level deterministic simulation was found in none.
- **Fixed-rate deterministic simulation.** Lockstep and rollback netcode on integer or fixed-point math; GGRS's `SyncTestSession` warns that floats and `HashMap` order break determinism ([GGRS](https://docs.rs/crate/ggrs/latest/source/docs/setup.md)). State is in-memory and bespoke; there is no savepoint or replay file format shared with a stream processor.

## The landscape

| Project | What it is | Single node / embeddable | State and crash safety | Determinism and testing | Status (2026-12) |
|---|---|---|---|---|---|
| Apache Flink | JVM cluster stream processor | MiniCluster for tests; JVM | RocksDB / ForSt keyed by operator UID; checkpoints to remote storage | Harnesses; non-deterministic at parallelism > 1 | Active, 2.x |
| Kafka Streams | JVM library over Kafka | Library; needs Kafka in production | RocksDB + changelog topic | `TopologyTestDriver`, synchronous, mocked clock ([docs](https://kafka.apache.org/44/javadoc/org/apache/kafka/streams/TopologyTestDriver.html)) | Active |
| Arroyo | Rust SQL stream engine, single binary | Yes (server) | Own checkpoints | — | Acquired by Cloudflare 2025; powers Cloudflare Pipelines ([Cloudflare](https://blog.cloudflare.com/cloudflare-acquires-arroyo-pipelines-streaming-ingestion-beta/)) |
| RisingWave | Rust streaming database | Standalone mode for dev/test ([docs](https://docs.risingwave.com/operate/rw-standalone-mode)) | LSM state on object store | — | Active |
| Materialize | Streaming database (BSL) | Emulator, "no fault tolerance and no data persistence" ([docs](https://materialize.com/docs/get-started/install-materialize-emulator/)) | Timely / differential | — | Active, commercial |
| Feldera | Rust incremental SQL (DBSP), MIT | Single container | Fault tolerance a preview feature ([repo](https://github.com/feldera/feldera)) | — | Active |
| Timeplus Proton | C++ streaming SQL on ClickHouse, single binary | Yes (server) | ClickHouse storage | — | Active |
| Bytewax | Python over a Rust core | Library | Periodic SQLite snapshots ([recovery](https://docs.bytewax.io/latest/guide/concepts/recovery.html)) | `TestingSource`, `run_main` | Community-maintained since May 2025; company stepped back ([repo](https://github.com/bytewax/bytewax)) |
| Denormalized | Rust single-node engine on DataFusion | Embeddable | SlateDB | — | Work in progress, low activity ([repo](https://github.com/probably-nothing-labs/denormalized)) |
| Pathway | Python over Rust / differential dataflow, BSL | Library; free tier 8 GB / 4 cores, at-least-once ([features](https://pathway.com/features)) | Own persistence | — | Active, commercial |
| Quix Streams | Python Kafka library | Library; needs Kafka | RocksDB + changelog | — | Active |
| Streamling | Rust / DataFusion single binary (Goldsky) | Yes | Stateless; external stores hold state ([Goldsky](https://goldsky.com/blog/open-sourcing-streamling)) | — | Open-sourced 2026-06 |
| Hydro / DFIR | Rust dataflow compiler and runtime | Embeddable | None built in | — | Active ([repo](https://github.com/hydro-project/hydro)) |
| Timely / Differential Dataflow | Rust dataflow libraries | Embeddable | None built in | — | Active |
| DuckDB | Embedded analytical SQL | Yes | Transactions, not stream state | — | No materialised views; streaming means periodic `MERGE INTO` or the stateless `tributary` extension ([DuckDB](https://duckdb.org/2025/10/13/duckdb-streaming-patterns)) |
| TigerBeetle | Financial ledger database (Zig) | Cluster of replicas | 128-byte records; deterministic simulator corrupts reads and writes ([VOPR](https://docs.tigerbeetle.com/about/vopr)) | Seeded simulation | Active; the model for this crate's records and harness, not a competitor |

Stale or dormant in this space as of the same date: `faust-streaming` (no release in a year), Denormalized (above). Fluvio / Stateful DataFlow status and several licences could not be verified.

## Where nanocrick is better

Three claims, each a mechanism in this workspace with a test behind it:

1. **A savepoint survives a refactor.** State is indexed by entity, not operator (`StateSlot[domain_id]`, HLD approach 2), so a savepoint committed by a one-stage pipeline restores under three stages and back; the topology matrix and the upgrade benchmark hold it (`conformance/runner/`, `gym/fraud-velocity/`, `NC-CORE-STATE-069..072`). Flink's answer to the same need is operator UIDs and the State Processor API.
2. **Crash safety is reproduced, not observed.** `cargo test` tears header writes at a chosen byte, flips bits and stalls sinks under a seed, and compares the engine with a `HashMap` oracle (`crates/nanocrick-dst/`, HLD approach 4). No stream processor surveyed documents storage-level fault injection; the practice comes from databases (TigerBeetle, FoundationDB) and a commercial hypervisor (Antithesis).
3. **Embeddable, one process, no JVM, bit-exact.** The crate runs inside a Rust program with pre-allocated buffers and integer arithmetic, and the same run reproduces the same bytes on every machine (HLD goal *One observable behavior across topologies*). Denormalized and Hydro / DFIR are the only comparable embeddable Rust engines found, and neither has this savepoint model or harness.

The fixed 128-byte record and 64-byte slot are what make the three claims cheap: the savepoint is a flat array, the Merkle tree hashes fixed chunks, and the oracle compares plain bytes. The copybooks and the GnuCOBOL cross-check (`conformance/layout/`) are how that layout is kept canonical; they are a mechanism, not the pitch.

## Where it is weaker

- **No SQL.** RisingWave, Materialize, Feldera, Arroyo, Proton and DuckDB all speak SQL; the "DuckDB of stream processing" analogy promises an interface nanocrick does not have. Its interface is a record layout, a YAML mapping and Rust operators.
- **No live connectors.** Ingress is Parquet, JSONL and JSON streams; a Kafka source is deferred (`NC-INGRESS-SRC-010`). That fits replay and backtesting, not a production consumer.
- **Schema rigidity.** 128-byte records and 64-byte slots with coat-checked blobs, against Arrow-based engines (Arroyo, Denormalized, Streamling). TigerBeetle makes the same trade for one fixed domain.
- **Exactly-once stops at the crate's own files.** Egress, DLQ and slab are truncated to the committed offset on restore; there is no transactional handshake with an external sink, which Kafka Streams and Quix get from Kafka transactions.
- **No windows, joins or watermark library.** Every engine in the table ships windowed aggregation; here a window is an operator the application writes over its own slot bytes.
- **One process on one machine, and a young project** against Flink's ecosystem and funded vendors, in a space where Bytewax lost commercial viability, Denormalized stalled and Arroyo was absorbed.

## Consequences

- The HLD's problem statement and non-goals stand: no SQL, no cluster, no other runtimes; Kafka is an ingress adapter at most.
- Public material should lead with the three claims above and show them with the gym's topological-upgrade row and a `cargo test` that injects a torn write, rather than with throughput, where Flink, Arroyo and Proton compete on their own terms.
- A windowed-aggregation operator in the catalogue, and a Kafka source, are the two gaps most likely to be asked for first by a team that already runs Flink; both stay deferred until a user asks.
