# Inspection of the failing tests: lane `oracle-settle`

Inspected: `gym/card-year/oracle/src/settle/tests.rs` (45 unit tests), `gym/card-year/oracle/tests/settle.rs`
(4 stream tests), stub `src/settle.rs`, in `~/projects/nanocrick-cy-oracle-settle`, uncommitted.
Read against `rules-design.md` and `rules-specs.md` and the coordinator's two rulings.

## Counts

| | |
|---|---|
| BLOCKING | **0** |
| NON-BLOCKING | 6 |
| Forks that a stream can reach | 0 (2 unreachable ones noted) |
| SETTLE lines in scope / cited / cited only by an ignored test | 58 / 58 / 2 |
| STMT lines in scope / cited / cited only by an ignored test | 33 / 33 / 0 |
| Unit tests now | 44 fail on the stub's `todo!()`, 1 passes (a helper test), 0 compile errors |
| Stream tests | 4, all `#[ignore = "needs lane oracle-intake"]` |
| Expected values found wrong | 0 |

No test asserts anything the lines or the two rulings do not say.

## Method

1. I read every test against its lines and the design.
2. I wrote my own settlement step, and a minimal intake, from the rules text before running anything
   against the tests (`~/projects/card-year-run/scratch/tests-oracle-settle/`). It uses a different
   calendar algorithm from the tests. All 45 unit tests and all 4 stream tests pass on it, first run.
3. I made 77 deliberate defects in that model, one at a time, and ran all tests on each. 69 are caught.
   Of the 8 that survive, 5 cannot be observed on any table a stream reaches (listed at the end) and 3
   can (N1, N2).

Caveat: my model is one more reading of the same text. It shows that the tests agree with an
independent reading and can be met; it does not show that the text says what its authors meant.

## BLOCKING

None.

## NON-BLOCKING

