# Pipeline lane, version 4: the fix round after the inspection

Branch `cc/v4-pipe`, from `e15b8f15` to `201321c4`, not pushed.

| Finding | Commit | What |
|---|---|---|
| 1 | `7401018c` | `check_inputs` calls `run_constants` after the check of the manifest's lines |
| 2 | `7401018c` | the doc comment of `run_constants` names the manifest that the reader accepts and the rules refuse |
| 4 | `3f1a1701` | 320 random tables, 80 at each version |
| 6 | `201321c4` | README: a manifest can say version 4 and not the term; the oracle follows version 4 |
| | `201321c4` | the entry in `BREAKS.md` |

## Finding 1

- **Red** (`red3-fresh.log`, code of `e15b8f15`): `run --fresh` exits 65 for `HOLD_DAYS` and has removed the seven results and `compare.tmp/`. The same test found the fault in `compare`, which removes `compare.tmp/` and then refuses. A kill run over an earlier one refuses first.
- **Test**: `a_command_removes_nothing_before_it_refuses_a_manifest_that_gives_no_run_constants` in `tests/proof-core/versions.rs`, over these three commands. It compares every file but the locks byte for byte.
- **Why in `check_inputs`**: every command that removes something calls it first, so one line covers all of them, for every parameter, and `src/proof` stays as it is.
- **By hand** (`fix1.log`, at its start): the commands of the entry on both programs. The old one removes, the new one keeps every file.
- **After the merge with the world lane** the reader itself will refuse this test's manifest (version 4 with the lines of version 1). The test then stays green without reaching `run_constants`, and no manifest that the reader accepts may be left to reach it.

## For the coordinator

- **The number of the entry is B-105, not B-115.** The test of the file (`check_ids` in `src/proof/evidence.rs`) requires numbers without gaps, and the file ends at B-104. The ranges of the lanes (B-105 to B-124) cannot stand on separate branches with that test green. Give the entry its number at the merge: one heading, nothing else names it.
- **The text is narrower than the code.** PROOF-429 names `check_inputs`, so its letter covers the refusal only because `check_inputs` now makes it. Step 4 of `engine-design.md` §5.4 does not list "the run constants follow from the manifest". RUN-037 and RUN-136 are the nearest lines. No text was changed.
- Findings 3 and 5 were not touched.

## Last runs, head `201321c4`

- `cargo test --release -p nc-gym-card --test settle`: 202 passed, 0 failed.
- Whole leg (`leg3-201321c4.log`, 16:14 to 16:30, no suspend): 2,836 passed, 0 failed, 17 ignored. Against `leg2-e15b8f15.log` (2,835, 0, 17) by name: one new test, none gone, none changed.
