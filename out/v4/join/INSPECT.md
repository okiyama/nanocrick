MERGE

Object: branch `cc/v4-join`, worktree `/home/julian/Projects/nanocrick-v4-join`, commits `05663dce..7c39fd22`. I edited nothing there. My work is under `/tmp/claude-1000/s/932045526554/scratchpad/inspect-join.xuHbyJ`, called `D` below: `wt` is the untouched head, `wt2` carried the plants. Every test, `card-year` and model run was made under `/home/julian/Projects/machine.lock`.

A run of version 4 now takes its term and its late fees from the manifest. My own model of the rules gives the same final table, byte for byte, in every run I made. No finding blocks.

## Findings

1. **Not blocking: the guard of B-105 no longer guards its fix.** The fix was the call of `run_constants` in `check_inputs` (`gym/card-year/src/run/inputs.rs`). With that line removed, 1,774 tests stay green, the guard test among them (plant 11).
   - The reason is the one the author gives. At versions 1 to 4 no manifest that the reader accepts is refused by `run_constants`; I compared the ranges in `src/world/params.rs` and `src/wire/consts.rs`. A manifest of version 5 is refused one step earlier, by `check_lines`.
   - The test still proves something useful: `--fresh`, `compare` and a kill run remove nothing before `check_inputs` has refused. Moving the removal ahead of the check turned it red in both commands (plants 12 and 13).
   - `proof-design.md` section 12.1 calls the guard "the test that fails without the fix". That is no longer true of B-105 in `gym/card-year/BREAKS.md` (line 2244). The entry needs a sentence saying that its fix is now a second barrier which no file reaches. The author disclosed the fact on the page for the inspector, but not in `BREAKS.md`.

## What I ran and saw

**The whole leg**, `cargo test -p nc-gym-card -p nc-gym-card-oracle --no-fail-fast` at `7c39fd22`: exit 0, 2,911 passed, 0 failed, 17 ignored. **`cargo test --release -p nc-gym-card --test settle`**: exit 0, 203 passed. Both ran between 17:56:12 and 18:16:10 on Dec 29; the kernel log had 10 suspend lines before and after. The clone was clean afterwards.

By name, against my earlier leg of the world lane at `d6bbc4a0`: 11 names are gone, each a rename. Four came with the fix round of the world lane and five with the pipeline lane. The author renamed two: `a_manifest_of_rules_version_1_or_2_passes_the_check_of_its_lines` and `a_stopped_run_is_not_resumed_under_the_other_rules_version`; both now cover versions 1 to 4. No result changed. Against the author's own leg the 2,928 names and results are identical.

**Scope.** Nothing changed under `crates`, `conformance`, `gym/card-year/oracle` or `fixtures`. Under `src/proof` only `predict.rs` (one line) and its tests changed. No hash of 64 digits was added or removed, and no requirement line was reworded. Markers changed for exactly RUN-144, 147, 201, 205, 206 and LIFE-004. The version 4 pins stand in debug (the leg) and in release (my generated files): `c7bbd2d9...`, `4b403aa9...`, `b4f41615...`; so does the set `fees`.

**Markers.** Each of the six has a test that names it. RUN-144 is tested at versions 1 to 4, RUN-147 for every pair of versions in both directions, RUN-201 at 3 and 4. My plants against each turned such a test red, except for LIFE-004: plant 9, an empty `hold_days` line read as 7, changes no outcome of a run, because the reader still refuses the text. The author's plant for LIFE-004 is red by their log; I did not repeat it.

**Lines left open.** Both reasons are true. LIFE-003: `generate --rules-version 4` and `--world expiry` exit 64, so no flag or named set of a command makes such a manifest. WIRE-013: `src/proof/digest.rs:332` prints the line `rules` at version 2 only.

**The two world-check tests.** They now use terms a manifest can state (1 to 3,660), and a new test requires 65 for 0, 3,661 and `u32::MAX`. That agrees with world design section 7 ("any manifest that parses") and 7.2 ("has passed the reader").

**End to end, release build.** I ran ten streams and compared `export.bin`, `egress.bin` and `dlq.bin` with my Python model, which reads only `ingress.bin` and `ingress.manifest` (`D/py/judge.py`, `D/logs/e2e.log`). I compared all 64 bytes of every slot of all accounts, not a sample of 20. **0 slots differ in any run**; egress order and the reasons of the dead letters agree too. `run` exits 0, and `compare --epochs all` is equal in all ten.

