Provisional: built on the draft's recommended option. Julian has not ruled.

# mid-year rule — EARS Specs (`NC-GYM-CARD-RULES`, version 4)

Design: `mid-year-rule-design.md`. Base: `rules-specs.md`, whose introduction (who is bound, words, notation) applies here. Markers: `[x]` implemented, `[ ]` active gap, `[D]` deferred. The source of each line stands in brackets at its end; the house rules are those of the design, §10.

**Numbering.** Lines continue the numbers of `rules-specs.md` in its facets. `SWITCH` is a facet of its own: what holds when the rules version changes inside a run, and what a comparison must show.

**Who is bound.** The lines of `WIRE`, `AUTH`, `SETTLE` and `STMT` bind the pipeline and the oracle, except `WIRE-158`, which binds the encoder. `INV-044` and `INV-045` bind the invariant checker. `SWITCH-001` to `SWITCH-008` bind the pipeline; a model that can start from a table can be held to them too. `SWITCH-009` to `SWITCH-011` bind the program that offers changed runs, `SWITCH-012` to `SWITCH-018` the one that compares and reports them.

**Words.** A *request limit* is a value of `AUTH.request_limit` other than 0. An *early barrier* is an accepted CHECKPOINT before which no `LIMIT_SET` record stands that is accepted with `R = 4`. The *throughout run* applies the whole stream with `R = 4`. A *changed run* applies the records up to and including the CHECKPOINT `E` with `R = 3`, and those after it with `R = 4` to the table committed at `E`; its other run parameters, `RUN_TAG` included, are the same in both parts and those of the throughout run, and the second part continues the first one's outputs and its last accepted epoch.

## Lines of `rules-specs.md` at `R = 4`

Every line of `rules-specs.md` holds at `R = 4` as it is written, with "`R` is 2 or higher" and "`R` is 3 or higher" including 4, except these:

| Line | At `R = 4` it reads |
|---|---|
| `WIRE-008`, `WIRE-013`, `WIRE-124` | the versions are 1, 2, 3 and 4; the fee amounts are in range where `R` is 3 or 4 |
| `WIRE-143` | also for `R = 4`: a manifest made without a fee amount states 3,000 or 4,100 |
| `WIRE-070` | the kinds that are known are 1 to 6 |
| `WIRE-103` | bytes 40 to 45 of AUTH are the fields of `WIRE-159`; reserved are 6 to 7, 32 to 39 and 46 to 63 |
| `WIRE-109` | the codes include 5 (`WIRE-160`) |
| `WIRE-113` | an accepted `LIMIT_SET` or `AUTH_DECIDE` may change bytes 40 to 45 of the AUTH slot it addresses, as `AUTH-055` to `AUTH-063` state, and no other byte among 32 to 63 |
| `AUTH-008`, `AUTH-011`, `AUTH-013` | the bytes that stay unchanged do not include 42 to 45, which the limit test may write |
| `AUTH-015` | the codes written are 1, 2, 3, 4 and 5 |
| `AUTH-019`, `AUTH-021` | the codes named are 2, 3, 4 and 5 |
| `AUTH-027`, `AUTH-028` | they apply to a request that the limit test takes as within the limit |
| `AUTH-048` | for an `AUTH_DECIDE`, also bytes 42 to 45; for a `LIMIT_SET`, bytes 40 to 41 |
| `SETTLE-026`, `SETTLE-027` | code 5 is one that streams produce; the outcome is the one stated |
| `SETTLE-057` | among the bytes of AUTH slots a step may change are 42 to 43 |
| `INV-013` | the reserved bytes of AUTH are 6 to 7, 32 to 39 and 46 to 63 |

## WIRE: version 4

