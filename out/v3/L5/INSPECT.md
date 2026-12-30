FIX

Inspection of lane L5, branch `cc/v3-attacks`, `80e9dedc..96abff4b`, 30 December 2026. Own clone (`git clone`, checked out at
`96abff4b`). Scripts and logs: `out/v3/L5/inspect/`. No defect of the program was found; the one blocking finding is in a test.

## Blocking

**1. The test of PROOF-412 still passes when five of the ten suites are no longer required to pass.** The lane repaired this test
(`decd4093`), marked 412 `[x]` on it, and its page says "The scan now passes over a test that names a case" and "None is missed now".
The repair knows one spelling, `case: Some(`. Two other kinds of test still stand in for the suite:

| Suite | Ignored test (the only one that requires the suite) | What the scan accepts in its place |
|---|---|---|
| `determinism` | `proof-matrix.rs`: `determinism_passes_at_the_fast_scale` | `a_case_of_determinism_that_ends_with_an_error_...`, which asserts `!report.passed()` |
| `matrix` | `proof-matrix.rs`: `the_matrix_passes_at_the_fast_scale_...` | `a_stream_of_the_matrix_that_ends_with_an_error_...`, which asserts `!report.passed()` |
| `invariants` | `proof-check.rs`: `the_suite_invariants_holds_at_every_barrier_...` | `a_case_of_the_suite_invariants_that_ends_with_an_error_...`, which asserts `!report.passed()` |
| `engine` | `proof-attacks.rs`: `the_suite_engine_passes_...` | `one_case_runs_alone_...`, whose case is given as `context("one-case", Some("n1"))` |
| `barriers` | `proof-barriers.rs`: `the_suite_barriers_passes_at_scale_fast_...` | `the_killed_lives_start_from_...`, whose case is given as `context("prepared", Some("short-epoch3-..."))` |

Edit that shows it, for each: put `#[ignore = "slow"]` under the `#[test]` of the test in the second column, then
`cargo test -p nc-gym-card --test proof-evidence`. I ran the plant for `determinism`: 118
passed, 0 failed (`plants-run.log`, D5). The other four I did not run (the queue for the lock was hours long); they follow from the
source and from `inspect/scan412.py`, a copy of the scan in Python that agrees with the real test on the clean head and on the two
plants I did run (`kills` caught, `determinism` missed).
`kills`, `sim`, `power`, `errors` and `oracle` are guarded. `inspect/scan412.py 96abff4b` lists which tests the scan counts for each
suite. The hole is older than this lane (the same five stood open at `80e9dedc`); what is new is the claim that it is closed.
What 412 *requires* is true at the head: all ten suites run at `fast` and are required to pass. So the marker is not false today;
its guard is. Repair: do not count a test that contains `!report.passed()`, nor one whose context names a case in any spelling, and add both
forms to `a_suite_required_only_by_an_ignored_test_or_for_one_case_...`. A few lines of test code; no program change.

## Non-blocking

2. **Six of my 38 plants survived**: the one above (D5) and these five. None shows a fault of the program.
   - A8b, A8c: `src/proof/check.rs:731`, `highest - number <= NUMBERS_OWED` made `(highest - number) & 15 <= NUMBERS_OWED`, or
     `(highest - number) as u8 <= NUMBERS_OWED as u8`. All of `proof-check` and `lib proof::check` pass. The three rows that `TODO.md` asked
     for (8, 10, 65,534) are in; they catch a distance read in 3 bits, not in 4 or 8. Rows `[18, 0]` and `[258, 0]` would.
   - B9: `src/proof/kills.rs`, `last_values`, `found != required` made `found < required`. A fee or balance that is too high passes this
     check. PROOF-1089 names only values that are too low. The comparison with the oracle behind it should still see it.
   - C4: `src/proof/determinism.rs`, `twice`: the case `runs-agree:fees` made to run `payments`. All 99 tests of `proof-matrix` pass:
     nothing checks which stream a case of `determinism` ran. The same holds for its other streams.
   - E6: `src/proof/errors.rs`, a function with `use nanocrick::Pipeline as Line; let _ = Line::builder;`. All of `proof-sim` passes. The test
     of PROOF-269 looks for words, as before; B-101 as entered (the plain spelling) is fixed.
3. **F0 is charged three times, not twice.** 3,000 on 25 January, 4,100 on 25 February, 4,100 on 25 March (`rules-design.md` §10.3, F1:
   600,000 + 3,000 + 4,100 + 4,100 = 611,200). The page ("misses two minimum payments"), the comment on `assertion::FEES` in
   `src/proof/parent.rs` ("one charge of each fee in the balance") and comments in `src/proof/kills.rs` ("whose two late fees",
   "each of its two charges") are wrong. The required values 4,100 and 611,200 are right. Because of the third charge `cycle_late_fee` is
   4,100 for a program with a memory too; it is the balance (610,100) that gives it away.
4. **Design text now behind the code**, listed by the author and left: section 13.2 still says of allocation while a fee is charged "Not
   attacked". One more place the author does not name: the row of section 13.2 on "allocate nothing in every situation" also says seven
   streams.

## The seventeen lines

| Line | Cited by a test | Shown, at every version named |
|---|---|---|
| 269 | yes | yes: read in the three suites, one call of `assemble` each; the guard is a word search (E6) |
| 378 | yes | yes: I compared the 15 words `run-...` with the steps of section 2.2 |
| 412 | yes | the requirement holds (my leg ran all ten); **its guard does not hold for five suites. I would not have set it before the repair** |
| 1086 | yes | yes, all three scales by the list of cases; kills seen landing, below |
| 1087, 1088, 1089 | yes | yes; the three defective subjects of 1089 are the ones the line names |
| 1090, 1092 | yes | yes; I also ran both suites at `release`: 63 cases over `fees` in `matrix`, `runs-agree:fees` in `determinism` |
| 1091, 1093 | yes | yes |
| 1094, 1189 | yes | yes: 21 and 14 entries against the two tables of section 11.2 |
| 1095, 1096, 1190 | yes | yes: I applied both memory mutants; the named case fails and the case without a restart passes |
| 1099 | yes | yes: 19 lines `rules version 3:`; F0 is not in the lines of version 2 |

