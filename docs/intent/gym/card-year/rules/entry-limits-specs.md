# rules — EARS Specs for Limits by Entry Method and Giving Back (`NC-GYM-CARD-RULES-ENTRY`)

Design: `entry-limits-design.md`. Worked examples: `entry-limits-examples.md`. Markers and the paragraphs *Who is bound*, *Words*, *Notation* and *Tables outside the rules* are those of `rules-specs.md`, and `WIRE-…`, `AUTH-…`, `SETTLE-…`, `STMT-…`, `INV-…`, `LIFE-…`, `LIMIT-…`, `SWITCH-…`, `STANDIN-…`, `INTEREST-…`, `REFUND-…`, `FRONT-…`, `TOKEN-…` and `ENTRY-…` abbreviate ids of `NC-GYM-CARD-RULES`. These are the lines of rules version 20.

**Who is bound.** The pipeline and the oracle satisfy these lines, except `ENTRY-054` to `ENTRY-057` and `ENTRY-064`, which bind the invariant checker.

**A type.** A line of `tokens-specs.md` that holds here and calls `AUTH.card_left` a `u32` means the signed number of `ENTRY-026`. Wherever such a line reads or writes the field, its value is not negative.

**A request out of reach.** Where `R` is 20 or higher, `ENTRY-058` says all that an accepted `AUTH_DECIDE` record does that is out of reach. A line here or in another specs file that says what an accepted `AUTH_DECIDE` record does, or that counts such records, says it of the others.

**The version below.** Version 20 stands on version 18. Where a line of `tokens-specs.md` or an older file ends below 18, its counterpart in `stand-in-complete-specs.md` holds here, unless it ends at 19 itself; the table at the end names what holds for those.

**What no record says.** Whether the entry mode that a terminal names is the true one, and whether whoever sent a claimed request may use the account.

**Words.** Of an accepted `AUTH_DECIDE` record, `a`, `n`, `x`, `i`, *routed*, *in time* and *late* are those of `stand-in-specs.md`, *proven*, *claimed* and *refused* those of `front-of-path-specs.md`, where a refused leg is never accepted, *late yes* and the *day* of an open block those of `stand-in-complete-specs.md`, and *number*, *token*, *virtual card*, *issue* and *good* those of `tokens-specs.md`. The *credit decision* is the issuer's: where `R` is 20 or higher a routed request has none when it is late, when it carries a number that is not good, and when `ENTRY-016` or `ENTRY-017` applies to it.

| Word | Meaning |
|---|---|
| *out of reach* | of an accepted `AUTH_DECIDE` record: it is not proven, and `n >= network_next + 16` with `AUTH.network_next` (`u16` at byte 36) before the record, on integers that hold the sum |
| *fresh* | of an accepted `AUTH_DECIDE` record that is not out of reach: `i >= 16`, or `0 <= i <= 15` and log entry `i` is 0 before the record |
| *limited* | of an accepted `AUTH_DECIDE` record: it is fresh, routed, in time and claimed, and carries no number, a token that is good, or a virtual card, good or not |
| *ceiling* | of a limited request: `ENTRY_MAX_SWIPED`, `ENTRY_MAX_KEYED`, `ENTRY_MAX_ON_FILE` or `ENTRY_MAX_ONLINE`, for `entry_mode` (`u8` at record byte 84) 3, 4, 5 and 6 |
| *cost* | of a limited request: `ENTRY-006` |
| *entry test* | `ENTRY-007` to `ENTRY-010`. A limited request *passes* it or *fails* it |
| *marked* | of an approval: bit 7 of `APPROVAL.presentation` (`u8` at byte 1) is set |
| *use* | of an approval: `APPROVAL.hold` (`u32` at byte 52) + `APPROVAL.posted` (`u32` at byte 56) |

## ENTRY: parameters and versions

