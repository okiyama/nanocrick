# The attack suites at rules version 3: for the inspector

Branch `cc/v3-attacks`, worktree `/home/julian/Projects/nanocrick-v3-attacks`, start `80e9dedc`, head `e1e45c60`.
The sections up to "Not verified" were written for `96abff4b`; what changed after the inspection is in "Fix round" at the end.
All paths below are inside `gym/card-year/` unless they begin with `docs/`.

## Commits

- `a163ae19` card-year: failing tests for the attack suites at rules version 3
- `cf212b9e` card-year: kills around both late fees of F0, and `fees` in matrix and determinism
- `d73f7802` card-year: 38 mutants for rules version 3 and for the checks of `run`
- `decd4093` card-year: a test of one case no longer counts as a run of its suite
- `8bc45d92` card-year: B-101 is fixed; the attack lines of rules version 3 are marked
- `96abff4b` card-year: BREAKS.md records the run of the 38 added mutants
- `d0fade61` card-year: the checks of the attack suites see six defects they passed
- `e1e45c60` card-year: BREAKS.md: B-105 and B-106, two holes in tests that were taken for closed

Nothing under `crates/` or `conformance/` changed, and no fixture. `git diff cc/card-year -- gym/card-year/fixtures/golden
gym/card-year/fixtures/hostile` is empty. No text of a requirement or a design changed; only markers did.

## What was built

**Kills around two late fees (`src/proof/kills.rs`).** F0 is the worked example in which one account misses three
minimum payments: the TICK of 25 January 2028 charges 3,000 cents, that of 25 February charges 4,100, because the first
fee is on a statement within the look back, and that of 25 March charges 4,100 again. The kills are around the first two. At every scale `attack kills` now runs F0 twice. `F0-survivor-0` has the two
plans that every stream has. `F0-aimed` kills four lives: right after the commit of epoch 24 (before the first charge),
at the return of the TICK that makes the first charge (epoch 25, charge in memory only), right after the commit of
epoch 25 (charge on disk), and at the return of the TICK of the second charge (epoch 56). The survivors are 24, 24, 25
and 55. The third kill is the one that matters for a program with a memory of its own: the life that makes the second
charge never saw the first.

When the killed run has finished, the suite first reads LEDGER slot 3 of its newest image and requires `cycle_late_fee`
4,100 and `posted_balance` 611,200 (600,000 and the three fees). A program that charges the second fee as a first one still ends with
`cycle_late_fee` 4,100, by the third charge; its balance is 610,100, and that gives it away. Then it compares the whole run with the oracle, sinks and last barrier, and only
then removes the outputs. Each of the two kills "right after a commit" must have landed on the pull that follows it.
The report prints where the kills over F0 landed on lines that begin with `rules version 3:`, and those lines never
mix with the lines of version 2.

**`fees` in `matrix` and `determinism`.** Both suites run the fixture `fees` from the scale `release` on.

**Mutants (`mutants/mutants.txt`).** 38 new entries: the 21 of the late fee and the 14 of payments out of turn from proof
design section 11.2, each against the case that section names, and three for checks of `card-year run` that had none.
Two of the 35 decide from the program's own memory and not from the slot. Only a restart shows that, so their entries
also name the same case without a restart, which has to pass on the mutant.

**Other tests.** Five streams of version 3 in `tests/alloc.rs` (48 cases, before 28); the look back of the settlement in
the second year and at statement 120 (`tests/settle/fees.rs`); the four gaps of the closure check.

## The seventeen lines

All seventeen are `[x]`.

