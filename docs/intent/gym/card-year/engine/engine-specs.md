# engine — EARS Specs (`NC-GYM-CARD-ENGINE`)

Design: `engine-design.md`. Markers: `[x]` implemented, `[ ]` active gap, `[D]` deferred. A line that names rules versions is `[x]` only when it holds at every one of them; a version that the program does not follow yet is not counted, neither where a line names it nor where it says "or higher". A line that names none covers every version: it is `[x]` when it holds at every version that the program follows (`gym/card-year/README.md`, *Rules that do not exist yet*) and no gap at another version is known, and before the program follows a further version these lines are checked at it. A `[ ]` line may already hold at some of the versions it covers, or lack only its test.

`assemble`, `check_images`, `check_inputs`, `check_limits`, `create_sinks`, `lock_dir`, `start`, `Options::validate`, `Begun`, their types and the trait `Wrappers` are the items of `engine-design.md` §5.1. An error is an engine `NcError`; "refuse with `NAME` (exit code N)" means that the function returns an error with the code name `NAME` and the exit code N, and that the engine does not run. A *start check* is any check of steps 1 to 11 in `engine-design.md` §5.4. A *plain file* is a regular file that is not reached through a symbolic link and has one name. An image is *valid* when `savepoint::validate_bytes` accepts its bytes. The WORLD slot is slot 0.

`run_constants` is an item of `engine-design.md` §5.1 too. `R` is the rules version that the process applies (`rules-design.md` §1), 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 20 or 21: that of the manifest, or 4 where `Options::apply_version` makes it so (`NC-GYM-CARD-ENGINE-RUN-211`). A *successor manifest* is one with `format = 2` (`../world/world-design.md` §6.4), every other is *ordinary*, and `levels` is the run constant of `NC-GYM-CARD-ENGINE-RUN-240`. Rules version 15 is that of `../rules/payments-design.md`, and rules version 16 that of `../rules/second-rate-design.md`, whose run parameter `OFFERS` is not 1 at every lower version. A line that names no value of `R` holds for all nineteen. `PAYMENT` is the record kind with `category_code` 5 in a run with `R` 2 or higher; in a run with `R` = 1 that code names no record kind. `LATE_FEE_FIRST` and `LATE_FEE_REPEAT` are the run parameters of `rules-design.md` §2.1, which a run with `R` 3 or higher takes from the lines `late_fee_first` and `late_fee_repeat` of its manifest. `HOLD_DAYS` is that of `../rules/approval-life-design.md` §3, which a run with `R` 4 or higher takes from the line `hold_days`, and *expire* is used as there in §5. `ADVICE` is the record kind with `category_code` 7, `answer_ms` the field of the authorization legs at payload `16..20`, and *in time* and *late* are used as in `../rules/stand-in-design.md` §2, all three in a run with `R` 6 or higher; the four parameters of stand-in, `STANDIN_TIMER_MS`, `STANDIN_MAX_AMOUNT`, `STANDIN_DAY_SUM` and `STANDIN_DAY_COUNT`, are taken by such a run from the lines of the same names in lower case. `LIMIT_SET` is the record kind with `category_code` 6 in a run with `R` 5 or higher; in a run with a lower `R` that code names no record kind. `REVERSAL` is the record kind with `category_code` 8 in a run with `R` 7 or higher, and *rest* is used as in `../rules/approval-parts-design.md` §2. `REFUND` is the record kind with `category_code` 11 in a run with `R` 9 or higher; in a run with a lower `R` that code names no record kind. `F` is the run parameter of `../rules/refunds-design.md` §3, which a run with `R` 9 or higher takes from the line `refunds_per_account`. The *limit test*, *within the limit* and *refused by the limit* are those of `../rules/mid-year-rule-specs.md`; `request_limit`, `cycle_requests` and `limit_next` are fields of AUTH. `cycles_closed`, `past_due` and `cycle_late_fee` are fields of LEDGER; `late_fee`, `minimum_due` and `due_day` are fields of STATEMENT.

## Operators: declarations

- [x] **NC-GYM-CARD-ENGINE-OPS-001** — Where `R` is 4 or lower, the intake chain shall be `card.edge` at chain index 0, `card.network` at index 1 and `card.issuer` at index 2.
- [x] **NC-GYM-CARD-ENGINE-OPS-002** — Each of the operators `card.edge`, `card.network` and `card.issuer` shall declare ABI version 1, layout `0xA0` and profile `0x8020`.
- [x] **NC-GYM-CARD-ENGINE-OPS-003** — Where `R` is 9 or lower, `card.edge` shall declare `owned_slot_bytes = 0` and `owned_scratch_bytes = 0`.
- [x] **NC-GYM-CARD-ENGINE-OPS-004** — Where `R` is 11 or lower, `card.network` shall declare `owned_slot_bytes = 0x0000_00FF_0000_0000` (slot bytes `32..40`) and, as its only scratch byte, `op_scratch[1]`.
- [x] **NC-GYM-CARD-ENGINE-OPS-005** — Where `R` is 11 or lower, `card.issuer` shall declare `owned_slot_bytes = 0x0000_0000_FFFF_FFFF` (slot bytes `0..32`) and `owned_scratch_bytes = 0`.

## Operators: `card.edge`

- [x] **NC-GYM-CARD-ENGINE-OPS-006** — If a data record fails any application check that `rules-design.md` §3.4 lists for the run's `R`, then `card.edge` shall return `REJECT`.
- [x] **NC-GYM-CARD-ENGINE-OPS-007** — When a data record passes every application check that `rules-design.md` §3.4 lists for the run's `R`, `card.edge` shall return `PASS`.
- [x] **NC-GYM-CARD-ENGINE-OPS-008** — Where `R` is 9 or lower, `card.edge` shall leave every byte of the record and of the addressed slot unchanged, whichever verdict it returns.
- [x] **NC-GYM-CARD-ENGINE-OPS-009** — The verdict of `card.edge` on a record shall be the same for any content of the addressed slot.
- [x] **NC-GYM-CARD-ENGINE-OPS-038** — Where `R` is 1, if a data record has `category_code` 5, then `card.edge` shall return `REJECT`, whatever the rest of the record holds.
- [x] **NC-GYM-CARD-ENGINE-OPS-049** — Where `R` is 2 or higher and lower than 15, if the `domain_id` of a `PAYMENT` is not a LEDGER slot (`1 + A ..= 2A`), then `card.edge` shall return `REJECT`, also when `account_slot + A = domain_id` holds.
- [x] **NC-GYM-CARD-ENGINE-OPS-046** — Where `R` is 2 or higher and lower than 15, if `account_slot + A = domain_id`, evaluated on exact integers, does not hold for a `PAYMENT`, then `card.edge` shall return `REJECT`, also when `domain_id` is less than `A` and when the sum exceeds `2^32 − 1`.

## Operators: `card.network`

- [x] **NC-GYM-CARD-ENGINE-OPS-010** — Where `R` is 5 or lower, when an `AUTH_DECIDE` leg carries the issuer that holds the account it names (`rules-design.md` §2.4), `card.network` shall set `op_scratch[1]` to 1.
- [x] **NC-GYM-CARD-ENGINE-OPS-011** — If an `AUTH_DECIDE` leg carries an issuer other than the one that holds the account it names (`rules-design.md` §2.4), and `NC-GYM-CARD-ENGINE-OPS-430` does not drop it, then `card.network` shall set `op_scratch[1]` to 2.
- [x] **NC-GYM-CARD-ENGINE-OPS-012** — When a record is not an `AUTH_DECIDE` leg, also when its `category_code` names no record kind, `card.network` shall leave `op_scratch[1]` unchanged.
- [x] **NC-GYM-CARD-ENGINE-OPS-013** — Where `R` is 19 or lower, `card.network` shall return `PASS` for every record it receives.
- [x] **NC-GYM-CARD-ENGINE-OPS-014** — Where `R` is 5 or lower, when a data record has a `category_code` other than 5, `card.network` shall leave every byte of the addressed slot unchanged.
- [x] **NC-GYM-CARD-ENGINE-OPS-040** — Where `R` is 1, when a data record has `category_code` 5, `card.network` shall leave every byte of the addressed slot unchanged, also when the operator is called directly and not behind `card.edge`.
- [x] **NC-GYM-CARD-ENGINE-OPS-039** — Where `R` is 2 or higher and lower than 15, when `card.network` receives a `PAYMENT` that passes every application check of `rules-design.md` §3.4, it shall change the addressed LEDGER slot exactly as `rules-design.md` §5.6 prescribes.
- [x] **NC-GYM-CARD-ENGINE-OPS-041** — Where `R` is 2 or higher and lower than 15, the slot bytes `card.network` writes for a `PAYMENT` shall be the same for any content of bytes `0..32` and `40..64` of the addressed slot.
- [x] **NC-GYM-CARD-ENGINE-OPS-045** — Where `R` is 2 or higher and lower than 15, when `card.network` receives 43 `PAYMENT` records of 99,999,999 cents with ascending `payment_number` for one LEDGER slot that was all zero, `LEDGER.payments_window` (bits 0 to 42 of the `u48` at byte 32 where `R` is 3 or higher) shall be 4,299,999,957, a sum above `2^32`.
- [x] **NC-GYM-CARD-ENGINE-OPS-047** — Where `R` is 2 or higher and lower than 15, when `card.network` is called directly with a `PAYMENT` that fails an application check of `rules-design.md` §3.4, it shall return without a panic and with bytes `0..32` and `40..64` of the addressed slot unchanged.
- [x] **NC-GYM-CARD-ENGINE-OPS-051** — Where `R` is 3 or higher and lower than 15, the slot bytes `card.network` writes for a `PAYMENT` shall be a function of bytes 32 to 39 of the addressed slot and of the record alone, so that an operator made anew before the record writes the same as one that has handled every earlier record.
- [x] **NC-GYM-CARD-ENGINE-OPS-052** — Where `R` is 3 or higher and lower than 15, when `card.network` receives a `PAYMENT` with `payment_number` 65,534 for a LEDGER slot that was all zero, it shall return without a panic, in a build with overflow checks as well, and leave `payment_next` (`u16` at byte 38) 65,535 and all five bits of `LEDGER.payments_owed` (bits 43 to 47 of the `u48` at byte 32) at 1.
- [x] **NC-GYM-CARD-ENGINE-OPS-053** — Where `R` is 3 or higher and lower than 15, when `card.network` receives a `PAYMENT` that it takes for a LEDGER slot with `LEDGER.payments_owed` (bits 43 to 47 of the `u48` at byte 32) 31 and `payments_window` (bits 0 to 42 of that `u48`) `2^43 − 1`, `payments_window` shall wrap modulo `2^43` and nothing of the sum shall reach `payments_owed`.
- [x] **NC-GYM-CARD-ENGINE-OPS-054** — Where `R` is 3 or higher and lower than 15, the slot bytes that `card.network` writes for a `PAYMENT` which finds `LEDGER.payments_owed` (bits 43 to 47 of the `u48` at byte 32) 0 and `LEDGER.payment_next` (`u16` at byte 38) equal to its `payment_number` shall leave `payments_owed` 0, so that a stream whose payment numbers come in order with none left out never sets a bit.
- [x] **NC-GYM-CARD-ENGINE-OPS-055** — Where `R` is 4, `card.edge`, `card.network` and `card.issuer` shall write for every record the slot bytes, egress and dead letters that they write at `R` = 3 for the same record and the same slots, whatever `HOLD_DAYS` is.
- [x] **NC-GYM-CARD-ENGINE-OPS-015** — Where `R` is 5 or lower, the value `card.network` writes to `op_scratch[1]` shall be the same for any content of the addressed slot.

## Operators: `card.issuer`

- [x] **NC-GYM-CARD-ENGINE-OPS-016** — Where `R` is 7 or lower, when `card.issuer` receives an `ACCOUNT_OPEN` leg, it shall change the addressed AUTH slot exactly as `rules-design.md` §5.1 prescribes.
- [x] **NC-GYM-CARD-ENGINE-OPS-017** — Where `R` is 4 or lower, when `card.issuer` receives an `AUTH_DECIDE` leg, it shall change the addressed AUTH slot exactly as `rules-design.md` §5.2 and §5.3 prescribe, with the routing test (test 1 of §5.3 there) decided by `op_scratch[1]` as `NC-GYM-CARD-ENGINE-OPS-018` states.
- [x] **NC-GYM-CARD-ENGINE-OPS-018** — Where `R` is 5 or lower, when `card.issuer` takes the credit decision on an `AUTH_DECIDE` leg, it shall treat the routing test (test 1 of `rules-design.md` §5.3) as passed when `op_scratch[1]` is 1 and as failed for any other value of that byte.
- [x] **NC-GYM-CARD-ENGINE-OPS-019** — The slot bytes `card.issuer` writes and the verdict it returns for an `AUTH_DECIDE` leg shall be the same for any value of the payload field `issuer`, given equal `op_scratch[1]`.
- [x] **NC-GYM-CARD-ENGINE-OPS-020** — When `card.issuer` receives an `AUTH_RECORD` leg, it shall change the addressed APPROVAL slot exactly as `rules-design.md` §5.4 prescribes, byte 1 excepted where `R` is 10 or higher.
- [x] **NC-GYM-CARD-ENGINE-OPS-021** — Where `R` is 6 or lower, when `card.issuer` receives a `CLEARING` leg, it shall change the addressed APPROVAL slot exactly as `rules-design.md` §5.5 prescribes.
- [x] **NC-GYM-CARD-ENGINE-OPS-022** — When `card.issuer` enters the code `APPROVED` in the decision log for an `AUTH_DECIDE` leg, it shall return `EMIT` for that leg.
- [x] **NC-GYM-CARD-ENGINE-OPS-023** — When an `AUTH_DECIDE` leg is declined, repeated, below `window_base` or beyond the decision log (`rules-design.md` §5.2), `card.issuer` shall return `DROP` for that leg.
- [x] **NC-GYM-CARD-ENGINE-OPS-024** — `card.issuer` shall return `DROP` for every `ACCOUNT_OPEN`, `AUTH_RECORD` and `CLEARING` leg, whether or not the leg changed its slot.
- [x] **NC-GYM-CARD-ENGINE-OPS-035** — When `card.issuer` receives a data record whose `category_code` names no record kind, it shall return `DROP`.
- [x] **NC-GYM-CARD-ENGINE-OPS-036** — When `card.issuer` receives a data record whose `category_code` names no record kind, it shall leave every byte of the addressed slot unchanged.
- [x] **NC-GYM-CARD-ENGINE-OPS-042** — When `card.issuer` receives a data record with `category_code` 5, it shall return `DROP`, at every `R`.
- [x] **NC-GYM-CARD-ENGINE-OPS-043** — When `card.issuer` receives a data record with `category_code` 5, it shall leave every byte of the addressed slot unchanged, at every `R` lower than 15.
- [x] **NC-GYM-CARD-ENGINE-OPS-025** — Where `R` is 11 or lower, the slot bytes `card.issuer` writes and the verdict it returns shall be the same for any content of bytes `32..64` of the addressed slot.
- [x] **NC-GYM-CARD-ENGINE-OPS-026** — Where `R` is 11 or lower, `card.issuer` shall leave bytes `32..64` of the addressed slot unchanged.

## Operators: obligations of all three

- [x] **NC-GYM-CARD-ENGINE-OPS-027** — The verdict and the writes of `card.edge`, `card.network` and `card.issuer` for a record shall be the same for any value of `OpCtx.epoch_id`.
- [x] **NC-GYM-CARD-ENGINE-OPS-034** — The verdict and the writes of `card.edge`, `card.network` and `card.issuer` for a record shall be the same whichever records the operator instance has handled before.
- [x] **NC-GYM-CARD-ENGINE-OPS-028** — Where `R` is 9 or lower, `card.edge`, `card.network` and `card.issuer` shall leave every byte of a record unchanged, except that `card.network` may write `op_scratch[1]`.
- [x] **NC-GYM-CARD-ENGINE-OPS-044** — The verdict and the writes of `card.edge`, `card.network` and `card.issuer` for a data record whose `category_code` is not 5 shall be the same at `R` = 1, at `R` = 2 and at `R` = 3, given equal other run constants and equal slot content.
- [x] **NC-GYM-CARD-ENGINE-OPS-050** — The verdict and the writes of `card.edge`, `card.network` and `card.issuer` for any data record shall be the same at `R` = 2 and at `R` = 3, whatever the two late fee amounts are, given equal other run constants and equal slot content, but for the writes of `card.network` for a `PAYMENT` that finds `LEDGER.payment_next` (`u16` at byte 38) below its `payment_number`, or the `u48` at byte 32 of its LEDGER slot such that this value, or its sum with the amount, is `2^43` or more; no stream whose payment numbers come in order with none left out brings either about.
- [x] **NC-GYM-CARD-ENGINE-OPS-029** — `card.edge`, `card.network` and `card.issuer` shall not override the default `apply_batch` of the engine's `Operator` trait.
- [x] **NC-GYM-CARD-ENGINE-OPS-030** — `card.edge`, `card.network` and `card.issuer` shall compute every sum, difference and product that they store in a slot field with two's complement wrapping at the width of that field (`NC-GYM-CARD-RULES-WIRE-021`), which for `LEDGER.payments_window` is 48 bits where `R` is 2 and 43 bits where `R` is 3 or higher and lower than 15 (`NC-GYM-CARD-ENGINE-OPS-053`), in debug and release builds alike.
- [x] **NC-GYM-CARD-ENGINE-OPS-037** — `card.edge`, `card.network` and `card.issuer` shall evaluate every comparison and range condition on exact integers, in a width in which no operand or bound can overflow (`NC-GYM-CARD-RULES-WIRE-117`), so that no bound of a condition wraps.
- [x] **NC-GYM-CARD-ENGINE-OPS-033** — `card.edge`, `card.network` and `card.issuer` shall not panic for any slot content and any data record that passes the host checks (`rules-design.md` §3.3), also when the operator is called directly and not behind `card.edge`.
- [x] **NC-GYM-CARD-ENGINE-OPS-031** — `card.edge`, `card.network` and `card.issuer` shall allocate no heap memory while handling a record.
- [x] **NC-GYM-CARD-ENGINE-OPS-032** — While ownership verification is on, a card-year pipeline run over any sequence of records shall report no ownership violation.
- [x] **NC-GYM-CARD-ENGINE-OPS-048** — Where `R` is 2 or higher and lower than 15, when a CHECKPOINT commits after a `PAYMENT` that was taken, with no TICK between the two, the savepoint image shall hold `payments_window`, `payment_next` and, where `R` is 3 or higher, `payments_owed` of the addressed LEDGER slot as `rules-design.md` §5.6 leaves them.

## Operators: `card.limit`, and what version 5 changes in the others

- [ ] **NC-GYM-CARD-ENGINE-OPS-056** — Where `R` is 5 or higher, the intake chain shall be `card.edge` at chain index 0, `card.network` at index 1, `card.limit` at index 2 and `card.issuer` at index 3.
- [ ] **NC-GYM-CARD-ENGINE-OPS-057** — `card.limit` shall declare ABI version 1, layout `0xA0`, profile `0x8020`, `owned_slot_bytes = 0x0000_FF00_0000_0000` (slot bytes `40..48`) and, as its only scratch byte, `op_scratch[2]`.
- [ ] **NC-GYM-CARD-ENGINE-OPS-058** — `card.limit` shall return `PASS` for every record it receives.
- [ ] **NC-GYM-CARD-ENGINE-OPS-059** — When `card.limit` receives a `LIMIT_SET` that passes every application check of `rules-design.md` §3.4, it shall change the addressed AUTH slot exactly as `../rules/mid-year-rule-design.md` §4 prescribes.
- [ ] **NC-GYM-CARD-ENGINE-OPS-060** — When `card.limit` receives an `AUTH_DECIDE` leg, it shall change the addressed AUTH slot exactly as `../rules/mid-year-rule-design.md` §5.2 prescribes, with a `cycle_requests` above `request_limit`, which no stream brings about, treated as one equal to it.
- [ ] **NC-GYM-CARD-ENGINE-OPS-061** — When `card.limit` receives an `AUTH_DECIDE` leg, it shall set `op_scratch[2]` to 1 where the limit test takes the request as within the limit, that of an account without a limit included, and to 2 where it refuses it.
- [ ] **NC-GYM-CARD-ENGINE-OPS-062** — When a record is neither an `AUTH_DECIDE` leg nor, where `R` is 17 or higher, a `LATE_ANSWER`, also when its `category_code` names no record kind, `card.limit` shall leave `op_scratch[2]` unchanged.
- [ ] **NC-GYM-CARD-ENGINE-OPS-063** — When a data record is neither an `AUTH_DECIDE` leg nor a `LIMIT_SET` nor, where `R` is 13 or higher, an `AUTH_RECORD` nor, where it is 18 or higher, an `ACCOUNT_OPEN`, `card.limit` shall leave every byte of the addressed slot unchanged.
- [ ] **NC-GYM-CARD-ENGINE-OPS-064** — When the `domain_id` of a record is not an AUTH slot (`1 ..= A`) and the record not, where `R` is 13 or higher, an `AUTH_RECORD` addressed to an APPROVAL slot, `card.limit` shall leave every byte of the addressed slot unchanged, whatever the `category_code` is and also when the operator is called directly and not behind `card.edge`.
- [ ] **NC-GYM-CARD-ENGINE-OPS-065** — The slot bytes and the scratch byte that `card.limit` writes for a record shall be the same for any content of bytes `0..40` and `48..64` of the addressed slot.
- [ ] **NC-GYM-CARD-ENGINE-OPS-066** — When `card.limit` is called directly with an `AUTH_DECIDE` leg for request number 65,535 that is not below `limit_next`, it shall return without a panic, in a build with overflow checks as well, with `limit_next` 0 and bytes `0..40` and `46..64` of the slot unchanged.
- [ ] **NC-GYM-CARD-ENGINE-OPS-067** — `card.limit` shall meet each of `NC-GYM-CARD-ENGINE-OPS-027`, `-029`, `-030`, `-031`, `-033`, `-034` and `-037` as if the line named it.
- [ ] **NC-GYM-CARD-ENGINE-OPS-068** — `card.limit` shall leave every byte of a record unchanged except `op_scratch[2]`.
- [ ] **NC-GYM-CARD-ENGINE-OPS-069** — Where `R` is 5, when `card.issuer` receives an `AUTH_DECIDE` leg, it shall change bytes `0..32` of the addressed AUTH slot exactly as `rules-design.md` §5.2 and `../rules/mid-year-rule-design.md` §5.3 prescribe, with test 1 of the credit decision decided by `op_scratch[1]` as `NC-GYM-CARD-ENGINE-OPS-018` states and test 3 by `op_scratch[2]` as `NC-GYM-CARD-ENGINE-OPS-070` states.
- [ ] **NC-GYM-CARD-ENGINE-OPS-070** — Where `R` is 5 or higher, when `card.issuer` takes the credit decision on an `AUTH_DECIDE` leg, it shall treat the test whether the request is within the limit as passed when `op_scratch[2]` is 1 and as failed for any other value of that byte.
- [ ] **NC-GYM-CARD-ENGINE-OPS-071** — Where `R` is 5, `card.network` shall write for every record the slot bytes and the scratch byte that it writes at `R` = 4 for the same record and the same slot.
- [ ] **NC-GYM-CARD-ENGINE-OPS-072** — Where `R` is 5 or higher, when `card.issuer` receives a `LIMIT_SET`, it shall return `DROP`.
- [ ] **NC-GYM-CARD-ENGINE-OPS-073** — Where `R` is 5 or higher, when `card.issuer` receives a `LIMIT_SET`, it shall leave every byte of the addressed slot unchanged.
- [ ] **NC-GYM-CARD-ENGINE-OPS-074** — Where `R` is 5 or higher, when a CHECKPOINT commits after a `LIMIT_SET` that set a limit or an `AUTH_DECIDE` leg that was counted, with no TICK between the two, the savepoint image shall hold `request_limit`, `cycle_requests` and `limit_next` of the addressed AUTH slot as `../rules/mid-year-rule-design.md` §4 and §5.2 leave them.
- [ ] **NC-GYM-CARD-ENGINE-OPS-075** — Where `R` is 4 or lower, if a data record has `category_code` 6, then `card.edge` shall return `REJECT`, whatever the rest of the record holds.
- [ ] **NC-GYM-CARD-ENGINE-OPS-076** — Where `R` is 4 or lower, the verdict and the writes of `card.issuer` for a record shall be the same for any value of `op_scratch[2]`.
- [ ] **NC-GYM-CARD-ENGINE-OPS-077** — Where `R` is 5, `card.edge` shall return for every data record with a `category_code` other than 6 the verdict that it returns at `R` = 4.
- [ ] **NC-GYM-CARD-ENGINE-OPS-078** — `card.limit` shall allocate no heap memory while it handles a record.

## Operators: what version 6 changes

- [ ] **NC-GYM-CARD-ENGINE-OPS-079** — Where `R` is 6 to 9, the intake chain shall have the operators, names, order, slot masks and scratch bytes that it has at `R` = 5.
- [ ] **NC-GYM-CARD-ENGINE-OPS-080** — Where `R` is 6 to 11, when an `AUTH_DECIDE` leg carries the issuer that holds the account it names and is in time, `card.network` shall set `op_scratch[1]` to 1.
- [ ] **NC-GYM-CARD-ENGINE-OPS-081** — Where `R` is 6 to 11, when an `AUTH_DECIDE` leg carries the issuer that holds the account it names and is late, `card.network` shall set `op_scratch[1]` to 3 where the network approves it by `../rules/stand-in-design.md` §5.1 and to 4 where the network declines it.
- [ ] **NC-GYM-CARD-ENGINE-OPS-082** — Where `R` is 6 to 11, when `card.network` receives an `AUTH_DECIDE` leg, it shall change bytes `32..40` of the addressed AUTH slot exactly as `../rules/stand-in-design.md` §5.1 prescribes.
- [ ] **NC-GYM-CARD-ENGINE-OPS-083** — Where `R` is 6 to 11, when a data record is neither an `AUTH_DECIDE` leg nor a `PAYMENT`, `card.network` shall leave every byte of the addressed slot unchanged.
- [ ] **NC-GYM-CARD-ENGINE-OPS-084** — Where `R` is 6 to 11, when the `domain_id` of an `AUTH_DECIDE` leg is not an AUTH slot (`1 ..= A`), `card.network` shall leave every byte of the addressed slot unchanged, also when the operator is called directly and not behind `card.edge`.
- [ ] **NC-GYM-CARD-ENGINE-OPS-085** — Where `R` is 6 to 11, the slot bytes and the scratch byte that `card.network` writes for an `AUTH_DECIDE` leg shall be the same for any content of bytes `0..32` and `40..64` of the addressed slot.
- [ ] **NC-GYM-CARD-ENGINE-OPS-086** — Where `R` is 6 or higher, when `card.network` receives an `AUTH_DECIDE` leg for a slot whose `standin_sum` or `standin_count` is above its limit, which no stream brings about, it shall return without a panic, in a build with overflow checks as well, and not approve the request.
- [ ] **NC-GYM-CARD-ENGINE-OPS-087** — Where `R` is 6 or higher, when `card.network` is called directly with an `AUTH_DECIDE` leg for request number 65,535 that is not below `network_next` and that `NC-GYM-CARD-ENGINE-OPS-430` does not drop, it shall return without a panic, in a build with overflow checks as well, with `network_next` 0.
- [ ] **NC-GYM-CARD-ENGINE-OPS-088** — Where `R` is 6 to 11, `card.network` shall write for every record that is not an `AUTH_DECIDE` leg the slot bytes that it writes at `R` = 5 for the same record and the same slot.
- [ ] **NC-GYM-CARD-ENGINE-OPS-089** — Where `R` is 6 to 11, when `card.issuer` receives an `AUTH_DECIDE` leg, it shall change bytes `0..32` of the addressed AUTH slot exactly as `rules-design.md` §5.2 and `../rules/stand-in-design.md` §5.3 prescribe, with who answered decided by `op_scratch[1]` as `NC-GYM-CARD-ENGINE-OPS-090` states and the limit by `op_scratch[2]` as `NC-GYM-CARD-ENGINE-OPS-070` states.
- [ ] **NC-GYM-CARD-ENGINE-OPS-090** — Where `R` is 6 to 11, when `card.issuer` receives an `AUTH_DECIDE` leg that it logs, it shall log its own credit decision where `op_scratch[1]` is 1, code 6 where it is 3, code 7 where it is 4, and code 4 for any other value of that byte.
- [ ] **NC-GYM-CARD-ENGINE-OPS-091** — Where `R` is 6 or higher, when `card.issuer` enters code 6 in the decision log for an `AUTH_DECIDE` leg, it shall return `EMIT` for that leg.
- [ ] **NC-GYM-CARD-ENGINE-OPS-092** — Where `R` is 6 to 16, when `card.issuer` receives an `ADVICE`, it shall change the addressed APPROVAL slot exactly as `../rules/stand-in-design.md` §5.4 prescribes.
- [ ] **NC-GYM-CARD-ENGINE-OPS-093** — Where `R` is 6 or higher, when `card.issuer` receives an `ADVICE`, it shall return `DROP`, whether or not the record changed its slot.
- [ ] **NC-GYM-CARD-ENGINE-OPS-094** — Where `R` is 6 or higher, the slot bytes that `card.issuer` writes and the verdict it returns for an `AUTH_DECIDE` leg shall be the same for any value of `answer_ms`, given equal `op_scratch[1]` and `op_scratch[2]`.
- [ ] **NC-GYM-CARD-ENGINE-OPS-095** — Where `R` is 6 to 16, `card.limit` shall write for every record the slot bytes and the scratch byte that it writes at `R` = 5 for the same record and the same slot, whatever `op_scratch[1]` holds.
- [ ] **NC-GYM-CARD-ENGINE-OPS-096** — Where `R` is 6, `card.edge` shall return for every data record other than one with `category_code` 7 and an authorization leg with an `answer_ms` other than 0 the verdict that it returns at `R` = 5.
- [ ] **NC-GYM-CARD-ENGINE-OPS-097** — Where `R` is 5 or lower, if a data record has `category_code` 7, then `card.edge` shall return `REJECT`, whatever the rest of the record holds.
- [ ] **NC-GYM-CARD-ENGINE-OPS-098** — Where `R` is 6 to 16, when a CHECKPOINT commits after an `AUTH_DECIDE` leg that the network answered, with no TICK between the two, the savepoint image shall hold `standin_sum`, `network_next` and `standin_count` of the addressed AUTH slot as `../rules/stand-in-design.md` §5.1 leaves them.
- [ ] **NC-GYM-CARD-ENGINE-OPS-099** — Where `R` is 6 or higher, when a run is resumed from an image in which `standin_count` of an account is above 0, `card.network` shall answer the next late request of that account as an uninterrupted run does.

## Settlement: effect of a TICK

