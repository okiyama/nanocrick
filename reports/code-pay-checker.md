Lines in scope 37: 35 as written, 2 differ on one reading (INV-035, PROOF-188: both FORK), 0 not found. BLOCKING 0, NON-BLOCKING 4, FORK 2. Shown 5 (F1, F2, N1, N2, N3), suspected 1 (N4).

# pay-checker at adcf4b2

Copy: `~/projects/card-year-run/scratch/code-pay-checker`. My tests: `gym/card-year/tests/inspect-pay-checker.rs`
(8 tests, all pass). Command, from the copy:
`cargo test -p nc-gym-card --test inspect-pay-checker -- --nocapture` (debug build; no release build made).

## FORK

**F1. RULES-INV-035 against RULES-INV-005: a payment byte in a statement that is not cut, at version 1.**
`src/proof/check.rs:328-335`.
- INV-035: a non-zero byte in 41 or 44 to 55 "of a STATEMENT slot is reported as a violation of V13 alone". Proof design
  §8 says so too: an image judged alone "reports a damaged payment field once, as V13".
- INV-005: all 64 bytes of a statement with `c >= cycles_closed` are zero, so V5 is violated as well.
- The code takes INV-005. Shown (`at_version_1_a_payment_byte_of_an_uncut_statement`), R = 1, byte 44 := 1:
  `V5: epoch 1, slot 3, field reserved: ... at byte 44` and `V13: epoch 1, slot 3, field reserved: ... at byte 44`.
  The existing test `at_version_1_a_byte_of_a_payment_field_...` expects V5 there. PROOF-643 speaks of a cut statement only.
- With an earlier image V18 reports a changed byte of a cut statement too; design §8 says that, INV-035 does not.
- Smallest fix: "of a cut STATEMENT slot, judged without an earlier image" in INV-035 and §8. No code change on that reading.

**F2. PROOF-188 (and 558): whose output has to name a skipped invariant?**
- Reading 1: the checker's report and the commands `check` and `run --check-invariants`. All of them name every skip.
- Reading 2: every output that gives a verdict from the checker, so the suites too. Two callers drop `CheckReport.skipped`:
  - `src/proof/sim/judge.rs:101` (`judge_finish`): the assertion `invariants` holds when `violations` is empty and
    `evaluated` is not. Shown (`the_sim_judge_passes_a_case_whose_report_skipped_invariants_and_does_not_say_so`): a report
    that skipped V14 to V16, V18, V21, V22 and V23 gives `passed true, notes []`.
  - `src/proof/check.rs:865` (`judge_images`, suite `invariants`): only evaluated invariants are counted. A whole suite is
    held by its floors (V22 at every barrier); with `--case` there are none. Shown: `attack invariants --case hostile
    --scale fast` prints V14 in 29 cases beside V1 in 30, and has no line for `recon_breaks`, `ticks_ignored`,
    `approval_flags`.
- The code takes reading 1. **V22 cannot be skipped silently today**: every caller but `check IMAGE --manifest` passes
  `Some(payments)`, and that one prints `skipped    V22: no ingress`. This is why it is not BLOCKING. In the sim judge
  nothing would notice if a caller passed `None` later.
- Smallest fix under reading 2: in `judge_finish`, a note with the skipped names, and a failure when V22 is among them.

## NON-BLOCKING

**N1. V20 can print a false reason** (`check.rs:362-367`; PROOF-187). Where `last_settle_ns` ends the due day and a damaged
`days_closed` says the day is not over, `must` holds and `may` does not. V20 is rightly reported, with the text "expected no
value, as the minimum is 0 and the credits are below it". Shown (`the_text_of_v20_when_...`) with minimum_due 1,000,024 and
credits 0. V12 is reported beside it. Fix: a text that covers both causes.

**N2. No sweep stream has payments.** `sim/cases.rs:17-40` lists `short`, `hostile-short`, `golden`, `hostile` and
`dense-hostile`; the suite's kill run is over `hostile-short`. The two of these I ran beside `golden` (`hostile-short`,
`hostile`) and `dense-hostile` print no V19 to V23, so they are version 1. The wave's edit of the simulation's judge
(`payments: Some(..)`) is therefore not exercised at version 2 by those sweeps. The lines (PROOF-200, 276 to 281) ask for no
more; say so in design §13.2 or add a version-2 stream.