- [ ] **NC-GYM-CARD-RULES-WIRE-148** — The card year shall accept the value 4 for the run parameter `R`, with the ranges `WIRE-008` gives for `R = 3` for every other run parameter, `LATE_FEE_FIRST` and `LATE_FEE_REPEAT` included. (house rule HR-43)
- [ ] **NC-GYM-CARD-RULES-WIRE-149** — When two runs of one stream have the same run parameters, `RUN_TAG` included, except that `R` is 3 in one and 4 in the other, and the run with `R = 4` accepts no record with `category_code` (`u16` at record byte 20) 6, the card year shall produce equal egress, equal dead letters and equal slots at every barrier. (house rule HR-38)
- [ ] **NC-GYM-CARD-RULES-WIRE-150** — Where the run parameter `R` is 4 or higher, when two streams differ only in that one has `LIMIT_SET` records, all accepted, which the other lacks, and in the run of the stream that has them no `AUTH_DECIDE` record is given response code 5, the card year shall produce equal egress, equal dead letters and equal slots at corresponding barriers, except bytes 40 to 45 of AUTH slots. (house rule HR-37)

## WIRE: the record `LIMIT_SET`

- [ ] **NC-GYM-CARD-RULES-WIRE-151** — Where the run parameter `R` is 4 or higher, the card year shall treat a data record with `category_code = 6` as a `LIMIT_SET`, whose `domain_id` is the AUTH slot of the limited account and whose `primary_value` (`i64` at record byte 24) is the request limit, a number of requests. (house rule HR-43)
- [ ] **NC-GYM-CARD-RULES-WIRE-152** — Where the run parameter `R` is 4 or higher, the card year shall read the payload of a `LIMIT_SET` record as 64 bytes that must be zero (record bytes 64 to 127). (house rule HR-43)
- [ ] **NC-GYM-CARD-RULES-WIRE-153** — Where the run parameter `R` is 4 or higher, if a `LIMIT_SET` record (`status_flag = 0x01`, `category_code = 6`) passes every host check and its `domain_id` (`u32` at record byte 16) is not an AUTH slot (`1 ..= A`), then the card year shall dead-letter it with `dlq_reason = 11` and `dlq_op_index = 0`. (house rule HR-43)
- [ ] **NC-GYM-CARD-RULES-WIRE-154** — Where the run parameter `R` is 4 or higher, if a `LIMIT_SET` record (`status_flag = 0x01`, `category_code = 6`) passes every host check and its `primary_value` (`i64` at record byte 24), read as signed, is less than 1 or greater than 65,535, then the card year shall dead-letter it with `dlq_reason = 11` and `dlq_op_index = 0`. (house rule HR-37)
- [ ] **NC-GYM-CARD-RULES-WIRE-155** — Where the run parameter `R` is 4 or higher, if a `LIMIT_SET` record (`status_flag = 0x01`, `category_code = 6`) passes every host check and a byte among its record bytes 64 to 127 is not zero, then the card year shall dead-letter it with `dlq_reason = 11` and `dlq_op_index = 0`. (house rule HR-43)
- [ ] **NC-GYM-CARD-RULES-WIRE-156** — Where the run parameter `R` is 4 or higher, when a `LIMIT_SET` record passes every host check, has bit 0 (`CRC_PRESENT`) of `record_flags` set, `OPEN_NS <= timestamp_ns < END_NS`, an AUTH slot (`1 ..= A`) as `domain_id`, `1 <= primary_value <= 65,535`, `secondary_value = 0` and zero in record bytes 64 to 127, the card year shall accept it and not dead-letter it, whatever any slot holds, also when the account is not open or already has a request limit. (house rule HR-38)
- [ ] **NC-GYM-CARD-RULES-WIRE-157** — Where the run parameter `R` is 1, 2 or 3, if a data record (`status_flag = 0x01`) passes every host check and has `category_code` (`u16` at record byte 20) 6, then the card year shall dead-letter it with `dlq_reason = 11` and `dlq_op_index = 0`. (house rule HR-43; `WIRE-070` says the same)
- [ ] **NC-GYM-CARD-RULES-WIRE-158** — The card year shall encode with run parameters `A = 2` and `R = 4` the `LIMIT_SET` of account 0 (AUTH slot 1) with request limit 2, `sequence_id` 12, `timestamp_ns` 1,833,526,800,000,000,000 (2028-02-07T09:00:00Z), `status_flag = 0x01`, `layout_id = 0xA0` and `record_flags = 0x01` (`CRC_PRESENT`), as the record bytes `0c0000000000000000a02800e9fe7119 01000000060001a00200000000000000 0000000000000000c9f7d75101000000` followed by 80 zero bytes, with `record_crc32 = 0x51D7F7C9`. (house rule HR-43)

