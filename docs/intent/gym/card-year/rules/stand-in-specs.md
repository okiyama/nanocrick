Provisional: built on the draft's recommended option. Julian has not ruled.

# stand-in — EARS Specs (`NC-GYM-CARD-RULES-STANDIN`)

Design: `stand-in-design.md`. Worked examples: `stand-in-examples.md`. Markers: `[x]` implemented, `[ ]` active gap, `[D]` deferred.

**What these lines are.** Rules version 4: rules version 3 and the network answering an authorization when the issuer is late. The lines of `rules-specs.md` hold in version 4 with four provisos:

1. A line whose condition is "`R` is 2 or higher" or "`R` is 3 or higher" holds for `R = 4` as written. So does a line that names no version, unless the table "Lines replaced at `R = 4`" names it.
2. Where that table names a line, the `STANDIN` lines beside it hold in its place at `R = 4`. At `R` 1, 2 and 3 the line is unchanged.
3. The words, the notation and the paragraph "Who is bound" of `rules-specs.md` apply here. An *effective TICK*, a *settlement step*, an *accepted* record, a *window*, a *closed day* and a *clean barrier* are what they are there (`SETTLE-002`, `SETTLE-009`, `INV-014`).
4. Of the lines below, those about default parameters, recorded versions, the manifest and the invariant checker bind the card year or the program they name, and not the oracle: `STANDIN-007`, `STANDIN-008`, `STANDIN-010`, `STANDIN-085` to `STANDIN-087` and `STANDIN-090` to `STANDIN-098`.

The manifest and the programs that read it are specified in the leaves `../world/`, `../engine/` and `../proof/`. Their lines name rules versions up to 3. The section "The manifest at `R = 4`" and the table at the end say what holds in place of those that would refuse a run of version 4 or leave its manifest undefined.

**What no record says.** A stream holds one answer time for each `AUTH_DECIDE` record. The issuer's own answer, when it is late, is not a record and has no effect. The card year never writes an `ADVICE`: one that is lost, repeated or moved is an edit of the input. A program that writes streams has to know which late requests reached egress before it can write their advices and clearings.

**Words of this file.** All apply to an accepted `AUTH_DECIDE` record of account `a`, request number `n`, amount `x` (its `primary_value`).

| Word | Meaning |
|---|---|
| `answer_ms` | the `u32` at record byte 80: the milliseconds the issuer takes to answer this request; 4,294,967,295 means that it never answers |
| *routed* | the record's `issuer` (`u16` at record byte 78) equals `1 + (a mod I)` |
| *in time* / *late* | `answer_ms <= STANDIN_TIMER_MS` / `answer_ms > STANDIN_TIMER_MS` |
| *stand-in approves* / *declines* | the network's own answer to a routed, late request (`STANDIN-037` to `STANDIN-041`) |
| *advised* | of an approval: bit 2 of `APPROVAL.legs` (`u8` at byte 0) is set |
| *reset* | a settlement step that closes at least one day and so sets the two counters of every account to 0 (`STANDIN-068`). The limits of `STANDIN_DAY_SUM` and `STANDIN_DAY_COUNT` hold between two resets, and not for the UTC day that requests are stamped with |

**New fields**, each named here once with its place: `AUTH.standin_sum` (`u32` at byte 32), `AUTH.network_next` (`u16` at byte 36), `AUTH.standin_count` (`u8` at byte 38). **New parameters**: `STANDIN_TIMER_MS`, `STANDIN_MAX_AMOUNT`, `STANDIN_DAY_SUM`, `STANDIN_DAY_COUNT`; in the oracle's `Params` the fields `standin_timer_ms`, `standin_max_amount`, `standin_day_sum` and `standin_day_count`, each a `u32`.

**Sources**, given in brackets at the end of each line:

| Mark | Source | Grade |
|---|---|---|
| MC 2.2.2, MC 2.3 | Mastercard, *Transaction Processing Rules*, 9 June 2026, rules 2.2.2 and 2.3 | public; read as a summary: a tool answered questions about the page, and its answers were not compared with the page text |
| Visa 0004385, Visa 0005498 | Visa, *Visa Core Rules and Visa Product and Service Rules*, 13 April 2024, rules with these ID numbers (sections 7.3.4.1 and 7.3.2.1) | public; read as a summary: a tool answered questions about the page, and its answers were not compared with the page text |
| HR | house rule: the card year's own, listed in `stand-in-design.md` §9 | — |

"shape MC 2.2.2, HR" means that the rule has such a thing and that its form or value here is the card year's own.

## Parameters

