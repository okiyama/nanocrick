# Inspection of the failing tests: lane `oracle-intake`, rules version 2

Worktree `~/projects/nanocrick-pay-oracle-intake`, HEAD 4bc120b, tests uncommitted. No file there was changed.

## Counts
- Requirement lines in scope: 40 (25 WIRE, 7 AUTH, 8 PROOF). Cited by a test: 36. Without a test: 4, all four rightly (below).
- Lines whose only tests are ignored: 6 (WIRE-139, WIRE-140, PROOF-598, 599, 600, 601), all waiting for `oracle-settle`.
- New tests: 27. Failing: 17. Ignored, "needs lane oracle-settle": 7. Passing already: 3 (explained below).
  Compile errors: 0. Cited ids that do not exist: 0. Existing tests changed: only `rules_version: 1` added to literals.
- BLOCKING: 1 (one assertion, small consequence). NON-BLOCKING: 6 (N1 to N3 are worth doing before the code). Forks: 1.

## How the expected values were checked
In `~/projects/card-year-run/scratch/insp-pay-oracle-intake/crate` I put my own version 2 (parameters, checks, payment leg,
credit, due test, statement, `last_statement`), written from the rules text, on top of a copy of the lane's version 1 code.
All 137 tests of the package pass against it, the 7 ignored ones included, so no expected value contradicts a second
reading. A misreading that the authors and I share would not show, and version 1 code is common to both.
I then switched on 93 wrong behaviours, one at a time (`MUT=<name>`). 84 fail a test, 9 fail none (B1 aside, see N1 to N3, N5).

## BLOCKING

**B1. `any_other_rules_version_is_refused_by_name_after_the_issuers_and_before_the_run_tag` (PROOF-597).**
The line: "If `Model::new` ... is given a rules version other than 1 and 2, then it shall return an error that names
`rules_version`." The row `assert_eq!(refusal(Params { issuers: 0, ..bad }), ["I"])` gives a rules version of 0, 3, 257 ...
and demands an error that does **not** name `rules_version`. An oracle that follows the line to the letter fails it.
No line states an order among several bad parameters; the order comes from the table of `rules-design.md` §2.1 and from
the version 1 test `of_several_parameters_out_of_range_the_first_in_the_order_of_the_rules_is_named`.
Smallest fix: delete that one row, and "after_the_issuers_and" from the name. The row with `run_tag: 0` agrees with the
line and can stay. Consequence if left: only the text of a refusal, never a byte that `compare` judges. See fork F1.

## NON-BLOCKING

**N1. The order of the host checks is not tested for a payment that fails two of them (dispatch point d).**
`at_version_2_a_payment_passes_through_the_same_host_checks_first` pairs each host fault with an application fault only.
The version 1 chain (`a_record_with_every_fault_gets_the_reason_of_the_first_check...`) uses an `AUTH_DECIDE` at `R = 1`.
Wrong versions that pass every test: for a payment, or for any record at `R = 2`, slot (reason 8) judged before layout
(6, 7); for a payment, layout before the reserved bytes (5); for a payment, status `0x02` (3) before the CRC (4).
Fix, tried, catches all four: at both versions, start from `payment(&SMALL, 0, 4, 0)` with byte 22 = 0x02, byte 23 = 0x77,
byte 48 = 1, `domain_id` 133 and a wrong CRC, and repair one field at a time. Expected reasons in order: 4, 3, 5, 6, 7, 8
(all with op index 0xFF), then 11 with 0. The code is in `scratch/insp-pay-oracle-intake/fixed/tests/payments.rs`, last test.

**N2. An `account_slot` read in too few bits passes (WIRE-128, WIRE-131).**
`of_every_pair_of_slots_...` tries account slots 0 to 134, 260, 65,536, 2^32 - 3 and 2^32 - 1. Cut to 8 or 16 bits none of
these becomes 1, 2 or 3, so an oracle that reads `account_slot` as `u8` or `u16` passes every test. (260 looks like a slip
for 257.) Fix, tried, catches both: add 257, 65,537 and 16,777,217 to the list; the expected list stays the same.

**N3. WIRE-125 "equal slots" is compared at TICKs for a stream without a single request.**
`unpaid_stream` holds openings and clearings only. At `R = 2` these wrong versions pass every test: a step that resets
`APPROVAL.response` to 0; a step that does not advance `AUTH.window_base`. The worked example does not catch them, because
of slots 1, 9 and 10 it checks only `open_to_buy`. Fix, tried, catches both and leaves the expected list as it is: in
`without_payments_the_two_versions_differ_in_...` only, insert `AUTH_DECIDE` + `AUTH_RECORD` pairs for account 0, an
approved one (10,000) and a declined one (600,000), in the first window and again some days later (see `fixed/`).
Do not put them into `unpaid_stream` itself: `the_last_statement_is_that_of_the_account_asked_for...` counts its records.

**N4. The 7 ignored tests must be switched on at the merge.** Nothing in the files does that. Until then nothing active
shows: WIRE-139, 140, PROOF-598 to 601; the version 2 half of WIRE-023; `flags`, `minimum_due`, `payments` of WIRE-105;
`cycle_payments` of WIRE-126; the meaning of `cycle_payments` and `past_due` in WIRE-104; WIRE-125 across a TICK;
WIRE-114 across a TICK at `R = 2`. With the settlement half in place these tests do bite: 17 of the wrong versions
are caught by them alone.

