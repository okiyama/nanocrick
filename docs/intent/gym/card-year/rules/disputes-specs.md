Provisional: built on the draft's recommended option. Julian has not ruled.

# rules — EARS Specs for Disputes (`NC-GYM-CARD-RULES-DISP`)

Design: `disputes-design.md`. Worked examples: `disputes-examples.md`. Markers: `[x]` implemented, `[ ]` active gap, `[D]` deferred. These lines are rules version 4, `R = 4`: rules version 3 (`rules-specs.md`) and what stands here. "The card year", *accepted*, *dead-letter*, *window*, *credited* of a payment, *late fee*, the slot formulas, `A`, `C`, `N`, `I`, `START_DAY`, `START_NS`, `OPEN_NS`, `DAY_NS` and `dom` are those of `rules-specs.md`.

**Where they hold.** Every line below holds where the run parameter `R` is 4, unless it names another version. Every line of `rules-specs.md` whose condition `R = 4` meets ("2 or higher", "3 or higher", or none) holds as well, except as the section *Lines of version 3 that read differently* says.

**Basis.** Each line ends with its source in brackets: a paragraph of 12 CFR Part 1026 (`13(b)(1)` is 1026.13(b)(1)), a comment of Supplement I to it (`13(c)(2)-1`), or "house rule". Every layout, code and name is a house rule, also where the bracket names what it serves.

**Words.**

- `S` is the timestamp of an effective TICK; `p` is `WORLD.last_settle_ns` before its step, or `START_NS` when that is 0. The *first day* of the step is `p / DAY_NS`, its *last day* is `(S − 1) / DAY_NS`, both truncated. When the window begins and ends within one day, its closing midnight included, the two are that day. Before the first effective TICK of a run, `p` is `START_NS`; a first TICK at `START_NS` itself has the first day `START_DAY` and the last day `START_DAY − 1`.
- `v` is `LEDGER.cycles_closed` of the account at the moment a rule is applied; it grows within a step that closes cycles. `statement(a, c)` is *cut* when `c < v`.
- `approval(a, n)` is *posted* when its `posted` is not 0. The *item* of a dispute is the approval whose slot id is the dispute's `approval_slot`.
- A DISPUTE slot in state 0 holds no dispute yet, and sums over disputes take 0 for it. A dispute is *open* in state 1, *ended* in states 2 to 5 and *refused* in states 6 to 9. It *was opened* when it is open or ended.
- The *disputed amount* of a dispute that was opened is the lesser of its `claim_amount` and the `posted` of its item.
- A *stored second* of a timestamp is that of `WIRE-016`.
- `M(b, f)` is 0 when `b <= 0`, and otherwise the least of `b`, 99,999,999 and the greater of 2,500 and `b / 100 + f`, the division truncated.

## DISP: parameters and identifiers

- [ ] **NC-GYM-CARD-RULES-DISP-001** — The card year shall take the run parameter `D`, the number of DISPUTE slots per account, from the line `disputes_per_account` of the manifest, and the oracle from the field `disputes_per_account: u32` of its `Params`; if a manifest with `R = 4` has no such line, then the card year shall refuse the run. [house rule]
- [ ] **NC-GYM-CARD-RULES-DISP-002** — If `D` lies outside `0 ..= 65,535`, then the card year shall refuse the run. [house rule]
- [ ] **NC-GYM-CARD-RULES-DISP-003** — If `1 + A × (2 + C + N + D)`, evaluated without overflow, exceeds `2^32 − 1`, then the card year shall refuse the run. [house rule]
- [ ] **NC-GYM-CARD-RULES-DISP-004** — When the flags or the named parameter set from which a manifest is made give no value for `D`, the card year shall state 8 in that manifest. [house rule]
- [ ] **NC-GYM-CARD-RULES-DISP-005** — The card year shall use slot `dispute(a, k) = 1 + 2A + A × C + A × N + a × D + k` as the DISPUTE slot of number `k` of account `a`, for `k` in `0 ..= D − 1`. [house rule]
- [ ] **NC-GYM-CARD-RULES-DISP-006** — The card year's table shall have exactly `slot_count = 1 + A × (2 + C + N + D)` slots. [house rule]
- [ ] **NC-GYM-CARD-RULES-DISP-007** — Where `R` is 1, 2 or 3, if a program is handed a value for `D` other than by a manifest, then the card year shall give the outcome that the rules of that version define without it; if a manifest has the line `disputes_per_account`, then the card year shall refuse the run. [house rule]
- [ ] **NC-GYM-CARD-RULES-DISP-008** — When a stream that has no data record with `category_code` 6 or 7 and none whose `domain_id` is a DISPUTE slot of the run with `R = 4` is run once with `R = 3` and once with `R = 4`, both runs accepted and all other parameters equal, `RUN_TAG` included, the card year shall produce equal egress, equal dead letters, equal slots `0 ..= 2A + A × C + A × N` except `APPROVAL.posted_cycle` (`u8` at byte 51), and only zero bytes in the DISPUTE slots. [house rule]