- [x] **NC-GYM-CARD-ENGINE-TICK-001** — Where `R` is 3 or lower, when the runtime calls `Settlement` with a TICK that is effective (`rules-design.md` §6.1), `Settlement` shall leave the slot table exactly as `rules-design.md` §6.1 to §6.6 prescribe for the TICK's `timestamp_ns` and the run constants, `R` and, where `R` is 3, the two late fee amounts among them.
- [x] **NC-GYM-CARD-ENGINE-TICK-002** — When the runtime calls `Settlement` with a TICK that is not effective (`rules-design.md` §6.1), `Settlement` shall change slot 0 as that section prescribes for an ignored TICK.
- [x] **NC-GYM-CARD-ENGINE-TICK-003** — When the runtime calls `Settlement` with a TICK that is not effective (`rules-design.md` §6.1), `Settlement` shall leave every slot other than slot 0 unchanged, but for what `NC-GYM-CARD-ENGINE-TICK-051` states for a run whose constant `levels` is true.
- [x] **NC-GYM-CARD-ENGINE-TICK-004** — If the WORLD slot holds a non-zero `run_tag` other than the run's `RUN_TAG` when a TICK is handled, then `Settlement` shall overwrite it with `RUN_TAG` and handle the TICK as if it had held `RUN_TAG`, but for what `NC-GYM-CARD-ENGINE-TICK-051` states for a run whose constant `levels` is true.
- [x] **NC-GYM-CARD-ENGINE-TICK-005** — At an effective TICK, `Settlement` shall confirm and post every approval whose slot bytes make it due under `rules-design.md` §6.3, also when no record of the running process has addressed that approval; for a `Settlement` made by `assemble`, where since its last effective TICK only the operators, on records of its source, have changed the table.
- [x] **NC-GYM-CARD-ENGINE-TICK-020** — Where `R` is 2 or higher and lower than 15, at an effective TICK, `Settlement` shall credit the `LEDGER.payments_window` (bits 0 to 42 of the `u48` at byte 32 where `R` is 3 or higher) of every account as `rules-design.md` §6.5 prescribes, also when no record of the running process has addressed that LEDGER slot.
- [x] **NC-GYM-CARD-ENGINE-TICK-021** — Where `R` is 2 or higher and lower than 15, when `LEDGER.payments_window` (bits 0 to 42 of the `u48` at byte 32 where `R` is 3 or higher) of an account is 4,299,999,957 (above `2^32`) at an effective TICK, `Settlement` shall credit the account with that whole amount.
- [x] **NC-GYM-CARD-ENGINE-TICK-022** — Where `R` is 2 to 7, when a table that no stream produces makes one closed day `d` both the `due_day` of an open account's last statement and, by `dom(d) = cycle_day`, the day of its next cycle close, with `cycles_closed` 1, `C` at least 2, `minimum_due` 2,500 on that statement, and `cycle_payments`, `payments_window` and `past_due` 0, `Settlement` shall, at an effective TICK that closes day `d` alone, set `flags` of the new statement to 1 (`PAST_DUE`), because the due test of a day comes before its cycle close.
- [x] **NC-GYM-CARD-ENGINE-TICK-023** — Where `R` is 2 or higher and lower than 15, when an effective TICK closes the `due_day` of an account's last statement, `minimum_due` of that statement is 2,500, `cycle_payments` is 4,294,967,296 (`2^32`) and `past_due` is 0, `Settlement` shall leave `past_due` at 0.

## Settlement: determinism

- [x] **NC-GYM-CARD-ENGINE-TICK-006** — The slot table `Settlement` leaves after a TICK shall be the same for any `tick_id`, given equal `timestamp_ns` and an equal table before the call.
- [x] **NC-GYM-CARD-ENGINE-TICK-007** — A newly constructed `Settlement` and one that has handled earlier TICKs shall leave equal tables, given the same manifest, the same TICK and equal tables before the call; for a `Settlement` made by `assemble`, where since its last effective TICK only the operators, on records of its source, have changed the table.
- [x] **NC-GYM-CARD-ENGINE-TICK-008** — `Settlement` shall read no clock.
- [x] **NC-GYM-CARD-ENGINE-TICK-009** — `Settlement` shall perform no file, network or terminal I/O.

## Settlement: bounds

- [x] **NC-GYM-CARD-ENGINE-TICK-010** — Where `R` is 1, `Settlement` shall change no byte outside bytes `0..32` of the WORLD slot, bytes `2..4`, `8..24` and `28..32` of AUTH slots, bytes `0..28` of LEDGER slots, bytes `0..41` of STATEMENT slots, and bytes `48..51` and `52..64` of APPROVAL slots.
- [x] **NC-GYM-CARD-ENGINE-TICK-018** — Where `R` is 2, `Settlement` shall change no byte outside bytes `0..32` of the WORLD slot, bytes `2..4`, `8..24` and `28..32` of AUTH slots, bytes `0..28`, `32..38` and `48..57` of LEDGER slots, bytes `0..42` and `44..56` of STATEMENT slots, and bytes `48..51` and `52..64` of APPROVAL slots.
- [x] **NC-GYM-CARD-ENGINE-TICK-019** — Where `R` is 1, the bytes `Settlement` writes at a TICK shall be the same for any content of bytes `28..64` of LEDGER slots and bytes `41..64` of STATEMENT slots.
- [x] **NC-GYM-CARD-ENGINE-TICK-024** — Where `R` is 3 or 4, `Settlement` shall change no byte outside bytes `0..32` of the WORLD slot, bytes `2..4`, `8..24` and `28..32` of AUTH slots, bytes `0..28`, `32..38`, `48..57` and `58..60` of LEDGER slots, bytes `0..56` of STATEMENT slots, and bytes `48..51` and `52..64` of APPROVAL slots.
- [x] **NC-GYM-CARD-ENGINE-TICK-025** — Where `R` is 2, the bytes `Settlement` writes at a TICK shall be the same for any content of bytes `58..60` of LEDGER slots and bytes `42..44` of STATEMENT slots.
- [x] **NC-GYM-CARD-ENGINE-TICK-026** — Where `R` is 3 to 8, when a table that no stream produces makes one closed day `d` both the `due_day` of an open account's last statement and, by `dom(d) = cycle_day`, the day of its next cycle close, with `cycles_closed` 1, `C` at least 2, `minimum_due` 2,500 and `late_fee` 0 on that statement, `cycle_payments`, `payments_window`, `past_due` and `cycle_late_fee` 0, and `LATE_FEE_FIRST` 2,000, `Settlement` shall, at an effective TICK that closes day `d` alone, set `late_fee` of the new statement to 2,000, because the late fee of a day comes before its cycle close.
- [x] **NC-GYM-CARD-ENGINE-TICK-027** — Where `R` is 3 to 8, when a due test fails for an account that has no `late_fee` other than 0 on any statement, `Settlement` shall set its `cycle_late_fee` to 3,000 where the last statement's `minimum_due` is 65,536 and `LATE_FEE_FIRST` is 3,000, and to 65,535 where that `minimum_due` is 65,536 or 4,294,967,295 and `LATE_FEE_FIRST` is 65,535.
- [x] **NC-GYM-CARD-ENGINE-TICK-028** — Where `R` is 3 to 7, when a cycle closes for an account whose `posted_balance` is 10,000,000 and whose `cycle_late_fee` is 3,000, so that the statement has a new balance of 10,000,000 cents with a fee of 3,000 on it, `Settlement` shall set the statement's `minimum_due` to 103,000.
- [x] **NC-GYM-CARD-ENGINE-TICK-029** — Where `R` is 3 or higher and lower than 15, when `LEDGER.payments_window` (bits 0 to 42 of the `u48` at byte 32) of an account is 1,000 and `LEDGER.payments_owed` (bits 43 to 47 of the same `u48`) is any value of `0 ..= 31` at an effective TICK, `Settlement` shall credit the account with 1,000 cents.
- [x] **NC-GYM-CARD-ENGINE-TICK-030** — Where `R` is 3 or higher and lower than 15, when a TICK is handled, effective or ignored, `Settlement` shall leave `LEDGER.payments_owed` (bits 43 to 47 of the `u48` at byte 32) of every LEDGER slot unchanged, also where `payments_window` is 0 and where the step closes a cycle.
- [x] **NC-GYM-CARD-ENGINE-TICK-031** — Where `R` is 4 or 5, when the runtime calls `Settlement` with an effective TICK, `Settlement` shall leave the slot table exactly as `rules-design.md` §6 together with `../rules/approval-life-design.md` §5 and with the design documents of the later versions up to `R` prescribe for the TICK's `timestamp_ns` and the run constants, `HOLD_DAYS` included, bytes `42..44` of AUTH slots excepted where `R` is 5; for a `Settlement` made by `assemble`, where since its last effective TICK only the operators, on records of its source, have changed the table.
- [x] **NC-GYM-CARD-ENGINE-TICK-032** — Where `R` is 4 or higher, at an effective TICK that closes a day, `Settlement` shall expire every approval that is due to expire, also when no record of the running process has addressed a slot of its account.
- [x] **NC-GYM-CARD-ENGINE-TICK-033** — Where `R` is 4 to 12, when `APPROVAL.settled_s` (`u32` at byte 60) of an open approval is greater than the stored second of an effective TICK that closes a day, `Settlement` shall return without a panic, in a build with overflow checks as well, and not expire the approval.
- [x] **NC-GYM-CARD-ENGINE-TICK-034** — Where `R` is 3 or lower, `Settlement` shall set `APPROVAL.state` (`u8` at byte 48) of no approval to 4, whatever the age of its hold.
- [x] **NC-GYM-CARD-ENGINE-TICK-011** — If any account's AUTH slot does not satisfy `window_base <= window_next <= N` at an effective TICK, then `Settlement` shall panic, in debug and release builds alike.
- [x] **NC-GYM-CARD-ENGINE-TICK-012** — If, at an effective TICK, `cycles_closed` of any account exceeds `C`, then `Settlement` shall panic before it writes any byte, in debug and release builds alike.
- [x] **NC-GYM-CARD-ENGINE-TICK-014** — When `Settlement` panics on a TICK, every byte of the slot table shall be as it was before the call, except on the second check of `NC-GYM-CARD-ENGINE-SETTLE-076` and on the one of `NC-GYM-CARD-ENGINE-SETTLE-194`.
- [x] **NC-GYM-CARD-ENGINE-TICK-015** — `Settlement` shall not panic for any content of the slot table and any TICK, at every `R`, except on the bounds of `NC-GYM-CARD-ENGINE-TICK-011` and `NC-GYM-CARD-ENGINE-TICK-012` and, in a build with debug assertions, on the two checks of `NC-GYM-CARD-ENGINE-SETTLE-076` and on those of `NC-GYM-CARD-ENGINE-SETTLE-194` and `NC-GYM-CARD-ENGINE-SETTLE-197`.
- [x] **NC-GYM-CARD-ENGINE-TICK-016** — `Settlement` shall compute every sum and difference that it stores in a slot field with two's complement wrapping at the width of that field (`NC-GYM-CARD-RULES-WIRE-021`), in debug and release builds alike.
- [x] **NC-GYM-CARD-ENGINE-TICK-017** — `Settlement` shall evaluate every comparison and range condition on exact integers, in a width in which no operand or bound can overflow (`NC-GYM-CARD-RULES-WIRE-117`), so that `window_base + 16` with `AUTH.window_base` (`u16` at byte 2) = 65,530 is 65,546 and selects no request number below it.
- [x] **NC-GYM-CARD-ENGINE-TICK-013** — `Settlement` shall allocate no heap memory while handling a TICK that does not end in a panic.

## Settlement: what version 5 adds

- [ ] **NC-GYM-CARD-ENGINE-TICK-035** — Where `R` is 5 or higher, when a cycle closes for an account (`rules-design.md` §6.4) at an effective TICK, `Settlement` shall set `cycle_requests` (bytes `42..44`) of the account's AUTH slot to 0, also when no record of the running process has addressed that slot.
- [ ] **NC-GYM-CARD-ENGINE-TICK-036** — Where `R` is 5, `Settlement` shall change no byte outside those that `NC-GYM-CARD-ENGINE-TICK-024` names for `R` = 4 and bytes `42..44` of AUTH slots.
- [ ] **NC-GYM-CARD-ENGINE-TICK-037** — The bytes that `Settlement` writes at a TICK shall be the same for any content of bytes `40..46` of AUTH slots at every `R`, and where `R` is 17 or lower for any content of bytes `46..48` of them as well.
- [ ] **NC-GYM-CARD-ENGINE-TICK-038** — Where `R` is 5, when the runtime calls `Settlement` with an effective TICK, `Settlement` shall leave every byte of the slot table other than bytes `42..44` of AUTH slots as it leaves it at `R` = 4 for the same table, the same TICK and equal other run constants.

## Settlement: what version 6 adds

- [ ] **NC-GYM-CARD-ENGINE-TICK-039** — Where `R` is 6 or 7, when the runtime calls `Settlement` with an effective TICK, `Settlement` shall leave the slot table exactly as `rules-design.md` §6 together with `../rules/approval-life-design.md` §5, `../rules/mid-year-rule-design.md` §6, `../rules/stand-in-design.md` §6 and, where `R` is 7, `../rules/approval-parts-design.md` §7 prescribe for the TICK's `timestamp_ns` and the run constants; for a `Settlement` made by `assemble`, where since its last effective TICK only the operators, on records of its source, have changed the table.
- [ ] **NC-GYM-CARD-ENGINE-TICK-040** — Where `R` is 6 to 16, when an effective TICK closes at least one day, `Settlement` shall set `standin_sum` (bytes `32..36`) and `standin_count` (byte 38) of every AUTH slot to 0, also when no record of the running process has addressed that slot and when the account is not open.
- [ ] **NC-GYM-CARD-ENGINE-TICK-041** — Where `R` is 6 or higher, when an effective TICK closes no day, `Settlement` shall leave bytes `32..40` of every AUTH slot unchanged, but for bytes `36..38` at the TICK that `NC-GYM-CARD-ENGINE-TICK-051` names.
- [ ] **NC-GYM-CARD-ENGINE-TICK-042** — Where `R` is 6 to 19, `Settlement` shall leave `network_next` (bytes `36..38`) and byte 39 of every AUTH slot unchanged at every TICK, but for bytes `36..38` at the TICK that `NC-GYM-CARD-ENGINE-TICK-051` names.
- [ ] **NC-GYM-CARD-ENGINE-TICK-043** — Where `R` is 6 or 7, `Settlement` shall change no byte outside those that `NC-GYM-CARD-ENGINE-TICK-024` names for `R` = 4, bytes `42..44` of AUTH slots and, of those slots too, bytes `32..36` and 38 and, at the TICK that `NC-GYM-CARD-ENGINE-TICK-051` names, `36..38`.
- [ ] **NC-GYM-CARD-ENGINE-TICK-044** — Where `R` is 6 to 16, the bytes that `Settlement` writes at a TICK shall be the same for any content of bytes `32..40` of AUTH slots.
- [ ] **NC-GYM-CARD-ENGINE-TICK-045** — Where `R` is 6, when the table holds no approval with `response` 6 and no 6 in a decision log, `Settlement` shall leave after an effective TICK every byte of the slot table other than bytes `32..36` and 38 of AUTH slots and, at the TICK that `NC-GYM-CARD-ENGINE-TICK-051` names, `36..38` as it leaves it at `R` = 5 for the same table, the same TICK and equal other run constants.

## Settlement: a year that changed from version 5 to 6

- [ ] **NC-GYM-CARD-ENGINE-TICK-051** — Where the run constant `levels` is true, when `Settlement` handles a TICK, effective or not, and `run_tag` of the WORLD slot is not `RUN_TAG` before the call, it shall set `network_next` (bytes `36..38`) of the AUTH slot of every account, open or not, to that slot's `window_next` (bytes `4..6`).
- [ ] **NC-GYM-CARD-ENGINE-TICK-052** — Where the run constant `levels` is true, when `Settlement` handles a TICK and `run_tag` of the WORLD slot is `RUN_TAG` before the call, it shall leave bytes `36..38` of every AUTH slot unchanged.
- [ ] **NC-GYM-CARD-ENGINE-TICK-053** — Where the run constant `levels` is false, when `Settlement` handles a TICK, it shall leave bytes `36..38` of every AUTH slot unchanged, whatever `run_tag` the WORLD slot holds.
- [ ] **NC-GYM-CARD-ENGINE-TICK-054** — When `Settlement` panics on a TICK at which `NC-GYM-CARD-ENGINE-TICK-051` applies, for a bound of `NC-GYM-CARD-ENGINE-TICK-011` or `NC-GYM-CARD-ENGINE-TICK-012`, bytes `36..38` of every AUTH slot and `run_tag` shall be as they were before the call.
- [ ] **NC-GYM-CARD-ENGINE-TICK-055** — Where the run constant `levels` is true, when a run is resumed from any image that its second part committed or from the image of `E`, `Settlement` shall leave after each TICK bytes `36..38` of every AUTH slot as an uninterrupted run leaves them.

## Settlement: which approvals a step visits

`Settlement::new` makes a handler without a source; `assemble` makes one with the source it is given. A slot is *noted* when a `pull` of that source returned a record with `category_code` 3 or 4, or where `R` is 6 or higher 7, whose `domain_id` is that APPROVAL slot. Where `R` is 7 or higher, `NC-GYM-CARD-ENGINE-SETTLE-111` adds a `category_code` and `NC-GYM-CARD-ENGINE-SETTLE-112` says which approvals are *due*, and where it is 13 or higher `NC-GYM-CARD-ENGINE-SETTLE-192`. Where it is lower, an approval is *due* when, after the window close of the step, the confirm rule or the post rule of `rules-design.md` §6.3 applies to it. A *full scan* visits each of the `A × N` approvals once. The look for holds at their end (`engine-design.md` §4.1), which a step that closes a day makes where `R` is 4 or higher, is no visit.

- [x] **NC-GYM-CARD-ENGINE-SETTLE-070** — Where `R` is 12 or lower, when a `Settlement` made by `assemble` settles an effective TICK and no line of this section demands a full scan, it shall visit exactly the approvals with a request number in `window_base .. window_next` of their account before the step and those noted since the `pull` that brought the previous effective TICK, that `pull` included, each once.
- [x] **NC-GYM-CARD-ENGINE-SETTLE-071** — After every TICK, a `Settlement` made by `assemble` shall leave the table that one made by `Settlement::new` leaves, given the same ingress, for any partition, batch size and ring capacity.
- [x] **NC-GYM-CARD-ENGINE-SETTLE-072** — At the first effective TICK of a run, fresh or resumed from a savepoint image, `Settlement` shall make a full scan.
- [x] **NC-GYM-CARD-ENGINE-SETTLE-073** — `Settlement` made by `Settlement::new` shall make a full scan at every effective TICK.
- [x] **NC-GYM-CARD-ENGINE-SETTLE-074** — When a `pull` returned a slot to note while 65,536 noted slots were held, `Settlement` shall make a full scan at each effective TICK up to and including the first one that stands in a later `pull`.
- [x] **NC-GYM-CARD-ENGINE-SETTLE-075** — When an approval is still due after a settlement step, `Settlement` shall make a full scan at the next effective TICK.
- [x] **NC-GYM-CARD-ENGINE-SETTLE-076** — Where `R` is 12 or lower, in a build with debug assertions, at an effective TICK that `Settlement` settles without a full scan: first, if an approval is due whose number is not in its account's window and whose slot is not among the noted ones, then `Settlement` shall panic before it writes any byte; second, if at the end of the step an approval is due by the confirm rule, or by the post rule with a `clearing_amount` other than 0, then `Settlement` shall panic within that step. Either message shall hold the slot and the TICK's `timestamp_ns`.
- [x] **NC-GYM-CARD-ENGINE-SETTLE-077** — When a TICK is not effective, `Settlement` shall keep every noted slot for the next effective TICK.
- [x] **NC-GYM-CARD-ENGINE-SETTLE-078** — Where `R` is 20 or lower, the source that `assemble` puts around the caller's shall return the records, counts, errors and sidecar offsets of the caller's source unchanged, and pass on every `seek` and `restore_sidecar`.
- [x] **NC-GYM-CARD-ENGINE-SETTLE-079** — Noting slots and finding the approvals to visit shall allocate no heap memory after `assemble` has returned.

## Settlement: what a late fee reads

A due test *fails* when it sets `past_due` (`rules-design.md` §6.5). `v` is the account's `cycles_closed` at that moment.

- [x] **NC-GYM-CARD-ENGINE-SETTLE-080** — Where `R` is 3 or higher, when a due test of an account fails, the late fee that `Settlement` charges shall be the same for any content of the `late_fee` fields of the account's statements with a cycle index below `v − 6`, that of statement `v − 7` at a `v` of 7 or more included.
- [x] **NC-GYM-CARD-ENGINE-SETTLE-081** — Where `R` is 3 or higher, when a due test of an account fails, the late fee that `Settlement` charges shall be the same for any content of the statements of other accounts.
- [x] **NC-GYM-CARD-ENGINE-SETTLE-082** — Where `R` is 3 or higher, when a due test of an account fails, the late fee that `Settlement` charges shall be the same for any content of the account's statements with a cycle index of `v` or above, which are not yet cut.
- [x] **NC-GYM-CARD-ENGINE-SETTLE-083** — Where `R` is 3 or higher and lower than 15, when a due test of an account passes in a step that closes no cycle of it, the bytes that `Settlement` writes into the account's LEDGER and AUTH slots shall be the same for any content of the account's statements but the last one.
- [x] **NC-GYM-CARD-ENGINE-SETTLE-084** — Where `R` is 3 or higher, when a due test of an account fails, `Settlement` shall charge the late fee of `rules-design.md` §6.6 also when no record of the running process has addressed a slot of that account.
- [x] **NC-GYM-CARD-ENGINE-SETTLE-085** — Where `R` is 3 or higher, when a run is resumed from a savepoint image committed between a late fee and a later failed due test of the same account, `Settlement` shall charge for the later one the late fee that an uninterrupted run charges, also when the later test comes within six cycles of the fee, `LATE_FEE_FIRST` and `LATE_FEE_REPEAT` differ and the minimum missed is above both.
- [x] **NC-GYM-CARD-ENGINE-SETTLE-086** — Where `R` is 3, 4 or 5, an effective TICK shall make `Settlement` visit exactly the approvals that it visits at `R` = 2, given the same ingress records.
- [x] **NC-GYM-CARD-ENGINE-SETTLE-087** — Where `R` is 4 to 12, in a build without debug assertions, when an approval that the confirm or the post rule would change lies outside the request numbers `window_base ..= window_next − 1` of its account and has not been noted by the running process, a step that closes a day without a full scan shall neither confirm, post nor expire it, also when it is open and its term is over.
- [x] **NC-GYM-CARD-ENGINE-SETTLE-088** — Where `R` is 4 or higher, when a run is resumed from a savepoint image committed between the step that confirmed an approval and the step that expires it, `Settlement` shall expire it at the step at which an uninterrupted run does, with the same table after that step.
- [ ] **NC-GYM-CARD-ENGINE-SETTLE-089** — Where `R` is 6 or higher, the source that `assemble` puts around the caller's shall note the slot of a record with `category_code` 7 whose `domain_id` is an APPROVAL slot as it notes that of an `AUTH_RECORD` or `CLEARING`.
- [ ] **NC-GYM-CARD-ENGINE-SETTLE-090** — Where `R` is 6 to 16, when an `ADVICE` arrives windows after the request number of its approval has left the window of its account, and the approval is still `PENDING`, a `Settlement` made by `assemble` shall confirm the approval at the step that ends the window of the `ADVICE`, without a full scan.
- [ ] **NC-GYM-CARD-ENGINE-SETTLE-091** — Where `R` is 6 or higher, an approval with `response` 6 that has its `AUTH_RECORD` leg, no `ADVICE` (where `R` is 17 or higher, none that set bit 2 of `legs`) and no clearing that is still to be posted shall not count as due for `NC-GYM-CARD-ENGINE-SETTLE-075` and `NC-GYM-CARD-ENGINE-SETTLE-076` and, where `R` is 13 or higher, `NC-GYM-CARD-ENGINE-SETTLE-194`.
- [ ] **NC-GYM-CARD-ENGINE-SETTLE-092** — Where `R` is 6 or higher, when a run is resumed from a savepoint image committed between a stand-in approval and its `ADVICE`, `Settlement` shall place the hold at the step at which an uninterrupted run does, with the same table after that step.

## The rules version of a run

- [x] **NC-GYM-CARD-ENGINE-RUN-143** — Where `Options::apply_version` is `None`, `assemble` shall give the operators and `Settlement` as `R` the value of the line `rules_version` of the `Manifest` it is given.
- [x] **NC-GYM-CARD-ENGINE-RUN-144** — When the rules version in `ingress.manifest` is 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 20 or 21, `Options::apply_version` is `None` and no start check fails, `start` shall run the stream with that version as `R`.
- [x] **NC-GYM-CARD-ENGINE-RUN-145** — If `assemble` is given a `Manifest` whose rules version is none of 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 20 and 21, then it shall return `CARD-E-MANIFEST` (exit code 65) without calling the tick function, also when the options hold a partition that the engine would refuse.
- [x] **NC-GYM-CARD-ENGINE-RUN-146** — If `run_constants` is given a `Manifest` whose rules version is none of 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 20 and 21, then it shall return `CARD-E-MANIFEST` (exit code 65).
- [x] **NC-GYM-CARD-ENGINE-RUN-149** — If `run_constants` is given a `Manifest` with a run parameter or a derived `slot_count` that `rules-design.md` §2 does not accept, then it shall return `CARD-E-MANIFEST` (exit code 65).
- [x] **NC-GYM-CARD-ENGINE-RUN-147** — If a valid savepoint image was committed after settlement handled a TICK in a run of the same `ingress.bin` whose manifest differs from the given one only in the line `rules_version`, in the lines that only one of the two versions has and in the line `identity` (`world-design.md` §6.1), then `check_images` shall refuse with `CARD-E-IMAGE-FOREIGN` (exit code 65).
- [x] **NC-GYM-CARD-ENGINE-RUN-148** — If `check_images` is given a `Manifest` whose rules version is none of 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 20 and 21, then it shall refuse with `CARD-E-MANIFEST` (exit code 65), whether or not a savepoint image file exists.
- [x] **NC-GYM-CARD-ENGINE-RUN-200** — Where `R` is 3 or higher, `assemble` shall give `Settlement` as `LATE_FEE_FIRST` and `LATE_FEE_REPEAT` the values of the lines `late_fee_first` and `late_fee_repeat` of the `Manifest` it is given, also when the two differ.
- [x] **NC-GYM-CARD-ENGINE-RUN-201** — If a valid savepoint image was committed after settlement handled a TICK in a run of the same `ingress.bin` whose manifest has rules version 3 or higher and differs from the given one only in the line `late_fee_first` or `late_fee_repeat` and in the line `identity`, then `check_images` shall refuse with `CARD-E-IMAGE-FOREIGN` (exit code 65).
- [x] **NC-GYM-CARD-ENGINE-RUN-202** — If `RunConstants::new` is given parameters with `R` 3 or higher and a `late_fee_first` or `late_fee_repeat` above 65,535, then it shall refuse them, naming the parameter `LATE_FEE_FIRST` or `LATE_FEE_REPEAT`; the refusal of `R` and of every parameter before it in the order of `engine-design.md` §5.1 comes first, that of `LATE_FEE_FIRST` before that of `LATE_FEE_REPEAT`, and both before those of `RUN_TAG` and `slot_count`.
- [x] **NC-GYM-CARD-ENGINE-RUN-203** — Where `R` is 1 or 2, `RunConstants::new` shall accept parameters with any values of `late_fee_first` and `late_fee_repeat`, those above 65,535 included, when it would accept them with 0 in both.
- [x] **NC-GYM-CARD-ENGINE-RUN-204** — Where `R` is 1 or 2, `RunConstants::late_fees` shall return `None`, whatever values the parameters hold.
- [x] **NC-GYM-CARD-ENGINE-RUN-205** — Where `R` is 4 or higher, `assemble` shall give `Settlement` as `HOLD_DAYS` the value of the line `hold_days` of the `Manifest` it is given.
- [x] **NC-GYM-CARD-ENGINE-RUN-206** — If a valid savepoint image was committed after settlement handled a TICK in a run of the same `ingress.bin` whose manifest has rules version 4 or higher and differs from the given one only in the line `hold_days` and in the line `identity`, then `check_images` shall refuse with `CARD-E-IMAGE-FOREIGN` (exit code 65).
- [x] **NC-GYM-CARD-ENGINE-RUN-207** — Where the rules version of the given parameters is 4 or higher, if `hold_days` lies outside `1 ..= 3,660` and `A`, `START_DAY`, `DAYS`, `N`, `I`, `R`, `LATE_FEE_FIRST` and `LATE_FEE_REPEAT` are accepted, then `RunConstants::new` shall return an error that names `HOLD_DAYS`, also when `RUN_TAG` is 0.
- [x] **NC-GYM-CARD-ENGINE-RUN-208** — Where the rules version of the given parameters is 3 or lower, `RunConstants::new` shall refuse no value of `hold_days`.
- [x] **NC-GYM-CARD-ENGINE-RUN-209** — Where the rules version of the given parameters is 3 or lower, `RunConstants::hold_days` shall return `None`, and where it is 4 or higher the given number of days.

## A process that applies the version before