- [ ] **NC-GYM-CARD-RULES-STANDIN-001** — If the run parameter `R` (the rules version the run follows) is none of 1, 2, 3 and 4, then the card year shall refuse the run. [HR-S1]
- [ ] **NC-GYM-CARD-RULES-STANDIN-002** — Where the run parameter `R` is 4, if the run parameter `STANDIN_TIMER_MS` (milliseconds the network waits for the issuer) lies outside `0 ..= 4,294,967,294`, then the card year shall refuse the run. [shape MC 2.3, HR-S2]
- [ ] **NC-GYM-CARD-RULES-STANDIN-003** — Where the run parameter `R` is 4, if the run parameter `STANDIN_MAX_AMOUNT` (cents, the greatest amount of one stand-in approval) lies outside `0 ..= 99,999,999`, then the card year shall refuse the run. [shape MC 2.2.2, HR-S3]
- [ ] **NC-GYM-CARD-RULES-STANDIN-004** — Where the run parameter `R` is 4, if the run parameter `STANDIN_DAY_SUM` (cents, the greatest sum of the stand-in approvals of one account between two resets) lies outside `0 ..= 99,999,999`, then the card year shall refuse the run. [shape MC 2.2.2, HR-S3]
- [ ] **NC-GYM-CARD-RULES-STANDIN-005** — Where the run parameter `R` is 4, if the run parameter `STANDIN_DAY_COUNT` (the greatest number of stand-in approvals of one account between two resets) lies outside `0 ..= 255`, then the card year shall refuse the run. [shape MC 2.2.2, HR-S3]
- [ ] **NC-GYM-CARD-RULES-STANDIN-006** — When `R` is 4, `A`, `START_DAY`, `DAYS`, `N`, `I`, `RUN_TAG`, `LATE_FEE_FIRST` and `LATE_FEE_REPEAT` are as `WIRE-008` accepts them for `R = 3`, `STANDIN_TIMER_MS` is in `0 ..= 4,294,967,294`, `STANDIN_MAX_AMOUNT` and `STANDIN_DAY_SUM` are in `0 ..= 99,999,999`, `STANDIN_DAY_COUNT` is in `0 ..= 255` and `1 + A × (2 + C + N) <= 2^32 − 1`, the card year shall accept the run parameters, whatever the order between the three limits. [HR-S3]
- [ ] **NC-GYM-CARD-RULES-STANDIN-007** — Where the run parameter `R` is 4, when the flags or the named parameter set from which the manifest of a run is made give no value for a stand-in parameter, the card year shall state in that manifest 2,000 for a missing `STANDIN_TIMER_MS`, 20,000 for a missing `STANDIN_MAX_AMOUNT`, 50,000 for a missing `STANDIN_DAY_SUM` and 5 for a missing `STANDIN_DAY_COUNT`. [HR-S2, HR-S3]
- [ ] **NC-GYM-CARD-RULES-STANDIN-008** — Where the run parameter `R` is 4, when the flags or the named parameter set from which the manifest of a run is made give no value for `LATE_FEE_FIRST` or for `LATE_FEE_REPEAT`, the card year shall state in that manifest 3,000 cents for a missing `LATE_FEE_FIRST` and 4,100 cents for a missing `LATE_FEE_REPEAT`. [house rule HR-33 of `rules-design.md`]
- [ ] **NC-GYM-CARD-RULES-STANDIN-009** — Where the run parameter `R` is 1, 2 or 3, if a program is handed values for the four stand-in parameters other than by a manifest, as in the oracle's `Params`, then the card year shall give the outcome that these rules define without them, whatever the values; a manifest that states them is refused (`STANDIN-095`). [HR-S1]
- [ ] **NC-GYM-CARD-RULES-STANDIN-010** — Where a program records the version of the rules it follows in a run with `R = 4`, in a manifest, a report or its output, it shall record 4, in a manifest as the value of its line `rules_version`. [HR-S1]
- [ ] **NC-GYM-CARD-RULES-STANDIN-011** — When two runs of one stream have the same run parameters, `RUN_TAG` included, except that `R` is 3 in one and 4 in the other, and the stream has no data record with `category_code` 6 and no data record with `category_code` 2 or 3 and a non-zero byte among record bytes 80 to 83, the card year shall produce equal egress, equal dead letters and equal slots, except `AUTH.network_next` (`u16` at byte 36). [HR-S1]

## Records: the answer time

- [ ] **NC-GYM-CARD-RULES-STANDIN-012** — Where the run parameter `R` is 4, the card year shall read the payload of an `AUTH_DECIDE` or `AUTH_RECORD` record as `account_slot` (`u32` at record byte 64), `approval_slot` (`u32` at record byte 68), `merchant` (`u32` at record byte 72), `mcc` (`u16` at record byte 76), `issuer` (`u16` at record byte 78), `answer_ms` (`u32` at record byte 80) and 44 bytes that must be zero (record bytes 84 to 127). [shape MC 2.3, HR-S4]
- [ ] **NC-GYM-CARD-RULES-STANDIN-013** — Where the run parameter `R` is 4, if a data record passes every host check and is an `AUTH_DECIDE` or `AUTH_RECORD` (`category_code` 2 or 3) with a non-zero byte among record bytes 84 to 127, then the card year shall dead-letter it with `dlq_reason = 11` and `dlq_op_index = 0`. [HR-S4]
- [ ] **NC-GYM-CARD-RULES-STANDIN-014** — Where the run parameter `R` is 4, if a data record passes every host check and is a `CLEARING` or `ADVICE` (`category_code` 4 or 6) with a non-zero byte among record bytes 80 to 127, then the card year shall dead-letter it with `dlq_reason = 11` and `dlq_op_index = 0`. [HR-S4]
- [ ] **NC-GYM-CARD-RULES-STANDIN-015** — Where the run parameter `R` is 4, when an `AUTH_DECIDE` or `AUTH_RECORD` record is checked, the card year shall not reject it on account of any value of `answer_ms` (`u32` at record byte 80), 4,294,967,295 included. [HR-S4]
- [ ] **NC-GYM-CARD-RULES-STANDIN-016** — Where the run parameter `R` is 4, when an accepted `AUTH_RECORD` record is applied, the card year shall give the same outcome whatever its `answer_ms` (`u32` at record byte 80), also when that differs from the `answer_ms` of the `AUTH_DECIDE` record of the same request. [HR-S4]
- [ ] **NC-GYM-CARD-RULES-STANDIN-017** — Where the run parameter `R` is 1, 2 or 3, if a data record passes every host check and is an `AUTH_DECIDE` or `AUTH_RECORD` with a non-zero `answer_ms` (`u32` at record byte 80), then the card year shall dead-letter it with `dlq_reason = 11` and `dlq_op_index = 0`. [HR-S1]
- [ ] **NC-GYM-CARD-RULES-STANDIN-088** — Where the run parameter `R` is 1, 2 or 3, if a data record passes every host check and has `category_code` 6, then the card year shall dead-letter it with `dlq_reason = 11` and `dlq_op_index = 0`. [HR-S1]

## Records: the advice