## WIRE: slots and codes

- [ ] **NC-GYM-CARD-RULES-WIRE-159** — Where the run parameter `R` is 4 or higher, the card year shall lay out bytes 40 to 47 of an AUTH slot as `AUTH.request_limit` (`u16` at byte 40), `AUTH.cycle_requests` (`u16` at byte 42), `AUTH.limit_next` (`u16` at byte 44) and reserved bytes 46 to 47. (house rule HR-37)
- [ ] **NC-GYM-CARD-RULES-WIRE-160** — Where the run parameter `R` is 4 or higher, the card year shall encode the response code `DECLINED_LIMIT` as 5 in `APPROVAL.response` (`u8` at byte 49) and in entries of `AUTH.decision_log` (`u64` at byte 16). (house rule HR-41)
- [ ] **NC-GYM-CARD-RULES-WIRE-161** — Where the run parameter `R` is 4 or higher, when a data record is accepted, the card year shall change no byte among bytes 40 to 47 of any LEDGER, APPROVAL, STATEMENT or WORLD slot. (house rule HR-37)

## AUTH: setting the limit

- [ ] **NC-GYM-CARD-RULES-AUTH-055** — When an accepted `LIMIT_SET` record (`category_code = 6`, run parameter `R` >= 4) is addressed to an AUTH slot whose `AUTH.request_limit` (`u16` at byte 40) is 0, the card year shall set `request_limit` to the record's `primary_value`, whatever the slot's `AUTH.status` (`u8` at byte 0). (house rule HR-38)
- [ ] **NC-GYM-CARD-RULES-AUTH-056** — When an accepted `LIMIT_SET` record (`category_code = 6`, run parameter `R` >= 4) is addressed to an AUTH slot whose `AUTH.request_limit` (`u16` at byte 40) is 0, the card year shall change no byte of the slot other than bytes 40 to 41. (house rule HR-38)
- [ ] **NC-GYM-CARD-RULES-AUTH-057** — When an accepted `LIMIT_SET` record (`category_code = 6`, run parameter `R` >= 4) is addressed to an AUTH slot whose `AUTH.request_limit` (`u16` at byte 40) is not 0, whatever the record's `primary_value`, the card year shall leave every byte of the slot unchanged. (house rule HR-38)
- [ ] **NC-GYM-CARD-RULES-AUTH-058** — When an accepted `LIMIT_SET` record (`category_code = 6`, run parameter `R` >= 4) is applied, the card year shall write nothing to egress for it. (house rule HR-38)

## AUTH: the limit test

