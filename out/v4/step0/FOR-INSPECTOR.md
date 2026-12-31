# Step 0 of version 4's proof work: the second merge of version 3

Branch `cc/v4-v3b`, worktree `/home/julian/Projects/nanocrick-v4`, from `cc/v4` at `2ff7e1d0`. Nothing was pushed.

| Commit | What it is |
|---|---|
| `548cf420` | The merge of `cc/v3` at `e1e45c60` (merge base `80e9dedc`, 8 commits). It holds the resolutions and nothing else |
| `5b469583` | One comment in `src/proof/scale.rs`: the floors of `kills` count "the rules versions 1 to 3" and no longer "all rules versions" |

No file under `crates/`, `conformance/` or `gym/card-year/fixtures/` differs from either side. Outside the two conflicted files the merge
changes `cc/v4` by exactly the lines that the 8 commits changed on `cc/v3` (the two differences were compared line by line).

## The conflicts

Git reported two, both of them foreseen by the plan.

| File | Which side, and why | Judgement |
|---|---|---|
| `docs/intent/gym/card-year/proof/proof-specs.md` | Merged by requirement id with `specs_merge.py` (the script of the first merge with the new base and sides; `decisions.py` is empty). Texts: `cc/v4`, which alone changed any. Markers: `cc/v3` changed 17 and `cc/v4` 43, none of them the same line, so each line has the marker of the side that changed it | None |
| `gym/card-year/BREAKS.md` | Both entries B-105 stay. Version 3 keeps B-105 and B-106; the entry of version 4 follows as B-107. Everything else is the text of `cc/v3` | The number, as the coordinator decided |

`proof-specs.md` differs from `cc/v4` in the markers of the 17 lines and in nothing else. No id is lost or stands twice; `logs/specs-check.txt` and
`logs/specs-report.txt` are the script's output. Open lines: 147, of which `proof-specs.md` 116, `rules-specs.md` 25, `approval-life-specs.md` 4, `engine-specs.md` 2, as
the plan expects.

## The renumbered break

"`run --fresh` and `compare` removed files and then refused a manifest of rules version 4" was B-105 and is B-107. A search for `B-105`, `B-106` and
`B-107` over the whole tree finds the three headings and nothing else: no test, comment, design page or other entry cites the number, so only the
heading moved. Outside the repository, `out/v4/TODO.md` and `out/v4/L4.md` still say B-105 for it in places; `cc/v5-join` has it as B-105 too.

## The 17 lines

@@LINES@@

## Version 3's attack lane read at version 4

What would pass in silence over a stream of version 4, or leave it out. No suite runs such a stream today, so none of these hides anything now. Each has an
open line of a later lane, whose tests come first there, so nothing was changed here.

| Place | What happens at version 4 | For |
|---|---|---|
| `note_versions` in `src/proof/kills.rs` | It prints lines for the versions 2 and 3 only (`for noted in [2, 3]`). Kills over a version 4 stream are in the sums and on no line of their own, and no test fails | Step 3, PROOF-1225 |
| `unlisted` and `rows` in `tests/proof-evidence/mutants.rs` | They look at ids that begin with `M-PAY-`, `M-FEE-` and `M-OWED-`. A missing expiry mutant, or one that names another case, is noticed by nothing. `REQUIRED` in `src/proof/mutants.rs` has no word for the expiry either | Step 3, PROOF-1231 |
| `killer` in the same file | A case that begins neither with `T` nor with `P` is taken for a fee case. An `L` row would look for `fee_case_l…`: red, not silent | Step 3 |
| `the_mutants_of_rules_version_3_and_of_the_added_checks_of_run_are_killed`, same file, run by hand | It picks entries by those prefixes, so expiry mutants are not among those it runs | Step 3 |
| `attack invariants --case`, `judge_images` in `src/proof/check.rs` | No floors, so nothing evaluated passes. With floors, V26 to V30 have none | L4a and step 2 |
| `pipeline` in `src/proof/compare/payments.rs:750` | It asks for `report statements` where the version is exactly 3. A version 4 case without stated lines or totals would be judged without its report; one with them fails. Today neither gets so far: `constants` gives a term of 0, which is refused | L4b |
| `write` in the same file | It writes the case's fee amounts at version 3 only. A version 4 case gets the default amounts without a word; amounts that are the default hide it | L4b |
| `tests/version-3/mod.rs`, `tests/proof-check/overtaken.rs` | Streams of version 3 alone. The new distances (18, 258, 32,770) say nothing about the checker at version 4 | L4a |

These are bounded or right at version 4 already:

- `tests/settle/fees.rs`: the look back in the second year and at statement 120 is applied at version 4 as well, because `tick` of `tests/settle.rs` holds version 4
  against version 3 at each TICK. A plant that errs at version 4 alone shows it (below).
- `tests/alloc.rs`: the twelve streams have versions 1 to 3 and the test says which. `a_step_that_ends_holds_or_posts_a_clearing_after_the_end_allocates_nothing` of `cc/v4` covers the expiry by calls of the handler.
- `last_values` in `kills.rs` reads the fields by the layout of version 3, and only for F0.
- `tests/proof-kill.rs`, `tests/proof-matrix.rs`, `kills/tests.rs`: lists of streams and cases are compared whole, and a version 4 stream added to a suite turns them red. `assert_both_ran` takes any fixture.
- `tests/proof-evidence/tiers.rs` and the scan in `tests/proof-sim.rs` read sources and depend on no version.

## The runs

@@RUNS@@

`cargo fmt --check` ends with 1, with differences in files all over the workspace, `crates/` and `zoo/` included: the repository is not kept in that form.
`cargo clippy -p nc-gym-card -p nc-gym-card-oracle --all-targets` ends with 101: 1 error and a list of warnings. The error is
`reversed_empty_ranges` at `src/proof/compare/payments/tests.rs:514` (`_ => 1..=0`, an empty range on purpose), a file that this merge does not
change. Neither is a leg of the gate. Logs: `logs/fmt.log`, `logs/clippy.log`.

## For the three next lanes

- **Start from `@@HEAD@@`.** The leg log to compare test names with is `logs/leg.log`; `names.py` compares three logs by program and name.
- **L4a.** `BREAKS.md` ends at B-107, so the next is B-108. The line that B-107 needs (its guard stays green without the fix) is still to be written. The rows above.
- **L4b.** `worked.rs` has new helpers in its tests: `renumber`, which puts any number in the place of a printed one, and the check of a line's end. `tests/proof-compare.rs` shows how a run that judged one barrier too few is made to fail (`checked-one-fewer`). Use both for the expiry cases.
- **Step 3.** The rows above. `fee_plans`, `Schedule::Fees`, `judge_killed` and `assertion::FEES` are the pattern for `L26-aimed`; `judge_killed` reads the last values only for `Schedule::Fees`. The scan of PROOF-412 takes 7 to 8 s under load.
- **Closing.** In `proof-design.md` §13.1 and §13.2 the rows on allocation still speak of seven streams of versions 1 and 2, and call the late fee "Not attacked"; `cc/v3-close` corrects those (`415448f5`). It cannot know the row "`Settlement` allocates no heap memory while it looks for holds at their end: Not attacked", which `tests/alloc.rs` has a test for on `cc/v4`.

## Not verified

- No attack suite ran from the command line, at any scale. The tests of the leg run the ten suites at `fast`.
- `attack mutants` did not run. Of the 90 entries, @@MUTANTS@@ were applied by hand; for the others only the test that each fragment occurs once in its file ran.
- The 18 ignored tests.
- The other legs of the gate.
- `cc/v3-close` was not merged or tried.
