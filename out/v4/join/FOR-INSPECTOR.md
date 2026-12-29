# For the inspector: the joining step of rules version 4

Branch `cc/v4-join` in `/home/julian/Projects/nanocrick-v4-join`, from `05663dce` to `7c39fd22`, four commits:

- `7c978748` the tests alone (red)
- `980fe623` the code
- `68252a56` markers and README
- `7c39fd22` one doc comment of a test, nothing else

No change under `crates/`, `conformance/` or `gym/card-year/oracle/`; no wording of a requirement line changed; no pin or fixture changed; no entry added to `BREAKS.md` (it still ends at B-105).

## Claims to check

1. **World (item 1).** `src/world/check.rs`, `generate.rs` and `mutate/targets.rs` pass the term of the parameters. The four places name the version of the parameters themselves. `Rules::wire_version()` is removed: it lowered a version to the highest one `wire` follows, and `wire` follows 4, so it had already given 4 at the merge head and no longer did anything.
2. **Hand-made terms (item 2).** The two tests of `tests/world-check/holds.rs` now stay within what a manifest can state: 3,660 in place of `u32::MAX`, and 1, 2, 3,660 in place of 0, 1, 2. A new test says that 0, 3,661 and `u32::MAX` are refused with 65.
3. **Run constants (item 3).** `src/run/constants.rs` takes both late fee amounts and the term. The doc comment says which accepted manifests the rules refuse: only those of an unknown rules version.
4. **Oracle (item 4).** `oracle_params` passes the term.
5. **Lines marked `[x]`:** `ENGINE-RUN-144`, `147`, `201`, `205`, `206`, `RULES-LIFE-004`. `ENGINE-TICK-031` was `[x]` already; it now has a test through `assemble`.
6. **B-105 (item 6).** The guard test runs with a manifest that says 4 and with one that says 5.
7. **End to end (item 7)** and **README (item 8)**, below.

## Lines left open

- `RULES-LIFE-003`: the default of 7 days. Through the library it holds (`a_named_set_that_has_no_term_of_a_hold_gets_seven_days_in_the_manifest_of_its_version_4`). No flag or set of a command reaches version 4: `--rules-version 4` and `--world expiry` exit 64. `RULES-WIRE-143` is open at version 3 for the same reason.
- `RULES-WIRE-013`: the manifest records the version, the output of `run` does not. It prints the line `rules` at version 2 only, so a run of version 4 prints none, which is what a run of version 1 prints. `PROOF-582` is open for the same gap.
- Not in my list and not touched, but perhaps ready to be judged: `ENGINE-RUN-037` and `PROOF-206`. My tests name both for version 4. I did not check what else holds them open.

`ENGINE-RUN-200` stood `[x]` at the merge head although the fees of a version 4 manifest were dropped there; it holds now.

## Red first

- `leg0-05663dce.log`: the whole leg at the merge head, 2,752 passed, 140 failed, 17 ignored. The failures are in `world-check` 85, `lib` 35, `world-gen` 11, `world-mutate` 5, `world-params` 4. The brief says 137; I did not look for the difference.
- `red1-7c978748.log`: my tests against the old code. Of the tests I added or extended outside the world leaf, 20 fail: 2 in `proof::predict`, 8 in `run-assemble`, 8 in `run-start`, 2 in `settle`.
- Nearly all of them stop at the same first reason, "HOLD_DAYS must lie in 1 ..= 3660, got 0". That shows the term is missing, not that each test sees its own defect. The plants below show that.
- Green from the start, and so never seen red by me: the version 5 half of the B-105 guard, `the_tick_function_is_called_once_with_a_settlement_under_version_3_and_its_late_fee_amounts`, `a_run_of_version_4_with_a_term_outside_the_rules_is_refused_and_changes_no_file`, and `a_manifest_of_a_rules_version_from_1_to_4_passes_the_check_of_its_lines`.
- The two new tests for impossible terms (`world-check`, `mutate`) were written after the code. Only the plants show them red.

## Plants

`plants.py CLONE build`, then `plants.py CLONE run` under the machine lock. Results in `plants.log`; the last two rows are from `plants2.log`.

| Plant | Red | For |
|---|---|---|
| `check-term-0`, `check-term-7` | 85, 1 | item 1 |
| `mutate-term-0`, `mutate-term-7` | 34, 1 | item 1 |
| `generate-term-0` | 11 | item 1 |
| `check-names-3`, `mutate-names-3` | 1, 1 | item 1; red only through the refusal of an impossible term |
| `generate-names-3` | **0** | item 1; versions 3 and 4 encode every record alike, so no test can see it. I planted nothing in `edited.rs`, where the same holds |
| `fees-lost-at-4`, `fees-exchanged` | 6, 7 | item 3 |
| `term-7`, `term-plus-1` | 11, 8 | item 3, `RUN-205`, `TICK-031` |
| `no-expiry`, `runs-version-3-for-4`, `version-4-unknown` | 41, 8, 16 | `RUN-144`, `TICK-031` |
| `oracle-term-0`, `oracle-term-7` | 2, 2 | item 4 |
| `tag-without-the-version`, `-the-fees`, `-the-term` | 10, 6, 6 | `RUN-147`, `201`, `206` |
| `missing-term-is-7` | 1 | `LIFE-004` |
| `default-term-5` | 1 | the test that names `LIFE-003` |
| `refusal-too-late` (no `run_constants` in `check_inputs`) | **0** | item 6: `check_lines` refuses first |
| `versions-not-judged-before` (neither of the two) | 2 | item 6: the guard test is one of them |

