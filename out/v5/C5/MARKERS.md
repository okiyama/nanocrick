# The markers left to the join: the tests of both halves

All nine lines were `[x]` at `86da5baa` already (set by the join of the oracle and pipeline lanes). Named by a read-only agent at `86da5baa`; I checked the names marked ✓ by grep. Paths under `gym/card-year/`. None of these tests was seen red under a plant by me; the join's plant logs are in `NOTES/out/v5/join/`.

| Line | Half of the pipeline | Half of the oracle or the proof |
|---|---|---|
| ENGINE-RUN-144 | `tests/change.rs:222–242` (the assembled chain of each version), `src/run/assemble_tests.rs:426` | — |
| ENGINE-RUN-210 | `tests/change.rs:275` `a_stream_of_version_5_runs_to_the_same_end_in_every_partition_of_four_operators` ✓ | — |
| ENGINE-RUN-225, -226 | `tests/change.rs:288` (`start` refuses), `src/run/assemble_tests.rs:426` | — |
| PROOF-206 | `tests/wire.rs:336`, `:354` | `oracle/tests/request_limit.rs:267–308` ✓ |
| PROOF-597 | `tests/wire.rs:449–455` | `oracle/tests/approval_life.rs:1573`, `:1598`, `:1641` ✓ |
| PROOF-1065 | — | `oracle/tests/payments.rs:143` |
| PROOF-1205, -1206 | `src/proof/predict/tests.rs:83–101` | `oracle/tests/request_limit.rs:267–308` |

**One clause without a test.** ENGINE-RUN-210: "run in partition `4` where `Topology::partition` is `None`". No test observes that a version 5 run without `--partition` has one stage of four operators; every test that runs so would pass with `2,2` too, because the outputs are the same in every partition. After the merge of `cc/v5-change`, whose PROOF-1303 counts threads, decide: extend that test, or reword the clause, or leave it named here.
