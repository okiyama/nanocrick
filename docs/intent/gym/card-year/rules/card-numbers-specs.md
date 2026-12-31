# rules — EARS Specs for Card Numbers Resolved in Front of the Engine (`NC-GYM-CARD-RULES-NUMBER`)

Design: `card-numbers-design.md`. Worked examples: `card-numbers-examples.md`. Markers and the paragraphs *Who is bound*, *Words*, *Notation* and *Tables outside the rules* are those of `rules-specs.md`, and `WIRE-…`, `AUTH-…`, `INV-…`, `FRONT-…`, `TOKEN-…`, `ENTRY-…` and `NUMBER-…` abbreviate ids of `NC-GYM-CARD-RULES`. These are the lines of rules version 21.

**Who is bound.** The pipeline and the oracle satisfy these lines, except `NUMBER-008` and `NUMBER-026`, which bind the encoder, and `NUMBER-044` to `NUMBER-047`, which bind the invariant checker. The bytes of the *number file* (`NUMBER-030` to `NUMBER-036`) are a requirement on what stands in `numbers.bin` at a barrier and on what the oracle gives for it. When the file is written, made durable, cut and refused is in `../engine/engine-specs.md`.

**The resolved record.** Where `R` is 21 or higher, a line of any leaf that speaks of an `AUTH_DECIDE` or `AUTH_RECORD` record, or of the input record that such a leg is, speaks of its *resolved record* by `NUMBER-018` to `NUMBER-021`. A line that means the record in the input says *as it comes*. Every record of another kind is its own resolved record.

**Words**

| Word | Meaning |
|---|---|
| *number* | an integer of 16 digits by `NUMBER-005`, of class 0, 1, 2 or 3 |
| *carries a number* | in a line of `TOKEN`, `STANDIN` or `ENTRY`: of a leg whose `secondary_value` is a number of class 1, 2 or 3. A leg with a number of class 0 carries none there, and is a request *by the card itself* |
| *place* | an account slot and a class. An *issue* or *end* of `TOKEN` speaks of the place that `domain_id` and the class of the number give, whatever its eight drawn digits |
| *creation* | an accepted `ACCOUNT_OPEN` or `CREDENTIAL` record, an end included |
| *to settle*, *to bind* | `NUMBER-012`, `NUMBER-013` |
| *twin* | `NUMBER-027` |
| *before* | of two records: at a lower index of the input |

## NUMBER: parameters and versions

- [ ] **NC-GYM-CARD-RULES-NUMBER-001** — When the run parameter `R` is 21 and the other run parameters are ones that the card year accepts with `R = 20`, the card year shall accept the run parameters.
- [ ] **NC-GYM-CARD-RULES-NUMBER-002** — If the run parameter `R` is 21 and the card year refuses the other run parameters with `R = 20`, then the card year shall refuse the run parameters under the name that it gives there.
- [ ] **NC-GYM-CARD-RULES-NUMBER-003** — Where the run parameter `R` is 21 or higher, the card year shall have the slot kinds, the slot addresses, the `slot_count` and the bytes of each slot kind that it has at `R = 20` for equal run parameters.
- [ ] **NC-GYM-CARD-RULES-NUMBER-004** — When a stream is run with `R = 21`, and the stream that has the twin of every resolved record in its place is run with `R = 20` and equal other run parameters, `RUN_TAG` included, the card year shall produce the same bytes in every slot at every barrier, dead letters with the same record bytes 45 to 47 in the same order, and egress records in the same order that are equal in every byte but 32 to 39, 40 to 43 and 88 to 95.

## NUMBER: the number