- [ ] **NC-GYM-CARD-RULES-STANDIN-018** — Where the run parameter `R` is 4, the card year shall treat a data record with `category_code = 6` as an `ADVICE`, whose `domain_id` is an APPROVAL slot and whose `primary_value` (`i64` at record byte 24) is the advised amount in cents. [HR-S5]
- [ ] **NC-GYM-CARD-RULES-STANDIN-019** — Where the run parameter `R` is 4, the card year shall read the payload of an `ADVICE` record as `account_slot` (`u32` at record byte 64), `approval_slot` (`u32` at record byte 68), `merchant` (`u32` at record byte 72), `mcc` (`u16` at record byte 76), `issuer` (`u16` at record byte 78) and 48 bytes that must be zero (record bytes 80 to 127). [HR-S5]
- [ ] **NC-GYM-CARD-RULES-STANDIN-020** — Where the run parameter `R` is 4, if a data record passes every host check and has a `category_code` (`u16` at record byte 20) other than 1, 2, 3, 4, 5 and 6, then the card year shall dead-letter it with `dlq_reason = 11` and `dlq_op_index = 0`. [HR-S5]
- [ ] **NC-GYM-CARD-RULES-STANDIN-021** — Where the run parameter `R` is 4, if an `ADVICE` record passes every host check and its `domain_id` (`u32` at record byte 16) is not an APPROVAL slot (`1 + 2A + A × C ..= slot_count − 1`), then the card year shall dead-letter it with `dlq_reason = 11` and `dlq_op_index = 0`. [HR-S5]
- [ ] **NC-GYM-CARD-RULES-STANDIN-022** — Where the run parameter `R` is 4, if an `ADVICE` record passes every host check and its `account_slot` (`u32` at record byte 64) is not an AUTH slot (`1 ..= A`), then the card year shall dead-letter it with `dlq_reason = 11` and `dlq_op_index = 0`. [HR-S5]
- [ ] **NC-GYM-CARD-RULES-STANDIN-023** — Where the run parameter `R` is 4, if an `ADVICE` record passes every host check and its `approval_slot` (`u32` at record byte 68) is not an APPROVAL slot of the account whose AUTH slot is its `account_slot`, then the card year shall dead-letter it with `dlq_reason = 11` and `dlq_op_index = 0`. [HR-S5]
- [ ] **NC-GYM-CARD-RULES-STANDIN-024** — Where the run parameter `R` is 4, if an `ADVICE` record passes every host check and its `domain_id` (`u32` at record byte 16) differs from its `approval_slot` (`u32` at record byte 68), then the card year shall dead-letter it with `dlq_reason = 11` and `dlq_op_index = 0`. [HR-S5]
- [ ] **NC-GYM-CARD-RULES-STANDIN-025** — Where the run parameter `R` is 4, when an `ADVICE` record passes every host check, has bit 0 (`CRC_PRESENT`) of `record_flags` set, `OPEN_NS <= timestamp_ns < END_NS`, `1 <= primary_value <= 99,999,999`, `secondary_value = 0`, an APPROVAL slot as `domain_id` equal to its `approval_slot`, an `account_slot` of the same account and zero in record bytes 80 to 127, the card year shall accept it and not dead-letter it, whatever its `merchant`, `mcc` and `issuer` and whatever any slot holds, also when no request ever named that approval slot. [HR-S5]
- [ ] **NC-GYM-CARD-RULES-STANDIN-026** — Where the run parameter `R` is 4, the card year shall take the account and the request number of an accepted `ADVICE` record from the slot id `h` in its `approval_slot` (`u32` at record byte 68), as `(h − approval(0, 0)) / N` and `(h − approval(0, 0)) mod N`. [HR-S5]

## Slots and codes

- [ ] **NC-GYM-CARD-RULES-STANDIN-027** — The card year shall lay out bytes 32 to 63 of an AUTH slot as `AUTH.standin_sum` (`u32` at byte 32), `AUTH.network_next` (`u16` at byte 36), `AUTH.standin_count` (`u8` at byte 38) and reserved bytes 39 to 63, and bytes 0 to 31 as `WIRE-103` does. [HR-S6]
- [ ] **NC-GYM-CARD-RULES-STANDIN-028** — Where the run parameter `R` is 1, 2 or 3, the card year shall keep bytes 32 to 63 of every AUTH slot zero at all times. [HR-S1]
- [ ] **NC-GYM-CARD-RULES-STANDIN-029** — Where the run parameter `R` is 4, the card year shall use bit 2 of `APPROVAL.legs` (`u8` at byte 0) for "an accepted `ADVICE` was received", beside bits 0 and 1 of `WIRE-110`, and keep bits 3 to 7 zero. [HR-S5]
- [ ] **NC-GYM-CARD-RULES-STANDIN-030** — Where the run parameter `R` is 4, the card year shall encode a stand-in approval as response code 5 (`STANDIN_APPROVED`) and a stand-in decline as response code 6 (`STANDIN_DECLINED`), in `APPROVAL.response` (`u8` at byte 49) and in decision log entries, beside the codes of `WIRE-109`, and never hold a value from 7 to 14 in either place. [HR-S7]
- [ ] **NC-GYM-CARD-RULES-STANDIN-031** — Where the run parameter `R` is 4, when a data record is accepted, the card year shall change no byte in bytes 32 to 63 of an APPROVAL slot, no byte in bytes 39 to 63 of an AUTH slot, and bytes 32 to 38 of an AUTH slot only when the record is an `AUTH_DECIDE`. [HR-S6]

## Intake: who answers

