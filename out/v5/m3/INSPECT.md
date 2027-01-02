# Inspection of the third merge of version 4 into version 5: `cc/v5-m3`, head `e09a6038`

**Verdict: MERGE.** `e09a6038` is a correct join of `0076ca87` and `791b015f`. I found no change of either side lost or altered, apart from the lines the author names, and those are right. One paragraph of the proof design is a silent join that the author missed: it now contradicts PROOF-757 and the test. It is text only. The next version 5 lane should correct it, and nothing has to wait for it.

## Findings, by weight (none blocks)

1. **A silent join the author did not name: `docs/intent/gym/card-year/proof/proof-design.md:402`, *Pinned streams*.** It says that a test holds the digests of `slice`, `payments`, `fees` and `limits`, that the README "shows all four", and that the digests of `expiry` and of its two mutated fixtures are "held by tests without the README".
   - Since the merge the test holds five (`gym/card-year/tests/proof-matrix.rs:361`), PROOF-757 says five (`proof-specs.md:660`), and the README shows `expiry`. It also shows the digest of `hostile-expiry-clearing_after_expiry`.
   - Cause: version 4's closing added `expiry` to the test and to PROOF-757 but not to this paragraph. So git had no change to join here, and version 5's sentence stayed.
   - `main` has the same kind of error: at `791b015f` the paragraph says "`slice`, `payments` and `fees`" and "all three", and the test there holds four.
   - Smallest change: "for the sets `slice`, `payments`, `fees`, `expiry` and `limits`, and requires `gym/card-year/README.md`, which shows all five, to hold them. The digests of the two mutated fixtures of `expiry` and of `hostile-limits` are held by tests that do not read the README."
2. **The README test asks only whether a digest stands somewhere in the file.** With the digests of `expiry` and `limits` exchanged in the README, it stays green (plant p08). PROOF-757 claims no more than that, so the line is true. But the two sections that this merge put side by side can show each other's digest unnoticed. I ran the commands: today each section is right.
3. **Nothing holds the other values the README shows** (p09: the digest of the late fixture altered, green), **and no test I ran notices the loss of the version 4 section of `RESULTS.md`** (p13, `proof-evidence` green). The merge did not cause either. A later merge can lose these parts without a red test.

## The join

- **Engine:** `crates/` and `conformance/` do not differ between `791b015f`, `0076ca87` and `e09a6038`. Outside `gym/card-year` and its design tree nothing differs from `791b015f`.
- **Every file, by script** (`inspect/joins.py`, line counts of base, both parents and result). For the two merges taken together, 207 files changed on one side or both:
  - 193 changed on version 5's side alone. Each is that side's file, byte for byte.
  - 6 changed on version 4's side alone. 4 are that side's file; 2 have one further line changed (`regulation-z-gaps.md`, `src/proof/measure/tests.rs`), both named by the author.
  - 8 changed on both sides. In each, every difference from "both changes applied" is one the author names.
- **The second merge** adds what `0aee7e50..791b015f` changed, and nothing else.
- **Conflicts** (`README.md`, `tests/proof-matrix.rs`), read with `--remerge-diff`: settled rightly. The long item on version 4 that the README dropped is covered by its new section.
- **The author's five silent joins:** all five corrections are right. I checked the README's sentence on the engine of the recorded revisions: `crates/` and `conformance/` at `6420bf18`, `78397d16` and `2381b558` equal those here.
- **Lists and counts:** `BREAKS.md` has B-001 to B-111 without a gap; 2,521 requirement ids, none twice; 114 mutants, as the README says. Every relative link and anchor in `README.md`, `RESULTS.md` and `BREAKS.md` leads somewhere.

## Plants

Each is a patch in `inspect/plants/`. Controls without a plant: the README test and `proof-evidence` (120 passed), green.

| Plant | Result |
|---|---|
| p01 the version line in `measure` only at version 2 (version 4's fix taken back) | **red**, test of PROOF-642 |
| p02 the same line stops at version 4 | **red**, the same test, so its new bound 5 does work |
| p03 a hold has a term only at version 4, not at 5 | **red**: 6 tests of `settle`; the digests of `limits` and `hostile-limits` |
| p04 a clearing after the expiry is marked only at version 4 | **red**: 2 tests of `settle`. Green in `proof-matrix` and in the `limit` tests of the library |
| p05 `card.limit` stands in the chain from version 4 on | **red**: 8 tests of `ops`. The README test is green |
| p06 digest of `limits` altered in the README | **red** |
| p07 digest of `expiry` altered in the README | **red** |
| p08 the two digests exchanged in the README | **green** (finding 2) |
| p09 digest of the late fixture altered in the README | **green** (finding 3) |
| p10 a killed L26 run with a wrong value is no longer compared with the oracle | **red**, the test that version 4's closing sharpened |
| p11 the mutants of the expiry left out of the rows of `mutants.rs` | **red** |
| p12 B-105 taken out of `BREAKS.md` | **red** |
| p13 *Runs of rules version 4* taken out of `RESULTS.md` | **green** (finding 3) |
| p14 the oracle ends holds only at version 4 | **red**: 17 tests of the oracle, 13 of `compare` |

11 red, 3 green. I read the first failures of p02, p03, p04, p05, p10, p11, p12 and p14: they fail on the planted behaviour. For p01, p06 and p07 I have the name of the one failing test, which is the one aimed at.

## What I ran and saw

| Run | How | Result |
|---|---|---|
| `--lib proof::` at the head | machine alone | 626 passed, 0 failed, 2 ignored |
| `proof-evidence` at the head | machine alone | 120 passed, 0 failed, 5 ignored |
| The README's commands of versions 4 and 5 (`inspect/readme_cmds.py`), release build | shared slot | 10 commands; every line shown is printed. `expiry` with `--kill-seed 7` gives the same digest; `--hold-days` and `--uncleared-permille` at version 3 end with 64 |
| The Python models the new paragraph names: `examples`, `vectors`, `compare` | shared slot | exit 0 each; `compare`: 2,500 streams, 0 differences |
| The ignored timing test of the year, release build | shared slot | passed in 670 s. It ran beside other work, so its figures (about 23 ms for each day closed) are **not a measurement** |

`clock.log` shows no backward step in any minute from 19:30 to 21:46, when these ran.

**The coordinator's run, not mine**, at this commit (`~/projects/nanocrick-retest-v5/target/move/`): card-year leg 3,651 passed, 0 failed, 20 ignored; `settle` at release 208; ants 63; petri 103. The first two are the author's figures. Every digest row says SAME, January and the year at version 4 included.

## Not verified

- The suites at `release` and `long`, and the mutants, in the merged tree.
- The whole card-year leg by my own run; I rely on the coordinator's. Gate legs 1 to 6 at this commit: I saw no run of them.
- The row of `RESULTS.md` for the year at version 4 with `--kill-seed 7`.
- The ignored tests other than the timing test.
- That version 5 touches none of the seven gaps of Regulation Z: I read the list and agree, no more.
- Whether the four findings of `out/v5/m2/INSPECT.md` are still open.

Scripts, patches and logs are in `inspect/`. `make_plants.py`, `prep.sh`, `slot-runs.sh` and `alone-runs.sh` repeat the plants; they name my scratch clones, whose builds I deleted. p01 and the library run come from an earlier form of the scripts: logs in `inspect/logs/first/` and `inspect/logs/clean-lib.log`.