- [ ] **NC-GYM-CARD-RULES-NUMBER-005** — Where the run parameter `R` is 21 or higher, the card year shall take as a number of class `c` (0 to 3) and issuer `i` every integer `9 × 10^15 + c × 10^14 + i × 10^9 + d × 10 + k` with `d` in `0 ..= 99,999,999` and `k` the check digit of `TOKEN-006`, and no other integer.
- [ ] **NC-GYM-CARD-RULES-NUMBER-006** — Where the run parameter `R` is 21 or higher, the card year shall take the integers 9000001482139077, 9100001705518346, 9200001166204955 and 9300001933071421 as numbers of issuer 1 and of the classes 0, 1, 2 and 3.
- [ ] **NC-GYM-CARD-RULES-NUMBER-007** — Where the run parameter `R` is 21 or higher, if an `ACCOUNT_OPEN` record (`category_code = 1`) passes every host check and its `secondary_value` (`u64` at record byte 32) is not a number of class 0 and issuer `1 + (domain_id − 1) mod I`, then the card year shall dead-letter it with `dlq_reason = 11` and `dlq_op_index = 0`.
- [ ] **NC-GYM-CARD-RULES-NUMBER-008** — The card year shall encode with run parameters `A = 2`, `I = 4` and `R = 21` the `ACCOUNT_OPEN` of account 0 with a limit of 100,000 cents, cycle day 15 and the number 9000001482139077, `sequence_id` 2,100, `timestamp_ns` 1,830,294,000,000,000,000 (2027-12-31T23:00:00Z), `status_flag = 0x01` and `record_flags = 0x01`, as record bytes 0 to 64 `34080000 00000000 00608718 b2826619 01000000 010001a0 a0860100 00000000 c5255223 74f91f00 728c8c7c 01000000 00000000 00000000 00000000 00000000 0f` followed by zeros, with `record_crc32` `0x7C8C8C72`.
- [ ] **NC-GYM-CARD-RULES-NUMBER-009** — Where the run parameter `R` is 21 or higher, when an `ACCOUNT_OPEN` record meets the conditions of `WIRE-083` except that its `secondary_value` (`u64` at record byte 32) is a number of class 0 and of the issuer of `NUMBER-007`, the card year shall accept it and not dead-letter it, whatever the eight digits `d` are and whether or not an earlier record carried the number.
- [ ] **NC-GYM-CARD-RULES-NUMBER-010** — Where the run parameter `R` is 21 or higher, if a `CREDENTIAL` record (`category_code = 12`) passes every host check and its `domain_id` (`u32` at record byte 16) is not an AUTH slot (`1 ..= A`), or its `secondary_value` (`u64` at record byte 32) is not a number of class 1, 2 or 3 and of issuer `1 + (domain_id − 1) mod I`, then the card year shall dead-letter it with `dlq_reason = 11` and `dlq_op_index = 0`.
- [ ] **NC-GYM-CARD-RULES-NUMBER-011** — Where the run parameter `R` is 21 or higher, if a data record (`status_flag = 0x01`) passes every host check, has a `category_code` (`u16` at record byte 20) other than 1, 2, 3 and 12 and a `secondary_value` (`u64` at record byte 32) other than 0, then the card year shall dead-letter it with `dlq_reason = 11` and `dlq_op_index = 0`.

## NUMBER: the list

- [ ] **NC-GYM-CARD-RULES-NUMBER-012** — Where the run parameter `R` is 21 or higher, when a creation comes for a place that no creation before it was for, the card year shall settle that place with it, for the rest of the run.
- [ ] **NC-GYM-CARD-RULES-NUMBER-013** — Where the run parameter `R` is 21 or higher, when an `ACCOUNT_OPEN`, or a `CREDENTIAL` with `action` (`u8` at record byte 64) 1, settles a place, and its number is not bound, the card year shall bind the number to the account slot of the place for the rest of the run.
- [ ] **NC-GYM-CARD-RULES-NUMBER-014** — Where the run parameter `R` is 21 or higher, when an `ACCOUNT_OPEN`, or a `CREDENTIAL` with `action` 1, settles a place, and its number is bound by a record before it, the card year shall leave the number bound to the account slot that it has.
- [ ] **NC-GYM-CARD-RULES-NUMBER-015** — Where the run parameter `R` is 21 or higher, when a `CREDENTIAL` with `action` 2 settles a place, the card year shall bind no number by it.
- [ ] **NC-GYM-CARD-RULES-NUMBER-016** — Where the run parameter `R` is 21 or higher, when a record is dead-lettered, is a creation for a place that is settled, is of another kind than `ACCOUNT_OPEN` and `CREDENTIAL`, or stands behind an accepted END_OF_STREAM, the card year shall settle no place and bind no number by it.
- [ ] **NC-GYM-CARD-RULES-NUMBER-017** — Where the run parameter `R` is 21 or higher, the card year shall resolve a record by the numbers that the records before it bound, all of them and no others, whatever batches the records are handled in and wherever the run was stopped and resumed.