- [ ] **NC-GYM-CARD-RULES-STANDIN-032** — Where the run parameter `R` is 4, when an accepted `AUTH_DECIDE` record is not routed, the card year shall take 4 (`DECLINED_NO_ROUTE`) as its response code, whatever its `answer_ms`, and leave `AUTH.standin_sum` and `AUTH.standin_count` unchanged. [HR-S8]
- [ ] **NC-GYM-CARD-RULES-STANDIN-033** — Where the run parameter `R` is 4, when an accepted `AUTH_DECIDE` record is routed and in time, equality of `answer_ms` and `STANDIN_TIMER_MS` included, the card year shall take as its response code that of the issuer's credit decision (1, 2 or 3 by `AUTH-026` to `AUTH-030`), whatever the three stand-in limits. [Visa 0004385, HR-S2]
- [ ] **NC-GYM-CARD-RULES-STANDIN-034** — Where the run parameter `R` is 4, when an accepted `AUTH_DECIDE` record is routed and in time, the card year shall leave `AUTH.standin_sum` and `AUTH.standin_count` unchanged. [HR-S3]
- [ ] **NC-GYM-CARD-RULES-STANDIN-035** — Where the run parameter `R` is 4, when an accepted `AUTH_DECIDE` record is routed and late, the card year shall take as its response code 5 when stand-in approves and 6 when stand-in declines, never 1, 2 or 3. [MC 2.3, Visa 0004385]
- [ ] **NC-GYM-CARD-RULES-STANDIN-036** — Where the run parameter `R` is 4, when an accepted `AUTH_DECIDE` record is routed and late, the card year shall take the network's answer from the record, the stand-in parameters, `AUTH.network_next`, `AUTH.standin_sum` and `AUTH.standin_count` alone, so that `AUTH.status`, `AUTH.open_to_buy`, `AUTH.holds_window`, `AUTH.credit_limit`, `AUTH.window_base` and `AUTH.decision_log` never change that answer. [HR-S9]
- [ ] **NC-GYM-CARD-RULES-STANDIN-037** — Where the run parameter `R` is 4, if a routed, late `AUTH_DECIDE` record has `n < network_next` (`AUTH.network_next` before the record), then stand-in shall decline. [HR-S10]
- [ ] **NC-GYM-CARD-RULES-STANDIN-038** — Where the run parameter `R` is 4, if a routed, late `AUTH_DECIDE` record has `x > STANDIN_MAX_AMOUNT`, then stand-in shall decline. [shape MC 2.2.2, HR-S3]
- [ ] **NC-GYM-CARD-RULES-STANDIN-039** — Where the run parameter `R` is 4, if a routed, late `AUTH_DECIDE` record has `standin_sum + x > STANDIN_DAY_SUM` (`AUTH.standin_sum` before the record, the sum on exact integers), then stand-in shall decline. [shape MC 2.2.2, HR-S3]
- [ ] **NC-GYM-CARD-RULES-STANDIN-040** — Where the run parameter `R` is 4, if a routed, late `AUTH_DECIDE` record has `standin_count + 1 > STANDIN_DAY_COUNT` (`AUTH.standin_count` before the record, the sum on exact integers), then stand-in shall decline. [shape MC 2.2.2, HR-S3]
- [ ] **NC-GYM-CARD-RULES-STANDIN-041** — Where the run parameter `R` is 4, when a routed, late `AUTH_DECIDE` record has `n >= network_next`, `x <= STANDIN_MAX_AMOUNT`, `standin_sum + x <= STANDIN_DAY_SUM` and `standin_count + 1 <= STANDIN_DAY_COUNT` (`AUTH` fields before the record, equality included in all four), stand-in shall approve the whole amount `x`. [shape MC 2.2.2, HR-S3]
- [ ] **NC-GYM-CARD-RULES-STANDIN-042** — Where the run parameter `R` is 4, when stand-in approves a request, the card year shall add `x` to `AUTH.standin_sum`. [HR-S3]
- [ ] **NC-GYM-CARD-RULES-STANDIN-043** — Where the run parameter `R` is 4, when stand-in approves a request, the card year shall add 1 to `AUTH.standin_count`. [HR-S3]
- [ ] **NC-GYM-CARD-RULES-STANDIN-044** — Where the run parameter `R` is 4, when stand-in declines a request, the card year shall leave `AUTH.standin_sum` and `AUTH.standin_count` unchanged. [HR-S3]
- [ ] **NC-GYM-CARD-RULES-STANDIN-045** — Where the run parameter `R` is 4, when an `AUTH_DECIDE` record is accepted, routed or not, in time or late, the card year shall set `AUTH.network_next` to the greater of its value and `n + 1`, after the network's answer has been taken, unless `STANDIN-051` applies to the record. [HR-S10]

## Intake: what the account records

- [ ] **NC-GYM-CARD-RULES-STANDIN-046** — Where the run parameter `R` is 4, when an accepted `AUTH_DECIDE` record has `0 <= i <= 15` with `i = n − window_base` (`AUTH.window_base` (`u16` at byte 2)) and log entry `i` (bits `4i` to `4i + 3` of `AUTH.decision_log` (`u64` at byte 16)) is 0, the card year shall write the response code that `STANDIN-032`, `STANDIN-033` or `STANDIN-035` gives (1 to 6) into log entry `i`. [HR-S7]
- [ ] **NC-GYM-CARD-RULES-STANDIN-047** — Where the run parameter `R` is 4, when response code 5 is written into the decision log for an `AUTH_DECIDE` record, the card year shall emit the record to egress in the form of `WIRE-092` to `WIRE-094`. [Visa 0005498, HR-S7]
- [ ] **NC-GYM-CARD-RULES-STANDIN-048** — Where the run parameter `R` is 4, when response code 6 is written into the decision log for an `AUTH_DECIDE` record, the card year shall write nothing to egress for it. [HR-S7]
- [ ] **NC-GYM-CARD-RULES-STANDIN-049** — Where the run parameter `R` is 4, when response code 5 or 6 is written into the decision log, the card year shall leave `AUTH.holds_window` (`u32` at byte 28) unchanged. [HR-S9]
- [ ] **NC-GYM-CARD-RULES-STANDIN-050** — Where the run parameter `R` is 4, when response code 5 or 6 is written into the decision log, the card year shall set `AUTH.window_next` (`u16` at byte 4) to the greater of its value and `n + 1`. [HR-S7]
- [ ] **NC-GYM-CARD-RULES-STANDIN-051** — Where the run parameter `R` is 4, when an accepted `AUTH_DECIDE` record has `n < window_base`, or `0 <= i <= 15` with `i = n − window_base` and log entry `i` not 0, the card year shall leave every byte of the AUTH slot unchanged and write nothing to egress, whoever answered the request before, whether this record is in time or late and whatever `AUTH.network_next` holds; `STANDIN-042`, `STANDIN-043` and `STANDIN-045` do not apply to such a record. [HR-S10]
- [ ] **NC-GYM-CARD-RULES-STANDIN-052** — Where the run parameter `R` is 4, when an accepted `AUTH_DECIDE` record has `n − window_base >= 16`, the card year shall change no byte of the AUTH slot other than `AUTH.window_next` (as `AUTH-010` states), `AUTH.network_next` and, when stand-in approves the request, `AUTH.standin_sum` and `AUTH.standin_count`. [HR-S11]
- [ ] **NC-GYM-CARD-RULES-STANDIN-053** — Where the run parameter `R` is 4, when an accepted `AUTH_DECIDE` record has `n − window_base >= 16`, the card year shall write nothing to egress for it, also when stand-in approves the request. [HR-S11]
- [ ] **NC-GYM-CARD-RULES-STANDIN-054** — Where the run parameter `R` is 4, the card year shall write no egress record other than the one for each `AUTH_DECIDE` record for which it writes response code 1 or 5 into the decision log. [HR-S7]

## Intake: the advice leg