**N1. No break is expected in a window longer than the log (SETTLE-017).**
`a_break_is_counted_once_for_each_account_...`: the only row with more than 16 requests ("a request
beyond the log does not count") expects 0 breaks. An implementation that skips the comparison whenever
`window_next − window_base > 16` passes everything. Smallest fix, one row, tried on my model (passes
there, catches that defect):
`("a disagreement in a window longer than the log counts", [vec![(1, 1, 3); 16], vec![(0, 1, 1_000)]].concat(), 47, 1)`.

**N2. Several closed days together with several accounts is thinly covered (STMT-005, STMT-004).**
Two accounts with the same cycle day occur in one test only
(`a_step_changes_no_byte_outside_the_fields_that_settlement_owns`), where one day closes. No test has two
accounts that share a cycle day in a step that closes several months. Two contrived defects survive:
stopping the account loop after the first close of a day when the step closes more than 40 days, and
skipping the last account on the first of several closed days. Smallest fix: give
`a_step_that_closes_several_cycles_...` a third account with cycle day 1, expecting what account 0 gets.

**N3. Two SETTLE lines wait for the other lane.** `SETTLE-052` (AUTH slot before the 10:00 TICK) and
`SETTLE-054` (exactly one egress record) are cited only by the ignored stream test
`the_worked_example_leaves_the_stated_table_at_every_stated_point`; so is `WIRE-019` by
`the_sequence_number_of_a_tick_changes_nothing`. This is right in substance: they describe intake or need
`push`, and `apply_tick` never sees a sequence number. But nothing checks them until the four `#[ignore]`
attributes are removed after the merge with `oracle-intake`. Somebody must own that step.

**N4. WIRE lines of the facet's time, money, identifier and slot sections that no test here cites:**
`WIRE-018`, `020`, `032`, `101`, `112`, `113`, `114`, `115` (and the refused-parameter lines `001` to
`009`, `011`, `013`, `116`). All bind intake, `Model::new` or programs other than the oracle, not
`apply_tick`. Confirm that `oracle-intake` cites those that bind the oracle, `WIRE-114` included.

**N5. A misleading comment** in `an_account_that_has_cut_all_its_statements_closes_no_further_cycle`: "on
the day before another close would be due". The step runs from 10 January 23:00 to 11 January 00:00 and
closes 10 January, which IS the account's cycle day, so a close is due in this very step and is skipped.
The assertion is right under ruling (1). Suggested text: "C = 1 and one cycle closed already; the step
closes 10 January, the account's cycle day."

**N6. `cargo` warns `function apply_tick is never used`** outside test builds until the intake half calls
it. It goes away with the merge; it matters only if warnings are denied before then.

## Forks

No line in scope has a second reading that a stream could expose. Two that only an impossible table shows,
where the tests rightly stay silent:

- **Codes 5 to 14** (and a log entry of 15). Design §6.3 says "any other code: `state = DECLINED`";
  `SETTLE-026` lists "2, 3, 4 or 15". A response of 7 is declined under the first and has no stated
  outcome under the second. `WIRE-109` forbids such a value.
- **The sum `T` of §6.2 step 2.** Exact (`WIRE-117`) or wrapped at 32 bits like the `holds_window` it is
  compared with (`WIRE-021`). They differ only from 2^32 up; accepted amounts give at most 1,599,999,984.

The two rulings, as tested:

- (1) `cycles_closed = C`: the whole table is compared; no statement is written, `cycles_closed` and the
  cycle's purchases stay, and the neighbour's statement slot, where an unguarded write would land, stays
  zero. Defects "no guard" and "`>` for `>=`" are both caught.
- (2) `recon_breaks`: from 2^32 − 2, three breaks give 1. A saturating count is caught.

## Recomputed and found right

- **Worked example**, both versions (hand-built and stream), after 10:00, 16:00 and 2 January 00:00: every
  figure of §10, `SETTLE-051` to `055`, `STMT-033`, `034`. `settled_s` 122,400 = 86,400 + 36,000 and
  144,000 = 86,400 + 57,600; 25 windows; due 21,207 = 24 January.
- **Due dates**: all 17 literal rows, labels and epoch days, with Python's `datetime`: among them end of
  January (28 January to 23 February), February 2028 (5th to 28 February; 6th to 1 March; 28th cut on the
  29th, to 23 March), 2027, 2100, late cuts at exactly 21 and at 20 days, and across the new year.
- **`C`**: all 11 rows, by listing the months of every day in the range, including 121 for both longest ranges.
- **Cycle closes** for every cycle day 1 to 28 (hence 1 and 28) over the five ranges, 1970 to 2134, with
  leap days 1972, 2000 and 2028 and none in 2100. Cycle day 31 does not exist: an accepted opening has 1 to
  28 (§3.4). Days 29 to 31 close and are counted in `days_closed` but cut nothing; the row "days that no
  cycle ends on" covers it.
- **Statement sums**: 300 / 1,200 / 4,800 left over, balance 6,300; four cycles in one step (1,070 on the
  first, 0 after, balance on all); `new_balance` read from the ledger, `previous_balance` from the slot.
- **Window bounds**: base 65,530 with 16 more is not 10; entry 15 counts, request 16 does not; both ends of
  the range; one nanosecond either side; `last_settle_ns` with the top bit set.
- **Wrapping**: the three `i64` sums, the `u16` count, open-to-buy −6, the WORLD counts.
- **Stored seconds** up to 316,310,400 and the truncation just before it.

## Other checks

- **Fails for the right reason.** All 44 panic at `settle.rs:11`, the `todo!()`. The one that passes,
  `the_calendar_of_these_tests_agrees_with_dates_known_by_hand`, tests only the tests' own calendar.
- **Can it fail?** No test compares a value with itself or takes its expectation from the function under
  test. `responses_after` copies the responses it got into the expected table, but returns them and every
  caller asserts them against literals. No loop runs over an empty list.
- **Independence, house rules.** No file, clock, network, order dependence, floating point, hash map, real
  brand or performance number. Every cited id exists. Unoptimised, all tests take under 0.2 s on my model.

## Where I looked hardest, and what I did not check

Hardest: the confirm and post tables and their order, `settled_s`, a response arriving after posting, the
day interval, late cuts, and whether the helper `finish` could hide an error (it derives open-to-buy from
the expected ledger, not from the result).

Surviving defects that no reachable table shows: open-to-buy derived before the cycle closes (a close
changes neither operand); a missing `AUTH_RECORD` counted with its zero amount; `OVER_CLEARED` judged
against `hold`; subtracting a pending approval's zero hold; the break compared as `i32`.

Not checked: the intake half and its tests; the engine side; `proof-design.md`; whether the step is one
pass over the table (the lane's brief asks for it, no test measures it); formatting and lints.
