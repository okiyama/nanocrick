Provisional: built on the draft's recommended option. Julian has not ruled.

# rules — EARS Specs for Disputes (`NC-GYM-CARD-RULES-DISP`)

Design: `disputes-design.md`. Worked examples: `disputes-examples.md`. Markers: `[x]` implemented, `[ ]` active gap, `[D]` deferred. These lines are rules version 4, `R = 4`: rules version 3 (`rules-specs.md`) and what stands here. "The card year", *accepted*, *dead-letter*, *window*, *credited* of a payment, *late fee*, the slot formulas, `A`, `C`, `N`, `I`, `START_DAY`, `START_NS`, `OPEN_NS`, `DAY_NS` and `dom` are those of `rules-specs.md`.

**Where they hold.** Every line below holds where the run parameter `R` is 4, unless it names another version. Every line of `rules-specs.md` whose condition `R = 4` meets ("2 or higher", "3 or higher", or none) holds as well, except as the section *Lines of version 3 that read differently* says.

**Basis.** Each line ends with its source in brackets: a paragraph of 12 CFR Part 1026 (`13(b)(1)` is 1026.13(b)(1)), a comment of Supplement I to it (`13(c)(2)-1`), or "house rule". Every layout, code and name is a house rule, also where the bracket names what it serves.

**Words.**

- `S` is the timestamp of an effective TICK; `p` is `WORLD.last_settle_ns` before its step, or `START_NS` when that is 0. The *first day* of the step is `p / DAY_NS`, its *last day* is `(S − 1) / DAY_NS`, both truncated. When the window lies within one day, its closing midnight included, the two are that day.
- `v` is `LEDGER.cycles_closed` of the account at the moment a rule is applied; it grows within a step that closes cycles. `statement(a, c)` is *cut* when `c < v`.
- `approval(a, n)` is *posted* when its `posted` is not 0. The *item* of a dispute is the approval whose slot id is the dispute's `approval_slot`.
- A dispute is *open* in state 1, *ended* in states 2 to 5 and *refused* in states 6 to 9. It *was opened* when it is open or ended.
- The *disputed amount* of a dispute that was opened is the lesser of its `claim_amount` and the `posted` of its item.
- `M(b, f)` is 0 when `b <= 0`, and otherwise the least of `b`, 99,999,999 and the greater of 2,500 and `b / 100 + f`, the division truncated.

## DISP: parameters and identifiers