- [ ] **NC-GYM-CARD-ENGINE-RUN-210** — Where `R` is 5 or higher, `assemble` and `start` shall accept each of the partitions `4`, `3,1`, `2,2`, `1,3`, `2,1,1`, `1,2,1`, `1,1,2` and `1,1,1,1`, and run in partition `4` where `Topology::partition` is `None`.
- [ ] **NC-GYM-CARD-ENGINE-RUN-211** — When `applied_constants` is given an ordinary `Manifest` with rules version 5 and options whose `apply_version` is 4, it shall return the constants that `run_constants` gives for the manifest with `R` replaced by 4, `RUN_TAG` unchanged; for an `apply_version` of `None` or the manifest's own version it returns those of `run_constants` as they are.
- [ ] **NC-GYM-CARD-ENGINE-RUN-227** — If `Options::apply_version` is given and is neither the rules version of the `Manifest` nor 4 where that is 5, then `applied_constants` shall return an error with the code name `CARD-E-VERSION` (exit code 64) and give no constants.
- [ ] **NC-GYM-CARD-ENGINE-RUN-212** — When `assemble` is given a `Manifest` and options, it shall give the operators and `Settlement` the constants of `applied_constants`, and build the chain that `NC-GYM-CARD-ENGINE-OPS-001` or `NC-GYM-CARD-ENGINE-OPS-056` states for their `R`.
- [ ] **NC-GYM-CARD-ENGINE-RUN-213** — When a process that applies version 4 under an ordinary `Manifest` with rules version 5 commits a table after an effective TICK, the savepoint image shall hold the `RUN_TAG` of that manifest in the WORLD slot, so that `check_images` accepts it for a process that applies version 5 under the same manifest.
- [ ] **NC-GYM-CARD-ENGINE-RUN-214** — When `assemble` is given an ordinary `Manifest` with rules version 5 and options whose `apply_version` is 4, it shall accept the partition `1,1,1` and refuse `1,1,1,1` and `4` with the engine's `NC-E-PARTITION` (exit code 78), so that a life of the version before has three operators.
- [ ] **NC-GYM-CARD-ENGINE-RUN-215** — When `assemble` is given a `Manifest` with rules version 5 and options whose `apply_version` is `None` or 5, it shall accept the partition `1,1,1,1` and refuse `1,1,1` and `3` with the engine's `NC-E-PARTITION` (exit code 78).
- [ ] **NC-GYM-CARD-ENGINE-RUN-216** — If `Options::apply_version` is given and is neither the rules version of `ingress.manifest` nor 4 where that is 5, then `start` and `check_inputs` shall refuse with `CARD-E-VERSION` (exit code 64).
- [ ] **NC-GYM-CARD-ENGINE-RUN-217** — If `Options::apply_version` is 4, the rules version of `ingress.manifest` is 5, `stop_at_epoch` is `None` and `unchecked_change` is false, then `start` and `check_inputs` shall refuse with `CARD-E-VERSION` (exit code 64).
- [ ] **NC-GYM-CARD-ENGINE-RUN-218** — If `Options::apply_version` is 4, the rules version of `ingress.manifest` is 5 and `stop_at_epoch` is given and is not the `sequence_id` of a CHECKPOINT that a run over `ingress.bin` accepts, one behind an accepted END_OF_STREAM included, then `start` and `check_inputs` shall refuse with `CARD-E-VERSION` (exit code 64), whatever `unchecked_change` is.
- [ ] **NC-GYM-CARD-ENGINE-RUN-219** — If `Options::apply_version` is 4, the rules version of `ingress.manifest` is 5, `unchecked_change` is false and a record with `status_flag` `0x01` and `category_code` 6 stands in `ingress.bin` before the CHECKPOINT of `stop_at_epoch`, also one that fails a host check or an application check, then `start` and `check_inputs` shall refuse with `CARD-E-VERSION` (exit code 64).
- [ ] **NC-GYM-CARD-ENGINE-RUN-220** — `Options::unchecked_change` shall change no result of `start`, `check_inputs` or `assemble` other than the refusals of `NC-GYM-CARD-ENGINE-RUN-217` and `NC-GYM-CARD-ENGINE-RUN-219`.
- [ ] **NC-GYM-CARD-ENGINE-RUN-221** — If `Options::apply_version` is given to `assemble` and is neither the rules version of the `Manifest` nor 4 where that is 5, then `assemble` shall return `CARD-E-VERSION` (exit code 64) without calling the tick function.
- [ ] **NC-GYM-CARD-ENGINE-RUN-222** — When no check of the steps 1 to 8 of `engine-design.md` §5.4 fails for the given directory and options, `stands_at_stop` shall return true exactly when `stop_at_epoch` is given and equals the epoch of the newest valid savepoint image.
- [ ] **NC-GYM-CARD-ENGINE-RUN-223** — `stands_at_stop` shall create no file but `lock` and change none, and return the error of `start` where one of the steps 1 to 8 of `engine-design.md` §5.4 fails.
- [ ] **NC-GYM-CARD-ENGINE-RUN-224** — When a process that applied version 4 under an ordinary `Manifest` with rules version 5 has stopped at a barrier, `start` with no `apply_version` shall resume from the image of that barrier at the record after its CHECKPOINT, whatever partition of three operators the first process had and whatever partition of four the second has.
- [ ] **NC-GYM-CARD-ENGINE-RUN-225** — Where `R` is 5 or higher, if the partition given to `start` does not split four operators into stages of at least one, then `start` shall refuse with `NC-E-USAGE` (exit code 64).
- [ ] **NC-GYM-CARD-ENGINE-RUN-226** — Where `R` is 5 or higher, if `assemble` is given a partition that does not split four operators into stages of at least one, then it shall return the engine's `NC-E-PARTITION` (exit code 78).

## A run of version 6

- [ ] **NC-GYM-CARD-ENGINE-RUN-228** — Where `R` is 6 or higher, `assemble` shall give `card.network` as the four parameters of stand-in the values of the lines `standin_timer_ms`, `standin_max_amount`, `standin_day_sum` and `standin_day_count` of the `Manifest` it is given, also when all four differ from their defaults.
- [ ] **NC-GYM-CARD-ENGINE-RUN-229** — If `RunConstants::new` is given parameters with `R` 6 or higher and one of the four parameters of stand-in outside the values of `../rules/stand-in-design.md` §2, then it shall refuse them, naming the first such parameter in the order `STANDIN_TIMER_MS`, `STANDIN_MAX_AMOUNT`, `STANDIN_DAY_SUM`, `STANDIN_DAY_COUNT`, after the refusals of `R`, of the late fee amounts and of `HOLD_DAYS` and before those of `RUN_TAG` and `slot_count`.
- [ ] **NC-GYM-CARD-ENGINE-RUN-230** — Where `R` is 5 or lower, `RunConstants::new` shall accept parameters with any values of the four parameters of stand-in when it would accept them with 0 in each.
- [ ] **NC-GYM-CARD-ENGINE-RUN-231** — Where `R` is 5 or lower, `RunConstants::standin` shall return `None`, whatever values the parameters hold.
- [ ] **NC-GYM-CARD-ENGINE-RUN-232** — If a valid savepoint image was committed after settlement handled a TICK in a run of the same `ingress.bin` whose manifest has rules version 6 or higher and differs from the given one only in one of the lines of the four parameters of stand-in and in the line `identity`, then `check_images` shall refuse with `CARD-E-IMAGE-FOREIGN` (exit code 65).
- [ ] **NC-GYM-CARD-ENGINE-RUN-233** — If the rules version of `ingress.manifest` is 6 and `Options::apply_version` is given and is not 6, then `start` and `check_inputs` shall refuse with `CARD-E-VERSION` (exit code 64), 4 and 5 included, whatever `unchecked_change` is.
- [ ] **NC-GYM-CARD-ENGINE-RUN-234** — If the rules version of `ingress.manifest` is not 6 and `Options::apply_version` is 6, then `start` and `check_inputs` shall refuse with `CARD-E-VERSION` (exit code 64), whatever `unchecked_change` is.

## A year with a second manifest

`first.manifest`, `change_epoch` and the other lines of a successor manifest are those of `../world/world-design.md` §6.4, `E` is the epoch `change_epoch`, and the *first tag* is what `NC-GYM-CARD-ENGINE-RUN-241` gives. "The pair" is `predecessor_rules_version` and `rules_version`. `offered_change` and `install_change` are items of `engine-design.md` §5.1.

- [ ] **NC-GYM-CARD-ENGINE-RUN-240** — `run_constants` shall give the run constant `levels` as true for a successor manifest whose `predecessor_rules_version` is 5, and as false for every other manifest.
- [ ] **NC-GYM-CARD-ENGINE-RUN-241** — The first tag of a successor manifest shall be the first 8 bytes of the SHA-256 that its line `predecessor_identity` states, read as a little-endian `u64`, and 1 when these are all zero.
- [ ] **NC-GYM-CARD-ENGINE-RUN-242** — If `Options::apply_version` is given and the manifest is a successor manifest with another rules version, then `applied_constants`, `assemble`, `check_inputs` and `start` shall refuse with `CARD-E-VERSION` (exit code 64), 4 under a successor manifest of version 5 included, whatever `stop_at_epoch` and `unchecked_change` are.
- [ ] **NC-GYM-CARD-ENGINE-RUN-243** — When `offered_change` is given the lock of a directory that no check of steps 2 to 9 of `engine-design.md` §5.4 refuses, whose manifest is an ordinary one of rules version 4 and `version` 5, or of rules version 5 and `version` 6, in whose stream the run accepts a CHECKPOINT after that of its newest valid image, and where that image holds, for `version` 6, `window_base` equal to `window_next` in every AUTH slot, it shall return the `Change` of that image: its epoch as `E`, its `ingress_record_offset`, the SHA-256 of that many first records, its state root, and for each sink the count of the image and the SHA-256 of that many first records.
- [ ] **NC-GYM-CARD-ENGINE-RUN-244** — If a check of steps 2 to 9 of `engine-design.md` §5.4 refuses the directory, or its manifest is a successor manifest (`CARD-E-PREDECESSOR`, exit code 65), or the manifest's version and `version` are any two but 4 and 5 or 5 and 6 (`CARD-E-VERSION`, exit code 64), or neither image file exists (`CARD-E-PREDECESSOR`), or the run accepts no CHECKPOINT after that of the newest valid image (`CARD-E-PREDECESSOR`), or `version` is 6 and an AUTH slot of the newest valid image has a `window_base` other than its `window_next` (`CARD-E-PREDECESSOR`), then `offered_change` shall return the error of the first of these in this order.
- [ ] **NC-GYM-CARD-ENGINE-RUN-245** — `offered_change` shall create no file and change none in the directory it is given.
- [ ] **NC-GYM-CARD-ENGINE-RUN-246** — When `install_change` succeeds, the directory shall hold `first.manifest` with the bytes of the first run's manifest, `sp.a` with the bytes of the image of `E`, `egress.bin` and `dlq.bin` with the first records of the first run's sinks up to the counts of that image and nothing after them, and the given manifest as `ingress.manifest`.
- [ ] **NC-GYM-CARD-ENGINE-RUN-247** — `install_change` shall bring the name `ingress.manifest` into being by a rename that it makes after `ingress.bin`, `first.manifest`, `sp.a`, `egress.bin`, `dlq.bin` and the directory have been synced and after the checks of steps 4 to 9 of `engine-design.md` §5.4 have passed for the given manifest, so that a process killed at any earlier call leaves a directory without an `ingress.manifest`.
- [ ] **NC-GYM-CARD-ENGINE-RUN-248** — If `ingress.manifest` is a successor manifest and `first.manifest` does not exist, then `start` and `check_inputs` shall refuse with `NC-E-INPUT-MISSING` (exit code 66); if it is no regular file once symbolic links are followed, with `CARD-E-FILE-KIND` (exit code 65); and if the world leaf's reader refuses its text, with `CARD-E-MANIFEST` (exit code 65).
- [ ] **NC-GYM-CARD-ENGINE-RUN-249** — If `first.manifest` is a successor manifest, or its identity is not `predecessor_identity`, or its rules version is not `predecessor_rules_version`, or the pair is neither 4 and 5 nor 5 and 6, or one of its lines `accounts`, `start_date`, `end_date`, `approvals_per_account`, `issuers`, `late_fee_first`, `late_fee_repeat` and `hold_days` differs from that of `ingress.manifest`, or the first tag equals `RUN_TAG`, then `start` and `check_inputs` shall refuse with `CARD-E-PREDECESSOR` (exit code 65).
- [ ] **NC-GYM-CARD-ENGINE-RUN-250** — If, under a successor manifest, `ingress.bin` holds fewer than `change_records` records, or the last of these is not a CHECKPOINT that the run accepts with the `sequence_id` `change_epoch`, or their SHA-256 is not `change_sha256`, or no accepted TICK stands between that CHECKPOINT and the next one that the run accepts, or the run accepts none after it, then `start` and `check_inputs` shall refuse with `CARD-E-PREDECESSOR` (exit code 65).
- [ ] **NC-GYM-CARD-ENGINE-RUN-251** — When a valid savepoint image under a successor manifest has the `epoch_id` `change_epoch`, the state root `change_state_root`, the `ingress_record_offset` `change_records`, the egress and dead-letter offsets `change_egress_records` and `change_dlq_records`, the first tag in its WORLD slot, and passes the checks 1 to 3 of `engine-design.md` §5.4, step 7, `check_images` shall accept it as an image of the run.
- [ ] **NC-GYM-CARD-ENGINE-RUN-252** — If a valid savepoint image under a successor manifest has an `epoch_id` of at most `change_epoch` and is not the image of `NC-GYM-CARD-ENGINE-RUN-251`, then `check_images` shall refuse with `CARD-E-IMAGE-UNTAGGED` (exit code 65) where the `run_tag` in its WORLD slot is 0 and it passes the checks 1 to 3, and otherwise with `CARD-E-IMAGE-FOREIGN` (exit code 65), also when that tag is `RUN_TAG`.
- [ ] **NC-GYM-CARD-ENGINE-RUN-253** — If the image of `NC-GYM-CARD-ENGINE-RUN-251` stands under a successor manifest whose `predecessor_rules_version` is 5 and an AUTH slot of it has a `window_base` other than its `window_next`, then `check_images` shall refuse with `CARD-E-PREDECESSOR` (exit code 65).
- [ ] **NC-GYM-CARD-ENGINE-RUN-254** — If `ingress.manifest` is a successor manifest and neither savepoint image file exists, then `start` shall refuse with `CARD-E-PREDECESSOR` (exit code 65), create no sink and cut none.
- [ ] **NC-GYM-CARD-ENGINE-RUN-255** — If, under a successor manifest, at least one image is valid and `egress.bin` holds fewer than `change_egress_records` records or its first that many do not have the SHA-256 `change_egress_sha256`, or `dlq.bin` fails in the same way against `change_dlq_records` and `change_dlq_sha256`, then `start` shall refuse with `CARD-E-PREDECESSOR` (exit code 65).
- [ ] **NC-GYM-CARD-ENGINE-RUN-256** — If a savepoint image that a process of the second part committed after a TICK stands in the directory of the first run, then `check_images` shall refuse it there with `CARD-E-IMAGE-FOREIGN` (exit code 65).
- [ ] **NC-GYM-CARD-ENGINE-RUN-257** — When `install_change` has succeeded, `start` with default options shall resume the directory from epoch `E` at the record after its CHECKPOINT.
- [ ] **NC-GYM-CARD-ENGINE-RUN-258** — When `check_images` refuses under a successor manifest with `CARD-E-IMAGE-UNTAGGED`, the message shall say that the second directory has to be made again from the first.

## Assembly: `assemble`

- [x] **NC-GYM-CARD-ENGINE-RUN-001** — `assemble` shall build a pipeline with layout `0xA0` and profile `0x8020`.
- [x] **NC-GYM-CARD-ENGINE-RUN-002** — `assemble` shall set the pipeline's `slot_count` to the value `rules-design.md` §2.4 derives from the parameters of the parsed manifest it is given.
- [x] **NC-GYM-CARD-ENGINE-RUN-003** — `assemble` shall give operators and `Settlement` the values of `A`, `START_DAY`, `DAYS`, `N`, `I` and `RUN_TAG` of the `Manifest` it is given.
- [x] **NC-GYM-CARD-ENGINE-RUN-098** — `assemble` shall give `Settlement` as `C` the number of calendar months the manifest's dates touch (`rules-design.md` §2.1), whatever the manifest's line `statements_per_account` says.
- [x] **NC-GYM-CARD-ENGINE-RUN-004** — No parameter of `assemble`, `check_images` or `start` other than the `Manifest` or the run directory shall carry a value of `A`, `START_DAY`, `DAYS`, `N`, `I`, `R`, `LATE_FEE_FIRST`, `LATE_FEE_REPEAT`, `HOLD_DAYS`, the four parameters of stand-in, `F`, `PAYOUT_DAYS`, `PAYOUT_CYCLES`, `C` or `RUN_TAG`, except that `Options::apply_version` may carry the version that `NC-GYM-CARD-ENGINE-RUN-211` admits for `R`.
- [x] **NC-GYM-CARD-ENGINE-RUN-005** — `RUN_TAG` shall be the first 8 bytes of the SHA-256 of all bytes of the manifest file before its last line, read as a little-endian `u64`, when that value is not 0.
- [x] **NC-GYM-CARD-ENGINE-RUN-006** — If the first 8 bytes of the SHA-256 of all bytes of the manifest file before its last line are all zero, then `RUN_TAG` shall be 1.
- [x] **NC-GYM-CARD-ENGINE-RUN-007** — Where `R` is 4 or lower, `assemble` shall accept each of the partitions `3`, `2,1`, `1,2` and `1,1,1`.
- [x] **NC-GYM-CARD-ENGINE-RUN-008** — Where `R` is 4 or lower, where `Topology::partition` is `None`, the pipeline built by `assemble` shall run in partition `3`.
- [x] **NC-GYM-CARD-ENGINE-RUN-009** — Where `Topology::batch_size` or `Topology::ring_capacity` is `None`, the pipeline built by `assemble` shall use the engine's default for that value.
- [x] **NC-GYM-CARD-ENGINE-RUN-010** — Where `Topology` gives a batch size, a ring capacity or an ownership verification setting, the pipeline built by `assemble` shall use the given value.
- [x] **NC-GYM-CARD-ENGINE-RUN-099** — `Topology::default()` shall leave ownership verification off.
- [x] **NC-GYM-CARD-ENGINE-RUN-011** — Where `R` is 4 or lower, if `assemble` is given a `Manifest` that `run_constants` accepts and a partition that does not split three operators into stages of at least one, then it shall return the engine's `NC-E-PARTITION` (exit code 78).
- [x] **NC-GYM-CARD-ENGINE-RUN-012** — The pipeline built by `assemble` shall read ingress, write egress and dead letters, and perform every savepoint file operation only through the `Source`, the two `Sink`s and the `Storage` given to `assemble`.
- [x] **NC-GYM-CARD-ENGINE-RUN-013** — The pipeline built by `assemble` shall use the savepoint base path given to `assemble`.
- [x] **NC-GYM-CARD-ENGINE-RUN-014** — Where `Options::stop_at_epoch` is given, the pipeline built by `assemble` shall stop as the engine defines for that value.
- [x] **NC-GYM-CARD-ENGINE-RUN-016** — When `run_constants` accepts the `Manifest` given to `assemble`, `assemble` shall call the tick function it is given exactly once, with `Settlement`, and register the handler the function returns.
- [x] **NC-GYM-CARD-ENGINE-RUN-100** — If the tick function given to `assemble` returns an error, then `assemble` shall return that error unchanged.
- [x] **NC-GYM-CARD-ENGINE-RUN-017** — Where the caller of `start` passes `NoWrappers`, the pipeline shall run on the `FileSource`, the `FileSink`s, the `FsStorage` and the `Settlement` that `start` made, without a wrapper between them other than those that `start` and `assemble` add.
- [x] **NC-GYM-CARD-ENGINE-RUN-018** — `assemble` shall not itself open, create or lock any file.
- [x] **NC-GYM-CARD-ENGINE-RUN-019** — When `assemble` is given a `Manifest` that `run_constants` accepts, for a stream or a savepoint image that `start` would refuse, it shall still return a pipeline, provided the engine's builder accepts the configuration.

## Start: the lock

- [x] **NC-GYM-CARD-ENGINE-RUN-020** — If the path given to `start` as run directory does not exist, then `start` shall refuse with `NC-E-INPUT-MISSING` (exit code 66) without creating it.
- [x] **NC-GYM-CARD-ENGINE-RUN-101** — If the path given to `start` as run directory names something other than a directory, then `start` shall refuse with `NC-E-INPUT-MISSING` (exit code 66).
- [x] **NC-GYM-CARD-ENGINE-RUN-021** — When `start` is called on an existing run directory, it shall take the lock through `lock_dir` before it performs any other check.
- [x] **NC-GYM-CARD-ENGINE-RUN-102** — `lock_dir` shall take an exclusive lock with `std::fs::File::try_lock` on the file `lock` of the given directory.
- [x] **NC-GYM-CARD-ENGINE-RUN-150** — `lock_dir` shall take, beside the lock on the file `lock`, an exclusive lock with `std::fs::File::try_lock` on the given directory itself.
- [x] **NC-GYM-CARD-ENGINE-RUN-022** — When the file `lock` does not exist in the given directory, `lock_dir` shall create it.
- [x] **NC-GYM-CARD-ENGINE-RUN-023** — While a `DirLock` for a run directory exists, in this or another process, `start` on that directory shall refuse with `CARD-E-LOCKED` (exit code 75) without waiting.
- [x] **NC-GYM-CARD-ENGINE-RUN-103** — While a `DirLock` for a run directory exists, in this or another process, `lock_dir` on that directory shall refuse with `CARD-E-LOCKED` (exit code 75) without waiting.
- [x] **NC-GYM-CARD-ENGINE-RUN-151** — While a `DirLock` for a run directory exists, in this or another process, `lock_dir` on that directory shall refuse with `CARD-E-LOCKED` (exit code 75) also when the file `lock` has been removed or replaced since the `DirLock` was taken.
- [x] **NC-GYM-CARD-ENGINE-RUN-024** — If opening or locking the file `lock` fails for a reason other than a lock held elsewhere, then `lock_dir` shall refuse with `NC-E-IO` (exit code 74).
- [x] **NC-GYM-CARD-ENGINE-RUN-157** — If the file `lock` in the given directory exists and is neither a plain file nor a directory, or is a symbolic link, whatever it leads to, then `lock_dir` shall refuse with `CARD-E-FILE-KIND` (exit code 65) without creating or locking a file.
- [x] **NC-GYM-CARD-ENGINE-RUN-152** — If opening or locking the given directory itself fails for a reason other than a lock held elsewhere, then `lock_dir` shall refuse with `NC-E-IO` (exit code 74).
- [x] **NC-GYM-CARD-ENGINE-RUN-104** — When a `DirLock` is dropped, a following `lock_dir` on the same directory shall succeed.
- [x] **NC-GYM-CARD-ENGINE-RUN-025** — `start` shall hold the lock on the run directory's file `lock` until it returns.
- [x] **NC-GYM-CARD-ENGINE-RUN-153** — `start` shall hold the lock on the run directory itself until it returns.
- [x] **NC-GYM-CARD-ENGINE-RUN-026** — When `start` ends, whether with an outcome, with an error or by a panic that unwinds through it, it shall have released the lock on the run directory's file `lock`.
- [x] **NC-GYM-CARD-ENGINE-RUN-027** — Neither `start` nor `lock_dir` shall remove the file `lock` from the run directory.
- [x] **NC-GYM-CARD-ENGINE-RUN-105** — Neither `start` nor `lock_dir` shall write a byte to the file `lock`.
- [x] **NC-GYM-CARD-ENGINE-RUN-028** — When a process is killed with `SIGKILL` while its `start` holds the lock on a run directory, a later `start` on that directory shall obtain the lock without any clean-up.
- [x] **NC-GYM-CARD-ENGINE-RUN-154** — If a symbolic link in the path given to `start` is turned to another directory after `start` has resolved the path, which it does once and before it takes the lock, then `start` shall lock, read and change only files of the directory the path led to when it was resolved.

## Start: checks of options, manifest and stream

- [x] **NC-GYM-CARD-ENGINE-RUN-029** — Where `R` is 4 or lower, if the partition given to `start` does not split three operators into stages of at least one, then `start` shall refuse with `NC-E-USAGE` (exit code 64).
- [x] **NC-GYM-CARD-ENGINE-RUN-030** — If the batch size given to `start` is outside `1 ..= 2^20`, then `start` shall refuse with `NC-E-USAGE` (exit code 64).
- [x] **NC-GYM-CARD-ENGINE-RUN-031** — If the ring capacity given to `start` is not a power of two in `1 ..= 2^20`, then `start` shall refuse with `NC-E-USAGE` (exit code 64).
- [x] **NC-GYM-CARD-ENGINE-RUN-032** — If the `stop_at_epoch` given to `start` is 0, then `start` shall refuse with `NC-E-USAGE` (exit code 64).
- [x] **NC-GYM-CARD-ENGINE-RUN-033** — If `ingress.manifest` does not exist in the run directory, then `start` shall refuse with `NC-E-INPUT-MISSING` (exit code 66).
- [x] **NC-GYM-CARD-ENGINE-RUN-034** — If `ingress.bin` does not exist in the run directory, then `start` shall refuse with `NC-E-INPUT-MISSING` (exit code 66).
- [x] **NC-GYM-CARD-ENGINE-RUN-106** — `start` shall open `ingress.manifest` and then `ingress.bin` before it judges the content of either, so that a failure to open one of them, a directory at its path included, takes precedence over a manifest it would refuse.
- [x] **NC-GYM-CARD-ENGINE-RUN-158** — If `ingress.manifest` or `ingress.bin`, symbolic links followed, is neither a regular file nor a directory, then `start` and `check_inputs` shall refuse with `CARD-E-FILE-KIND` (exit code 65) without opening it.
- [x] **NC-GYM-CARD-ENGINE-RUN-159** — Where `ingress.bin` or `ingress.manifest` is a regular file with several names or is reached through a symbolic link, `check_inputs` shall accept it and `start` shall write the same images, egress and dead letters as over a directory that holds the same bytes under one name.
- [x] **NC-GYM-CARD-ENGINE-RUN-035** — If the manifest reader of module `world` refuses the bytes of `ingress.manifest` as not following the grammar of `world-design.md` §6, then `start` shall refuse with `CARD-E-MANIFEST` (exit code 65).
- [x] **NC-GYM-CARD-ENGINE-RUN-187** — If the last line of `ingress.manifest` is not the line `identity` with the SHA-256 of all bytes before that line, then `start` shall refuse with `CARD-E-MANIFEST` (exit code 65), also in a directory in which no run has started.
- [x] **NC-GYM-CARD-ENGINE-RUN-036** — If the rules version in `ingress.manifest` is none of 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 20 and 21, then `start` shall refuse with `CARD-E-MANIFEST` (exit code 65).
- [ ] **NC-GYM-CARD-ENGINE-RUN-037** — If a run parameter in `ingress.manifest` is outside the values `rules-design.md` §2 accepts, then `start` shall refuse with `CARD-E-MANIFEST` (exit code 65).
- [x] **NC-GYM-CARD-ENGINE-RUN-038** — If the line `slot_count` or `statements_per_account` of `ingress.manifest` differs from the value `rules-design.md` §2.4 and §2.1 derive from the parameters in the same file, then `start` shall refuse with `CARD-E-MANIFEST` (exit code 65).
- [x] **NC-GYM-CARD-ENGINE-RUN-039** — If the length of `ingress.bin` differs from the length in `ingress.manifest`, then `start` shall refuse with `CARD-E-INGRESS-MISMATCH` (exit code 65).
- [x] **NC-GYM-CARD-ENGINE-RUN-040** — If the SHA-256 of `ingress.bin` differs from the one in `ingress.manifest`, then `start` shall refuse with `CARD-E-INGRESS-MISMATCH` (exit code 65).
- [x] **NC-GYM-CARD-ENGINE-RUN-041** — If the length of `ingress.bin` equals the manifest's and is not a multiple of 128 bytes, then `start` shall refuse with `CARD-E-STREAM-END` (exit code 65).
- [x] **NC-GYM-CARD-ENGINE-RUN-042** — If the last two records of `ingress.bin` do not have the `status_flag` values CHECKPOINT and END_OF_STREAM, in that order, then `start` shall refuse with `CARD-E-STREAM-END` (exit code 65).
- [x] **NC-GYM-CARD-ENGINE-RUN-107** — If `ingress.bin` matches its manifest and holds fewer than two records, then `start` shall refuse with `CARD-E-STREAM-END` (exit code 65).
- [x] **NC-GYM-CARD-ENGINE-RUN-043** — When the last two records of `ingress.bin` have the `status_flag` values CHECKPOINT and END_OF_STREAM but the host would reject the CHECKPOINT, `start` shall run the stream.
- [x] **NC-GYM-CARD-ENGINE-RUN-044** — If a file operation during the start checks fails for a reason that no other start check names, then `start` shall refuse with `NC-E-IO` (exit code 74); a directory at the path of `ingress.manifest`, `ingress.bin`, `lock`, `sp.a`, `sp.b`, `sp.a.tmp`, `sp.b.tmp`, `egress.bin` or `dlq.bin`, and a symbolic link at `ingress.manifest` or `ingress.bin` that leads back to itself, is such a failure.
- [ ] **NC-GYM-CARD-ENGINE-RUN-045** — If several start checks would fail, then `start` shall return the error of the first in this order: run directory, kind of `lock`, lock, partition, batch size, ring capacity, `stop_at_epoch` of 0, kind and opening of `ingress.manifest`, kind and opening of `ingress.bin`, manifest content, where the manifest is a successor manifest the opening, the content and the agreement of `first.manifest`, the version to be applied, a partition that does not fit its chain, length of `ingress.bin`, its SHA-256, end of the stream, the first records and the TICK of a successor manifest, a change of version that the stream does not allow, kind of `sp.a`, `sp.b`, `sp.a.tmp`, `sp.b.tmp`, `egress.bin` and `dlq.bin`, savepoint images, where the manifest is a successor manifest that no image file exists, missing `egress.bin`, missing `dlq.bin`, the first records of the sinks under a successor manifest, the checks of the restore in the order of the table in `engine-design.md` §5.4, step 9, memory, threads.
- [x] **NC-GYM-CARD-ENGINE-RUN-046** — When `start` refuses at a start check, every file that existed in the run directory shall have the bytes it had before the call.
- [x] **NC-GYM-CARD-ENGINE-RUN-047** — When `start` refuses at a start check, it shall have created no file in the run directory other than `lock`.
- [ ] **NC-GYM-CARD-ENGINE-RUN-134** — `Options::validate` shall return, for any options, the error that `start` would return from its checks that need no manifest, of a partition into stages of three or of four operators, batch size, ring capacity and `stop_at_epoch`, in the order of `NC-GYM-CARD-ENGINE-RUN-045`, and otherwise success.
- [x] **NC-GYM-CARD-ENGINE-RUN-135** — `Options::validate` shall perform no file operation.
- [ ] **NC-GYM-CARD-ENGINE-RUN-136** — If the options, `ingress.manifest` or `ingress.bin` would make `start` refuse in steps 2 to 6 of `engine-design.md` §5.4 (options, opening the two files, manifest, length and SHA-256 of the ingress, end of the stream, and what `engine-design.md` §5.7 refuses there), then `check_inputs` shall return the error, with the code name and exit code, that `start` would return for the same directory and options.
- [x] **NC-GYM-CARD-ENGINE-RUN-137** — When no check of steps 2 to 6 of `engine-design.md` §5.4 fails for the given directory and options, `check_inputs` shall return the manifest parsed from the directory's `ingress.manifest`.
- [x] **NC-GYM-CARD-ENGINE-RUN-138** — If the options given to `check_inputs` are in range and the path given as directory does not exist or names something other than a directory, then `check_inputs` shall refuse with `NC-E-INPUT-MISSING` (exit code 66).
- [x] **NC-GYM-CARD-ENGINE-RUN-139** — `check_inputs` shall take no lock, so that its result is the same while a `DirLock` for the directory exists.
- [x] **NC-GYM-CARD-ENGINE-RUN-140** — `check_inputs` shall create, change and remove no file and no directory.

## Start: the image check `check_images`