- [ ] **NC-GYM-CARD-RULES-STANDIN-055** — Where the run parameter `R` is 4, when an accepted `ADVICE` record is addressed to an APPROVAL slot whose `APPROVAL.legs` (`u8` at byte 0) has bit 2 clear, whatever the slot's other `legs` bits, `state` and `response`, the card year shall set bit 2 of `legs`. [HR-S5]
- [ ] **NC-GYM-CARD-RULES-STANDIN-056** — Where the run parameter `R` is 4, when an accepted `ADVICE` record is addressed to an APPROVAL slot, the card year shall change no bit of that slot other than bit 2 of `APPROVAL.legs`, whatever the record's amount, timestamp, merchant, category and issuer. [HR-S5]
- [ ] **NC-GYM-CARD-RULES-STANDIN-057** — Where the run parameter `R` is 4, when an accepted `ADVICE` record is addressed to an APPROVAL slot whose `APPROVAL.legs` has bit 2 set, the card year shall leave every byte of the slot unchanged. [HR-S5]
- [ ] **NC-GYM-CARD-RULES-STANDIN-058** — Where the run parameter `R` is 4, when an accepted `ADVICE` record is applied, the card year shall write nothing to egress for it. [HR-S5]
- [ ] **NC-GYM-CARD-RULES-STANDIN-059** — Where the run parameter `R` is 4, when a data record is accepted, the card year shall change no bytes of the addressed slot other than, for an `ACCOUNT_OPEN`, bytes 0, 1, 8 to 15 and 24 to 27; for an `AUTH_DECIDE`, bytes 4 to 5, 16 to 23, 28 to 31 and 32 to 38; for an `AUTH_RECORD`, bytes 0 and 2 to 15; for a `CLEARING`, bytes 0 and 16 to 23; for a `PAYMENT`, bytes 32 to 39; for an `ADVICE`, byte 0; and these only as an AUTH or STANDIN line states. [HR-S6]

## Settlement: the confirm rule

- [ ] **NC-GYM-CARD-RULES-STANDIN-060** — Where the run parameter `R` is 4, when a settlement step reaches an approval that, after the step's window close, has `APPROVAL.state` (`u8` at byte 48) = 0 (`PENDING`), bits 0 and 2 of `APPROVAL.legs` (`u8` at byte 0) set and `APPROVAL.response` (`u8` at byte 49) = 5, the card year shall set `state` to 1 (`OPEN`), before the post rule is applied to the same approval. [MC 2.2.2 (liability), HR-S12]
- [ ] **NC-GYM-CARD-RULES-STANDIN-061** — Where the run parameter `R` is 4, when a settlement step moves an approval with `APPROVAL.response` = 5 to state 1 (`OPEN`), the card year shall set `APPROVAL.hold` (`u32` at byte 52) to `APPROVAL.request_amount` (`u32` at byte 4), whatever amount the `ADVICE` record carried. [HR-S12]
- [ ] **NC-GYM-CARD-RULES-STANDIN-062** — Where the run parameter `R` is 4, when a settlement step moves an approval with `APPROVAL.response` = 5 to state 1 (`OPEN`), the card year shall add `APPROVAL.request_amount` to `LEDGER.confirmed_holds` (`i64` at byte 8) of the approval's account, without comparing it with `AUTH.open_to_buy` and also when `AUTH.status` is 0. [MC 2.2.2 (liability), HR-S12]
- [ ] **NC-GYM-CARD-RULES-STANDIN-063** — Where the run parameter `R` is 4, when a settlement step reaches an approval that, after the step's window close, has `APPROVAL.state` = 0 (`PENDING`), `APPROVAL.response` = 5 and bit 0 or bit 2 of `APPROVAL.legs` clear, the card year shall not apply the confirm rule to it, so that no hold is created and, unless the post rule applies, `state` and `APPROVAL.settled_s` (`u32` at byte 60) stay as they are. [HR-S12]
- [ ] **NC-GYM-CARD-RULES-STANDIN-064** — Where the run parameter `R` is 4, when a settlement step reaches an approval that, after the step's window close, has `APPROVAL.state` = 0 (`PENDING`), bit 0 of `APPROVAL.legs` set and an `APPROVAL.response` of 2, 3, 4 or 6 to 15 (the codes 7 to 14, which no stream produces, like 6 and 15), the card year shall set `state` to 3 (`DECLINED`), before the post rule is applied to the same approval and whether or not the approval is advised. [HR-S7]
- [ ] **NC-GYM-CARD-RULES-STANDIN-065** — Where the run parameter `R` is 4, when a settlement step moves an approval to state 3 (`DECLINED`), the card year shall leave its `APPROVAL.hold` at 0 and `LEDGER.confirmed_holds` unchanged on its behalf. [HR-S7]
- [ ] **NC-GYM-CARD-RULES-STANDIN-089** — Where the run parameter `R` is 4, when a settlement step at timestamp `S` moves an approval with `APPROVAL.response` = 5 from state 0 to 1 (`STANDIN-060`), or one with `response` 6 from state 0 to 3 (`STANDIN-064`), the card year shall set `APPROVAL.settled_s` (`u32` at byte 60) to `(S − OPEN_NS) / 1,000,000,000`, truncated, as `SETTLE-047` states for every use of the confirm rule. [HR-S12]

## Settlement: posting, limits and the rest