- [ ] **NC-GYM-CARD-RULES-DISP-001** — The card year shall take the run parameter `D`, the number of DISPUTE slots per account, from the line `disputes_per_account` of the manifest, and the oracle from the field `disputes_per_account: u32` of its `Params`. [house rule]
- [ ] **NC-GYM-CARD-RULES-DISP-002** — If `D` lies outside `0 ..= 65,535`, then the card year shall refuse the run. [house rule]
- [ ] **NC-GYM-CARD-RULES-DISP-003** — If `1 + A × (2 + C + N + D)`, evaluated without overflow, exceeds `2^32 − 1`, then the card year shall refuse the run. [house rule]
- [ ] **NC-GYM-CARD-RULES-DISP-004** — When the flags or the named parameter set from which a manifest is made give no value for `D`, the card year shall state 8 in that manifest. [house rule]
- [ ] **NC-GYM-CARD-RULES-DISP-005** — The card year shall use slot `dispute(a, k) = 1 + 2A + A × C + A × N + a × D + k` as the DISPUTE slot of number `k` of account `a`, for `k` in `0 ..= D − 1`. [house rule]
- [ ] **NC-GYM-CARD-RULES-DISP-006** — The card year's table shall have exactly `slot_count = 1 + A × (2 + C + N + D)` slots. [house rule]
- [ ] **NC-GYM-CARD-RULES-DISP-007** — Where `R` is 1, 2 or 3, if a program is handed a value for `D` other than by a manifest, then the card year shall give the outcome that the rules of that version define without it. [house rule]
- [ ] **NC-GYM-CARD-RULES-DISP-008** — When a stream that has no data record with `category_code` 6 or 7 and none whose `domain_id` is a DISPUTE slot of the run with `R = 4` is run once with `R = 3` and once with `R = 4`, all other parameters equal, `RUN_TAG` included, the card year shall produce equal egress, equal dead letters, equal slots `0 ..= 2A + A × C + A × N` except `APPROVAL.posted_cycle` (`u8` at byte 51), and only zero bytes in the DISPUTE slots. [house rule]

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
- [ ] **NC-GYM-CARD-RULES-DISP-024** — When the post rule posts a clearing to an approval, the card year shall set `APPROVAL.posted_cycle` (`u8` at byte 51) to `v` as it stands before any cycle close of the step, so that it is the index of the first statement that contains the item, or `C` when no statement of the run does. [13(b)(1)]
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
- [ ] **NC-GYM-CARD-RULES-DISP-035** — When a claim with `reason` 1 is taken in, the card year shall not find it late, however long ago a statement showed the item. [12(b), 12(b)(3)-3]
- [ ] **NC-GYM-CARD-RULES-DISP-036** — When a claim names a posted item that no cut statement contains (`posted_cycle = v`), the card year shall not find it late. [house rule]
- [ ] **NC-GYM-CARD-RULES-DISP-037** — When a dispute is opened, the card year shall set `opened_day` to the first day of the step. [house rule]
- [ ] **NC-GYM-CARD-RULES-DISP-038** — When a dispute is opened with `opened_day` `r`, the card year shall set `resolve_by` to the lesser of `r + 90` and the day with day of the month `AUTH.cycle_day` in the second calendar month after that of `e`, where `e` is the smallest epoch day with `e >= r` and `dom(e) = cycle_day`. [13(c)(2), 13(c)(2)-1]
- [ ] **NC-GYM-CARD-RULES-DISP-039** — When a claim is refused, the card year shall leave `closed_cycle`, `opened_day`, `resolve_by`, `credited` and `fee_credited` at 0. [house rule]
- [ ] **NC-GYM-CARD-RULES-DISP-040** — When a dispute is opened, the card year shall change no byte outside its DISPUTE slot on its behalf, so that the disputed amount goes on using up open-to-buy and standing on statements. [13(d)(4)]

## DISP: endings

- [ ] **NC-GYM-CARD-RULES-DISP-041** — When an effective TICK is applied, the card year shall, after all claims of the account are taken in and before any closed day is processed, end in ascending `k` every open dispute of the account whose `legs` bit 1 is set and whose `resolve_by` is not less than the last day of the step, also when the verdict arrived in an earlier window than the claim. [13(c)(2)]
- [ ] **NC-GYM-CARD-RULES-DISP-042** — When a dispute ends by a `verdict` of 1 whose `verdict_amount` is at least the disputed amount, the card year shall set `state` to 2 `CREDITED` and `credited` to the disputed amount. [13(e)(1)]
- [ ] **NC-GYM-CARD-RULES-DISP-043** — When a dispute ends by a `verdict` of 1 whose `verdict_amount` is less than the disputed amount, the card year shall set `state` to 3 `CREDITED_PART` and `credited` to `verdict_amount`. [13(f)(3), 13(f)-1.i]
- [ ] **NC-GYM-CARD-RULES-DISP-044** — When a dispute ends by a `verdict` of 2, the card year shall set `state` to 4 `DENIED` and leave `credited` and `fee_credited` at 0, whatever its `verdict_amount`. [13(f)]
- [ ] **NC-GYM-CARD-RULES-DISP-045** — When a closed day `d` is processed, the card year shall end in ascending `k` every open dispute of the account with `resolve_by = d`, setting `state` to 5 `LAPSED` and `credited` to the disputed amount. [13(c)(2)-2]
- [ ] **NC-GYM-CARD-RULES-DISP-046** — When a closed day is processed for an account, the card year shall make its due test first, with the late fee that brings, then end its disputes that lapse on that day, then close its cycle. [house rule]
- [ ] **NC-GYM-CARD-RULES-DISP-047** — When a dispute ends, the card year shall set `closed_cycle` to `v`. [house rule]
- [ ] **NC-GYM-CARD-RULES-DISP-048** — When a dispute ends with a `credited` that is not 0, the card year shall subtract `credited + fee_credited` from `LEDGER.posted_balance`, also when the result is negative. [13(e)(1), 1026.11(a)(1)]
- [ ] **NC-GYM-CARD-RULES-DISP-049** — When a dispute ends, the card year shall change no byte of the LEDGER slot but those of `posted_balance` on its behalf: the credit is no payment, and `cycle_payments`, `cycle_purchases`, `past_due` and `cycle_late_fee` stay as they are. [house rule]
- [ ] **NC-GYM-CARD-RULES-DISP-050** — When a dispute has ended or was refused, the card year shall change none of its bytes 24 to 63 afterwards, whatever legs arrive. [13(c)(2)-2, 13(h)]

