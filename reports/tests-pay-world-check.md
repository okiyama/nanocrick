# Test inspection: payments lane `world-check`

Worktree `~/projects/nanocrick-pay-world-check`, working tree against `29dc0dd`.

## Counts
- Requirement lines in scope: 14 (WORLD-109, 113, 121, 123, 128, 223, 225, 281 to 286, 312). With a test that can fail: 14. Without: 0.
- New tests: 29 in `tests/world-check/payments.rs` (27 fail, 1 passes, 1 ignored). Existing tests changed: 0.
- BLOCKING: 0. NON-BLOCKING: 5. New forks: 0 (both rulings agree with the documents).

## BLOCKING
None.

## NON-BLOCKING
1. **W11 of a PAYMENT: a checker that never asks whether `account_slot` is an AUTH slot passes every test**
   (WORLD-281, `w11_is_reported_for_a_payment_whose_slots_are_not_the_ledger_and_auth_slots_of_one_account`).
   Wrong implementation: `u64(account_slot) + A == u64(domain_id)` and nothing more. That is the formula of
   `rules-design.md` §3.4 test 9, so it is a likely one. Every case of the test changes one of the two slots, or
   uses the 32-bit wrap; none shifts both by the same amount. The line says "the account `a` whose LEDGER slot is
   its `domain_id`", so a `domain_id` that is no LEDGER slot breaks W11. W17 and W18 pass over such a leg, so the
   checker would call the stream clean. This is the finding most worth fixing before the code is written.
   Smallest fix: three cases on record 25, `(domain_id, account_slot)` = `(3, 0)`, `(7, 4)`, `(25, 22)`, each
   expecting `[at(11, 25)]`.
2. **W9: an exact repetition of a PAYMENT leg is not tested** (WORLD-121). In both cases of
   `w9_is_reported_for_a_payment_that_shares_its_message` the legs differ in amount and payload. A checker that
   lets a second PAYMENT join a message when time, amount and payload agree passes. Smallest fix: insert a copy
   of record 25 at 26 without renumbering; expect `[at(9, 26), at(17, 26)]`.
3. **A coming merge may break one new test.** `skeleton-notes.md` says a fix round gives W16 one more equation. I
   could not find that change. If it is `requests_expected_approved = clearings + clearings_beyond_range` (a `FORK:`
   comment in `~/projects/nanocrick-cy-world2/gym/card-year/src/world/check.rs` names it), then the manifests of
   `w17_and_w18_are_never_broken_by_a_stream_that_only_ends_too_early` break W16 for the cuts after 6 to 16
   records, where there is a request and no clearing yet. The existing helper `manifest()` would have the same
   problem at version 1. Then the helper needs adapting, not the checker.
4. **The version 2 garbage test is weaker than it looks**
   (`arbitrary_bytes_under_a_version_2_manifest_are_judged_without_a_panic`). `garbage()` stamps its records around
   `S` (1 January), while the version 2 manifests start on 28 February, or decades later. It still tests "no
   panic", its purpose, but never asserts that W17 or W18 occurred. Optional: assert after the loop that each was
   seen at least once.
5. **Annotations.** `w11_w13_w14_w17_and_w18_pass_over_...` cites WORLD-225 alone, which names W11, W13 and W14.
   That W17 and W18 pass over such records comes from design §7.1; 283 and 284 could be cited too.

