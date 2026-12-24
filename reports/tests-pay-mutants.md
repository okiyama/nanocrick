# Test inspection: payment mutants (lane `proof-suites`, mutants part)

Worktree `~/projects/nanocrick-cy-proof-evidence`, commit `7c373f8`, diff against `adcf4b2`.
Lines: PROOF-378 (reworded), 640, 641.

**Counts:** 3 lines, all with a test. BLOCKING 0. NON-BLOCKING 6. Forks 1.
Run by me once: `cargo test -p nc-gym-card --test proof-evidence`: 91 passed, 3 failed, 4 ignored, as reported.
The 3 fail for the right reason: `rules-5.6 is not required` (378), 24 ids `missing` (640), `the entry` (641).

## BLOCKING

None.

## NON-BLOCKING

1. **640: the test does not pin the defect.**
   `the_list_holds_each_payment_mutant_of_the_design_with_the_case_named_there_as_its_test` accepts an entry when the
   id, file and killer are right and `find` OR `replace` contains one word. Nothing is required of the replacement;
   `parse` only refuses one equal to its fragment. An added comment passes. Two consequences:
   - A harmless replacement is caught, but only by the real run (`survived`, exit 1), not by the fast tier.
   - A *different* defect killed by the same case is caught by nothing. The groups that share killer and file:
     P0 (`NEVER-MARKED`, `MARK-NOT-MOVED`, `DUE-DAY-LATE`); P1 (`DUE-BEFORE-CREDIT`, `EQUAL-IS-MISSED`,
     `MINIMUM-CENT-HIGH`); P9 (`BALANCE-KEPT`, `CREDIT-BALANCE-CUT`, `NEGATIVE-MINIMUM`); P6
     (`CREDIT-AFTER-CLOSE`, `CYCLE-KEPT`; the first is also held by its `silent` test).
     `no_two_entries_of_the_list_make_the_same_change` compares text, so two spellings of one defect pass.
   - Weakest words: `balance` (on 14 lines of `settlement.rs`), and `set_posted_balance`, shared by two P9 mutants.
   Smallest fix: require the word in `find`, and add a second column with a text `replace` must or must not contain.
   Otherwise somebody has to read the 24 replacements against the table at STOP 2.
2. **640: the ruled reading (a) is not pinned.** `M-PAY-MARK-NOT-MOVED` needs only the word `PAST_DUE`. A mutant that
   only drops the copy to the statement, or only the clearing, passes this test and is killed by P0 as well.
   Fix: for this entry require `find` to contain both `set_flags` and `set_past_due(0)`.
3. **378: a mutant can be filed under a section it does not touch.** The entry's own word `covers` decides the section;
   `place` checks only the file. `rules-6.1` to `rules-6.5` all map to `settlement.rs`, and `rules-5.6` shares
   `network.rs` with `card.network`. So the route mutant could be filed under `rules-5.6`, or a due-day mutant of
   §6.4 under `rules-6.5`. The 640 test does not look at `covers` either. Fix: a `covers` column in
   `PAYMENT_MUTANTS`. (The weakness for 6.1 to 6.4 is older than this lane.)
4. **641: all 23 invariants are required at one barrier only.** At epoch 33 each of V1 to V23 must be evaluated; at the
   other barriers only "no violation" is required, and the union over all. The mutant's table also differs from the
   right one after epoch 33 (the due test of 25 February reads `cycle_payments` 2,500 instead of 0). The barriers of
   this stream are all clean and have a predecessor from epoch 2 on, so the check could be made for every epoch >= 33.
5. **The ignored test has to be switched on by hand.** `every_payment_case_the_list_names_is_a_test_that_runs` waits for
   lane `proof-compare`. Until then a missing killer is noticed only by the real run (`broken: its test did not run`).
   The merge step should name it.
6. **`M-RUN-STREAM-DIFFERS` no longer reaches the comparison of rules versions.** The new branch
   `params.rules.version() != manifest.rules_version()` stands before the mutated one and has no mutant. It only
   chooses the word in the message: without it the next branch still refuses. No action needed for 378.

## Fork