## DISP: the required minimum

These lines define `req(c)`, for a cut `statement(a, c)`: what the cardholder has to have paid by its `due_day`.

- [ ] **NC-GYM-CARD-RULES-DISP-051** — The card year shall let a dispute *count* for `statement(a, c)` exactly when it was opened, the `posted_cycle` of its item is at most `c`, its `opened_day` is at most the statement's `due_day`, and it is open or has a `closed_cycle` greater than `c`. [13(d)(1)]
- [ ] **NC-GYM-CARD-RULES-DISP-052** — The card year shall let a dispute *touch* `statement(a, i)` exactly when it was opened, the `posted_cycle` of its item is at most `i`, and its `opened_day` is greater than the statement's `due_day`. [13(d)(1), 13(e)(1)]
- [ ] **NC-GYM-CARD-RULES-DISP-053** — The card year shall take `X(c)` as the sum of the disputed amounts of the disputes that count for `statement(a, c)`, each in full, also when it has ended since. [13(d)(1)]
- [ ] **NC-GYM-CARD-RULES-DISP-054** — The card year shall take `W(c)` as the sum of `STATEMENT.late_fee` of `statement(a, j)` over those `j` in `1 ..= c` for which some dispute that counts for `statement(a, c)` touches `statement(a, j − 1)`, each fee once. [13(d)(1)]
- [ ] **NC-GYM-CARD-RULES-DISP-055** — The card year shall take `f(c)` as 0 when the `late_fee` of `statement(a, c)` is one of the fees summed in `W(c)`, and otherwise as that `late_fee`. [13(d)(1)]
- [ ] **NC-GYM-CARD-RULES-DISP-056** — The card year shall take `req(c)` as `M(new_balance − X(c) − W(c), f(c))` with the `new_balance` of `statement(a, c)`, which is the statement's `minimum_due` when no dispute counts for it. [13(d)(1); the formula is a house rule]
- [ ] **NC-GYM-CARD-RULES-DISP-057** — When the due test of `statement(a, c)` is made, the card year shall let it fail, setting `LEDGER.past_due` to 1, exactly when `LEDGER.cycle_payments` is less than `req(c)`. [13(d)(1), 13(d)(2)]
- [ ] **NC-GYM-CARD-RULES-DISP-058** — When the due test of `statement(a, c)` fails, the card year shall charge as late fee the lesser of `req(c)` and the amount, `LATE_FEE_REPEAT` or `LATE_FEE_FIRST`, that version 3 selects. [1026.52(b)(2)(i)(A), 52(b)(2)(i)-1, 13(d)(1)]
- [ ] **NC-GYM-CARD-RULES-DISP-059** — When a cycle closes, the card year shall compute `STATEMENT.minimum_due` from the whole `new_balance` and `late_fee` as in version 3, disputed amounts included. [13(d)(4)]
- [ ] **NC-GYM-CARD-RULES-DISP-060** — When a cycle closes for an account, the card year shall set `IN_DISPUTE` on the statement exactly when a dispute of the account is open at that moment. [13(d)(4)]

## DISP: late fees that a disputed item caused