- [x] **NC-GYM-CARD-ENGINE-RUN-048** — When neither savepoint image file exists, `check_images` shall return `Images::Absent`.
- [x] **NC-GYM-CARD-ENGINE-RUN-049** — When at least one savepoint image file exists and none is valid, `check_images` shall return `Images::Invalid`.
- [x] **NC-GYM-CARD-ENGINE-RUN-108** — When at least one savepoint image is valid and every valid one passes the checks, `check_images` shall return `Images::Valid`.
- [x] **NC-GYM-CARD-ENGINE-RUN-050** — If a valid savepoint image has a `slot_count` other than the one `rules-design.md` §2.4 derives from the manifest's parameters, then `check_images` shall refuse with `CARD-E-IMAGE-FOREIGN` (exit code 65).
- [x] **NC-GYM-CARD-ENGINE-RUN-051** — If a valid savepoint image has a profile other than `0x8020`, then `check_images` shall refuse with `CARD-E-IMAGE-FOREIGN` (exit code 65).
- [x] **NC-GYM-CARD-ENGINE-RUN-155** — If a valid savepoint image has an `epoch_id` of 0, then `check_images` shall refuse with `CARD-E-IMAGE-FOREIGN` (exit code 65).
- [x] **NC-GYM-CARD-ENGINE-RUN-052** — If a valid savepoint image has an `ingress_record_offset` of 0, or the given `Source` holds no record at index `ingress_record_offset - 1`, which it reports by yielding none or by answering `seek` or `pull` with `NC-E-INPUT-TRUNCATED`, then `check_images` shall refuse with `CARD-E-IMAGE-FOREIGN` (exit code 65).
- [x] **NC-GYM-CARD-ENGINE-RUN-053** — If the ingress record at index `ingress_record_offset - 1` of a valid savepoint image has a `timestamp_ns` other than the image's `barrier_timestamp_ns`, then `check_images` shall refuse with `CARD-E-IMAGE-FOREIGN` (exit code 65).
- [x] **NC-GYM-CARD-ENGINE-RUN-054** — If the `run_tag` in the WORLD slot of a valid savepoint image is neither 0 nor the `RUN_TAG` of the manifest, then `check_images` shall refuse with `CARD-E-IMAGE-FOREIGN` (exit code 65), but for the image that `NC-GYM-CARD-ENGINE-RUN-251` admits.
- [x] **NC-GYM-CARD-ENGINE-RUN-055** — If a valid savepoint image passes the checks of slot count, profile, `epoch_id` and barrier record, and the `run_tag` in its WORLD slot is 0 (an image committed before settlement handled any TICK), then `check_images` shall refuse with `CARD-E-IMAGE-UNTAGGED` (exit code 65).
- [x] **NC-GYM-CARD-ENGINE-RUN-056** — When `check_images` refuses under an ordinary manifest with `CARD-E-IMAGE-UNTAGGED`, the message shall say that the run directory must be started over from the first record.
- [x] **NC-GYM-CARD-ENGINE-RUN-057** — If two savepoint images are valid and only the one with the lower epoch fails a check of `check_images`, then `check_images` shall refuse with that check's error.
- [x] **NC-GYM-CARD-ENGINE-RUN-109** — If both savepoint images are valid and both fail a check of `check_images`, then `check_images` shall return the error of `sp.a`.
- [x] **NC-GYM-CARD-ENGINE-RUN-141** — If `sp.a` is valid and fails a check of `check_images`, then `check_images` shall return the error of `sp.a` also when the given `Source` would fail while the barrier record of `sp.b` is read.
- [x] **NC-GYM-CARD-ENGINE-RUN-110** — If a valid savepoint image fails several checks, then `check_images` shall return the error of the first in the order slot count and profile, `epoch_id`, `ingress_record_offset` and barrier record, `run_tag`.
- [x] **NC-GYM-CARD-ENGINE-RUN-058** — `check_images` shall read every byte of each existing savepoint image file exactly once, through one `open` of the file; calls of `exists` and `len` do not count as reads.
- [x] **NC-GYM-CARD-ENGINE-RUN-059** — `check_images` shall access savepoint image files only through the `Storage` it is given.
- [x] **NC-GYM-CARD-ENGINE-RUN-060** — `check_images` shall read ingress records only through the `Source` it is given.
- [x] **NC-GYM-CARD-ENGINE-RUN-061** — `check_images` shall write, create, rename and remove no file.
- [x] **NC-GYM-CARD-ENGINE-RUN-062** — If reading a savepoint image through the given `Storage` fails for a reason other than the file being absent, then `check_images` shall refuse with `NC-E-IO` (exit code 74), also when the other image would fail a check.
- [x] **NC-GYM-CARD-ENGINE-RUN-156** — If the memory for the bytes of a savepoint image file cannot be allocated, then `check_images` shall refuse with `NC-E-IO` (exit code 74).
- [x] **NC-GYM-CARD-ENGINE-RUN-111** — If `seek` or `pull` of the given `Source` fails with an error other than `NC-E-INPUT-TRUNCATED` while `check_images` reads the barrier record of an image, then `check_images` shall refuse with `NC-E-IO` (exit code 74).
- [x] **NC-GYM-CARD-ENGINE-RUN-063** — When every start check up to the end of the stream has passed, `start` shall apply `check_images` to the images `sp.a` and `sp.b` of the run directory.
- [x] **NC-GYM-CARD-ENGINE-RUN-160** — If `sp.a`, `sp.b`, `sp.a.tmp`, `sp.b.tmp`, `egress.bin` or `dlq.bin` exists in the run directory and is neither a plain file nor a directory, or is a symbolic link, whatever it leads to, then `start` shall refuse with `CARD-E-FILE-KIND` (exit code 65), name the file and open none of the six.
- [x] **NC-GYM-CARD-ENGINE-RUN-112** — If at least one savepoint image in the run directory is valid and `egress.bin` or `dlq.bin` does not exist, then `start` shall refuse with `CARD-E-SINK-MISSING` (exit code 65).
- [x] **NC-GYM-CARD-ENGINE-RUN-161** — If `egress.bin` or `dlq.bin` exists and cannot be opened for writing, then `start` shall refuse at a start check with `NC-E-IO` (exit code 74).
- [x] **NC-GYM-CARD-ENGINE-RUN-162** — If `egress.bin` or `dlq.bin` holds fewer whole records than the newest valid savepoint image counts, then `start` shall refuse at a start check with `NC-E-SINK-SHORT` (exit code 65).
- [x] **NC-GYM-CARD-ENGINE-RUN-163** — If the ingress record before the `ingress_record_offset` of the newest valid savepoint image is not a CHECKPOINT that the engine takes for that of the image's epoch, then `start` shall refuse at a start check with `NC-E-INPUT-MISMATCH` (exit code 65).
- [x] **NC-GYM-CARD-ENGINE-RUN-164** — When `start` refuses at step 9 of `engine-design.md` §5.4 for another reason than a sink that cannot be opened, the error shall have the code name, the exit code and the message that the pipeline of `assemble` returns when it is run over the same files.

## Start: memory and threads

- [x] **NC-GYM-CARD-ENGINE-RUN-177** — If the number of bytes that `engine-design.md` §5.4, *Memory and threads*, gives for a slot count and a `Topology` cannot be reserved, then `check_limits` shall refuse with `CARD-E-MEMORY` (exit code 74).
- [x] **NC-GYM-CARD-ENGINE-RUN-178** — The message of a `CARD-E-MEMORY` refusal shall state in decimal the number of bytes that could not be reserved, exact also above 2^64, and the reason of the refusal.
- [x] **NC-GYM-CARD-ENGINE-RUN-179** — If the number of bytes that `engine-design.md` §5.4, *Memory and threads*, gives for a slot count and a `Topology` is 2^63 or more, then `check_limits` shall refuse with `CARD-E-MEMORY` (exit code 74) and not panic.
- [x] **NC-GYM-CARD-ENGINE-RUN-180** — If the system refuses to start one of as many threads as the `Topology` has stages, 1 where it gives no partition, each with the stack size that Rust's runtime gives a thread by default and `RUST_MIN_STACK` overrides, while the threads started before it are alive, then `check_limits` shall refuse with `CARD-E-THREADS` (exit code 74).
- [x] **NC-GYM-CARD-ENGINE-RUN-181** — The message of a `CARD-E-THREADS` refusal shall state in decimal the number of threads the run needs, and the reason the system gave.
- [x] **NC-GYM-CARD-ENGINE-RUN-182** — `check_limits` shall start its threads while the memory it has reserved is still reserved.
- [x] **NC-GYM-CARD-ENGINE-RUN-183** — When `check_limits` returns, with success or with an error, it shall have joined every thread it started and released the memory it reserved, and a block of 16 MiB that the process then allocates and frees shall go back to the system.
- [x] **NC-GYM-CARD-ENGINE-RUN-184** — When a run completes, the memory it allocated shall have reached at some moment at least the number of bytes that `engine-design.md` §5.4, *Memory and threads*, gives for its slot count and `Topology`.
- [x] **NC-GYM-CARD-ENGINE-RUN-186** — `check_limits` shall not write to the memory it reserves.
- [x] **NC-GYM-CARD-ENGINE-RUN-185** — When every other start check has passed, `start` shall call `check_limits` with the slot count derived from the manifest's parameters and the `Topology` of its options, and return its error if it returns one.

## Start: running

- [x] **NC-GYM-CARD-ENGINE-RUN-064** — `start` shall use `sp` in the run directory as the savepoint base.
- [x] **NC-GYM-CARD-ENGINE-RUN-065** — `start` shall use `egress.bin` and `dlq.bin` in the run directory as the egress and dead-letter sinks.
- [x] **NC-GYM-CARD-ENGINE-RUN-066** — When the `exists` of the given `Storage`, which does not follow symbolic links, finds nothing at `egress.bin` or `dlq.bin` in the given directory, `create_sinks` shall create that file empty.
- [ ] **NC-GYM-CARD-ENGINE-RUN-113** — When the `exists` of the given `Storage`, which does not follow symbolic links, finds `egress.bin` or `dlq.bin` in the given directory, a dangling link included, and the `Images` given to `create_sinks` is `Valid` or `Invalid`, `create_sinks` shall leave what stands there unchanged.
- [x] **NC-GYM-CARD-ENGINE-RUN-193** — When the `exists` of the given `Storage`, which does not follow symbolic links, finds `egress.bin` or `dlq.bin` in the given directory, a link included, and the `Images` given to `create_sinks` is `Absent`, `create_sinks` shall remove that name and create the file anew and empty before it syncs the directory.
- [x] **NC-GYM-CARD-ENGINE-RUN-194** — When `create_sinks` returns without an error for the `Images` value `Absent`, both sinks shall be left empty by a power cut that loses every unsynced effect, under their names, whatever calls failed, were followed by a kill or by such a power cut in earlier starts that found no image file.
- [x] **NC-GYM-CARD-ENGINE-RUN-067** — When both sink files exist, `create_sinks` shall sync the given directory once, through the `Storage` it is given.
- [x] **NC-GYM-CARD-ENGINE-RUN-114** — `create_sinks` shall perform every file operation through the `Storage` it is given.
- [x] **NC-GYM-CARD-ENGINE-RUN-115** — If a file operation of `create_sinks` fails, then it shall return `NC-E-IO` (exit code 74).
- [x] **NC-GYM-CARD-ENGINE-RUN-116** — If `create_sinks` fails after it has created one sink file, then it shall leave that file in place.
- [x] **NC-GYM-CARD-ENGINE-RUN-117** — When `assemble` has returned a pipeline, `start` shall call `create_sinks` on the run directory before the engine's restore begins.
- [x] **NC-GYM-CARD-ENGINE-RUN-118** — If `create_sinks` fails, then `start` shall return its error without running the engine.
- [x] **NC-GYM-CARD-ENGINE-RUN-119** — If `assemble` returns an error, then `start` shall return that error without having created a sink file.
- [x] **NC-GYM-CARD-ENGINE-RUN-068** — `start` shall build its pipeline by calling `assemble` with the options its caller gave.
- [x] **NC-GYM-CARD-ENGINE-RUN-069** — Where `R` is 20 or lower, when the engine calls a method of the source, a sink or the storage, the call shall reach the value that the matching method of the caller's `Wrappers` returned.
- [x] **NC-GYM-CARD-ENGINE-RUN-070** — No value returned by a method of the caller's `Wrappers` shall receive a call from `start`, before, during or after the run, other than a call of the engine that `start` forwards.
- [x] **NC-GYM-CARD-ENGINE-RUN-120** — `start` shall call no method of the caller's `Wrappers` before every start check has passed.
- [x] **NC-GYM-CARD-ENGINE-RUN-121** — Where `R` is 20 or lower, when every start check has passed, `start` shall call the methods of the caller's `Wrappers` once each, in the order `source`, `egress`, `dlq`, `storage`, `tick`.
- [x] **NC-GYM-CARD-ENGINE-RUN-122** — If a method of the caller's `Wrappers` returns an error, then `start` shall return that error unchanged.
- [x] **NC-GYM-CARD-ENGINE-RUN-123** — If a method of the caller's `Wrappers` returns an error, then `start` shall create no sink file and not run the engine.
- [x] **NC-GYM-CARD-ENGINE-RUN-071** — When no savepoint image file exists in the run directory and its manifest is an ordinary one, `start` shall run the stream from its first record, whatever files the directory holds beside those `engine-design.md` §5.3 names.
- [x] **NC-GYM-CARD-ENGINE-RUN-124** — When a run that started without a savepoint image ends, `egress.bin` and `dlq.bin` shall hold only records that this run wrote, whatever they held before.
- [x] **NC-GYM-CARD-ENGINE-RUN-072** — When the images in a run directory pass `check_images`, `start` shall resume from them also when the partition, batch size or ring capacity differs from that of the run that wrote them.
- [x] **NC-GYM-CARD-ENGINE-RUN-073** — If savepoint image files exist in the run directory, none is valid and every start check up to the missing sinks passes, then `start` shall refuse at a start check with `NC-E-SAVEPOINT-INVALID` (exit code 65).
- [x] **NC-GYM-CARD-ENGINE-RUN-125** — When `start` returns `NC-E-SAVEPOINT-INVALID`, sink files that existed before the call shall have the bytes they had.
- [x] **NC-GYM-CARD-ENGINE-RUN-074** — If two valid savepoint images in the run directory have the same epoch and both pass `check_images`, then `start` shall refuse at a start check with `NC-E-INVARIANT` (exit code 70).
- [x] **NC-GYM-CARD-ENGINE-RUN-126** — If `Settlement` panics during a run, then `start` shall return the engine's `NC-E-INVARIANT` (exit code 70).
- [x] **NC-GYM-CARD-ENGINE-RUN-127** — If the `stop_at_epoch` given to `start` is not 0 and not above the epoch of the newest valid savepoint image, then `start` shall refuse at a start check with `NC-E-USAGE` (exit code 64).

## Outcome: resume point

- [x] **NC-GYM-CARD-ENGINE-RUN-075** — When the engine restores a savepoint image, `Outcome::resume.resumed` shall be true.
- [x] **NC-GYM-CARD-ENGINE-RUN-076** — When the engine restores no savepoint image, `Outcome::resume` shall be not resumed, epoch 0 and first record 0.
- [x] **NC-GYM-CARD-ENGINE-RUN-077** — When the engine restores a savepoint image, `Outcome::resume.first_record` shall be the index the engine passed to its last `seek` on the source.
- [x] **NC-GYM-CARD-ENGINE-RUN-078** — When the engine restores a savepoint image, `Outcome::resume.epoch` shall be the `sequence_id` of the record the engine pulled before its last `seek` on the source.
- [x] **NC-GYM-CARD-ENGINE-RUN-128** — `Outcome::resume` shall describe the calls the engine made, also when the source returned by the caller's `Wrappers::source` changes, delays or repeats them.
- [x] **NC-GYM-CARD-ENGINE-RUN-129** — Where `R` is 20 or lower, `start` shall forward every call the engine makes on the source, `sidecar_offset` and `restore_sidecar` included, to the source returned by `Wrappers::source`, and return that source's result to the engine.
- [x] **NC-GYM-CARD-ENGINE-RUN-079** — When the engine returns success, every field of `Outcome::report` shall equal the field of the engine's `RunReport`.
- [x] **NC-GYM-CARD-ENGINE-RUN-173** — If the restore of the pipeline of `assemble` would refuse the files of a run directory and every start check before step 9 passes, then `start` shall refuse at a start check, with no method of `Wrappers` called, no sink created and no byte of a file changed.
- [x] **NC-GYM-CARD-ENGINE-RUN-165** — When `start` returns an outcome, `Outcome::written` shall hold for each sink the number of records committed in the savepoint image the engine resumed from, 0 on a fresh start, plus `records_out` of the report for egress and `records_dlq` for dead letters.
- [x] **NC-GYM-CARD-ENGINE-RUN-175** — If, after the engine synced a sink in a run of `start`, the file of that sink is missing or its length in bytes is not exactly 128 times the records the engine left there at its restore plus those it has pushed since, then `start` shall return `CARD-E-CHANGED` (exit code 65), no `Outcome`, and shall write no byte of a savepoint image after that sync.
- [x] **NC-GYM-CARD-ENGINE-RUN-176** — If, when the engine pushes records to a sink in a run of `start`, the file of that sink is missing or its length in bytes is not exactly 128 times the records the engine left there at its restore plus those it has pushed since, then `start` shall return `CARD-E-CHANGED` (exit code 65) and no `Outcome`, and shall append none of these records and write no byte of a savepoint image after that.
- [x] **NC-GYM-CARD-ENGINE-RUN-166** — If the engine resumed from an epoch of which `check_images` had read no valid image in the same `start`, then `start` shall return `CARD-E-CHANGED` (exit code 65) and no `Outcome`.

## Outcome: verdict

- [x] **NC-GYM-CARD-ENGINE-RUN-080** — If a run without `stop_at_epoch` stops for a reason other than END_OF_STREAM, then the verdict of `start` shall list the failed check `EndCheck::Stop`.
- [x] **NC-GYM-CARD-ENGINE-RUN-081** — If, in a run without `stop_at_epoch`, `Outcome::resume.first_record` plus `records_in` differs from the number of records in `ingress.bin`, then the verdict of `start` shall list the failed check `EndCheck::RecordsRead`.
- [x] **NC-GYM-CARD-ENGINE-RUN-082** — If, after a run without `stop_at_epoch`, the `ingress_record_offset` of the valid savepoint image with the greatest epoch differs from the number of records in `ingress.bin` less one, then the verdict of `start` shall list the failed check `EndCheck::LastCommit`.
- [x] **NC-GYM-CARD-ENGINE-RUN-083** — If no valid savepoint image exists after a run without `stop_at_epoch`, then the verdict of `start` shall list the failed check `EndCheck::LastCommit` once, with `EndValue::NoImage` as the value found.
- [x] **NC-GYM-CARD-ENGINE-RUN-084** — If a run given `stop_at_epoch` `e` stops for a reason other than `StopAtEpoch(g)` with `g >= e`, then the verdict of `start` shall list the failed check `EndCheck::Stop`.
- [x] **NC-GYM-CARD-ENGINE-RUN-085** — When a run is given `stop_at_epoch`, the verdict of `start` shall list neither `EndCheck::RecordsRead` nor `EndCheck::LastCommit`.
- [x] **NC-GYM-CARD-ENGINE-RUN-086** — If `Expected::last_epoch` is given and differs from `last_epoch` in the `RunReport`, then the verdict of `start` shall list the failed check `EndCheck::LastEpoch`.
- [x] **NC-GYM-CARD-ENGINE-RUN-087** — If `Expected::egress_records` is given and differs from the number of records in `egress.bin` at the end of the run, then the verdict of `start` shall list the failed check `EndCheck::EgressRecords`.
- [x] **NC-GYM-CARD-ENGINE-RUN-088** — If `Expected::dead_letters` is given and differs from the number of records in `dlq.bin` at the end of the run, then the verdict of `start` shall list the failed check `EndCheck::DeadLetters`.
- [x] **NC-GYM-CARD-ENGINE-RUN-089** — Where a field of `Expected` is `None`, the verdict of `start` shall not list the check of that field.
- [x] **NC-GYM-CARD-ENGINE-RUN-090** — When several end checks fail, the verdict of `start` shall list each of them exactly once, also when the failure of one implies that of another.
- [x] **NC-GYM-CARD-ENGINE-RUN-130** — The verdict of `start` shall list failed checks in the order `Stop`, `RecordsRead`, `LastCommit`, `LastEpoch`, `EgressRecords`, `DeadLetters`.
- [x] **NC-GYM-CARD-ENGINE-RUN-131** — When no end check fails, the verdict of `start` shall be `Verdict::Pass`.
- [x] **NC-GYM-CARD-ENGINE-RUN-091** — When the verdict of `start` lists a failed check, the entry shall hold the value required and the value found.
- [x] **NC-GYM-CARD-ENGINE-RUN-092** — When the engine returns success and an end check fails, `start` shall return an `Outcome` and not an error.
- [x] **NC-GYM-CARD-ENGINE-RUN-132** — If reading a file that an end check to be made needs fails, other than a savepoint image file being absent, then `start` shall return the error `NC-E-IO` (exit code 74) and no `Outcome`.
- [x] **NC-GYM-CARD-ENGINE-RUN-142** — `start` shall read for the end checks only the files that the checks to be made need: the savepoint images for `LastCommit`, `egress.bin` for `EgressRecords` and `dlq.bin` for `DeadLetters`.
- [x] **NC-GYM-CARD-ENGINE-RUN-133** — `start` shall read images and sinks for the end checks from the files of the run directory, not through the values returned by the caller's `Wrappers`.
- [x] **NC-GYM-CARD-ENGINE-RUN-093** — `start` shall write nothing to standard output or standard error, except what Rust's panic hook prints when an operator or the tick handler panics.

## Files changed under a run

- [x] **NC-GYM-CARD-ENGINE-RUN-167** — If the path given to `Begun::note` leads to no directory or to another than at `Begun::note` when `Begun::check` or `Begun::check_dir` is called, then that function shall return `CARD-E-CHANGED` (exit code 65).
- [x] **NC-GYM-CARD-ENGINE-RUN-168** — If `check_inputs` refuses the run directory and options when `Begun::check` is called, then `Begun::check` shall return its error, which for an `ingress.bin` whose bytes differ from the manifest's SHA-256 is `CARD-E-INGRESS-MISMATCH` (exit code 65).
- [x] **NC-GYM-CARD-ENGINE-RUN-169** — If `ingress.manifest` holds an acceptable manifest other than the one given to `Begun::note` when `Begun::check` is called, then `Begun::check` shall return `CARD-E-CHANGED` (exit code 65).
- [x] **NC-GYM-CARD-ENGINE-RUN-170** — If `egress.bin` or `dlq.bin` is missing, or its length in bytes is not exactly 128 times the count given in `Written`, when `Begun::check` is called, then `Begun::check` shall return `CARD-E-CHANGED` (exit code 65) with a message that names the file, the length required and, where the file exists, the length found.
- [x] **NC-GYM-CARD-ENGINE-RUN-174** — If several of the conditions of `NC-GYM-CARD-ENGINE-RUN-167` to `NC-GYM-CARD-ENGINE-RUN-170` hold, then `Begun::check` shall return the error of the first in this order: directory, `check_inputs`, manifest, `egress.bin`, `dlq.bin`.
- [x] **NC-GYM-CARD-ENGINE-RUN-171** — When the directory, the ingress, the manifest and the lengths of both sinks are what `Begun::note` and `Written` say, `Begun::check` shall succeed.
- [x] **NC-GYM-CARD-ENGINE-RUN-172** — `Begun::note`, `Begun::check` and `Begun::check_dir` shall create, change and remove no file.

## Errors of the engine

- [x] **NC-GYM-CARD-ENGINE-RUN-096** — When the engine returns an error during `start`, `start` shall return that error with its code name and exit code unchanged.

## Rules version 7: reversal and clearing in parts

Design: `engine-design.md` §11.

### Operators

- [ ] **NC-GYM-CARD-ENGINE-OPS-111** — Where `R` is 7 or higher, `card.edge` shall return `REJECT` for a `CLEARING` or a `REVERSAL` that fails an application check of `rules-design.md` §3.4 with the additions of `../rules/approval-parts-design.md` §4, and `PASS` for every other one.
- [ ] **NC-GYM-CARD-ENGINE-OPS-112** — Where `R` is 7, `card.edge` shall return for every data record with a `category_code` other than 4 and 8 the verdict that it returns at `R` = 6.
- [ ] **NC-GYM-CARD-ENGINE-OPS-113** — Where `R` is 6 or lower, `card.edge` shall return `REJECT` for every data record with `category_code` 8 and for every `CLEARING` in which record byte 80 or 81 is not 0.
- [ ] **NC-GYM-CARD-ENGINE-OPS-114** — Where `R` is 7 or higher, when `card.issuer` receives a `CLEARING` leg, it shall change the addressed APPROVAL slot exactly as `../rules/approval-parts-design.md` §6 prescribes, whatever the state of the approval.
- [ ] **NC-GYM-CARD-ENGINE-OPS-115** — Where `R` is 7 or higher, when `card.issuer` receives a `REVERSAL` leg, it shall change the addressed APPROVAL slot exactly as `../rules/approval-parts-design.md` §6 prescribes, whatever the state of the approval.
- [ ] **NC-GYM-CARD-ENGINE-OPS-116** — Where `R` is 7 or higher, `card.issuer` shall return `DROP` for every `CLEARING` and every `REVERSAL` leg, whether or not the leg changed its slot.
- [ ] **NC-GYM-CARD-ENGINE-OPS-117** — Where `R` is 7 or higher, `card.network` and `card.limit` shall leave every slot byte and every scratch byte as they find it when they receive a `CLEARING` or a `REVERSAL` leg.
- [ ] **NC-GYM-CARD-ENGINE-OPS-118** — Where `R` is 7, the operators shall write for every record with a `category_code` other than 4 and 8 the slot bytes, scratch bytes, egress and dead letters that they write at `R` = 6 for the same record and the same slots.
- [ ] **NC-GYM-CARD-ENGINE-OPS-119** — Where `R` is 6 or lower, no operator shall write a byte in `24..32` of an APPROVAL slot.
- [ ] **NC-GYM-CARD-ENGINE-OPS-120** — Where `R` is 7 or higher, when a CHECKPOINT commits after a `CLEARING` or a `REVERSAL` that changed an APPROVAL slot, with no TICK between the two, the savepoint image shall hold `legs`, `clearing_amount`, `clearing_s`, `parts` and `reversed_amount` of that slot as `../rules/approval-parts-design.md` §6 leaves them.
- [ ] **NC-GYM-CARD-ENGINE-OPS-121** — If a part number above 31 or a `more` above 1 reaches `card.issuer` in a direct call at `R` 7 or higher, then it shall leave the slot unchanged and return `DROP` without a panic, in a build with overflow checks as well.

### Settlement

- [ ] **NC-GYM-CARD-ENGINE-TICK-061** — Where `R` is 7 to 12, when the runtime calls `Settlement` with an effective TICK, `Settlement` shall leave in every APPROVAL slot, and in `posted_balance`, `confirmed_holds`, `cycle_purchases` and `cycle_purchase_count` of every LEDGER slot before the closes of the step, what the five rules of `../rules/approval-parts-design.md` §7 give in their order, bit 4 of `flags` aside where `OFFERS` is 1.
- [ ] **NC-GYM-CARD-ENGINE-TICK-062** — Where `R` is 7 or 8, `Settlement` shall change no byte in `0..48` of an APPROVAL slot.
- [ ] **NC-GYM-CARD-ENGINE-TICK-063** — Where `R` is 8 or lower, `Settlement` shall leave byte 51 of every APPROVAL slot as it finds it.
- [ ] **NC-GYM-CARD-ENGINE-TICK-064** — Where `R` is 6 or lower, the bytes that `Settlement` writes at a TICK shall be the same for any content of bytes `24..32` and of the bits 3 to 7 of byte 0 of APPROVAL slots.
- [ ] **NC-GYM-CARD-ENGINE-TICK-065** — Where `R` is 7 or higher, `Settlement` shall return from an effective TICK without a panic for any content of the APPROVAL slots, a `posted` above `clearing_amount` and a `hold` below the rest included, in a build with overflow checks as well.

### Which approvals a step visits

- [ ] **NC-GYM-CARD-ENGINE-SETTLE-111** — Where `R` is 7 or higher, a slot shall be noted (`NC-GYM-CARD-ENGINE-SETTLE-070`) also when a `pull` returned a record with `category_code` 8 whose `domain_id` is that APPROVAL slot.
- [ ] **NC-GYM-CARD-ENGINE-SETTLE-112** — Where `R` is 7 to 12, `Settlement` shall treat an approval as due when, after the window close of the step, one of the rules *Confirm*, *Post*, *Release* and *Over-clearing* of `../rules/approval-parts-design.md` §7 would change it, taken in their order.
- [ ] **NC-GYM-CARD-ENGINE-SETTLE-113** — Where `R` is 7 or higher, when the only record for an approval since the last effective TICK is a `REVERSAL`, a `Settlement` made by `assemble` shall apply the release rule and the over-clearing rule to it at the next effective TICK, also when the TICK closes no day.
- [ ] **NC-GYM-CARD-ENGINE-SETTLE-114** — Where `R` is 7 to 12, in a build without debug assertions, when an approval that the release rule would change lies outside the request numbers `window_base ..= window_next − 1` of its account and has not been noted by the running process, a step that closes a day without a full scan shall neither release nor expire it, also when its term is over.
- [ ] **NC-GYM-CARD-ENGINE-SETTLE-115** — Where `R` is 7 to 12, in a build with debug assertions, if an approval is due at the end of a step that `Settlement` settled without a full scan, then `Settlement` shall panic within that step with a message that holds the slot and the TICK's `timestamp_ns`.
- [ ] **NC-GYM-CARD-ENGINE-SETTLE-116** — Where `R` is 7 or higher, when a run is resumed from a savepoint image committed between two parts of one approval, between a part and a `REVERSAL` of it, or between either and the step that ends its term, `Settlement` shall leave after every later step the table that an uninterrupted run leaves.

### Constants, start and layout

- [ ] **NC-GYM-CARD-ENGINE-RUN-271** — If `RunConstants::new` is given parameters with `R` 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 20 or 21 and an `N` above 2,047, then it shall refuse them with an error that names `N`, in the place that `engine-design.md` §5.1 gives to `N` in the order of refusals.
- [ ] **NC-GYM-CARD-ENGINE-RUN-272** — `RunConstants::new` shall accept parameters with `R` 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 20 or 21 and `N` 2,047 when it would accept them with `N` 1.
- [ ] **NC-GYM-CARD-ENGINE-RUN-273** — Where `R` is 6 or lower, `RunConstants::new` shall accept an `N` from 2,048 to 65,535 when it would accept the same parameters with `N` 1 and `slot_count` stays at most `2^32 − 1`.
- [ ] **NC-GYM-CARD-ENGINE-RUN-274** — `RULES_VERSIONS` of module `wire` shall hold the numbers 1 to 18, 20 and 21 and no other.
- [ ] **NC-GYM-CARD-ENGINE-RUN-275** — If the rules version of `ingress.manifest` is 7 and `Options::apply_version` is given and is not 7, then `start`, `check_inputs` and `applied_constants` shall each refuse with `CARD-E-VERSION` (exit code 64), whatever `stop_at_epoch` and `unchecked_change` are.
- [ ] **NC-GYM-CARD-ENGINE-RUN-276** — If the rules version of `ingress.manifest` is lower than 7 and `Options::apply_version` is 7, then `start`, `check_inputs` and `applied_constants` shall each refuse with `CARD-E-VERSION` (exit code 64), whatever `stop_at_epoch` and `unchecked_change` are.
- [ ] **NC-GYM-CARD-ENGINE-RUN-277** — `RecordKind::from_code` shall give `Some(RecordKind::Reversal)` for code 8 at rules versions 7 to 18, 20 and 21 and `None` for it at every version from 1 to 6.
- [ ] **NC-GYM-CARD-ENGINE-RUN-278** — `fields`, `field`, `reserved` and `byte_name` of module `wire` shall answer at rules version 7 for APPROVAL with the fields `parts` at offset 24 and `reversed_amount` at offset 28, each of width 4, and with `1..2`, `32..48` and `51..52` as the reserved ranges, and for every other kind of slot as at rules version 6.

