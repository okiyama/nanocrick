# The merge of version 3 into version 4

The branch `cc/v4-v3` of the repository `nanocrick`, worktree `/home/julian/Projects/nanocrick-v4-v3`, holds one merge of
`cc/v3` (`80e9dedc`) into `cc/v4` (`7c39fd22`) and three repairs. The merge base is `29448e9f`. Nothing was pushed.

| Commit | What it is |
|---|---|
| `ff0b6e96` | The merge. It holds the resolutions of the conflicts and nothing else. Its tests do not compile; the next commit repairs that |
| `bd28f410` | The tests of version 3 build `RunParams` and the oracle's `Params` by hand. Version 4 gave both the field `hold_days`; it is 0 there now |
| `202d0ad3` | A test used 4 as an unknown rules version beside the lines of version 3. The number is 5 now. A second test does the same with the lines of version 4, because PROOF-666 names version 4 as well |
| `79be1f9b` | The invariant checker goes without version 4 and says so. It has two tests of its own and changes one sentence of the README |

No file under `crates/` or `conformance/` changed. No pinned digest changed. `cargo fmt` was not run.

## The conflicts

Git reported conflicts in seven files.

| File | Resolution |
|---|---|
| `docs/intent/gym/card-year/engine/engine-specs.md` | By script. One line was changed on both sides, ENGINE-RUN-201: the wording of `cc/v4` ("rules version 3 or higher"), marker `[x]`, which both sides have |
| `docs/intent/gym/card-year/proof/proof-specs.md` | By script, see below |
| `docs/intent/gym/card-year/proof/proof-design.md` | Two tables. The fixture table keeps "under mutation seed 3" for `hostile-fees` from `cc/v3` and the three rows of version 4 from `cc/v4`. The table of §13.1 keeps the row R8 with "T1 to T14" from `cc/v3` and the row R7 for version 4 from `cc/v4` |
| `gym/card-year/README.md` | The item "Rules that do not exist yet" is one item that says what follows version 3 and what follows version 4. It says that `check`, `run --check-invariants` and `report` do not follow version 4 |
| `gym/card-year/src/proof/compare/payments.rs` and `payments/tests.rs` | Both sides changed the same initializers: the fee amounts of `cc/v3` and `hold_days: 0` of `cc/v4` stand together |
| `gym/card-year/tests/run-assemble.rs` | The import lines of `cc/v4`; the test that `cc/v3` added merged by itself |

## The requirement lines

`specs_merge.py` in this directory merges the files by requirement id. A line changed on one side takes that side. For a line
changed on both sides it merges the wording by words and takes the marker from `decisions.py` or, without an entry there, `[x]` when a
side has it. `report.txt` lists each line changed on both sides with its texts, and `check.txt` is the comparison of the
merged files with the two sides. No file has an id twice and no id is lost.

| File | Ids: base, `cc/v4`, `cc/v3` | Changed on v4 alone / v3 alone / both | Merged ids | `[x]`: v4, v3, merged |
|---|---|---|---|---|
| `engine-specs.md` | 291, 303, 291 | 32 / 0 / 1 | 303 | 301, 285, 301 |
| `proof-specs.md` | 981, 1,027, 981 | 0 / 61 / 19 | 1,027 | 851, 931, 903 |
| `world-specs.md` | 362, 398, 362 | 51 / 0 / 0 | 398 | 398, 362, 398 |
| `rules-specs.md` | 460, 460, 460 | 12 / 0 / 0 | 460 | 435, 435, 435 |
| `approval-life-specs.md` | 0, 37, 0 | 0 / 0 / 0 | 37 | 33, 0, 33 |

### Text

No id. Where both sides changed a line, `cc/v4` had widened its wording and `cc/v3` had closed its marker. No line needed a choice between two wordings.

### Markers changed

The merged `proof-specs.md` has 28 lines at `[ ]` that `cc/v3` had closed. Each covers version 4 in its wording ("or
higher", "3 and 4", or "for the rules version of the manifest"), `cc/v3` closed it with evidence for version 3 alone, and no
test shows it at version 4. All of them are open on `cc/v4` too.

| Lines (NC-GYM-CARD-PROOF-…) | Why open |
|---|---|
| 575, 577, 646 | The flag `--rules-version` does not know 4 |
| 004 | No command makes a stream of version 4, so no test names its directory |
| 579, 580, 1052, 1053, 1170 | No test asks for `report statements` over a run of version 4 |
| 582, 583, 584, 585, 1055 | No test asks for the text or the digest of a run of version 4 |
| 174, 586, 587, 588, 589, 590, 591, 644, 1056, 1171, 1174 | The checker does not follow version 4 |
| 1068, 1177 | No test of `compare` runs a stream of version 4 |
| 1067 | The test of `last_statement` runs version 3 alone |

These lines name version 4 and stay `[x]`: 206, 597 and 1065 (tests of the oracle at version 4 in `oracle/tests/approval_life.rs`),
639 (the test covers every committed directory), 666 (the test added in `202d0ad3`), 188 (the tests added in `79be1f9b`) and ENGINE-RUN-201.

## The checker at version 4

On the merge commit alone the checker would judge a table of version 4 by the forms of version 3 and report violations of a correct run.
On `cc/v3`, before its checker lane, `attack oracle` ran streams above version 2 without the checker (`CHECKED_UP_TO`);
`check` itself had no such guard. That constant is gone. In its place `attack oracle` fails a case in which fewer barriers were
judged than the stream has. So the guard now stands in the checker: above version 3 `check_image` evaluates nothing and names
V1 to V30, INV-029, `recon_breaks`, `ticks_ignored` and `approval_flags` as skipped. The code that counts checked epochs counts no
epoch at which nothing was evaluated.

The other choice was to evaluate at version 4 all but V11, V18 and V26 to V30. It would find more. It was not taken because
nobody has verified that the remaining forms are right at version 4.

@@RESULTS@@

## Decisions for the coordinator

1. PROOF-466 says that `check` exits 0 when it finds no violation, also when it reports invariants as skipped. At version 4 it now
   exits 2, by PROOF-015: it could not do what it was asked. The two lines disagree there. The marker of 466 was left.
2. Lines about the checker that name no version (PROOF-175, 183, 185, 186, 190, 191, 466, 545) are `[x]` and do not hold at
   version 4 while the checker does not follow it. The preamble of the file allows this for a version that "the program does not follow
   yet", and both branches handled such lines this way. The checker lane of version 4 should read them again.
3. `BREAKS.md`: `cc/v3` did not change it and `cc/v4` added B-105, so nothing was renumbered. No new break was entered: the merge
   found no defect in the behaviour of either side.

## Not verified

- No mutant was planted in the merged checker guard or in the three repairs.
- The scales `release` and `long` of the attack suites did not run, and of the suites only `oracle` and `invariants` ran in the release build.
- Whether the 13 re-opened lines about `report`, the text and the digest hold at version 4 was looked at by eye in the runs above and by no test.
- Places that ask for one version by equality were read and left: `src/proof/kills.rs:304` and `src/proof/measure/section.rs:290`
  (version 2) and `src/proof/compare/payments.rs:750` (version 3, the statements of the fee cases). None is reached by a stream of version 4 today.
