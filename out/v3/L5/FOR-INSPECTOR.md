# The attack suites at rules version 3: for the inspector

Branch `cc/v3-attacks`, worktree `/home/julian/Projects/nanocrick-v3-attacks`, start `80e9dedc`, head `@HEAD@`.
All paths below are inside `gym/card-year/` unless they begin with `docs/`.

## Commits

@COMMITS@

Nothing under `crates/` or `conformance/` changed, and no fixture. `git diff cc/card-year -- gym/card-year/fixtures/golden
gym/card-year/fixtures/hostile` is empty. No text of a requirement or a design changed; only markers did.

## What was built

**Kills around the two late fees (`src/proof/kills.rs`).** F0 is the worked example in which one account misses two
minimum payments: the TICK of 25 January 2028 charges 3,000 cents, and that of 25 February charges 4,100, because the first
fee is on a statement within the look back. At every scale `attack kills` now runs F0 twice. `F0-survivor-0` has the two
plans that every stream has. `F0-aimed` kills four lives: right after the commit of epoch 24 (before the first charge),
at the return of the TICK that makes the first charge (epoch 25, charge in memory only), right after the commit of
epoch 25 (charge on disk), and at the return of the TICK of the second charge (epoch 56). The survivors are 24, 24, 25
and 55. The third kill is the one that matters for a program with a memory of its own: the life that makes the second
charge never saw the first.

When the killed run has finished, the suite first reads LEDGER slot 3 of its newest image and requires `cycle_late_fee`
4,100 and `posted_balance` 611,200. Then it compares the whole run with the oracle, sinks and last barrier, and only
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
| 1086 | `kills/tests.rs`: `at_every_scale_four_kills_are_aimed_at_both_sides_of_the_two_charges_of_f0`; `tests/proof-kill.rs`: `a_run_killed_on_both_sides_of_two_late_fees_charges_each_once_and_equals_the_oracle` |
| 1087, 1088, 1089 | `kills/tests.rs`: `a_killed_run_of_f0_with_another_last_fee_or_another_balance_or_another_egress_fails` (fee 3,000 with 611,200; fee 4,100 with 610,100; one bit of egress), and the run above |
| 1090, 1092 | `tests/proof-matrix.rs`: `each_scale_of_the_matrix_...`, `each_scale_of_determinism_...`; `tests/proof-matrix/fees.rs`: `a_cell_a_process_and_the_two_runs_over_fees_pass_at_the_scale_release` runs one cell, one process case and the double run |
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
the scan stayed green because a test of a single case remained. The scan now passes over a test that names a case.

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
gap in the test of 412 above, and both are caught since the test was repaired. None is missed now.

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

@RUNS@

## Cost at `fast`

@COST@

## Breaks

No new break: no attack found a defect in the program. B-101 (a gap in a test, not in the program) is now fixed and says so.

## Text

Nothing here was edited. Each needs a decision by whoever owns the text.

1. `docs/intent/gym/card-year/proof/proof-design.md`, section 15, limits the tier `fast` to 5 minutes. @LIMIT@
2. The same file, section 11.4 and the row on allocation in section 13: "seven streams", "28 cases", versions 1 and 2. There
   are now twelve streams and 48 cases, five of them of version 3.
3. Section 13.2, row "`Settlement` allocates no heap memory while it charges a late fee": "Not attacked". It is attacked now.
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

@NOTVERIFIED@