## Rules version 8: interest

Design: `engine-design.md` §12.

### Operators

- [ ] **NC-GYM-CARD-ENGINE-OPS-131** — Where `R` is 8 or higher, `card.edge` shall return `REJECT` for an `ACCOUNT_OPEN` whose `cycle_day` lies outside `1 ..= 28`, whose `rate` (`u16` at record byte 66) is above 10,000, or in which record byte 65 or one of the record bytes 68 to 127 is not 0, and `PASS` for every other `ACCOUNT_OPEN` that passes the checks of `rules-design.md` §3.4 on its address and amount.
- [ ] **NC-GYM-CARD-ENGINE-OPS-132** — Where `R` is 8, the operators shall write for every record with a `category_code` other than 1 the slot bytes, scratch bytes, egress and dead letters that they write at `R` = 7 for the same record and the same slots.
- [ ] **NC-GYM-CARD-ENGINE-OPS-133** — Where `R` is 8 or higher, when `card.issuer` receives an `ACCOUNT_OPEN` for an AUTH slot whose `status` is 0, it shall write the record's `rate` into bytes `6..8` of the slot, beside what `rules-design.md` §5.1 prescribes.
- [ ] **NC-GYM-CARD-ENGINE-OPS-134** — Where `R` is 8 or higher, when `card.issuer` receives an `ACCOUNT_OPEN` for an AUTH slot whose `status` is not 0, it shall leave bytes `6..8` of the slot unchanged, whatever the record's `rate` is.
- [ ] **NC-GYM-CARD-ENGINE-OPS-135** — No operator shall write a byte in `40..48` of a LEDGER slot, at any `R`.
- [ ] **NC-GYM-CARD-ENGINE-OPS-136** — Where `R` is 8 or higher, the slot bytes and the verdict of `card.issuer` for an `AUTH_DECIDE` shall be the same for any content of bytes `6..8` of the addressed AUTH slot.
- [ ] **NC-GYM-CARD-ENGINE-OPS-137** — Where `R` is 8 or higher, if an `ACCOUNT_OPEN` with a `rate` above 10,000 reaches `card.issuer` in a direct call, then it shall return without a panic and leave bytes `32..64` of the slot unchanged, in a build with overflow checks as well.

### Settlement

- [ ] **NC-GYM-CARD-ENGINE-TICK-071** — Where `R` is 8, when the runtime calls `Settlement` with an effective TICK, `Settlement` shall leave the slot table exactly as `rules-design.md` §6 together with `../rules/approval-life-design.md` §5, `../rules/mid-year-rule-design.md` §6, `../rules/stand-in-design.md` §6, `../rules/approval-parts-design.md` §7 and `../rules/interest-design.md` §6 prescribe for the TICK's `timestamp_ns` and the run constants.
- [ ] **NC-GYM-CARD-ENGINE-TICK-072** — Where `R` is 8, `Settlement` shall change no byte outside those that it may change at `R` = 7 (`NC-GYM-CARD-ENGINE-TICK-043`) and bytes `40..48` and `57..58` of LEDGER slots and `56..64` of STATEMENT slots.
- [ ] **NC-GYM-CARD-ENGINE-TICK-073** — Where `R` is 7 or lower, the bytes that `Settlement` writes at a TICK shall be the same for any content of bytes `6..8` of AUTH slots, bytes `40..48` and `57..58` of LEDGER slots and bytes `56..64` of STATEMENT slots.
- [ ] **NC-GYM-CARD-ENGINE-TICK-074** — Where `R` is 8, when a step that does not end at 00:00 UTC posts a further part to an approval with a `posted` other than 0 and closes a day, `Settlement` shall leave out of the day's addition to `LEDGER.interest_sum` the amount that this step added to `posted`, and only that amount.
- [ ] **NC-GYM-CARD-ENGINE-TICK-075** — Where `R` is 8 or higher, when a cycle closes for a charged account without a running offer, with a `LEDGER.interest_sum` of 4,600,000,000,000,000,000 and an `AUTH.rate` of 10,000, `Settlement` shall add 12,602,739,726,027,397 to its `posted_balance`, in a build with overflow checks as well.
- [ ] **NC-GYM-CARD-ENGINE-TICK-076** — Where `R` is 8 or higher, at an effective TICK that closes a day, `Settlement` shall make the addition to `LEDGER.interest_sum` for every open account, also when no record of the running process has addressed a slot of it.
- [ ] **NC-GYM-CARD-ENGINE-TICK-077** — Where `R` is 8 or higher and `OFFERS` is not 1, when a table that no stream produces makes one closed day both the `due_day` of an open account's last statement and the day of its next cycle close, `Settlement` shall make the full-balance test before the close, so that `flags` of the new statement has bit 1 (`NO_GRACE`) set when the test fails.
- [ ] **NC-GYM-CARD-ENGINE-TICK-078** — Where `R` is 8 or higher, `Settlement` shall return from an effective TICK without a panic for any `LEDGER.grace` and any `AUTH.rate`, and for any `LEDGER.interest_sum` and `posted_balance` within the bounds of `../rules/interest-design.md` §5, in a build with overflow checks as well.
- [ ] **NC-GYM-CARD-ENGINE-TICK-079** — The source of `Settlement` shall contain no floating-point type and no floating-point literal.

### What a step keeps

- [ ] **NC-GYM-CARD-ENGINE-SETTLE-131** — Where `R` is 8 or higher, when a run is resumed from a savepoint image committed between two days of a cycle, between the due day of a statement and the next cycle close, or between two parts of one approval, `Settlement` shall leave after every later step the table that an uninterrupted run leaves.
- [ ] **NC-GYM-CARD-ENGINE-SETTLE-132** — Where `R` is 8 or higher, `Settlement` shall hold no part of a sum of daily balances, no mark of grace and no rate from one TICK to the next.
- [ ] **NC-GYM-CARD-ENGINE-SETTLE-133** — Where `R` is 8 or higher, the bytes that `Settlement` writes into the AUTH, LEDGER and STATEMENT slots at a TICK shall be the same whether the step visits every approval or the noted ones alone.

### Constants, start and layout

- [ ] **NC-GYM-CARD-ENGINE-RUN-291** — `RecordKind::from_code` shall give at rules version 8 for every code what it gives at rules version 7.
- [ ] **NC-GYM-CARD-ENGINE-RUN-292** — `fields`, `field`, `reserved` and `byte_name` of module `wire` shall answer at rules version 8 for AUTH with the field `rate` at offset 6, of width 2, for LEDGER with the fields `interest_sum` at offset 40, of width 8, and `grace` at offset 57, of width 1, for STATEMENT with the field `interest_sum` at offset 56, of width 8, with `39..40` and `46..64` as the reserved ranges of AUTH, `28..32` and `60..64` as those of LEDGER and none for STATEMENT, and for every other kind of slot as at rules version 7.
- [ ] **NC-GYM-CARD-ENGINE-RUN-293** — If the rules version of `ingress.manifest` is 8 and `Options::apply_version` is given and is not 8, then `start`, `check_inputs` and `applied_constants` shall each refuse with `CARD-E-VERSION` (exit code 64), whatever `stop_at_epoch` and `unchecked_change` are.
- [ ] **NC-GYM-CARD-ENGINE-RUN-294** — If the rules version of `ingress.manifest` is lower than 8 and `Options::apply_version` is 8, then `start`, `check_inputs` and `applied_constants` shall each refuse with `CARD-E-VERSION` (exit code 64), whatever `stop_at_epoch` and `unchecked_change` are.

## Rules version 9: merchant refunds

Design: `engine-design.md` §13. "Waits" and "credited" are the words of `../rules/refunds-specs.md`. A full scan is that of `engine-design.md` §4.1. The bytes and the outcome of a refund are those of `../rules/refunds-specs.md`; the lines here say which part of the program brings them about.

### Operators

- [ ] **NC-GYM-CARD-ENGINE-OPS-151** — Where `R` is 9 or higher, `card.edge` shall return `REJECT` for a `REFUND` that fails an application check of `rules-design.md` §3.4 with the additions of `../rules/refunds-design.md` §4, and `PASS` for every other one.
- [ ] **NC-GYM-CARD-ENGINE-OPS-152** — Where `R` is 9, the operators shall return for every data record with a `category_code` other than 11 the verdicts, and write the slot bytes, scratch bytes, egress and dead letters, that they return and write at `R` = 8 for the same record and the same slots.
- [ ] **NC-GYM-CARD-ENGINE-OPS-153** — Where `R` is 9 or higher, when `card.issuer` receives a `REFUND` leg, it shall change the addressed REFUND slot exactly as `../rules/refunds-design.md` §6 prescribes and return `DROP`, whether or not the leg changed the slot.
- [ ] **NC-GYM-CARD-ENGINE-OPS-154** — Where `R` is 9 or higher, `card.network` and `card.limit` shall leave every slot byte and every scratch byte as they find it when they receive a `REFUND` leg.
- [ ] **NC-GYM-CARD-ENGINE-OPS-155** — Where `R` is 9 to 13, when a CHECKPOINT commits after a `REFUND` that changed a REFUND slot, with no TICK between the two, the savepoint image shall hold bytes 0 to 19 of that slot as `../rules/refunds-design.md` §6 leaves them and 0 in its bytes 48 to 59.

### Settlement

- [ ] **NC-GYM-CARD-ENGINE-TICK-091** — Where `R` is 9 or 10, when the runtime calls `Settlement` with an effective TICK, `Settlement` shall leave the slot table exactly as the documents that `NC-GYM-CARD-ENGINE-TICK-071` names prescribe together with `../rules/refunds-design.md` §7 and §11, whose order and rules go before theirs, for the TICK's `timestamp_ns` and the run constants; for a `Settlement` made by `assemble`, where since its last effective TICK only the operators, on records of its source, have changed the table.
- [ ] **NC-GYM-CARD-ENGINE-TICK-092** — Where `R` is 9 or 10, `Settlement` shall change no byte outside those that `NC-GYM-CARD-ENGINE-TICK-072` names for `R` = 8, bytes `32..36` and `51..52` of APPROVAL slots and bytes `48..51` and `52..60` of REFUND slots.
- [ ] **NC-GYM-CARD-ENGINE-TICK-093** — Where `R` is 9 or higher, `Settlement` shall return from an effective TICK without a panic for any content of the REFUND slots and of bytes `32..36` and `51..52` of the APPROVAL slots, an `approval_slot` that names no approval of the account included, in a build with overflow checks as well.
- [ ] **NC-GYM-CARD-ENGINE-TICK-094** — Where `R` is 9 or higher, a `Settlement` that has noted the slots of every accepted record since the last effective TICK and one that makes a full scan shall leave the same table after the same TICK.
- [ ] **NC-GYM-CARD-ENGINE-TICK-095** — Where `R` is 9 or higher, when a table that no stream produces makes one closed day `d` both the `due_day` of an open account's last statement and, by `dom(d) = cycle_day`, the day of its next cycle close, with `cycles_closed` 1, `C` at least 2, `minimum_due` 2,500, `late_fee` 0 and a `new_balance` of at least 2,500 on that statement, `cycle_payments`, `payments_window`, `past_due` and `cycle_late_fee` 0, no received REFUND slot of the account and no DISPUTE slot of it with a claim, and `LATE_FEE_FIRST` 2,000, `Settlement` shall, at an effective TICK that closes day `d` alone, set `flags` of the new statement to 3 (`PAST_DUE` and `NO_GRACE`) and its `late_fee` to 2,000, because the due test and the full-balance test of a day come before its cycle close.
- [ ] **NC-GYM-CARD-ENGINE-TICK-096** — Where `R` is 9 or higher, when a due test fails for an account that has no `late_fee` other than 0 on any statement, `Settlement` shall set its `cycle_late_fee` to 3,000 where the required amount of the last statement (`../rules/refunds-specs.md`, *Words*; from `R` = 11 on `U` of `DISP-087`) is 65,536 and `LATE_FEE_FIRST` is 3,000, and to 65,535 where that required amount is 65,536 or 4,294,967,295 and `LATE_FEE_FIRST` is 65,535.
- [ ] **NC-GYM-CARD-ENGINE-TICK-097** — Where `R` is 9 or higher, when a step that does not end at 00:00 UTC posts an amount to an approval, credits a refund that names the approval and closes a day, `Settlement` shall leave out of the day's addition to `LEDGER.interest_sum`, on behalf of the approval, what `NC-GYM-CARD-RULES-REFUND-086` leaves of that amount, and only that.

### Which refunds wait

- [ ] **NC-GYM-CARD-ENGINE-SETTLE-141** — Where `R` is 9 or higher, a REFUND slot shall be noted when a `pull` of the source returned a record with `category_code` 11 whose `domain_id` is that slot.
- [ ] **NC-GYM-CARD-ENGINE-SETTLE-142** — Where `R` is 9 or higher, a full scan shall read, beside the `A × N` approvals, each of the `A × F` REFUND slots once and credit every refund that waits.
- [ ] **NC-GYM-CARD-ENGINE-SETTLE-143** — Where `R` is 9 or higher, when a run is resumed from a savepoint image that holds a refund as received and not credited, `Settlement` shall credit it once, at the first effective TICK of the resumed run, also when the ingress after the image holds no `REFUND` record.
- [ ] **NC-GYM-CARD-ENGINE-SETTLE-144** — Where `R` is 9 or higher, when several refunds of an account wait at an effective TICK, `Settlement` shall credit them in ascending refund number, whatever the order in which their slots were noted.
- [ ] **NC-GYM-CARD-ENGINE-SETTLE-145** — Where `R` is 9 or higher, in a build with debug assertions, if a refund still waits at the end of a step that `Settlement` settled without a full scan, then `Settlement` shall panic within that step with a message that holds the slot and the TICK's `timestamp_ns`.
- [ ] **NC-GYM-CARD-ENGINE-SETTLE-146** — Where `R` is 9 or higher, when a run is resumed from a savepoint image committed between a posting to an approval and a refund that names it, between two refunds of it, or between a refund and the due day of the last statement, `Settlement` shall leave after every later step the table that an uninterrupted run leaves.

### Constants, start and layout

- [ ] **NC-GYM-CARD-ENGINE-RUN-301** — If `RunConstants::new` is given parameters with `R` 9 or higher and a `refunds_per_account` above 65,535, then it shall refuse them with an error that names `refunds_per_account`, after the refusal of `N` and before that of the size of the table.
- [ ] **NC-GYM-CARD-ENGINE-RUN-302** — If `RunConstants::new` is given parameters with `R` 9 or higher for which `1 + A × (2 + C + N + F)` exceeds `2^32 − 1`, then it shall refuse them, also when `1 + A × (2 + C + N)` does not exceed it.
- [ ] **NC-GYM-CARD-ENGINE-RUN-303** — If the rules version of `ingress.manifest` is 9 or higher and its `refunds_most_per_account` is above its `refunds_per_account`, then `start` and `check_inputs` shall each refuse with `CARD-E-MANIFEST` (exit code 65), before a record is applied and before a file of the run is created or changed.
- [ ] **NC-GYM-CARD-ENGINE-RUN-304** — `RecordKind::from_code` shall give `Some(RecordKind::Refund)` for code 11 at rules version 9 and `None` for it at every lower version, `None` for the codes 9 and 10 at version 9, and for the codes 1 to 8 at version 9 what it gives at version 8.
- [ ] **NC-GYM-CARD-ENGINE-RUN-305** — `RunConstants::locate` shall give from rules version 9 on for each slot `1 + A × (2 + C + N) + a × F + k` with `k < F` the `SlotId::Refund` with account `a` and number `k`, and for each slot below them what it gives at version 8.
- [ ] **NC-GYM-CARD-ENGINE-RUN-306** — `fields`, `field`, `reserved` and `byte_name` of module `wire` shall answer at rules version 9 for APPROVAL as at version 8 with the fields `last_cycle_posted` at offset 32, of width 4, and `last_cycle` at offset 51, of width 1, added and the reserved ranges `1..2` and `36..48`, for REFUND with the ten fields of `../rules/refunds-design.md` §5.1 and the reserved ranges `1..4`, `20..48`, `51..52` and `60..64`, and for every other kind of slot as at rules version 8.
- [ ] **NC-GYM-CARD-ENGINE-RUN-307** — If the rules version of `ingress.manifest` is 9 and `Options::apply_version` is given and is not 9, then `start`, `check_inputs` and `applied_constants` shall each refuse with `CARD-E-VERSION` (exit code 64), whatever `stop_at_epoch` and `unchecked_change` are.
- [ ] **NC-GYM-CARD-ENGINE-RUN-308** — If the rules version of `ingress.manifest` is lower than 9 and `Options::apply_version` is 9, then `start`, `check_inputs` and `applied_constants` shall each refuse with `CARD-E-VERSION` (exit code 64), whatever `stop_at_epoch` and `unchecked_change` are.

## Rules version 10: how a card was presented

Design: `engine-design.md` §14. An *authorization leg* is an `AUTH_DECIDE` or an `AUTH_RECORD`. *Well formed*, *proven*, *claimed* and *refused* are the words of `../rules/front-of-path-design.md` §1, `entry_mode` and `evidence` the payload bytes 20 and 21 of an authorization leg, and `presentation` byte 1 of an APPROVAL slot, all in a run with `R` 10 or higher. These lines end at `R` = 9:

| Line | Its counterpart where `R` is 10 or higher |
|---|---|
| `NC-GYM-CARD-ENGINE-OPS-003` | `NC-GYM-CARD-ENGINE-OPS-161` |
| `NC-GYM-CARD-ENGINE-OPS-079` | `NC-GYM-CARD-ENGINE-OPS-181` |
| `NC-GYM-CARD-ENGINE-OPS-008` | `NC-GYM-CARD-ENGINE-OPS-164`, `NC-GYM-CARD-ENGINE-OPS-165` |
| `NC-GYM-CARD-ENGINE-OPS-028` | `NC-GYM-CARD-ENGINE-OPS-164`, `NC-GYM-CARD-ENGINE-OPS-165`, `NC-GYM-CARD-ENGINE-OPS-182` |
| `NC-GYM-CARD-ENGINE-OPS-152` | `NC-GYM-CARD-ENGINE-OPS-162`, `NC-GYM-CARD-ENGINE-OPS-163`, `NC-GYM-CARD-ENGINE-OPS-167`, `NC-GYM-CARD-ENGINE-OPS-173`, `NC-GYM-CARD-ENGINE-OPS-174` |

The numbers 168 to 172 and 175 of `NC-GYM-CARD-ENGINE-OPS` are not in use and are not given again.

### Operators

- [ ] **NC-GYM-CARD-ENGINE-OPS-161** — Where `R` is 10 or higher, `card.edge` shall declare `owned_slot_bytes = 0` and `owned_scratch_bytes = 1`, the mask of `op_scratch[0]`.
- [ ] **NC-GYM-CARD-ENGINE-OPS-181** — Where `R` is 10 or 11, the intake chain shall have the operators, names, order and slot masks that it has at `R` = 9, and every operator but `card.edge` the scratch bytes that it has there.
- [ ] **NC-GYM-CARD-ENGINE-OPS-162** — Where `R` is 10, `card.edge` shall return `REJECT` for an authorization leg that fails an application check of `rules-design.md` §3.4 or is malformed by `../rules/front-of-path-design.md` §2, `PASS` for an authorization leg that is proven or claimed, and for every other data record the verdict that it returns at `R` = 9.
- [ ] **NC-GYM-CARD-ENGINE-OPS-163** — Where `R` is 10 or higher, when `card.edge` returns `PASS` for an `AUTH_DECIDE` or `AUTH_RECORD` leg, it shall set `op_scratch[0]` to 1 where the leg is proven and to 2 where it is claimed, each by `../rules/front-of-path-design.md` §3 and §4.
- [ ] **NC-GYM-CARD-ENGINE-OPS-164** — Where `R` is 10 or higher, when `card.edge` returns `REJECT`, it shall leave every byte of the record and of the addressed slot unchanged.
- [ ] **NC-GYM-CARD-ENGINE-OPS-165** — Where `R` is 10 or higher, when a data record is no authorization leg, `card.edge` shall leave every byte of the record and of the addressed slot unchanged, and for an authorization leg that passes every byte but `op_scratch[0]`.
- [ ] **NC-GYM-CARD-ENGINE-OPS-182** — Where `R` is 10 or higher, `card.network` and `card.issuer` shall leave every byte of a record unchanged, except that `card.network` may write `op_scratch[1]`.
- [ ] **NC-GYM-CARD-ENGINE-OPS-166** — Where `R` is 10 or higher, the verdict of `card.edge` and the byte it writes shall be the same for any content of the addressed slot.
- [ ] **NC-GYM-CARD-ENGINE-OPS-167** — Where `R` is 10 or higher, when an authorization leg is well formed and refused, `card.edge` shall return `REJECT`, whatever its `issuer`, its `answer_ms` and the addressed slot hold.
- [ ] **NC-GYM-CARD-ENGINE-OPS-173** — Where `R` is 10 to 19, when `card.issuer` receives an `AUTH_RECORD` leg for an APPROVAL slot whose `legs` has bit 0 clear, it shall write into byte 1 of the slot the `entry_mode` of the leg in bits 0 to 2, bits 1 and 2 of its `evidence` in bits 3 and 4 and, in bits 5 and 6, `op_scratch[0]` where that is 1 or 2 and 3 otherwise.
- [ ] **NC-GYM-CARD-ENGINE-OPS-183** — Where `R` is 10 or higher, when `card.issuer` receives an `AUTH_RECORD` leg for an APPROVAL slot whose `legs` has bit 0 set, it shall leave byte 1 of the slot unchanged.
- [ ] **NC-GYM-CARD-ENGINE-OPS-174** — Where `R` is 10 or 11, when `card.network`, `card.limit` and `card.issuer` receive an `AUTH_DECIDE` leg, each shall return the verdict and write the slot bytes and the scratch byte that it returns and writes at `R` = 9 for the same slot and the same record with zero in payload bytes `20..32`, whatever `op_scratch[0]` holds.
- [ ] **NC-GYM-CARD-ENGINE-OPS-176** — Where `R` is 9 or lower, no operator shall write byte 1 of an APPROVAL slot or `op_scratch[0]`.
- [ ] **NC-GYM-CARD-ENGINE-OPS-177** — Where `R` is 10 or higher, `card.edge` shall compute an evidence value with two calls of the compression function of SHA-256, from two states that it was built with.
- [ ] **NC-GYM-CARD-ENGINE-OPS-178** — Where `R` is 10 or higher, after warm-up `card.edge` shall make no heap allocation for a record.
- [ ] **NC-GYM-CARD-ENGINE-OPS-179** — Where `R` is 10 or higher, `card.edge` shall return without a panic for every record of 128 bytes, in a build with overflow checks as well.
- [ ] **NC-GYM-CARD-ENGINE-OPS-180** — Where `R` is 10 or higher, when a run is resumed from a savepoint image committed between the two legs of a request, or between a refused request and a later request with the same request number, the slots, the egress and the dead letters after it shall be those of an uninterrupted run.

### Settlement

- [ ] **NC-GYM-CARD-ENGINE-TICK-101** — Where `R` is 10, `Settlement` shall leave after an effective TICK every byte of the slot table as it leaves it at `R` = 9 for the same table, the same TICK and equal other run constants, `presentation` (byte 1 of every APPROVAL slot) unchanged.
- [ ] **NC-GYM-CARD-ENGINE-SETTLE-161** — Where `R` is 10 to 16, an approval shall be noted, and be due, and a REFUND slot be noted, exactly when it is at `R` = 9.

### Versions, bytes and refusals

- [ ] **NC-GYM-CARD-ENGINE-RUN-321** — `RecordKind::all(10)` shall return the nine kinds of `RecordKind::all(9)`, and `RecordKind::from_code` give for every code at rules version 10 what it gives at 9.
- [ ] **NC-GYM-CARD-ENGINE-RUN-322** — `wire::fields`, `wire::field`, `wire::reserved` and `wire::byte_name` shall give byte 1 of an APPROVAL slot as the field `presentation` at rules version 10 and as a reserved byte at every rules version below 10, and every other byte at 10 as at 9.
- [ ] **NC-GYM-CARD-ENGINE-RUN-323** — `RunConstants::new` shall accept parameters with `R` = 10 exactly when it accepts them with `R` = 9, and otherwise refuse them with the name of the same parameter.
- [ ] **NC-GYM-CARD-ENGINE-RUN-324** — If the rules version of `ingress.manifest` is 10 and `Options::apply_version` is given and is not 10, then `start` and `check_inputs` shall refuse with `CARD-E-VERSION` (exit code 64), whatever `unchecked_change` is.
- [ ] **NC-GYM-CARD-ENGINE-RUN-325** — If the rules version of `ingress.manifest` is not 10 and `Options::apply_version` is 10, then `start` and `check_inputs` shall refuse with `CARD-E-VERSION` (exit code 64), whatever `unchecked_change` is.

## Rules version 11: disputes

Design: `engine-design.md` §15. `DISP-…` names a line of `../rules/disputes-specs.md`.

- [ ] **NC-GYM-CARD-ENGINE-OPS-191** — Where `R` is 11 or higher, `card.edge` shall return `REJECT` for a record of kind 9 or 10 that meets one of the conditions of `DISP-018` to `DISP-025` or fails the checks of `rules-design.md` §3.4 on its amount and time, and `PASS` for every other record of these kinds.
- [ ] **NC-GYM-CARD-ENGINE-OPS-192** — Where `R` is 11 or higher, if a data record of a kind other than 9 and 10 has the id of a DISPUTE slot as its `domain_id`, or an `AUTH_DECIDE`, `AUTH_RECORD`, `CLEARING` or `REVERSAL` has one as its `approval_slot`, then `card.edge` shall return `REJECT`.
- [ ] **NC-GYM-CARD-ENGINE-OPS-193** — Where `R` is 11 or higher, when `card.issuer` receives a record of kind 9 or 10 that `card.edge` has passed, it shall change bytes `0..27` of the addressed DISPUTE slot as `DISP-038` to `DISP-041` state, and no other byte.
- [ ] **NC-GYM-CARD-ENGINE-OPS-194** — Where `R` is 11 or higher, `card.network` and `card.limit` shall write no slot byte for a record of kind 9 or 10.
- [ ] **NC-GYM-CARD-ENGINE-OPS-195** — No operator shall write a byte in `27..64` of a DISPUTE slot, at any `R`.
- [ ] **NC-GYM-CARD-ENGINE-OPS-196** — Where `R` is 11, the operators shall write for every record with a `category_code` other than 9 and 10 whose `domain_id` and `approval_slot` are not those of a DISPUTE slot the slot bytes, scratch bytes, egress and dead letters that they write at `R` = 10 for the same record and the same slots.
- [ ] **NC-GYM-CARD-ENGINE-OPS-197** — Where `R` is 11 or higher, if a record of kind 9 or 10 with any payload reaches `card.issuer` in a direct call, then it shall return without a panic and leave bytes `27..64` of the slot unchanged, in a build with overflow checks as well.
- [ ] **NC-GYM-CARD-ENGINE-TICK-111** — Where `R` is 11, when the runtime calls `Settlement` with an effective TICK, `Settlement` shall leave the slot table exactly as `NC-GYM-CARD-ENGINE-TICK-091` prescribes for `R` = 10 with the changes that `../rules/disputes-design.md` §5 to §10 and §13.1 prescribe, in the order of `DISP-042`.
- [ ] **NC-GYM-CARD-ENGINE-TICK-112** — Where `R` is 11, `Settlement` shall change no byte outside those that `NC-GYM-CARD-ENGINE-TICK-092` names for `R` = 10, bytes `28..32` of REFUND slots, and bytes `27..64` of DISPUTE slots.
- [ ] **NC-GYM-CARD-ENGINE-TICK-113** — Where `R` is 11 or higher, at an effective TICK that closes a day, `Settlement` shall end every open dispute whose `resolve_on` is that day, also when no record of the running process has addressed a slot of its account.
- [ ] **NC-GYM-CARD-ENGINE-TICK-114** — Where `R` is 11 or higher, when a dispute is credited on an account that has 121 cut statements, a late fee and interest on each of them after the first, and 8 ended disputes with a credit in 8 different cycles, `Settlement` shall evaluate no value of `../rules/disputes-specs.md` that is defined for an account, one or two statements and a level more than once in a judging of the account.
- [ ] **NC-GYM-CARD-ENGINE-TICK-115** — Where `R` is 11, `Settlement` shall leave in the AUTH, LEDGER, STATEMENT, APPROVAL and REFUND slots of an account without a dispute that was opened the bytes that it leaves there at `R` = 10 for the same table and TICK.
- [ ] **NC-GYM-CARD-ENGINE-TICK-116** — Where `R` is 11 or higher, `Settlement` shall return from an effective TICK without a panic for any content of the DISPUTE and REFUND slots beside AUTH, LEDGER and STATEMENT slots within the bounds of `DISP-037`, in a build with overflow checks as well.
- [ ] **NC-GYM-CARD-ENGINE-SETTLE-171** — Where `R` is 11 or higher, when a run is resumed from a savepoint image committed while a dispute is open, between the notice and the due day of a statement, on the day before `resolve_on`, in the cycle of a credit, or between a dispute and a refund of one purchase, `Settlement` shall leave after every later step the table that an uninterrupted run leaves.
- [ ] **NC-GYM-CARD-ENGINE-SETTLE-172** — Where `R` is 11 or higher, `Settlement` shall hold no value of the kept book and no list of disputes from one TICK to the next that the outcome of a later step depends on.
- [ ] **NC-GYM-CARD-ENGINE-RUN-331** — `RecordKind::all(11)` shall return the nine kinds of `RecordKind::all(10)` and after them `DisputeClaim` and `DisputeVerdict`, and `RecordKind::from_code` give at rules version 11 `Some(RecordKind::DisputeClaim)` for code 9, `Some(RecordKind::DisputeVerdict)` for code 10 and for every other code what it gives at rules version 10, and `None` for codes 9 and 10 at every version from 1 to 10.
- [ ] **NC-GYM-CARD-ENGINE-RUN-332** — `fields`, `field`, `reserved` and `byte_name` of module `wire` shall answer at rules version 11 for a DISPUTE slot with the fields of `DISP-031` and no reserved range, and for a REFUND slot with the field `debit` at offset 28, of width 4, added and the reserved ranges `1..4`, `20..28`, `32..48`, `51..52` and `60..64`, for a STATEMENT slot with bit 2 of `flags` as `IN_DISPUTE`, and for every other byte as at rules version 10.
- [ ] **NC-GYM-CARD-ENGINE-RUN-333** — `RunConstants::new` shall accept from rules version 11 on every `disputes_per_account` from 0 to 65,535 with which `slot_count` stays within `2^32 − 1`, and refuse every other with an error that names `D` or `slot_count`.
- [ ] **NC-GYM-CARD-ENGINE-RUN-334** — For every slot id `h` below `slot_count` of a run of rules version 11 or higher, `RunConstants` shall give the kind DISPUTE exactly when `h > A × (2 + C + N + F)`, with the account and the number of `DISP-010`.
- [ ] **NC-GYM-CARD-ENGINE-RUN-335** — If the rules version of `ingress.manifest` is 11 and `Options::apply_version` is given and is not 11, then `start`, `check_inputs` and `applied_constants` shall each refuse with `CARD-E-VERSION` (exit code 64), whatever `stop_at_epoch` and `unchecked_change` are.
- [ ] **NC-GYM-CARD-ENGINE-RUN-336** — If the rules version of `ingress.manifest` is not 11 and `Options::apply_version` is 11, then `start`, `check_inputs` and `applied_constants` shall each refuse with `CARD-E-VERSION` (exit code 64), whatever `stop_at_epoch` and `unchecked_change` are.
- [ ] **NC-GYM-CARD-ENGINE-RUN-337** — If the rules version of `ingress.manifest` is 11 or higher and its `disputes_most_per_account` is above its `disputes_per_account`, then `start` and `check_inputs` shall each refuse with `CARD-E-MANIFEST` (exit code 65), before a record is applied and before a file of the run is created or changed.