- [ ] **NC-GYM-CARD-RULES-STANDIN-066** — Where the run parameter `R` is 4, when the post rule applies to an approval with `APPROVAL.response` = 5 that is `PENDING` after the confirm rule, because it is not advised or because no `AUTH_RECORD` record was accepted for it, the card year shall post `APPROVAL.clearing_amount` (`u32` at byte 16) in full, set `state` to 2 (`CLEARED`) and set `APPROVAL.flags` (`u8` at byte 50) to 1 (`NO_APPROVAL`), as `SETTLE-032` to `SETTLE-035`, `SETTLE-041` and `SETTLE-042` state for any `PENDING` approval. [MC 2.2.2 (liability), HR-S13]
- [ ] **NC-GYM-CARD-RULES-STANDIN-067** — Where the run parameter `R` is 4, when an `ADVICE` record is accepted for an approval whose `APPROVAL.state` is 2 (`CLEARED`) or 3 (`DECLINED`), the card year shall not on account of that advice create a hold or change `state`, `APPROVAL.flags`, `APPROVAL.posted` or `APPROVAL.settled_s` of it, at any later settlement step. [HR-S13]
- [ ] **NC-GYM-CARD-RULES-STANDIN-068** — Where the run parameter `R` is 4, when a settlement step closes at least one day, the card year shall set `AUTH.standin_sum` and `AUTH.standin_count` of every account to 0, open or not and however many days it closes. [shape MC 2.2.2, HR-S14]
- [ ] **NC-GYM-CARD-RULES-STANDIN-069** — Where the run parameter `R` is 4, when an accepted TICK closes no day, because it is ignored or because `S / DAY_NS` equals `p / DAY_NS` (`p` being `WORLD.last_settle_ns` before the TICK, or `START_NS` when that is 0), the card year shall leave `AUTH.standin_sum` and `AUTH.standin_count` of every account unchanged; the effective TICK at `START_NS` is such a TICK. [HR-S14]
- [ ] **NC-GYM-CARD-RULES-STANDIN-070** — Where the run parameter `R` is 4, when a TICK is accepted, the card year shall leave `AUTH.network_next` of every account unchanged. [HR-S10]
- [ ] **NC-GYM-CARD-RULES-STANDIN-071** — Where the run parameter `R` is 4, when a settlement step compares `AUTH.holds_window` with the approvals of the window (`SETTLE-017`, `SETTLE-018`), the card year shall count log entries that are 1 only, so that an entry that is 5 never adds to `WORLD.recon_breaks` (`u32` at byte 28). [HR-S9]
- [ ] **NC-GYM-CARD-RULES-STANDIN-072** — Where the run parameter `R` is 4, when an effective TICK is applied, the card year shall change no bytes of any slot other than those that `SETTLE-057` names for `R` 3 or higher and bytes 32 to 35 and 38 of AUTH slots, and these only as a SETTLE, STMT or STANDIN line states. [HR-S6]

## Invariants

VS1 to VS5 are the invariants that stand-in adds (`stand-in-design.md` §6). The other lines restate invariants of `rules-specs.md` for `R = 4`. Each is one predicate.

- [ ] **NC-GYM-CARD-RULES-STANDIN-073** — Where the run parameter `R` is 4, when a CHECKPOINT is accepted in any stream (a barrier), for each account, `AUTH.network_next` shall equal `AUTH.window_next` (`u16` at byte 4) (VS1). [HR-S10]
- [ ] **NC-GYM-CARD-RULES-STANDIN-074** — Where the run parameter `R` is 4, when a CHECKPOINT is accepted in any stream (a barrier), for each account, `AUTH.standin_sum` and `AUTH.standin_count` shall satisfy all of: `standin_sum <= STANDIN_DAY_SUM`; `standin_count <= STANDIN_DAY_COUNT`; `standin_sum <= standin_count × STANDIN_MAX_AMOUNT`; and `standin_count <= standin_sum`, so that one is 0 exactly when the other is (VS2). [HR-S3]
- [ ] **NC-GYM-CARD-RULES-STANDIN-075** — Where the run parameter `R` is 4, when a CHECKPOINT is accepted in any stream at a clean barrier and `WORLD.last_settle_ns` (`u64` at byte 8) is a multiple of `DAY_NS` greater than `START_NS`, `AUTH.standin_sum` and `AUTH.standin_count` of every account shall be 0 (VS3). [HR-S14]
- [ ] **NC-GYM-CARD-RULES-STANDIN-076** — Where the run parameter `R` is 4 and the stream is well formed (`stand-in-design.md` §7), so that a TICK stands at every 00:00 UTC of the range, every leg stands after each TICK stamped at or before its own timestamp and before the next one, and the two legs of a request agree in timestamp and amount, when a CHECKPOINT is accepted, for each account and each UTC day `d`, the approvals with `APPROVAL.response` = 5, bit 0 of `APPROVAL.legs` set and `OPEN_NS / DAY_NS + request_s / 86,400 = d` (`APPROVAL.request_s` (`u32` at byte 8)) shall number at most `STANDIN_DAY_COUNT`, have `APPROVAL.request_amount` of at most `STANDIN_MAX_AMOUNT` each and of at most `STANDIN_DAY_SUM` in sum (VS4). [shape MC 2.2.2, HR-S3]
- [ ] **NC-GYM-CARD-RULES-STANDIN-077** — Where the run parameter `R` is 4 and the stream is well formed (`stand-in-design.md` §7), so that each request has one `AUTH_DECIDE` record, when a CHECKPOINT is accepted, each approval `approval(a, n)` with `n < window_base` and an `APPROVAL.response` other than 4 and 15 shall have a `response` of 5 or 6 if and only if the `AUTH_DECIDE` record for it is late (VS5). [MC 2.3, HR-S2]
- [ ] **NC-GYM-CARD-RULES-STANDIN-078** — Where the run parameter `R` is 4, when a CHECKPOINT is accepted in any stream (a barrier), for each APPROVAL slot, `APPROVAL.hold` (`u32` at byte 52) shall be non-zero if and only if `APPROVAL.state` (`u8` at byte 48) is 1 (`OPEN`), with, in state 1, bit 0 of `APPROVAL.legs` set, `hold` = `APPROVAL.request_amount`, and `APPROVAL.response` either 1, or 5 with bit 2 of `legs` set (V8 at `R = 4`). [HR-S12]
- [ ] **NC-GYM-CARD-RULES-STANDIN-079** — Where the run parameter `R` is 4, when a CHECKPOINT is accepted in any stream (a barrier), each APPROVAL slot with `APPROVAL.state` = 3 (`DECLINED`) shall have bit 0 of `APPROVAL.legs` set, an `APPROVAL.response` that is none of 0, 1 and 5, and `APPROVAL.posted` (`u32` at byte 56) non-zero if and only if bit 0 (`NO_APPROVAL`) of `APPROVAL.flags` is set (V10 at `R = 4`). [HR-S7]
- [ ] **NC-GYM-CARD-RULES-STANDIN-080** — Where the run parameter `R` is 4, when a CHECKPOINT is accepted in any stream (a barrier), each APPROVAL slot with bit 1 (`OVER_CLEARED`) of `APPROVAL.flags` set shall have `APPROVAL.state` = 2 (`CLEARED`), `APPROVAL.response` either 1, or 5 with bit 2 of `APPROVAL.legs` set, `APPROVAL.posted > APPROVAL.request_amount` and bit 0 (`NO_APPROVAL`) of `flags` clear (V11 at `R = 4`). [HR-S13]
- [ ] **NC-GYM-CARD-RULES-STANDIN-081** — Where the run parameter `R` is 4, when a CHECKPOINT is accepted in any stream (a barrier), the reserved bytes shall be zero: 6 to 7 and 39 to 63 of every AUTH slot, and in the other slots those that `INV-013` names for `R = 3` (V13 at `R = 4`). [HR-S6]
- [ ] **NC-GYM-CARD-RULES-STANDIN-082** — Where the run parameter `R` is 4, when a CHECKPOINT is accepted in any stream at a clean barrier, each APPROVAL slot shall have `APPROVAL.posted` non-zero if and only if bit 1 of `APPROVAL.legs` is set, and have `APPROVAL.state` = 0 (`PENDING`) together with bit 0 of `legs` set and a non-zero `APPROVAL.response` only if `response` is 5 and bit 2 of `legs` is clear (V16 at `R = 4`). [HR-S12]
- [ ] **NC-GYM-CARD-RULES-STANDIN-083** — Where the run parameter `R` is 4, when a CHECKPOINT is accepted in any stream (a barrier), the `approval_slot` values of the egress records that come from records before the barrier shall be pairwise different and form exactly the set of APPROVAL slot ids `approval(a, n)` with `APPROVAL.response` 1 or 5 together with the ids `approval(a, window_base + i)` with `window_base + i < N` whose entry `i` of `AUTH.decision_log` is 1 or 5; an entry `i` that is 1 or 5 with `window_base + i >= N` violates this invariant at the AUTH slot of `a` (V17 at `R = 4`). [HR-S7]
- [ ] **NC-GYM-CARD-RULES-STANDIN-084** — Where the run parameter `R` is 4 and every accepted `CLEARING` record of a stream stands after both an `AUTH_DECIDE` record for the same `approval_slot` that the run writes to egress and the first accepted `AUTH_RECORD` record for that slot, and its `primary_value` is not greater than that `AUTH_RECORD`'s, as in every well-formed stream, `APPROVAL.flags` of every APPROVAL slot shall be 0 at every barrier, except that it may be 1 where `APPROVAL.response` is 5. [HR-S13]
- [ ] **NC-GYM-CARD-RULES-STANDIN-085** — Where the run parameter `R` is 4, when a checker of the card year's invariants is given the bytes of one table, the run parameters and nothing else, it shall evaluate VS1 and VS2 beside the invariants that `INV-021` names for `R = 3`. [HR-S1]
- [ ] **NC-GYM-CARD-RULES-STANDIN-086** — Where the run parameter `R` is 4, if at least one accepted data record stands between a barrier and the last effective TICK before it, or between the barrier and the start of the stream when no effective TICK precedes it, or a checker is given a table without its stream and without a statement that its barrier is clean, then the checker shall not report VS3 as violated. [HR-S1]
- [ ] **NC-GYM-CARD-RULES-STANDIN-087** — Where the run parameter `R` is 1, 2 or 3, a checker of the card year's invariants shall evaluate none of VS1 to VS5 and name none of them, neither as evaluated nor as skipped, so that a non-zero byte in bytes 32 to 38 of an AUTH slot is reported as a violation of V13 (`INV-013`) alone. [HR-S1]