- [ ] **NC-GYM-CARD-RULES-AUTH-059** — Where the run parameter `R` is 4 or higher, the card year shall make the limit test of `AUTH-060` to `AUTH-063` on every accepted `AUTH_DECIDE` record, with the values the claimed bytes (40 to 45 of the AUTH slot) have before the record, whichever of the cases of `AUTH-008` to `AUTH-021` then applies to it: `n` below `window_base`, `n − window_base >= 16`, a log entry that is taken, or a decision. (house rule HR-39)
- [ ] **NC-GYM-CARD-RULES-AUTH-060** — When an accepted `AUTH_DECIDE` record (`category_code = 2`, run parameter `R` >= 4) for request number `n` finds `AUTH.request_limit` (`u16` at byte 40) equal to 0, the card year shall change none of the bytes 40 to 47 of the slot and take the request as within the limit. (house rule HR-37)
- [ ] **NC-GYM-CARD-RULES-AUTH-061** — When an accepted `AUTH_DECIDE` record (`category_code = 2`, run parameter `R` >= 4) for request number `n` finds `AUTH.request_limit` (`u16` at byte 40) not 0 and `n < limit_next` (`AUTH.limit_next` (`u16` at byte 44)), the card year shall change none of the bytes 40 to 47 of the slot and take the request as refused by the limit, also when `cycle_requests` is below `request_limit`. (house rule HR-40)
- [ ] **NC-GYM-CARD-RULES-AUTH-062** — When an accepted `AUTH_DECIDE` record (`category_code = 2`, run parameter `R` >= 4) for request number `n` finds `AUTH.request_limit` (`u16` at byte 40) not 0, `n >= limit_next` (`AUTH.limit_next` (`u16` at byte 44)) and `cycle_requests < request_limit` (`AUTH.cycle_requests` (`u16` at byte 42)), the card year shall add 1 to `cycle_requests`, set `limit_next` to `n + 1` and take the request as within the limit. (house rule HR-39)
- [ ] **NC-GYM-CARD-RULES-AUTH-063** — When an accepted `AUTH_DECIDE` record (`category_code = 2`, run parameter `R` >= 4) for request number `n` finds `AUTH.request_limit` (`u16` at byte 40) not 0, `n >= limit_next` (`AUTH.limit_next` (`u16` at byte 44)) and `cycle_requests = request_limit` (`AUTH.cycle_requests` (`u16` at byte 42)), the card year shall set `limit_next` to `n + 1`, leave `cycle_requests` unchanged and take the request as refused by the limit. (house rule HR-37)
- [ ] **NC-GYM-CARD-RULES-AUTH-064** — Where the run parameter `R` is 4 or higher, the card year shall give the limit test the same result and the same writes whatever the `primary_value`, `issuer`, `merchant` and `mcc` of the `AUTH_DECIDE` record and whatever bytes 0 to 39 and 48 to 63 of the slot hold. (house rule HR-39)
- [ ] **NC-GYM-CARD-RULES-AUTH-065** — When an accepted `AUTH_DECIDE` record (run parameter `R` >= 4) that the limit test takes as within the limit is then given response code 2, 3 or 4, or no code, the card year shall leave the addition to `AUTH.cycle_requests` (`u16` at byte 42) standing. (house rule HR-39)

## AUTH: the decision with a limit

- [ ] **NC-GYM-CARD-RULES-AUTH-066** — When the card year (run parameter `R` >= 4) takes the credit decision on an `AUTH_DECIDE` record that the limit test refuses, whose `issuer` (`u16` at record byte 78) equals `1 + (a mod I)` and whose account has `AUTH.status` (`u8` at byte 0) 1, it shall give response code 5 (`DECLINED_LIMIT`), also when the amount exceeds `open_to_buy − holds_window`. (house rule HR-41)
- [ ] **NC-GYM-CARD-RULES-AUTH-067** — When the card year (run parameter `R` >= 4) takes the credit decision on an `AUTH_DECIDE` record that the limit test refuses and whose `issuer` differs from `1 + (a mod I)`, it shall give response code 4 (`DECLINED_NO_ROUTE`). (house rule HR-41)
- [ ] **NC-GYM-CARD-RULES-AUTH-068** — When the card year (run parameter `R` >= 4) takes the credit decision on an `AUTH_DECIDE` record that the limit test refuses, whose `issuer` equals `1 + (a mod I)` and whose account has `AUTH.status` (`u8` at byte 0) 0, it shall give response code 3 (`DECLINED_NOT_OPEN`). (house rule HR-41)
- [ ] **NC-GYM-CARD-RULES-AUTH-069** — When the card year (run parameter `R` >= 4) takes the credit decision on an `AUTH_DECIDE` record that the limit test takes as within the limit, it shall give the response code of `AUTH-025` to `AUTH-028`. (house rule HR-41)
- [ ] **NC-GYM-CARD-RULES-AUTH-070** — When an `AUTH_DECIDE` record is given response code 5, the card year shall write 5 into its log entry and set `AUTH.window_next` (`u16` at byte 4) as `AUTH-015` to `AUTH-017` say for the other codes, leave `AUTH.holds_window` (`u32` at byte 28) unchanged and write nothing to egress. (house rule HR-41)