## Rules version 12: tokens and virtual card numbers

Design: `engine-design.md` §16. *Number*, *class*, *token*, *virtual card* and *good* are the words of `../rules/tokens-design.md` §1 and §5.1; `token_1`, `token_2`, `card_left` and `card_word` are the bytes `48..52`, `52..56`, `56..60` and `60..64` of an AUTH slot. A `CREDENTIAL` is the record kind with `category_code` 12, in a run with `R` 12 or higher. These lines end below `R` = 12:

| Line | Its counterpart where `R` is 12 or higher |
|---|---|
| `NC-GYM-CARD-ENGINE-OPS-004` | `NC-GYM-CARD-ENGINE-OPS-211` |
| `NC-GYM-CARD-ENGINE-OPS-005` | `NC-GYM-CARD-ENGINE-OPS-212` |
| `NC-GYM-CARD-ENGINE-OPS-174` | `NC-GYM-CARD-ENGINE-OPS-218`, `NC-GYM-CARD-ENGINE-OPS-219`, `NC-GYM-CARD-ENGINE-OPS-222` |
| `NC-GYM-CARD-ENGINE-OPS-181` | `NC-GYM-CARD-ENGINE-OPS-213` |
| `NC-GYM-CARD-ENGINE-OPS-162` | `NC-GYM-CARD-ENGINE-OPS-214` |
| `NC-GYM-CARD-ENGINE-OPS-083`, `NC-GYM-CARD-ENGINE-OPS-084` | `NC-GYM-CARD-ENGINE-OPS-223` |
| `NC-GYM-CARD-ENGINE-OPS-088` | `NC-GYM-CARD-ENGINE-OPS-215`, `NC-GYM-CARD-ENGINE-OPS-223` |
| `NC-GYM-CARD-ENGINE-OPS-085` | `NC-GYM-CARD-ENGINE-OPS-225` |
| `NC-GYM-CARD-ENGINE-OPS-080`, `NC-GYM-CARD-ENGINE-OPS-081` | `NC-GYM-CARD-ENGINE-OPS-217` |
| `NC-GYM-CARD-ENGINE-OPS-082` | `NC-GYM-CARD-ENGINE-OPS-218` |
| `NC-GYM-CARD-ENGINE-OPS-089`, `NC-GYM-CARD-ENGINE-OPS-090` | `NC-GYM-CARD-ENGINE-OPS-219` |
| `NC-GYM-CARD-ENGINE-OPS-025`, `NC-GYM-CARD-ENGINE-OPS-026` | `NC-GYM-CARD-ENGINE-OPS-226` |
| `NC-GYM-CARD-ENGINE-TICK-091`, `NC-GYM-CARD-ENGINE-TICK-092`, `NC-GYM-CARD-ENGINE-TICK-101` | `NC-GYM-CARD-ENGINE-TICK-131` |

### Operators

- [ ] **NC-GYM-CARD-ENGINE-OPS-211** — Where `R` is 12 or higher, `card.network` shall declare `owned_slot_bytes = 0x00FF_00FF_0000_0000` (slot bytes `32..40` and `48..56`) and, as its only scratch byte, `op_scratch[1]`.
- [ ] **NC-GYM-CARD-ENGINE-OPS-212** — Where `R` is 12 or higher, `card.issuer` shall declare `owned_slot_bytes = 0xFF00_0000_FFFF_FFFF` (slot bytes `0..32` and `56..64`) and `owned_scratch_bytes = 0`.
- [ ] **NC-GYM-CARD-ENGINE-OPS-213** — Where `R` is 12 or higher, the intake chain shall have the operators, names, order and scratch bytes that it has at `R` = 11, and the slot masks of `card.edge` and `card.limit` that it has there, so that the four slot masks are pairwise disjoint.
- [ ] **NC-GYM-CARD-ENGINE-OPS-214** — Where `R` is 12, `card.edge` shall return `REJECT` for a `CREDENTIAL` that `../rules/tokens-design.md` §3.2 calls malformed or that fails a check of `rules-design.md` §3.4, for an authorization leg whose `secondary_value` is neither 0 nor a number of class 1, 2 or 3 of the account that its `account_slot` names, for one that is refused by `../rules/front-of-path-design.md` §3 with its `secondary_value` as it is, whatever the addressed slot holds, for any other data record with a `secondary_value` that is not 0, and for every data record that breaks another check for which it returns `REJECT` at `R` = 11; and `PASS` for every other data record.
- [ ] **NC-GYM-CARD-ENGINE-OPS-215** — Where `R` is 12 or higher, when `card.network` receives a `CREDENTIAL`, it shall apply `../rules/tokens-design.md` §4.2 to `token_1` for a number of class 1 and to `token_2` for one of class 2, change no other byte of the slot and no byte of the record, and return `PASS`.
- [ ] **NC-GYM-CARD-ENGINE-OPS-216** — Where `R` is 12 or higher, when `card.issuer` receives a `CREDENTIAL`, it shall apply `../rules/tokens-design.md` §4.2 to `card_word` and `card_left` for a number of class 3, change no other byte of the slot and no byte of the record, and return `DROP`.
- [ ] **NC-GYM-CARD-ENGINE-OPS-217** — Where `R` is 12 to 16, when `card.network` receives an `AUTH_DECIDE` leg that carries the issuer that holds the account it names, it shall set `op_scratch[1]` to 6 where the leg carries a token that is not good, in time and late; otherwise to 1 where it is in time; and otherwise to 4 where the leg carries a virtual card, and to 3 or 4 where the network approves or declines the request by `../rules/stand-in-design.md` §5.1.
- [ ] **NC-GYM-CARD-ENGINE-OPS-218** — Where `R` is 12 to 16, when `card.network` receives an `AUTH_DECIDE` leg, it shall leave `token_1` and `token_2` unchanged and change bytes `32..40` of the addressed AUTH slot as at `R` = 11 for an accepted leg that differs from it only in `secondary_value`, which is 0, and `evidence_value`, except that a leg which carries a virtual card, or for which it sets `op_scratch[1]` to 6, raises `network_next` at most.
- [ ] **NC-GYM-CARD-ENGINE-OPS-219** — Where `R` is 12 to 19, when `card.issuer` receives an `AUTH_DECIDE` leg that it logs, it shall log code 9 where `op_scratch[1]` is 6; where it is 1, code 9 for a virtual card that is not good, otherwise code 3 for an account that is not open, otherwise code 5 where `op_scratch[2]` says that the limit refuses, otherwise code 10 for a virtual card whose merchant or amount `../rules/tokens-design.md` §5.2 refuses, and otherwise 1 or 2 by the funds; code 6 where it is 3, code 7 where it is 4, and code 4 for any other value of that byte.
- [ ] **NC-GYM-CARD-ENGINE-OPS-220** — Where `R` is 12 or higher, when `card.issuer` logs code 1 for an `AUTH_DECIDE` leg that carries a virtual card, it shall subtract the leg's amount from `card_left` and, where `card_word` has kind 5 or 7, set its state to 2, before it returns.
- [ ] **NC-GYM-CARD-ENGINE-OPS-221** — Where `R` is 12 or higher, when `card.issuer` receives an `AUTH_DECIDE` leg and does not log code 1 for it, it shall leave `card_left` and `card_word` unchanged and, where it logs code 9 or 10, leave `holds_window` unchanged as well and return `DROP`.
- [ ] **NC-GYM-CARD-ENGINE-OPS-222** — Where `R` is 12 to 20, `card.limit` shall write for an `AUTH_DECIDE` leg the slot bytes and the scratch byte that it writes at `R` = 11 for an accepted leg that differs from it only in `secondary_value`, which is 0, and `evidence_value`, and for a `CREDENTIAL` none.
- [ ] **NC-GYM-CARD-ENGINE-OPS-223** — Where `R` is 12 or higher, `card.network` shall leave every byte of the addressed slot unchanged when the record is none of `AUTH_DECIDE`, `PAYMENT` and `CREDENTIAL`, or is an `AUTH_DECIDE` or a `CREDENTIAL` whose `domain_id` is not an AUTH slot (`1 ..= A`), also when the operator is called directly and not behind `card.edge`, and write for a `PAYMENT` what it writes at `R` = 5 for the same slot.
- [ ] **NC-GYM-CARD-ENGINE-OPS-224** — Where `R` is 12 or higher, when the addressed slot is not an AUTH slot (`1 ..= A`), `card.network` shall leave bytes `48..56` and `card.issuer` bytes `56..64` of it unchanged, for every record, also when the operator is called directly and not behind `card.edge`.
- [ ] **NC-GYM-CARD-ENGINE-OPS-225** — Where `R` is 12 or higher, the slot bytes and the scratch byte that `card.network` writes shall be the same for any content of bytes `0..32`, `40..48` and `56..64` of the addressed slot.
- [ ] **NC-GYM-CARD-ENGINE-OPS-226** — Where `R` is 12 or higher, `card.issuer` shall leave bytes `32..56` of the addressed slot unchanged, and write the same slot bytes and return the same verdict for any content of them.
- [ ] **NC-GYM-CARD-ENGINE-OPS-227** — Where `R` is 12 or higher, when a run is resumed from a savepoint image committed between a `CREDENTIAL` and a request that carries its number, or between two requests that carry one number, the slots, the egress and the dead letters after it shall be those of an uninterrupted run.

### Settlement

- [ ] **NC-GYM-CARD-ENGINE-TICK-131** — Where `R` is 12, `Settlement` shall leave after an effective TICK every byte of the slot table as it leaves it at `R` = 11 for the same table, the same TICK and equal other run constants, except that it sets the state in each of `token_1`, `token_2` and `card_word` of every AUTH slot from 1 to 2 where the last good month of the word is less than the month of the TICK by `../rules/tokens-design.md` §4.3.
- [ ] **NC-GYM-CARD-ENGINE-TICK-132** — Where `R` is 12 or higher, `Settlement` shall find the month of a TICK from its `timestamp_ns` and the run constant `START_DAY` alone, at every effective TICK, whether or not the month differs from that of the TICK before.
- [ ] **NC-GYM-CARD-ENGINE-SETTLE-181** — Where `R` is 12 or higher, an approval with a log entry or a `response` 9 or 10 shall be noted, and be due, exactly when one with 7 is.

### Interface and start

- [ ] **NC-GYM-CARD-ENGINE-RUN-351** — `RecordKind::all(12)` shall return the eleven kinds of `RecordKind::all(11)` and after them `Credential`, and `RecordKind::from_code` give `Some(RecordKind::Credential)` for code 12 at rules version 12 and `None` for it at every rules version below 12, and for every other code at 12 what it gives at 11.
- [ ] **NC-GYM-CARD-ENGINE-RUN-352** — `wire::fields`, `wire::field`, `wire::reserved` and `wire::byte_name` shall give bytes `48..64` of an AUTH slot as the fields `token_1`, `token_2`, `card_left` and `card_word` at rules version 12 and as reserved bytes at every rules version below 12, and every other byte at 12 as at 11.
- [ ] **NC-GYM-CARD-ENGINE-RUN-353** — `RunConstants::new` shall accept parameters with `R` = 12 exactly when it accepts them with `R` = 11 and `(A − 1) div I` is at most 99,999,999, refuse them under the name `I` when only the second fails, and otherwise with the name of the same parameter as at `R` = 11.
- [ ] **NC-GYM-CARD-ENGINE-RUN-354** — If the rules version of `ingress.manifest` is 12 and `Options::apply_version` is given and is not 12, then `start` and `check_inputs` shall refuse with `CARD-E-VERSION` (exit code 64), whatever `unchecked_change` is.
- [ ] **NC-GYM-CARD-ENGINE-RUN-355** — If the rules version of `ingress.manifest` is not 12 and `Options::apply_version` is 12, then `start` and `check_inputs` shall refuse with `CARD-E-VERSION` (exit code 64), whatever `unchecked_change` is.

## Rules version 13: estimates and extending requests

Design: `engine-design.md` §17. These lines end at `R` = 12:

| Line | Its counterpart at `R` = 13 |
|---|---|
| `NC-GYM-CARD-ENGINE-OPS-214` | `NC-GYM-CARD-ENGINE-OPS-241`, `NC-GYM-CARD-ENGINE-OPS-245` |
| `NC-GYM-CARD-ENGINE-SETTLE-070` | `NC-GYM-CARD-ENGINE-SETTLE-191` |
| `NC-GYM-CARD-ENGINE-SETTLE-076` | `NC-GYM-CARD-ENGINE-SETTLE-194`, `NC-GYM-CARD-ENGINE-SETTLE-197` |
| `NC-GYM-CARD-ENGINE-SETTLE-087` | `NC-GYM-CARD-ENGINE-SETTLE-193` |
| `NC-GYM-CARD-ENGINE-SETTLE-112` | `NC-GYM-CARD-ENGINE-SETTLE-192` |
| `NC-GYM-CARD-ENGINE-SETTLE-114` | `NC-GYM-CARD-ENGINE-SETTLE-193` |
| `NC-GYM-CARD-ENGINE-SETTLE-115` | `NC-GYM-CARD-ENGINE-SETTLE-194` |
| `NC-GYM-CARD-ENGINE-TICK-033` | `NC-GYM-CARD-ENGINE-TICK-146` |
| `NC-GYM-CARD-ENGINE-TICK-061` | `NC-GYM-CARD-ENGINE-TICK-141` |
| `NC-GYM-CARD-ENGINE-TICK-131` | `NC-GYM-CARD-ENGINE-TICK-141`, `NC-GYM-CARD-ENGINE-TICK-145` |

### Operators

- [ ] **NC-GYM-CARD-ENGINE-OPS-241** — Where `R` is 13, `card.edge` shall return `REJECT` for an `AUTH_DECIDE` or an `AUTH_RECORD` that fails an application check of `rules-design.md` §3.4 with the additions of `../rules/front-of-path-design.md` §2 and §3, `../rules/tokens-design.md` §3 and `../rules/approval-kinds-design.md` §4, and `PASS` for every other one.
- [ ] **NC-GYM-CARD-ENGINE-OPS-242** — Where `R` is 13 or higher, when `card.limit` receives an `AUTH_RECORD` whose `domain_id` is an APPROVAL slot, it shall set `first_number` of the slot to `first` + 1 when the record's `kind` is 2 and `first_number` is 0, and change no other byte of the slot.
- [ ] **NC-GYM-CARD-ENGINE-OPS-243** — Where `R` is 13 or higher, when `card.issuer` takes the credit decision on an `AUTH_DECIDE` of amount 0 that passes the tests for limit, route and open account, it shall approve it, whatever `open_to_buy` and `holds_window` of the AUTH slot are.
- [ ] **NC-GYM-CARD-ENGINE-OPS-244** — Where `R` is 13 or higher, when `card.issuer` receives an `AUTH_RECORD` for an APPROVAL slot whose `legs` has bit 0 clear, it shall set bit 6 of `legs` when the record's `kind` is 1 or 2 and bit 7 when it is 2, beside the bytes that it writes for a record with `kind` 0.
- [ ] **NC-GYM-CARD-ENGINE-OPS-245** — Where `R` is 13, the operators shall write for every record with a `category_code` other than 2 and 3, an `ADVICE` of amount 0 excepted, and for every `AUTH_DECIDE` and `AUTH_RECORD` whose record bytes 97 to 99 are 0, the slot bytes, scratch bytes, egress and dead letters that they write at `R` = 12 for the same record and the same slots.
- [ ] **NC-GYM-CARD-ENGINE-OPS-246** — Where `R` is 12 or lower, no operator shall change a byte in `44..48` or one of the bits 6 and 7 of byte 0 of an APPROVAL slot, also when it is called directly and not behind `card.edge`.
- [ ] **NC-GYM-CARD-ENGINE-OPS-247** — Where `R` is 13 or higher, `card.edge` shall return `PASS` for an `ADVICE` with a `primary_value` of 0 that passes every other application check.

### Settlement

- [ ] **NC-GYM-CARD-ENGINE-TICK-141** — Where `R` is 13, when the runtime calls `Settlement` with an effective TICK, `Settlement` shall leave the slot table exactly as the documents that `NC-GYM-CARD-ENGINE-TICK-111` names, `../rules/tokens-design.md` §4.3 and `../rules/approval-kinds-design.md` §7 prescribe, the last going before the others, for the TICK's `timestamp_ns` and the run constants, `HOLD_DAYS`, `ESTIMATE_DAYS` and `ESTIMATE_LIFE_DAYS` included, each of the eight rules applied to every approval of an account before the next; for a `Settlement` made by `assemble`, where since its last effective TICK only the operators, on records of its source, have changed the table.
- [ ] **NC-GYM-CARD-ENGINE-TICK-142** — Where `R` is 13 or higher, `Settlement` shall change no byte in `0..48` of an APPROVAL slot other than bit 6 of `legs` and the fields `request_amount`, `first_day` and `last_cycle_posted`.
- [ ] **NC-GYM-CARD-ENGINE-TICK-143** — Where `R` is 13 or higher, `Settlement` shall make no heap allocation while it handles a TICK after the first one that it settled.
- [ ] **NC-GYM-CARD-ENGINE-TICK-144** — Where `R` is 13 or higher, when `Settlement` settles a table in which any APPROVAL slot holds arbitrary values in `request_amount`, `clearing_amount`, `reversed_amount`, `posted` and `first_number`, it shall return without a panic.
- [ ] **NC-GYM-CARD-ENGINE-TICK-145** — Where `R` is 13, `Settlement` shall change no byte outside those that `NC-GYM-CARD-ENGINE-TICK-112` names for `R` = 11, the state in `token_1`, `token_2` and `card_word` of AUTH slots, and those that `NC-GYM-CARD-ENGINE-TICK-142` names.
- [ ] **NC-GYM-CARD-ENGINE-TICK-146** — Where `R` is 13 or higher, when `APPROVAL.settled_s` (`u32` at byte 60) of an open approval is greater than the stored second of an effective TICK that closes a day, `Settlement` shall return without a panic, in a build with overflow checks as well, and expire the approval only when bit 6 of its `legs` is set, its `first_day` is not 0 and `(first_day + ESTIMATE_LIFE_DAYS) × 86,400` is at most that second.
- [ ] **NC-GYM-CARD-ENGINE-SETTLE-191** — Where `R` is 13 or higher, when a `Settlement` made by `assemble` settles an effective TICK and no line of this file demands a full scan, it shall visit, each once, exactly the approvals that `NC-GYM-CARD-ENGINE-SETTLE-070` names for lower versions and every approval of each account that has an approval with bit 7 of `legs` set and beside it one of those named, or, at a TICK that closes a day, an open approval whose term or longest life is over at the stored second of the TICK.
- [ ] **NC-GYM-CARD-ENGINE-SETTLE-192** — Where `R` is 13 or higher, `Settlement` shall treat an approval as due when, after the window close of the step, one of the rules *Confirm*, *Join*, *Convert*, *Post*, *Settle*, *Release* and *Over-clearing* of `../rules/approval-kinds-design.md` §7 would change it, taken in their order.
- [ ] **NC-GYM-CARD-ENGINE-SETTLE-193** — Where `R` is 13 or higher, in a build without debug assertions, when a step that closes a day makes no full scan and does not visit an approval that one of the rules of `NC-GYM-CARD-ENGINE-SETTLE-192` would change, the step shall change no byte of that approval, also when it is open and its term is over.
- [ ] **NC-GYM-CARD-ENGINE-SETTLE-194** — Where `R` is 13 or higher, in a build with debug assertions, if an approval is due by a rule other than *Join* and *Convert* at the end of a step that `Settlement` settled without a full scan, then `Settlement` shall panic within that step with a message that holds the slot and the TICK's `timestamp_ns`.
- [ ] **NC-GYM-CARD-ENGINE-SETTLE-195** — Where `R` is 13 or higher, when one `Settlement` makes a full scan at every effective TICK and another one only where a line of this file demands it, the two shall leave equal tables at every barrier of the same stream.
- [ ] **NC-GYM-CARD-ENGINE-SETTLE-196** — Where `R` is 13 or higher, when a run is resumed from a savepoint image committed between an estimate and an extending request that names it, between that request and the step that confirms it, or between two requests that extend one purchase, `Settlement` shall leave after every later step the table that an uninterrupted run leaves.
- [ ] **NC-GYM-CARD-ENGINE-SETTLE-197** — Where `R` is 13 or higher, in a build with debug assertions, if at an effective TICK that `Settlement` settles without a full scan an approval is due by `NC-GYM-CARD-ENGINE-SETTLE-192` that `NC-GYM-CARD-ENGINE-SETTLE-191` does not name, then `Settlement` shall panic before it writes any byte, with a message that holds the slot and the TICK's `timestamp_ns`.

### Interface

- [ ] **NC-GYM-CARD-ENGINE-RUN-362** — If `RunConstants::new` is given parameters with `R` 13 or higher and an `ESTIMATE_DAYS` outside `1 ..= 3,660`, and no other that it refuses, then it shall refuse them with an error that names `ESTIMATE_DAYS`.
- [ ] **NC-GYM-CARD-ENGINE-RUN-363** — If `RunConstants::new` is given parameters with `R` 13 or higher and an `ESTIMATE_LIFE_DAYS` outside `1 ..= 3,660`, and no other that it refuses, then it shall refuse them with an error that names `ESTIMATE_LIFE_DAYS`.
- [ ] **NC-GYM-CARD-ENGINE-RUN-364** — If `RunConstants::new` is given parameters with `R` 13 or higher and an `N` above 2,047, then it shall refuse them with an error that names `N`, in the place that `engine-design.md` §5.1 gives to `N` in the order of refusals.
- [ ] **NC-GYM-CARD-ENGINE-RUN-365** — If `Options::apply_version` is given and exactly one of it and the rules version of `ingress.manifest` is 13, then `start`, `check_inputs` and `applied_constants` shall each refuse with `CARD-E-VERSION` (exit code 64), whatever `stop_at_epoch` and `unchecked_change` are.
- [ ] **NC-GYM-CARD-ENGINE-RUN-366** — `RecordKind::from_code` shall give at rules version 13 for every code what it gives at rules version 12.
- [ ] **NC-GYM-CARD-ENGINE-RUN-367** — `fields` and `field` of module `wire` shall answer at rules version 13 for APPROVAL with the fields of rules version 12 and the fields `first_number` at offset 44 and `first_day` at offset 46, each of width 2.
- [ ] **NC-GYM-CARD-ENGINE-RUN-368** — `reserved` of module `wire` shall answer at rules version 13 for APPROVAL with the range `36..44`.
- [ ] **NC-GYM-CARD-ENGINE-RUN-369** — `byte_name` of module `wire` shall answer at rules version 13 for the offsets 44 and 45 of APPROVAL with the field `first_number`, for 46 and 47 with the field `first_day`, for 36 to 43 with the reserved range `36..44`, and for every other offset of APPROVAL as at rules version 12.
- [ ] **NC-GYM-CARD-ENGINE-RUN-370** — `fields`, `field`, `reserved` and `byte_name` of module `wire` shall answer at rules version 13 for every kind of slot other than APPROVAL as at rules version 12.
- [ ] **NC-GYM-CARD-ENGINE-RUN-371** — `RunConstants::new` shall accept parameters with `R` = 13 exactly when it accepts them with `R` = 12 and `ESTIMATE_DAYS` and `ESTIMATE_LIFE_DAYS` are in `1 ..= 3,660`, and refuse them otherwise under the same name as at `R` = 12 where it refuses them there.

## Rules version 14: payouts of a credit balance and take-backs of a refund

Design: `engine-design.md` §18. `PAYOUT_REQUEST` and `REFUND_TAKE_BACK` are the record kinds with `category_code` 14 and 15 in a run with `R` 14 or higher; in a run with a lower `R` these codes name no record kind. The *request place*, "waits" and "taken back" are those of `../rules/credit-balance-specs.md`. The bytes and the outcome of both records are those of that file; the lines here say which part of the program brings them about.

These lines end at `R` = 13:

| Line | Its counterpart where `R` is 14 |
|---|---|
| `NC-GYM-CARD-ENGINE-OPS-241`, `NC-GYM-CARD-ENGINE-OPS-245` | `NC-GYM-CARD-ENGINE-OPS-272` |
| `NC-GYM-CARD-ENGINE-TICK-141` | `NC-GYM-CARD-ENGINE-TICK-161` |
| `NC-GYM-CARD-ENGINE-TICK-145` | `NC-GYM-CARD-ENGINE-TICK-162` |

### Operators

- [ ] **NC-GYM-CARD-ENGINE-OPS-271** — Where `R` is 14 or higher, `card.edge` shall return `REJECT` for a `PAYOUT_REQUEST` or a `REFUND_TAKE_BACK` that fails an application check of `rules-design.md` §3.4 with the additions of `../rules/credit-balance-design.md` §4, and `PASS` for every other one.
- [ ] **NC-GYM-CARD-ENGINE-OPS-272** — Where `R` is 14, the operators shall return for every data record with a `category_code` other than 14 and 15 the verdicts, and write the slot bytes, scratch bytes, egress and dead letters, that they return and write at `R` = 13 for the same record and the same slots.
- [ ] **NC-GYM-CARD-ENGINE-OPS-273** — Where `R` is 14 or higher, when `card.issuer` receives a `PAYOUT_REQUEST` or a `REFUND_TAKE_BACK` leg, it shall change the addressed slot exactly as `../rules/credit-balance-design.md` §6 prescribes and return `DROP`, whether or not the leg changed the slot.
- [ ] **NC-GYM-CARD-ENGINE-OPS-274** — Where `R` is 14 or higher, `card.network` and `card.limit` shall leave every slot byte and every scratch byte as they find it when they receive a `PAYOUT_REQUEST` or a `REFUND_TAKE_BACK` leg.
- [ ] **NC-GYM-CARD-ENGINE-OPS-275** — Where `R` is 14 or higher, when a CHECKPOINT commits after a `REFUND`, a `PAYOUT_REQUEST` or a `REFUND_TAKE_BACK` that changed a slot, with no TICK between the two, the savepoint image shall hold the bytes that `card.issuer` owns of that slot as the leg left them, and its bytes 48 to 63 as the last effective TICK left them.

### Settlement

- [ ] **NC-GYM-CARD-ENGINE-TICK-161** — Where `R` is 14, when the runtime calls `Settlement` with an effective TICK, `Settlement` shall leave the slot table exactly as the documents that `NC-GYM-CARD-ENGINE-TICK-141` names and `../rules/credit-balance-design.md` §7 prescribe, the last going before the others, for the TICK's `timestamp_ns` and the run constants, `PAYOUT_DAYS` and `PAYOUT_CYCLES` included; for a `Settlement` made by `assemble`, where since its last effective TICK only the operators, on records of its source, have changed the table.
- [ ] **NC-GYM-CARD-ENGINE-TICK-162** — Where `R` is 14, `Settlement` shall change no byte outside those that `NC-GYM-CARD-ENGINE-TICK-145` names for `R` = 13, bytes `0..1`, `32..40`, `51..52` and `60..64` of REFUND slots, bytes `0..1`, `4..8`, `48..49` and `52..60` of request places, and bytes `48..51` and `52..64` of the other PAYOUT slots.
- [ ] **NC-GYM-CARD-ENGINE-TICK-163** — Where `R` is 14 or higher, `Settlement` shall return from an effective TICK without a panic for any content of the REFUND and PAYOUT slots, in a build with overflow checks as well.
- [ ] **NC-GYM-CARD-ENGINE-TICK-164** — Where `R` is 14 or higher, a `Settlement` that has noted the slots of every accepted record since the last effective TICK and one that makes a full scan shall leave the same table after the same TICK, also when that TICK judges a take-back, receives a request or makes a payout.
- [ ] **NC-GYM-CARD-ENGINE-TICK-165** — Where `R` is 14 or higher, when a savepoint image is committed after an effective TICK that made a payout, the image shall hold the place of the payout and the `posted_balance` that the payout raised.
- [ ] **NC-GYM-CARD-ENGINE-TICK-166** — Where `R` is 14 or higher, when a savepoint image is committed before an effective TICK that makes a payout, the image shall hold neither the payout nor the `posted_balance` that the payout raises.

### Which requests and take-backs wait