- [ ] **NC-GYM-CARD-RULES-ENTRY-001** — When the run parameter `R` is 20, every run parameter that exists at `R = 18` is in the range that `STANDIN-096` gives, each of `ENTRY_MAX_SWIPED`, `ENTRY_MAX_KEYED`, `ENTRY_MAX_ON_FILE` and `ENTRY_MAX_ONLINE` is in `0 ..= 99,999,999` and `ENTRY_POINTS` is in `0 ..= 255`, the card year shall accept the run parameters.
- [ ] **NC-GYM-CARD-RULES-ENTRY-002** — If the run parameter `R` is 20 and one of `ENTRY_MAX_SWIPED`, `ENTRY_MAX_KEYED`, `ENTRY_MAX_ON_FILE` and `ENTRY_MAX_ONLINE` is above 99,999,999 or `ENTRY_POINTS` is above 255, then the card year shall refuse the run parameters under the name of that parameter before it reads a record.
- [ ] **NC-GYM-CARD-RULES-ENTRY-003** — Where the run parameter `R` is 20 and no higher, the card year shall have the slot kinds, the slot addresses, the `slot_count` and the record kinds that it has at `R = 18` for equal other run parameters, and dead-letter exactly the records that it dead-letters there, with the same `dlq_reason` and `dlq_op_index`.
- [ ] **NC-GYM-CARD-RULES-ENTRY-004** — When a stream has no `CREDENTIAL`, `AUTH_DECIDE` or `AUTH_RECORD` record whose `secondary_value` (`u64` at record byte 32) is a number of class 3, and is run with `R = 18` and with `R = 20` and equal other run parameters, `RUN_TAG` included, and the four ceilings and `ENTRY_POINTS` are 0 and no record is out of reach, the card year shall produce the same egress bytes, the same dead letters and, at every barrier, the same bytes in every slot.
- [ ] **NC-GYM-CARD-RULES-ENTRY-005** — When a stream has no record of the kinds that `ENTRY-004` excludes and no accepted `AUTH_DECIDE` record that is claimed and in time or, with `R = 20`, out of reach, and is run with `R = 18` and with `R = 20` and equal other run parameters, `RUN_TAG` included, the card year shall produce the same egress bytes, the same dead letters and, at every barrier, the same bytes in every slot, whatever the four ceilings and `ENTRY_POINTS` are.

## ENTRY: the entry test

- [ ] **NC-GYM-CARD-RULES-ENTRY-006** — Where the run parameter `R` is 20 or higher, the card year shall take as the cost of a limited request `1 + x div 10,000`, on integers that hold every such value up to 10,000 exactly.
- [ ] **NC-GYM-CARD-RULES-ENTRY-007** — Where the run parameter `R` is 20 or higher, when a limited request has a ceiling other than 0 and `x` is greater than it, the request shall fail the entry test, whatever `ENTRY_POINTS` is.
- [ ] **NC-GYM-CARD-RULES-ENTRY-008** — Where the run parameter `R` is 20 or higher, when `ENTRY_POINTS` is not 0 and a limited request has `n < network_next` (`AUTH.network_next` (`u16` at byte 36) before the record), the request shall fail the entry test, however few points are used.
- [ ] **NC-GYM-CARD-RULES-ENTRY-009** — Where the run parameter `R` is 20 or higher, when `ENTRY_POINTS` is not 0 and for a limited request `entry_points` + its cost (`AUTH.entry_points` (`u8` at byte 39) before the record) is greater than `ENTRY_POINTS`, the request shall fail the entry test.
- [ ] **NC-GYM-CARD-RULES-ENTRY-010** — Where the run parameter `R` is 20 or higher, when none of `ENTRY-007`, `ENTRY-008` and `ENTRY-009` applies to a limited request, it shall pass the entry test, an `x` equal to its ceiling and a sum equal to `ENTRY_POINTS` included.
- [ ] **NC-GYM-CARD-RULES-ENTRY-011** — Where the run parameter `R` is 20 or higher, when a limited request passes the entry test and `ENTRY_POINTS` is not 0, the card year shall add its cost to `AUTH.entry_points` (`u8` at byte 39) with that record, also when `i >= 16`.
- [ ] **NC-GYM-CARD-RULES-ENTRY-012** — Where the run parameter `R` is 20 or higher, when a limited request that passed the entry test is then given response code 2, 3, 5, 9 or 10, or no code because `i >= 16`, the card year shall leave the addition of `ENTRY-011` standing.
- [ ] **NC-GYM-CARD-RULES-ENTRY-013** — Where the run parameter `R` is 20 or higher, when a limited request fails the entry test, or `ENTRY_POINTS` is 0, or an accepted `AUTH_DECIDE` record is not limited, because it is proven, late, not routed or not fresh or carries a token that is not good, the card year shall leave `AUTH.entry_points` (`u8` at byte 39) unchanged with that record.
- [ ] **NC-GYM-CARD-RULES-ENTRY-014** — Where the run parameter `R` is 20 or higher, the card year shall take the result of the entry test from the record, the run parameters and bytes 36 to 37, 39 and 48 to 55 of the AUTH slot alone, so that no other byte of the slot ever changes it, among them those of `status`, `open_to_buy`, `standin_count`, `cycle_requests`, `card_left` and `card_word`.
- [ ] **NC-GYM-CARD-RULES-ENTRY-015** — Where the run parameter `R` is 20 or higher, when an accepted `AUTH_DECIDE` record is routed and late, the card year shall give it the response code that `TOKEN-033`, `TOKEN-040`, `TOKEN-041` and `STANDIN-118` to `STANDIN-121` name, whatever the four ceilings, `ENTRY_POINTS` and `AUTH.entry_points` (`u8` at byte 39) are.