## SETTLE: refused requests

- [ ] **NC-GYM-CARD-RULES-SETTLE-092** — Where the run parameter `R` is 4 or higher, when the window close of an effective TICK finds log entry `n − window_base` equal to 5, the card year shall set `APPROVAL.response` (`u8` at byte 49) of `approval(a, n)` to 5, as `SETTLE-012` says for every entry that is not 0. (house rule HR-41)
- [ ] **NC-GYM-CARD-RULES-SETTLE-093** — Where the run parameter `R` is 4 or higher, when the settlement step of an effective TICK reaches an approval with `APPROVAL.state` (`u8` at byte 48) 0, bit 0 of `APPROVAL.legs` set and `APPROVAL.response` 5, the card year shall set `state` to 3 (`DECLINED`) and create no hold, as `SETTLE-026` and `SETTLE-027` say for the codes 2 to 15. (house rule HR-41)
- [ ] **NC-GYM-CARD-RULES-SETTLE-094** — Where the run parameter `R` is 4 or higher, when an effective TICK is applied, the card year shall change none of the bytes 40 to 47 of an AUTH slot except as `STMT-102` states for an account whose cycle the step closes. (house rule HR-42)
- [ ] **NC-GYM-CARD-RULES-SETTLE-095** — Where the run parameter `R` is 4 or higher, when an accepted TICK is ignored, the card year shall change none of the bytes 40 to 47 of any AUTH slot. (house rule HR-42)

## STMT: the count and the cycle

- [ ] **NC-GYM-CARD-RULES-STMT-102** — Where the run parameter `R` is 4 or higher, when a cycle closes for account `a` (`STMT-005`), the card year shall set `AUTH.cycle_requests` (`u16` at byte 42) of `auth(a)` to 0, whether or not the account has a request limit. (house rule HR-42; the cycle is that of 12 CFR 1026.2(a)(4))
- [ ] **NC-GYM-CARD-RULES-STMT-103** — Where the run parameter `R` is 4 or higher, when a cycle closes for account `a` (`STMT-005`), the card year shall leave `AUTH.request_limit` (`u16` at byte 40) and `AUTH.limit_next` (`u16` at byte 44) unchanged. (house rule HR-42)
- [ ] **NC-GYM-CARD-RULES-STMT-104** — Where the run parameter `R` is 4 or higher, the card year shall count an `AUTH_DECIDE` record that stands before the effective TICK whose step closes a cycle of its account for the cycle that this step closes, and one that stands after it for the next cycle, whatever the record's `timestamp_ns`. (house rule HR-42)
- [ ] **NC-GYM-CARD-RULES-STMT-105** — Where the run parameter `R` is 4 or higher, the card year shall write no request limit, no count and no number of refused requests into a STATEMENT slot. (house rule HR-37)

## INV: invariants V26 to V30

`INV-039` to `INV-043` are V26 to V30 of `mid-year-rule-design.md` §6, in that order. Each is one predicate.