## DISP: records

- [ ] **NC-GYM-CARD-RULES-DISP-009** — The card year shall treat a data record with `category_code = 6` as a `DISPUTE_CLAIM`, the cardholder's billing-error notice, whose `domain_id` is a DISPUTE slot and whose `primary_value` is the claimed amount in cents. [13(b), 13(d)-1]
- [ ] **NC-GYM-CARD-RULES-DISP-010** — The card year shall read the payload of a `DISPUTE_CLAIM` as `account_slot` (`u32` at record byte 64), `approval_slot` (`u32` at record byte 68), `reason` (`u8` at record byte 72) and 55 bytes that must be zero (record bytes 73 to 127). [house rule]
- [ ] **NC-GYM-CARD-RULES-DISP-011** — The card year shall read `reason` as 1 `UNAUTHORIZED`, credit not extended to the cardholder or a person with authority, or 3 `NOT_AS_AGREED`, property or services not accepted or not delivered as agreed. [13(a)(1), 13(a)(3)]
- [ ] **NC-GYM-CARD-RULES-DISP-012** — The card year shall treat a data record with `category_code = 7` as a `DISPUTE_VERDICT`, the issuer's finding, whose `domain_id` is a DISPUTE slot and whose `primary_value` is the amount found in error, in cents, when `verdict` is 1, and is stored but decides nothing when it is 2. [13(e), 13(f)]
- [ ] **NC-GYM-CARD-RULES-DISP-013** — The card year shall read the payload of a `DISPUTE_VERDICT` as `account_slot` (`u32` at record byte 64), 4 bytes that must be zero (record bytes 68 to 71), `verdict` (`u8` at record byte 72; 1 `UPHELD`, 2 `DENIED`) and 55 bytes that must be zero (record bytes 73 to 127). [house rule]

## DISP: application checks

"A dispute leg" is a data record that passes every host check and has `category_code` 6 or 7. To *reject* it is to dead-letter it with `dlq_reason = 11` and `dlq_op_index = 0`, changing no slot and writing nothing to egress.

- [ ] **NC-GYM-CARD-RULES-DISP-014** — If a dispute leg has a `domain_id` that is not a DISPUTE slot (`1 + 2A + A × C + A × N ..= slot_count − 1`), then the card year shall reject it. [house rule]
- [ ] **NC-GYM-CARD-RULES-DISP-015** — If a dispute leg has an `account_slot` that is not `auth(a)` of the account `a` whose DISPUTE slot its `domain_id` is, then the card year shall reject it. [house rule]
- [ ] **NC-GYM-CARD-RULES-DISP-016** — If a `DISPUTE_CLAIM` has an `approval_slot` that is not an APPROVAL slot of the account whose DISPUTE slot its `domain_id` is, then the card year shall reject it. [house rule]
- [ ] **NC-GYM-CARD-RULES-DISP-017** — If a `DISPUTE_CLAIM` has a `reason` other than 1 and 3, then the card year shall reject it. [house rule]
- [ ] **NC-GYM-CARD-RULES-DISP-018** — If a `DISPUTE_VERDICT` has a `verdict` other than 1 and 2, then the card year shall reject it. [house rule]
- [ ] **NC-GYM-CARD-RULES-DISP-019** — If a dispute leg has a non-zero byte among the payload bytes that must be zero, then the card year shall reject it. [house rule]
- [ ] **NC-GYM-CARD-RULES-DISP-020** — When a dispute leg meets none of the conditions of `DISP-014` to `DISP-019` and has `CRC_PRESENT` set, `OPEN_NS <= timestamp_ns < END_NS`, `1 <= primary_value <= 99,999,999` and `secondary_value = 0`, the card year shall accept it, whatever any slot holds. [house rule]

