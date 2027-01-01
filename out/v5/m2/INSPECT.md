# Inspection of lane M2: `cc/v5-m2`, head `0076ca87`

**Verdict: MERGE.** No blocking finding. Two parts of lines marked `[x]` (PROOF-687, PROOF-686) are held by no test. The program does the right thing in both: I ran the first and read the second. The verdict covers all six items asked; what it does not cover stands under "Not verified".

## Findings, by weight (none blocks)

1. **PROOF-687: only an absent file is tested.** The line says "if `epochs.tsv` names no life that committed the epoch". The test (`tests/proof-check/version_5.rs`, `a_run_that_restores_an_epoch_without_its_record_…`) removes the file each time. My plant that prints nothing when the file holds an earlier life that did not commit the epoch stays green there, in all 17 tests of `version_5::` and in the 32 of `proof::probe`. It is finding 2 of the last inspection again, on the side of `run`. Such a file arises when the record is lost and the next life is killed between its `life` line and its `restored` line. I ran `limits` to epoch 200 at version 4 with such a file in place (`inspect/turnC.sh`): the head prints the line, and the digest is right (`src/proof/probe.rs`, `RunRecords::check`; `src/proof/epochs.rs`, `version_that_committed`). Smallest change: one more case, with a file of `format 1` and one `life` line that names the epoch.
2. **PROOF-686: "up to 8" is held by no test.** The reworded line gives a number. A plant without any limit and a plant that names only 2 both stay green in all 24 tests of `proof::compare::payments::tests::limit`. The code takes 8 (`src/proof/compare/payments.rs:1195` and `:1296`). Smallest change: an oracle with 9 misses, 8 named and the ninth not.
3. **PROOF-687 cites too few tests.** Its own test does not see a run that prints version 5 and judges by version 4. Another test does: `version_5::a_run_of_version_5_checks_the_epoch_it_restored` is red on that plant. So the clause "shall judge … by the version of the manifest" is held. That test should cite PROOF-687.
4. **README, "What `check` does at version 5"** (the paragraph on `epochs.tsv`, about line 340) names the line `version` for `check --epoch` only. `run --check-invariants` prints it now too. One sentence.

## What was asked

**1. The merge `c72fc972`.** Nothing lost, nothing doubled.
- 210 files differ between the base `a58113c7`, the parents and the result. One side alone changed 193 of them, and each is that side's file byte for byte. Both sides changed 17.
- For those 17 I compared, line by line, what version 4 changed with what the merge changed, and read every difference. I also read the merge against git's own attempt (`inspect/remerge.diff`). All differences are the ones the author names, and all are right.
- `proof-specs.md`: 1,115 ids, none twice. Each has the text and the mark of the side that changed it; no id was changed differently by both.
- More joins that are clean but wrong: **I found none.** I searched source, tests and documents for versions written as 4 or "1 to 4", for 5 as unknown, for lists and counts of versions, and for usage texts. Places that stop at 4 on purpose: the partitions and cell counts in `matrix.rs`, `note_versions` in `kills.rs`, the comment on the floors in `scale.rs`. The author names the first two for the next lane.
- Nothing under `crates/` or `conformance/` against either parent.

**2. Markers.** I read the 15 lines against their tests. Each names a fixed stream, a list or version 4, and its test still proves it. None should be reopened. No `[x]` line on `kills`, `matrix` or `determinism` claims anything of version 5: PROOF-165, 166, 167 and 169 say "4 or lower", and the lines for version 5 (1254 to 1258, 1267 to 1269, 1291 to 1293, 1295, 1297) are open. The design's table of version 5 streams (§3) describes those suites as they will be, and its open lines say so. What keeps version 5 out is held by tests: `limits` added to the list of `matrix` or of `determinism` is red, and so is a version 5 stream run under the name of L26 or of `expiry` in `kills`.

**3. Part 1.** `a34e944a` changes tests and requirement lines only. I built and ran it: 2 of 17 `version_5::` tests are red, 24 `limit` tests green, as stated.
- PROOF-687's test failed there in its first case, because the line was missing. That is the right reason. The wrong case came later in the loop, so it hid nothing. The evidence stands, with the five plants.
- PROOF-685: proves the line, no less. PROOF-686: finding 2. PROOF-687: findings 1 and 3.
- The new wording "committed epoch 38" is in step: one function prints it for both commands, and no document quotes the old words.

**4. Plants.** The author's 8 are red, the controls green before and after. Of my 19, 15 are red in the test I named, 1 is red only in another test, and 3 are green everywhere I looked (findings 1 and 2).

**6. `BREAKS.md`.** B-001 to B-111, no gap, none twice. The file is that of the first parent, unchanged.

## What I ran

All under the lock, 18 suspends before and after each.

| Run | Result |
|---|---|
| Whole leg at the head | **3,651 passed, 0 failed, 19 ignored**; same test names as the author's log |
| Release `settle` | **208 passed** |
| `attack`, `fast`, at the head | `invariants` 11, `oracle` 181, `kills` 16, `matrix` 96, `determinism` 7 cases; 0 failed |
| `a34e944a`: `version_5::` / `limit` | 15 passed, 2 failed / 24 passed |
| SHA-256 values in `gym`, `docs`, `zoo` and `conformance`, head against both parents | none gone, none new |

| My plant | Result |
|---|---|
| `cases()` without `hostile-expiry`; without `hostile-limits` | red, red |
| `release` without `hostile-expiry-clearing_after_expiry`; without one kind of `hostile-limits` | red, red |
| Floor of V28 one lower; of V26 one lower at version 5 only; V30 without a floor | red, red, red |
| The line names the next epoch: in `run`; in `check` | red, red |
| `check` prints no line | red |
| `run` prints version 5 and judges by version 4 | green in PROOF-687's test, **red** in another |
| `run` prints no line when the file holds another life | **green** |
| L26 written as a version 5 stream in `kills` | red, because a drawn partition of three operators does not fit four. The report still counts it under "rules version 4:", since `note_versions` has the version of L26 as a constant |
| `limits` run as `expiry` in `kills` | red |
| `kills` prints no lines for version 4 | red |
| `limits` in the list of `matrix`; of `determinism` | red, red |
| No limit on the misses named; a limit of 2 | **green, green** |

I also tried the list `of_later_versions` without `hostile-expiry`, beside the lower floor of V28. It was red, but through `expiry`, so it says nothing about a missing name. No test checks that this list is complete; I only read that it holds all six streams of versions 3 to 5.

## Not verified

- Item 4: a name missing from `of_later_versions`, as just said.
- Item 5: the five suites at `release` and `long`. The author's `release` logs are for `c72fc972`; I read that of `kills` only.
- Item 2: the mutants. I did not run `attack mutants`, `M-HOLD-MEMORY` included; I read the author's log.
- Version 4's own plants in the merged tree.
- `147733df` and `c72fc972` built alone.

`inspect/` holds my scripts (`merge.py`, `mine.py`, `turnA.sh` to `turnC.sh`) and logs. The scripts name paths of this laptop. `mine.py` goes on top of the author's `plants1.py apply`.