| Line | What shows it |
|---|---|
| 1086 | `kills/tests.rs`: `at_every_scale_four_kills_are_aimed_around_the_first_two_charges_of_f0`; `tests/proof-kill.rs`: `a_run_killed_on_both_sides_of_two_late_fees_charges_each_once_and_equals_the_oracle` |
| 1087, 1088, 1089 | `kills/tests.rs`: `a_killed_run_of_f0_with_another_last_fee_or_another_balance_or_another_egress_fails` (fee 3,000 with 611,200; fee 4,100 with 610,100; one bit of egress), and the run above |
| 1090, 1092 | `tests/proof-matrix.rs`: `each_scale_of_the_matrix_...`, `each_scale_of_determinism_...`; `tests/proof-matrix/fees.rs`: `a_cell_and_a_process_over_fees_and_the_two_runs_of_each_added_stream_pass_at_the_scale_release` runs one cell, one process case and the double run |
| 1091 | `src/proof/matrix.rs`: `a_cell_over_fees_whose_export_has_another_late_fee_on_one_statement_is_a_failed_case` |
| 1093 | `tests/proof-matrix/fees.rs`: `two_runs_of_fees_whose_exports_differ_in_one_late_fee_do_not_agree` |
| 1094, 1189 | `tests/proof-evidence/mutants.rs`: the two tables `FEE_MUTANTS` and `OWED_MUTANTS`, typed from the design, and `the_list_holds_each_mutant_of_...` |
| 1095, 1096, 1190 | `each_mutant_that_decides_from_its_own_memory_is_listed_with_its_case_without_a_restart`; `tests/proof-compare.rs`: `the_overtaken_case_t8_without_a_stop_holds_of_the_program_a_user_runs` |
| 1099 | `kills/tests.rs`: `where_the_kills_over_streams_of_rules_version_2_and_of_version_3_landed_is_told_apart_...` |
| 378 | Was open for two reasons: section 6.6 of the rules had no mutant, and three checks of `run` had none (memory and threads before a stream is generated; files changed under the run; the export is the state of the last commit). `each_check_of_run_is_required_by_a_word_of_its_own_and_has_an_entry` lists the checks by hand |
| 412 | Was reopened when the suite `errors` came in. The suite does run at `fast`; the test that says so was too weak. See "A gap in the test of 412" |
| 269 | Was open because of B-101: the test read the sources of `sim` and `power` and not those of `errors`. It now reads every file of the three |

**A gap in the test of 412.** The test reads the sources and asks that some running test requires each suite to pass at
`fast`. It also accepted a test that runs one case of the suite. I took the requirement out of the real test of `errors`, and
the scan stayed green because a test of a single case remained. The repair of `decd4093` passed over
a test that names a case in the spelling `case: Some(` and no other, and the claim that this closed the gap was wrong: five suites could
still be left out (B-105). See "Fix round".

## The mutants

None survives. `T` and `F` names are cases of `tests/proof-compare.rs`, which run the program a user runs. The suite's own runner tried the
38 at `8bc45d92`: 38 killed, 0 survived, 0 broken, and both cases without a restart passed (`mutants-8bc45d92.log`).