**N3. The guard for PROOF-660 is a word scan of `check.rs` and `check_cmd.rs`** (`check/tests.rs:1002`). It does not see a
rule moved into a shared helper, nor the files they call. Shared today, by reading: slot and payload views, `dom`,
`reserved`, `log_entry`, and the constants `MINIMUM_PAYMENT_FLOOR`, `MINIMUM_PAYMENT_DIVISOR`, `MAX_AMOUNT`,
`MAX_PAYMENT_NUMBER`. My evaluator uses literals from the rules text and agrees with all four. The host checks are the
engine's `validate`, as design §8 declares; a payment wrongly refused there is invisible to V22. I compared that function
with §3.3 as well (below) and found no difference.

**N4 (suspected). `run --check-invariants` does not test that an earlier image is of this run.** `latest_before`
(`probe.rs`) reads `images/` without `check_belongs`; `transitions` then indexes it by this manifest's slot ids, so an image
with fewer slots would panic. It needs a foreign file in `images/` and a savepoint pair without an earlier valid image. I did
not build that state. `check` does refuse foreign images. Fix: `check_belongs` in `latest_before`.

## What I did, by the dispatch's steps

1. **Formulas.** I wrote V2, V3, V4, V13 and V19 to V23 from `rules-specs.md` over raw byte offsets (`mine` in my test) and
   read the code against them. Same relations, slots, widths and signs: every statement below min(`cycles_closed`, `C`),
   every account, paid or not; 48 bits for `payments_window`; sums in `i128`. No half relation, no `<` for `<=` found.
2. **Planted violations.** 12,000 random sound tables (1 to 4 accounts, 1 to 5 statements, one in five at R = 1), each
   damaged 12 times in 1 to 3 places with edge values. The set (invariant, slot) of the checker equalled mine every time.
   Tables on which one of the nine was the only one of the nine violated, R = 2: V2 5,551; V3 4,302; V4 1,806; V13 2,037;
   V19 573; V20 3,413; V22 2,362; V23 875. V21 cannot be alone under such damage; a separate test lets a payment wait at a
   barrier called clean and gets V21 alone. At the bound 65,535 x 99,999,999, errors of 1, 2^32 and 2^40 are reported.
   Through the command: four fields changed in a resealed image of `payments`; `check` exits 1 and names V22, V21 with V22,
   V20 and V13.
   *Does my test notice a wrong checker?* I made 11 one-line mutants of `check.rs`; the two random tests caught 10. The
   one missed, a 32-bit sum of taken payments, needs a larger sum than they draw. I then wrote the test at the bound for it
   and did not run the mutant again.
3. **False alarms.** None on the sound tables, over all invariants and not only the nine. Among them, more than 1,000 each:
   credit balances, statements with balance 0, `payment_next` 65,535, accounts without a payment, past-due marks. Tables
   whose last step ended a due day are included.
4. **Accepted PAYMENT.** §3.3 and §3.4 written out separately, own CRC included: 10,000 random streams (58,398 accepted,
   23,140 refused, 30,124 accepted but not taken, 6,616 ended by an accepted END_OF_STREAM). `stream_notes` gave the same
   notes each time. A refused payment does not use up its number; a rejected END_OF_STREAM ends nothing.
5. **Skips said.** `run --check-invariants` over `golden`, `payments`, `hostile-payments`, `hostile-short`, `hostile` and
   `dense-hostile`: `skipped` follows `checked` and is right. `check DIR` and `check IMAGE` name each skip. Suites: F2.
6. **Version 1.** `check` over `golden` prints `fixtures/golden/check.txt` byte for byte. V19 to V23 are not named; V2 to V4
   ignore the payment bytes; V13 covers 28 to 63 and 41 to 63. The golden text would not show F1.
7. **Panics.** None found. A truncated savepoint file is named, the older image judged, exit 1. Slot counts are compared
   with the manifest in `check`. Data-dependent sums are `i128`, `u128` or `u64` with room.

Existing tests run: `--lib proof::check` 91 passed; `--test proof-check` 24 passed, 1 ignored.

## Where I looked hardest, and what I did not check

Hardest: V20 (tested, exact, both slots), V22 with the acceptance of payments, and the callers' handling of skips.
Not checked: release arithmetic by running it; PROOF-596 and the release and long scales (case list read only); kill runs
with `--check-invariants` (merging code read only); V1, V5 to V12 and V14 to V18 beyond silence on sound tables; the
comparison's side of PROOF-657 and 659 beyond its passing test. I did not open `src/ops`, `src/settle` or `oracle/src`.
The checker's own tests call the oracle to make tables; the checker does not.