## ENTRY: the answer

- [ ] **NC-GYM-CARD-RULES-ENTRY-016** — Where the run parameter `R` is 20 or higher, when a limited request fails the entry test, carries no virtual card or a good one, `AUTH.status` (`u8` at byte 0) is 1 and the limit test takes the request as within the limit, the card year shall take no credit decision on it and use 11 (`DECLINED_ENTRY`) as its response code, also when a control of the virtual card would refuse it and when `x` exceeds `open_to_buy − holds_window`.
- [ ] **NC-GYM-CARD-RULES-ENTRY-017** — Where the run parameter `R` is 20 or higher, when an accepted `AUTH_DECIDE` record is routed and in time and carries a good virtual card, `AUTH.status` (`u8` at byte 0) is 1, the limit test takes it as within the limit, it does not fail the entry test, and either `x` is not 0 and greater than `AUTH.card_left` (`i32` at byte 56) or `AUTH.card_word` (`u32` at byte 60) has kind 6 or 7 and a merchant other than the record's `merchant` (`u32` at record byte 72) in any of 32 bits, the card year shall use 10 (`DECLINED_CONTROL`) as its response code, also when `x` exceeds `open_to_buy − holds_window`.
- [ ] **NC-GYM-CARD-RULES-ENTRY-018** — Where the run parameter `R` is 20 or higher, when an accepted `AUTH_DECIDE` record is routed and in time, an `answer_ms` (`u32` at record byte 80) equal to `STANDIN_TIMER_MS` included, and none of `TOKEN-033`, `TOKEN-034`, `ENTRY-016` and `ENTRY-017` applies to it, the card year shall take the credit decision as at `R = 5` and use its response code (1, 2, 3 or 5), an `x` equal to `card_left` included.
- [ ] **NC-GYM-CARD-RULES-ENTRY-019** — Where the run parameter `R` is 20 or higher, when response code 11 is given to an accepted `AUTH_DECIDE` record, the card year shall leave an addition to `AUTH.cycle_requests` (`u16` at byte 42) that the limit test made on it standing.
- [ ] **NC-GYM-CARD-RULES-ENTRY-020** — Where the run parameter `R` is 20 or higher, when an accepted `AUTH_DECIDE` record (`category_code = 2`) for request number `n` has `0 <= i <= 15` and log entry `i` (bits `4i` to `4i + 3` of `AUTH.decision_log` (`u64` at byte 16)) is 0, the card year shall write the response code that one of `TOKEN-032` to `TOKEN-035`, `TOKEN-040`, `TOKEN-041` and `ENTRY-016` to `ENTRY-018` gives (1 to 7 or 9 to 11) into log entry `i`.
- [ ] **NC-GYM-CARD-RULES-ENTRY-021** — Where the run parameter `R` is 20 or higher, when response code 11 is written into the decision log, the card year shall write nothing to egress for the record and leave `AUTH.holds_window` (`u32` at byte 28) bytes 32 to 35 and 48 to 63 and bits 0 to 4 of byte 38 of the AUTH slot unchanged.
- [ ] **NC-GYM-CARD-RULES-ENTRY-022** — Where the run parameter `R` is 20 or higher, when response code 11 is written into the decision log, the card year shall set `AUTH.window_next` (`u16` at byte 4) and `AUTH.network_next` (`u16` at byte 36) each to the greater of its value and `n + 1`.
- [ ] **NC-GYM-CARD-RULES-ENTRY-023** — Where the run parameter `R` is 20 or higher, when an accepted `AUTH_DECIDE` record (`category_code = 2`) for request number `n` finds `i >= 16`, the card year shall change no byte of the slot other than `AUTH.window_next` (`u16` at byte 4), bytes 42 to 45, `AUTH.network_next` (`u16` at byte 36), `AUTH.entry_points` (`u8` at byte 39) by `ENTRY-011`, byte 38 and, when the network approves the request, `AUTH.standin_sum` (`u32` at byte 32), and write nothing to egress for it, also when the network approves it.