- [ ] **NC-GYM-CARD-RULES-INV-039** — Where the run parameter `R` is 4 or higher, when a CHECKPOINT is accepted in any stream (a barrier), for each account `a`, if `AUTH.request_limit` (`u16` at byte 40) is 0, then `AUTH.cycle_requests` (`u16` at byte 42) and `AUTH.limit_next` (`u16` at byte 44) shall be 0. (house rule HR-37)
- [ ] **NC-GYM-CARD-RULES-INV-040** — Where the run parameter `R` is 4 or higher, when a CHECKPOINT is accepted in any stream (a barrier), for each account `a`, `AUTH.cycle_requests` (`u16` at byte 42) shall be at most `AUTH.request_limit` (`u16` at byte 40) and at most `AUTH.limit_next` (`u16` at byte 44), and `limit_next` shall be at most `AUTH.window_next` (`u16` at byte 4). (house rule HR-37)
- [ ] **NC-GYM-CARD-RULES-INV-041** — Where the run parameter `R` is 4 or higher, when a CHECKPOINT is accepted in any stream (a barrier), for each account `a`, for each request number `n < N` with `APPROVAL.response` (`u8` at byte 49) of `approval(a, n)` equal to 5, and for each `n = window_base + i` whose entry `i` (`0 <= i <= 15`) of `AUTH.decision_log` (`u64` at byte 16) is 5, `AUTH.request_limit` (`u16` at byte 40) shall not be 0, `AUTH.status` (`u8` at byte 0) shall be 1 and `n` shall be less than `AUTH.limit_next` (`u16` at byte 44). (house rule HR-41)
- [ ] **NC-GYM-CARD-RULES-INV-042** — Where the run parameter `R` is 4 or higher, when a CHECKPOINT is accepted in any stream (a barrier), for each account `a`, and each earlier barrier of the stream, `AUTH.request_limit` (`u16` at byte 40) shall equal its earlier value if that was not 0, `AUTH.limit_next` (`u16` at byte 44) shall be at least its earlier value, and, if `LEDGER.cycles_closed` (`u16` at byte 24) equals its earlier value, `AUTH.cycle_requests` (`u16` at byte 42) shall be at least its earlier value. (house rules HR-38, HR-42)
- [ ] **NC-GYM-CARD-RULES-INV-043** — Where the run parameter `R` is 4 or higher, when a CHECKPOINT is accepted in any stream (a barrier), for each account `a`, with the accepted `AUTH_DECIDE` records of the account that stand after its first accepted `LIMIT_SET` record and before the barrier, and a *counting* one among them being one whose request number is greater than that of each of them before it, `AUTH.limit_next` (`u16` at byte 44) shall be 1 more than the greatest request number among them, or 0 when there are none, and `AUTH.cycle_requests` (`u16` at byte 42) shall be the lesser of `request_limit` and the number of counting ones after the last effective TICK whose step closed a cycle of the account, or of all counting ones when no step has. (house rules HR-39, HR-42)
- [ ] **NC-GYM-CARD-RULES-INV-044** — When a checker of the card year's invariants is given one table and the run parameters, with `R` 4 or higher, and nothing else, it shall evaluate V26 to V28 (`INV-039` to `INV-041`) beside those `INV-021` names; V29 (`INV-042`) needs also an earlier table, and V30 (`INV-043`) the ingress before the barrier. (house rule HR-37)
- [ ] **NC-GYM-CARD-RULES-INV-045** — Where the run parameter `R` is 1, 2 or 3, a checker of the card year's invariants shall evaluate none of V26 to V30 and name none of them, so that a non-zero byte in bytes 40 to 47 of an AUTH slot is reported as a violation of V13 (`INV-013`) alone. (house rule HR-44)

## SWITCH: a change of version inside a run

