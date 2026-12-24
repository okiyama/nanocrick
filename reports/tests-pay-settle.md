# Test inspection: payments lane `settle`

Worktree `~/projects/nanocrick-pay-settle`, working tree against `29dc0dd`. Files: `gym/card-year/tests/settle.rs`
(+7 −2), `gym/card-year/tests/settle/payments.rs` (new, 1,028 lines). Short ids: SETTLE, STMT, WIRE are
`NC-GYM-CARD-RULES-…`; TICK is `NC-GYM-CARD-ENGINE-…`.

## Counts
- 42 lines in scope (the author says 39: 9 TICK, 12 SETTLE, 21 STMT make 42), all 42 cited. 22 new tests: 18 fail (all on assertions of their behaviour), 2 pass, 2 ignored.
- My run of `--test settle`: 53 passed, 18 failed, 2 ignored. No compile error. This confirms the author's figures.
- **0 BLOCKING, 6 NON-BLOCKING (N1 should be closed before code is written), 0 forks.**
- Existing tests changed: none. Harness changed: two functions, harmless (below).

## BLOCKING
None.

## NON-BLOCKING

**N1. No test fails if the due test also runs at `R = 1`** (check 10; STMT-045 to 052, TICK-010, TICK-019).
Wrong implementation that passes everything here: the credit and the statement bytes are behind `R = 2`, the due
test is not. On tables of version 1 streams it does nothing (`minimum_due` 0 is never greater than
`cycle_payments` 0), so no golden sees it either. TICK-019 and TICK-010 speak of *any* content, and there it writes
LEDGER byte 56.
`at_version_1_the_bytes_of_version_2_are_neither_read_nor_written` looks like the guard but never reaches the case:
its `due_day` values are random `u32`s. I replayed its random sequence in a separate script: 190 effective steps,
192 cycle closes, and **0** closed days that are a last statement's due day. The older random table test draws
`due_day` the same way. The credit and the close *are* guarded at `R = 1` by this test (random `payments_window`,
192 closes).
Smallest fix, either one:
- in that test, before `r.copy()`, set `due_day` of the statements to a day the step may close, as the version 2
  random test does; and assert that the case occurs; or
- one more test: `due_table(due, 1, 1, 2_500).at_version(1)`, then `settles(at(due + 1, 0), &[])`.

**N2. SETTLE-065 and the substance of SETTLE-067 rest on an ignored test alone.** SETTLE-065 is cited only by
`the_worked_example_with_a_payment_as_a_stream_…` (ignored: "needs lane wire, lane ops"). SETTLE-067 states the
table *before* the TICK of 19:00. In the active table test that state is written by the test's own `Run::pay`, so
it shows nothing about 067. Both are intake behaviour, so the reason to wait is sound; but the two `#[ignore]`s must
come off when wire and ops are merged. Somebody has to own that.

**N3. The egress half of STMT-051 waits on the same merge.** The table half is active and real
(`a_payment_credited_a_step_after_the_due_day_…`, 792 hourly comparisons across one cycle close and the next due day). The ignored
stream compares egress; "equal dead letters" is decided only because `run_stream` asserts that there are none.

**N4. WIRE-023 and WIRE-126 are not decided at their extremes here.** See the section below.

**N5. The 18 tests cannot turn green in this worktree as it stands.** `load_u48` and `store_u48` for `SlotRef`
(`src/wire/layout.rs`, lane wire) are `todo!()`. A handler that uses the `payments_window` accessor panics at every
effective TICK at `R = 2`. The lane needs the wire merge before STOP 2, or it will be tempted to assemble the six
bytes itself. The `R = 1` path must not call the accessor at all; the version 1 tests catch that while the stub stands.

