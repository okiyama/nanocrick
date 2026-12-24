# Inspection: failing tests of payments lane `world-gen`

Worktree `~/projects/nanocrick-pay-world-gen`, working tree against `29dc0dd`. Changed: `src/world/draw.rs`,
`generate.rs`, `gen_expected.rs`, `gen_tests.rs`, `model_tests.rs`, `tests/world-gen.rs`; new: `src/world/pay_tests.rs`.

## Counts
- Run once each, fingerprints cleared first. `--lib world::`: 146 pass, 23 fail, 1 ignored. `--test world-gen`: 19 pass,
  0 fail, 5 ignored. No compile error. All 23 failures are `todo!()`: 22 at `generate.rs:259`, 1 at `model.rs:67`.
  The author's 23 failed and 6 ignored are right. (His 69 passes count something narrower than the `world::` filter.)
- Lines in scope: 32 (065, 068, 206, 245-247, 249-272, 310, 311); 248 and 277 are tested on top.
  No line is without a citing test. Lines whose only test is ignored: **247, 255** (and 248, not in scope). 270 has no live test
  of the production encoder.
- **BLOCKING 1. NON-BLOCKING 6. New forks: none** (the ruled one is confirmed).

## Method
None of the 23 bodies has ever run past the `todo!()`, so I wrote the design's draws (§3.1, §4.1, §4.3, §4.6) again in
Python, outside the worktree, and evaluated the "this case occurs" assertions under a correct implementation. The
program gives 30,131 requests for the default world, the number of §6.1, so seed, keys and samplers are right.

## BLOCKING

**B1. `payments_are_numbered_from_zero_in_stream_order_also_when_a_late_one_is_overtaken` (WORLD-271) fails for a correct
generator.** It ends in `assert!(overtaken > 5, "{overtaken}")`. With its 60 accounts and the seed of `slice`, a generator
that follows §3.1 and §4.6 gives exactly **3**:

| Account | Overtaken: closing, paid | By: closing, paid |
|---|---|---|
| 0 | 5 Mar, 6 May | 5 Apr, 1 May |
| 6 | 5 Mar, 4 May | 5 Apr, 28 Apr |
| 45 | 5 Jan, 6 Mar | 5 Feb, 6 Mar (earlier that day) |

The numbering assertions before it are right. As it stands, the only ways to green are to bend the draws or the test.
Smallest fix: `quiet(120, 160, set)` and `for a in 0..120` (then 8 are overtaken), or keep 60 and ask `overtaken > 0`.

## NON-BLOCKING
1. **WORLD-255 has no live test.** Its only test (clean-up after 70) waits for `world-params`, because `generate_with`
   validates first. WORLD-254 itself is live at the level of `play`. Un-ignore it at the merge, before STOP 2 is accepted.
2. **WORLD-270 has no live test of `encode`.** The 310 and 311 tests encode with the test's own helper, so a wrong
   `encode` passes everything until the two ignored tests run.
3. **WORLD-247 (and 248) hold empty tables**, to be filled from the first output. That pins bytes, it does not judge them.
   Enter the values only after the byte-for-byte file test (`a_version_two_file_is_the_expected_stream...`) passes.
4. **WORLD-310 rests on one payment.** By my simulation, with a simplified credit model (no log details), the variant
   holds one overtaken pair: account 98, cycle day 7, February statement before January's. The test should pass, but any
   change of approvals or of the set can empty it. The ignored file-level test asserts only `payments > 0`, not the overtaking.
5. `the_test_helper_encodes_the_known_payment_of_the_rules` has no `@spec` and tests the helper alone. That is right
   for what it is; it must not be counted as cover for 270.
6. The comment "It panics when it is asked for a statement" and the check `statements.take() == []` in the version-1
   file test say the same thing twice; harmless.

## Version 1 keeps every byte
- **No pinned digest, golden or expected number was touched.** `fixtures/` has no diff; in `tests/world-gen.rs` the only
  edit near a digest is the doc comment of `MUTATED_REFERENCE_STREAM`. The default world's manifest, the reference stream
  (`261be291...`) and its mutated form (`d6d60229...`, WORLD-206, `mutation_kinds(1)`) are in this target and pass.
- **Not covered by my run:** the committed goldens of `golden` and `hostile` are held by `proof-matrix`, which is not a
  target of this inspection. I did not look for pins of `short` or `dense`. Run `proof-matrix` at STOP 2.
- **`generate.rs`, closure to struct `Scribe`:** cannot alter a version-1 byte. Same `encode`, same order (model, dead-letter
  check, file, count), same message and position; same answer (that of the first leg). `play` differs at R = 1 only in the
  name of what it calls. The `todo!()` moved from `write` to `play`, which only version 2 reaches.