## ENTRY: the cycle

- [ ] **NC-GYM-CARD-RULES-ENTRY-024** — Where the run parameter `R` is 20 or higher, when a cycle closes for account `a` (`STMT-005`), the card year shall set `AUTH.entry_points` (`u8` at byte 39) of `auth(a)` to 0.
- [ ] **NC-GYM-CARD-RULES-ENTRY-025** — Where the run parameter `R` is 20 or higher, when an accepted TICK closes no cycle of account `a`, because it is ignored, closes no day or closes only days on which no cycle of `a` closes, the card year shall leave `AUTH.entry_points` (`u8` at byte 39) of `auth(a)` unchanged.

## ENTRY: the mark of a virtual card

- [ ] **NC-GYM-CARD-RULES-ENTRY-026** — Where the run parameter `R` is 20 or higher, the card year shall lay out an AUTH slot as `STANDIN-113` states at `R = 18`, except that byte 39 is `AUTH.entry_points` (`u8` at byte 39) and bytes 56 to 59 are `AUTH.card_left` (`i32` at byte 56), a signed number.
- [ ] **NC-GYM-CARD-RULES-ENTRY-027** — Where the run parameter `R` is 20 or higher, when an accepted `AUTH_RECORD` record is addressed to an APPROVAL slot whose `APPROVAL.legs` (`u8` at byte 0) has bit 0 clear, the card year shall set `APPROVAL.presentation` (`u8` at byte 1) to `entry_mode + 8 × code + 32 × result`, with the record's own `entry_mode` (`u8` at record byte 84), authentication code (bits 1 to 2 of `evidence`, `u8` at record byte 85) and result (1 proven, 2 claimed), plus 128 when the record carries a number of class 3 and `APPROVAL.posted` (`u32` at byte 56) is 0 before the record.
- [ ] **NC-GYM-CARD-RULES-ENTRY-028** — Where the run parameter `R` is 20 or higher, when an accepted `AUTH_RECORD` record is applied, the card year shall leave the same bytes whatever number its `secondary_value` (`u64` at record byte 32) is, given the same result by `FRONT-019` and `FRONT-020`, except bit 7 of `APPROVAL.presentation` (`u8` at byte 1) as `ENTRY-027` states.

## ENTRY: giving back

