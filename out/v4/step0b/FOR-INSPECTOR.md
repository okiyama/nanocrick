# Step 0b: the closed version 3 in the version 4 line

Branch `cc/v4-v3c`, head `7e39528e`, not pushed. From `5b469583`:

| Commit | What |
|---|---|
| `41dac191` | merge of `cc/card-year` at `84593f62` (parents `5b469583`, `84593f62`; base `e1e45c60`) |
| `e96e7454` | RULES-STMT-103 named at `a_statement_of_version_3_shows_the_fee_the_total_and_the_greater_amount_before_the_mark` (`tests/proof-core/fees.rs`) |
| `7e39528e` | `rules-design.md` §6.4: the heading "Fees" and the itemizing of 12 CFR 1026.7(b)(6)(iii) are left out; the README's list of what a statement lacks names them too |

`crates/` and `conformance/` are as at `5b469583`. `BREAKS.md` is unchanged: B-001 to B-107, no gap, none twice; version 3's side did not touch it.

**Open lines: 147 before, 106 after** (proof 116 to 83, rules 25 to 19, engine 2 to 0, approval-life 4, world 0). By script: `grep -rcE '^- \[ \]' docs/intent/gym/card-year --include=*specs.md`. `logs/specs-check.txt`: no id lost, none twice.

## The seven conflicts

| File | Resolution |
|---|---|
| `engine-specs.md`, `rules-specs.md` | By requirement id, text and marker merged apart (`specs_merge.py`, `decisions.py`). Texts are version 4's where it had widened them |
| `proof-design.md` §13.2 | Version 3's closing took out the row about allocation while a late fee is charged; it stays out. The row about seeded kills at version 3 is version 4's wording, which knows `expiry`. **Changed by hand:** the row about allocation while looking for holds said that §11.4's streams have version 1 or 2; it now says 1, 2 or 3 |
| `README.md`, "Rules that do not exist yet" | Version 4's item. Its sentence "of the attack suites only `oracle` and `invariants` run streams of version 3" was no longer true and gave way to version 3's link to its section |
| `src/run/inputs/tests.rs` | Version 4's file: its test runs over versions 1 to 4 and contains version 3's |
| `tests/run-assemble.rs` | Version 4's body (every pair of the four versions, and the differing lines by name), under version 3's name for it |
| `tests/run-start.rs` | Version 4's bodies, which contain version 3's cases; its helper `to_version_3` replaces `from_version_2_to_3`. Version 3's two new tests came over |

## Repaired or changed tests

- `a_manifest_of_version_3_or_4_with_a_late_fee_out_of_range_is_refused_and_one_at_the_limit_runs` is version 3's test, renamed: it used the helper that is gone, and now runs at version 4 too.
- No test had to be repaired because of a version 4 stream.

## Markers

**Closed (41):**

- ENGINE-RUN-037, 113.
- PROOF-407, 935 to 954, 1110 to 1119, 1160, 1161. `src/proof/errors*` and `tests/proof-errors*` are byte for byte those of `84593f62`; the evidence here is the leg.
- RULES-STMT-075, 101, 106, 107, 108 (`R = 3` in the premise) and INV-038 (`R` 1 or 2).

ENGINE-RUN-004, 036, 144 and 147 were `[x]` on both sides. PROOF-757, 956 and 958 stay `[x]` with version 3's new text.

**Closed by version 3, open here (19):** the wording reaches version 4 and I found no evidence there.

- RULES-WIRE-013, 143; STMT-063, 064, 103.
- INV-002, 003, 004, 013, 019, 020, 021, 030, 031, 032, 033, 034, 036, 037. The checker evaluates nothing at version 4.

## README and RESULTS

RESULTS is version 3's page whole: `cc/v4` had not changed it. No row was replaced and none added. Against the joined table, one statement of "What was run" was false here and is rewritten: "only the rows of `78397d16a144` are of the engine and the oracle as they are here". The engine is the same (no difference in `crates/` between `78397d16`, `2381b558` and here). The card year's pipeline and the oracle have since learned version 4, and no recorded row has a stream of it. Checked and left: the revisions and suites in the table, 90 mutants (counted), "no attack suite uses" a version 4 stream (searched in the suites' stream lists).

## Runs

One hold of the machine lock, `turn.sh`, times and loads in `logs/turn.txt`, head `7e39528e`, clean tree.

| Run, 31 December, local time | Result |
|---|---|
| `cargo test -p nc-gym-card -p nc-gym-card-oracle --no-fail-fast`, 14:02 to 14:17 | 3,083 passed, 0 failed, 18 ignored, 904 s |
| `cargo test --release -p nc-gym-card --test settle`, 14:17 | 203 passed, 0 failed |

The load was 2.6 to 6.0 at the start and end of each run. The count of suspend lines was 18 before and after. Both were built before the lock was taken.

**Test names** (`names.py`, `logs/names.txt`), against version 3's gate at `068c789d` and step 0's leg: 3,101 in the merged tree against 3,097 on `cc/v4`, no result changed. Version 3's side has 40 names that are not here. 37 were in the base and `cc/v4` had renamed or replaced them; three are version 3's own, covered by the tests of `inputs/tests.rs` and `run-start.rs` above. Two names of `cc/v4` were renamed by version 3.

**Plants:** `plants.py`, one build of a clone, each defect behind a variable. 14 runs, each green without and red with it (`logs/plants.log`).

| Conflict or line | Plant |
|---|---|
| `inputs/tests.rs` | version 3 refused; version 4 refused |
| `run-assemble.rs` | run tag of 3 as of 2; of 4 as of 3 |
| `run-start.rs`, stopped run | the same two |
| `run-start.rs`, fee range | no range check at version 4; limit one cent low |
| `run-start.rs`, version run | 3 run as 2; 4 run as 3 |
| ENGINE-RUN-113 | a dangling link taken for a missing sink |
| INV-038 | V24 and V25 evaluated at version 2 |
| STMT-103 at its new test | no `late fee up to` where the minimum is 0 |
| STMT-075, 101 | the year's total not added up |

## What the lanes start from

- **Both:** the head of this branch, once merged into `cc/v4`. Next break number B-108.
- **L4a** (checker, reports, command line): 69 lines instead of 76. Closed already: STMT-075, 101, 106, 107, 108, INV-038, RUN-037. For the 19 lines above, version 3's evidence stands with a plant each (`out/v3/L6/FOR-INSPECTOR.md`), so only version 4's is missing. In the README the lane's item now ends its version 3 part with a link.
- **L4b** (comparison): its 23 lines are unchanged, and the merge changed none of its files under `src/proof/`; `tests/proof-matrix.rs` holds a third README digest, `fees`.
- **Closing:** the `errors` lines, PROOF-407 and RUN-113 are done.

`out/v4/L4.md`: B-105 became B-107 in line 159; line 338 now says that version 5's B-105 is B-107 here. Lines 116, 281 and 333 were right. The counts in its section 2 (76 for L4a) are not changed.

## Not verified

- The attack suites as commands, and the 90 mutants, were not run at this head.
- The 33 closed PROOF lines and STMT-106 to 108 have no new plant here; theirs are version 3's.
- The regulation's wording in §6.4 follows version 3's inspection; I did not open the eCFR.