- **641, "on the payment case P6":** (i) any stream that is P6 by the design's text, which the test builds itself; or
  (ii) the very stream the killer runs, that of `proof::compare::payments`. The test takes (i). The two are built by
  separate code and nothing compares them; `the_payment_case_p6_of_the_silent_test_has_the_values_the_design_states`
  ties the test's stream to the design's values.

## The questions of the dispatch

**640, source of the expected list.** `PAYMENT_MUTANTS` is typed into the test, not derived from `mutants.txt`. I matched
it row by row with the table of §11.2: 24 rows, 24 entries, same order, every killer as the table names it (the
rejected case `domain_id` 5 is `P1-statement-slot`). An extra `M-PAY-` entry fails the count.

**Repaired fragments.** Both are still the defect their id names.
- `M-SETTLE-MEMORY`: `find` and `replace` differ from before only in the `@spec` line (TICK-018, 019 added). The planted
  code is unchanged and sits in `on_tick`, which both rules versions run.
- `M-RUN-STREAM-DIFFERS`: `if params != …` became `} else if params != …`, replaced by `false`. With equal versions and
  other parameters `check_choice` then reaches the `match` and returns `Ok`. The named test has two such rows
  (`prompt_max_s` 601; `small_params(9)`), both expecting a refusal, so it must fail. This holds at either version.
- I did not run either mutant.

**The skip in `every_fragment_…`.** It applies only when the test named equals one of the 24 payment killers in
package, target and name. No version-1 entry names one, so all 28 keep the check. The fragment check (occurs once)
and the package check come before the skip and still apply to payment entries. Nothing falls between the two tests:
a misspelt killer fails the 640 test, and a killer that is not there fails the ignored one once it is switched on.
I read the cases in `~/projects/nanocrick-pay-proof-compare` (`tests/proof-compare.rs`, not committed yet): each killer
name exists there, at the top level of the target, in the form `<test>: "<case>";` that `edge_cases` parses.

**641, the five ways to mean nothing.**

| Way | Noticed? | By |
|---|---|---|
| Checker not run on P6 | yes | the entry must name the exact `silent` test, which requires 61 images and 1 payment; a `silent` test that does not run gives exit 1 |
| An invariant skipped, V22 too | yes at epoch 33 | `V{n} was not evaluated at the cut`; other epochs: item 4 |
| A violation reported | yes | `report.violations == []` at every epoch |
| Mutant not applied, or a no-op | only by the real run | a missing fragment is `broken`; a no-op leaves P6 green, so `survived`; both exit 1 |
| P6's stated values do not fail | only by the real run | `survived` or `killed elsewhere`, exit 1 |

The last two cannot be noticed by the `silent` test, which has to pass with and without the mutant. The runner's part
was already implemented, so its tests pass today; that is no finding.

**First law.** The list has 28 entries before and after. Only the two fragments above changed; no killer, id or `covers`
word did. No existing test was ignored, deleted or re-pinned. Changed in existing tests: two words in `place`, the
skip, one `@spec` tag. All are needed.

## Recomputed and found right

- P6 stream: `A = 2`, `C = 2`, so ledger of account 0 is slot 3, statement 1 is slot 6, approvals 9 and 10. Hour 768 is
  2 February 00:00, its CHECKPOINT is epoch 33, 61 CHECKPOINTs in all. The payment is stamped 1 February 23:30, in the
  cut window. Requests, clearing and times are those of rules design §10.1 and §10.2.
- P6 values: `payments` 2,500, `new_balance` 27,500, `PAST_DUE`, `cycle_payments` 0; egress 128 bytes (one record).
- P6 with the late credit, by hand: statement 1 has `payments` 0 and `new_balance` 30,000, the ledger has
  `cycle_payments` 2,500 and `posted_balance` 27,500. V2, V3, V4, V19, V20 and V22 hold; P6's stated values do not.
  The assertion `payments + cycle_payments = 2,500` holds on both sides, as the test's comment says.
- Each of the 24 mutants, in its natural form against today's `edge.rs`, `network.rs` and `settlement.rs`, contradicts a
  stated value of its case, and that form contains the word the test asks for. P14: 4,299,999,957 > 2^32.

## Looked hardest at, and not checked

Hardest: what the 640 test lets through, and the five ways of 641. Not checked: `attack mutants` was not run (as told),
so the author's trial of the late credit in a scratch copy is confirmed by hand reasoning only.
