# Inspection of the failing tests: lane `world-check`

File: `~/projects/nanocrick-cy-world-check/gym/card-year/tests/world-check.rs` (line numbers below refer to it).
Ids are short: `WORLD-118` is `NC-GYM-CARD-WORLD-118`.

## Counts
- 27 requirement lines in scope (106 to 129, 223 to 225): 27 cited by a test. 25 of them have only ignored tests; 107 and 108 also have tests that run now.
- 49 tests. Run now: 4 fail on `todo!()` in `check.rs:21`, 1 passes, 44 ignored (43 for `wire`, 1 for `world-gen`). No compile error; 6 compiler warnings.
- BLOCKING 2. NON-BLOCKING 9. Forks 2 (small).

## How the fixtures were checked
The 43 ignored fixtures have never run in the worktree. I wrote, in a scratch directory outside every worktree, my own record
builders from `rules-design.md` §3 and my own `check` from the requirement lines, §7.1 and the five rulings, and ran a copy
of the test file against them with `--include-ignored`.
- One thread: 47 of 49 pass. The two failures are B2 below and the generated-stream test, which needs the generator.
- So the clean stream is clean, and every other hand-written expectation (properties and positions) agrees with an independent
  reading. I also derived the positions of the W4 to W16 tests by hand before that run; they agree.
- Limit: my builders and checker are mine. The merged `wire` code has not been exercised by this.

## BLOCKING

**B1. Tests that run at the same time overwrite each other's stream file.** (Check 6; 29 tests share a name; WORLD-113 to 128)
`check_bytes` (216) writes to `scratch(name)`, and the name is shared by several tests: `"w3"` by 5 tests, `"w10"` by 4, `"w5"` and
`"w9"` by 3, `"w6"`, `"w7"`, `"w8"`, `"w11"`, `"w13"`, `"w14"`, `"w15"` by 2 each. `cargo test` runs them in parallel; one test truncates the file
another is about to read. Against my checker, with the default threads: 20 of 20 runs had failures from this, in 28 different (B2 not counted)
tests, typically `[(1, None), (5, Some(0)), (7, Some(0)), (8, Some(0)), (16, None)]`, the answer for an empty file. With one
thread there were none. It is invisible today because these tests are ignored; it appears when `wire` is merged, and would
look like a defect of the checker.
Smallest fix: a path of its own for every call, in `check_bytes`:
`static CALL: AtomicU64 = AtomicU64::new(0);` and `scratch(&format!("{name}-{}", CALL.fetch_add(1, Relaxed)))`.
With this change 20 of 20 parallel runs were free of it. (Removing the file after the check keeps `target/` small: the garbage
test alone makes 600.)

**B2. `w15_passes_over_a_data_record_of_no_known_kind` (1000) contradicts ruling 5.** WORLD-128: "passing over data records with a
`category_code` outside 1 to 4". The stream has the clearing of a1 n0 (slot 14) at 20, the unknown record at 21, and the
clearing of a0 n1 (slot 11) at 22, all at one timestamp. With 21 skipped as if absent, 22 is compared with 20 and is out of order.
Smallest fix: line 1007 expects `vec![at(3, 21), at(9, 21), at(15, 22)]`, and the comment at 1001 says that the clearings are
compared across the record between them. **This is the only test that must change for ruling 5**: every other
test with an unknown record (`w3_is_reported_for_a_category…`, `records_are_counted…`, `w12…`, `w11_w13_and_w14_pass_over…`)
gives the same answer under both readings. After the fix, a checker that forgets the previous record at an unknown one fails it.

## NON-BLOCKING

Items N1 to N6 are wrong checkers that I ran and that the whole file (with B1 and B2 fixed) still passes.
- **N1. WORLD-127, second clearing.** "is also the one an earlier `CLEARING` leg names" is only tested with one intact earlier
  clearing. Two wrong checkers pass: one that marks the *slot* as cleared instead of the request (request, clearing, repeated
  request with that slot, clearing: the second clearing names another request), and one that counts only *intact* earlier
  clearings (first clearing with a wrong amount, second correct: the second must break W14 too, but position hides it when both
  are in one file, since the first already breaks W14). Only the first is observable; add that stream.
- **N2. WORLD-122, a request whose first leg is an `AUTH_RECORD`.** A checker that does not judge `approval_slot` for such a request
  passes. Add: `AUTH_DECIDE` removed, and the remaining `AUTH_RECORD` with a skipped request number.