| Mutant | Defect | Killed by |
|---|---|---|
| `M-FEE-FIVE-CYCLES` | The look back of the late fee covers five cycles. | F2 |
| `M-FEE-SEVEN-CYCLES` | The look back of the late fee covers seven cycles. | F3 |
| `M-FEE-ACCOUNT-BEFORE` | The look back does not end at statement 0 and goes on in the statements of the account before. | F16 |
| `M-FEE-NO-CAP` | A late fee may be higher than the minimum payment that was missed. | F4 |
| `M-FEE-CAP-IS-UNPAID-PART` | A late fee is at most the part of the minimum payment that is still unpaid. | F6 |
| `M-FEE-AMOUNTS-EXCHANGED` | The two amounts are exchanged. | F0 |
| `M-FEE-FROM-THE-MARKS` | A past-due mark makes a repeat, not a fee. | F14 |
| `M-FEE-ONLY-FIRST-COUNTS` | Only a fee equal to the first amount makes a repeat. | F2 |
| `M-FEE-CAPPED-NOT-COUNTED` | A fee that was capped makes no repeat. | F15 |
| `M-FEE-AFTER-CLOSE` | The late fee is charged after the cycle closes of its step. | F12 |
| `M-FEE-IS-A-PURCHASE` | The late fee is counted among the purchases of the cycle as well. | F0 |
| `M-FEE-CLEARED-AFTER-THE-STEP` | A step that closes two cycles puts the late fee of the first on both statements: it is cleared once, at the end. | F17 |
| `M-FEE-DUE-TESTS-FIRST` | All due tests of a step are made before its first cycle close. | F18 |
| `M-FEE-NOT-IN-MINIMUM` | The late fee is left out of the minimum payment. | F0 |
| `M-FEE-AT-VERSION-2` | A run of rules version 2 charges late fees. | P0 |
| `M-FEE-MEMORY` | The settlement decides between the two amounts from what it remembers of its own charges. Only a restart shows it. | F0-aimed; the case without a restart passes |
| `M-FEE-YEAR-OF-DUE-DAY` | The report counts a late fee in the year in which its statement is due. | F19 |
| `M-FEE-ALL-YEARS` | The report adds up the late fees of all years. | F11 |
| `M-FEE-ALL-ACCOUNTS` | The report adds up the late fees of all accounts. | F16 |
| `M-FEE-CAP-16-BITS` | The cap of the late fee is the low 16 bits of the minimum payment. | WIDE-MINIMUM |
| `M-FEE-SIGNED` | An amount of the late fee is read as a number with a sign. | WIDE-AMOUNT |
| `M-OWED-IS-MONEY` | The step credits all 48 bits of the window, so an owed number becomes money. | T7 |
| `M-OWED-CLEARED-BY-STEP` | The step clears the owed numbers with the window. | T7 |
| `M-OWED-REACH-OF-FOUR` | Four numbers below the highest can still be taken. | T2 |
| `M-OWED-SIXTH-TAKEN` | The number just out of reach is taken as well. | T2 |
| `M-OWED-BIT-KEPT` | A number taken out of turn stays owed, so a repeat is credited again. | T10 |
| `M-OWED-LOWERS-NEXT` | A number taken out of turn becomes the next one. | T1 |
| `M-OWED-DO-NOT-MOVE` | The owed numbers stay in their places when the highest number rises. | T4 |
| `M-OWED-FORGOTTEN` | A payment in turn forgets the numbers owed before it. | T5 |
| `M-OWED-NOT-MARKED` | The numbers just passed over are not owed. | T1 |
| `M-OWED-HIGHEST-MARKED` | The number that was the highest is owed although it has come. | T5 |
| `M-OWED-MEMORY` | The operator writes the owed numbers to the slot and decides from a copy in its own memory. Only a restart shows it. | T8; the case without a restart passes |
| `M-OWED-AT-VERSION-2` | A run of rules version 2 takes a payment out of turn. | P11 |
| `M-OWED-REPORT-FIRST` | The report names the first amount as the most a late payment can cost. | F0 |
| `M-OWED-REPORT-REPEAT` | The report names the repeat amount as the most a late payment can cost. | F22 |
| `M-RUN-LIMITS` | A stream is generated before the memory and the threads of the run are known to be there. | `limits`: `a_run_whose_memory_or_threads_cannot_be_had_is_refused_before_a_stream_is_generated` |
| `M-RUN-FILES-CHANGED` | A run prints its digest over files that something changed under it. | `proof-core`: `directory::a_file_changed_after_the_digest_was_made_and_before_it_is_printed_costs_the_digest` |
| `M-RUN-EXPORT-STATE` | A run prints its digest over an export of another state than its last commit. | `proof-core`: `directory::an_export_of_another_state_than_the_last_commit_costs_the_digest` |

## Plants

Each plant is one defect put into a clone of the branch by `plants.py` (beside this page); the logs are `plants.log` and `plants-2.log`. There are 48 plants. Forty-six were caught when first
tried. Two were missed: the suite `errors` run without a requirement to pass, and its test ignored. They showed the
gap in the test of 412 above, and both are caught since `decd4093`. That repair was too narrow, as the inspection showed; see "Fix round".

What they were, by group:

- Kills around F0: 14, among them a TICK kill aimed at the CHECKPOINT, records pulled ahead of the barrier, the values
  read after the outputs are gone, a comparison that finds nothing, F0 counted at version 2, and a settlement that adds the
  second fee twice when it is the first one that its life charges, which only a restart shows. One of the 14 puts back a floor of before.
