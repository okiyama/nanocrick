# Rules version 5 in the wire format and the pipeline: for the inspector

Branch `cc/v5-pipe`, worktree `/home/julian/Projects/nanocrick-v5-pipe`, base `c4abb633`. The sections below describe `45d1614a`; the section *Fix round* at the end describes the head, `836f517e`. Not pushed. Nothing under `crates/`, `conformance/` or `gym/card-year/oracle/` is changed.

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

## Fix round

It answers `INSPECT.md`. Head `836f517e`, five commits after `45d1614a`. Nothing under `crates/`, `conformance/`, `src/world/` or `gym/card-year/oracle/` is changed, and no requirement text or marker.

| Commit | What |
|---|---|
| `797da1b2` | findings 1, 2 and 4: `run_cmd.rs`, `inputs.rs` and their tests |
| `6f488d17` | findings 3 and 5: tests only |
| `7fedf28d` | `BREAKS.md` B-106 |
| `6909af51` | tests only: an idiom clippy asks for |
| `836f517e` | one more test for finding 1, after my own plant F02 survived |

### The findings

I checked each against the tree first. All five hold, and none is declined.

1. **The manifest was read before `check_inputs`.** Closed. I ran the inspector's commands on the base and on `45d1614a`: 65 against 64, as he says. `check_partitions` now takes the version from `check_inputs` and no longer reads the manifest itself. `check_inputs` judges the partition after the manifest and before the stream, as `RUN-045` has it. Any other refusal is left to the later call under the lock, so its place among the other checks is that of the base. This is break **B-106**.
   - The answer differs from the base in one case. Over a manifest of an unknown version, a partition of *four* gave 64 on the base and gives 65 now. `RUN-045` asks for that.
   - The early look now reads and hashes the stream, and it is made twice, once for the command line and once in `run`. It is made only when the command names a partition or a plan. On a stream of 10 MB I measured no difference between the release programs of the base and of the head (six runs of 160 to 202 ms). I did not measure a year.
2. **A manifest of version 5 was refused by accident.** Closed in `src/run/inputs.rs`. A version is followed when the rules know it *and* `Rules::of` has its parameters. The message is again `rules_version is 5, this program follows 1 to 4`. When the world lane brings `Rules::V5`, the refusal and the number in the message change by themselves. The tests that use 5 as a refused version then have to change; see *For the join*.
3. **The limit fields of the `TICK-037` test were all equal.** Closed. Every TICK of the settlement tests is now held against version 5 three times. Each account has in turn a count above its limit, a count without a limit, and a count below its limit.
4. **No test told the version of the stream from that of the flags.** Closed, without waiting for a stream of version 5: the refusal names the version, and the test asks for the number. It runs streams of versions 1, 3 and 4 with flags that mean version 1 or 2.
5. **No test of `request-limit` crossed 32,768.** Closed by `tests/request-limit/numbers.rs`: two accounts, request numbers from 1 to 65,534, with every count and next number worked out by hand from the text. The run is also held against VL1 to VL5 and the engine. `vectors.json` is unchanged, so the hole in the shared vectors, which the inspector names, is still there for the oracle.

### Red before the correction

`red-6-fix-round.log`: the new tests on the code of `45d1614a`. Four tests fail there: the two over manifests in `proof-core`, and those in `run-start` and `run::inputs`. The new test over partitions stops at its first row, a partition of four over version 0; the inspector's own case, version 6 with `1,1,1`, is shown on all three programs in `refusals.txt`. The tests for findings 3, 4 and 5 pass there, as they should, because the code was right. Plants show that they work.

### Plants

`plants-fix.py` has the edits and `plants-fix.tsv` the results. 14 plants, 23 runs of a test program, every plant caught by at least one: I24, I28, I51 to I54 and J02 to J04 of the inspector, and F01 to F05, which break the correction. The four about request numbers (I51 to I54) each turn exactly the new test of `request-limit` red. F02, which reports a refused manifest ahead of its place in the order, survived at first; `836f517e` closes it.

Of the inspector's seven survivors, five are closed (I24, I28, J02, J03, J04). **J03** was already caught at `45d1614a` by `tests/limits.rs`, a program that he did not run against it. **I45 and I46** stay: they are in `check-stream` (`src/world/check.rs`), which is the world lane's, and no accepted manifest reaches them.

### Sweep of refusals

`sweep.py partitions`, with the program of `797da1b2`: 18 partitions in 8 forms (`--partition`, `--fresh`, `--kill-at` with one and two plans, `--keep-images`, `--check-invariants` and combinations) over finished runs of versions 1 and 2. That is 288 calls, each on a fresh copy. All exit 64, and content, size, time, inode and mode of every file are as before. The calls are mine, not the inspector's list. The commits after `797da1b2` change no program code.

### Runs at the head

Under the machine lock, 30 December 10:15 to 10:32, from the worktree, no suspend.

| Run | Result |
|---|---|
| `cargo test -p nc-gym-card -p nc-gym-card-oracle --no-fail-fast` | 41 targets, 3,001 passed, 0 failed, 17 ignored |
| `cargo test --release -p nc-gym-card --test settle` | 208 passed, 0 failed |

3,001 is four more than at `45d1614a`, the four new tests. Logs: `target/logs/leg-head-3.log` and `settle-release-3.log`. Clippy names nothing in the changed files that the base does not have.

### Proposed wording for the text commit of the join

- **`PROOF-530`** — If `Options::validate` refuses the options that the flags of `card-year run` give, or their partition does not split the operators of the rules version of the stream to be made, or of the stream in the directory where `check_inputs` finds nothing to refuse before the partition, then `card-year run` shall exit 64 before it creates a directory, generates a stream or takes a lock.
- **`PROOF-711`** — If `Options::validate` of the engine leaf refuses the topology of a `--kill-at` plan, or its partition does not split the operators of the rules version of the stream to be made, or of the stream in the directory where `check_inputs` accepts that stream, then `card-year run` shall exit 64 before it creates a directory, takes a lock or starts a life.
- **`PROOF-540`** — When the run directory holds a stream, found or just generated, `card-year run` shall obtain the manifest, and with it the rules version by which it judges a partition before it takes a lock, by calling `check_inputs` with the options its flags give, before it reads `ingress.manifest` or `ingress.bin` in any other way.

`PROOF-540` is true at the head as it stands. The addition only says why there is a call before the lock.

### For the join

- With `Rules::V5` these tests have to stop using 5 as a refused version: `a_manifest_of_another_rules_version_is_refused` (`src/run/inputs/tests.rs`), `a_manifest_of_another_rules_version_or_with_a_wrong_derived_line_is_refused` (`tests/run-start.rs`), `a_command_removes_nothing_before_it_refuses_a_manifest_that_gives_no_run_constants` and `every_command_names_the_unknown_version_of_a_run_directory_whose_manifest_has_the_lines_of_version_2` (`tests/proof-core/versions.rs`), and `a_manifest_that_is_refused_is_refused_for_itself_whatever_partition_the_run_or_a_plan_has` (`tests/proof-core/pipeline.rs`). Some may stay green, where the manifest lacks the lines of version 5.
- `RUN-144` is `[x]` since the text commit and names version 5. `start` cannot run a stream of version 5 yet, so the marker is ahead of the program until the world lane is merged. I did not touch it.
- A run of a version 5 directory in a partition of four, without `--rules-version`, still wants its test (finding 4, the inspector's fix).