## DISP: slots

- [ ] **NC-GYM-CARD-RULES-DISP-021** — The card year shall lay out a DISPUTE slot as `legs` (`u8` at byte 0), `reason` (`u8` at byte 1), `verdict` (`u8` at byte 2), reserved byte 3, `approval_slot` (`u32` at byte 4), `claim_amount` (`u32` at byte 8), `claim_s` (`u32` at byte 12), `verdict_amount` (`u32` at byte 16), `verdict_s` (`u32` at byte 20), `fee_credited` (`u32` at byte 24), reserved bytes 28 to 47, `state` (`u8` at byte 48), `closed_cycle` (`u8` at byte 49), reserved bytes 50 to 51, `opened_day` (`u32` at byte 52), `resolve_by` (`u32` at byte 56) and `credited` (`u32` at byte 60). [house rule]
- [ ] **NC-GYM-CARD-RULES-DISP-022** — The card year shall use bit 0 of `DISPUTE.legs` for "an accepted `DISPUTE_CLAIM` was received" and bit 1 for "an accepted `DISPUTE_VERDICT` was received", and keep bits 2 to 7 zero. [house rule]
- [ ] **NC-GYM-CARD-RULES-DISP-023** — The card year shall encode `DISPUTE.state` as 0 no claim taken in, 1 `OPEN`, 2 `CREDITED`, 3 `CREDITED_PART`, 4 `DENIED`, 5 `LAPSED`, 6 `REFUSED_NOT_OPEN`, 7 `REFUSED_NOT_POSTED`, 8 `REFUSED_DUPLICATE` or 9 `REFUSED_LATE`, and hold no other value there. [house rule]
- [ ] **NC-GYM-CARD-RULES-DISP-024** — When the post rule posts a clearing to an approval, the card year shall set `APPROVAL.posted_cycle` (`u8` at byte 51) to `v` as it stands before any cycle close of the step, whether or not a later statement of the run is cut. [13(b)(1)]
- [ ] **NC-GYM-CARD-RULES-DISP-025** — The card year shall use bit 1 of `STATEMENT.flags` (`u8` at byte 41) for `IN_DISPUTE` and keep bits 2 to 7 zero. [13(d)(4)]

## DISP: intake

- [ ] **NC-GYM-CARD-RULES-DISP-026** — When an accepted `DISPUTE_CLAIM` addresses a slot whose `legs` bit 0 is clear, whatever its bit 1, the card year shall set that bit, copy `reason` and `approval_slot` from the leg, set `claim_amount` to its `primary_value` and `claim_s` to its stored second, and change no other byte. [house rule]
- [ ] **NC-GYM-CARD-RULES-DISP-027** — When an accepted `DISPUTE_CLAIM` addresses a slot whose `legs` bit 0 is set, whatever the leg names, the card year shall change no byte. [house rule]
- [ ] **NC-GYM-CARD-RULES-DISP-028** — When an accepted `DISPUTE_VERDICT` addresses a slot whose `legs` bit 1 is clear, whatever its `state` and bit 0, the card year shall set that bit, copy `verdict` from the leg, set `verdict_amount` to its `primary_value` and `verdict_s` to its stored second, and change no other byte. [house rule]
- [ ] **NC-GYM-CARD-RULES-DISP-029** — When an accepted `DISPUTE_VERDICT` addresses a slot whose `legs` bit 1 is set, whatever the leg finds, the card year shall change no byte. [house rule]
- [ ] **NC-GYM-CARD-RULES-DISP-030** — When a dispute leg is accepted, the card year shall write nothing to egress for it. [house rule]

## DISP: opening

A claim is *taken in* by the first settlement step that finds `legs` bit 0 set and `state` 0.