- **`draw.rs`:** two enum values added (10, 11), none changed.
- **Adapted tests, each the smallest change:** `told` and `an_error_of_the_listener...` (typed closure parameter, needed by
  the trait); `ApprovesAll` and `Stub` panic when asked for a statement (stricter than `None`); helper constant `END` 5 to 6
  and the status table beside it (internal rank, not a byte of a record); `events` is now a wrapper of `events_with` with the same result.
- **Would a version-2 draw from an existing concern be noticed?** Yes. The expectations build the streams of concerns 10 and
  11 by number, with the test's own `stream`, so a payer class drawn from concern 3 fails 251, 252 and the whole-stream
  test. WORLD-245 compares every purchase of R = 1 with eight version-2 settings, and all eight give different payments.

## Statements are asked for exactly where the rules cut one
Rules §6.4, STMT-001, 003, 005: the TICK at `START_NS` closes no day; later ones close the days of the range, for every open
account with that cycle day. The WORLD-253 test starts on 6 January with cycle days 5 to 7:
- cycle day 5, the day before the range: the first TICK must bring no question (accounts 4, 8, 9, 10). Asserted.
- cycle day 6, the first day of the range: a question at the next midnight. Asserted.
- the TICK at the end of the range (7 February) is one of the five days. Asserted.
An account that opens after a cycle day inside the range, or on it, cannot occur here: §4.1 and rules §9 put every opening
before the first TICK. The ruling agrees with the rules, and no test is missing for those two cases.
The list is compared whole (index behind the TICK, account), so a second question, a wrong order or a question behind the CHECKPOINT fails.

## The seven behaviours, recomputed
Expectations come from `gen_expected.rs` and from draws typed in the tests, never from production code.

| Behaviour | Amount | Checked |
|---|---|---|
| full, late | balance | 100,000,000 and `i64::MAX` give 99,999,999 |
| minimum | the statement's minimum | also minima no rule gives, so it cannot be recomputed from the balance; `u32::MAX` capped |
| part | `1 + below(b)` | b = 3 gives 1, 2 and 3; b = 150,000,000 has 22 of 60 capped |
| short | minimum - 1 | minimum 1: nothing; 100,000,001: capped |
| stop | balance, first 0 to 3 statements | a statement without balance counts as one; all of 0 to 3 occur |
| over | `b + 1 + below(max)` | `i64::MAX - 1` and `i64::MAX` without overflow; both ends of max 5 occur |

- Day: late gives due + 1, 2, 3 with the bound 3; the others 0 to 21 days before. The day is drawn after the amount (one draw
  skipped for part and over). Edge, hour, millisecond and split follow in the order of §4.6.
- Edges: 5 March after 5 February in 2028 (leap) and in 2029; all four instants occur in each case.
- Split: 90,001 is 45,000 and 45,001; the capped amount 49,999,999 and 50,000,000; 1 cent is not split.
- End of range: 11 of 60 inside, bounds 5 and 30. Each half is counted.
- Whole-stream test, payments inside / beyond the range: 43/20, 17/10, 13/6, 24/6; it needs more than 10 and more than 0.
- Same-instant test: 112 pairs of accounts and 52 of halves; it needs more than 40 and more than 20.
- Boundary test: the seed search ends at 3,053 of 100,000. WORLD-246: 14 payments of the nine accounts; needs more than 10.
- WORLD-311, simplified credit model: nine statements above 250,000 cents; one small one, 823 cents (account 14, 5 January).
- `KNOWN` equals the payment of `rules-design.md` §3.6. Model test: due days 24 January and 24 February equal rules §10.2.

## Statements a model must not return (WORLD-254)
None, three wrong closing days, due days at 21, 32, 0 and `u32::MAX`, minimum 0 on 40,000 and on 1: each must give 70 with
nothing told after the TICK. 22 and 31 days, balance 0 and -1 must pass. Also for a payer who never pays. Complete.

## Place of a payment
Whole streams compare timestamp, rank, message number and payment number event by event. The closing-day key is tested by
comparing `Place` values only, as §5.1 allows.

## The four new tests that already pass
- Two version-1 tests (249, 250): pass because version 1 has no payments; fail if either behaviour is not behind R = 2.
- The comparison of `Place`: tests a derived order that is already complete; fails if variants or fields are reordered.
- The helper's known answer: see NON-BLOCKING 5.

## Not checked
`proof-matrix`, ignored tests, release scale. 310 and 311 were simulated with a simplified credit model, not run with the oracle.
