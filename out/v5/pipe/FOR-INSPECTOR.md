# Rules version 5 in the wire format and the pipeline: for the inspector

Branch `cc/v5-pipe`, worktree `/home/julian/Projects/nanocrick-v5-pipe`, base `c4abb633`, head `45d1614a`. Not pushed. Nothing under `crates/`, `conformance/` or `gym/card-year/oracle/` is changed.

| Commit | What |
|---|---|
| `d02f46f6` | wire format: version 5, `LIMIT_SET`, response code 5, the three fields of AUTH |
| `ea3bc38f` | `card.limit`, the chain of four, `card.edge` and `card.issuer` at version 5 |
| `43aeceb0` | settlement: a cycle close sets the count to 0; the worked examples, the vectors and the invariants |
| `f90a5ecd` | the partition is judged by the operators of the rules version |
| `b926de1c` | tests only: idioms clippy asks for |
| `b2176eea` | one more requirement id at the window close |
| `45d1614a` | `card-year run` refuses a partition of four below version 5 before anything is made or removed |

`WIRE-DONE.md` describes the first commit and lists the arms left for the world lane. `NOTES.md` holds the order of the work and my own errors on the way.

## What was built

- **`src/ops/limit.rs`**, the operator `card.limit`. It owns AUTH bytes 40 to 47 and scratch byte 2, sets the first limit of an account, makes the limit test on every decision leg, and always passes the record on.
- **`src/ops/chain.rs`**: three operators up to version 4, and at version 5 `card.edge`, `card.network`, `card.limit`, `card.issuer`.
- **`card.edge`** accepts a `LIMIT_SET` at version 5. **`card.issuer`** answers code 5 between the test of the open account and the test of the amount, and drops a `LIMIT_SET`. Below version 5 it does not look at scratch byte 2.
- **Settlement**: a cycle close at version 5 sets `cycle_requests` to 0.
- **Partitions**: `Options::validate` accepts three or four operators, because it does not know the version. `start` judges the partition again after the manifest is read and before the stream. `card-year run` judges it, and that of every `--kill-at` plan, before a directory, a stream or a lock file exists.

## Runs

All under the machine lock, after a build with `--no-run`, no suspend in any of them. "Passed" counts single test functions.

| Run | At | Result |
|---|---|---|
| `cargo test -p nc-gym-card -p nc-gym-card-oracle --no-fail-fast`, 30 December 01:45 to 01:59 | `45d1614a`, the head | 41 targets, 2,997 passed, 0 failed, 17 ignored |
| `cargo test --release -p nc-gym-card --test settle` | the head | 208 passed, 0 failed |
| the whole leg, 00:25 to 00:46 | `b2176eea` | 2,994 passed, **2 failed**, 17 ignored |
| the whole leg, 29 December 22:48 to 23:02 | `d02f46f6` | 40 targets, 2,919 passed, 0 failed, 17 ignored |

The two failures at `b2176eea` were an error of this branch: `card-year run --partition 2,2` on a stream below version 5 generated the stream before it refused. `45d1614a` corrects it. A new test covers it for versions 1 to 4, for `--fresh` over existing results and for `--kill-at` plans. It fails on the tree without the correction (`red-5-partition-of-four.log`).

The logs are in `target/logs/` of the worktree: `leg-head-2.log`, `settle-release-2.log`, `leg-head.log`, `leg-wire-2.log`. The red runs from before the code are `red-1` to `red-4` beside this page. I did not run the base myself; the 2,911 of the brief are the coordinator's.

## Plants

An error was planted in the code, one at a time, and the named test programs were run. `plants.py` and `plants-2.py` hold the exact edits, `plants.tsv` and `plants-2.tsv` the results.

89 plants were made (S01 and Q01 are one edit, run against different programs). 88 were built and run, and each of the 88 turned at least one test red. The remaining one, W03 (two AUTH fields change places), does not compile, because the layout is checked at compile time.

- **The 38 misreadings of `limit_check.py`** are M01 to M38, without M36 (a `LIMIT_SET` behind END_OF_STREAM). M36 cannot be planted in this code: the engine stops reading there.
- **By test program, 14 of the 156 runs stayed green.** In each case another program caught the plant. Ten are runs of `request-limit`, whose streams hold no such record or slot (O01, O02, O04, O05, O11, O12, O17, O19, O26, O27); there `tests/ops.rs` catches it. O09 is caught in `tests/settle.rs`. O22, O23 and O24 are caught in one of the two places that test partitions.
- **O22 (four operators from version 4 on)** is caught by one unit test only and not through `start`.
- **When they ran.** The plants were made on the code as it stood before `45d1614a`, which changes the command line only. The runner first cut its list of red tests at eight names, so `plants.tsv` gives full counts but not every name.

## Requirement lines

Marked `[x]`, each with a test that cites it and was red without the code or under a plant:

