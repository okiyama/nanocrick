# For the inspector: the closing of rules version 5

State of this page: **Part A only** (the join of the suites lane, the carried findings, the break hunt's entries). The change lane (`cc/v5-change`) is not merged; the sections marked *Part B* are empty until it is. Branch `cc/v5` in `~/projects/nanocrick-v5`, head `781ad471`; base `main` = `cc/card-year` = `791b015f`.

Other pages of mine beside this one: `STATE.md` (log of the work), `TODO-WALK.md` (the walk through `TODO.md`), `MARKERS.md` (the lines of the join and their tests), `HUNT-CHECK.md` (each entry of the break hunt against its reproduction), `README-v5-draft.md`, `RESULTS-v5-draft.md`, `lines-v5.json` (every requirement line, main against the join).

## 1. The whole difference `791b015f..HEAD`, by area

106 commits, 213 files, +26,127 −1,816. Nothing outside `gym/card-year/` and `docs/intent/gym/card-year/` differs (`git diff --stat 791b015f..HEAD -- . ':!gym/card-year' ':!docs/intent/gym/card-year'` is empty; so nothing under `crates/` or `conformance/`).

| Area | Files | + | − | What it is |
|---|---|---|---|---|
| `docs/intent/gym/card-year/rules/` | 8 | 2,134 | 47 | version 5: the request limit, its examples, the mid-year change's examples |
| `…/engine/` | 2 | 205 | 69 | the fourth operator, `--apply-rules`, `--stop-at-epoch` |
| `…/world/` | 2 | 287 | 120 | `limits`, `hostile-limits`, kind 6 |
| `…/proof/` | 2 | 391 | 51 | VL1 to VL5, the suites at four operators, §12.4 *What the README shows*, §13 |
| `…/decisions/`, `card-year-design.md` | 4 | 240 | 9 | the wire edge decision and mapping (documents only), the claim R4/R8 |
| `gym/card-year/src/ops`, `wire`, `run`, `settle` | 21 | 523 | 96 | `card.limit`, kind 6, response 5, the assembly by version |
| `gym/card-year/src/world` | 21 | 1,322 | 132 | generator and checker of version 5 |
| `gym/card-year/src/proof` | 53 | 4,072 | 398 | checker, comparison, suites; `compare_cmd.rs` (the B-120 fix, mine) |
| `gym/card-year/oracle` | 23 | 4,162 | 38 | the oracle at version 5 |
| `gym/card-year/third-model` | 9 | 2,347 | 0 | the third model of the request limit |
| `gym/card-year/tests/**` | 66 | 9,425 | 713 | |
| `gym/card-year/mutants/mutants.txt` | 1 | 596 | 0 | 39 mutants of version 5 (153 in all) |
| `BREAKS.md`, `README.md` | 2 | 473 | 6 | B-112 to B-126; README in part (its final shape is Part B) |

Merges in the range: the lanes of version 5 (`cc/v5-pipe`, `cc/v5-world`, `cc/wire-edge`, `cc/v5-compare`, three of `cc/v4`), and mine, **`86da5baa` = `cc/v5-suites` (`fb17d0e4`) into `cc/v5`**, a merge commit without conflict.

### My commits after `86da5baa`

| Commit | Kind | What |
|---|---|---|
| `df37ecae` | docs | proof-design §3: the pinned sets are five (m3 finding 1) |
| `6e0e6ff8` | spec | proof-design §12.4 *What the README shows*; lines PROOF-688, -689, -690 |
| `4ab7a617` | tests | `tests/proof-matrix/readme.rs` (PROOF-688); the count of mutants in README and BREAKS (PROOF-690); earlier-life cases of `tests/proof-check/version_5.rs` (PROOF-687); eight and nine misses in `src/proof/compare/payments/tests/limit.rs` (PROOF-686) |
| `44338844` | test | V29 at terms of 1, 8 and 3,660 days, versions 4 and 5 (carried finding C4) |
| `10d2e11a` | docs | design §12.2: *Runs of rules version 5* and the cost of the fourth operator |
| `51f4bcac` | test | ignored `scale_long_the_operators_of_the_year_are_timed_with_three_operators_and_with_four` |
| `3cf39b2c` | test, red | another run's image at the name of the last epoch (B-120) |
| `be1201a9` | fix | `src/proof/compare_cmd.rs`: `RunDir::lost` checks that a kept image belongs to the run |
| `0d6ae315` | docs | README: 153 mutants, version 5 in the suites, `check` example in its own directory |
| `fa4dbdcd` | docs | BREAKS.md B-112 to B-126; README *Open breaks* |
| `0d9cb9ac` | spec | PROOF-688, -690 `[x]` |
| `1174a90b` | test | ignored `the_mutants_that_stood_before_rules_version_3_are_killed` (the first 52 of the list, so the four part tests cover all 153) |
| `d7de84bd` | docs | design §13: what the suites run of version 5 (allocation test, `matrix`, seeded kills) |
| `781ad471` | test | the timing test prints whole numbers (the source scan forbids floating point in test programs too; leg 7 was red on it once, see §5) |

## 2. Decisions, each with its reason

1. **The README is guarded by replaying it** (PROOF-688): the test runs every console command of the README in its order and requires the lines shown below it. Reason: m3 and m2 both found stale console output that a pin of single digests does not see. Cost: 250 to 280 s with the machine alone in a debug build (23 commands), inside `proof-matrix`. A `…` line stands for any lines; a `…` inside a line for any characters of that line (README lines 52 and 281 need it). *If that cost is too much for leg 7, the smallest change is `#[ignore = "scale release"]` and a line in the gate's notes; I did not take it, because then nothing in the gate holds the README.*
2. **PROOF-689 stays `[ ]`** until RESULTS has *Runs of rules version 5*; its test (`proof-689-test.patch` in my scratch) goes in with the section in Part B, red first.
3. **PROOF-690 pins two phrases**, the README's and the BREAKS paragraph's count of mutants against the list's length. It does not pin the counts of killed and surviving; those come from a run.
4. **No guard that README *Open breaks* names every open entry.** No line asks for it; the list is by hand. (What no test holds, §3.)
5. **B-120 (H-9) is fixed, B-122 (H-11) is open.** H-9 made `[x]` lines PROOF-536 and -537 untrue (a kept image of the last epoch was not checked to belong to the run, so `compare --epochs 1` passed with another run's image at `epoch-000009.img`); the fix is ten lines added and five removed in `src/proof/compare_cmd.rs` (`RunDir::lost` and a new `keeps`). H-11: PROOF-185 says "the latest of them" and is silent on two images of one epoch, so no `[x]` line is untrue; the coordinator confirmed it stays open.
6. **Entries say less than the hunt's proposals** where the reproduction does not show a statement; `HUNT-CHECK.md` has the list, entry by entry. H-7, H-8, H-15 were not run by me (they need test files built into `crates/`, or 5 minutes and about 21 GB); a read-only check of their text against the code and the lines they name stands in, and each of the three entries says under *Reproduce* that it was shown by a test or script of the hunt and "not run again since".
7. **The cost of the fourth operator is measured by a test that times each operator's calls** (`proof-measure`, ignored, scale long), over `year` at version 4, at version 5 without limits and at version 5. Reason: P1 to P6 time whole runs, in which a difference of milliseconds in 17 s cannot be seen.
8. **The mutant list runs in parts** through the four ignored tests with `NC_CARD_MUTANTS` (`mutants-run.sh`, 7 parts of at most 26), each with the machine alone. Reason: 153 × about 60 s does not fit one turn of the machine that other lanes wait for. Cutting `mutants.txt` itself breaks the tests on the list's length, so the parts are chosen by name.
9. **Development in a scratch clone** (`~/projects/cy-scratch/c5.zBDt/dev`), pulled into the worktree by fast-forward; the worktree never held an uncommitted state while a run that counts used it.
10. *Part B: the README paragraph, the mutant `M-LIMIT-CHAIN-OF-THE-MANIFEST`, P5d findings 6 and 8, RUN-210's clause.*

## 3. What no test holds

- **ENGINE-RUN-210**, the clause "run in partition `4` where `Topology::partition` is `None`": `[x]`, and no test of the base reads the partition a run without `--partition` gets. PROOF-1303 (change lane) counts the threads of a real process; decided after the merge.
- **README *Open breaks*** against the open entries of BREAKS.md.
- **The allocation harness at four operators: three plants stay green** (found by the suites lane's inspection); no line asks for more than PROOF-1314 and -1315 hold.
- **Plants B4 and O2 of version 4** (a hold ends up to a minute early) are caught only by hand-made table tests; the worked examples and `attack oracle` at `fast` stay green under them.
- The counts of killed and surviving mutants in BREAKS.md (*Surviving mutants*) and the README: from a run, not from a test.
- Whatever RESULTS states: PROOF-689 (Part B) holds the section, its first table and the digests of the pinned sets, not the times.

## 4. The plants used (scripts here, never in a commit)

| Script | Plant | Result |
|---|---|---|
| `plants-A.py`, `plants-A.job` (`j12.log`) | `C4-V29-FROM-THE-HEADER` (V29 reads the term from the header's 7 days) | the extended V29 test FAILED (`[]` against `[(7, "settled_s")]`), versions 4 and 5 |
| same | `RUN-SILENT-BESIDE-A-LIFE`, `NO-CAP`, `CAP-2` | the tests of PROOF-687 and -686 FAILED, each |
| `plants-A-pages.sh` (`pages.log`) | P08: the digests of `expiry` and `limits` exchanged in the README | README test FAILED at lines 302, 353, 374; the older pins test (PROOF-757) stays green, which is why PROOF-688 exists |
| same | P09: a digit of the late fixture's digest | FAILED at line 328 |
| same | COUNT-README (114 for 153), COUNT-BREAKS | the count test FAILED, each |
| `h9.job` | none: the test of B-120 was red at `3cf39b2c` (`tag, --epochs 1: epochs compared: 1 (1)`) and green at `be1201a9` | |

All with env-switched plants in the clone `plant`, or edits of pages in a copy; none touched the worktree.

## 5. What was run, and what was not

With the machine alone, under `prlimit --core=1:1`, at `0d9cb9ac` (a trial at the Part A head, `target/c5/prepA/`; it counts for nothing in the closing):

- Digests: every small set and fixture of versions 1 to 5 the same as pinned, also after kills at 7 (and 3, 4 for `limits`); `check` 0 violations and `compare --epochs all` equal for each. A changed `limits` at E = 1, 183, 214 gives the digest of `limits`; E = 215 is refused, exit 64, `CARD-E-VERSION`, no file changed.
- Gate legs 7 to 9: **leg 7 red, 3,680 passed, 1 failed, 22 ignored** — the source scan found `f64` and `1e6` in my timing test. Corrected in `781ad471`, where the scan's 23 tests pass in a shared slot; the leg was not run again at the Part A head. `settle` at release 208, ants 63, petri 103 passed.
- At `781ad471`: the years of versions 2, 3 and 4 give their pinned digests; the year at version 5 gives `63cb15d3…bbcd`, 0 violations, 367 epochs equal to the oracle's, and the same digest after the 25 kills of seed 7.
- `pages.job`: `proof-evidence` 124 passed, 6 ignored; the README test 3 passed in 277 s.

Not run by me: the reproductions of B-118 (H-7), B-119 (H-8) and B-126 (H-15); the whole mutant list (one mutant, `M-EDGE-ADDRESS`, as a trial of the runner: killed); legs 1 to 6. *Part B: the gate, the list, the suites at release.*

## 6. This machine

`tests/proof-evidence/external.rs` kills a shell with SEGV on purpose, and WSL's crash handler writes a dump of about 470 KB to `C:\Users\Julian\AppData\Local\Temp\wsl-crashes` for each such run, whatever `ulimit -c` says: only a core limit of exactly 1 (`prlimit --core=1:1 …`) stops it, because the handler is a pipe. Every leg, every run of `proof-evidence` and every reproduction of an abort (B-112, B-117) ran under it from 05:20 on. Before that, four dumps of my reproductions were written (one of 396 MB); I removed those four and nothing else. Two earlier runs of `proof-evidence` of mine each left a small shell dump that I could not tell from other lanes' and left.

## 7. Part B

*(empty until the change lane's head is given)*