## The manifest at `R = 4`

"Manifest", "manifest reader" and "manifest writer" are those of `../world/world-specs.md`, and `rules_version` is the manifest's line for `R`. A manifest of rules version 4 is a manifest of rules version 3 with seven more lines at three places. The four stand-in lines are *parameter lines*, like the late fee amounts before them.

| Lines, in this order | Directly after | Value |
|---|---|---|
| `standin_timer_ms`, `standin_max_amount`, `standin_day_sum`, `standin_day_count` | `late_fee_repeat` | the four stand-in parameters |
| `records_advice` | `records_payment` | number of `ADVICE` records in `ingress.bin` |
| `advices`, `advices_beyond_range` | `payments_beyond_range` | number of advices written; number not written because their time lies at or after `END_NS` |

- [ ] **NC-GYM-CARD-RULES-STANDIN-090** — Where the rules version is 4, the card year's manifest writer shall write the lines `late_fee_first`, `late_fee_repeat`, `standin_timer_ms`, `standin_max_amount`, `standin_day_sum` and `standin_day_count`, in this order, directly after the line `payment_edge_permille`, as decimal integers. [HR-S15]
- [ ] **NC-GYM-CARD-RULES-STANDIN-091** — Where the rules version is 4, the card year's manifest writer shall write the line `records_advice`, the number of `ADVICE` records, directly after the line `records_payment`. [HR-S15]
- [ ] **NC-GYM-CARD-RULES-STANDIN-092** — Where the rules version is 4, the card year's manifest writer shall write directly after the line `payments_beyond_range` the line `advices`, the number of advices that `world::generate` wrote, and then the line `advices_beyond_range`, the number it did not write because their time lies at or after `END_NS`; a mutated or edited stream's manifest carries both from its base unchanged. [HR-S15]
- [ ] **NC-GYM-CARD-RULES-STANDIN-093** — When a manifest whose `rules_version` is 4 has the lines of a rules version 3 manifest and the seven lines of the table above, each at its place, and nothing else to refuse, the manifest reader shall accept it, whatever the order between the three stand-in limits. [HR-S15]
- [ ] **NC-GYM-CARD-RULES-STANDIN-094** — If a manifest whose `rules_version` is 4 lacks a payment setting, one of the lines `records_payment`, `payments` and `payments_beyond_range`, one of the lines `late_fee_first` and `late_fee_repeat`, or one of the seven lines of the table above, then the manifest reader shall refuse it with exit code 65, also when it has exactly the lines of rules version 1. [HR-S15]
- [ ] **NC-GYM-CARD-RULES-STANDIN-095** — If a manifest whose `rules_version` is not 4 has one of the seven lines of the table above, then the manifest reader shall refuse it with exit code 65, whatever the value of the line. [HR-S15]
- [ ] **NC-GYM-CARD-RULES-STANDIN-096** — If a manifest whose `rules_version` is 4 has a `late_fee_first` or `late_fee_repeat` above 65,535, a `standin_timer_ms` above 4,294,967,294, a `standin_max_amount` or `standin_day_sum` above 99,999,999 or a `standin_day_count` above 255, then the manifest reader shall refuse it with exit code 65. [HR-S15]
- [ ] **NC-GYM-CARD-RULES-STANDIN-097** — Where the rules version is 4, `WorldParams::lines` shall return the lines from `seed` on to `standin_day_count`, as the manifest of these parameters holds them, each with its LF. [HR-S15]
- [ ] **NC-GYM-CARD-RULES-STANDIN-098** — When `WorldParams::set_rules_version(4)` is called, it shall set the rules version to 4, give the parameters the default payment settings, late fee amounts and stand-in parameters (`STANDIN-007`, `STANDIN-008`) where they have none, keep those they have and change no other parameter. [HR-S15]

