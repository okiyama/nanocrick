# Inspection of lane P5d: `cc/v5-change`, head `78a4db83`

**Verdict: (being written; the plants are still running. See the end of this file for where the page stands.)**

Inspected in clones of my own under `~/projects/cy-scratch/insp-change.yEgI/` (`repo` clean, `repoB` with my plants, `repoM` the trial join). Nothing in `~/projects/nanocrick-v5-change` was touched, nothing committed or pushed. Scripts and logs: `inspect/`.

VERDICT-AND-FINDINGS

## 4. SWITCH-032 (the emptied table of N3 keeps its run tag)

- **The reason is true of the program.** `start` refuses an image whose tag is 0: `src/run/images.rs:158` gives `Refusal::Untagged`, which becomes `CARD-E-IMAGE-UNTAGGED`. Every accepted TICK writes the tag: `src/settle/settlement.rs:70` (a TICK that is not effective) and `:166` (the end of a settlement step). No operator and no settlement code reads `WORLD.run_tag`; only the start check does (read: `grep run_tag src/ops src/settle`).
- **The wording is exact.** WORLD is slot 0 and `run_tag` is the `u64` at byte 0 (`src/wire/layout.rs:405`). `blank` in `runs.rs` keeps bytes 0 to 7 of the table and zeroes the rest.
- **The result is what the program gives, and what a table of zero bytes gives.** The lane's test `killed_changes_have_the_digests_…` requires `3ea43dc5…` at epoch 61 of N3, with first difference at epoch 39, code 3 and 3 egress records; it is green in my runs (`inspect/times.log`, `inspect/plant-none.log`). I also let the independent oracle begin with a table of zero bytes at the record after the CHECKPOINT of epoch 38 (`inspect/inspect.rs`, `n3_from_a_table_of_zero_bytes_by_the_oracle`): it leaves `3ea43dc5…` at epoch 61 as well, and its table has the tag again (`inspect/facts.log`). The test puts the page's tag into bytes 0 to 7 before it hashes, so the digest cannot show which tag the table had; that is the same for every digest of the page.
- **One text was left behind.** `mid-year-rule-examples.md:991` (Y14, row N3) still says "version 5 with a table of zero bytes". The line, §10.1 and §12 of the design say "but for `WORLD.run_tag`". One clause in that row.

## 5. The author's claims

| Claim | From the logs | Mine |
|---|---|---|
| Leg: 3,680 passed, 0 failed, 19 ignored, 964 s | `main-pc/turn.txt`: head `78a4db83`, dirty 0, `back 0` before and after, 963.91 s. `leg.log` sums to these numbers. That a `cargo clean` came before cannot be read from the log: it begins with `Finished … in 0.04s`, since the build was a step of its own | not repeated |
| Release `settle` 208 | `turn.txt`: head `78a4db83`, dirty 0, 208 passed | not repeated |
| Suite at `fast`: 113 cases, 10 of 10 kills, 25 s | **The log does not name a head** (`turn.txt`: `head` is empty, because the run was started in a scratch directory). Counts as claimed | `inspect/suite-fast.log`: head `78a4db83`, clean, release build of my clone, machine alone, `back 0`: passed, 113 cases, 10 of 10 landed, 27.6 s. Equal to the author's log but for the lines of the lives |
| Suite at `release`: 127 cases, 15 of 15 kills, 54 s and 45 s | the same: no head in `turn.txt` for either run | `inspect/suite-release.log`: passed, 127 cases, 15 of 15 landed, "the claim is shown for a year", 76.4 s (load 21). Equal to `suite-release-final.log` but for the lines of the lives |
| No earlier test gone | `names.py ../m2/logs/leg2.log main-pc/leg.log`, run by me: 0 gone, 29 new, all in `proof-change`, no other result | |
| Plants all red | `plants.log`, `plants2.log`: every row FAILED, every named test green without a plant. `turn.txt` gives `64b8be45 dirty 14` for `plants2`, where the page says "code and tests of `c7962405`": the log cannot show which tests were in the clone | not repeated; see my plants |

**19 ignored, where `cc/v5-suites` has 20.** The 19 are those of the base (`0076ca87`: 3,651 passed, 19 ignored); this lane adds 29 tests and none is ignored. The sibling lane added one ignored test of its own, the run of its 39 mutants (`mutants::the_mutants_of_rules_version_5_are_killed`; `P5c/FOR-INSPECTOR.md`: "20 new (19 that run, 1 ignored)"). After the join the leg has 20.

The clock: `~/projects/clock.log` had 289 lines when I began, all `back 0`; every run of mine notes the line before and after.

## 6. The cost of `proof-change`

The program makes about 900 processes of a debug build. The suite itself (`the_suite_passes…`) makes 238 of them. The comparison over Z (133 processes) is made **four times**: once for `judged::` (shared there), once by the suite, and once in each of the two tests of `year.rs`, which call `complete(&maker, Z)` again although they change nothing in it.

Times with the machine alone, each test timed (`--report-time`); other agents were compiling, and the load differs a lot between runs:

