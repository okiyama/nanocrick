# Inspection of the pipeline of rules version 5

Object: branch `cc/v5-pipe`, commits `c4abb633..45d1614a`. Inspected on 30 December 2026 from copies of the tree. The worktree was not touched and still stands at `45d1614a` with no local change.

## Verdict: MERGE (into `cc/v5`)

The operators and the settlement step do what the text of version 5 says on every stream I ran, versions 1 to 4 give the same bytes as before, and no refusal I tried changed a file. There are no blocking findings. There are five non-blocking ones. Finding 1 makes a requirement line that is marked `[x]` untrue, so it should be settled at the join at the latest.

## Blocking findings

None.

## Non-blocking findings

### 1. `card-year run` reads the manifest before `check_inputs` does, and so gives the wrong refusal for some manifests

**Place.** `check_partitions`, `gym/card-year/src/proof/run_cmd.rs:91`, new in `45d1614a`.

**What is wrong.**

- `PROOF-540` is marked `[x]`. It says that `run` obtains the manifest by calling `check_inputs` "before it reads `ingress.manifest` or `ingress.bin` in any other way". `check_partitions` now reads and parses `ingress.manifest` first. The lane's pages do not mention this.
- The early look also changes the answer. It takes any version above 5 to have four operators. With a manifest of an unknown version and a partition of three, the program blames the partition (exit 64) and not the manifest (exit 65). `RUN-045` puts the content of the manifest before a partition that does not fit its chain.

**How I know.** I took a finished version 1 directory, set `rules_version = 6` in its manifest and recomputed the identity:

| Command | Base | Head |
|---|---|---|
| `run --dir d --partition 1,1,1` | 65, `rules_version is 6, this program follows 1 to 4` | 64, `partition [1, 1, 1] does not split the 4 operators of rules version 6` |
| `run --dir d --fresh --partition 3` | 65 | 64 |
| `run --dir d --kill-at …@1,2/…` | 65 | 64 |

The same happens with `rules_version = 5`, which the program also refuses today. No file changed in any of these runs. The harm is a misleading message and exit code.

**Smallest fix.** Let `check_partitions` return `Ok` when the version is not in `RULES_VERSIONS`, so that `check_inputs` names the manifest. Then add to `PROOF-540` that `run` may read the version from the manifest beforehand to judge partitions. A test with a version 6 manifest and `--partition 1,1,1` should hold it.

### 2. A manifest that says version 5 is refused by accident, with a message about something else, and no test holds the refusal

**Place.** `check_lines` and `check_inputs` in `src/run/inputs.rs`, and `RULES_VERSIONS` in `src/wire/consts.rs`.

**What is wrong.**

- `RULES_VERSIONS` now contains 5, so the check that said `rules_version is 5, this program follows 1 to 4` lets such a manifest pass.
- A manifest with the lines of version 1 is then refused only because the manifest reader has no `hold_days` for it: `HOLD_DAYS must lie in 1 ..= 3660, got 0`.
- For version 6 the program says that it "follows 1 to 5", which is not so yet.
- The older tests that used 5 as the unknown version were moved to 6, so none covers 5.

**How I know.** I relabelled finished directories of versions 1 to 4 as version 5 and ran `run` (plain, `--fresh`, `--kill-seed`, `--kill-at`, `--check-invariants`), `compare`, `check`, `report`, `life` and `life --raw`. All refused with 65, or with 64 as in finding 1, and changed no file. `mutate` refused the base with 65 as before.

**Smallest fix.** None is needed if the world lane is joined next, because it brings the version 5 manifest. If `cc/v5` stands alone for any time, one test that a manifest of version 5 is refused with 65 is enough.

### 3. The test for `TICK-037` does not try "any content" of the limit bytes

**Place.** `Run::tick_at_4_and_5`, `tests/settle/limits.rs:27`.

**What is wrong.** It fills all eight bytes `40..48` of an AUTH slot with one value. `request_limit`, `cycle_requests` and `limit_next` are therefore always equal and never 0. The line says that the bytes settlement writes are the same for any content.

**How I know.** Two of my planted errors pass every test program I ran them against (`ops`, `request-limit`, `settle`, `alloc`):

- I28: settlement lowers a count that is above the limit to the limit.
- I24: a cycle close sets the count back only for an account with a limit. `LIMIT-039` says "whether or not the account is limited".

Neither changes any legal stream, because a count never exceeds its limit and is 0 without one. They break the two lines only on tables that no stream brings about.

**Smallest fix.** Fill the three fields with different values, one of them a count above its limit and one a count with limit 0.

### 4. No test tells the version of the stream from the version of the flags

**Place.** `check_partitions`, the branch for a directory that holds a manifest.

**What is wrong.** Plant J02 judges an existing stream by the version of the command line's flags. All 235 tests of `proof-core` pass with it. Today both versions always have three operators, so the plant changes nothing. Once a version 5 stream exists, `run --dir d --partition 2,2` over it depends on this branch.

**Smallest fix.** At the join, add a test that runs a version 5 directory without `--rules-version` in a partition of four.

### 5. No worked example or vector crosses request number 32,768