**N6. Engine design §4.1 is worded misleadingly** ("a statement cut for an earlier one of them can be the one
tested"). See "The remark on §4.1".

## The harness change
`field_of` and the diagnostic part of `assert_changed` read `fields(kind, 2)` instead of `fields(kind, 1)`.
**A version 1 test still fails when a version 1 run writes a new byte.** `assert_changed` first compares all 64 bytes
of every slot (`got == want`); the field table only finds the offsets of the changes a test names, and names fields in
the message. The write list of the version 1 random test (`Ledger => byte < 28`, `Statement => byte < 41`) is
unchanged. The only thing lost: a version 1 test that names a version 2 field no longer panics in `field_of`; no test
in `settle.rs` names one. `tests-affected.md` lists the byte-list test (needs an `R = 2` twin; the twin exists), not
this harness edit; I judge the edit the smallest possible, and not a weakening.

## The money, recomputed
All expected values are right.
- **Minimum.** All 23 rows of the table, among them every value of STMT-039: 1→1; 2,499→2,499; 2,500→2,500;
  2,501→2,500; 249,999, 250,000 and 250,099→2,500; 250,100→2,501; 250,200→2,502; 1,000,000→10,000;
  2^32+1→42,949,672; 9,999,999,899→99,999,998; 9,999,999,900 and above→99,999,999; −1, 0, −250,100, `i64::MIN`→0.
  Both sides of every branch are there. The field holds 77 before the close, so "writes nothing for 0" fails.
  Following the line (cap 99,999,999) and not the dispatch, which omits it, is correct.
- **Midnight step.** 29,000 + 8,000 − 34,501 = 2,499; payments 1,000 + 34,501 = 35,501; 30,000 + 8,000 − 35,501 =
  2,499; minimum 2,499; open-to-buy 47,501. Accounts 1 and 2: 6,500 / 43,500 unmarked, 6,501 / 43,499 marked.
- **Two closes in one step.** 30,100 − 2,499 = 27,601 and 30,100 − 2,500 = 27,600; minimum 2,500 on both
  statements; payments and mark on the first only.
- **Each statement's payments.** 1,320 / 88,680; 54,000 / 34,680; 7,600,000 left on the ledger.
- **Days.** 21,184 + 23 = 21,207 (24 Jan); 1 Feb = 21,215; cut 21,216 + 21 = 21,237, next 24th 21,238; cut 2 March →
  24 March; cut 25 February (21,239) → 24 March. `settled_s` 122,400, 144,000, 33 and 62 days.
- **Worked example.** Every row of §10.2 and each value of SETTLE-067, 068 and STMT-053 to 056, in the table test and
  in the ignored stream (slots, `payment(…)` argument order, 1,321 steps, 56 checkpoints).
- **Wrapping row.** min+2−5 = max−2; max+5 = min+4; 0−(max−2) = min+3.
- **Occurrence counts of the version 2 random test** (`seen` and `marks` all >= 40), which cannot be seen until the
  handler exists. My replay gives 385 / 386 / 129 and 182 / 56, so that assertion will hold.

## The order within one step

| Wrong order | Caught by |
|---|---|
| cycle close before the due test of the same day | TICK-022 test (`flags` 0 instead of 1) |
| due test before the credit | midnight step, account 1; due table, rows with a payment in the window |
| close before the credit | midnight step (`payments` 1,000); two-closes test |
| close before clearings are posted | midnight step (`purchases`) |
| all due tests of the step first, then all closes | the test of a statement due after the next close (it would be marked) |
| all closes first, then all due tests | two-closes test (paid 2,499: `flags` would be 0) |
| open-to-buy before the credit | midnight step |

Reorderings that no test catches change no byte, so they are not gaps: the credit against the posting (both are sums),
the credit against the window close, accounts among themselves, the open-to-buy against the closes.

## Widths
- `STATEMENT.payments` of 2^40: the close test. Payments of 2^32, 4,299,999,957 and 2^48 − 1, with the neighbouring
  `payment_next` full: the loaded-table test.
- Due test with credits of 2^32, 2^32 + 2,499 and a window of 2^32: must not mark; a compare in `u32` or `i32` fails.
  Minimums of 4,000,000,000 catch a cast to `i32`; credits of −1 catch an unsigned compare.
- Balances below −2^31: −(2^48 − 1) on the ledger, `i64::MIN` on a statement. A sign test on the low 32 bits fails at
  429,496,729,600 and `i64::MAX`.

## The remark on §4.1
The author is right, for every table and not only for streams: `due_day >= cut_day + 21`, `cut_day = S / DAY_NS`, and
every closed day is below `S / DAY_NS`. A statement cut in the step can therefore never fail a due test of that step.
Design and lines do not disagree on any byte, so this is no fork. The sentence is right in one sense that matters:
the newly cut statement becomes the *last* one, so the earlier one is no longer tested (STMT-049). A test decides
that (due 24 February, close 1 February, one step). Suggested wording: "… is the last statement from then on; its own
due day lies after the step".

## WIRE-023 and WIRE-126
No test of the pipeline's settlement stands at ±6,553,499,934,465 (65,535 × 99,999,999). The loaded-table test
credits 2^48 − 1, about 43 times as much, so an arithmetic fault at the bound would show. The oracle has the exact
case (`oracle/tests/payments_with_settlement.rs`, `every_payment_an_account_can_make_…`). That an account cannot
exceed the bound follows from `payment_next` at intake (lane ops), not from this handler.
Smallest test here, one step at `R = 2`: `payment_next` 65,535, `cycle_payments` 6,553,399,934,466, `posted_balance`
−6,553,399,934,466, `payments_window` 99,999,999; expect `posted_balance` −6,553,499,934,465, `cycle_payments`
6,553,499,934,465, `payments_window` 0, `open_to_buy` limit + 6,553,499,934,465. The upper bound of WIRE-023,
`N × 99,999,999`, is version 1 posting and untouched by this lane.

## Other checks
- **Passing now:** the SETTLE-058 test (nothing may change) and the TICK-019 test. Both are true guards that a wrong
  handler can break, apart from N1.
- **Version-1 side:** credit, close, statement bytes: the TICK-019 test and the whole-table version 1 tests. Due test: N1.
- **Independence of values:** the version 2 random test takes the version 1 part from the handler at `R = 1`, which
  the 51 older tests pin, and adds its own model of §6.5. Its `minimum` helper is held to literals. Acceptable.
- **Hostile input:** random bytes, status 2 and 255, `past_due` 2 and 255, negative credits, `cycles_closed` 0 and `C`,
  panics on the two bounds at `R = 2` leave the table unchanged.
- **Independence of runs, house rules:** no clock, network, file or map; ids exist; names say what is tested.

## Where I looked hardest, and what I did not check
Hardest: the harness, the `R = 1` side, the order table, the arithmetic. Not checked: the two ignored streams were read,
not run; no wrong implementation was compiled, the "caught by" entries are by reasoning; N1's counts come from a replay
of the random sequence outside the repository; an allocation inside another module (TICK-013) stays invisible to the
source scan, as before.