## NUMBER: the request

- [ ] **NC-GYM-CARD-RULES-NUMBER-018** — Where the run parameter `R` is 21 or higher, when an `AUTH_DECIDE` or `AUTH_RECORD` record as it comes passes every host check, has bit 0 (`CRC_PRESENT`) of `record_flags` set, `domain_id` (`u32` at record byte 16) 0, `account_slot` (`u32` at record byte 64) 0, an `approval_slot` (`u32` at record byte 68) `n` below `N` and as `secondary_value` (`u64` at record byte 32) a number that is bound to the account slot `s`, the card year shall take as its resolved record the same record with `account_slot = s`, `approval_slot = approval(s − 1, n)`, `domain_id` equal to `account_slot` for an `AUTH_DECIDE` and to `approval_slot` for an `AUTH_RECORD`, and `record_crc32` (`u32` at record byte 40) computed over the changed record.
- [ ] **NC-GYM-CARD-RULES-NUMBER-019** — Where the run parameter `R` is 21 or higher, if an `AUTH_DECIDE` or `AUTH_RECORD` record as it comes passes every host check, has bit 0 of `record_flags` set and a `domain_id` (`u32` at record byte 16) other than 0, then the card year shall take as its resolved record the same record with `domain_id` 0 and `record_crc32` computed over the changed record.
- [ ] **NC-GYM-CARD-RULES-NUMBER-020** — Where the run parameter `R` is 21 or higher, when neither `NUMBER-018` nor `NUMBER-019` applies to an `AUTH_DECIDE` or `AUTH_RECORD` record as it comes, the card year shall take the record itself as its resolved record.
- [ ] **NC-GYM-CARD-RULES-NUMBER-021** — Where the run parameter `R` is 21 or higher, when a record stands behind an accepted END_OF_STREAM, the card year shall take the record itself as its resolved record.
- [ ] **NC-GYM-CARD-RULES-NUMBER-022** — Where the run parameter `R` is 21 or higher, if an `AUTH_DECIDE` or `AUTH_RECORD` record as it comes stands before every accepted END_OF_STREAM, passes every host check and `NUMBER-018` does not apply to it, then the card year shall dead-letter its resolved record with `dlq_reason = 11` and `dlq_op_index = 0`.
- [ ] **NC-GYM-CARD-RULES-NUMBER-023** — Where the run parameter `R` is 21 or higher, when the resolved record of an `AUTH_DECIDE` or `AUTH_RECORD` is one by `NUMBER-018`, meets the conditions of `FRONT-011` but for its `secondary_value` (`u64` at record byte 32) and has the result 1 (proven) or 2 (claimed) by `FRONT-019` and `FRONT-020`, the card year shall accept it and not dead-letter it, whatever state its number has on the account.
- [ ] **NC-GYM-CARD-RULES-NUMBER-050** — Where the run parameter `R` is 21 or higher, if the resolved record of an `AUTH_DECIDE` or `AUTH_RECORD` is one by `NUMBER-018` and has the result 3 (refused) by `FRONT-021`, then the card year shall dead-letter that resolved record with `dlq_reason = 11` and `dlq_op_index = 0`, whatever its `issuer` (`u16` at record byte 78), its `answer_ms` (`u32` at record byte 80), the state of its number and any slot hold, and change no byte of any slot.
- [ ] **NC-GYM-CARD-RULES-NUMBER-024** — Where the run parameter `R` is 21 or higher, when the card year emits an approved `AUTH_DECIDE`, it shall write the account slot and the approval slot of the resolved record and the `secondary_value` of the record as it comes.
- [ ] **NC-GYM-CARD-RULES-NUMBER-025** — Where the run parameter `R` is 21 or higher, the card year shall compute the evidence value of an authorization leg (`FRONT-012`) from the resolved record.
- [ ] **NC-GYM-CARD-RULES-NUMBER-026** — The card year shall encode with run parameters `A = 2`, `N = 20`, `C = 1`, `I = 4` and `R = 21` the `AUTH_DECIDE` of account 0 for request 3 with 15,000 cents and the number 9000001482139077, presented contactless with the correct evidence value, `sequence_id` 2,101, `timestamp_ns` 1,830,331,800,000,000,000 (2028-01-01T09:30:00Z), merchant 77, category 5411, issuer 1, `answer_ms` 0, `status_flag = 0x01` and `record_flags = 0x01`, as record bytes 0 to 95 `35080000 00000000 00f01918 13a56619 00000000 020001a0 983a0000 00000000 c5255223 74f91f00 4380511d 01000000 00000000 00000000 00000000 00000000 00000000 03000000 4d000000 23150100 00000000 02010000 d9173a0f 23918589` followed by zeros, with `record_crc32` `0x1D518043`; and its resolved record, when the number is bound to account slot 1, with `domain_id` 1, `account_slot` 1, `approval_slot` 10 and `record_crc32` `0x8966785B`.