- `fees` in `matrix` and `determinism`: 5, among them the export, the digests and the epoch lines not compared.
- T8 without a stop: 1.
- Judged barriers, printed totals and line ends, distance to the highest number (gaps a to d): 9.
- The look back behind cycle 12: 3 (five cycles, seven cycles, the cycle read modulo 64).
- Allocation: 2 (a collected look back in the charge, a boxed byte in a payment out of turn).
- My own against PROOF-1179: 2. The report leaves the mark `PAST_DUE` out where a statement has no late fee (caught by
  `F22-without-fees`), and the suite judges only the first stated line of a case.
- Sources and lists: 12, for lines 269, 378, 412, 1094, 1096, 1189 and 1190.

## Runs

All under the machine lock, after a build without running. The log lines are in `runs.txt`. No suspend fell in the runs listed: the
count of `PM: suspend` lines was the same before and after each. One run of the leg at the head (07:35) did span a suspend; I
stopped it, and it does not count.

| Run | Head | Result | Time |
|---|---|---|---|
| Whole leg, `cargo test -p nc-gym-card -p nc-gym-card-oracle --no-fail-fast` | `96abff4b` | 2,881 passed, 0 failed, 18 ignored (start commit: 2,870, 0, 17) | 918 s |
| `cargo test --release -p nc-gym-card --test settle` | `96abff4b` | 152 passed | 1 s |
| `attack kills --scale fast` | `96abff4b` | 14 cases passed (12 before) | 10 s |
| `attack matrix --scale fast` | `96abff4b` | 96 cases passed | 33 s |
| `attack determinism --scale fast` | `96abff4b` | 7 cases passed | 3 s |
| `attack oracle --scale fast` | `96abff4b` | 98 cases passed | 21 s |
| `attack kills --scale release` | `96abff4b` | 100 cases passed (98 before) | 7 s |
| `attack matrix --scale release` | `96abff4b` | 441 cases passed (378 before: 63 over `fees`) | 9 s |
| `attack determinism --scale release` | `96abff4b` | 9 cases passed (8 before) | 1 s |
| Whole leg, earlier | `8bc45d92` | 2,881 passed, 0 failed, 18 ignored | 825 s |
| The 38 added mutants, by the suite's own runner | `8bc45d92` | 38 killed | 2,275 s |

`96abff4b` differs from `8bc45d92` by one paragraph of `BREAKS.md`. The 11 tests more than at the start are new test
functions, and so is the ignored one, which runs the 38 mutants by hand. The red run before the code is in `red-run.log`.

## Cost at `fast`

The whole leg took 825 s at `8bc45d92` and 918 s at the head; the leg of the start commit took about 850 s (its test programs add up to 851 s, mine to
824 s). The difference is noise between two runs on a machine where other lanes compile. By test program, where this lane added
something:

| Test program | Start | This lane |
|---|---|---|
| `proof-matrix` | 122.7 s | 127.8 s |
| `alloc` | 25.3 s | 27.2 s |
| `lib` | 53.5 s | 55.3 s |
| `settle` | 6.8 s | 7.7 s |
| `proof-kill` | 23.8 s | 24.4 s |

So the additions cost about 10 s together. `attack kills --scale fast` alone takes 10 s with and without F0.

## Breaks

No attack found a defect in the program. B-101 (a gap in a test, not in the program) is fixed and says so. The fix round added B-105 and
B-106, two gaps in tests that had been taken for closed.

## Text

Nothing here was edited. Each needs a decision by whoever owns the text.

1. `docs/intent/gym/card-year/proof/proof-design.md`, section 15, limits the tier `fast` to 5 minutes. The tier takes about 14 minutes on
   this machine, and it did so at the start commit. This lane did not cause it and cannot repair it: without its additions the
   tier would still be far above the limit. The limit is stated for the reference machine, and this is another one. The three
   longest test programs are `proof-sim` (218 s), `proof-matrix` (128 s) and `proof-errors` (103 s). Either the row "Fast" of
   section 15 changes, or work of those three moves to `release`. I moved nothing.
2. The same file, section 11.4 and the row on allocation in section 13: "seven streams", "28 cases", versions 1 and 2. There
   are now twelve streams and 48 cases, five of them of version 3.