- [ ] **NC-GYM-CARD-RULES-SWITCH-001** — At every early barrier of a stream, the card year shall have produced the same table, the same egress and the same dead letters with `R = 3` as with `R = 4`, the other run parameters being equal. (house rule HR-44)
- [ ] **NC-GYM-CARD-RULES-SWITCH-002** — At every early barrier of a stream, the card year shall hold 0 in bytes 40 to 47 of every AUTH slot, whether the records before it were applied with `R = 3` or with `R = 4`. (house rule HR-44)
- [ ] **NC-GYM-CARD-RULES-SWITCH-003** — When a changed run changes its version at an early barrier `E`, the card year shall produce the table of the throughout run at every barrier, byte for byte. (house rule HR-44)
- [ ] **NC-GYM-CARD-RULES-SWITCH-004** — When a changed run changes its version at an early barrier `E`, the card year shall produce the whole egress and the whole dead letters of the throughout run, byte for byte. (house rule HR-44)
- [ ] **NC-GYM-CARD-RULES-SWITCH-005** — When a changed run changes its version at an early barrier that is not clean, the card year shall meet `SWITCH-003` and `SWITCH-004` as at a clean one, so that a window whose first records were applied with `R = 3` is settled with `R = 4`. (house rule HR-44)
- [ ] **NC-GYM-CARD-RULES-SWITCH-006** — When a run changes its version several times between 3 and 4, each time at a barrier, and applies no record after the first accepted `LIMIT_SET` with `R = 3`, that record included, the card year shall produce the tables, the egress and the dead letters of the throughout run. (house rule HR-44)
- [ ] **NC-GYM-CARD-RULES-SWITCH-007** — When either part of a changed run is stopped at any point and resumed, with the version of that part, from a table the run committed, the card year shall produce the tables at every barrier after the point of resumption, the egress and the dead letters of the throughout run. (house rule HR-44)
- [ ] **NC-GYM-CARD-RULES-SWITCH-008** — When a changed run begins its second part, the card year shall change no byte of the table committed at `E` before it applies the next record. (house rule HR-44)
- [ ] **NC-GYM-CARD-RULES-SWITCH-009** — If a program is asked to apply records of a stream whose run parameter `R` is 4 with `R = 3` and is given no barrier at which to stop, then it shall refuse, apply no record and change no file of the run. (house rule HR-44)
- [ ] **NC-GYM-CARD-RULES-SWITCH-010** — If a program is asked to apply records of a stream whose run parameter `R` is 4 with `R = 3` up to an epoch that is not the `sequence_id` of an accepted CHECKPOINT of the stream, then it shall refuse, apply no record and change no file of the run. (house rule HR-44)
- [ ] **NC-GYM-CARD-RULES-SWITCH-011** — If a program is asked to apply records of a stream whose run parameter `R` is 4 with `R = 3` up to a CHECKPOINT before which a data record (`status_flag = 0x01`) with `category_code` 6 stands, accepted or not, then it shall refuse, apply no record and change no file of the run. (house rule HR-44)

## SWITCH: the comparison

- [ ] **NC-GYM-CARD-RULES-SWITCH-012** — When a changed run is compared with the throughout run, the comparison shall cover every byte of the table at every barrier and every byte of egress and of the dead letters, and leave none out. (house rule HR-44)
- [ ] **NC-GYM-CARD-RULES-SWITCH-013** — When a comparison of changed runs is reported as passed, the throughout run it uses shall have been compared with the independent oracle at every barrier and found equal. (house rule HR-44)
- [ ] **NC-GYM-CARD-RULES-SWITCH-014** — When a comparison of changed runs is reported as passed, at least one changed run in it shall have been killed after a barrier at which an account has `cycle_requests > 0`, resumed from that barrier, and then have refused a request of that account with code 5 in the same cycle. (house rule HR-44)
- [ ] **NC-GYM-CARD-RULES-SWITCH-015** — When a comparison of changed runs is reported as passed, at least one `E` in it shall be a barrier that is not clean, at which an account has an entry `APPROVED` in its `decision_log` and `holds_window` above 0. (house rule HR-44)
- [ ] **NC-GYM-CARD-RULES-SWITCH-016** — When a comparison of changed runs is reported as passed, at least one `E` in it shall be a barrier at which a hold is open that a later clearing releases, and at which an account has `past_due = 1` and `cycle_late_fee` above 0. (house rule HR-44)
- [ ] **NC-GYM-CARD-RULES-SWITCH-017** — If one of the runs N1 to N5 of `mid-year-rule-design.md` §8.1 equals the throughout run, then the comparison of changed runs over that stream shall be reported as failed. (house rule HR-44)
- [ ] **NC-GYM-CARD-RULES-SWITCH-018** — When a changed run is reported, the report shall name for each life the version it applied, the epoch it resumed from and the index of the first record it applied. (house rule HR-44)

## Worked example

The examples stand in `mid-year-rule-examples.md`. They follow from the lines above and those of `rules-specs.md`, and add no requirement.