- [ ] **NC-GYM-CARD-ENGINE-SETTLE-211** — Where `R` is 14 or higher, a request place or a REFUND slot shall be noted when a `pull` of the source returned a record with `category_code` 14 or 15 whose `domain_id` is that slot.
- [ ] **NC-GYM-CARD-ENGINE-SETTLE-212** — Where `R` is 14 or higher, a full scan shall read, beside what `NC-GYM-CARD-ENGINE-SETTLE-142` names, the request place of each account once, and judge every take-back and receive every request that waits for it.
- [ ] **NC-GYM-CARD-ENGINE-SETTLE-213** — Where `R` is 14 or higher, when a run is resumed from a savepoint image that holds a request that is not `WAITING` or a take-back that is not judged, `Settlement` shall receive or judge it once, at the first effective TICK of the resumed run, also when the ingress after the image holds no record of the kinds 14 and 15.
- [ ] **NC-GYM-CARD-ENGINE-SETTLE-214** — Where `R` is 14 or higher, when several take-backs of an account wait at an effective TICK, `Settlement` shall judge them in ascending refund number, whatever the order in which their slots were noted.
- [ ] **NC-GYM-CARD-ENGINE-SETTLE-215** — Where `R` is 14 or higher, in a build with debug assertions, if a request that is not `WAITING` or a take-back that is not judged is left at the end of a step that `Settlement` settled without a full scan, then `Settlement` shall panic within that step with a message that holds the slot and the TICK's `timestamp_ns`.
- [ ] **NC-GYM-CARD-ENGINE-SETTLE-216** — Where `R` is 14 or higher, when a run is resumed from a savepoint image committed between the step that received a request and the step that ends it, between a refund and its take-back, between a payout and a take-back, or between two of the statements that an aged payout counts, `Settlement` shall leave after every later step the table that an uninterrupted run leaves.

### Constants, start and layout

- [ ] **NC-GYM-CARD-ENGINE-RUN-381** — If `RunConstants::new` is given parameters with `R` 14 or higher and a `payout_days` above 6, then it shall refuse them with an error that names `payout_days`, after the refusals of `refunds_per_account` and `disputes_per_account` and before that of `payout_cycles`.
- [ ] **NC-GYM-CARD-ENGINE-RUN-382** — If `RunConstants::new` is given parameters with `R` 14 or higher and a `payout_cycles` that is 1 or above 255, then it shall refuse them with an error that names `payout_cycles`, before the refusal of the size of the table.
- [ ] **NC-GYM-CARD-ENGINE-RUN-383** — If `RunConstants::new` is given parameters with `R` 14 or higher for which `1 + A × (2 + C + N + F + D + Y)` exceeds `2^32 − 1`, then it shall refuse them, also when `1 + A × (2 + C + N + F + D)` does not exceed it.
- [ ] **NC-GYM-CARD-ENGINE-RUN-384** — `RecordKind::from_code` shall give at rules version 14 `Some(RecordKind::PayoutRequest)` for code 14, `Some(RecordKind::RefundTakeBack)` for code 15, what it gives at version 13 for every other code, and `None` for the codes 14 and 15 at every lower version.
- [ ] **NC-GYM-CARD-ENGINE-RUN-385** — `RunConstants::locate` shall give from rules version 14 on for each slot `1 + A × (2 + C + N + F + D) + a × Y + y` with `y < Y` the `SlotId::Payout` with account `a` and place `y`, and for each slot below them what it gives at version 13.
- [ ] **NC-GYM-CARD-ENGINE-RUN-386** — `fields`, `field`, `reserved` and `byte_name` of module `wire` shall answer at rules version 14 for REFUND with the fields of rules version 13 and the seven of `../rules/credit-balance-design.md` §5.3 and the reserved ranges `2..4` and `40..48`, for `SlotKind::PayoutRequest` with the five fields of §5.1 there and the reserved ranges `1..4`, `8..48`, `49..52` and `60..64`, for `SlotKind::Payout` with the five fields of §5.2 there and the reserved ranges `0..48` and `51..52`, and for every other kind of slot as at rules version 13.
- [ ] **NC-GYM-CARD-ENGINE-RUN-387** — If the rules version of `ingress.manifest` is 14 and `Options::apply_version` is given and is not 14, then `start`, `check_inputs` and `applied_constants` shall each refuse with `CARD-E-VERSION` (exit code 64), whatever `stop_at_epoch` and `unchecked_change` are.
- [ ] **NC-GYM-CARD-ENGINE-RUN-388** — If the rules version of `ingress.manifest` is not 14 and `Options::apply_version` is 14, then `start`, `check_inputs` and `applied_constants` shall each refuse with `CARD-E-VERSION` (exit code 64), whatever `stop_at_epoch` and `unchecked_change` are.

## Rules version 15: a place for each payment, and payments that come back

Design: `engine-design.md` §19. Rules version 15 is that of `../rules/payments-design.md`, and `PLACES` is its run parameter.

### Operators

- [ ] **NC-GYM-CARD-ENGINE-OPS-301** — Where `R` is 15 or higher, `card.edge` shall return `PASS` for a `PAYMENT` and a `PAYMENT_RETURN` that `NC-GYM-CARD-RULES-PAY-013` accepts.
- [ ] **NC-GYM-CARD-ENGINE-OPS-307** — Where `R` is 15 or higher, `card.edge` shall return `REJECT` for a `PAYMENT` and a `PAYMENT_RETURN` that one of `NC-GYM-CARD-RULES-PAY-014` to `NC-GYM-CARD-RULES-PAY-016` and `NC-GYM-CARD-RULES-PAY-110` to `NC-GYM-CARD-RULES-PAY-114` dead-letters.
- [ ] **NC-GYM-CARD-ENGINE-OPS-308** — Where `R` is 15 or higher, `card.edge` shall return `REJECT` for a data record of another kind than `PAYMENT` and `PAYMENT_RETURN` that names a PAYMENT or a HISTORY slot.
- [ ] **NC-GYM-CARD-ENGINE-OPS-302** — Where `R` is 15 or higher, when `card.issuer` receives a `PAYMENT` or a `PAYMENT_RETURN`, it shall write bytes `0..12` and `16..32` of the PAYMENT slot as `NC-GYM-CARD-RULES-PAY-021` to `NC-GYM-CARD-RULES-PAY-029` and `NC-GYM-CARD-RULES-PAY-115` to `NC-GYM-CARD-RULES-PAY-121` prescribe and no other byte of it.
- [ ] **NC-GYM-CARD-ENGINE-OPS-303** — Where `R` is 15 or higher, the chain shall drop an accepted `PAYMENT` and an accepted `PAYMENT_RETURN`, so that neither reaches egress or dead letters.
- [ ] **NC-GYM-CARD-ENGINE-OPS-304** — Where `R` is 15 or higher, the network's operator shall write no slot byte for a `PAYMENT` or a `PAYMENT_RETURN`.
- [ ] **NC-GYM-CARD-ENGINE-OPS-305** — Where `R` is 15, the operators shall write for every record with a `category_code` other than 5 and 20 and a `domain_id` below the `slot_count` of `RULES-PAYOUT-008` the slot bytes, scratch bytes, egress and dead letters that they write at `R` = 14 for the same record and the same slots.
- [ ] **NC-GYM-CARD-ENGINE-OPS-306** — No operator shall write a byte in `32..64` of a PAYMENT slot or a byte of a HISTORY slot.

### Settlement

- [ ] **NC-GYM-CARD-ENGINE-TICK-181** — Where `R` is 15, and where `R` is 16 and `OFFERS` is 0, when the runtime calls `Settlement` with an effective TICK, `Settlement` shall leave the slot table exactly as `../rules/payments-design.md` §6 to §9, together with the sections that `NC-GYM-CARD-ENGINE-TICK-161` names, prescribes for the TICK's `timestamp_ns` and the run constants.
- [ ] **NC-GYM-CARD-ENGINE-TICK-182** — Where `R` is 15, and where `R` is 16 and `OFFERS` is 0, `Settlement` shall change no byte but those that it changes at `R` = 14 (`NC-GYM-CARD-ENGINE-TICK-162`), bytes `32..40` of LEDGER slots, bytes `12..16` and `32..64` of PAYMENT slots and the bytes of HISTORY slots.
- [ ] **NC-GYM-CARD-ENGINE-TICK-183** — Where `R` is 15 or higher, at an effective TICK, `Settlement` shall write for each day that it closes the two figures of `NC-GYM-CARD-RULES-PAY-049`, `NC-GYM-CARD-RULES-PAY-050`, `NC-GYM-CARD-RULES-PAY-133` and `NC-GYM-CARD-RULES-PAY-134` into the HISTORY slots of every account, also when no record of the running process has addressed a slot of it.
- [ ] **NC-GYM-CARD-ENGINE-TICK-184** — Where `R` is 15 or higher, at the first effective TICK after a start from an image, `Settlement` shall credit every payment that has a place and is not credited, take back every credited one whose return stands in its slot, and count the held money of every other, when no record of the running process has addressed a PAYMENT slot.
- [ ] **NC-GYM-CARD-ENGINE-TICK-185** — Where `R` is 15 or higher, when a payment comes back after one close and `NC-GYM-CARD-RULES-PAY-068` gives a closed cycle that began charged a sum of 9,900,000,000,000,000 at an `AUTH.rate` of 10,000, `Settlement` shall take 27,123,287,671,232 as the interest of the cycle, in a build with overflow checks as well.
- [ ] **NC-GYM-CARD-ENGINE-TICK-186** — Where `R` is 15 or higher, `Settlement` shall return from an effective TICK without a panic for any content of bytes `0..4`, `8..24`, `36..40` and `48..64` of a PAYMENT slot and of `next_charged`, and for amounts and balances within the bounds of `../rules/payments-design.md` §4.7, in a build with overflow checks as well.
- [ ] **NC-GYM-CARD-ENGINE-TICK-187** — Where `R` is 15 or higher, when an effective TICK closes the `due_day` of an account's last statement, the account is not disputed, `minimum_due` of that statement is 2,500, `cycle_payments` is 4,294,967,296 (`2^32`), no payment credited in the running cycle has come back and `past_due` is 0, `Settlement` shall leave `past_due` at 0.
- [ ] **NC-GYM-CARD-ENGINE-TICK-188** — Where `R` is 15 or higher, when a due test fails for an account without a refund or a dispute that has a `cycle_late_fee` of 0 and no `late_fee` other than 0 on any statement, `Settlement` shall set its `cycle_late_fee` to 3,000 where the last statement's `minimum_due` is 65,536 and `LATE_FEE_FIRST` is 3,000, and to 65,535 where that `minimum_due` is 65,536 or 4,294,967,295 and `LATE_FEE_FIRST` is 65,535.

### What a step keeps

- [ ] **NC-GYM-CARD-ENGINE-SETTLE-231** — Where `R` is 15 or higher, when a run is resumed from a savepoint image committed at any barrier between the credit of a payment and its return, `Settlement` shall leave after every later step the table that an uninterrupted run leaves.
- [ ] **NC-GYM-CARD-ENGINE-SETTLE-232** — Where `R` is 15 or higher, `Settlement` shall hold no figure of a closed day, no amount missing on a statement, no interest charged for a cycle and no mark of a payment from one TICK to the next.
- [ ] **NC-GYM-CARD-ENGINE-SETTLE-233** — Where `R` is 15 or higher, the bytes that `Settlement` writes at a TICK shall be the same whether the step reads every place of an account or those that it has noted alone.
- [ ] **NC-GYM-CARD-ENGINE-SETTLE-234** — Where `R` is 15 or higher, when a due test of an account without a dispute passes in a step that closes no cycle of it and takes back no payment of it, the bytes that `Settlement` writes into the account's LEDGER and AUTH slots shall be the same for any content of the account's statements but the last one.

### Constants, start and layout

- [ ] **NC-GYM-CARD-ENGINE-RUN-401** — When `run_constants` is given a `Manifest` of rules version 15 or higher, `RunConstants::places` shall return the value of its line `payment_places`, and `None` for a `Manifest` of a lower version.
- [ ] **NC-GYM-CARD-ENGINE-RUN-402** — If `RunConstants::new` is given parameters with `R` 15 or higher and a `PLACES` outside `2 × C + 51 ..= 65,535`, then it shall refuse them with an error that names `PLACES`, also when their table is too large as well.
- [ ] **NC-GYM-CARD-ENGINE-RUN-408** — If `RunConstants::new` is given parameters with `R` 15 or higher, a `PLACES` in `2 × C + 51 ..= 65,535` and values for which `1 + A × (2 + C + N + F + D + Y) + A × (PLACES + 25)`, computed without overflow, exceeds `2^32 − 1`, then it shall refuse them with an error that names `slot_count`.
- [ ] **NC-GYM-CARD-ENGINE-RUN-403** — The function of module `wire` that gives the kind of a slot id shall answer at rules version 15 and higher with `Payment` for the ids of `NC-GYM-CARD-RULES-PAY-009`, with `History` for those of `NC-GYM-CARD-RULES-PAY-010` and as at rules version 14 for every lower id.
- [ ] **NC-GYM-CARD-ENGINE-RUN-404** — `RecordKind::from_code` shall give `Some(RecordKind::PaymentReturn)` for code 20 at rules version 15 and higher, `None` for it at every lower version, and at version 15 for every other code what it gives at rules version 14.
- [ ] **NC-GYM-CARD-ENGINE-RUN-405** — `fields`, `field`, `reserved` and `byte_name` of module `wire` shall answer at rules version 15 for PAYMENT, HISTORY and bytes `32..40` of LEDGER with the fields, offsets, widths and reserved ranges of `../rules/payments-design.md` §4.4 to §4.6, and for every other byte as at rules version 14.
- [ ] **NC-GYM-CARD-ENGINE-RUN-406** — If the rules version of `ingress.manifest` is 15 and `Options::apply_version` is given and is not 15, then `start`, `check_inputs` and `applied_constants` shall each refuse with `CARD-E-VERSION` (exit code 64), whatever `stop_at_epoch` and `unchecked_change` are.
- [ ] **NC-GYM-CARD-ENGINE-RUN-407** — If the rules version of `ingress.manifest` is not 15 and `Options::apply_version` is 15, then `start`, `check_inputs` and `applied_constants` shall each refuse with `CARD-E-VERSION` (exit code 64), whatever `stop_at_epoch` and `unchecked_change` are.

## Rules version 16: a second rate

Design: `engine-design.md` §20. Rules version 16 is that of `../rules/second-rate-design.md`, and `OFFERS` its run parameter, which is not 1 at every lower version.

### Operators

- [ ] **NC-GYM-CARD-ENGINE-OPS-331** — Where `OFFERS` is 1, `card.edge` shall return `PASS` for a `RATE_OFFER` that `NC-GYM-CARD-RULES-OFFER-013` accepts and `REJECT` for one that `NC-GYM-CARD-RULES-OFFER-014` to `NC-GYM-CARD-RULES-OFFER-018` dead-letter, and for every record of another kind that names an OFFER or an OFFER_STATEMENT slot.
- [ ] **NC-GYM-CARD-ENGINE-OPS-332** — Where `OFFERS` is 1, when `card.issuer` receives a `RATE_OFFER` for an OFFER slot whose byte 0 is 0, it shall write bytes `0..10` of the slot as `NC-GYM-CARD-RULES-OFFER-023` prescribes and no other byte of it.
- [ ] **NC-GYM-CARD-ENGINE-OPS-333** — Where `OFFERS` is 1, the chain shall drop an accepted `RATE_OFFER`, so that it reaches neither egress nor dead letters.
- [ ] **NC-GYM-CARD-ENGINE-OPS-334** — Where `OFFERS` is 1, when `card.issuer` receives a `RATE_OFFER` for an OFFER slot whose byte 0 is 1, it shall leave every byte of the slot unchanged.
- [ ] **NC-GYM-CARD-ENGINE-OPS-335** — Where `R` is 16 and `OFFERS` is 1, the operators shall write for every record with a `category_code` other than 16 and a `domain_id` below `BASE + A × (PLACES + 25)` (`NC-GYM-CARD-RULES-PAY-008`) the slot bytes, scratch bytes, egress and dead letters that they write at `R` = 15 for the same record and the same slots.
- [ ] **NC-GYM-CARD-ENGINE-OPS-336** — No operator shall write a byte in `10..64` of an OFFER slot or a byte of an OFFER_STATEMENT slot.

### Settlement

- [ ] **NC-GYM-CARD-ENGINE-TICK-201** — Where `R` is 16 and `OFFERS` is 1, when the runtime calls `Settlement` with an effective TICK, `Settlement` shall leave the slot table exactly as `../rules/second-rate-design.md` §6, together with the sections that `NC-GYM-CARD-ENGINE-TICK-181` names, prescribes for the TICK's `timestamp_ns` and the run constants.
- [ ] **NC-GYM-CARD-ENGINE-TICK-202** — Where `R` is 16 and `OFFERS` is 1, `Settlement` shall change no byte but those that it changes at `R` = 15 (`NC-GYM-CARD-ENGINE-TICK-182`), byte 50 of APPROVAL slots among them, and bytes `10..18`, `24..32` and `40..64` of OFFER slots and `0..42` of OFFER_STATEMENT slots.
- [ ] **NC-GYM-CARD-ENGINE-TICK-203** — Where `R` is 16 and `OFFERS` is 0, the table that `Settlement` leaves at a TICK shall equal in every byte the one that it leaves at `R` = 15 for the same table, records and run parameters.
- [ ] **NC-GYM-CARD-ENGINE-TICK-204** — Where `OFFERS` is 1, at an effective TICK that closes a day, `Settlement` shall make the additions to `OFFER.offer_interest_sum` and `OFFER.accrued_sum` for every account with a running offer, also when no record of the running process has addressed a slot of it.
- [ ] **NC-GYM-CARD-ENGINE-TICK-205** — Where `OFFERS` is 1, when a deferred-interest offer with something left ends with an `OFFER.accrued_sum` of 9,900,000,000,000,000 at an `AUTH.rate` of 10,000, `Settlement` shall charge 27,123,287,671,232 as its accrued interest, in a build with overflow checks as well.
- [ ] **NC-GYM-CARD-ENGINE-TICK-206** — Where `OFFERS` is 1, `Settlement` shall return from an effective TICK without a panic for any content of bytes `0..18` of an OFFER slot and any `IN_OFFER`, and for sums and balances within the bounds of `../rules/second-rate-design.md` §5, in a build with overflow checks as well.
- [ ] **NC-GYM-CARD-ENGINE-TICK-207** — `settle::divide` shall return for every `paid`, `standard`, `offer` and `minimum` from 0 to 12 with `minimum <= standard + offer`, and for both values of `turned`, what a program that places each cent by itself in the order of `../rules/second-rate-design.md` §6.3 gives.
- [ ] **NC-GYM-CARD-ENGINE-TICK-208** — Where `OFFERS` is 1, when a step that does not end at 00:00 UTC posts a further part to an approval with a `posted` other than 0 and closes a day, `Settlement` shall take from the balance to which the approval belongs, as the additions of `../rules/second-rate-design.md` §6.5 for that day read it, the amount that this step added to `posted`, and only that amount.
- [ ] **NC-GYM-CARD-ENGINE-TICK-209** — Where `OFFERS` is 1, when a table that no stream produces makes one closed day both the `due_day` of an open account's last statement and the day of its next cycle close, `Settlement` shall make the full-balance test of both parts before the close, so that `flags` of the new statement has bit 1 (`NO_GRACE`) set when that of the standard part fails, and `flags` of its OFFER_STATEMENT slot bit 0 when that of the offer part does.

### What a step keeps

- [ ] **NC-GYM-CARD-ENGINE-SETTLE-251** — Where `OFFERS` is 1, when a run is resumed from a savepoint image committed at any barrier while an offer runs, `Settlement` shall leave after every later step the table that an uninterrupted run leaves.
- [ ] **NC-GYM-CARD-ENGINE-SETTLE-252** — Where `OFFERS` is 1, `Settlement` shall hold no balance, no sum of daily balances, no mark of grace, no term of an offer and no part of a division from one TICK to the next.
- [ ] **NC-GYM-CARD-ENGINE-SETTLE-253** — Where `OFFERS` is 1, the bytes that `Settlement` writes into LEDGER, STATEMENT, OFFER and OFFER_STATEMENT slots at a TICK shall be the same whether the step visits every approval or the noted ones alone.

### Constants, start and layout

- [ ] **NC-GYM-CARD-ENGINE-RUN-421** — When `run_constants` is given a `Manifest` of rules version 16 or higher, `RunConstants::offers` shall return the value of its line `offers_per_account`, and 0 for a `Manifest` of a lower version.
- [ ] **NC-GYM-CARD-ENGINE-RUN-422** — If `RunConstants::new` is given parameters with `R` 16 or higher and an `OFFERS` other than 0 and 1, or with values for which `1 + A × (2 + C + N + F + D + Y) + A × (PLACES + 25) + OFFERS × A × (1 + C)` exceeds `2^32 − 1`, then it shall refuse them with an error that names `OFFERS` in the first case and `slot_count` in the second.
- [ ] **NC-GYM-CARD-ENGINE-RUN-423** — The function of module `wire` that gives the kind of a slot id shall answer with `Offer` for the ids of `NC-GYM-CARD-RULES-OFFER-010`, with `OfferStatement` for those of `NC-GYM-CARD-RULES-OFFER-011` and as at rules version 15 for every lower id, where `OFFERS` is 1, and as at rules version 15 for every id where it is not.
- [ ] **NC-GYM-CARD-ENGINE-RUN-424** — `RecordKind::from_code` shall give `Some(RecordKind::RateOffer)` for code 16 in a run with `OFFERS` 1, `None` for it in every other run, and at rules version 16 for every other code what it gives at rules version 15.
- [ ] **NC-GYM-CARD-ENGINE-RUN-425** — `fields`, `field`, `reserved` and `byte_name` of module `wire` shall answer for OFFER and OFFER_STATEMENT with the fields, offsets, widths and reserved ranges of `../rules/second-rate-design.md` §4.4, and at rules version 16 for every other kind of slot as at rules version 15.
- [ ] **NC-GYM-CARD-ENGINE-RUN-426** — If the rules version of `ingress.manifest` is 16 and `Options::apply_version` is given and is not 16, then `start`, `check_inputs` and `applied_constants` shall each refuse with `CARD-E-VERSION` (exit code 64), whatever `stop_at_epoch` and `unchecked_change` are.
- [ ] **NC-GYM-CARD-ENGINE-RUN-427** — If the rules version of `ingress.manifest` is not 16 and `Options::apply_version` is 16, then `start`, `check_inputs` and `applied_constants` shall each refuse with `CARD-E-VERSION` (exit code 64), whatever `stop_at_epoch` and `unchecked_change` are.

## Stand-in completed (rules version 17)

Design: `engine-design.md` §21. *Token*, *virtual card* and *good* are the words of `../rules/tokens-design.md` §1 and §5.1. A line above that says "where `R` is 12 or higher", or the same of a lower version, holds at 17 as well. These lines end at `R` = 16:

| Line | Its counterpart where `R` is 17 or higher |
|---|---|
| `NC-GYM-CARD-ENGINE-OPS-092` | `NC-GYM-CARD-ENGINE-OPS-364` |
| `NC-GYM-CARD-ENGINE-OPS-095` | `NC-GYM-CARD-ENGINE-OPS-359`, `NC-GYM-CARD-ENGINE-OPS-360` |
| `NC-GYM-CARD-ENGINE-OPS-098` | `NC-GYM-CARD-ENGINE-OPS-365` |
| `NC-GYM-CARD-ENGINE-OPS-335` | `NC-GYM-CARD-ENGINE-OPS-351`, `NC-GYM-CARD-ENGINE-OPS-352` |
| `NC-GYM-CARD-ENGINE-OPS-217` | `NC-GYM-CARD-ENGINE-OPS-354` |
| `NC-GYM-CARD-ENGINE-OPS-218` | `NC-GYM-CARD-ENGINE-OPS-355` |
| `NC-GYM-CARD-ENGINE-TICK-040` | `NC-GYM-CARD-ENGINE-TICK-222` |
| `NC-GYM-CARD-ENGINE-TICK-044` | `NC-GYM-CARD-ENGINE-TICK-221`, `NC-GYM-CARD-ENGINE-TICK-224` |
| `NC-GYM-CARD-ENGINE-TICK-181`, `NC-GYM-CARD-ENGINE-TICK-182`, `NC-GYM-CARD-ENGINE-TICK-201`, `NC-GYM-CARD-ENGINE-TICK-202` | `NC-GYM-CARD-ENGINE-TICK-221`, `NC-GYM-CARD-ENGINE-TICK-223`, `NC-GYM-CARD-ENGINE-TICK-224` |
| `NC-GYM-CARD-ENGINE-SETTLE-090` | `NC-GYM-CARD-ENGINE-SETTLE-265` |
| `NC-GYM-CARD-ENGINE-SETTLE-161` | `NC-GYM-CARD-ENGINE-SETTLE-264` to `NC-GYM-CARD-ENGINE-SETTLE-266` |

- [ ] **NC-GYM-CARD-ENGINE-OPS-351** — Where `R` is 17 or higher, `card.edge` shall return `REJECT` for a data record with `category_code` 17 that fails one of the application checks of `../rules/stand-in-complete-design.md` §3, and `PASS` for one that passes them.
- [ ] **NC-GYM-CARD-ENGINE-OPS-352** — Where `R` is 17 to 20, `card.edge` shall return for every data record with a `category_code` other than 17 the verdict that it returns at `R` = 16.
- [ ] **NC-GYM-CARD-ENGINE-OPS-353** — Where `R` is 16 or lower, if a data record has `category_code` 17, then `card.edge` shall return `REJECT`, whatever the rest of the record holds.
- [ ] **NC-GYM-CARD-ENGINE-OPS-354** — Where `R` is 17 to 19, when `card.network` receives an `AUTH_DECIDE` leg that carries the issuer that holds the account it names, it shall set `op_scratch[1]` to 6 where the leg carries a token that is not good, in time and late; otherwise to 1 where it is in time; and otherwise to 4 where the leg carries a virtual card, and to 3 or 4 where the network approves or declines the request by `../rules/stand-in-complete-design.md` §5.1.
- [ ] **NC-GYM-CARD-ENGINE-OPS-355** — Where `R` is 17 to 19, when `card.network` receives an `AUTH_DECIDE` leg, it shall leave `token_1` and `token_2` unchanged and change bytes `32..40` of the addressed AUTH slot exactly as `../rules/stand-in-complete-design.md` §5.1 and §5.2 prescribe, where a leg for which it sets `op_scratch[1]` to 6 raises `network_next` at most.
- [ ] **NC-GYM-CARD-ENGINE-OPS-356** — Where `R` is 17 or higher, when `card.network` receives a `LATE_ANSWER`, it shall set `op_scratch[1]` to 1 where the record names the issuer that holds the account and to 2 otherwise.
- [ ] **NC-GYM-CARD-ENGINE-OPS-357** — Where `R` is 17 or higher, when `card.network` receives a late `AUTH_DECIDE` leg for a slot whose `standin_sum` or `standin_count` is above the limit of its block's day, which no stream brings about, it shall return without a panic, in a build with overflow checks as well, and not approve the request.
- [ ] **NC-GYM-CARD-ENGINE-OPS-358** — Where `R` is 17 or higher, when `card.limit` receives a `LATE_ANSWER`, it shall set `op_scratch[2]` to 2 where `request_limit` of the addressed AUTH slot is above 0 and `cycle_requests` is not below it, and to 1 otherwise.
- [ ] **NC-GYM-CARD-ENGINE-OPS-359** — Where `R` is 17 or higher, when `card.limit` receives a `LATE_ANSWER`, it shall leave every byte of the addressed slot unchanged.
- [ ] **NC-GYM-CARD-ENGINE-OPS-360** — Where `R` is 17 or higher, `card.limit` shall write for every record with a `category_code` other than 17, and where `R` is 18 or higher other than 1, the slot bytes and the scratch byte that it writes at `R` = 16 for the same record and the same slot.
- [ ] **NC-GYM-CARD-ENGINE-OPS-361** — Where `R` is 17 or higher, when `card.issuer` receives a `LATE_ANSWER` with 1 in `op_scratch[1]` and 1 in `op_scratch[2]`, it shall change bytes `0..32` of the addressed AUTH slot exactly as `../rules/stand-in-complete-design.md` §5.3 prescribes.
- [ ] **NC-GYM-CARD-ENGINE-OPS-362** — Where `R` is 17 or higher, when `card.issuer` receives a `LATE_ANSWER` with a value other than 1 in `op_scratch[1]` or in `op_scratch[2]`, it shall leave every byte of the addressed slot unchanged.
- [ ] **NC-GYM-CARD-ENGINE-OPS-363** — Where `R` is 17 or higher, when `card.issuer` receives a `LATE_ANSWER`, it shall return `DROP`, whether or not the record changed its slot.
- [ ] **NC-GYM-CARD-ENGINE-OPS-364** — Where `R` is 17 or higher, when `card.issuer` receives an `ADVICE`, it shall change the addressed APPROVAL slot exactly as `../rules/stand-in-complete-design.md` §5.5 prescribes, the comparison with a recorded amount included.
- [ ] **NC-GYM-CARD-ENGINE-OPS-365** — Where `R` is 17 or higher, when a CHECKPOINT commits after an `AUTH_DECIDE` leg that opened, counted in or marked a block, with no TICK between the two, the savepoint image shall hold bytes `32..40` of the addressed AUTH slot as `../rules/stand-in-complete-design.md` §5.1 and §5.2 leave them.
- [ ] **NC-GYM-CARD-ENGINE-OPS-366** — Where `R` is 17 or higher, when a CHECKPOINT commits after a late yes, with no TICK between the two, the savepoint image shall hold the entry 12 in `decision_log` and the amount of the late yes in `holds_window` of the addressed AUTH slot.
- [ ] **NC-GYM-CARD-ENGINE-OPS-367** — Where `R` is 17 or higher, when a run is resumed from an image in which a block of an account is open, `card.network` shall answer the next late request of that account as an uninterrupted run does, on each day of a block.
- [ ] **NC-GYM-CARD-ENGINE-TICK-221** — Where `R` is 17, when the runtime calls `Settlement` with an effective TICK, `Settlement` shall leave the slot table exactly as the documents that `NC-GYM-CARD-ENGINE-TICK-181` and, where `OFFERS` is 1, `NC-GYM-CARD-ENGINE-TICK-201` name for `R` = 16 and `../rules/stand-in-complete-design.md` §6 and §10 prescribe, the last going before the others, for the TICK's `timestamp_ns` and the run constants; for a `Settlement` made by `assemble`, where since its last effective TICK only the operators, on records of its source, have changed the table.
- [ ] **NC-GYM-CARD-ENGINE-TICK-222** — Where `R` is 17 or higher, when an effective TICK closes at least one day, `Settlement` shall move on or end the open block of every account, also when no record of the running process has addressed a slot of that account and when the account is not open.
- [ ] **NC-GYM-CARD-ENGINE-TICK-223** — Where `R` is 17, `Settlement` shall change no byte outside those that `NC-GYM-CARD-ENGINE-TICK-182` and, where `OFFERS` is 1, `NC-GYM-CARD-ENGINE-TICK-202` name for `R` = 16, bytes `28..30` of LEDGER slots and bytes `32..36` of the WORLD slot.
- [ ] **NC-GYM-CARD-ENGINE-TICK-224** — Where `R` is 17, when byte 38 of every AUTH slot is 0 and no approval and no decision log holds a 6 or a 12, `Settlement` shall leave after an effective TICK the slot table that it leaves at `R` = 16 for the same table, the same TICK and equal other run constants.
- [ ] **NC-GYM-CARD-ENGINE-SETTLE-261** — Where `R` is 17 or higher, when a block ends, the count, the sum and the marks that `Settlement` makes of it shall be the same for any content of the account's approvals with a request number outside `block_first − 1 ..= window_base − 1`, `window_base` taken after the window close of the step.
- [ ] **NC-GYM-CARD-ENGINE-SETTLE-262** — Where `R` is 17 or higher, when a step that ends a block also posts, confirms or expires an approval of that block, `Settlement` shall leave that approval with `state`, `hold`, `posted` and the other bits of `flags` as those rules give them and bit 5 as the comparison gives it.
- [ ] **NC-GYM-CARD-ENGINE-SETTLE-263** — Where `R` is 17 or higher, when a run is resumed from a savepoint image committed inside a block, `Settlement` shall end the block at the step at which an uninterrupted run does, with the same table after that step.
- [ ] **NC-GYM-CARD-ENGINE-SETTLE-264** — Where `R` is 17 or higher, a `Settlement` made by `assemble` shall confirm an approval whose log entry is 12 at the step that closes its window, whether or not an `ADVICE` has come, without a full scan.
- [ ] **NC-GYM-CARD-ENGINE-SETTLE-265** — Where `R` is 17 or higher, when an `ADVICE` that has an effect by `../rules/stand-in-complete-design.md` §5.5 arrives windows after the request number of its approval has left the window of its account, a `Settlement` made by `assemble` shall confirm the approval at the step that ends the window of the `ADVICE`, without a full scan.
- [ ] **NC-GYM-CARD-ENGINE-SETTLE-266** — Where `R` is 17 or higher, a REFUND slot and a request place shall be noted, and an approval whose log entry and `response` are none of 6, 11 and 12 be noted and be due, exactly when it is at `R` = 16.
- [ ] **NC-GYM-CARD-ENGINE-RUN-441** — Where `R` is 17 or higher, `assemble` shall give `card.network` as the limits of the days 2, 3 and 4 the values of the lines `standin_day2_sum`, `standin_day3_sum`, `standin_day4_sum`, `standin_day2_count`, `standin_day3_count` and `standin_day4_count` of the `Manifest` it is given, also when all six differ from their defaults.
- [ ] **NC-GYM-CARD-ENGINE-RUN-442** — If `RunConstants::new` is given parameters with `R` = 17 that `../rules/stand-in-complete-design.md` §2 does not accept, then it shall refuse them, naming the first parameter outside its range in the order `STANDIN_TIMER_MS`, `STANDIN_MAX_AMOUNT`, the four sums by day, the four numbers by day, and where all lie in their ranges the first in this order that is lower than that of the day before.
- [ ] **NC-GYM-CARD-ENGINE-RUN-443** — Where `R` is 16 or lower, `RunConstants::new` shall accept parameters with any values of the six limits of the days 2, 3 and 4 when it would accept them with 0 in each.
- [ ] **NC-GYM-CARD-ENGINE-RUN-444** — If a valid savepoint image was committed after settlement handled a TICK in a run of the same `ingress.bin` whose rules version 17, 18, 20 or 21 manifest differs from the given one only in one of the lines of the limits of the days 2, 3 and 4 and in the line `identity`, then `check_images` shall refuse with `CARD-E-IMAGE-FOREIGN` (exit code 65).
- [ ] **NC-GYM-CARD-ENGINE-RUN-445** — If the rules version of `ingress.manifest` is 17 and `Options::apply_version` is given and is not 17, then `start` and `check_inputs` shall refuse with `CARD-E-VERSION` (exit code 64), whatever `unchecked_change` is.
- [ ] **NC-GYM-CARD-ENGINE-RUN-446** — If the rules version of `ingress.manifest` is not 17 and `Options::apply_version` is 17, then `start` and `check_inputs` shall refuse with `CARD-E-VERSION` (exit code 64), whatever `unchecked_change` is.
- [ ] **NC-GYM-CARD-ENGINE-RUN-447** — `RecordKind::all(17)` shall return the twelve kinds of `RecordKind::all(13)` and after them `LateAnswer`, and `RecordKind::from_code` give `Some(RecordKind::LateAnswer)` for code 17 at rules version 17 and `None` for it at every rules version below 17, and for every other code at 17 what it gives at 13.
- [ ] **NC-GYM-CARD-ENGINE-RUN-448** — `wire::fields`, `wire::field`, `wire::reserved` and `wire::byte_name` shall give bytes `28..30` of a LEDGER slot as the field `block_first` and bytes `32..36` of the WORLD slot as the field `standin_breaks` at rules version 17 and as reserved bytes at every rules version below 17, and every other byte at 17 as at 13.
- [ ] **NC-GYM-CARD-ENGINE-RUN-449** — `RunConstants::new` shall accept parameters with `R` = 17 exactly when it accepts them with `R` = 16 and `../rules/stand-in-complete-design.md` §2 accepts the ten parameters of stand-in.