3. Section 13.2, row "`Settlement` allocates no heap memory while it charges a late fee": "Not attacked". It is attacked now. The row "The
   operators and the handler allocate nothing in every situation" of the same section still says seven streams; there are twelve.
4. Section 5.5, "Streams of rules version 2" and "One kill is aimed": silent on F0 and on the lines `rules version 3:`.
   Section 9.4 and lines 1086 and 1099 say it, and I followed those.
5. The table of mutants in section 11.2 names no mutants for the three checks of `run` in section 2.2; line 378 asks for one
   each. I chose them, and the words that `src/proof/mutants.rs` requires: `run-memory-and-threads`, `run-files-changed`,
   `run-export-is-the-last-commit`, `rules-6.6` and `report-late-fee`.
6. "A payment is taken out of turn at `R = 2`" can be read in two ways, because version 2 keeps no owed numbers. The mutant
   takes any lower number there. P11 catches it.
7. "`cycle_late_fee` is cleared at the end of the step and not at each close": the mutant clears it at the end of a step
   that closed a cycle. Cleared at the end of every step, a fee would be lost whenever the cycle closes in a later step, which F0 shows.
8. The report of `attack mutants` calls the `silent` check "the checker stays silent over a known blind spot". For the two
   mutants with a memory it is a case without a restart that has to pass. The name is unchanged.

## Not verified

- The scale `long` of any suite. The floors of `kills` at `long` are computed: the old parts plus the counts of F0, which are the
  same at every scale. At `release` the same computation gave exactly what the run then counted.
- `attack mutants` over all 90 entries. The 52 older mutants were not run again. Nothing under `src/ops` or `src/settle` changed.
- `attack all --scale release` and the tests with `scale_release` in their names. Only the three suites above ran at `release`.

## Fix round

After `INSPECT.md`: `d0fade61` (tests and comments) and `e1e45c60` (`BREAKS.md`). No program code changed: under `src/` only comments and
one test module did. Scripts, plant patches and logs are in `fix/` beside this page. The plants ran in a clone at `e1e45c60`, on test
programs built from it; `fix/plants.log` has every result. All five changed test groups pass there without a plant.

**1. The test of PROOF-412 (blocking).** Reproduced first at `96abff4b`: with `determinism_passes_at_the_fast_scale` ignored, `proof-evidence`
gave 118 passed, 0 failed. The scan in `tests/proof-evidence/tiers.rs` no longer looks for bad spellings; it accepts only a good one. A test
counts for a suite when

- no attribute before or after `#[test]` can keep it from running (`ignore`, also inside `cfg_attr`, or `cfg`);
- it says `assert!(<report>.passed()` as a statement of its own, not negated, not joined by `||`, not inside a block, with no `return` before it;
- that report is what a call of the suite returned, in the test or in a function of its file one level deep;
- the context of that call gives the scale `fast` and no case, in one of three forms: `SuiteContext { .. }` in full, a call of `context`, or a
  variable bound to one of these.

Any other form counts as missing, so a new way to write a test makes the scan red and not blind. At the head exactly one test counts for each of the
ten suites. The test of the scan itself has 24 rows of tests that must not count, the inspector's two forms among them.
Then the suite's own test was ignored for each suite in turn. All ten plants are red, and each names its suite and no other:

| Suite | Ignored | Reported |
|---|---|---|
| `kills` | `proof-kill.rs`: `the_suite_kills_passes_...` | `["kills"]` |
| `barriers` | `proof-barriers.rs`: `the_suite_barriers_passes_...` | `["barriers"]` |
| `sim` | `proof-sim.rs`: `the_report_of_attack_sim_passes_...` | `["sim"]` |
| `power` | `proof-sim/power.rs`: `the_report_of_attack_power_passes_...` | `["power"]` |
| `errors` | `proof-errors.rs`: `the_suite_passes_at_the_scale_fast_...` | `["errors"]` |
| `matrix` | `proof-matrix.rs`: `the_matrix_passes_at_the_fast_scale_...` | `["matrix"]` |
| `invariants` | `proof-check.rs`: `the_suite_invariants_holds_...` | `["invariants"]` |
| `oracle` | `proof-compare.rs`: `the_oracle_agrees_with_the_engine_...` | `["oracle"]` |
| `determinism` | `proof-matrix.rs`: `determinism_passes_at_the_fast_scale` | `["determinism"]` |
| `engine` | `proof-attacks.rs`: `the_suite_engine_passes_...` | `["engine"]` |

