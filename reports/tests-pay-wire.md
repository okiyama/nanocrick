# Inspection: failing tests of payments lane `wire`

Worktree `~/projects/nanocrick-pay-wire`, working tree against `29dc0dd`. Only `gym/card-year/tests/wire.rs` differs.

## Counts
- Run once: 79 tests, 70 passed, 9 failed, 0 ignored. All 9 failures are the skeleton's `todo!()` in `record.rs`
  (lines 49, 209) and `layout.rs` (78, 103). No compile error. The author's numbers are right.
- New or renamed tests: 18 (17 new, 1 renamed); 9 fail, 9 pass already.
- BLOCKING 0. NON-BLOCKING 6. Forks: none new.
- Lines of the lane's scope that no dispatch covers in full: 3 (023, 126, 114). One more (125) is sent to the wrong lane.

I did not clear cargo's fingerprint first (`pay-lane.md` asks lanes to). The run lists every test of the current file
and `src/` is unchanged from the base, so the result is of this tree.

## BLOCKING
None.

## NON-BLOCKING
1. **013, annotation wider than the test.** `the_rules_version_a_run_records_is_its_parameter_r` checks that
   `RunConstants` returns the `R` it was given. The line is about a program that *records* it "in a manifest, a report
   or its output". Nothing here records anything, and the author did not mark this line "only". The rest is dispatched:
   WORLD-275 and 280 (`world-params`), PROOF-582 and 642 (`proof-core`). Fix: say "getter only" in the reply or a comment.
2. **Describing a payment: labels not pinned.** `a_payment_is_described_with_…` only asks that the numbers 1234, 77,
   1042, 42 and 678 occur somewhere. A `describe` that prints the account slot as "slot" and the LEDGER slot as
   "account slot", or swaps message and time, passes. Fix: assert the whole line, as the same test does at version 1, or
   `slot 1042`, `account slot 42`, `message 1234 at 77 ns`. No requirement line gives this text, so it is not blocking.
3. **Annotations cite lines the tests touch only in part.** `the_constants_of_version_2_…` cites STMT-038 (a rule of
   settlement), WIRE-132, 139 and 140 for constants alone; `the_reserved_bytes_of_…` cites INV-013 and WIRE-137 for tables
   alone. A search for the id will suggest coverage that is elsewhere (table below).
4. **139 and 140, second halves.** "keep bits 1 to 7 zero" and "0 or 1 and no other value" have no test here; rightly,
   since the module only loads and stores the byte. See the table.
5. `a_byte_of_a_slot_is_named_…`: its messages print the kind and not the version, so a failure does not say which of
   the two runs failed.
6. In `the_reserved_bytes_of_…` the comparison `fields(kind, r) == fields(kind, 1)` compares a value with itself for
   `r = 1`. Harmless: the version-1 tables are pinned against typed rows in `a_byte_of_a_slot_is_named_…`.

## Recomputed and found right
- **Known answer (135, 136).** Packed from §3.1, §3.2 and §3.6 in Python, with CRC-32/ISO-HDLC over 128 bytes and bytes
  40 to 43 zero: `0x97B2CDEF`. All 80 pinned bytes are equal to mine, and to the hex in both requirement lines; 48 zero
  bytes follow. Fields: sequence 9; time 1,832,351,400,000,000,000 = 2028-01-24T18:30:00Z; domain 3; code 5; status
  `01`; layout `A0`; amount 10,000 (`1027`); flags `01`; account slot 1 at 64; number 0 at 68. Slots for `A = 2`:
  `auth(0) = 1`, `ledger(0) = 3`. The test's own CRC is a separate bitwise one, not the function under test.
- **48-bit values.** 43 × 99,999,999 = 4,299,999,957 = `D5 CA 4C 00 01 00`; 65,535 × 99,999,999 = `01 1F 09 DB F5 05`,
  below 2^48.
- **LEDGER, `R = 2`** (typed rows against 104 and §4.4): `payments_window` 32, 6 bytes, unsigned; `payment_next` 38, 2;
  `cycle_payments` 48, 8, signed; `past_due` 56, 1. Reserved 28..32, 40..48, 57..64. At `R = 1`: 28..64.
- **STATEMENT, `R = 2`** (105, §4.5): `flags` 41, 1; `minimum_due` 44, 4; `payments` 48, 8, signed. Reserved 42..44,
  56..64. At `R = 1`: 41..64.
- PAYMENT payload (128): `account_slot` 0, 4 bytes; `payment_number` 4, 2 bytes; 58 zero bytes.
- Constants: 65,534; 2,500; 100; bit 0; 1.
- Expected offsets are typed into the test file, never read from the module's tables.

## The ruled fork: `reserved_is_zero()`
Pinned as ruled. `a_ledger_slot_is_laid_out_…` and `a_statement_slot_is_laid_out_…` still run `check_view!` with the
version-1 rows: for each of the 64 bytes alone set to `0x80` the function must be true exactly when a version-1 field
holds that byte. So it must be false for LEDGER bytes 32 to 39 and 48 to 56 and STATEMENT bytes 41 and 44 to 55. The
version-2 tests use `check_accessors!`, which does not call it, and `reserved(kind, 2)` is pinned on its own.