| Stream | Expired | Late clearings marked | Dead letters | Late fees on statements |
|---|---|---|---|---|
| `expiry` | 174 | 0 | 0 | 15 |
| `hostile-expiry` | 223 | 1 | 26 | 16 |
| `expiry` with 1 late clearing | 175 | 1 | 0 | 15 |
| `expiry` with 3 late clearings | 177 | 3 | 0 | 15 |
| `expiry`, manifest edited to a term of 5 days | 177 | 0 | 0 | 15 |
| `payments` at version 4 defaults | 14 | 0 | 0 | 27 |
| `fees` at version 4, amounts 2,000 and 2,900 | 28 | 0 | 0 | 148 |
| the same, manifest edited to 1,234 and 567 | 28 | 0 | 0 | 115 |
| `fees` at version 3 | - | 0 | 0 | 208 |
| the same, edited to 1,234 and 567 | - | 0 | 0 | 179 |

`compare` covers 71 epochs of `expiry` and 70 of `hostile-expiry`; my model accepts as many CHECKPOINTs. Runs with 6 kills end in the same digest as the undisturbed ones (`1ee4b27c...`, `a83e48a4...`).

**Late fees at version 4.** They are the manifest's. Editing the amounts changes what is charged, to the cent my model expects (mostly 1,234 and 567, less where the minimum due is lower). Plant 1, "fees taken from version 3 alone", turns seven tests red, among them `the_late_fee_amounts_and_the_term_of_a_hold_come_from_the_manifest_from_the_version_on_that_has_them`. Plant 2, "term of the manifest ignored", turns twelve red.

**174 and not 180.** I retold the generator's draws from the seed. Of the 180 approvals never cleared, 174 reach the end of their term by the last step, 11 March 00:00, and are EXPIRED. Six do not, and are OPEN: slots 2284, 2288, 3336, 3578, 5827 and 6088, whose terms end on 12 to 14 March. The 22 approvals whose clearing lies beyond the range are OPEN as well, which makes the 28. This is what `approval-life-design.md` section 5 says: only a settlement step ends a hold. No requirement line or floor claims 180 expiries.

**The violations of `check`.** All are explained; none points at a defect of the run.

| Name | `expiry` | `hostile-expiry` | Cause |
|---|---|---|---|
| V2, V3, V4 | 24, 48, 2 | 23, 44, 3 | `src/proof/check.rs` counts payments at version 2 only and knows no late fee. This gap exists at version 3 already: the set `fees` gives 542 such violations. |
| V18 | 6 | 7 | It does not know the move from OPEN to EXPIRED. |

For every V2 to V4 line the difference between "expected" and "found" is exactly the payments and late fees of that account or statement, the value found is my model's, and the slots reported are exactly those I predict. Every V18 slot is EXPIRED in my model. `run --check-invariants` over `expiry` reports 174 V18, one for each expiry, and otherwise only V2, V3 and V4.

**B-105 by hand.** I followed the commands of the entry with the version line set to 4, 5 and 0, and with five edits of a finished `expiry` directory. `compare`, `run --fresh`, a kill run, `run` and `check` each exit 65 with `CARD-E-MANIFEST`, and every file but the locks stays as it was.

**The author's note on `generate`.** It is right, and it does not matter. The version named there reaches only `classify`, which treats versions 2 to 4 alike, so naming 3 gives the same bytes and counts. The same holds in `src/world/edited.rs`. Both plants survive (18 and 19).

**README, item "Rules that do not exist yet".** True at the head. `run` and `report summary` print `?` for the expired state; `report statements` leaves out payments and late fees; the `flags` lines of `run` and `report summary` name neither the mark nor its count over a stream with one late clearing; `check` and `run --check-invariants` report violations; no command makes a version 4 stream. `report decisions` does name the state EXPIRED and the posted amount of the late clearing, without the mark.

## Plants

20 of my own, run against the library and nine test targets (1,774 tests, all green without a plant). 17 were caught, 3 survived. List with failing tests: `D/outcomes.txt`; sources: `D/plants.py`.

- Survivors: 11 (finding 1), 18 and 19 (no observable difference).
- Caught: fees from version 3 alone; repeat amount replaced by the first; term ignored; term capped at 31; version 3 run as 2; version 4 refused by `check_lines`; run tag blind to the term, and to the repeat amount; a foreign tag accepted at 4; an empty `hold_days` line read as 7; `--fresh` and `compare` removing before the check; the oracle given a longer term, and no repeat amount; `check` and `mutate` accepting impossible terms; another default term.

## Not verified

- The 17 ignored tests, and any attack suite over version 4.
- The violations of `check` were classified line by line in seven of the ten streams, not in the one with 3 late clearings nor in the two edited ones with a term of 5 days and with fees at version 3. The edited term of 5 days also brings 54 `approval_flags` lines: purchases are declined there whose clearings are still in the stream. The flags themselves agree with my model.