## The two rulings
- **WORLD-285, cycle day outside 1 to 28:** agrees with the line ("with `1 <= e <= 28`") and with §7.1 ("left to
  W13, and then only the place after the opening counts"). Pinned by
  `w18_leaves_a_cycle_day_outside_1_to_28_to_w13`: days 0, 29, 31, 255 give W13 alone, and a payment before the
  opening still gives W18.
- **WORLD-283, number 65,535:** agrees with the line and with W17, which bound nothing. Pinned by
  `w17_does_not_start_again_at_0_when_the_numbers_are_used_up`: 65,535 in its place is accepted, and the 0 after it
  is reported.

## What was recomputed
I wrote an independent model of W1 to W18 in Python from design §5 and §7, the lines and `rules-design.md` §2.4,
§3.1 and §3.2, rebuilt the streams of `payments.rs` in it and compared whole answers (properties and positions).
The version 1 properties follow the logic of the existing `check.rs`; the PAYMENT parts, W17 and W18 are my own.
- **132 comparisons, 0 differences**: no property is named by accident, and none is missing. They cover the clean
  stream, all 29 cuts, and every hand-built stream except the generated one, the garbage, and the two deliberately
  wrong count manifests of the 223 test (its true counts I recomputed: 3, 1, 1, 1, 5, 11, 6, 1, 0 of 29).
- By hand: 2028-02-28 is epoch day 21,242; the range has 5 days in 2 months; `ledger(a) = 4 + a`;
  `approval(0,0) = 13`; `slot_count = 1 + 3 × (2 + 2 + 4) = 25`; the closing days of a0 and a1 end at TICK 7 and
  TICK 9; the 36-day stream's first closing day, 3 January, ends at its fourth TICK.
- **Exit codes:** no new test asserts one, and no line in scope asks for one.

## Can they fail?
I put 26 wrong implementations into the model. 24 are caught; the 2 survivors are findings 1 and 2. Caught among
others: W17 or W18 by `domain_id`; W18 by the payment's stamp, by the last closing day, by the last opening, or one
TICK early; a payment number that wraps; W11 in 32 bits; W15 by address, by account only or by number bytes;
PAYMENT ranked before CLEARING; an unknown version judged as 2; the version ignored.
- **WORLD-109, all eighteen:** the answer is compared with the full list 1 to 18, so a property that is silently
  never evaluated fails it. In the model the stream breaks exactly these eighteen. Positions are not compared
  there, but other tests pin them.
- **The test that already passes** (`a_stream_of_an_unknown_rules_version_is_judged_as_one_of_version_1`) can
  fail: without the mapping of an unknown version to 1 in `Checker::new`, `RunConstants::new` refuses `R` = 0, 3
  and `u32::MAX`, and the helper's `unwrap` panics. It cannot tell "as 1" from "as 2", since its stream has no
  payment; `a_payment_is_a_record_of_no_known_kind_at_every_version_but_2` does that.

## State of the run
`cargo test -p nc-gym-card --test world-check`, run once: 54 passed, 27 failed, 1 ignored, as the lane reported. Of
the failures, 26 are the `todo!()` of `record::payment` (`wire/record.rs:209`) and 1 is that of `from_code` (`:49`).
Both belong to lane `wire`, so no failure yet comes from `check.rs` itself. The reason is acceptable at this stage,
but after `wire` is merged the lane should run the tests once more **before** writing code and see them fail in
`check.rs`. The ignored test waits for lane `world-gen` and is no line's only test.

## Version 1 (checks 9 and 10)
- The diff of existing files is the 3-line `mod` declaration in `tests/world-check.rs`. No test, digest or golden
  was touched, and `src/` is unchanged.
- The version 1 side of each line, run at `R` = 1, 0, 3 and `u32::MAX`:
  113, 121, 128, 281 (with 123) and 282: `a_payment_is_a_record_of_no_known_kind_at_every_version_but_2`;
  223: the second half of the 223 test; 283 to 286: `w17_and_w18_are_reported_at_version_2_only`;
  225: the existing `w11_w13_and_w14_pass_over_a_data_record_of_no_known_kind`; 109: the existing test of all
  sixteen; 113 also by the existing `w3_is_reported_for_a_category_no_rule_defines` (category 5).

## Independence and house rules
Every call writes its own file under `target/tmp`; no clock, network, floating point, hash map or real name.
Expected values are stated in the tests and come neither from the oracle nor from `check`.

## Where I looked hardest, and what I did not check
Hardest: the hand-built streams of W15, W17 and W18, and the version switch. Not checked: the byte layout that
`record::payment` will write (lane `wire`), the generated stream (lane `world-gen`), and the tests against a real
Rust implementation. The model is not the program.