| Run | Whole program | The two `year::` tests | Load before, after |
|---|---|---|---|
| clean head (`inspect/times.log`) | 158.8 s | 121.9 s, 114.9 s | 24, 40 |
| trial (`inspect/times-trial.log`, `inspect/trial.diff`) | **53.1 s** | 42.3 s, 34.2 s | 24, 29 |
| clean head again (`inspect/times-again.log`) | 75.5 s | 50.4 s, 56.9 s | 19, 27 |

**Proposal, cheapest first; none loses an assertion.**
1. `year.rs`, `beside_z`: take `judged::world().whole.streams[0].clone()` in place of `complete(&maker, &made(d, "Z", …))`. One line and two `pub`. 266 processes fewer, about 30% of the program; in my trial 53 s against 75 s for the clean head run next to it. On the author's 123 s that is about 85 s.
2. If more is wanted: `killed_changes_have_the_digests…` and `a_change_that_loses_something…` make their runs one after another; `run_cases` (which `complete` uses already) would make them side by side. They were the two longest tests in the trial (43 s, 52 s).
3. Not needed then: a smaller year. The year tests must have 365 days and a July, and cost 34 to 42 s once Z is shared.

The first measurement shows how much the number depends on what else runs: 159 s and 75 s for the same program twenty minutes apart. The author's 123 s is inside that spread, so "just over the limit" is not a firm fact either way.

## 7. What the join must know

Tried in `repoM`; every merge aborted or kept as loose objects there.

| Merge | Result |
|---|---|
| `f316ee4d` (suites) into `78a4db83` | clean. Auto-merged: `proof-design.md`, `proof-specs.md`, `parent.rs`, `scale.rs` |
| `e09a6038` (m3) into `78a4db83` | clean. Auto-merged: `proof-design.md`, `proof-specs.md` |
| m3, then suites | **conflict in `gym/card-year/tests/proof-evidence/mutants.rs`** (lines 572 to 698: m3's comment "The rows of the four tables" against the suites lane's table `LIMIT_MUTANTS`). Not this lane's file. I took the suites side to go on |
| …, then change | clean. Auto-merged: `proof-design.md`, `proof-specs.md`, `parent.rs`, `scale.rs` |

After the three-way join:
- `readme-m3.patch` **applies** (`git apply --check`); `readme.patch` does not (hunk at line 128).
- **README, the paragraph "Rules version 5, in part" (line 182): false after the join whichever patch is applied.** It says "Of the attack suites `oracle` and `invariants` run them", which the suites lane ends; `readme-m3.patch` keeps that sentence and only replaces the one after it. The sibling inspection found that `P5c/docs.py … readme` and `readme-m3.patch` exclude each other. Write the paragraph by hand from both.
- `proof-specs.md`: 1,118 ids, none twice. PROOF-692, 693, 694 are used by this lane alone; 688 to 691 and 695 to 699 stay free. PROOF-1303 is `[ ]` on suites and `[x]` here; the join has `[x]`, which is right. `BREAKS.md` ends at B-111 on all three; **B-112 is free**.
- **`M-LIMIT-CHAIN-OF-THE-MANIFEST`** (suites, `tests/proof-evidence/mutants.rs:689`, `mutants.txt:2160`) names `change::the_assembled_chain_has_three_operators_for_version_4_and_four_for_version_5`, a test of the base in `tests/change.rs:228` that assembles in process and cites `ENGINE-RUN-210` to `226`. The design's table calls its case "the test on the assembled chain in §9.7", and §9.7 gives that name to PROOF-1303, whose test is this lane's `proof-change::a_life_of_the_version_before_has_three_operators_and_one_of_version_5_has_four` (threads of a real process over the manifest of `limits`). Both exist after the join and both would kill the mutant (the author's plant `ALWAYS-FOUR` is nearly the same defect). Decide one: name PROOF-1303's test in `killer()` and in `mutants.txt` and run that mutant again, or keep the cheaper test and change the words of the design's row so that it does not point at §9.7.
- `tests/proof-evidence/tiers.rs:34`: the test is still called `attack_all_runs_all_ten_suites_…`; there are eleven. The name stays by the rule that no test name is lost; the author says so.
- Lists and counts I searched in the joined tree (`ten suites`, `10 suites`, lists that end `oracle, determinism`): the usage text, `Suite::ALL_IN_PROCESS`, `FAST_TIER`, PROOF-412 and the design's command table all have `change`. `BREAKS.md:2250` says "ten suites" in an old entry, which is history and stays.
- I built the joined tree and ran (`inspect/join-tests.log`): library tests of `proof::scale`, `suite`, `mutants`, `attack_cmd` 10 passed; JOIN-RESULTS

## 8. Engine, and the rest

- `git diff --stat 0076ca87..78a4db83 -- crates conformance` is empty. So is the same over the three-way join against m3 for this lane's part. No manifest and no `Cargo.lock` changes.
- `BREAKS.md` is unchanged. **I found no break of the program or of the harness**; no number taken.

REST
