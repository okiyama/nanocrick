# For the inspector: the third and last merge of version 4 into version 5 (M3)

Branch `cc/v5-m3`, head `e09a6038`, from `0076ca87` (`cc/v5`). Two merge commits: `1ba7e81d` takes `cc/v4` at `0aee7e50`; `e09a6038` takes version 4's last commit, `791b015f` (`cc/v4-close`), which came while the leg ran. Worktree `/home/julian/Projects/nanocrick-v5m3`, clean. Not pushed. `cc/v5` has not been moved. Nothing under `crates/` or `conformance/`.

**State of the runs:** the whole leg passed at `1ba7e81d`. `e09a6038` changes two text files and nothing else; no test has run at it.

## The second merge

No conflict. It brings one sentence of the README (`expiry` has 70 days) and the paragraph *Models.* in §8 of `rules/approval-life-design.md`. No "71 days" is left under `gym` or `docs`. The directory the paragraph names is in the tree; I did not run its models. Everything below speaks of the first merge.

## What conflicted

| File | Settled |
|---|---|
| `README.md`, table of parts | the row of the operators is version 5's (`card.limit`), the row of settlement is version 4's |
| `README.md`, *What was not attacked* | version 4's short item in the place of the long one, whose content is now in the section on version 4. It says "versions 1 to 5, version 5 in part" and sends the reader to the next item, version 5's own, which is unchanged |
| `README.md`, the last sections | both kept, version 4 before version 5 |
| `tests/proof-matrix.rs` | `README_DIGESTS` has five entries: `slice`, `payments`, `fees`, `expiry`, `limits`. The test is called `a_run_of_slice_of_payments_of_fees_of_expiry_and_of_limits_…` |

`RESULTS.md`, `BREAKS.md`, both proof documents and `section.rs` merged without a conflict.

## What git merged without a word and was wrong at version 5

| Where | Was | Is |
|---|---|---|
| `README.md`, *What was run* | only the rows of `6420bf18a47e` are of the pipeline and the oracle "as they are here" | no row is: both have since learned version 5, and no row has a stream of it. Those rows alone have streams of version 4, and their oracle knows the versions 1 to 4 |
| `proof-specs.md`, PROOF-757 | four sets, four literals | five, with `limits`. Version 5's test asked for `limits` before, and the line did not say so |
| `proof-design.md` §12.2 | `measure` runs "no stream of version 3 or 4" | "no stream of a higher version" than 2 |
| `src/proof/measure/tests.rs`, PROOF-642 | versions 2 to 4 | versions 2 to 5 |
| `decisions/regulation-z-gaps.md` | versions 1 to 4 are built | and version 5 in part; it touches none of the gaps. This last is my reading of the seven gaps, none of which speaks of a limit on requests |

## Looked at and left

- For the 13 files of the closing step I compared the lines the merge changed with the lines version 4 changed. Seven are the same; the six others are those of the two tables above.
- `RESULTS.md` came over as it is. Its section and its five rows name version 4 and the revisions `6420bf18` and `08e22978`; it says nothing of version 5.
- `BREAKS.md`: B-001 to B-111, no gap, none twice, by script. 2,521 requirement ids under `docs/intent/gym/card-year`, none twice. No marker changed: PROOF-642 and PROOF-757 were `[x]` and stay.
- "114 mutants": the merged `mutants.txt` has 114 ids, none of version 5, so the sentences in the README and `BREAKS.md` hold.
- The ignored timing test names the versions 3 and 4 itself. It compiles; it was not run in the merged tree.
- `== 2` to `>= 2` in `section.rs` covers version 5 as it stands.

## Test names

From the logs (`names.py`) and, apart from them, from the source (`srcnames.py`, `srcnames.txt`). Both give the same. No test has another result than in either older leg.

- Against `0076ca87`: 2 gone, both renamed: the README test (above) and the test of PROOF-642, `…_at_version_2_…`, now `…_from_version_2_on_…`. Three new: those two names and the ignored timing test.
- Against `0aee7e50`: 52 gone. 51 were gone in the last merge already, by the same script over `21c5b716` and `0076ca87`, and `out/v5/m2` accounts for them. The 52nd is the README test under its new name.

## Runs

18 suspends before and after each. Debug build but where said.

| Run | Head | Result | Time |
|---|---|---|---|
| `--lib proof::measure proof::kills` | `1ba7e81d` | 99 passed | 14 s |
| `proof-measure`, `proof-matrix` (the README test), `proof-evidence` | `1ba7e81d` | 246 passed, 6 ignored | 213 s |
| settle, release | `1ba7e81d` | 208 passed | 3 s |
| the README's commands on version 4 | `1ba7e81d` | every value the README shows is what the program prints; `--hold-days` at version 3 ends with 64 | 7 s |
| **whole leg** | `1ba7e81d` | **3,651 passed, 0 failed, 20 ignored** | 1,199 s |
| `proof-matrix` | `e09a6038` | **not run**: the lock did not come before 08:36. It is built; `turn2.sh` runs it (give `BEFORE=2359`) | |

Scripts: `turn.sh`, `demo.sh`, `turn2.sh`; record with load in `logs/turn.txt`. To repeat elsewhere:

```
cargo test -p nc-gym-card --test proof-matrix
cargo test -p nc-gym-card -p nc-gym-card-oracle --no-fail-fast      # 3,651 passed, 20 ignored
cargo test --release -p nc-gym-card --test settle                   # 208 passed
```

What is left: an inspection, then move `cc/v5` to this head (a fast-forward).

## Not verified

- Any suite at `release` or `long`, the mutants and the plants of either version, in the merged tree.
- The ignored tests, the timing test among them.
- The anchors of the README's links, which I read and did not follow by a tool.
- Anything at `e09a6038`: no test ran there, `proof-matrix`, which reads the README, included.
- The two Python models that the new paragraph names.