## Rules version 18: accounts opened during the year

Design: `engine-design.md` §22.

### Operators

- [ ] **NC-GYM-CARD-ENGINE-OPS-381** — Where `R` is 18 or higher, the operators shall write for every record the slot bytes other than `46..48` of an AUTH slot, the scratch bytes, the egress and the dead letters that they write at `R` = 17 for the same record and the same slots, whatever `LEDGER.opening_day` (`u16` at byte 30) and `AUTH.stated_day` (`u16` at byte 46) of any slot are.
- [ ] **NC-GYM-CARD-ENGINE-OPS-382** — No operator shall write a byte in `30..32` of a LEDGER slot, whatever `R` is.
- [ ] **NC-GYM-CARD-ENGINE-OPS-383** — Where `R` is 18 or higher, when `card.limit` receives an `ACCOUNT_OPEN` that passes every application check of `rules-design.md` §3.4 for an AUTH slot whose bytes `46..48` are 0, it shall set `AUTH.stated_day` (`u16` at byte 46) of that slot to the value that `NC-GYM-CARD-RULES-OPEN-027` gives.
- [ ] **NC-GYM-CARD-ENGINE-OPS-384** — Where `R` is 18 or higher, when `card.limit` receives an `ACCOUNT_OPEN` for an AUTH slot whose bytes `46..48` are not 0, it shall leave every byte of the slot unchanged.
- [ ] **NC-GYM-CARD-ENGINE-OPS-385** — When `card.limit` receives an `ACCOUNT_OPEN`, it shall leave bytes `40..46` of the addressed slot unchanged.

### Settlement

- [ ] **NC-GYM-CARD-ENGINE-TICK-231** — Where `R` is 18 or higher, when the runtime calls `Settlement` with an effective TICK, `Settlement` shall leave in `LEDGER.opening_day` (`u16` at byte 30) of every LEDGER slot what `NC-GYM-CARD-RULES-OPEN-005` to `NC-GYM-CARD-RULES-OPEN-007` give.
- [ ] **NC-GYM-CARD-ENGINE-TICK-232** — Where `R` is 18 or higher, when the runtime calls `Settlement` with an effective TICK that closes days, `Settlement` shall close the cycles that `NC-GYM-CARD-RULES-OPEN-011` gives and no other.
- [ ] **NC-GYM-CARD-ENGINE-TICK-233** — Where `R` is 18 or higher, `Settlement` shall change no byte outside those that `engine-design.md` §4.3 lists, for `R >= 5` to `R >= 18`.
- [ ] **NC-GYM-CARD-ENGINE-TICK-234** — Where `R` is 17 or lower, `Settlement` shall leave bytes `30..32` of every LEDGER slot as it finds them and write at a TICK the same bytes for any content of them.
- [ ] **NC-GYM-CARD-ENGINE-TICK-235** — Where `R` is 18 or higher, when the first effective TICK of a run has the timestamp `START_NS`, `Settlement` shall set `LEDGER.opening_day` (`u16` at byte 30) of every account whose `AUTH.status` (`u8` at byte 0) is 1 to 1.
- [ ] **NC-GYM-CARD-ENGINE-TICK-236** — Where `R` is 18 or higher, `Settlement` shall return from an effective TICK without a panic for any content of bytes `30..32` of the LEDGER slots and of bytes `46..48` of the AUTH slots, in a build with overflow checks as well.
- [ ] **NC-GYM-CARD-ENGINE-TICK-237** — `Settlement` shall leave bytes `46..48` of every AUTH slot as it finds them, at every `R`.
- [ ] **NC-GYM-CARD-ENGINE-TICK-239** — Where `R` is 18 or 19, when the runtime calls `Settlement` with an effective TICK, `Settlement` shall leave the slot table exactly as the documents that `NC-GYM-CARD-ENGINE-TICK-221` names for `R` = 17 and `../rules/account-openings-design.md` §5 and §12 prescribe, the last going before the others, for the TICK's `timestamp_ns` and the run constants; for a `Settlement` made by `assemble`, where since its last effective TICK only the operators, on records of its source, have changed the table.
- [ ] **NC-GYM-CARD-ENGINE-TICK-238** — Where `R` is 18 or higher, when the runtime calls `Settlement` with an effective TICK that closes days, `Settlement` shall leave on each of these days in the daily sums and in the HISTORY slots what `NC-GYM-CARD-RULES-OPEN-033` gives for an account whose opening day lies after that day.

| Line that ends at version 17 | Its counterpart where `R` is 18 or higher |
|---|---|
| `NC-GYM-CARD-ENGINE-TICK-221`, `NC-GYM-CARD-ENGINE-TICK-224` | `NC-GYM-CARD-ENGINE-TICK-239` |
| `NC-GYM-CARD-ENGINE-TICK-223` | `NC-GYM-CARD-ENGINE-TICK-233` |

### Which slots a step visits

- [ ] **NC-GYM-CARD-ENGINE-SETTLE-271** — Where `R` is 18 or higher, `Settlement` shall find and visit the same approvals as at `R` = 17 for the same records and TICKs.
- [ ] **NC-GYM-CARD-ENGINE-SETTLE-272** — Where `R` is 18 or higher, when a run is resumed from a savepoint image committed between an `ACCOUNT_OPEN` and the step that finds the account, or between that step and the first cycle close of the account, `Settlement` shall leave after every later step the table that an uninterrupted run leaves.

### Start and layout

- [ ] **NC-GYM-CARD-ENGINE-RUN-461** — `fields`, `field`, `reserved` and `byte_name` of module `wire` shall answer at rules version 18 for LEDGER with the field `opening_day` at offset 30 of width 2, for AUTH with the field `stated_day` at offset 46 of width 2, and for every other byte and every other kind of slot as at rules version 17.
- [ ] **NC-GYM-CARD-ENGINE-RUN-462** — If the rules version of `ingress.manifest` is 18 and `Options::apply_version` is given and is not 18, then `start`, `check_inputs` and `applied_constants` shall each refuse with `CARD-E-VERSION` (exit code 64), whatever `stop_at_epoch` and `unchecked_change` are.
- [ ] **NC-GYM-CARD-ENGINE-RUN-463** — If the rules version of `ingress.manifest` is lower than 18 and `Options::apply_version` is 18, then `start`, `check_inputs` and `applied_constants` shall each refuse with `CARD-E-VERSION` (exit code 64), whatever `stop_at_epoch` and `unchecked_change` are.

## Rules version 20: limits by entry method, and giving back to a virtual card

Design: `engine-design.md` §24. *Limited*, *out of reach*, *entry test*, *cost*, *marked* and *use* are the words of `../rules/entry-limits-design.md` §1; `entry_points` is byte 39 of an AUTH slot, `card_left` bytes `56..60` of it as an `i32`, `presentation` byte 1 of an APPROVAL slot. These lines end at `R` = 19:

| Line | Its counterpart where `R` is 20 or higher |
|---|---|
| `NC-GYM-CARD-ENGINE-OPS-013` | `NC-GYM-CARD-ENGINE-OPS-430` |
| `NC-GYM-CARD-ENGINE-OPS-173` | `NC-GYM-CARD-ENGINE-OPS-427` |
| `NC-GYM-CARD-ENGINE-OPS-219` | `NC-GYM-CARD-ENGINE-OPS-425` |
| `NC-GYM-CARD-ENGINE-OPS-354` | `NC-GYM-CARD-ENGINE-OPS-422` |
| `NC-GYM-CARD-ENGINE-OPS-355` | `NC-GYM-CARD-ENGINE-OPS-423` |
| `NC-GYM-CARD-ENGINE-TICK-042`, `NC-GYM-CARD-ENGINE-TICK-239` | `NC-GYM-CARD-ENGINE-TICK-271` |

### Operators

- [ ] **NC-GYM-CARD-ENGINE-OPS-421** — Where `R` is 20 or higher, the intake chain shall have the operators, names, order, slot masks and scratch bytes that it has at `R` = 18.
- [ ] **NC-GYM-CARD-ENGINE-OPS-422** — Where `R` is 20 or higher, when `card.network` receives an `AUTH_DECIDE` leg that it passes on, it shall set `op_scratch[1]` to 7 where the leg carries the issuer that holds the account it names, is in time, has `op_scratch[0]` 2, carries no token that is not good, and fails the entry test of `../rules/entry-limits-design.md` §2.2, and otherwise to the value that it sets at `R` = 18.
- [ ] **NC-GYM-CARD-ENGINE-OPS-423** — Where `R` is 20 or higher, when `card.network` receives an `AUTH_DECIDE` leg that it passes on, it shall change the addressed AUTH slot as at `R` = 18, except that it adds the cost to `entry_points` where the run parameter `ENTRY_POINTS` is not 0, the leg carries the issuer that holds the account it names, is in time, has `op_scratch[0]` 2, carries no token that is not good, and passes the entry test.
- [ ] **NC-GYM-CARD-ENGINE-OPS-424** — Where `R` is 20 or higher, `card.network` shall take the entry test for every `primary_value` of `1 ..= 99,999,999` and every content of `entry_points`, a value above `ENTRY_POINTS` included, without a wrap of the cost or of its sum with `entry_points`.
- [ ] **NC-GYM-CARD-ENGINE-OPS-425** — Where `R` is 20 or higher, when `card.issuer` receives an `AUTH_DECIDE` leg that it logs, it shall log, where `op_scratch[1]` is 7, code 9 for a virtual card that is not good, otherwise code 3 for an account that is not open, otherwise code 5 where `op_scratch[2]` says that the limit refuses, and otherwise code 11; and for every other value of that byte the code that it logs at `R` = 18.
- [ ] **NC-GYM-CARD-ENGINE-OPS-426** — Where `R` is 20 or higher, when `card.issuer` logs code 11 for an `AUTH_DECIDE` leg, it shall leave `holds_window`, `card_left` and `card_word` unchanged and return `DROP`.
- [ ] **NC-GYM-CARD-ENGINE-OPS-427** — Where `R` is 20 or higher, when `card.issuer` receives an `AUTH_RECORD` leg for an APPROVAL slot whose `legs` has bit 0 clear, it shall write into `presentation` in bits 0 to 6 what it writes at `R` = 18 and in bit 7 a 1 exactly where the leg carries a number of class 3 and `APPROVAL.posted` (`u32` at byte 56) is 0.
- [ ] **NC-GYM-CARD-ENGINE-OPS-428** — Where `R` is 20 or higher, `card.issuer` shall compare the amount of an `AUTH_DECIDE` leg that carries a virtual card with `card_left` as signed numbers, so that no amount is approved where `card_left` is 0 or below.
- [ ] **NC-GYM-CARD-ENGINE-OPS-429** — Where `R` is 20 or higher, when a run is resumed from a savepoint image committed between two limited requests of one account, or between an approval by a virtual card and a clearing or the end of its hold, the slots, the egress and the dead letters after it shall be those of an uninterrupted run.
- [ ] **NC-GYM-CARD-ENGINE-OPS-430** — Where `R` is 20 or higher, `card.network` shall return `DROP` for an `AUTH_DECIDE` leg whose `op_scratch[0]` is 2 and whose request number is `network_next + 16` or more, with no byte of the slot and of `op_scratch` changed, and `PASS` for every other record it receives.
- [ ] **NC-GYM-CARD-ENGINE-OPS-431** — Where `R` is 20 or higher, `card.network` shall compare the request number of an `AUTH_DECIDE` leg with `network_next + 16` for every content of `network_next`, 65,535 included, without a wrap of the sum.

### Settlement

- [ ] **NC-GYM-CARD-ENGINE-TICK-271** — Where `R` is 20 or higher, `Settlement` shall leave after an effective TICK every byte of the slot table as it leaves it at `R` = 18 for the same table with bit 7 of every `presentation` clear, the same TICK and equal other run constants, except that it leaves bit 7 of every `presentation` as it was, sets `entry_points` to 0 in the AUTH slot of each account of which it closes a cycle, and sets `card_left` as `../rules/entry-limits-design.md` §5.2 prescribes.
- [ ] **NC-GYM-CARD-ENGINE-SETTLE-301** — Where `R` is 20 or higher, an approval with a log entry or a `response` 11 shall be noted, and be due, exactly when one with 10 is.
- [ ] **NC-GYM-CARD-ENGINE-SETTLE-302** — Where `R` is 20 or higher, when a step changes `card_left` of an account more than once, `Settlement` shall apply first the amounts that a window close gives back, in ascending order of request numbers, and then one sum for each marked approval, in ascending order of approval slots.
- [ ] **NC-GYM-CARD-ENGINE-SETTLE-303** — Where `R` is 20 or higher, `Settlement` shall form each new `card_left` in 64 bits and store −2,147,483,648 for a result below that and 99,999,999 for one above that.
- [ ] **NC-GYM-CARD-ENGINE-SETTLE-304** — Where `R` is 20 or higher, a `Settlement` that is built over a restored table shall set `card_left` and `entry_points` at every later TICK as one does that has seen every record before the savepoint.

### Interface and start

- [ ] **NC-GYM-CARD-ENGINE-RUN-491** — `RecordKind::all(20)` and `RecordKind::from_code` for rules version 20 shall return what they return for 18.
- [ ] **NC-GYM-CARD-ENGINE-RUN-492** — `wire::fields`, `wire::field`, `wire::reserved` and `wire::byte_name` shall give byte 39 of an AUTH slot as the field `entry_points` at rules version 20 and as a reserved byte at every rules version below 20, bytes `56..60` as the field `card_left` with a signed value at 20 and an unsigned one at 12, 13, 17 and 18, and every other byte at 20 as at 18.
- [ ] **NC-GYM-CARD-ENGINE-RUN-493** — `RunConstants::new` shall accept parameters with `R` = 20 exactly when it accepts them with `R` = 18, `ENTRY_MAX_SWIPED`, `ENTRY_MAX_KEYED`, `ENTRY_MAX_ON_FILE` and `ENTRY_MAX_ONLINE` are at most 99,999,999 and `ENTRY_POINTS` is at most 255, refuse them under the name of the first of these five that is above its bound when only that fails, and otherwise with the name of the same parameter as at `R` = 18.
- [ ] **NC-GYM-CARD-ENGINE-RUN-494** — If the rules version of `ingress.manifest` is 20 and `Options::apply_version` is given and is not 20, then `start` and `check_inputs` shall refuse with `CARD-E-VERSION` (exit code 64), whatever `unchecked_change` is.
- [ ] **NC-GYM-CARD-ENGINE-RUN-495** — If the rules version of `ingress.manifest` is not 20 and `Options::apply_version` is 20, then `start` and `check_inputs` shall refuse with `CARD-E-VERSION` (exit code 64), whatever `unchecked_change` is.

## Rules version 21: card numbers resolved in front of the engine

Design: `engine-design.md` §25. *Number*, *creation*, *bound*, *settled*, *entry* and *resolved record* are the words of `../rules/card-numbers-design.md` §1. The *resolver* is the wrapper of §25.1, the *number file* `numbers.bin` in the run directory. A line of an operator that speaks of an authorization leg speaks, where `R` is 21 or higher, of its resolved record, which is what the operator is given. These lines end at `R` = 20:

| Line | Its counterpart where `R` is 21 or higher |
|---|---|
| `NC-GYM-CARD-ENGINE-OPS-352` | `NC-GYM-CARD-ENGINE-OPS-451` |
| `NC-GYM-CARD-ENGINE-OPS-222` | `NC-GYM-CARD-ENGINE-OPS-453` |
| `NC-GYM-CARD-ENGINE-SETTLE-078` | `NC-GYM-CARD-ENGINE-SETTLE-321`, `NC-GYM-CARD-ENGINE-SETTLE-322` |
| `NC-GYM-CARD-ENGINE-RUN-121` | `NC-GYM-CARD-ENGINE-RUN-522` |
| `NC-GYM-CARD-ENGINE-RUN-069`, `NC-GYM-CARD-ENGINE-RUN-129` | `NC-GYM-CARD-ENGINE-RUN-523`, and for what the engine gets `NC-GYM-CARD-ENGINE-SETTLE-322`, `NC-GYM-CARD-ENGINE-SETTLE-326` |

### Operators

- [ ] **NC-GYM-CARD-ENGINE-OPS-451** — Where `R` is 21 or higher, `card.edge` shall return `REJECT` for an `ACCOUNT_OPEN`, an authorization leg or a `CREDENTIAL` whose `secondary_value` is not a number of the issuer that holds the account the record names, of class 0 for the first, 0 to 3 for the second and 1 to 3 for the third; for each of these with such a number exactly when it returns `REJECT` at `R` = 20 for the record that `../rules/card-numbers-specs.md` (`NC-GYM-CARD-RULES-NUMBER-027`) gives as the twin of one with such a number; and for every other data record exactly when it does at `R` = 20.
- [ ] **NC-GYM-CARD-ENGINE-OPS-452** — Where `R` is 21 or higher, when `card.network` receives an authorization leg or a `CREDENTIAL`, it shall write the slot bytes and the scratch byte, and return the verdict, that it does at `R` = 20 for the twin of the record.
- [ ] **NC-GYM-CARD-ENGINE-OPS-453** — Where `R` is 21 or higher, `card.limit` and `card.issuer` shall write the slot bytes and scratch bytes, and return the verdict, that they do at `R` = 20 for the twin of the record.
- [ ] **NC-GYM-CARD-ENGINE-OPS-454** — Where `R` is 21 or higher, `card.edge` and the resolver shall find by one function, which reads the record and the run constants alone, whether an `ACCOUNT_OPEN` or a `CREDENTIAL` that passes the host's checks is accepted.

### The resolver

- [ ] **NC-GYM-CARD-ENGINE-SETTLE-321** — Where `R` is 21 or higher, the source that `assemble` hands to the engine shall be the wrapper that notes addressed approvals around the resolver around the caller's source, so that an approval is noted from the `domain_id` of a resolved record.
- [ ] **NC-GYM-CARD-ENGINE-SETTLE-322** — Where `R` is 21 or higher, the source that `assemble` hands to the engine shall return after `restore_sidecar` the resolved record of every record of the caller's source, each once and in its order, return its count of records unchanged, and pass on every `seek`.
- [ ] **NC-GYM-CARD-ENGINE-SETTLE-323** — Where `R` is 21 or higher, when the resolver meets a record whose `status_flag` is `0xFF`, whether or not the engine accepts it, it shall return no record behind it in the same `pull`.
- [ ] **NC-GYM-CARD-ENGINE-SETTLE-324** — Where `R` is 21 or higher, while the resolver holds back records that the inner source gave it, it shall return these in its next pulls and not pull the inner source.
- [ ] **NC-GYM-CARD-ENGINE-SETTLE-325** — Where `R` is 21 or higher, when a `pull` of the resolver ends with a record whose `status_flag` is `0xFF` and creations before it have entries that are not in the number file, the resolver shall write these with one `write_at` directly behind the entries before them and call `sync_data` on the file, both before the `pull` returns; and when there are none, call neither.
- [ ] **NC-GYM-CARD-ENGINE-SETTLE-326** — Where `R` is 21 or higher, `sidecar_offset` of the source that `assemble` hands to the engine shall be 32 times the number of entries that the resolver has read at the restore or written and synced since.
- [ ] **NC-GYM-CARD-ENGINE-SETTLE-327** — Where `R` is 21 or higher, until `restore_sidecar` is called the resolver shall return the records of the inner source as they come, enter none into its list, call nothing on the storage of the number file, and at a `seek` drop the records it holds back.
- [ ] **NC-GYM-CARD-ENGINE-SETTLE-328** — Where `R` is 21 or higher, when `restore_sidecar` is called with a length `L`, the resolver shall build its list from the `L` bytes at the beginning of the number file, after that call `set_len` with `L` and `sync_data` on the file where it is longer, and then call `restore_sidecar` with `L` on the inner source.
- [ ] **NC-GYM-CARD-ENGINE-SETTLE-329** — Where `R` is 21 or higher, if a call on the storage of the number file fails, then the `pull` or `restore_sidecar` that made it shall return that error, and the `pull` hand on no record.
- [ ] **NC-GYM-CARD-ENGINE-SETTLE-330** — Where `R` is 21 or higher, if `restore_sidecar` is called with a length that is no multiple of 32 or above `128 × A`, or finds a number file that is shorter than it, or an entry in it whose checksum, zero bytes or byte 13 are not those of `../rules/card-numbers-specs.md` (`NC-GYM-CARD-RULES-NUMBER-030`, `NC-GYM-CARD-RULES-NUMBER-031`), then the resolver shall return `CARD-E-NUMBERS` (exit code 65) and leave the file as it is, the bytes behind that length included.
- [ ] **NC-GYM-CARD-ENGINE-SETTLE-331** — Where `R` is 21 or higher, when the resolver has returned an END_OF_STREAM that the engine accepts, it shall return every record behind it as it comes and call nothing on the storage of the number file.
- [ ] **NC-GYM-CARD-ENGINE-SETTLE-332** — Where `R` is 21 or higher, when a run is stopped at any point and resumed from any image it committed, the slots, the egress, the dead letters and, at every barrier, the committed number file shall be those of an uninterrupted run.
- [ ] **NC-GYM-CARD-ENGINE-SETTLE-333** — Where `R` is 20 or lower, the source that `assemble` hands to the engine shall have no resolver, call nothing on `Seams::numbers`, and return the `sidecar_offset` of the caller's source.
- [ ] **NC-GYM-CARD-ENGINE-SETTLE-334** — Where `R` is 21 or higher, the resolver shall enter a creation with the record index that is the target of the last `seek` before `restore_sidecar`, 0 on a fresh start, and one more for each record that it has returned since `restore_sidecar`.
- [ ] **NC-GYM-CARD-ENGINE-SETTLE-335** — Where `R` is 21 or higher, when `restore_sidecar` is called, the resolver shall open `numbers.bin` in the directory of the savepoint's base path through `Seams::numbers`, for reading and writing, create no file, and return `CARD-E-NUMBERS` (exit code 65) where there is none, whatever the length.

### Interface and start

- [ ] **NC-GYM-CARD-ENGINE-RUN-511** — `RunConstants::new` shall accept parameters with `R` = 21 exactly when it accepts them with `R` = 20, and refuse them under the same name.
- [ ] **NC-GYM-CARD-ENGINE-RUN-512** — `RecordKind::all(21)` and `wire::fields`, `wire::field`, `wire::reserved` and `wire::byte_name` at rules version 21 shall give what they give at 20.
- [ ] **NC-GYM-CARD-ENGINE-RUN-513** — Where `R` is 21 or higher, if `numbers.bin` exists in the run directory and is not plain, then `start` shall refuse with `CARD-E-FILE-KIND` (exit code 65).
- [ ] **NC-GYM-CARD-ENGINE-RUN-514** — Where `R` is 21 or higher, if a savepoint image is valid and `numbers.bin` does not exist, then `start` shall refuse with `CARD-E-SINK-MISSING` (exit code 65).
- [ ] **NC-GYM-CARD-ENGINE-RUN-515** — Where `R` is 21 or higher, if the `slab_write_offset` of a valid savepoint image, or the number file up to that of the newest one, is such that `restore_sidecar` would refuse by `NC-GYM-CARD-ENGINE-SETTLE-330`, then `start` shall refuse with `CARD-E-NUMBERS` (exit code 65) before a wrapper is called and leave every file as it was.
- [ ] **NC-GYM-CARD-ENGINE-RUN-516** — Where `R` is 21 or higher, `create_sinks` shall create `numbers.bin` where and when it creates `egress.bin` and `dlq.bin`, and sync the directory after the last of the three.
- [ ] **NC-GYM-CARD-ENGINE-RUN-517** — Where `R` is 21 or higher, `start` shall obtain the storage of the number file by a second call of `Wrappers::storage`, and call that storage with the path of `numbers.bin` alone.
- [ ] **NC-GYM-CARD-ENGINE-RUN-518** — Where `R` is 21 or higher, a comparison or a digest of a finished run shall take the first `slab_write_offset` bytes of `numbers.bin`, that of the newest valid image, and nothing behind them.
- [ ] **NC-GYM-CARD-ENGINE-RUN-519** — If the rules version of `ingress.manifest` is 21 and `Options::apply_version` is given and is not 21, then `start` and `check_inputs` shall refuse with `CARD-E-VERSION` (exit code 64), whatever `unchecked_change` is.
- [ ] **NC-GYM-CARD-ENGINE-RUN-520** — If the rules version of `ingress.manifest` is not 21 and `Options::apply_version` is 21, then `start` and `check_inputs` shall refuse with `CARD-E-VERSION` (exit code 64), whatever `unchecked_change` is.
- [ ] **NC-GYM-CARD-ENGINE-RUN-521** — Where `R` is 20 or lower, `start` shall neither read, write, create nor remove `numbers.bin`.
- [ ] **NC-GYM-CARD-ENGINE-RUN-522** — Where `R` is 21 or higher, when every start check has passed, `start` shall call the methods of the caller's `Wrappers` in the order `source`, `egress`, `dlq`, `storage` for the savepoint, `storage` for the number file, `tick`, and none of them once more.
- [ ] **NC-GYM-CARD-ENGINE-RUN-523** — Where `R` is 21 or higher, each call of the engine on a sink or on the storage of the savepoint, and each call of the resolver on its inner source or on the storage of the number file, shall reach the value that the caller's `Wrappers` returned for it, and the caller of that call get this value's own result.
- [ ] **NC-GYM-CARD-ENGINE-RUN-524** — Where `R` is 21 or higher, if several start checks would fail, then `start` shall return the error of the first in the order of `NC-GYM-CARD-ENGINE-RUN-045`, with the kind of `numbers.bin` directly after that of `dlq.bin`, a length that a valid image counts and that is no multiple of 32 or above `128 × A` directly after the savepoint images, a missing `numbers.bin` directly after a missing `dlq.bin`, and the length and the entries of `numbers.bin` directly after the checks of the restore.
- [ ] **NC-GYM-CARD-ENGINE-RUN-525** — Where `R` is 21 or higher, if a directory stands at the path of `numbers.bin`, or the file exists and cannot be opened for reading and writing, then `start` shall refuse at a start check with `NC-E-IO` (exit code 74).
- [ ] **NC-GYM-CARD-ENGINE-RUN-526** — Where `R` is 21 or higher, if `numbers.bin` is gone, is not plain or is shorter than the `slab_write_offset` of the newest valid image, then `Begun::check` shall return `CARD-E-CHANGED`, after the checks of `NC-GYM-CARD-ENGINE-RUN-174`.