- [ ] **NC-GYM-CARD-RULES-DISP-031** — When an effective TICK is applied, the card year shall take in the claims of an account after its window close, its approvals and the credit of its payments, in ascending slot number `k`, and before any closed day is processed. [house rule]
- [ ] **NC-GYM-CARD-RULES-DISP-032** — When a claim is taken in, the card year shall set `state` to the code of the first of these tests that applies, and to 1 `OPEN` when none does: 6 when `AUTH.status` of the account is 0; 7 when the item is not posted; 8 when another dispute of the account that was opened, by an earlier step or earlier in this one, has the same `approval_slot`; 9 when `DISP-034` finds the claim late. [house rule for 6 to 8; 13(b)(1) for 9]
- [ ] **NC-GYM-CARD-RULES-DISP-033** — When a claim is taken in, the card year shall not refuse it because a refused dispute names the same item. [house rule]
- [ ] **NC-GYM-CARD-RULES-DISP-034** — When a claim with `reason` 3 names an item whose `posted_cycle` `g` is below `v`, the card year shall find it late exactly when the first day of the step is greater than `STATEMENT.cut_day` of `statement(a, g)` + 60. [13(b)(1)]
- [ ] **NC-GYM-CARD-RULES-DISP-035** — When a claim with `reason` 1 is taken in, the card year shall not find it late, however long ago a statement showed the item. [12(b)(3)-3 for not refusing it; that such a claim then has the clocks and endings of 1026.13 is a house rule]
- [ ] **NC-GYM-CARD-RULES-DISP-036** — When a claim names a posted item that no cut statement contains (`posted_cycle = v`), the card year shall not find it late. [house rule]
- [ ] **NC-GYM-CARD-RULES-DISP-037** — When a dispute is opened, the card year shall set `opened_day` to the first day of the step. [house rule]
- [ ] **NC-GYM-CARD-RULES-DISP-038** — When a dispute is opened with `opened_day` `r`, the card year shall set `resolve_by` to the lesser of `r + 90` and the day with day of the month `AUTH.cycle_day` in the second calendar month after that of `e`, where `e` is the smallest epoch day with `e >= r` and `dom(e) = cycle_day`. [13(c)(2), 13(c)(2)-1]
- [ ] **NC-GYM-CARD-RULES-DISP-039** — When a claim is refused, the card year shall leave `closed_cycle`, `opened_day`, `resolve_by`, `credited` and `fee_credited` at 0. [house rule]
- [ ] **NC-GYM-CARD-RULES-DISP-040** — When a dispute is opened, the card year shall change no byte outside its DISPUTE slot on its behalf, so that the disputed amount goes on using up open-to-buy and standing on statements. [13(d)(4)]

## DISP: endings

- [ ] **NC-GYM-CARD-RULES-DISP-041** — When an effective TICK is applied, the card year shall, after all claims of the account are taken in and before any closed day is processed, end in ascending `k` every open dispute of the account whose `legs` bit 1 is set and whose `resolve_by` is not less than the last day of the step, whatever `verdict_s` is, also when the verdict arrived in an earlier window than the claim. [13(c)(2)]
- [ ] **NC-GYM-CARD-RULES-DISP-042** — When a dispute ends by a `verdict` of 1 whose `verdict_amount` is at least the disputed amount, the card year shall set `state` to 2 `CREDITED` and `credited` to the disputed amount. [13(e)(1)]
- [ ] **NC-GYM-CARD-RULES-DISP-043** — When a dispute ends by a `verdict` of 1 whose `verdict_amount` is less than the disputed amount, the card year shall set `state` to 3 `CREDITED_PART` and `credited` to `verdict_amount`. [13(f)(3), 13(f)-1.i]
- [ ] **NC-GYM-CARD-RULES-DISP-044** — When a dispute ends by a `verdict` of 2, the card year shall set `state` to 4 `DENIED` and leave `credited` and `fee_credited` at 0, whatever its `verdict_amount`. [13(f)]
- [ ] **NC-GYM-CARD-RULES-DISP-045** — When a closed day `d` is processed, the card year shall end in ascending `k` every open dispute of the account with `resolve_by = d`, setting `state` to 5 `LAPSED` and `credited` to the disputed amount. [13(c)(2)-2]
- [ ] **NC-GYM-CARD-RULES-DISP-046** — When a closed day is processed for an account, the card year shall make its due test first, with the late fee that brings, then end its disputes that lapse on that day, then close its cycle. [house rule]
- [ ] **NC-GYM-CARD-RULES-DISP-047** — When a dispute ends, the card year shall set `closed_cycle` to `v`. [house rule]
- [ ] **NC-GYM-CARD-RULES-DISP-048** — When a dispute ends with a `credited` that is not 0, the card year shall subtract `credited + fee_credited` from `LEDGER.posted_balance`, also when the result is negative. [13(e)(1), 1026.11(a)(1)]
- [ ] **NC-GYM-CARD-RULES-DISP-081** — When several disputes of an account end in one step or on one closed day, the card year shall complete each ending, `state`, `credited`, `closed_cycle`, `fee_credited` and `posted_balance` included, before it begins the next. [house rule]
- [ ] **NC-GYM-CARD-RULES-DISP-049** — When a dispute ends, the card year shall change no byte of the LEDGER slot but those of `posted_balance` on its behalf: the credit is no payment, and `cycle_payments`, `cycle_purchases`, `past_due` and `cycle_late_fee` stay as they are. [house rule]
- [ ] **NC-GYM-CARD-RULES-DISP-050** — When a dispute has ended or was refused, the card year shall change none of its bytes 24 to 63 afterwards, whatever legs arrive, except that `DISP-083` may raise `fee_credited`. [13(c)(2)-2, 13(h)]