## NUMBER: what follows for the account

- [ ] **NC-GYM-CARD-RULES-NUMBER-027** — Where the run parameter `R` is 21 or higher, the card year shall take as the *twin* of an `ACCOUNT_OPEN` whose number `NUMBER-007` does not refuse the record with `secondary_value` 0; of a `CREDENTIAL` whose slot and number `NUMBER-010` does not refuse the record with the number of `TOKEN-005` for account `domain_id − 1` and the class of the number it carries; of an authorization leg to which `NUMBER-018` applies the resolved record with that number for account `account_slot − 1`, or 0 where its own number has class 0, and with an evidence value that is present, correct or wrong as its own is; each with its `record_crc32` computed anew, and whether or not another rule refuses it; of any other record that is dead-lettered, any record that is dead-lettered with the same `dlq_reason` and `dlq_op_index`; and of every record beside these the record itself.
- [ ] **NC-GYM-CARD-RULES-NUMBER-028** — Where the run parameter `R` is 21 or higher, when the card year applies an accepted record, it shall change the bytes of its slot, and emit or not emit, as at `R = 20` for its twin on a table with the same bytes.
- [ ] **NC-GYM-CARD-RULES-NUMBER-029** — Where the run parameter `R` is 21 or higher, when an accepted `ACCOUNT_OPEN` or `CREDENTIAL` comes for a place that is settled, or with a number that is bound, the card year shall apply it by `NUMBER-028` as it applies any other, so that a second issue changes nothing, an end with another number of the class ends the place, and an issue whose number stays with another account leaves its own word active.

## NUMBER: the number file