- [ ] **NC-GYM-CARD-RULES-ENTRY-029** — Where the run parameter `R` is 20 or higher, when a settlement step applies the confirm rule with the outcome `OPEN`, the post rule, the release rule or the expiry rule to a marked approval of account `a`, or lets it join a bearer or bear a join (`LIFE-166`), and `AUTH.card_word` (`u32` at byte 60) of `auth(a)` has a kind other than 0, the card year shall add to `AUTH.card_left` (`i32` at byte 56) of `auth(a)`, as one sum, the use of the approval before the step, plus its `APPROVAL.request_amount` (`u32` at byte 4) as the confirm rule found it when that rule sets `APPROVAL.state` (`u8` at byte 48) to 1 (`OPEN`) in this step, less its use after the step.
- [ ] **NC-GYM-CARD-RULES-ENTRY-030** — Where the run parameter `R` is 20 or higher, when a settlement step sets a marked approval from `APPROVAL.state` (`u8` at byte 48) 0 (`PENDING`) to 1 (`OPEN`) and in the same step none of the post rule, the release rule and the expiry rule applies to it and it neither joins a bearer nor bears a join, the card year shall leave `AUTH.card_left` (`i32` at byte 56) unchanged on its behalf.
- [ ] **NC-GYM-CARD-RULES-ENTRY-031** — Where the run parameter `R` is 20 or higher, when the window close of a settlement step writes `APPROVAL.response` (`u8` at byte 49) 1 to a marked approval whose `APPROVAL.state` (`u8` at byte 48) is not 0 (`PENDING`) and `AUTH.card_word` (`u32` at byte 60) of its account has a kind other than 0, the card year shall add its `APPROVAL.request_amount` (`u32` at byte 4) to `AUTH.card_left` (`i32` at byte 56).
- [ ] **NC-GYM-CARD-RULES-ENTRY-032** — Where the run parameter `R` is 20 or higher, when a settlement step changes `AUTH.card_left` (`i32` at byte 56) of an account, the card year shall make the additions of `ENTRY-031` first, in ascending request number, and then those of `ENTRY-029`, in ascending request number, one sum for each approval, and after each addition replace a value below −2,147,483,648 by −2,147,483,648 and one above 99,999,999 by 99,999,999.
- [ ] **NC-GYM-CARD-RULES-ENTRY-033** — Where the run parameter `R` is 20 or higher, when an approval is not marked, or `AUTH.card_word` (`u32` at byte 60) of its account has kind 0, the card year shall leave `AUTH.card_left` (`i32` at byte 56) unchanged on its behalf in every settlement step.
- [ ] **NC-GYM-CARD-RULES-ENTRY-034** — Where the run parameter `R` is 20 or higher, when a settlement step changes `AUTH.card_left` (`i32` at byte 56), the card year shall make no change to `AUTH.card_word` (`u32` at byte 60) for that reason, and make the change also when the state in it is 2.
- [ ] **NC-GYM-CARD-RULES-ENTRY-035** — Where the run parameter `R` is 20 or higher, the card year shall change `AUTH.card_left` (`i32` at byte 56) with no record other than the issue of `TOKEN-025` and the approval of `TOKEN-050`, and with no TICK other than as `ENTRY-029`, `ENTRY-031` and `ENTRY-032` state.
- [ ] **NC-GYM-CARD-RULES-ENTRY-036** — Where the run parameter `R` is 20 or higher, when an effective TICK stamped `S` is applied, the card year shall set the state to 2 in each of `AUTH.token_1` (`u32` at byte 48), `AUTH.token_2` (`u32` at byte 52) and `AUTH.card_word` (`u32` at byte 60) of every account whose state is 1 and whose last good month is less than the month of the TICK, leave the kind, the month and the merchant of the word unchanged, and make no change to `AUTH.card_left` (`i32` at byte 56) for that reason.

## ENTRY: codes and bytes

- [ ] **NC-GYM-CARD-RULES-ENTRY-037** — Where the run parameter `R` is 20 or higher, the card year shall encode a response code as `STANDIN-117` states at `R = 18` for 0 to 7, 9, 10, 12 and 15, or as 11 `DECLINED_ENTRY` in `APPROVAL.response` (`u8` at byte 49) and in decision log entries, and never hold another value in either place, 15 in `APPROVAL.response` only.
- [ ] **NC-GYM-CARD-RULES-ENTRY-038** — Where the run parameter `R` is 20 or higher, when a settlement step reaches an approval that, after the step's window close, has `APPROVAL.state` (`u8` at byte 48) 0 (`PENDING`), bit 0 of `APPROVAL.legs` (`u8` at byte 0) set and an `APPROVAL.response` (`u8` at byte 49) of 2 to 5, 7 to 11 or 13 to 15 (8, 13 and 14, which no stream produces, like the others), the card year shall set `state` to 3 (`DECLINED`), before the post rule is applied to the same approval and whether or not bit 2 of `legs` is set.
- [ ] **NC-GYM-CARD-RULES-ENTRY-039** — Where the run parameter `R` is 20 or higher, when a data record is accepted, the card year shall change no bytes of the addressed slot other than those that `STANDIN-138` names for its kind at `R = 18` and, for an `AUTH_DECIDE`, byte 39, and, where `R` is 14 or higher, those that `PAYOUT-034` names for a `PAYOUT_REQUEST` and a `REFUND_TAKE_BACK`, and, where it is 15 or higher, for a `PAYMENT` and a `PAYMENT_RETURN` those that `PAY-031` names and no others, and, where `OFFERS` is 1, for a `RATE_OFFER` those that `OFFER-026` names; and these only as an AUTH, a LIMIT, a STANDIN, a LIFE, an INTEREST, a REFUND, a FRONT, a DISP, a TOKEN, an OPEN or an ENTRY line states.
- [ ] **NC-GYM-CARD-RULES-ENTRY-040** — Where the run parameter `R` is 20 or higher, when a data record is accepted, the card year shall change no byte in bytes 32 to 63 of the AUTH or APPROVAL slot the record addresses other than bytes 32 to 45 and 48 to 63 of an AUTH slot, its bytes 46 to 47 by an `ACCOUNT_OPEN`, and 44 to 45 of an APPROVAL slot (`LIFE-159`).
- [ ] **NC-GYM-CARD-RULES-ENTRY-041** — Where the run parameter `R` is 20 or higher, when an effective TICK is applied, the card year shall change no bytes of any slot other than those that `STANDIN-157` names for `R = 18` and bytes 39 and 56 to 59 of AUTH slots, and, where `R` is 14 or higher, those that `PAYOUT-062` names, and, where it is 15 or higher, those that `PAY-047` names; and these only as a SETTLE, STMT, LIFE, LIMIT, STANDIN, INTEREST, REFUND, DISP, TOKEN, OPEN or ENTRY line states.

