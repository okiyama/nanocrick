# Inspection of the failing tests, lane `wire`

Subject: `gym/card-year/tests/wire.rs` in `~/projects/nanocrick-cy-wire` (branch `cc/cy-wire`, uncommitted).

## Counts
- 61 tests: 58 fail, 3 pass, 0 ignored. It compiles. Every failure is a `todo!()` in `src/wire/`; none is an assertion.
- Lines in scope: all are cited by at least one test. Lines without a citation are exactly the ones the dispatch gives to other lanes.
- BLOCKING: 0. NON-BLOCKING: 8. Forks: 1.

## BLOCKING
None.

## NON-BLOCKING
1. **WIRE-117, `ids_at_the_top_of_the_largest_table_are_exact`: the comment is false and the citation is weak.** "A block end computed in 32 bits would have wrapped here": the last block of `LARGEST` ends (exclusive) at 4,294,967,294 = `u32::MAX − 1`, which fits a `u32`. No in-plan block end can wrap, since `slot_count <= 2^32 − 1`. A `u32` comparison `slot < first + N` passes the test. The overflow behaviour of this module is really tested by `a_slot_count_that_would_wrap_to_a_small_number_is_refused`, which cites 007 only. Fix: move the 117 citation there and drop the comment. The line's own example, `window_base + 16` at 65,530, has no code in `wire`; it must be tested in `ops` and `settle` (OPS-037, TICK-017).
2. **WIRE-009, `of_several_refused_parameters_the_first_in_the_rules_order_is_named`: tests something near the line.** The line says a refused run shall "apply no record of the stream and write or change no byte". The test checks which parameter is named first, which is the stub's doc comment, not a rule. Fix: drop the citation; `run-start` must own 009.
3. **WIRE-088 to -090 and -092 to -094 are tested on the engine's functions** `nc_core::forms::{dlq_record, egress_record}`, already complete. The two tests fail now only because `from_bytes`/`auth_decide` are stubs; afterwards no code of the card year other than the codec can break them. They do not show that the pipeline emits these forms (exactly one record, `0xFF` after a host check, `0x00` after an application check). A pipeline-level test in another lane is still needed. WIRE-092 is tried on the known-answer record only.
4. **WIRE-116 is half covered.** `run_parameters_have_no_default_...` shows that `RunParams` has no `Default` (at compile time) and that tag 0 is refused. "If no `RUN_TAG` is given ... refuse the run" belongs to `run-start`.
5. **WIRE-012, -020, -107 to -111 are covered only as far as a codec can.** Untested here, and to be tested by operators or settlement: equal output for two tags, "sum", "never hold another value", "keep bits 2 to 7 zero", and entry `i` meaning request `window_base + i`.
6. **Public constants with no assertion:** `ACCOUNT_IS_OPEN`, `STATEMENT_IS_CUT`, `SECOND_NS`, `DAY_S`, `MAX_SLOT_COUNT`, the four `*_RANGE` constants, and `response::name(0)`. I read them against the design and they are right today; nothing pins them although other lanes will use them. Fix: a few lines in `codes_states_and_bits_...`.
7. **`epoch_day` just past the last `u32` day is untested.** An implementation that wraps would return `Some(0)` for the day after `civil(u32::MAX)`. Year `u32::MAX` is tried, but a wrap there need not show the same fault. Fix: assert `None` for that day. No accepted run reaches it.
8. **Four tests have no `@spec`** (`counting_months_never_panics`, `ids_of_accounts_outside_the_plan_do_not_panic`, `slot_ids_know_their_kind_...`, `a_description_is_one_line_...`). They test the module's documented interface, not a requirement line. `ids_of_accounts_outside_the_plan_do_not_panic` asserts only that calls return; that is its stated purpose.

## Tests that pass before the implementation
`the_rules_version_is_1`, `codes_states_and_bits_have_the_values_and_names_of_the_rules`, `slot_ids_know_their_kind_and_account_and_kinds_their_names`. All three test constants or `const fn` helpers that are already complete. Acceptable.