## Lines replaced at `R = 4`

| Line of `rules-specs.md` | In its place at `R = 4` |
|---|---|
| `WIRE-008` | `STANDIN-006`: accepted parameters |
| `WIRE-013` | `STANDIN-010`: recorded version |
| `WIRE-040` | `STANDIN-012`, `STANDIN-014`: payload of an authorization leg; a `CLEARING` keeps `WIRE-040` |
| `WIRE-070` | `STANDIN-020`: unknown record kinds; at `R` 1 to 3 kind 6 is one of them (`STANDIN-088`) |
| `WIRE-082` | `STANDIN-013`, `STANDIN-014`: payload bytes that must be zero |
| `WIRE-096` | `STANDIN-054`: which records reach egress; in `WIRE-092` to `WIRE-095` "approved" then means response code 1 or 5 |
| `WIRE-103` | `STANDIN-027`: AUTH bytes |
| `WIRE-109` | `STANDIN-030`: response codes |
| `WIRE-110` | `STANDIN-029`: bits of `legs` |
| `WIRE-113` | `STANDIN-031`: bytes a data record may not change |
| `WIRE-124` | `STANDIN-001`: refused versions |
| `WIRE-143` | `STANDIN-008`: defaults of the late fee amounts |
| `AUTH-011` | `STANDIN-052`: a request beyond the log |
| `AUTH-015` | `STANDIN-032`, `STANDIN-033`, `STANDIN-035`, `STANDIN-046`: which code is logged; `AUTH-018` to `AUTH-021` and `AUTH-025` to `AUTH-030` hold wherever the issuer takes the credit decision, and for a late, routed request it takes none; for one that is not routed, `STANDIN-032` gives the outcome of `AUTH-019` and `AUTH-021`, in time or late |
| `AUTH-048` | `STANDIN-059`: bytes each record kind may change |
| `SETTLE-026` | `STANDIN-064`: which codes decline |
| `SETTLE-027` | `STANDIN-065`: no hold for a decline |
| `SETTLE-057` | `STANDIN-072`: bytes a TICK may change |
| `INV-008` | `STANDIN-078`: V8 |
| `INV-010` | `STANDIN-079`: V10 |
| `INV-011` | `STANDIN-080`: V11 |
| `INV-013` | `STANDIN-081`: V13 |
| `INV-016` | `STANDIN-082`: V16 |
| `INV-017` | `STANDIN-083`: V17 |
| `INV-021` | `STANDIN-085`: what a checker evaluates from one table |
| `INV-024` | `STANDIN-084`: flags in a stream without irregular clearings |

Every other line of `rules-specs.md` holds at `R = 4` as written. Among them are some a reader might expect in the table: `WIRE-107` (log entries hold response codes), `AUTH-010` (`window_next` beyond the log), `AUTH-024` (one egress record per approval, whoever answered), `AUTH-032` (the answer does not depend on the `AUTH_RECORD`), `SETTLE-012` (a log entry of 5 or 6 becomes the `response`), `SETTLE-031` and `SETTLE-046` (a cleared or posted approval stays as it is), `INV-007`, `INV-009`, `INV-018`, `INV-023` and `INV-025` to `INV-028`.

## Lines of the other leaves at `R = 4`

These lines hold unchanged for a program that knows rules versions 1 to 3 only. For one that knows version 4 they hold as the right column says; at `rules_version` 1, 2 and 3 they do not change, but for what a call that lowers the version removes (the row of `WORLD-242`).

| Lines | At `rules_version` 4 |
|---|---|
| `WORLD-278`, `WORLD-279`, `WORLD-303`, `WORLD-244` | The payment settings and the lines `records_payment`, `payments` and `payments_beyond_range` belong to versions 2, 3 and 4: required, never refused (`STANDIN-093`, `STANDIN-094`) |
| `WORLD-358` to `WORLD-361`, `WORLD-303`, `WORLD-344` to `WORLD-346`, `WORLD-349`, `WORLD-364` | The lines `late_fee_first` and `late_fee_repeat` belong to versions 3 and 4: required, never refused (`STANDIN-090`, `STANDIN-093`, `STANDIN-094`, `STANDIN-096`) |
| `WORLD-280` | A manifest with `rules_version = 4` and the lines of version 1 is refused (`STANDIN-094`); the line holds for a `rules_version` other than 1 to 4 |
| `WORLD-219` | `STANDIN-097` |
| `WORLD-242`, `WORLD-341`, `WORLD-343`, `WORLD-304` | `set_rules_version` to 1, 2 or 3 also removes the stand-in parameters; `set_rules_version(4)` is `STANDIN-098`; `Rules::of` returns for 4 the default payment settings, late fee amounts and stand-in parameters |
| `WORLD-113`, `WORLD-121`, `WORLD-128`, `WORLD-191`, `WORLD-223`, `WORLD-225` | The known kinds are 1 to 6; an `ADVICE` is a message of one leg, counted in `records_advice`; the payload bytes that must be zero are those of `STANDIN-013` and `STANDIN-014` |
| `WORLD-150`, `WORLD-194`, `WORLD-281` to `WORLD-286`, `WORLD-289` | What holds of payments at versions 2 and 3 holds at 4 |
| `WORLD-085`, `WORLD-088`, `WORLD-132`, `WORLD-243`, `WORLD-305`, `WORLD-312`, `WORLD-313`, `ENGINE-RUN-036`, `ENGINE-RUN-144` to `ENGINE-RUN-146`, `ENGINE-RUN-148`, `PROOF-575`, `PROOF-577`, `PROOF-597`, `PROOF-646`, `PROOF-666` | The known rules versions are 1, 2, 3 and 4 |

The other lines of those leaves that stop at version 3 are the ones a version 4 of each leaf has to extend; no line here speaks for them.
