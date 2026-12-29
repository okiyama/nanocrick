# L3b: pipeline side of rules version 3 (wire, operators, settlement)

Worktree `/home/julian/Projects/nanocrick-v3-pipe`, branch `cc/v3-pipe`, base `17de83e3`.
Base results by name: `out/v3/L1/card-year-leg.log` (2,531 ok, 69 FAILED), run at `b5b6ad75`; from there to `17de83e3`
only documents and `gym/card-year/README.md` changed (`git diff --stat b5b6ad75 17de83e3 -- . ':!docs'`).

## Decided by the coordinator

1. The signature of engine-design §5.1 (`payments_window(rules_version)`) wins; in `src/proof` only the version argument is added; in `mutants.txt` only fragments that quote a changed line are re-spelled.
2. The four rows of `tests/proof-evidence/mutants.rs` that hold copies of those texts are re-spelled in the same commit.

Both are in one commit together with the signature itself, so that every commit builds.

## Re-spelled fragments (before -> after)

| Entry | Part | Before | After |
|---|---|---|---|
| M-PAY-WINDOW-KEPT | find | `        ledger.set_payments_window(0);` | `        ledger.set_payments_window(0, self.k.rules_version());` |
| M-PAY-WINDOW-32-BITS | find | `ledger.set_payments_window(ledger.payments_window().wrapping_add(rec.primary_value as u64));` | `ledger.set_payments_window(ledger.payments_window(rules_version).wrapping_add(rec.primary_value as u64), rules_version);` |
| | replace | `ledger.set_payments_window(u64::from((ledger.payments_window() as u32).wrapping_add(rec.primary_value as u32)));` | `ledger.set_payments_window(u64::from((ledger.payments_window(rules_version) as u32).wrapping_add(rec.primary_value as u32)), rules_version);` |
| M-PAY-LATE-CLEARS-MARK | find, replace | `        ledger.set_payments_window(0);` | `        ledger.set_payments_window(0, self.k.rules_version());` (the added line `ledger.set_past_due(0);` unchanged) |
| M-PAY-NO-PERCENTAGE | find | `(balance / MINIMUM_PAYMENT_DIVISOR).max(MINIMUM_PAYMENT_FLOOR)` | `(balance / MINIMUM_PAYMENT_DIVISOR + i64::from(late_fee)).max(MINIMUM_PAYMENT_FLOOR)` (replace unchanged: `MINIMUM_PAYMENT_FLOOR`) |

M-PAY-NO-PERCENTAGE at version 2, by reading: the mutated line is `MINIMUM_PAYMENT_FLOOR.min(balance).min(MAX_AMOUNT) as u32`,
the same text as the mutated line at the base, and `late_fee` is 0 below version 3. At version 3 the mutant drops the fee as well.

## Step A: tests changed, and the sentence each rests on

| Test or helper | Change | Why |
|---|---|---|
| `tests/wire.rs` `LEDGER_3`, `a_ledger_slot_of_version_3_…`, `a_byte_of_a_slot_…`, `a_field_is_found_by_name_…`, helper `check_accessors!` | `payments_window` bits 0..43, new row `payments_owed` 43..48, `Field::bits` checked; a writer must leave the other bits | RULES-WIRE-104 and 148 as they stand ("bits 0 to 42 of that integer, whose bits 43 to 47 are `LEDGER.payments_owed`"); engine-design §5.1, `bits` |
| `the_reserved_bytes_of_ledger_and_statement_…` | `payments_owed` is a field at 3 and at no other version | same |
| `tests/settle.rs` `field_of`, `read`, `write` | by version and by bits; the four fields of version 3 typed in | same |
| `tick_at_2_and_3` | versions 2 and 3 compared on copies whose bits 43 to 47 at LEDGER 32 are 0; the table of the test itself still takes its step with all bits | RULES-WIRE-145/146: equal only if no accepted payment "has, when it is applied, a `payment_number` greater than `LEDGER.payment_next`"; ENGINE-OPS-050 excepts a `u48` of 2^43 or more |
| `fees.rs` `with_late_fees` and the random-table test | the version 2 reference step runs on a table with the five bits 0, and the model puts them back | ENGINE-TICK-029, 030, RULES-SETTLE-092 |

Read and left as they are: the other 34 tests of `fees.rs` (their cited lines SETTLE-072, 074, 075, 091, STMT-088 changed in
wording only: a case reference, "directly after the TICK and the CHECKPOINT", "shall not choose `LATE_FEE_REPEAT`"), `equal_at_2_and_3`
(numbers 0, 1 in order; number 65,535 is rejected, so not accepted), and the version 3 parameter tests of `wire.rs`
(WIRE-008, 141, 142, 144, ENGINE-RUN-202 to 204 unchanged).
