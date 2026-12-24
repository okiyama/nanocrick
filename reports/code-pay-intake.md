Lines in scope 86: as written 86, differs 0, not found 0. BLOCKING 0, NON-BLOCKING 3, FORK 0. Shown 0 defects, suspected 0.

# Code inspection: pay-intake (wire, ops, settle), commit adcf4b2

The 86 lines: WIRE-013, 023, 070, 104, 105, 114, 124 to 140; AUTH-048 to 054; SETTLE-009, 057, 058, 060 to 068;
STMT-036 to 056; OPS-030, 031, 035, 036, 038 to 049; TICK-010, 018 to 023.
How each was judged: all by reading the code against the line. By my own runs as well: the record checks, intake, credit,
due test, close, minimum, version 1. By reading only: OPS-031 (no allocation) and the manifest half of WIRE-013
(`run/constants.rs:37` takes `R` from the manifest; the manifest's own text is another part). OPS-048 rests on
reading the engine's dirty marking plus the authors' test in `run-assemble.rs`, which I ran.

Copy: `~/projects/card-year-run/scratch/code-pay-intake` (not `code-pay-pay-intake`). `target/` deleted, my test kept:
`gym/card-year/tests/inspect_pay.rs`. Sources there are back to the commit's bytes after my mutants.
Command: `CARGO_BUILD_JOBS=2 CARGO_PROFILE_DEV_DEBUG=0 cargo test --offline -p nc-gym-card --test inspect_pay`

## BLOCKING
None.

## NON-BLOCKING
1. **Annotations of the wave are incomplete or in the wrong place.**
   - SETTLE-066 (open-to-buy above the limit) is cited nowhere in `src`; it belongs on `derive_open_to_buy`,
     `settle/settlement.rs:245`.
   - SETTLE-065 (a payment changes no balance before the next effective TICK) stands on `credit_payments`,
     `settle/settlement.rs:179`, which runs only at a TICK. The code that keeps it is `take_in` in `ops/network.rs`.
   - WIRE-137 to 140 are cited nowhere in `src`. The version 1 enum modules beside them do carry theirs (`consts::flags`
     has WIRE-111); `consts::statement_flags` (consts.rs:116) and `ACCOUNT_IS_PAST_DUE` (:113) have a doc mention only.
   - WIRE-125 is cited in no source and in no test of the pipeline, only in `oracle/tests/`. `proof-design.md`
     ("Both rules versions") gives it to the attack suite. It holds today: see "What I ran", b.
   Fix: move or add the ids.
2. **`reserved_is_zero()` of a LEDGER or STATEMENT view answers for version 1, whatever the run** (`wire/layout.rs:305`).
   On a version 2 slot with a payment it returns false. The doc comment says so, and outside `proof/check*` (not
   opened) I found it called only on payloads, where it is right. It is a public method that is wrong by default for half of the runs.
   Fix: generate it for the payload views only, or let it take the version as `reserved(kind, R)` does.
3. **Two module texts still count two payloads**: `wire/layout.rs:2` and `wire/mod.rs:10`. There are three since `PaymentPayload`.

## What I ran
a. **A model written from the rules text alone** (§3.4, §4, §5, §6; own calendar, own offsets) against the chain and
   `Settlement` in the engine. 800 random streams, each at `R = 2` and `R = 1`, partitions `3`, `2,1`, `1,1,1`,
   batches 1, 7, 64, 4096. Compared: the whole table before and after every TICK, egress, dead letters. No difference.
   What it exercised, in table rows: payments taken 21,878, not taken 3,781; minimum missed 707, met 1,650, met to the
   cent 65; marks moved to a statement 635; statements with a credit balance 2,702; minimum equal to a small balance 84.
   Streams include skipped days (up to 40), repeated and out-of-range TICKs, damaged records.
b. **Version 1 against version 2 on 150 streams without payments**: equal egress and dead letters; slots differ only in
   `STATEMENT.flags`, `STATEMENT.minimum_due`, `LEDGER.past_due` (WIRE-125).
c. **Three cases worked by hand**, literal values:
   - 180,000 owed, cycle day 1: minimum 2,500, due day 21,207. 2,500 paid directly before the TICK that closes the due
     day: no mark. 2,499: mark.
   - No TICK from 2 January to 10 March, 2,499 paid: one step closes the due day and two cycles. Statement 1 has
     `payments` 2,499 and `PAST_DUE`; statement 2 has 0 and no flag.
   - 1,700 owed: minimum 1,700. 5,000 paid: `new_balance` −3,300, `minimum_due` 0, open-to-buy 503,300, later no mark.
d. **The bound**: 65,535 payments of 99,999,999 in one window through the engine: `payments_window` 6,553,499,934,465
   before the step, `posted_balance` its negative after it; repeats and number 65,534 again change nothing; 65,535 is a
   dead letter.
e. **Extreme slots** (all bytes 0x00, 0x01, 0x7F, 0x80, 0xFF) at the ends of `START_DAY` and `DAYS`, both versions: no
   panic, bytes 28..32, 38..48 and 57..64 of LEDGER untouched, at `R = 1` all of 28..64.
f. **Mutants, to see that tests notice.** Each of the four payment-only checks of `card.edge` removed: 3 or 4 tests of
   `ops` fail each time. Due test with `<=`, mark not cleared, minimum without the balance cap: my model test and hand
   cases fail. High half of the `u48` load dropped: `ops`, `settle` and `wire` fail. My random streams did not notice
   this last one (no window passes 2^32), which is why d exists.
g. The authors' `ops` (126), `settle` (75), `wire` (79) pass. The known-answer CRC `0x97B2CDEF` recomputed with zlib.

## The dispatch's five questions
1. **Checks on a PAYMENT.** Every failure of §3.4 is REJECT at index 0, reason 11, slot untouched; `domain_id >=
   slot_count` is the host's reason 8. No slot content makes a well addressed payment a dead letter: a closed account, no
   statement, a repeated number are all accepted; `payment_number < payment_next` drops it with no byte changed.
2. **Ownership.** `card.network` reads and writes 32..40 only, for a PAYMENT at `R = 2` only. At `R = 1` it touches no
   slot byte, also when called directly with code 5. `card.issuer` touches nothing for code 5. The declared mask is the
   one of version 1.
3. **Order of the step.** As §6.1: window close, approvals, credit per account; per closed day all due tests, then all
   closes; open-to-buy last.
4. **A, B, C.** Every branch of the wave in these files asks `RunConstants::rules_version()`; no global, no environment.
   Sums into fields use `wrapping_*`; the due test compares in `i64`; the minimum is at most 99,999,999 before its
   cast. The `u48` load and store are a `u32` and a `u16`. A result above 48 bits loses its high bits (modulo 2^48, as
   OPS-030 asks) and cannot reach `payment_next`; the rules' bound is below 2^43. Tearing: one stage thread writes the
   field, and the handler reads it after the engine has drained the stages, so no thread sees half a store.
5. **Direct calls.** No panic found. The unwrapped `+` and `-` left in the handler are bounded by its two asserts, by
   `last < S <= END_NS`, or by `u8`/`u16`/`u32` operands in a wider type. Debug builds trap overflow and none trapped, so I expect
   the release build to compute the same; I made no release build.

What the version 1 goldens cannot be relied on for, and a and the `ops` tests cover: records with code 5 in a version 1
run, and noise in bytes a version 1 run reserves. I did not open the goldens to see what they contain.

## Not checked
`oracle/src` and `proof/check*` (forbidden); a release build; kill and resume with a payment in the open window beyond
the authors' commit test; the manifest reader, generator, comparison and commands; cost at full-year scale; the tests'
house-rule scan. The settlement change of tonight is not in this commit.
