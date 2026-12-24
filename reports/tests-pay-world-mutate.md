# Inspection of the failing tests: payments lane `world-mutate`

Worktree `~/projects/nanocrick-pay-world-mutate`, working tree against `29dc0dd` (uncommitted). No file there was edited by me.

## Counts

- Lines in scope: 24 (WORLD-132, 150, 164, 165, 191, 194, 232, 248, 287 to 302). All 24 are cited by a test that exercises them.
- Lines whose only test is ignored: 1 (WORLD-248, "needs lane world-gen"). One line has half its behaviour behind an ignore: WORLD-132, that a version 2 base is *accepted* ("needs lane world-params").
- Runs: `--lib` 79 passed, 26 failed, 2 ignored. `--test world-mutate` 2 passed, 2 ignored. Same as the author reported. No compile error.
- **BLOCKING: 0. NON-BLOCKING: 6. Forks: 0.**
- Existing assertions, pins or goldens changed: 0.

## BLOCKING

None.

## NON-BLOCKING

1. **Two other lanes must be merged before this lane can see green, not one.** All 26 failures stop at `src/wire/record.rs:49` (lane `wire`). Behind it stands a second foreign stub: `RecordCounts::add`, `src/world/manifest.rs:72`, "count a PAYMENT" (lane `world-params`). `Edits::finish` calls it for every payment of the output, and so does the file count of WORLD-191. After a merge of `wire` alone, nearly every one of these 26 tests stops there. Merge both before the go. The assertions behind the stubs have never run in Rust; I ran an equivalent of most of them (see "Recomputed").

2. **WORLD-248, the digest.** `MUTATED_PAYMENTS` is `&[]`. Today the test is ignored. If run, it reaches `held.expect("a digest is held …")` and panics, so an absent digest cannot pass; that is also what the line asks ("or the repository holds none for it"). The digest will be read from the test's own `println!`, that is, from the code under test alone: it pins, and proves nothing about correctness. What stands behind it independently:
   - exact streams of all 45 kinds on hand-built bases (independent model in the tests);
   - `check` on the generated `payments`, each kind alone, seeds 1 to 4 (ignored, `world-gen`).
   Nothing judges the pinned stream itself, with all 45 kinds at once. Smallest addition, in `tests/world-mutate.rs`, also ignored for `world-gen`: the version 2 twin of `the_mutated_reference_stream_breaks_every_property_a_kind_is_aimed_at`, over `payments`, mutation seed 1. Enter the digest only when that test passes.

3. **The un-ignoring needs an owner.** Four tests are ignored for `world-params`, `world-check` and `world-gen` (two). They alone hold WORLD-132 (acceptance), 150 through files, 151 at version 2, and 248. They should be un-ignored in the merge that brings the named lane.

4. **`wide_paid` is never shown to be well formed.** `the_oracle_takes_every_record_of_the_hand_built_bases` shows only that no record is dead-lettered, which is weaker than W1 to W18. `check` is asked about `paid()` alone, in an ignored test. By construction and by my model `wide_paid(8)` and `wide_paid(1)` have ordered timestamps and payments behind the first closing day, so nothing is wrong today. Smallest addition: `check` on both in the ignored test that waits for `world-check`.

5. **WORLD-191 and 194 at version 2 are tested in memory only.** No test, ignored or not, writes and rereads an *edited* version 2 manifest through `manifest_for_edited`. The writer belongs to `world-params`, so the risk is small.

6. **Annotation.** `the_other_kinds_of_version_1_choose_and_edit_at_version_2_as_before` has no `@spec`, though it exercises the lines of 17 kinds.

## Forks

None. One candidate was checked and dismissed: WORLD-301 says the flood stands "directly after" the payment, while kind 21 can move a clearing into the same gap (kind 45 on record 23, kind 21 on clearing 33, both in gap 24). WORLD-142 decides this (table order within a gap), and the test model follows it.

## The questions of the dispatch

**The accepted choice (exit 65 for a payment without a valid account or without an opening).** No line and no design sentence contradicts it. §8 takes "a well-formed stream"; W11 and W18 exclude both cases; exit 65 is what `mutate_records` documents for a base without that structure. The mutated output of kind 43 lacks an opening but has kind `mutated`, so it is never a base. Its test rightly carries no `@spec`. Limit to keep: the implementation must not go further and refuse payment *numbers* out of sequence, because `paid_with_high_numbers` has such numbers and the tests of kinds 35, 36 and 45 need it accepted.

**The twelve new kinds.** Each test edit was compared with its line and its row in §8.3: record, field, offset, value, draw order, target set, touched messages. All agree.
- 34: copy after the next TICK, before a CHECKPOINT there.
- 35: the account's next payment by position. Records 16 and 17 share a timestamp and form a pair, so an implementation that demands a later timestamp fails.
- 36 and 45: bounds 65,518 and 65,491 are hit from both sides (65,518 / 65,519 and 65,491 / 65,492).
- 37: 65,535. 38: the five offers. 39: `ledger(b) = 4 + b` at `A = 3`, payload kept. 40: the four offers.
- 41: moved to before the CHECKPOINT; up to nine applications.
- 42 and 43: touch the opening as well; 44: gap directly after the first CHECKPOINT.
- 45: 43 copies; one target already has the amount 99,999,999.
- CRC: resealed in all twelve. Left stale only in kinds 8 to 10 and zeroed in 11, as WORLD-143 says.
- "Breaks": both arrays in the tests equal the column of §8.3 for all 45 kinds. They run only in ignored tests at version 2.