- [ ] **NC-GYM-CARD-RULES-NUMBER-030** — Where the run parameter `R` is 21 or higher, the card year shall lay out an entry of the number file as these 32 bytes, little-endian: the number of the creation (`u64` at byte 0), the account slot (`u32` at byte 8), the class (`u8` at byte 12), 1 when the creation bound its number and 0 when it did not (`u8` at byte 13), zero (bytes 14 and 15), the index of the creation in the input, counted from 0 over all records (`u64` at byte 16), the checksum of `NUMBER-031` (`u32` at byte 24) and zero (bytes 28 to 31).
- [ ] **NC-GYM-CARD-RULES-NUMBER-031** — Where the run parameter `R` is 21 or higher, the card year shall take as the checksum of the entry at place `k` of the number file, counted from 0, the CRC-32/ISO-HDLC of 40 bytes: `RUN_TAG` as `u64`, `k` as `u64`, and bytes 0 to 23 of the entry.
- [ ] **NC-GYM-CARD-RULES-NUMBER-032** — Where the run parameter `R` is 21 or higher, the card year shall commit at a barrier as the number file exactly one entry for each place that a creation before the barrier settled, in the order of the input.
- [ ] **NC-GYM-CARD-RULES-NUMBER-033** — Where the run parameter `R` is 21 or higher, the card year shall enter no other record into the number file, an authorization leg with an unknown number included, so that the file never has more than `4 × A` entries.
- [ ] **NC-GYM-CARD-RULES-NUMBER-034** — When the record of `NUMBER-008` is record 0 of a stream with `RUN_TAG` 1, the card year shall enter it as the bytes `c5255223 74f91f00 01000000 00010000 00000000 00000000 48f992f7 00000000`.
- [ ] **NC-GYM-CARD-RULES-NUMBER-035** — Where the run parameter `R` is 21 or higher, the card year shall rebuild from the committed entries of the number file alone, in their order, the settled places and the bound numbers with their account slots.
- [ ] **NC-GYM-CARD-RULES-NUMBER-036** — Where the run parameter `R` is 20 or lower, the card year shall keep no list of numbers and have no number file.

## NUMBER: invariants

- [ ] **NC-GYM-CARD-RULES-NUMBER-037** — Where the run parameter `R` is 21 or higher, the committed number file shall at every barrier have a length that is a multiple of 32 and at most `128 × A`, and only entries with zero in their zero bytes, 0 or 1 at byte 13, the checksum of `NUMBER-031`, an account slot in `1 ..= A`, a number of the class at byte 12 and of the issuer of that account, and a record index above that of the entry before and below the index of the CHECKPOINT; no two for one place; and no two with one number and 1 at byte 13 (VN1).
- [ ] **NC-GYM-CARD-RULES-NUMBER-038** — Where the run parameter `R` is 21 or higher, at every barrier and for every account the committed number file shall have an entry of class 0 exactly when `AUTH.status` (`u8` at byte 0) is 1, one of class 1, 2 or 3 exactly when bits 3 and 4 of `token_1`, `token_2` or `card_word` (`u32` at bytes 48, 52 and 60) are not 0, and 0 at byte 13 of such an entry when bits 0 to 2 of that word are 0 (VN2).
- [ ] **NC-GYM-CARD-RULES-NUMBER-039** — Where the run parameter `R` is 21 or higher, the committed number file shall at every barrier equal the entries that `NUMBER-012` to `NUMBER-016`, `NUMBER-030` and `NUMBER-031` give for the records of the input before that barrier (VN3).
- [ ] **NC-GYM-CARD-RULES-NUMBER-040** — Where the run parameter `R` is 21 or higher, at every barrier each committed egress record shall carry a number that the committed number file binds to the account slot that the record names, and an `approval_slot` of that account (VN4).
- [ ] **NC-GYM-CARD-RULES-NUMBER-041** — Where the run parameter `R` is 21 or higher, a committed dead letter of an authorization leg with `dlq_reason` 11 and bit 0 of `record_flags` set shall have a `domain_id` other than 0 exactly when `NUMBER-018` applies to the record as it came (VN5).
- [ ] **NC-GYM-CARD-RULES-NUMBER-042** — Where the run parameter `R` is 21 or higher, an authorization leg that is no dead letter shall be one to which `NUMBER-018` applied (VN5).
- [ ] **NC-GYM-CARD-RULES-NUMBER-043** — Where the run parameter `R` is 21 or higher, from one barrier to a later one of the same run the committed length of the number file shall not fall, nor the file at the first be anything but the beginning of the file at the second (VN6).