| Lines | Tests |
|---|---|
| `LIMIT-001`, `004`, `005`, `011`, `012` | `tests/wire.rs` |
| `LIMIT-006` to `010`, `014` to `037` | `tests/ops/limit.rs`, and by record in `tests/request-limit/examples.rs` |
| `LIMIT-002`, `003` | `tests/request-limit/invariants.rs`, `tests/request-limit/vectors.rs` |
| `LIMIT-013`, `038` to `042` | `tests/settle/limits.rs`, examples, vectors |
| `LIMIT-043` to `047` (VL1 to VL5) | `tests/request-limit/invariants.rs`, at every barrier of every example and vector |
| `ENGINE-OPS-056` to `078` | `tests/ops/limit.rs`, `declarations.rs`, `obligations.rs`, `tests/alloc.rs` (`067`, `078`), `tests/settle/limits.rs` (`074`) |
| `ENGINE-TICK-035` to `038` | `tests/settle/limits.rs`, `tests/settle/index.rs` |
| `ENGINE-RUN-134` | `tests/run-start.rs` |

Left `[ ]`: `ENGINE-RUN-210`, `225` and `226`. They are built, and shown only one level down (`src/run/inputs/tests.rs`, `src/run/assemble_tests.rs`), because they speak of `start` and `assemble` under a manifest of version 5, which nothing accepts yet.

**`LIMIT-001` deserves a look.** It is `[x]` on the strength of `RunConstants` alone. A manifest of version 5 is still refused.

## Claims to check

1. **`card.limit` writes AUTH bytes 40 to 45 and nothing else** (`LIMIT-015`). The engine's ownership check would not notice a write to a LEDGER slot, so `on_a_slot_that_is_no_auth_slot_card_limit_changes_nothing_whatever_the_record` calls the operator directly. Plant O01 shows that only this test catches it.
2. **The worked examples K1 to K33** are read from their page. 665 values are compared, and each of the 33 tests fixes the number of its own.
3. **All 124 streams of `vectors.json`** are run by a host in the test, which calls the operators and the settlement itself, and in the engine. The host is needed for records behind END_OF_STREAM, which the engine never reads.
4. **Versions 1 to 4 are unchanged.** The evidence is the older suites, in which no pinned digest was changed, and the comparison of versions 4 and 5 without an accepted limit. Older tests that were edited: those that used 5 as the unknown version, those that refused every partition of four, and shared helpers that now also take version 5.

## Text

Nothing in the design text or in the wording of a line was changed.

- **`PROOF-530` and `PROOF-711` against `RUN-134`.** The two proof lines let `card-year run` refuse early what `Options::validate` refuses. `RUN-134` now makes `validate` accept a partition of four, so by the letter `run --partition 2,2` on a stream of version 4 may generate the stream first and then refuse. Two older tests say otherwise, and the whole leg caught it. I kept the early refusal (`check_partitions` in `src/proof/run_cmd.rs`). The proof lines should say it.
- **`OPS-066`** speaks of request number 65,535. An accepted leg cannot have it, since `N` is at most 65,535. It is tested on a direct call.
- **`OPS-061` and `OPS-064`** do not say what scratch byte 2 becomes for a decision leg whose address is no AUTH slot. I set 2, so the issuer cannot take such a leg as within a limit. `card.edge` rejects such a leg before.
- **A leg whose approval slot gives no 16-bit request number** on a limited account: the text is silent. It is refused and changes nothing. `card.edge` rejects it before.
- **`README.md`** of the card year names three operators and versions up to 4. I left it, because no run of version 5 can be started yet.

## Public items changed

`ops::chain::CHAIN_LEN` is replaced by `chain_len(rules_version)`. New: `ops::limit` with `CardLimit` and its constants, `record::limit_set`, `RecordKind::LimitSet`, `response::DECLINED_LIMIT`, `REQUEST_LIMITS`, the accessors of the three AUTH fields. `RULES_VERSIONS` is `1..=5`. The message of `Options::validate` for a bad partition says "3 or 4 operators". No published crate is touched.

## Breaks

None added to `BREAKS.md`. The late refusal of a partition was an error of this branch, made in `f90a5ecd` and closed in `45d1614a`, and not a defect of the base.

## Not verified, and what waits for the join

- No comparison with the oracle at version 5.
- No run of version 5 through a manifest: no `card-year run`, kill, simulator sweep or matrix.
- The topologies of the harness (`schedule.rs`, `matrix.rs`, `sim/runner.rs`, the finishing life of `with_finish`) still name partitions of three only. They belong to the `PROOF` lines of version 5.
- The time of the fast tier was not measured.
- `cargo fmt --check` fails on the base already, in many files, so it says nothing about this branch and I did not reformat. Clippy gives no warning that the base does not have: 116 distinct ones on the base, 115 here, compared by message and file.