## DISP: late fees and the credits that bear on them

These lines define what part of a late fee the cardholder still owes. In them `i`, `j` and `h` are numbers of cut statements of one account, and `t` is a cycle index, at most `v`, that says which credits are looked at: those of disputes with a `closed_cycle` of at most `t`. `K(i, t)` is defined for `t > i`, `Q(i, t)` and `amt(i, t)` for `t >= i`. `K(i, t)` rests on `Q` and `amt` of the same `i`, and these on `K` of lower statement numbers only, so all are computed in ascending `i`.

- [ ] **NC-GYM-CARD-RULES-DISP-051** — The card year shall let a dispute *count* for `statement(a, i)` exactly when it was opened, the `posted_cycle` of its item is at most `i`, its `opened_day` is at most the statement's `due_day`, and it is open or has a `closed_cycle` greater than `i`. [13(d)(1); for a dispute that has ended since, 13(g)(3), 13(d)(1)-3 and 13(g)(1)-1]
- [ ] **NC-GYM-CARD-RULES-DISP-052** — The card year shall let a dispute *touch* `statement(a, i)` exactly when it was opened, the `posted_cycle` of its item is at most `i`, and its `opened_day` is greater than the statement's `due_day`. [13(d)(1), 13(e)(1)]
- [ ] **NC-GYM-CARD-RULES-DISP-053** — The card year shall take `X(i)` as the sum of the disputed amounts of the disputes that count for `statement(a, i)`, each in full, also when it has ended since. [13(d)(1)]
- [ ] **NC-GYM-CARD-RULES-DISP-061** — The card year shall take, for each cut `statement(a, i)`, `F(i)`, the fee charged for missing it, and `P(i)`, all payments credited to the account after the step that cut it and up to the cut of the next statement, those credited after its `due_day` included, as the `late_fee` and `payments` of `statement(a, i + 1)` when that is cut, and otherwise as `LEDGER.cycle_late_fee` and `LEDGER.cycle_payments`. [house rule]
- [ ] **NC-GYM-CARD-RULES-DISP-062** — The card year shall take `Y(i, t)` as the sum of `credited` over the disputes of the account that touch `statement(a, i)`, have ended and have a `closed_cycle` of at most `t`. [13(e)(1)]
- [ ] **NC-GYM-CARD-RULES-DISP-054** — The card year shall take `L(i, j, t)`, for `j < i`, the part of the fee `F(j)` that is asked for on `statement(a, i)`, as 0 when a dispute that counts for `statement(a, i)` touches `statement(a, j)`; otherwise as the lesser of `K(j, t)` and `LATE_FEE_FIRST` when a dispute that counts for `statement(a, i)` touches `statement(a, h)` for some `h < j`; and otherwise as `K(j, t)`. [13(d)(1)]
- [ ] **NC-GYM-CARD-RULES-DISP-055** — The card year shall take `Q(i, t)`, the minimum of `statement(a, i)` without what is disputed or has been credited, as `M(new_balance − X(i) − Y(i, t) − Z, f)`, with the `new_balance` of `statement(a, i)`, `Z` the sum of `K(j, i) − L(i, j, t)` over all `j < i`, and `f` equal to `L(i, i − 1, t)`, or 0 when `i` is 0. [13(d)(1), 13(e)(1); the formula is a house rule]
- [ ] **NC-GYM-CARD-RULES-DISP-082** — The card year shall take `amt(i, t)`, the amount from which a fee for missing `statement(a, i)` is taken, as `LATE_FEE_REPEAT` when `K(j, t)` is not 0 for at least one `j` with `max(0, i − 6) <= j <= i − 1`, and otherwise as `LATE_FEE_FIRST`. [house rule; 52(b)(1)(ii)-1.i would allow a credited fee to count]
- [ ] **NC-GYM-CARD-RULES-DISP-063** — The card year shall take `K(i, t)`, the *kept fee*, the part of `F(i)` that would have been charged without the credited amounts and without the fees they caused, as 0 when `Q(i, t)` is less than `Q(i, i)` and `P(i)` is at least `Q(i, t)`, and otherwise as the least of `F(i)`, `amt(i, t)` and `Q(i, t)`. [13(e)(1), 13(c)(2)-2]

