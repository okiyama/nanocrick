# For the inspector: J5's findings and the second merge of version 4 (M2)

Branch `cc/v5-m2`, head `0076ca87`, from `2ea50b25`, not pushed. Nothing under `crates/` or `conformance/`.

| Commit | |
|---|---|
| `a34e944a` | failing tests for findings 1 to 3; PROOF-686 reworded, PROOF-687 new |
| `147733df` | the code for finding 3, `proof-design.md` §8 and §9.6, the comment above `violation()` |
| `c72fc972` | merge of `cc/v4` at `21c5b716` |
| `0076ca87` | three tests that counted or quoted what one branch had alone |

## Part 1: the findings of J5's inspection

Plants: `plants1.py`, `logs/p1green2.log`, **8 of 8 red**, the three tests green before and after.

| Finding | Done | Plants |
|---|---|---|
| 1, PROOF-686 | The test changes one slot value of the oracle, alone and beside a wrong number of records, and wants both misses by name. The line says "up to 8" | record counts alone; first miss only |
| 2, PROOF-685 | The list of files has one that holds the life which restored the epoch and not the one that committed it | silent when the file holds lives |
| 3, PROOF-687, new | `run --check-invariants` prints `check`'s line `version`, in a whole run and in a first part | silent; always; silent in a first part; written into `digest.txt`; the plant of finding 2 |
| 4 | §9.6 says that `INV-029` comes up as "ended wrong" with its name. PROOF-686 speaks of "V1 to V30 and VL1 to VL5" | |
| 6 | left, as asked | |

- **The line `version` names the epoch now** ("…committed epoch 38" for "…committed the epoch"), in both commands. In the output of a run "the epoch" would say nothing. PROOF-685's test was red at `a34e944a` for this wording alone.
- The line goes to standard output and not into `digest.txt`.
- **My PROOF-687 test was wrong at `a34e944a`.** One of its four cases asked for version 4 up to epoch 40, which Y1 refuses. It is corrected in `147733df`. Its first case was red there for the right reason (`logs/p1red.log`).
- A kill run does not print the line: its lives start in directories of their own, whose record is whole.

## Part 2: what conflicted

| File | Settled |
|---|---|
| `src/proof/check.rs` | `cases()`: 11 at `fast`, both sets of extra kinds from `release` on |
| `src/proof/check/tests.rs` | both lists in one expectation; each side's test of the extra kinds kept |
| `tests/proof-check.rs` | `of_later_versions` has all eight names |
| `src/proof/cli.rs` | version 5's text, which holds version 4's wording and goes on |
| `src/proof/probe/tests.rs` | both tests kept |
| `tests/proof-compare.rs` | imports only |
| `proof-specs.md` | PROOF-1231 and 1232 as marked by version 4; version 5's section 9 untouched |
| `README.md` | version 5's paragraph with version 4's sentences on `invariants`, `kills`, `matrix`, `determinism` |

**Floors.** One copy. Those of V26 to V30 are version 4's lines, and mine were the same text, so nothing differed. Version 4's remeasured floors of `kills` came over as they are, and the merged tree gives exactly the counts they are made from: 169, 169, 27, 163, 73, 10 at `fast` and 2226, 2226, 128, 1929, 1093, 96 at `release`.

## What git merged without a word

- For all 24 files I compared the lines the merge changed with the lines version 4 changed. They are the same, but for `check.rs`, `check/tests.rs`, `proof-check.rs`, `proof-compare.rs` and `version_4.rs`.
- **`version_4.rs` merged without a conflict and was wrong.** Its test that a manifest of the next version is refused used version 5. It uses 6 now and is called `at_version_6_…`. It stands beside P5a's own test at version 6, and adds `compare` and a single image to it.
- Three tests failed in the first leg: two counts of cases and the end of the usage text. Corrected in `0076ca87`.
- No requirement id twice. No break entry arrived; B-111 stays. No SHA-256 that stands in `gym` or `docs` on either side is missing.

## Markers

Version 4 set 1203, 1223 to 1233, 1235, 678 and 679. **None is reopened.** The tests of each run streams of version 4 or count entries of the list, and no code they use asks for version 5. They are green in the merged tree.

## For P5c

**The condition: version 5's streams are in no list of `kills`, `matrix` and `determinism`, and `mutants.txt` has no mutant of version 5.** The lists are `cases()` and `FIRST_SEEDS` in `kills.rs`, and `streams()` in `matrix.rs` and in `determinism.rs`. Nothing checks the version of a stream there; what keeps version 5 out is that no list names it.

- `matrix.rs`: `PARTITIONS`, `process_partitions`, `cells`, `wrong_cell_count` know three operators (PROOF-1254 to 1258, 1268).
- `kills.rs`: `note_versions` prints lines for versions 2, 3 and 4 only. It knows the version of a fixture, but a worked example needs an arm of its own: without one, Y1 would count as version 1 (PROOF-1267, 1291 to 1293, 1295).
- `determinism.rs`: PROOF-1269, 1297.
- `BREAKS.md` still says that the list "has held 90"; it holds 114. I left it to `cc/v4-close`.

## Runs

18 suspends before and after each. Times are single runs of the release binary, other work on the machine.

| Run | Result |
|---|---|
| Leg at `c72fc972` | 3,648 passed, **3 failed**, 19 ignored: the three tests above |
| Leg at `0076ca87` | **3,651 passed, 0 failed, 19 ignored**; release settle 208 passed (`logs/leg2.log`, `leg-settle.log`) |
| Names against J5's leg | none gone, 21 new |
| Names against version 4's step 3 leg | 52 gone: 51 renamed on version 5's branch before J5, by a search of both trees; the 52nd is `at_version_5_…`, above |
| Mutant `M-HOLD-MEMORY` in the merged tree | killed, and its silent test (PROOF-1232) passes on it; 24.4 minutes of the lock, nearly all of it the fast tier over the unchanged copy |

| Suite, at `c72fc972` | `fast` | `release` |
|---|---|---|
| `invariants` | 11 cases, 1.8 s | 65 cases, 34.8 s |
| `oracle` | 181 cases, 8.1 s | 242 cases, 18.6 s |
| `kills` | 16 cases, 1.1 s | 106 cases, 19.6 s |
| `matrix` | 96 cases, 2.3 s | 504 cases, 15.0 s |
| `determinism` | 7 cases, 0.5 s | 10 cases, 1.2 s |

None failed. `0076ca87` changes two test files only.

## Not verified

- The other 113 mutants in the merged tree. Tests hold that the text of each entry is found in it.
- Any suite at `long`.
- Version 4's plants were not run again.

## Merged

1 January 2027. `cc/v5` was fast-forwarded to `0076ca87` and pushed at 07:17, before the inspection ended, because the work moves off the laptop today (Julian: "be aggressive on pushing and merging"). The inspection (`INSPECT.md`) then gave MERGE with no blocking finding at about 07:55; the inspector ran the whole leg itself (3,651 passed, 0 failed, 19 ignored; settle 208). Its four findings (tests for PROOF-686 and -687 narrower than the lines, one test that should cite PROOF-687, the README naming the line `version` for `check` only) are not done: they are listed in `out/handoff/AT-THE-CUT.md` for the closing of version 5.