- [ ] **NC-GYM-CARD-RULES-DISP-061** — The card year shall take, for each cut `statement(a, i)`, `F(i)` and `P(i)`, the fee charged for it and the payments counted against it, as the `late_fee` and `payments` of `statement(a, i + 1)` when that is cut, and otherwise as `LEDGER.cycle_late_fee` and `LEDGER.cycle_payments`. [house rule]
- [ ] **NC-GYM-CARD-RULES-DISP-062** — The card year shall take `Y(i)` as the sum of `credited` over the disputes of the account that touch `statement(a, i)`. [13(e)(1)]
- [ ] **NC-GYM-CARD-RULES-DISP-063** — The card year shall take `G(i)`, the part of `F(i)` that would not have been charged without the credited amounts, as 0 when `Y(i)` is 0, else as `F(i)` when `P(i) >= q`, else as `F(i)` less the lesser of `F(i)` and `q`, where `q = M(new_balance − X(i) − W(i) − Y(i), f(i))` with the `new_balance` of `statement(a, i)`. [13(e)(1), 13(c)(2)-2]
- [ ] **NC-GYM-CARD-RULES-DISP-064** — When a dispute ends with a `credited` that is not 0, the card year shall set its `fee_credited` to the sum of `G(i)` over all cut statements of the account, evaluated with this dispute's `state`, `credited` and `closed_cycle` already set, less the sum of `fee_credited` over the account's other disputes. [13(e)(1), 13(f)(3), 13(c)(2)-2]
- [ ] **NC-GYM-CARD-RULES-DISP-065** — When a late fee has been credited, in whole or in part, the card year shall leave every `STATEMENT.late_fee` and `LEDGER.cycle_late_fee` as charged, so that the fee still counts where version 3 chooses between `LATE_FEE_FIRST` and `LATE_FEE_REPEAT` and in the year-to-date total. [house rule; 7(b)(6)-5 for the total]
- [ ] **NC-GYM-CARD-RULES-DISP-066** — When a program of the card year shows a cut `statement(a, c)` as text, it shall show, for each dispute of the account in states 2, 3 and 5 with `closed_cycle = c`, its `credited` and its `fee_credited` as credits. [7(b)(3)]

## DISP: invariants

"At every barrier" is at every accepted CHECKPOINT of any stream. `m` is the lesser of `LEDGER.cycles_closed` and `C`. Each line is one predicate over one table and the run parameters, unless it says otherwise.

- [ ] **NC-GYM-CARD-RULES-DISP-067** — At every barrier (DV1), `posted_balance` of each account shall be what `INV-002` gives, less the sum of `credited + fee_credited` over its disputes. [house rule]
- [ ] **NC-GYM-CARD-RULES-DISP-068** — At every barrier (DV2), `new_balance` of each `statement(a, c)` with `c < m` shall be `previous_balance + purchases − payments + late_fee`, less the sum of `credited + fee_credited` over the account's ended disputes with `closed_cycle = c`. [house rule]
- [ ] **NC-GYM-CARD-RULES-DISP-069** — At every barrier (DV3), `posted_balance` of each account shall be what `INV-004` gives, less the sum of `credited + fee_credited` over its ended disputes with `closed_cycle = m`. [house rule]
- [ ] **NC-GYM-CARD-RULES-DISP-070** — At every barrier (DV4), each open dispute shall have `resolve_by >= START_DAY + days_closed`. [13(c)(2)]
- [ ] **NC-GYM-CARD-RULES-DISP-071** — At every barrier (DV5), each dispute that was opened shall have the `resolve_by` that `DISP-038` gives for its `opened_day`, an `opened_day` in `START_DAY ..= START_DAY + days_closed`, an item of its account that is posted, and, with `reason` 3 and an item whose `posted_cycle` `g` is below `m`, an `opened_day` of at most `cut_day` of `statement(a, g)` + 60. [13(b)(1), 13(c)(2)]
- [ ] **NC-GYM-CARD-RULES-DISP-072** — At every barrier (DV6), no two disputes that were opened shall have the same `approval_slot`. [house rule]
- [ ] **NC-GYM-CARD-RULES-DISP-073** — At every barrier (DV7), `credited` shall be the disputed amount in states 2 and 5, `verdict_amount` and less than the disputed amount in state 3, and 0 in every other state; `legs` shall have bit 0 set in every state but 0; and `legs` bit 1 shall be set, with `verdict` 1 in states 2 and 3 and `verdict` 2 in state 4. [house rule]
- [ ] **NC-GYM-CARD-RULES-DISP-074** — At every barrier (DV8), the sum of `fee_credited` over an account's disputes shall be at most the sum of `G(i)` over its statements `i < m`, and `fee_credited` shall be 0 wherever `credited` is 0. [13(e)(1)]
- [ ] **NC-GYM-CARD-RULES-DISP-075** — At every barrier (DV9), `IN_DISPUTE` of each `statement(a, c)` with `c < m` shall be set exactly when some dispute of the account was opened with an `opened_day` less than the statement's `cut_day` and is open or has a `closed_cycle` greater than `c`. [13(d)(4)]
- [ ] **NC-GYM-CARD-RULES-DISP-076** — At every barrier (DV10), each posted approval shall have `posted_cycle <= m` and each other approval `posted_cycle = 0`, and `purchases` of each `statement(a, c)` with `c < m` shall be the sum of `posted` over the account's posted approvals with `posted_cycle = c`. [house rule]
- [ ] **NC-GYM-CARD-RULES-DISP-077** — From any barrier to any later one of a stream (DV11), which needs two tables, a dispute shall move only from state 0 to any other and from 1 to 2, 3, 4 or 5, and bytes 24 to 63 of a dispute in states 2 to 9 shall not change. [13(c)(2)-2]
- [ ] **NC-GYM-CARD-RULES-DISP-078** — At a clean barrier (DV12), no DISPUTE slot shall have `legs` bit 0 set and `state` 0; at any other barrier, and for a table given without a statement that its barrier is clean, a checker shall not report this as violated. [house rule]
- [ ] **NC-GYM-CARD-RULES-DISP-079** — At every barrier (DV13), bytes 3, 28 to 47 and 50 to 51 of every DISPUTE slot shall be zero. [house rule]
- [ ] **NC-GYM-CARD-RULES-DISP-080** — Where `R` is 1, 2 or 3, a checker shall evaluate none of DV1 to DV13 and name none of them. [house rule]