## DISP: the required minimum

- [ ] **NC-GYM-CARD-RULES-DISP-056** — The card year shall take `req(c)`, what the cardholder has to have paid by the `due_day` of a cut `statement(a, c)`, as `Q(c, c)`, which is the statement's `minimum_due` when no dispute counts for it. [13(d)(1)]
- [ ] **NC-GYM-CARD-RULES-DISP-057** — When the due test of `statement(a, c)` is made, the card year shall let it fail, setting `LEDGER.past_due` to 1, exactly when `LEDGER.cycle_payments` is less than `req(c)`. [13(d)(1), 13(d)(2)]
- [ ] **NC-GYM-CARD-RULES-DISP-058** — When the due test of `statement(a, c)` fails, the card year shall charge as late fee the lesser of `req(c)` and `amt(c, c + 1)`, with the credits given before the test. [1026.52(b)(2)(i)(A), 52(b)(2)(i)-1, 13(d)(1)]
- [ ] **NC-GYM-CARD-RULES-DISP-059** — When a cycle closes, the card year shall compute `STATEMENT.minimum_due` of `statement(a, c)` as `M(new_balance, f)`, with `f` equal to `K(c − 1, c)`, or 0 when `c` is 0, so that disputed amounts are included and the part of a late fee that has been credited is not. [13(d)(4), 13(e)(1)]
- [ ] **NC-GYM-CARD-RULES-DISP-060** — When a cycle closes for an account, the card year shall set `IN_DISPUTE` on the statement exactly when a dispute of the account is open at that moment. [13(d)(4)]

## DISP: crediting late fees

- [ ] **NC-GYM-CARD-RULES-DISP-064** — When a dispute ends with a `credited` that is not 0, the card year shall set its `fee_credited` to the sum of `F(i) − K(i, v)` over all cut statements of the account, evaluated with this dispute's `state`, `credited` and `closed_cycle` already set, less the sum of `fee_credited` over the account's other disputes. [13(e)(1), 13(f)(3), 13(c)(2)-2]
- [ ] **NC-GYM-CARD-RULES-DISP-083** — When an effective TICK is applied and a dispute of the account has a `credited` that is not 0 and a `closed_cycle` equal to `v`, the card year shall, after the credit of the account's payments and before its claims are taken in, add the sum of `F(i) − K(i, v)` over all cut statements of the account, less the sum of `fee_credited` over all its disputes, to the `fee_credited` of the lowest-numbered such dispute, and subtract the same amount from `LEDGER.posted_balance`. [house rule]
- [ ] **NC-GYM-CARD-RULES-DISP-065** — When a late fee has been credited, in whole or in part, the card year shall leave every `STATEMENT.late_fee` and `LEDGER.cycle_late_fee` as charged, so that the fee stays in the year-to-date total. [7(b)(6)-5]
- [ ] **NC-GYM-CARD-RULES-DISP-066** — When a program of the card year shows a cut `statement(a, c)` as text, it shall show, for each dispute of the account in states 2, 3 and 5 with `closed_cycle = c`, its `credited` as a credit and, when that is not 0, its `fee_credited` as another. [7(b)(3)]
- [ ] **NC-GYM-CARD-RULES-DISP-084** — When a program of the card year shows as text a cut statement that has `IN_DISPUTE` set, it shall say with the `minimum_due` that payment of a disputed amount and of the charges related to it is not required while the dispute is open. [13(d)(4), 13(d)(1)-2]

## DISP: invariants

"At every barrier" is at every accepted CHECKPOINT of any stream. `m` is the lesser of `LEDGER.cycles_closed` and `C`. Each line is one predicate over one table and the run parameters, unless it says otherwise. DV1, DV2 and DV3 are reported under these names, never as V2, V3 or V4; what is left of `INV-003` is reported as V3. For an account with a dispute in states 1 to 5 whose `approval_slot` is not an APPROVAL slot of that account, a checker reports DV5 and evaluates no other line that needs the item.