**N5. A credit balance never shows in `open_to_buy`.** An oracle that caps `open_to_buy` at the credit limit at `R = 2`
passes everything here. That is SETTLE-066, the other lane's; I did not look whether it is tested there. If wanted here:
in `every_payment_an_account_can_make_is_credited_...` also check slot 2, bytes 8 to 15 = +6,553,499,934,465.

**N6. `asking_for_the_last_statement_changes_no_slot_and_no_later_outcome` (PROOF-601) can hardly fail.**
`last_statement` takes `&self` and `Model` has no cell, so the compiler already guarantees the line. Harmless.

## Forks
**F1. PROOF-597 with a second bad parameter.** (A) Whenever `R` is neither 1 nor 2, the error names `rules_version`, whatever
else is wrong. (B) The error names the first bad parameter in the order of `rules-design.md` §2.1, and PROOF-597 speaks of a
set in which only `R` is bad. The test chose (B) without a word. Under (B) the line or the design should state the order.

## The four lines without a test
- WIRE-011, WIRE-013, WIRE-135: claim right. The preamble "Who is bound" lists all three by number among the lines that
  "bind the card year or the program they name, not the oracle". The bytes of WIRE-135 are used as test input all the same.
- PROOF-602: claim right. "`card-year compare` shall not call `Model::last_statement`" binds the caller; nothing inside the
  oracle could show it. I did not check that another lane has taken the line.

## The first law (version 1 unchanged)
- (a) "Every run is version 2" at intake (kind 5 accepted at `R = 1`): caught by
  `at_version_1_a_payment_is_an_unknown_kind_...`, `at_version_1_a_stream_with_payments_...` and the version 1 test
  `a_time_kind_or_amount_out_of_range_...`. The same with the payment silently dropped instead of dead-lettered: caught.
  "Every run is version 2" at settlement: caught by an active test, `at_version_1_a_stream_with_payments_...`.
  "Every run is version 1": caught at intake by nearly all of `payments.rs`, at settlement by 5 ignored tests.
- (b) Version 1 side: WIRE-129, 137, 070, 114, 023, 008 have an active test at `R = 1`; PROOF-600 only an ignored one.
- `R` = 0, 3, 257, 65,538 and 2^32 - 1 are refused, so an `R` read in 8 or 16 bits is caught.

## Bounds asked for in the dispatch, all present and right
- Amount 0, -1, `i64::MIN`, 100,000,000 and 2^32 + 1: reason 11, op index 0. Amounts 1 and 99,999,999: taken.
- Payment number 0; equal to `payment_next` (4 on 4, 100 on 100); one below (99 on 100, 255 on 256); 65,534 taken; 65,535 refused.
- `domain_id` no LEDGER slot with a matching `account_slot` ((0, 3), (4, 7), ...) and without one; a LEDGER slot with the
  wrong `account_slot`: every pair of slots 0 to 132 is tried.
- The window at its largest reachable value 6,553,499,934,465, then one payment more (number spent, nothing changes);
  and 2^48 - 1 plus 900, set by hand, gives 899 and does not carry into `payment_next`.

## Tests that pass before the implementation exists
`the_known_answer_payment_has_the_printed_crc` (`record_crc` is complete since version 1);
`at_version_1_a_payment_is_an_unknown_kind_...` and `at_version_1_a_stream_with_payments_...` (guards of version 1
behaviour, which must hold now and later). All three are fine.
The 17 failures all stop at the same `todo!()`, `plan.rs:49`, in `Model::new` or `Plan::derive` at `R = 2`. That is the right
reason, but no assertion of theirs has been reached yet; the wrong versions above are the evidence that they can fail.

## Recomputed and found right (`scratch/insp-pay-oracle-intake/recompute.py`, Python, no code of the lane)
- The 128 bytes of the known payment, built from the field tables of §3.1 and §3.2, and its CRC `0x97B2CDEF` (zlib).
- 43 × 99,999,999 = 4,299,999,957 = `D5 CA 4C 00 01 00`; 65,535 × 99,999,999 = 6,553,499,934,465; bytes `05 04 03` for 0x030405.
- Slot counts 133, 15, 17, 259,001; `C` = 121 for 3,660 days from day 60,000; 4,294,967,294 slots for the largest plan.
- Closing, cut and due days 21,192/21,193/21,218, 21,223/21,224/21,247, 21,184/21,185/21,207, 21,215/21,216/21,238.
- Minimum 3,000 (`B8 0B`) on 300,000; 2,500 on 30,000 and on 20,000; 0 on -700. The worked example against §10.2, line by line.

## House rules and independence
No floating point, clock, network, `HashMap`, brand name or performance number in the new tests. No file is read, no order
between tests assumed. Annotations sit on the tests that exercise the lines.

## Where I looked hardest, and what I did not check
Hardest: the version switch, the payment checks and their order, the six-byte window, the settlement-side expectations.
Not checked: the tests of `oracle-settle`; whether PROOF-602 and SETTLE-066 are covered elsewhere; that `last_statement` is
cheap ("its cost must not grow with the number of slots", design §9.1, no requirement line and no test); payments in a
world with more than 255 accounts, which no test has (N2 covers the field widths).