## New tests that already pass
| Test | Judgement |
|---|---|
| `a_rules_version_of_1_or_2_…` | completed range check; fails if 3 is accepted, 2 refused or the order of refusal changes |
| `the_rules_version_changes_no_constant_but_itself` | completed; fails if any slot id or time depended on `R` |
| `the_rules_version_a_run_records_…` | completed getter; can fail; see finding 1 |
| `the_crc_of_the_known_answer_payment_…` | `reseal` of version 1; pinned value, can fail |
| `a_statement_slot_of_version_2_…`, `the_payload_of_a_payment_…` | generated accessors of ordinary widths; typed offsets, can fail |
| `a_posted_balance_below_zero_…` | existing `i64` field; fails if read as unsigned or narrower |
| `the_reserved_bytes_of_…`, `the_constants_of_version_2_…` | completed tables and constants; typed values |

None passes because it cannot fail.

## Existing tests changed (check 9)
| Test | Change | Verdict |
|---|---|---|
| `the_rules_version_is_1` | renamed, checks 1 and 2; `slice().rules_version == 1` moved to `the_slice_defaults_…` | named in `tests-affected.md`; nothing lost |
| `check_view!` | split into `check_accessors!` plus the reserved loop; reads 6 bytes into a `u64` | named; for widths 1, 2, 4 and 8 the same assertions |
| `a_byte_of_a_slot_…`, `a_field_is_found_…` | loop over versions 1 and 2 | tables named; the version-1 pass is the old test |

`the_four_kinds_have_their_codes_…` (`:857`) is untouched and stays the version-1 side; the lane added a twin.

## Both sides of the switch (check 10)
- 127, 129, 070: `from_code`, `classify` and `describe` at `R = 1` are asserted on the same record. Good.
- 104, 105, 137, 138, 126: at `R = 1` the seven new fields are not found and their bytes are reserved. Good.
- 128, 135, 136: the codec takes no `R`; there is no version-1 side to test.
- 132, 139, 140: constants; the `R = 1` side belongs to the lanes in the next table.

## What the partial lines leave out, and who has it
Read from the dispatches and the lines they name.

| Line | Left out here | Where it is |
|---|---|---|
| 008, 124 | refusing a run | `run` (RUN-036, 145, 146, 148), `world-params` (WORLD-305) |
| 070, 129 to 134 | the dead letter, the acceptance | `ops`, by id |
| 125 | whole line | **not `proof-fixtures`, as `wire.md` says**; `proof-compare` has it as PROOF-616 and 649; `ops` has the part per record (OPS-044) |
| 137 | "at all times" | `settle` (TICK-010), `ops` (OPS-040), `proof-check` (INV-013, 035); not by id |
| 138 | 43 payments through the operator and settlement | `ops` (OPS-045), `settle` (TICK-021) |
| 139, 140 | bits 1 to 7; only 0 or 1 | `settle` (STMT-040, 041), `proof-check` (INV-031); not by id |
| **023** | the range of `posted_balance` at `R = 2` and of `confirmed_holds` | **no dispatch.** Follows from INV-001, 002 and 033 for a correct run; nobody is asked to reach the lower end |
| **126** | the range of `payments_window` and `cycle_payments` | **no dispatch.** OPS-045 and TICK-021 stop at 43 payments, far below 65,535 × 99,999,999 |
| **114** | whole line (reworded) | **no dispatch names it** but `wire.md`, which this lane reads as not its own. AUTH-048 (`ops`) and TICK-010, 018 (`settle`) together nearly imply it; `tests/ops/intake.rs:465` cites it from version 1 |

011, 104, 105, 127, 128, 135 and 136 are complete in this lane, as far as the pipeline goes. For 013 see finding 1.
Smallest fix for the three: add 114 to `ops`, and 023 and 126 to `settle` (a slot preset near the bound will do); and
correct the pointer for 125 in `wire.md`.

## Hostile inputs, independence, house rules
- Tried: every status byte with code 5, every `u16` code at version 2, versions 0, 3, 257, 65,537, 65,538, 2^31 and
  `u32::MAX`, amounts -1, `i64::MIN` and `i64::MAX`, number 65,535, more than 48 bits, all 59 offsets of a six-byte load,
  neighbours filled with 00, A5 and FF, and a `SlotRef` whose mask is the six bytes alone.
- Not tried, minor: codes 1 to 4 at an unknown version.
- No files, clock, network, order between tests, floating point, hash maps or real names.

## Where I looked hardest, and what I did not check
Hardest: the known-answer bytes, the six-byte field, the macro split, the dispatches of the other lanes. Not checked: the
quality of other lanes' tests (I only looked up ids in the `ops` worktree); the oracle; no mutant was run, "can it fail"
is by reading.