412 keeps `[x]`.

**2. Distance in the checker.** Rows `[18, 0]`, `[258, 0]` and `[32_770, 0]` in `tests/proof-check/overtaken.rs`. The last one is 2 in every width below 16
bits. A8b (4 bits) fails at `[18, 0]`, A8c (8 bits) at `[258, 0]`, and a third plant that reads 15 bits at `[32770, 0]`.

**3. Last values of F0.** The check was exact already (`found != required`); its test had only values that are too low. It now also has 4,101 with 611,200
and 4,100 with 611,201. B9 (`<` for `!=`) fails at `f0-fee-high`.

**4. The stream of a case of `determinism`.** The tests make the named fixture once more and require both run directories of the case to hold
its `ingress.bin` and `ingress.manifest`, byte for byte: at `fast` for `short`, `hostile-short`, `payments`, the run in three stages and the
two kill lists; at `release` for `golden` and `fees`. C4 (`fees` runs `payments`) fails, and so do three more: `golden` runs `short`, `payments`
runs `short`, the run in three stages runs `short`. Not bound: `slice`, which only the scale `long` runs.

**5. PROOF-269.** The word `builder` may not stand in a file of the three suites at all, so it does not matter what `Pipeline` is called. What they import from
the engine's crates is held against a list of names, with no renaming and no `*`. In the rest of `src/` only `run/assemble.rs` may call the builder.
Sixteen other ways are rows of `a_pipeline_built_in_another_way_is_seen_under_any_name`. E6 fails, and so does the same function in
`power/model.rs` and `sim/cases.rs`; in `src/proof/suite.rs`, outside the suites, the check of the rest of `src/` fails.
The search cannot see a function of the package outside the suites that runs a pipeline of `nc_dst` (`nc_dst::case::run_case`), nor a macro
defined there that spells the builder in pieces; the comment on the test says so. I read the calls of the three suites: neither exists today. 269 keeps `[x]`.

**6. F0 is charged three times.** Corrected in `src/proof/kills.rs`, `src/proof/parent.rs`, one test name in `src/proof/kills/tests.rs`, and above on this page.
`a_run_killed_on_both_sides_of_two_late_fees_...` keeps its name: the kills are around two of the three.

**7. `BREAKS.md`.** B-105 is the hole in the test of 412 and B-106 the alias in that of 269: both were holes in a test that an entry or a commit
had called closed. Findings 2, 3 and 4 have no entry: nothing had claimed those tests complete, and no program was wrong.

**Runs.** One hold of the lock, 15:25 to 16:11 on 30 December, at a load average between 36 and 70. The count of `PM: suspend` lines was 16 before and after
each run; the suspend of 14:14 to 15:12 fell while the batch waited, so nothing was repeated for it. No test failed that should pass, so none was run again for the load.

| Run | Head | Result | Time |
|---|---|---|---|
| Whole leg, `cargo test -p nc-gym-card -p nc-gym-card-oracle --no-fail-fast` | `e1e45c60` | 2,882 passed, 0 failed, 18 ignored | 2,108 s |
| `cargo test --release -p nc-gym-card --test settle` | `e1e45c60` | 152 passed, 0 failed | 75 s |

The one test more is `a_pipeline_built_in_another_way_...`. The times are long because of the load (918 s before). One plant of the first pass
(`E6-elsewhere` in the log) wrote to a wrong path and so planted nothing; `E6-elsewhere-2` is the same plant in the right file.

**Cost.** The scan of 412 took 7 to 8 s alone at a load above 40, because it reads the helper functions of every file once for each suite. I did not
measure it on a quiet machine. Reading them once would be a small change; I left it, as it would need the leg again.

**Not run again.** The attack suites from the command line and at `release`, and the mutants: nothing they run has changed but comments.

**Not closed.** The two stale rows of section 13.2 (see "Text", 3): the design text is not mine to change.
