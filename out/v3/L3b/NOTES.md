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
| `one_statement_brings_one_fee_that_no_payment_lowers_and_no_purchase_field_shows` | the quiet steps run to hour 95 after the due day, not to hour 118 | the test contradicted its own comment ("up to the close of 28 January") and RULES-STMT: the cycle with `cycle_day` 28 closes at the TICK of 29 January 00:00, hour 96. Found when it first ran against code |

Read and left as they are: the other 33 tests of `fees.rs` (their cited lines SETTLE-072, 074, 075, 091, STMT-088 changed in
wording only: a case reference, "directly after the TICK and the CHECKPOINT", "shall not choose `LATE_FEE_REPEAT`"), `equal_at_2_and_3`
(numbers 0, 1 in order; number 65,535 is rejected, so not accepted), and the version 3 parameter tests of `wire.rs`
(WIRE-008, 141, 142, 144, ENGINE-RUN-202 to 204 unchanged).

`tests/ops/payments.rs`: the tests of the lines for versions 2 and higher run at both versions; names unchanged. In the
engine test one payment is overtaken by one number: version 2 keeps 100,000,499 cents, version 3 takes its cent and leaves 1 owed.

## Tests added after the code, for lines that no test cited

`fees.rs`: ENGINE-RUN-200, RUN-149 (amounts above 65,535), ENGINE-SETTLE-084 and 085 (stop between two fees); `index.rs`: ENGINE-SETTLE-086.

## What `src/proof` needs from later lanes

Nothing there was changed but the version argument. At version 3 the three call sites do this:

| Place | At version 3 | Right? |
|---|---|---|
| `digest.rs:93` (sum of `payments_window`) | not reached: `digest.rs:133` makes these counts at version 2 only | the sum would be right |
| `check.rs:266` | not reached: stands behind `rules_version() == 2` | merely compiles |
| `arrived_payments` (`check.rs`, about 434) | not reached: called when `version_2`, its notes gathered at version 2 only | merely compiles; it counts by the highest number and knows no overtaken payment, so V22 needs the rule of §5.6 |

Places that test `== 2` and so treat version 3 as version 1: `digest.rs:133`, `:332`; `check.rs:169`, `:265`, `:314`, `:588`,
`:650`, `:878`; `report_cmd.rs:108`; `rundir.rs:79`; `kills.rs:304`; `measure/section.rs:290`; `compare/payments/tests.rs:1049`.
In the world, at this branch's base: `world/check.rs:142`, `world/manifest.rs:180`, `:246`, `world/mutate/edit.rs:166`.
At version 3 two fields share bytes 32 to 37; whatever names a field by its byte offset names only `payments_window`.
New in `check`: V24, V25, the reserved bytes 58..60 and 42..44, the fee in V2 and V4.

## Lines left `[ ]`, and why

WIRE-013, 143, ENGINE-RUN-144, 147, 201, 036, 037, 004, 113: a version 3 manifest is written, read and given its identity by the world lane
(at this branch's base `Manifest` puts neither the payments lines nor the amounts of version 3 under the identity); the lines need a test at version 3 after the merge.
STMT-063, 064, 075, 101, 103, 106 to 108: statement as text. INV lines: the checker.

## Result at the head `1f516f54`

- Whole leg (`leg.log`, 06:33 to 06:47, no suspend, clean tree): 2,637 passed, 0 failed, 17 ignored. Base: 2,531, 69, 17.
- By name (`names.py`, `names.txt`): every test green at the base is green; the 69 red ones are green; 37 new names; none gone.
- `git diff 17de83e3 HEAD` is empty for `crates`, `conformance`, `gym/card-year/fixtures`, `gym/card-year/oracle`, `gym/card-year/src/world`; no pinned value was edited.
- Plants (`plants.txt`): 22 defects one at a time against `wire`, `settle`, `ops`. 21 caught at once; 21 (late payments taken at version 2)
  went through, because only a window of 2^43 cents or more, which no stream reaches, shows it. The test of AUTH-051 now has such a window and catches it.
- The first run of the tests against the code found four mistakes in tests: the hour range above, a missing row `payments_owed` in the table of
  `tests/wire.rs` (three tests), and a leg turned into a payment out of turn in `tests/ops/overtaken.rs`. No mistake in the code was found that way but the two calls the source scans refuse (`121a99e0`).

## Not verified

- No comparison with the oracle at version 3; nothing runs `card-year run` at version 3 (no version 3 manifest on this branch).
- Release build, the attack suites, `kill -9` at version 3.
- The clippy or lint state of the branch was not looked at.
- `red-step-B.log` was taken with the binaries of `151f079f`; its two source scans read later sources and say nothing about that commit.

## The four re-spelled mutants, run

Each built alone in a copy of the sources, with P10, P14, P2 and P15 of `tests/proof-compare.rs` (log `mutants-respelled.log`). The program without a mutant
passes all four; KEPT fails all four, 32-BITS only P14, LATE-CLEARS-MARK only P2, NO-PERCENTAGE only P15: each fails the test its entry names,
by a difference from the oracle. The whole suite `card-year attack mutants` was not run.