**Version 1 keeps every draw.**
- The pinned digest of the mutated version 1 reference stream is in `tests/world-gen.rs:499` (`d6d60229…4add`), not in `tests/world-mutate.rs`. That file has no diff, and its test is not ignored. I did not run it: it is not one of the lane's targets.
- Changes to shared helpers, each judged:
  - `Builder::new` calls `Builder::at(Rules::V1, …)`: same stream.
  - `wide` calls `wide_from` with `pays = false`: same stream.
  - `finish` and `Expected::counts` give code 4 its own arm, and the rest goes to `payment`. They classify by *base* category, which is 1 to 4 at version 1, so nothing more is accepted.
  - `edit` 13 offers 5 unless the manifest's version is 2. `edit` 14 gains an arm for code 5, unreachable at version 1.
  - `edit` `_` was `unreachable!()` and now goes to `payments::edit`, for kinds 34 to 45 only.
- No version 1 test builds another stream or accepts more than before. All version 1 tests of the module pass.

**The five tests that already pass.** All legitimate.
- 287: the skeleton already returns the lists; the test states the twelve names itself.
- 288: a version 1 base has no payment targets, so the refusal already happens. It fails if kinds 34 to 45 ever find a target at version 1.
- 132 (versions 0, 3, max): the refusal exists since version 1; 2 is no longer in the refused set.
- 194: both counts are copied with the rest of the manifest; the test expects 9 and 2 as literals.
- The oracle test: confirms hand-built bases only.

**Use of the oracle (check 11).** Clean. It is used in two places: to confirm that hand-built bases hold no dead letter, and for WORLD-232, whose own text names the oracle model as the judge. The expected set there is the literal `1..=11`. No mutated byte is taken from the oracle or from the function under test.

**WORLD-150 and 132 through files.** `mutate_accepts_a_base_of_rules_version_2_and_writes_its_stream_and_manifest` compares the bytes with the test's model, the returned manifest with a stated one, and the file reread. The hand-written payment settings lie within the accepted values of §2.4, so the reader should take them.

**Too few targets.** Exit 64 is asserted for payment kinds: 43 four times, 33 three times then 43, 33 then 42 three times, 37 nine times then 45, kind 39 with one account, and the refused part of the 3,000 random requests. That the message names kind and application is asserted at neither version, and no line asks for it.

## Both sides of the switch (check 10)

| Line | Version 2 | Version 1 |
|---|---|---|
| 164, 165 | `at_version_2_an_unknown_kind…`, `a_payment_addressed_to_a_wrong_slot_kind…` | `unknown_kind_sets…`, `wrong_slot_kind…` (existing) |
| 191 | new test, code 5 a payment, 6 other | existing test, code 5 other |
| 150, 194 | counts 9 and 2 | existing whole-manifest comparisons |
| 232 | all 45 kinds | all 33 kinds (existing) |
| 287, 288 | list of 45 | list of 33, refusal with 64 |
| 289 | target lists with payments | existing target lists; no payment can stand in a version 1 base |
| 290 to 302 | per-kind tests | 288 |

## Recomputed and found right

I wrote a separate Python model from §8.2, §8.3 and rules §3 (own SplitMix64, own CRC, targets derived by rule, not from the test's lists):
- the record layout, against the known-answer payment of rules §3.6 (CRC `0x97B2CDEF`);
- `paid()`: 42 records, `slot_count` 112, `approval(0,0)` 10, every position in the comment table;
- the target lists of all 45 kinds on `paid()`, and of 35, 36 and 45 on `paid_with_high_numbers()`: equal to the hand-written ones (compared by eye against the printed output);
- each `one_application_on` over its 303 seeds reaches every target, and every edit has an effect;
- the 3,000 random requests: 2,283 met, 717 refused (the test asks for more than 300 of each), largest shared gap 44 records;
- the 3,000 seeds of the wrong-slot test: slots 3 and 7 reached, 4 to 6 never, greatest 111;
- the combinations in `payment_kinds_touch…`, for all 100 seeds;
- all 45 kinds on `wide_paid(8)`: feasible for seeds 0 to 99, exactly 4 bad CRCs, first TICK and last two records intact; dead-letter reasons exactly 1 to 11 for seeds 0 to 19, by my own reading of rules §3.3 and §3.4;
- the edited counts: 23 = 3 + 3 + 3 + 1 + 4 + 5 + 3 + 0 + 1; the flood manifest: 85 records, 52 payments.

So a correct implementation can meet these tests.

## House rules and independence

No float, clock, hash map, brand name or performance number. Scratch directories lie under `target/` and no two tests share a name. No order dependence found.

## Not checked

- The Rust assertions behind the two foreign stubs, and the four ignored tests, have not run.
- My model's bytes were not compared with the Rust test model's output, only the rules both follow and the properties above.
- `tests/world-gen.rs` was not run (diff only).
- Whether every "Breaks" entry holds on the generated `payments`: reasoned through for the twelve payment kinds, not run.
- Possible stale binaries: I did not delete cargo's fingerprints; the results equal the author's.