## ENTRY: invariants

- [ ] **NC-GYM-CARD-RULES-ENTRY-042** — Where the run parameter `R` is 20 or higher, when a CHECKPOINT is accepted in any stream (a barrier), `AUTH.entry_points` (`u8` at byte 39) shall be at most `ENTRY_POINTS`, `AUTH.card_left` (`i32` at byte 56) be 0 where `card_word` has kind 0 and at most 99,999,999, and bit 7 of `APPROVAL.presentation` (`u8` at byte 1) be clear in every approval whose `APPROVAL.legs` (`u8` at byte 0) has bit 0 clear (VE1).
- [ ] **NC-GYM-CARD-RULES-ENTRY-043** — Where the run parameter `R` is 20 or higher, when a CHECKPOINT is accepted in any stream (a barrier), an approval shall be marked if and only if the first accepted `AUTH_RECORD` record before the barrier that is addressed to it carries a number of class 3 and no settlement step has run after an accepted `CLEARING` record for it and before that record (VE2).
- [ ] **NC-GYM-CARD-RULES-ENTRY-044** — Where the run parameter `R` is 20 or higher, when a CHECKPOINT is accepted in any stream (a barrier), each egress record before it that is claimed and in time shall have an amount of at most its ceiling where that is not 0 and, where `ENTRY_POINTS` is not 0, the costs of those of account `a` that come from records after the last close of a cycle of `a` sum to at most `AUTH.entry_points` (`u8` at byte 39) of `auth(a)` (VE3).
- [ ] **NC-GYM-CARD-RULES-ENTRY-045** — Where the run parameter `R` is 20 or higher, when a CHECKPOINT is accepted in any stream (a barrier), for each request with one accepted `AUTH_DECIDE` record before the barrier whose code, as VF2 takes it, is 11, that record shall be routed, in time and claimed (VE4).
- [ ] **NC-GYM-CARD-RULES-ENTRY-046** — Where the run parameter `R` is 20 or higher and the stream is well formed, when a CHECKPOINT is accepted at a clean barrier, for each account whose virtual card was issued and for which `ENTRY-032` has replaced no value, the limit of the issue less `AUTH.card_left` (`i32` at byte 56) shall equal the sum of the use of its marked approvals (VE5).
- [ ] **NC-GYM-CARD-RULES-ENTRY-047** — Where the run parameter `R` is 20 or higher, when two CHECKPOINTs are accepted, each approval whose `APPROVAL.legs` (`u8` at byte 0) has bit 0 set at the first shall be marked at the second if and only if it is at the first, and `AUTH.entry_points` (`u8` at byte 39) be no smaller at the second than at the first where `LEDGER.cycles_closed` (`u16` at byte 24) of the account is the same at both (VE6).
- [ ] **NC-GYM-CARD-RULES-ENTRY-048** — Where the run parameter `R` is 20 or higher, when a CHECKPOINT is accepted in any stream (a barrier), each of `AUTH.token_1`, `AUTH.token_2` and `AUTH.card_word` (`u32` at bytes 48, 52 and 60) shall be 0 or have a state (bits 3 to 4) of 1 or 2, a kind (bits 0 to 2) of 0 or, in the first two, of 1 to 3 and, in the third, of 4 to 7, with kind 0 the state 2 and zero in all other bits, and zero in bits 12 to 31 unless its kind is 2, 6 or 7 (VT1).
- [ ] **NC-GYM-CARD-RULES-ENTRY-049** — Where the run parameter `R` is 20 or higher, when a CHECKPOINT is accepted in any stream (a barrier), at most one egress record before the barrier shall carry the number of a virtual card of kind 5 or 7 and, when there is one, the state in `AUTH.card_word` (`u32` at byte 60) be 2 (VT3).
- [ ] **NC-GYM-CARD-RULES-ENTRY-050** — Where the run parameter `R` is 20 or higher, when two CHECKPOINTs are accepted, each word shall have at the second a state not less than at the first and, when its state at the first is not 0, the same kind, month and merchant (VT6).
- [ ] **NC-GYM-CARD-RULES-ENTRY-051** — Where the run parameter `R` is 20 or higher, when a CHECKPOINT is accepted in any stream (a barrier), the bytes that `TOKEN-073` names for `R = 18` shall be zero but for byte 39 of every AUTH slot and the bytes that `PAYOUT-076` leaves out, so that an AUTH slot has no reserved byte (V13).
- [ ] **NC-GYM-CARD-RULES-ENTRY-052** — Where the run parameter `R` is 20 or higher, when a CHECKPOINT is accepted in any stream (a barrier), each APPROVAL slot shall have `APPROVAL.presentation` (`u8` at byte 1) 0 when bit 0 of `APPROVAL.legs` (`u8` at byte 0) is clear, and otherwise one with bits 0 to 2 a mode `m` of 1 to 6, bits 3 to 4 a code `c` of 0 to 2 and bits 5 to 6 a result `r` of 1 or 2, where `r = 1` only with `m` 1 or 2 and `c = 0` or with `m = 6` and `c = 2`, and `r = 2` only with `m` 3 to 5 and `c = 0` or with `m = 6` and `c` 0 or 1, whatever bit 7 is (VF1).
- [ ] **NC-GYM-CARD-RULES-ENTRY-053** — Where the run parameter `R` is 20 or higher, when a CHECKPOINT is accepted in any stream (a barrier), for each APPROVAL slot, bits 0 to 6 of `APPROVAL.presentation` (`u8` at byte 1) shall equal those of the value that `ENTRY-027` gives for the first accepted `AUTH_RECORD` record before the barrier that is addressed to the slot, and be 0 when there is none (VF3).

