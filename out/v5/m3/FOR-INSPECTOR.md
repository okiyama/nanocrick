# For the inspector: the third and last merge of version 4 into version 5 (M3)

Branch `cc/v5-m3`, head `1ba7e81d`, one merge commit: `0076ca87` (`cc/v5`) with `cc/v4` at `0aee7e50`. Worktree `/home/julian/Projects/nanocrick-v5m3`, clean. Not pushed. `cc/v5` has not been moved. Nothing under `crates/` or `conformance/`.

**State of the runs: STATE**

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
- The ignored timing test names the versions 3 and 4 itself. It compiles; it was not run at version 5.
- `== 2` to `>= 2` in `section.rs` covers version 5 as it stands.

## Test names, from the source

`srcnames.py`, output in `srcnames.txt`; it reads the three revisions and runs nothing.

- Against `0076ca87`: 2 gone, both renamed: the README test (above) and the test of PROOF-642, `…_at_version_2_…`, now `…_from_version_2_on_…`. One more in all, the ignored timing test. So the leg should give **3,651 passed, 0 failed, 20 ignored**, and release settle 208. That is an expectation, not a result.
- Against `0aee7e50`: 52 gone. 51 were gone in the last merge already, by the same script over `21c5b716` and `0076ca87`, and `out/v5/m2` accounts for them. The 52nd is the README test under its new name.

## Runs

RUNS

`turn.sh` takes the lock once and runs, in this order: the tests the merge touched, settle at release, the console commands of the README's section on version 4 (`demo.sh`), the whole leg. It writes `logs/turn.txt` with load and suspends. To finish on another machine:

```
git checkout cc/v5-m3        # 1ba7e81d
cargo test -p nc-gym-card --lib -- proof::measure proof::kills
cargo test -p nc-gym-card --test proof-measure --test proof-matrix --test proof-evidence
cargo test -p nc-gym-card -p nc-gym-card-oracle --no-fail-fast      # 3,651 passed, 20 ignored expected
cargo test --release -p nc-gym-card --test settle                   # 208 expected
names.py ../m2/logs/leg2.log NEWLEG                                 # only the names above may differ
```

Then move `cc/v5` to this head (fast-forward).

## Not verified

- Any suite at `release` or `long`, the mutants and the plants of either version, in the merged tree.
- The ignored tests, the timing test among them.
- The anchors of the README's links, which I read and did not follow by a tool.
NOTVER