**What is wrong.** The pipeline is right there (part A), and `tests/ops/limit.rs` notices a signed comparison. The 33 examples and 124 vectors do not. They are what the two programs share, so the hole that the oracle's inspector found is still open in them.

**Smallest fix.** Add one vector whose numbers cross 32,768 and reach 65,534.

## What I ran

Every run was under the machine lock, after a build. The kernel log shows no suspend on 30 December.

### A. Version 5 against the independent model

I wrote three generators of my own. The expected tables, egress and dead letters come from the text inspector's model. My harness runs the lane's chain and settlement in the engine's simulator and compares:

- the whole slot table after every TICK;
- the image at the last barrier and at every stop;
- egress, and dead letters with their reasons.

It uses all partitions of three and of four and several batch and ring sizes. At barriers where the text allows it, some runs change from version 4 (three operators) to 5 (four) or back.

| Set | Streams (of version 5) | Records | Tables after a TICK | Images at stops | Changes 4 to 5 / 5 to 4 | Differences |
|---|---|---|---|---|---|---|
| Small mixed set | 200 (136) | 43,444 | 14,103 | 7,349 | 204 / 167 | **0** |
| Large mixed set | 4,000 (2,663) | 846,710 | 273,419 | 73,917 | 2,340 / 1,855 | **0** |
| Counts above 255 and above 32,768 | 8 (8) | 169,075 | 1,000 | 144 | none | **0** |
| Request numbers across 32,768 and up to 65,534 | 64 (64) | 27,247 | 3,510 | 935 | 6 / 3 | **0** |

The oracle at `c73a4fde` gave the same tables on all four sets.

**The hard places are in the large set.** It holds:

- 21,114 requests refused below `limit_next`, of which 13,554 still had room in the limit;
- 11,077 refused with the limit used up, and 20,849 within it;
- 2,579 cases of legs from before the limit repeated after it;
- 11,848 kind 6 records built to fail one check, and 2,325 second limits;
- 883 limits stamped the day before the year;
- 3,275 tests of request numbers above 255;
- 4,640 expired holds and 1,065 late fees on limited accounts;
- 9,850 payments out of turn;
- 4,300 counts set back from above 0.

**Stops.** The small set, the count set and half of each other set were stopped and resumed at every barrier. The rest were stopped at one or two.

**The extra hard place, 32,768.** The 64 streams make 10,184 limit tests on limited accounts:

- 9,409 have a request number above 32,767, and 3,216 have number 65,534;
- 6,134 meet a `limit_next` of 65,535;
- in 455 a signed 16-bit comparison gives another answer.

I planted that comparison and three relatives in `card.limit`:

| Plant | Red tests in `tests/ops.rs` | `request-limit`, `settle`, `alloc` | Differences on my 64 streams |
|---|---|---|---|
| I51 number and `limit_next` compared as signed 16 bits | 3 | none | 236 |
| I52 compared by the sign of their 16-bit difference | 3 | none | 137 |
| I53 `limit_next` kept in 15 bits | 1 | none | 223 |
| I54 number 65,534 refused | 3 | none | 164 |

The pipeline's tests do notice, unlike the oracle's. The one that catches all four is `a_request_is_tested_against_the_limit_by_the_first_row_of_the_table_that_applies`, which tries both sides of 32,768 and the top of the range on direct calls. My 4,000 mixed streams do not notice any of the four.

### B. Versions 1 to 4

- **Same streams through both builds.** I ran the 1,337 streams of versions 1 to 4 of the large set through the base and the head, each with a stop at every barrier: 286,218 records, 93,748 tables, 47,465 stops. The two outputs of 11,350,310 bytes are identical.
- **The two release programs side by side.** I used `short`, `payments`, `hostile` and one stream each of versions 3 and 4, with `run`, `export`, `check`, `check-stream`, `report`, `compare` and four partitions. Exit codes, printed text and every file are the same. Seeded kill runs at versions 1 to 4 also print the same text and leave the same files; I left the lives' own logs and the schedule out of that comparison.
- **Pinned digests.** None was changed, and the suites that hold them pass.

### C. The operator and the engine's rules

- **What it writes.** `card.limit` declares AUTH bytes 40 to 47 and scratch byte 2, and writes bytes 40 to 45. It checks the address itself. The test for `LIMIT-015` calls it directly on slots of every kind and compares the whole slot, so it notices a write to a LEDGER slot, which the engine's ownership check cannot.
- **Allocation.** `tests/alloc.rs` calls the four operators and settlement directly under a counting allocator. My three plants that allocate (issuer on code 5, limit used up, cycle close) all turn it red. The cases that go through the engine have no version 5 stream yet.
- **Other crates.** Nothing under `crates/`, `conformance/` or `gym/card-year/oracle/` changed, and no `Cargo.toml` or `Cargo.lock`.
- **Public items changed**, all in the unpublished `nc-gym-card`:
  - `ops::chain::CHAIN_LEN` became `chain_len(rules_version)`.
  - New: `ops::limit` with `CardLimit` and its constants, `record::limit_set`, `RecordKind::LimitSet`, `response::DECLINED_LIMIT`, `REQUEST_LIMITS`, and the accessors of three AUTH fields.
  - `RULES_VERSIONS` is `1..=5`, and `Options::validate` accepts and describes three or four operators.