## Kills over F0

`kills.txt` and `life-*.tsv` of my run: `commit:24:after` (next call `pull`, epoch 24), `tick:25:604` (call `on_tick`, survivor 24),
`commit:25:after` (`pull`, epoch 25), `tick:56:1379` (`on_tick`, survivor 55), then the finishing life. This is what the page says. A program
that remembers its own charges is caught: M-FEE-MEMORY, and my A1, which puts the fee on the statement from memory; F0 without a kill
passes on both. For version 3 the report prints 2 commit and 2 tick kills in the case `F0-aimed`.

## Plants

38 made, 32 caught, 6 survived. Chosen before I read the author's list; about half coincide with his, and no survivor is on it. Edits:
`inspect/plants_inspector.py` and `inspect/plant-patches/`; results: `inspect/plants-run.log`. Three more are withdrawn and not counted: A2 (never took
effect in a life), A3 (no change of behaviour: the setter cuts the value to 48 bits), B12 (no defect as written).

- Program, 9: a statement's fee from memory; look back only in the first 12 cycles; an allocation at a charge and one at a payment out of
  turn; year total without its own statement; mark only with a fee; distance in 3, 4 and 8 bits (A8b, A8c survived).
- Suite `kills`, 12: second fee at epoch 55; kill one record early; one kill at rest judged; last values not read; balance not required; killed run
  not kept; F0 as version 2; F0 only from `release`; only lower values wrong (B9 survived); order of kills; reference judged for the killed run;
  slot 2 for slot 3.
- `matrix`, `determinism`, 5: `fees` only at `long`, twice; a run compared with itself; `fees` runs `payments` (C4 survived); outputs of `fees` not compared.
- Mutant and tier machinery, 5: silent test not counted; silent line gone; wrong case named; suite test of `kills` ignored; that of `determinism`
  ignored (D5 survived).
- Comparison and tests, 7: judged count from the images; total by its first digits; lower total; mark not required; B-101 again; B-101 by alias (E6 survived);
  a test's image left unchanged.

Mutants: 16 of the 38 new entries applied as stated (the two memory ones among them; ids in `plants-run.log`). All 16 named cases fail; both cases without
a restart pass.

## What must not move

- `crates/`, `conformance/`: no change. Fixtures: none against `80e9dedc`; `golden` and `hostile` equal `cc/card-year`; only `payments/` differs from it, by
  texts that were there at the start commit.
- No pinned digest was edited, and the suites that hold them pass, so the outputs of versions 1 and 2 are unchanged.
- Test names of both legs compared by program: 12 new, 7 renamed, none removed. I read every changed older test; none is weaker.
- `BREAKS.md`: B-001 to B-104 without a gap; its format test passes. B-101 agrees with the code, and the suites did use `assemble` at `f37b083`. I found no
  break of the program to enter.
- The 18th ignored test is `mutants::the_mutants_of_rules_version_3_and_of_the_added_checks_of_run_are_killed`. Ignoring it is right: it took the author 2,275 s,
  `attack mutants` is in no fast tier (section 15), and its older sibling is ignored in the same way.

## Cost

"Already at the start commit" is true: the programs of `join/leg-80e9dedc.log` add up to 851 s, against 824 s at `8bc45d92` and 917 s at the head. In the five
programs the lane added to, 232 s became 242 s: about 10 s. My own leg took 1,267 s on a busier machine; `proof-sim` alone took 366 s of it.

## The eight text points

All eight are read correctly. 1: section 15 says 5 minutes, on the reference machine. 2 and 3: as quoted. 4: section 5.5 is silent on F0; 9.4 has it.
5: section 11.2 asks for a mutant for each check and names none for `run`. 6: ambiguous as he says; P11 fails on the mutant. 7: his reading is the one that
makes F17 the case that catches it, and it does. 8: the name is as quoted and misleads for the two memory mutants.

## Runs

All under the lock, after a build. No suspend fell in any of them (14 `PM: suspend` lines before and after each).

| Run | Result | Time |
|---|---|---|
| Card-year leg at the head, 11:19 to 11:40 | 2,881 passed, 0 failed, 18 ignored | 1,267 s |
| `--release --test settle` | 152 passed, 0 failed | 2 s |
| `attack kills`, `matrix`, `determinism`, `oracle` at `fast`, release build | 14, 96, 7, 98 cases passed, 0 failed | 1, 2, 0, 5 s |
| `attack kills`, `matrix`, `determinism` at `release` | 100, 441, 9 cases passed, 0 failed | 13, 11, 1 s |
| Plants and 16 mutants, 12:03 to 12:46 | above | 43 min |

The counts of `kills` at `release` are those the comment in `scale.rs` computes (2149, 2149, 122, 1854, 1030, 92).

## Not checked

- The ignore plants for `matrix`, `invariants`, `engine` and `barriers` were built and not run (finding 1). Nor was a corrected A2, a
  charge remembered in a file that outlives the kill.
- 22 of the 38 new mutants: read, not applied. The 52 older ones: not run.
- The scale `long`, `attack all`, the tests named `scale_release`, the other legs of the gate, and a leg of my own at the start commit.
- I waited for the lock in tasks of my session, not in one foreground call: a call here ends after three minutes.