- [ ] **NC-GYM-CARD-RULES-NUMBER-048** — Where the run parameter `R` is 21 or higher, an accepted `ACCOUNT_OPEN` or `CREDENTIAL` before a barrier shall be one that neither `NUMBER-007` nor `NUMBER-010` refuses, and one that is a committed dead letter with `dlq_reason` 11 one that one of these two refuses or whose twin the card year dead-letters at `R = 20` (VN5).
- [ ] **NC-GYM-CARD-RULES-NUMBER-049** — Where the run parameter `R` is 21 or higher, a committed dead letter of an authorization leg with a `dlq_reason` other than 11 shall equal the record as it came in every byte but 45 to 47, and one with `dlq_reason` 11 pass every host check as it came and equal it in every byte but 16 to 19, 40 to 43, 45 to 47 and 64 to 71 (VN5).

## NUMBER: the checker

- [ ] **NC-GYM-CARD-RULES-NUMBER-044** — Where the run parameter `R` is 21 or higher, when a checker of the card year's invariants is given the bytes of one table and the run parameters, and nothing else, it shall name VN1 to VN6 as skipped beside what `ENTRY-054` names as skipped, and evaluate, when it is given the committed number file as well, VN1 and VN2, with the egress VN4, with the ingress VN3 and VN5, and with an earlier number file VN6.
- [ ] **NC-GYM-CARD-RULES-NUMBER-045** — Where the run parameter `R` is 20 or lower, a checker of the card year's invariants shall evaluate none of VN1 to VN6 and name none of them, neither as evaluated nor as skipped.
- [ ] **NC-GYM-CARD-RULES-NUMBER-046** — When a checker of the card year's invariants finds one of VN1, VN3 and VN6 violated, it shall report the place `k` of the first entry concerned, for VN2 the AUTH slot of the account, for VN4 the place of the egress record, and for VN5 the index of the record in the input.
- [ ] **NC-GYM-CARD-RULES-NUMBER-047** — Where the run parameter `R` is 21 or higher, when a checker of the card year's invariants evaluates with the ingress an invariant of a lower version that speaks of an authorization leg, it shall read the resolved record, take for the number of a class of an account every number of that class on a leg whose resolved record names the account, and take a leg with a number of class 0 for a request by the card itself.

## Lines that end at version 20

A line of another file that ends at `R` = 20 is replaced by the lines named beside it. Every other line that holds at version 20 holds at version 21 as well, with the words above. Where such a line cites a line of this table, as `TOKEN-019` cites `TOKEN-013` and `TOKEN-080` cites `TOKEN-009`, it means the counterpart at version 21.

| Line | Its counterpart where `R` is 21 or higher |
|---|---|
| `TOKEN-005`, `TOKEN-007` | `NUMBER-005`, `NUMBER-006` |
| `TOKEN-008` | `NUMBER-018` to `NUMBER-022` |
| `TOKEN-009` | `NUMBER-023` |
| `TOKEN-010` | `NUMBER-007`, `NUMBER-011` |
| `TOKEN-013` | `NUMBER-010` |
| `TOKEN-045` | `NUMBER-028` |
| `ENTRY-003` | `NUMBER-003`, `NUMBER-004` |
| `NC-GYM-CARD-ENGINE-OPS-222`, `-352` | `NC-GYM-CARD-ENGINE-OPS-453`, `-451` |
| `NC-GYM-CARD-ENGINE-SETTLE-078` | `NC-GYM-CARD-ENGINE-SETTLE-321`, `-322` |
| `NC-GYM-CARD-ENGINE-RUN-069`, `-129` | `NC-GYM-CARD-ENGINE-RUN-523` |
| `NC-GYM-CARD-ENGINE-RUN-121` | `NC-GYM-CARD-ENGINE-RUN-522` |

`WIRE-083` holds at version 21 for every kind but `ACCOUNT_OPEN`, whose counterpart is `NUMBER-009`.