`plants.log` shows 2 red for `refusal-too-late`. That figure is wrong: `proof-core` starts the `card-year` binary, and in the batch run that was the binary of the last plant built. `plants2.log` builds and runs the two one after the other. `proof-compare` starts the binary too, so its green under the two oracle plants says nothing; it has no stream of version 4 anyway.

## End to end

    out/v4/join/e2e/run.sh CLONE DIR LOG        (builds release, makes both streams with e2e/make_v4.rs, runs every command)
    out/v4/join/e2e/more.sh CARD_YEAR DIR       (kills, --check-invariants, a single late clearing, reports, refusals)

Run at `980fe623`; what they printed is in `e2e/run1.log` and `e2e/more1.log`. `e2e/table.py` reads the files by the byte layouts of the rules and uses no code of the repository.

| | `expiry` | `hostile-expiry` |
|---|---|---|
| ingress | `c7bbd2d9…`, identity `4b403aa9…` | `b4f41615…` |
| `run` | exit 0, 0 dead letters, 1,044 in egress | exit 0, 26 dead letters |
| expired in the last table | **174** | 223, one of them posted and marked (slot 1919, flags 4) |
| `compare`, last epoch and `--epochs all` | exit 0, equal at 71 epochs | exit 0, equal at 70 epochs |
| `check` | exit 1, 80 violations: V2 24, V3 48, V4 2, V18 6 | exit 1, 77 violations: V2 23, V3 44, V4 3, V18 7 |
| `report summary` | exit 0, `?:174` among the states | exit 0, `?:223` |

**174, not 180.** 202 approvals have no clearing in the stream: the 180 never cleared and the 22 whose clearing lies beyond the range. Of the 202, 174 are expired and 28 are open. `table.py` lists all 28: each term ends on 12 to 14 March 2028, after the last settlement step (11 March, 00:00). The 22 are all among the 28, because a manifest's term is never shorter than its longest clearing delay (`WORLD-385`), so a hold whose clearing lies beyond the range cannot end inside it. That leaves 6 of the 180 open, and 180 − 6 = 174. The split 22 + 6 is this argument; the files show only 28.

Also seen: a run with 5 kills (`--kill-seed 7`) ends in the digest of the undisturbed run, `1ee4b27c…`. `mutate` with one `clearing_after_expiry`, then `run`, gives no dead letter, and `compare` is equal at all 71 epochs.

**Not mine to repair, for the later lanes:** `check` and `run --check-invariants` report violations over a correct run; `run` and `report summary` print `?` for the state EXPIRED; `run` prints no line `rules`; no command shows the flag AFTER_END (`FLAGS` in `src/proof/digest.rs` has two of three); `report statements` leaves out payments and late fees.

## Item 6: can `run_constants` still refuse what the reader accepts?

At versions 1 to 4, no. The reader's ranges are those of the rules or narrower, and `every_manifest_the_reader_accepts_at_a_known_version_gives_run_constants_also_at_the_ends_of_its_ranges` tries the ends. Only a manifest of an unknown version passes the reader and is refused. In `check_inputs` that happens one step earlier, in `check_lines`, so the call of `run_constants` there is a second guard that no file reaches. The guard test's old manifest, which says 4 without a term, is now refused by the reader.

## Forks I settled

- **Terms no manifest can state.** `check` accepts "any manifest that parses" (world design §7), "has passed the reader" (§7.2), and the reader refuses a term outside 1 to 3,660. So the tests keep to that range, and a hand-made term outside it is 65, as the function's doc comment already said of refused parameters. The other reading, judging such a manifest anyway, would need `check` to hand the rules a term that is not the manifest's. No requirement line covers a hand-made manifest.
- **`HOLD_DAYS` added to a list in `engine-design.md` §5.1** ("The run constants have one source"), which named every other constant. Design prose, not a requirement line.

## Not verified

- That the term `generate` passes is the right one: any term from 1 to 3,660 gives the same bytes there, so only a missing one can be seen. The same holds for `check` and `mutate` as to their verdicts; there the refusal of an impossible term shows that it is passed.
- The slow tests that the leg ignores (17).
- `check`'s violations one by one: I counted them by invariant and did not trace each to its cause.

## Final runs

- `leg1-68252a56.log`: the whole leg, 2,911 passed, 0 failed, 17 ignored, exit 0. No suspend during it (10 in the kernel log before and after).
- Compared by name (`cmp.py`) with `pipe/leg3-201321c4.log` (2,836) and `world/leg-6427a33f.log` (2,834): no test changed its result, and every test that either lane added is there. Two tests of both lanes are gone, because I renamed them when I widened them: `a_stopped_run_is_not_resumed_under_the_other_rules_version` (now `…_another_…`) and `a_manifest_of_rules_version_1_or_2_passes_the_check_of_its_lines` (now `a_manifest_of_a_rules_version_from_1_to_4_…`). 21 names are new against the merge head, those two included.
- `settle-release.log`: 203 passed, exit 0.
- `proof-core-final.log`: `proof-core` once more at `7c39fd22`, 234 passed. The whole leg was not repeated for that comment.