- [ ] **NC-GYM-CARD-RULES-DISP-067** — At every barrier (DV1), `posted_balance` of each account shall be what `INV-002` gives, less the sum of `credited + fee_credited` over its disputes. [house rule]
- [ ] **NC-GYM-CARD-RULES-DISP-068** — At every barrier (DV2), `new_balance` of each `statement(a, c)` with `c < m` shall be `previous_balance + purchases − payments + late_fee`, less the sum of `credited + fee_credited` over the account's ended disputes with `closed_cycle = c`. [house rule]
- [ ] **NC-GYM-CARD-RULES-DISP-069** — At every barrier (DV3), `posted_balance` of each account shall be what `INV-004` gives, less the sum of `credited + fee_credited` over its ended disputes with `closed_cycle = m`. [house rule]
- [ ] **NC-GYM-CARD-RULES-DISP-070** — At every barrier (DV4), each open dispute shall have `resolve_by >= START_DAY + days_closed`. [13(c)(2)]
- [ ] **NC-GYM-CARD-RULES-DISP-071** — At every barrier (DV5), each dispute that was opened shall have the `resolve_by` that `DISP-038` gives for its `opened_day`, an `opened_day` in `START_DAY ..= START_DAY + days_closed`, an item of its account that is posted, and, with `reason` 3 and an item whose `posted_cycle` `g` is below `m`, an `opened_day` of at most `cut_day` of `statement(a, g)` + 60. [13(b)(1), 13(c)(2)]
- [ ] **NC-GYM-CARD-RULES-DISP-072** — At every barrier (DV6), no two disputes that were opened shall have the same `approval_slot`. [house rule]
- [ ] **NC-GYM-CARD-RULES-DISP-073** — At every barrier (DV7), each DISPUTE slot shall hold a `state` of at most 9 and a `legs` of at most 3; in state 0, 0 in bytes 24 to 63, whatever its `legs`; in states 1 to 9, `legs` bit 0 set; in states 1 to 5, a `reason` of 1 or 3; in state 2, `legs` bit 1 set, `verdict` 1, a `verdict_amount` of at least the disputed amount and a `credited` equal to the disputed amount; in state 3, `legs` bit 1 set, `verdict` 1 and a `credited` equal to `verdict_amount` and less than the disputed amount; in state 4, `legs` bit 1 set and `verdict` 2; in state 5, a `credited` equal to the disputed amount; in states 1 and 4, a `credited` of 0; in state 1, a `closed_cycle` of 0; and in states 6 to 9, 0 in `fee_credited`, `closed_cycle`, `opened_day`, `resolve_by` and `credited`. [house rule]
- [ ] **NC-GYM-CARD-RULES-DISP-074** — At every barrier (DV8), for each `t` in `0 ..= m`, the sum of `fee_credited` over an account's disputes with a `closed_cycle` of at most `t` shall equal the sum of `F(i) − K(i, t)` over its statements `i < t`, and `fee_credited` shall be 0 wherever `credited` is 0. [13(e)(1)]
- [ ] **NC-GYM-CARD-RULES-DISP-075** — At every barrier (DV9), `IN_DISPUTE` of each `statement(a, c)` with `c < m` shall be set exactly when some dispute of the account was opened with an `opened_day` less than the statement's `cut_day` and is open or has a `closed_cycle` greater than `c`. [13(d)(4)]
- [ ] **NC-GYM-CARD-RULES-DISP-076** — At every barrier (DV10), each posted approval shall have `posted_cycle <= m` and each other approval `posted_cycle = 0`, and `purchases` of each `statement(a, c)` with `c < m` shall be the sum of `posted` over the account's posted approvals with `posted_cycle = c`. [house rule]
- [ ] **NC-GYM-CARD-RULES-DISP-077** — From any barrier to any later one of a stream (DV11), which needs two tables, a dispute shall move only from state 0 to any other and from 1 to 2, 3, 4 or 5, and bytes 24 to 63 of a dispute in states 2 to 9 shall not change, except that `fee_credited` may grow when `credited` is not 0 and `closed_cycle` is the `cycles_closed` of the account at the earlier barrier. [13(c)(2)-2]
- [ ] **NC-GYM-CARD-RULES-DISP-078** — At a clean barrier (DV12), no DISPUTE slot shall have `legs` bit 0 set and `state` 0; at any other barrier, and for a table given without a statement that its barrier is clean, a checker shall not report this as violated. [house rule]
- [ ] **NC-GYM-CARD-RULES-DISP-079** — At every barrier (DV13), bytes 3, 28 to 47 and 50 to 51 of every DISPUTE slot shall be zero. [house rule]
- [ ] **NC-GYM-CARD-RULES-DISP-080** — Where `R` is 1, 2 or 3, a checker shall evaluate none of DV1 to DV13 and name none of them. [house rule]