## Forks
- **WIRE-016, `stored_seconds_of_the_longest_and_latest_run_fit_and_no_timestamp_panics`, for `ts < OPEN_NS`.** Reading A (the test and the stub's comment): `ts − OPEN_NS` wraps as a `u64`, then is divided and cut to `u32`. Reading B: the difference is negative, division truncates toward zero (WIRE-022), and the quotient is cut to `u32`. The values differ. No accepted data record or effective TICK has such a timestamp, so no output can show it; it matters only to a caller that passes an unchecked timestamp.

## Scope
- The exclusions in the dispatch are right. I found none that a codec, constant, date or id function should have covered.
- Covered here but only partly this lane's: 009, 012, 088 to 090, 092 to 094, 116, 117 (findings 1 to 5).

## Recomputed, and right
With Python (`zlib`, `struct`, `datetime`), from the field values and not from the tests:
- Known-answer record: packing the fields of WIRE-098 gives the 128 bytes of the line and of `KNOWN_HEX`; CRC `0x981BC068`; egress CRC `0x09C70499`, bytes `99 04 C7 09`; CRC of `123456789` = `0xCBF43926`.
- Days: 21,183 = 2027-12-31; 21,184 = 2028-01-01; 21,214 = 01-31; 21,243 = 02-29; 21,244 = 03-01; 11,016 = 2000-02-29; day 1 + 3,659 = 1980-01-09.
- Months touched: all nine rows (1, 2, 12, 13, 1, 2, 3, 2, 121).
- Nanoseconds: `OPEN_NS` 1,830,211,200 s, `START_NS` 1,830,297,600 s, `END_NS` 1,832,976,000 s, 2028-01-01T09:30Z 1,830,331,800 s (each × 10^9); 1,830,384,000 s is day 21,185; `u64::MAX / DAY_NS` = 213,503.
- Slice ids: `slot_count` 259,001; `approval(0,0)` 3,001; `approval(41,7)` 13,504; `approval(999,255)` 259,000; auth, ledger and statement ends by hand.
- SMALL: 25 slots, kinds start at 1, 4, 7, 13.
- LARGEST: 464,773 × 9,241 + 1 = 4,294,967,294 = `2^32 − 2`; last id `u32::MAX − 2`; issuer of 464,772 = 6,028.
- Bound of WIRE-007: `N = 2`, `C = 1` makes the refused side exactly `2^32`, so a bound that is one too high fails. An accepted `slot_count` of exactly `2^32 − 1` cannot occur: `2^32 − 2 = 2 × (2^31 − 1)` has no factor `2 + C + N` in range.
- `slot_count_of` with all arguments `u32::MAX` exceeds `u64`, so the saturation case is real.

By reading, against the requirement lines and design §3 and §4: every offset, width and sign in the five slot tables and two payload tables, the envelope test, the record codes, status bytes, response codes, states and bits, and the matching literals in `src/wire/layout.rs` and `src/wire/consts.rs`.

## Can they fail
- Layout tests type in their offsets, use random slots, and compare all 64 bytes after a write, so a wrong offset, width, sign or a stray write fails. Reserved bytes are tried one at a time.
- CRC and calendar have a second implementation in the test file. Id tests compare against a written-out table and literals.
- `a_slot_is_in_the_block_of_its_own_account_and_of_no_other` takes its expectation from `locate`, also under test, but `locate` is held against the written-out table for the same plan. Its account `1 << 30` catches a block start that wraps onto account 0.
- Hostile inputs present: any 128 bytes, unaligned bytes, all 65,536 codes, all 256 statuses, negative and extreme amounts, log index 16 and above, malformed dates with signs, spaces and non-ASCII digits.

## Independence and house rules
No file, clock, network or order dependence; seeds are fixed. No floating point, hash collection, `unsafe`, brand name or performance number. Every cited id exists.

## Looked hardest at, and not checked
- Hardest: known-answer bytes, slot layouts, the `slot_count` bound, ids at the top of the table.
- Not checked: I wrote no implementation, so that all 61 tests can pass together is a judgement from reading. I did not read other lanes' tests, so findings 1 to 5 say what those lanes must cover, not that they fail to.