## Lines of version 3 that read differently

Where `R` is 4, these lines of `rules-specs.md` hold with the change named. At every other `R` they hold as they stand.

| Line | Change where `R` is 4 |
|---|---|
| `WIRE-007`, `WIRE-030` | replaced by `DISP-003`, `DISP-006` |
| `WIRE-008` | accepted parameters have `R = 4`, both fee amounts in `0 ..= 65,535`, `D` in `0 ..= 65,535`, and the bound of `DISP-003` |
| `WIRE-013`, `WIRE-124` | 4 is a rules version as well |
| `WIRE-143` | also where `R` is 4: the fee amounts have the same defaults |
| `WIRE-070` | the unknown kinds are those other than 1 to 7. Where `R` is 3 or lower, 6 and 7 are unknown |
| `WIRE-072`, `WIRE-078` | the APPROVAL slots end at `2A + A × C + A × N` |
| `WIRE-106` | byte 51 is `posted_cycle` |
| `WIRE-139` | bit 1 of `STATEMENT.flags` is `IN_DISPUTE` |
| `WIRE-114`, `AUTH-048` | a `DISPUTE_CLAIM` changes bytes 0, 1 and 4 to 15 of its slot, a `DISPUTE_VERDICT` bytes 0, 2 and 16 to 23; bytes 24 to 63 of a DISPUTE slot change only when an accepted TICK is applied |
| `SETTLE-057` | a step also changes byte 51 of APPROVAL slots and bytes 24 to 27, 48, 49 and 52 to 63 of DISPUTE slots |
| `SETTLE-058` | the LEDGER slot also changes when a dispute ends with a credit |
| `SETTLE-069` to `SETTLE-073`, `STMT-045`, `STMT-046` | `req(v − 1)` stands in place of `minimum_due` of the last statement |
| `STMT-040` | it sets bit 0 of `flags`; bit 1 is set by `DISP-060` |
| `INV-002`, `INV-003`, `INV-004` | DV1 replaces `INV-002`; DV2 replaces the equation for `new_balance` in `INV-003`; DV3 replaces `INV-004` |
| `INV-013` | byte 51 of APPROVAL slots is not reserved |
| `INV-031`, `INV-036`, `INV-037` | `req(c)` stands in place of `minimum_due` of `statement(a, c)`, the past-due marks are bit 0 of `flags`, and bits 2 to 7 are 0 |
| `INV-021` | the checker is also given `D`, and evaluates DV1 to DV10 and DV13 from one table |
