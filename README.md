# nanocrick

nanocrick is a small stream-processing and deterministic state engine, a "micro Apache Flink" built for exact, repeatable behavior. Every record (128 bytes) and state slot (64 bytes) has a fixed binary layout defined by COBOL copybooks and mirrored in a C header. An operator chain runs in one to three pipeline stages joined by bounded rings, routes bad records to a dead-letter file with a reason code, and writes output and dead letters in input order. State is committed at barriers into alternating A/B savepoint files checked by a SHA-256 Merkle tree, so a process killed with `kill -9` at any point resumes from the last committed epoch. Three host runtimes (Rust, Go and Elixir) produce byte-identical output, dead letters and savepoint exports for the same input and any stage split, and a run can stop in one runtime and continue in another. The core is implemented and tested on one development machine (WSL2 on an i5-12600K). Before any optimization it measures roughly one million records per second in Rust and Go and a tenth of that in Elixir; the hardware performance pass is designed but not built.

- `docs/high-level-design.md`: goals, non-goals and the design; `docs/intent/`: each component's design and EARS requirements.
- `AGENTS.md`: how work is done here (design process, test gates, machine environment).
- `libraries/`: the ABI (`abi/`), the runtimes (`runtimes/nc-rust`, `runtimes/nc-go`, `runtimes/nc-elixir`) and the conformance tooling (`conformance/`).
- `gym/fraud-velocity/RESULTS.md`: measured throughput; `museum/handshake/`: the Elixir → Go → Rust handshake.
- Applications built on nanocrick live in their own repositories and pin a revision of this one: `murmuration` (a flocking exhibit) and `quantum-bio` (a quantum-yield parity harness).