### D. Refusals

Each call ran on a fresh copy of a directory with results. I compared content, size, time, inode and mode of every file before and after.

- **Partitions that do not fit, versions 1 to 4:** 288 calls (18 partitions, with `--partition`, `--fresh`, `--kill-at` and `--keep-images`). All exit 64 and change nothing.
- **`life` with a partition of four below version 5:** 64, and 78 with `--raw`. Nothing changes.
- **Version 5 without a manifest that knows it:** see findings 1 and 2. `--rules-version 5` is refused with 64, and nothing is created.
- **`export` and `check-stream`** do not refuse a relabelled directory. The base does not either.
- **Odd directories** (a file, a link loop, a dangling or unreadable manifest, a FIFO, no permission): without a partition of four the answers equal the base's. With one, the base said 64 and the head reports the directory or manifest error instead (74, 66 or 65). No line forbids that.

I found no sibling of the defect that `45d1614a` corrects.

### F. The whole leg at `45d1614a`

| Run | Result |
|---|---|
| `cargo test -p nc-gym-card -p nc-gym-card-oracle --no-fail-fast`, 03:55 to 04:08 | 41 targets, 2,993 passed, **4 failed**, 17 ignored |
| The three test programs with those four, run again | all four pass |
| `cargo test --release -p nc-gym-card --test settle` | 208 passed, 0 failed |

The four failures came from my copy: it was a plain archive, and all four stopped with "not a git repository". I made the copy a repository and ran them again. Together this agrees with the author's 2,997.

## Plants of my own

I planted 58 errors: 53 in the operators, wire format, settlement, options and stream checker, and 5 in the command line. **51 were caught and 7 survived.** One further edit (I14) turned out to have no effect and is not counted. None is a copy of an author's plant, but five are close relatives of one: a refusal beyond the log that leaves `window_next` (I18, M30), a limit addressed to the ledger (I36, W02), a limit that starts from `window_next` when the log is not empty (I49, M25), the partition not judged in `check_inputs` (I50, O21) and `limit_next` in fewer bits (I53, M37).

Each plant ran against the test programs of the part it changes, not against the whole leg. The copy with the plants was no git repository, so one library test about the platform failed there without any plant too. I did not count it.

| Survivor | Judgement |
|---|---|
| I24 count set back only for a limited account | Same on every stream. Gap in the test of `LIMIT-039` (finding 3) |
| I28 settlement lowers a count above the limit | Same on every stream. Gap in the test of `TICK-037` (finding 3) |
| J02 an existing stream judged by the version of the flags | Same until a version 5 stream exists. Then a gap (finding 4) |
| J03 partition not judged in the check before the look at standard output | The second call in `run_with` refuses the same request. Differs only when standard output cannot be written, which no test tries with a partition of four |
| J04 partition not judged in `run_with` | The same, the other way round. Matters only to callers that skip the command line |
| I45 `check-stream` lets the fields of a `LIMIT_SET` pass | No accepted manifest reaches this arm yet. For the world lane. I ran it against `wire` and `world-check` only |
| I46 `check-stream` takes a `LIMIT_SET` on any slot | As I45 |

## Requirement lines and the author's questions

Every line that the lane set to `[x]` has a test that cites it. Apart from `TICK-037` and the clause of `LIMIT-039` in finding 3, I found none whose test does less than the line says. No line's wording changed.

1. **Is `LIMIT-001` `[x]` on run constants alone enough? Yes.** The line speaks of accepting run parameters, and `RunConstants::new` is where they are accepted. `WIRE-124` is tested the same way. That a manifest of version 5 is accepted is the matter of other lines, which stay open.
2. **`PROOF-530` and `PROOF-711`: keep the early refusal and change the text.** The program does what both lines say, and more. By the letter neither covers a partition of four below version 5 any longer. Both should say: "If `Options::validate` refuses the options, or their partition does not split the operators of the rules version of the stream in the directory, or of the world to be generated where there is none, then …". `PROOF-540` has to change too, which the author did not report (finding 1).
3. **`RUN-210`, `225` and `226` staying `[ ]`: right.** They name `start` and `assemble`, both of which take a manifest. The unit tests reach only `fits` and `build_with`. They can be marked when a version 5 manifest runs through both.

## Not verified, and what must wait for the join

- **Not run:** `card-year attack mutants` with the edited `mutants.txt`, the 17 ignored tests, the packaging check, `fmt` and `clippy`. I did not repeat the author's 89 plants.
- **Not read in full:** `docs/lid/workflow.md`.
- **Must wait for a version 5 manifest:** `card-year run`, `--fresh`, kill runs, `compare`, `check` and `report` on a real version 5 stream; `RUN-210` to `RUN-227`; allocation through the engine at version 5; and the invariants of `LIMIT-048` to `051`. My changes between versions 4 and 5 were made in the simulator with constants built directly, not through `Options::apply_version`, which does not exist yet.
- **One shared risk.** My expected values come from the text inspector's model. A misreading shared by that model, the oracle and the pipeline would not show.