## ENTRY: the checker

- [ ] **NC-GYM-CARD-RULES-ENTRY-054** — Where the run parameter `R` is 20 or higher, when a checker of the card year's invariants is given the bytes of one table and the run parameters, and nothing else, it shall evaluate VE1 beside the invariants that `OPEN-021` names for `R = 18`, with V13, VT1 and VF1 as `ENTRY-051`, `ENTRY-048` and `ENTRY-052` state them, and name VE2, VE3, VE4 and VE5, which need the ingress, VE6, which needs an earlier image, and VE7, VE8 and VE9, which need the slot before and after a record, as skipped.
- [ ] **NC-GYM-CARD-RULES-ENTRY-055** — Where the run parameter `R` is 19 or lower, a checker of the card year's invariants shall evaluate none of VE1 to VE9 and name none of them, neither as evaluated nor as skipped, so that a byte 39 of an AUTH slot other than 0 is reported as a violation of V13 (`INV-013`, `INTEREST-068`, `REFUND-065`, `DISP-116` or `TOKEN-073`) alone, and a set bit 7 in byte 1 of an APPROVAL slot as one of VF1 (`FRONT-046`) where `R` is 10 to 19 and of V13 where it is lower.
- [ ] **NC-GYM-CARD-RULES-ENTRY-056** — When a checker of the card year's invariants finds one of VE1 to VE9 violated, it shall report the APPROVAL slot where the mark or the code of one approval is wrong, and the AUTH slot of the account otherwise.
- [ ] **NC-GYM-CARD-RULES-ENTRY-057** — Where the run parameter `R` is 20 or higher, if a stream is not well formed, then a checker of the card year's invariants shall not report VE5 as violated.