- **N3. WORLD-121, `ACCOUNT_OPEN` twice in one message.** A checker that accepts it passes. Add: two openings with one `sequence_id`
  (expect W9 at the second; W10 too, if the numbers after it are not adjusted).
- **N4. WORLD-121, an `AUTH_DECIDE` followed directly by another message.** Missing `AUTH_RECORD`s are only tested before a control
  record or the end of the file. Add: remove position 16, expect W9 at 16.
- **N5. WORLD-123, 124, 126 on the `AUTH_RECORD` leg.** A checker that skips this leg for the payload part of W11, for W12 or for W13
  passes. Add: only position 18 with amount 0, merchant 3 and issuer 2 (W9 at 18 comes with each).
- **N6. WORLD-128, rank of END_OF_STREAM.** Ranked beside CHECKPOINT it still passes. Add: END_OF_STREAM directly before a clearing
  with its timestamp.
- **N7. WORLD-107.** The test passes before the implementation. That is right for a ban, but it reads `check.rs` only: code moved to a
  new file of the lane is not covered. It also bans the word "generate" in comments, which is stricter than the line; harmless.
- **N8. WORLD-108.** Of the manifests, the non-ignored tests use `Derivation::None` only; the other kinds wait for `wire`.
- **N9. Style.** `drop(r.remove(i))` on a `Copy` type gives six compiler warnings (660, 684, 709, 717, 765, 766); `let _ =` avoids them.

## The rulings against the tests
| Ruling | Tests | Verdict |
|---|---|---|
| 1, W6 numbers only | `a_stream_cut_after_any_record…`: a cut stream breaks W6 only after a midnight TICK | agrees |
| 2, W10 at or beyond `N` | `w10_is_reported_for_a_request_beyond…`; a checker that uses the formula alone fails it | agrees |
| 3, W11 LEDGER slot | `w11_is_reported_for_slots_of_two_accounts…`, slot 5 = `ledger(1)` | agrees |
| 4, W15 equal keys | second CHECKPOINT (697), second END_OF_STREAM (710), CLEARING twice (770) | agrees |
| 5, W15 skip | `w15_passes_over…` | B2 |

The documents still say otherwise, which the coordinator may want to align: `world-design.md` §7 W6 "run `1 … D + 1`" (ruling 1), and
§7.1 W15 "compared with the one directly before it" together with the words of WORLD-128 "the record directly before it" (ruling 5).

## Forks
- **F1. WORLD-120, a file that ends after all openings and before any TICK.** The cut test (n = 3) and the empty-file test (n = 0)
  together assume: too few openings break W8, all openings without a TICK break only W5. Other reading: "the records before
  the first TICK" do not exist without a TICK, so W8 is not judged at all (or is broken in both cases).
- **F2. WORLD-128, an `ACCOUNT_OPEN` whose `domain_id` is no AUTH slot.** "by account" has no account there. The test at 852 (slots 4, 18, 22)
  expects no W15. Comparing by `domain_id` gives that, and so does not judging the pair; they differ for slot 0, which no test uses.

## Recomputed and found right
- Id plan for A 3, C 1, N 4: AUTH 1 to 3, LEDGER 4 to 6, STATEMENT 7 to 9, `approval(a, n) = 10 + 4a + n`, `slot_count` 22; issuers 1, 2, 1.
- 21,184 is 2028-01-01; 47,481 is 2099-12-31, and 3,660 days end there. Boundaries at S + k × 12 h for k 0 to 4: 5 TICKs, 3 CHECKPOINTs.
- Limits: 800,000 is the last one of the band 160,000 to 805,000 at step 10,000; 805,000 and 155,000 are not given.
- Limits test: the three parameter sets are ones the reader accepts (`slot_count` 4,294,967,293 and 4,294,901,761; third set small).
- The wrapping cases: `total + 2^57` records of 128 bytes, and `u64::MAX + 6 = 5` in W16.
- `a_stream_that_breaks_all_sixteen…` does break all sixteen.
- Exit codes 66 and 74 (WORLD-211, 210); status, layout, flag and offset values against `rules-design.md` §3.1 and §3.2.
- No floating point, clock, hash collection, brand name or performance number. Every cited id exists.

## Looked hardest at, and not checked
- Hardest: positions where one edit breaks several properties, the effect of `renumber`, and tests sharing files.
- Not checked: `a_generated_stream_breaks_no_property…` was read, not run (needs `world-gen`, `world-params` and `wire`). The real `wire`
  builders were not run. Time and memory of a checker under the largest accepted parameters are not asserted by any test.