## Lines of version 3 that read differently

Where `R` is 4, these lines of `rules-specs.md` hold with the change named. At every other `R` they hold as they stand.

| Line | Change where `R` is 4 |
|---|---|
| *Who is bound* | the manifest reader also performs the refusals of `DISP-001`, `DISP-002`, `DISP-003` and `DISP-007`; `DISP-004`, `DISP-066`, `DISP-084` and `DISP-067` to `DISP-080` do not bind the oracle |
| `WIRE-007`, `WIRE-030` | replaced by `DISP-003`, `DISP-006` |
| `WIRE-008` | accepted parameters have `R = 4`, both fee amounts in `0 ..= 65,535`, `D` in `0 ..= 65,535`, and the bound of `DISP-003` |
| `WIRE-013`, `WIRE-124` | 4 is a rules version as well |
| `WIRE-016` | `DISPUTE.claim_s` and `DISPUTE.verdict_s` are stored seconds as well |
| `WIRE-017` | the slots may also differ in `claim_s` (`u32` at byte 12) or `verdict_s` (`u32` at byte 20) of the DISPUTE slot that the record addresses |
| `WIRE-143` | also where `R` is 4: the fee amounts have the same defaults |
| `WIRE-070` | the unknown kinds are those other than 1 to 7. Where `R` is 3 or lower, 6 and 7 are unknown |
| `WIRE-072`, `WIRE-078` | the APPROVAL slots end at `2A + A × C + A × N` |
| `WIRE-106` | byte 51 is `posted_cycle` |
| `WIRE-139` | bit 1 of `STATEMENT.flags` is `IN_DISPUTE` |
| `WIRE-114`, `AUTH-048` | a `DISPUTE_CLAIM` changes bytes 0, 1 and 4 to 15 of its slot, a `DISPUTE_VERDICT` bytes 0, 2 and 16 to 23; bytes 24 to 63 of a DISPUTE slot change only when an accepted TICK is applied |
| `SETTLE-009` | after the credit of an account's payments come `DISP-083`, its claims (`DISP-031`) and its verdicts (`DISP-041`); on each closed day its lapses stand between its due test and its cycle close (`DISP-046`) |
| `SETTLE-057` | a step also changes byte 51 of APPROVAL slots and bytes 24 to 27, 48, 49 and 52 to 63 of DISPUTE slots |
| `SETTLE-058` | the LEDGER slot also changes when a dispute ends with a credit or `DISP-083` raises one |
| `SETTLE-069` to `SETTLE-073`, `STMT-045`, `STMT-046` | `req(v − 1)` stands in place of `minimum_due` of the last statement, and `amt(v − 1, v)` chooses between the two fee amounts |
| `STMT-059` | `f` is that of `DISP-059` |
| `STMT-040` | it sets bit 0 of `flags`; bit 1 is set by `DISP-060` |
| `INV-002`, `INV-003`, `INV-004` | DV1 replaces `INV-002`; DV2 replaces the equation for `new_balance` in `INV-003`; DV3 replaces `INV-004` |
| `INV-030` | `f` is `K(c − 1, c)`, or 0 for `c = 0` |
| `INV-013` | byte 51 of APPROVAL slots is not reserved |
| `INV-031`, `INV-036`, `INV-037` | `req(c)` stands in place of `minimum_due` of `statement(a, c)`, the past-due marks are bit 0 of `flags`, and bits 2 to 7 are 0 |
| `INV-036`, `INV-037` | the amount is `amt(c − 1, c − 1)` or `amt(c − 1, c)`, for `INV-037` with `c = m`; where they differ, the table does not say whether the credit came before the due test, and either is right |
| `INV-021` | the checker is also given `D`, and evaluates DV1 to DV10 and DV13 from one table |