## ENTRY: numbers out of reach

- [ ] **NC-GYM-CARD-RULES-ENTRY-058** — Where the run parameter `R` is 20 or higher, when an accepted `AUTH_DECIDE` record is out of reach, the card year shall change no byte of any slot with it and write nothing to egress and no dead letter for it, whether it is in time or late, routed or not, and whatever the four ceilings and `ENTRY_POINTS` are.
- [ ] **NC-GYM-CARD-RULES-ENTRY-059** — Where the run parameter `R` is 20 or higher, when an accepted `AUTH_DECIDE` record is proven, or has `n <= network_next + 15` (`AUTH.network_next` (`u16` at byte 36) before the record), the card year shall apply it as the other lines state, a proven one however far its `n` is above `network_next`.
- [ ] **NC-GYM-CARD-RULES-ENTRY-060** — Where the run parameter `R` is 20 or higher, when a checker of the card year's invariants evaluates an invariant from the ingress, it shall take an accepted `AUTH_DECIDE` record that is out of reach for a record that the stream does not have.

## ENTRY: invariants over one record

- [ ] **NC-GYM-CARD-RULES-ENTRY-061** — Where the run parameter `R` is 20 or higher, when a data record or a TICK has been applied, `AUTH.entry_points` (`u8` at byte 39) of an account shall be what it was before, plus the cost where the record is a limited request of the account that passes the entry test and `ENTRY_POINTS` is not 0, and 0 where the record is a TICK that closes a cycle of the account (VE7).
- [ ] **NC-GYM-CARD-RULES-ENTRY-062** — Where the run parameter `R` is 20 or higher, when an accepted `AUTH_DECIDE` record with `0 <= i <= 15` and an empty log entry `i` has been applied, log entry `i` shall be 1, 2 or 10 on a limited request only when it passes the entry test, and 11 only on a limited request that fails it, whose `AUTH.status` (`u8` at byte 0) is 1, that carries no virtual card or a good one, and that the limit test takes as within the limit, all by the bytes of the slot before the record (VE8).
- [ ] **NC-GYM-CARD-RULES-ENTRY-063** — Where the run parameter `R` is 20 or higher, when an accepted `AUTH_DECIDE` record that is out of reach has been applied, the AUTH slot that it addresses shall have the bytes that it had before (VE9).
- [ ] **NC-GYM-CARD-RULES-ENTRY-064** — Where the run parameter `R` is 20 or higher, when a checker of the card year's invariants is given, from before and from after a record, the slots that a data record addresses, or for a TICK the AUTH and LEDGER slots of every account, it shall evaluate VE7 for that record, and VE8 and VE9 as well for a data record.

## Lines that end at version 19

| Line | Its counterpart where `R` is 20 or higher |
|---|---|
| `FRONT-040` | `ENTRY-027` |
| `FRONT-046` | `ENTRY-052` |
| `FRONT-048` | `ENTRY-053` |
| `TOKEN-011` | `ENTRY-028` |
| `TOKEN-037` | `ENTRY-016`, `ENTRY-017` |
| `TOKEN-038` | `ENTRY-018` |
| `TOKEN-047` | `ENTRY-020` |
| `TOKEN-053` | `ENTRY-035` |
| `TOKEN-057` | `ENTRY-036` |
| `TOKEN-063` | `ENTRY-040` |
| `TOKEN-066` | `ENTRY-042`, `ENTRY-048` |
| `TOKEN-068` | `ENTRY-046`, `ENTRY-049` |
| `TOKEN-071` | `ENTRY-050` |
| `TOKEN-073` | `ENTRY-051` |
| `STANDIN-113` | `ENTRY-026` |
| `STANDIN-117` | `ENTRY-037` |
| `STANDIN-126` | `ENTRY-023` |
| `STANDIN-138` | `ENTRY-039` |
| `STANDIN-147` | `ENTRY-038` |
| `STANDIN-157` | `ENTRY-041` |
| `STANDIN-170` | `ENTRY-054` |
