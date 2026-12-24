---
parent: card-year
prefix: NC-GYM-CARD-RULES
---

# rules — Card Year Payment Rules (`NC-GYM-CARD-RULES`)

Parent: `docs/intent/gym/card-year/card-year-design.md`
Depends on: `NC-CORE-ABI` (envelope, control records, host validation, CRC; restated in §3 so that this document can be read alone)
Specs: `rules-specs.md`
Targets: `gym/card-year/src/wire/` (codecs, id plan, constants), `gym/card-year/oracle/` (independent model)

## 1. Context and Design Philosophy

This leaf says what the card year computes: which records exist, what every byte of every record and slot means, and what each record does to the state. It says nothing about how an engine finds the work or schedules it. Two programs are written from it, the nanocrick pipeline (`../engine/engine-design.md`) and an oracle that shares no code with it, and they must agree on every byte. The oracle's behaviour is this leaf's; its interface is fixed by `../proof/proof-design.md` §9.1.

- **Every stream has one outcome.** Any sequence of 128-byte records is a valid input. The rules state the outcome of malformed, repeated, late, orphaned and misaddressed records as exactly as that of ordinary ones. Nothing here assumes a well-formed stream (§9).
- **A record reaches one slot.** At intake a record reads and writes only the slot it is addressed to. Everything that joins two slots happens at settlement.
- **Provisional at intake, authoritative at settlement.** Intake keeps per-window figures so that a decision can be made at once. Settlement replaces them with figures derived from the approvals themselves.
- **Published source first, house rule otherwise.** A number that no published source fixes is a named value of §11, the card year's own.

The scope is the first slice: authorization, one final presentment per approval, and a statement per cycle. §12 lists the areas that follow and the bytes held for them.

The rules version is `1`. It changes whenever a layout, constant or rule here changes the outcome of any stream.

### 1.1 Terms

| Term | Meaning |
|---|---|
| Message | One business event: an account opening, an authorization request, a clearing |
| Leg | One 128-byte data record of a message, addressed to one slot. An authorization request has two legs, the others one |
| Intake | What happens to a leg when it is read, in stream order, using its own slot only |
| Effective TICK | A TICK record that passes the test of §6.1. Any other accepted TICK is *ignored* |
| Settlement step | The work done at an effective TICK, over the whole table (§6) |
| Accepted | Of a control record: it passes §3.3. Of a data record: it passes §3.3 and §3.4, whether or not it then changes a slot |
| Window | The accepted data records between two consecutive effective TICKs, before the first one, or after the last one. Position in the stream decides a record's window, never its timestamp |
| Approval | The slot that follows one authorization request from request to end, whether it was approved or declined |
| Hold | The amount an open approval reserves on its account |
| Open-to-buy | Credit limit minus posted balance minus holds |
| Decision log | Sixteen 4-bit entries on the account: the response codes given in the current window |

"Slot `x`.`field`" names a field of §4. All integers are little-endian. `i64`, `u32` and so on give width and signedness. Bit 0 is the least significant. The range `a ..= b` includes `b`; the byte range `a..b` of a slot or payload excludes `b`.

## 2. Run Parameters, Time, Money, Identifiers

### 2.1 Run parameters

A run has these parameters. They are fixed for its life, and both programs receive them beside the stream. A program given a value outside the accepted range *refuses the run*: it applies no record, and writes or changes no byte of egress, of the dead letters or of any table. Exit statuses are the engine leaf's.

| Name | Meaning | Accepted | Slice default |
|---|---|---|---|
| `A` | number of accounts, numbered `0 ..= A − 1` | from 1, bounded by the id plan | 1,000 |
| `START_DAY` | first day of the range, in days since 1970-01-01 | `1 ..= 60,000` | 21,184 (2028-01-01) |
| `DAYS` | days in the range | `1 ..= 3,660` | 31 |
| `N` | approvals per account: how many authorization requests an account can make in the run | `1 ..= 65,535` | 256 |
| `I` | number of issuers, numbered `1 ..= I` | `1 ..= 65,535` | 4 |
| `RUN_TAG` | identifies the run; derived from its manifest (`../engine/engine-design.md` §5.2) | any `u64` but 0 | — |

`C`, the statement slots per account, is derived: the number of calendar months that contain at least one day of the range (1 for the slice, 12 for a calendar year).

`RUN_TAG` has no default: it is given for every run, and a run without one is refused. It is copied into the WORLD slot (§6.1) and influences nothing else.

### 2.2 Time

- A **timestamp** is a `u64` count of nanoseconds since 1970-01-01T00:00:00Z. All time is virtual and is read from records. Every day has 86,400 seconds. There are no time zones and no leap seconds.
- `DAY_NS = 86,400,000,000,000`. The **day** of a timestamp is `ts / DAY_NS`, an *epoch day*. Calendar dates are proleptic Gregorian; `dom(d)` is the day of the month, 1 to 31, of epoch day `d`.
- `START_NS = START_DAY × DAY_NS`, `END_NS = (START_DAY + DAYS) × DAY_NS`, and `OPEN_NS = START_NS − DAY_NS`. The day before the range exists so that accounts can be opened before the first purchase.
- A **stored second** (fields named `…_s`) is `(ts − OPEN_NS) / 1,000,000,000`, truncated, as a `u32`.
- At **intake**, "now" is the leg's own timestamp. It is recorded and never compared with another record's.
- At **settlement**, "now" is the timestamp `S` of the effective TICK. No rule reads the TICK's `sequence_id`.

### 2.3 Money

- Money is a whole number of cents of one currency, the US dollar.
- `MAX_AMOUNT = 99,999,999` cents. Every amount and credit limit on a data record lies in `1 ..= MAX_AMOUNT`, or the leg is rejected before it changes anything (§3.4).
- Arithmetic wraps in two's complement and division truncates toward zero, as everywhere in the repository, but no sum of money and no count kept for an account can reach a wrap. An account posts at most `N` clearings, so its balance and its holds stay below `65,535 × 10^8 < 2^43`. At most 16 requests are approved per account and window, so a window's holds stay below `1.6 × 10^9 < 2^32`. The two counts of TICKs in the WORLD slot are the exception: a stream has no greatest number of TICKs, so they count modulo `2^32` (§4.2). Wrapping applies to what is stored in a field. Comparisons and range bounds are exact, with every sum and difference in them, such as `window_base + 16` and `open_to_buy − holds_window`: they are computed in a width that cannot overflow.

### 2.4 Identifiers and the id plan

One table of `slot_count` slots holds every entity. The kind of a slot follows from its id alone; no slot stores its kind.

| Kind | Slot ids | Slot of |
|---|---|---|
| WORLD | `0` | the run |
| AUTH | `auth(a) = 1 + a` | account `a`, real-time side |
| LEDGER | `ledger(a) = 1 + A + a` | account `a`, books |
| STATEMENT | `statement(a, c) = 1 + 2A + a × C + c` | account `a`, cycle `c` in `0 ..= C − 1` |
| APPROVAL | `approval(a, n) = 1 + 2A + A × C + a × N + n` | account `a`, request number `n` in `0 ..= N − 1` |

`slot_count = 1 + A × (2 + C + N)`, computed without overflow, must be at most `2^32 − 1`. Parameters that exceed it are refused like a value out of range.

An approval's slot id therefore names its account and its place among that account's requests: for an APPROVAL slot `h`, `a = (h − approval(0,0)) / N` and `n = (h − approval(0,0)) mod N`.

Account `a` is held by issuer `1 + (a mod I)`.

## 3. Records

### 3.1 Envelope

Every record is 128 bytes.

| Off | Type | Field | Data record | Control record |
|---|---|---|---|---|
| 0 | u64 | `sequence_id` | message number; no rule reads it | TICK: tick number; CHECKPOINT: epoch; END_OF_STREAM: 0 |
| 8 | u64 | `timestamp_ns` | event time | virtual time |
| 16 | u32 | `domain_id` | the addressed slot | 0 |
| 20 | u16 | `category_code` | record kind (§3.2) | 0 |
| 22 | u8 | `status_flag` | `0x01` | TICK `0xFC`, END_OF_STREAM `0xFE`, CHECKPOINT `0xFF` |
| 23 | u8 | `layout_id` | `0xA0` | 0 |
| 24 | i64 | `primary_value` | amount or credit limit | 0 |
| 32 | u64 | `secondary_value` | 0 | 0 |
| 40 | u32 | `record_crc32` | CRC | CRC |
| 44 | u8 | `record_flags` | `0x01` (`CRC_PRESENT`) | `0x01` |
| 45 | u8 | `dlq_op_index` | 0 | 0 |
| 46 | u16 | `dlq_reason` | 0 | 0 |
| 48 | 16 × u8 | `op_scratch` | 0 | 0 |
| 64 | 64 × u8 | `payload` | §3.2 | 0 |

`record_crc32` is CRC-32/ISO-HDLC (polynomial `0x04C11DB7` processed bit-reflected, that is, with the reflected constant `0xEDB88320`; initial value and final XOR `0xFFFFFFFF`; `0xCBF43926` for the nine ASCII bytes `123456789`; the CRC of zlib) over all 128 bytes with bytes 40 to 43 taken as zero.

The two right-hand columns of the table are what a producer writes. §3.3 and §3.4 alone decide acceptance: they check neither the `timestamp_ns` of a control record, nor the `sequence_id` of a TICK, an END_OF_STREAM or a data record.

### 3.2 Data records

| `category_code` | Kind | Addressed to | `primary_value` | Corresponds to |
|---|---|---|---|---|
| 1 | `ACCOUNT_OPEN` | AUTH | credit limit | the issuer's own event |
| 2 | `AUTH_DECIDE` | AUTH | requested amount | the account's part of an ATICA `AuthorisationInitiation` (cain.001) |
| 3 | `AUTH_RECORD` | APPROVAL | requested amount | the approval's part of the same message |
| 4 | `CLEARING` | APPROVAL | final amount | ATICA `FinancialInitiation` (cain.003) |

An authorization request is one `AUTH_DECIDE` leg and one `AUTH_RECORD` leg, in that order. The message names are correspondences, not claims of conformance (§13).

**Payload of `ACCOUNT_OPEN`.** Byte 0: `cycle_day`, `u8`. Bytes 1 to 63: zero.

**Payload of `AUTH_DECIDE`, `AUTH_RECORD` and `CLEARING`.**

| Payload off | Type | Field | Meaning |
|---|---|---|---|
| 0 | u32 | `account_slot` | `auth(a)` of the account |
| 4 | u32 | `approval_slot` | `approval(a, n)` of the request |
| 8 | u32 | `merchant` | merchant number; carried, not interpreted |
| 12 | u16 | `mcc` | merchant category code; carried, not interpreted |
| 14 | u16 | `issuer` | issuer the message is routed to; read only on `AUTH_DECIDE` |
| 16 | 48 × u8 | — | zero |

### 3.3 Acceptance: host checks

Records are read in stream order. For each, the first failing check below sends it to the dead letters with that reason and `dlq_op_index = 0xFF`, and it has no other effect: a rejected CHECKPOINT is no barrier and does not count as the last accepted one, and a rejected TICK is neither effective nor ignored. These are the checks of `abi-design.md` §5.

| Order | Check fails when | Reason |
|---|---|---|
| 1 | `record_flags` bit 0 is set and the CRC does not match | 4 |
| 2 | `status_flag` is `0x02` / is `0xEE` / is none of `0x01`, `0x02`, `0xEE`, `0xFC`, `0xFE`, `0xFF` | 3 / 1 / 2 |
| 3 | `record_flags` bits 1 to 7, `dlq_op_index`, `dlq_reason` or any `op_scratch` byte is not zero | 5 |
| 4 (control) | `layout_id`, `domain_id`, `category_code`, `primary_value`, `secondary_value` or a payload byte is not zero | 10 |
| 5 (CHECKPOINT) | `sequence_id` is not greater than that of the last accepted CHECKPOINT (0 before the first) | 9 |
| 6 (data) | `layout_id` is neither `1 ..= 5` nor `0xA0` | 6 |
| 7 (data) | `layout_id` is not `0xA0` | 7 |
| 8 (data) | `domain_id >= slot_count` | 8 |

A control record that passes is accepted: a TICK acts as §6 says, a CHECKPOINT commits the table as it stands and changes no slot, and END_OF_STREAM ends the run. Only an accepted CHECKPOINT commits a table; neither END_OF_STREAM nor the end of the input does. Nothing after an accepted END_OF_STREAM is applied. A stream without one ends at its last complete record. When 1 to 127 bytes follow that record, they are not a record: every complete record is applied, no byte of the partial one affects egress, the dead letters or a slot, and the run does not end as complete, because the program that reads the input fails. A program that knows the length of its input may refuse it before the first record instead. A control record without `CRC_PRESENT` passes check 1.

### 3.4 Acceptance: application checks

A data record that passes §3.3 is dead-lettered with reason 11 and `dlq_op_index = 0`, before any slot changes, unless all of these hold:

1. `CRC_PRESENT` is set.
2. `OPEN_NS <= timestamp_ns < END_NS`.
3. `category_code` is 1, 2, 3 or 4.
4. `domain_id` is a slot of the kind §3.2 names for that record kind.
5. `1 <= primary_value <= MAX_AMOUNT`, and `secondary_value = 0`.
6. For `ACCOUNT_OPEN`: `1 <= cycle_day <= 28`.
7. For the other kinds: `account_slot` is an AUTH slot, `approval_slot` is an APPROVAL slot, and both name the same account `a`.
8. For `AUTH_DECIDE`: `domain_id = account_slot`. For `AUTH_RECORD` and `CLEARING`: `domain_id = approval_slot`.
9. Every payload byte §3.2 lists as zero is zero.

All failures share reason 11, so their order cannot be observed. A leg that passes is *well addressed*: its account, request number and slot agree.

### 3.5 Output records

- **Dead letters.** The input record byte for byte, except byte 45 (`dlq_op_index`) and bytes 46 to 47 (`dlq_reason`). The CRC is not recomputed.
- **Egress.** An approved `AUTH_DECIDE` leg (§5.2), byte for byte, except `status_flag = 0x02` and `record_crc32` recomputed over the changed record.

Each of the two outputs is a sequence of 128-byte records in stream order, with nothing before, between or after them. No other record is written anywhere. A table is `slot_count × 64` bytes in slot order; how a table is kept in files is the engine's affair.

### 3.6 Known-answer record

`A = 1,000`, `C = 1`, `N = 256`, `I = 4`. `AUTH_DECIDE` for account 41, request number 7, 12,345 cents, message 1,008, at 2028-01-01T09:30:00Z (`1,830,331,800,000,000,000`), merchant 77, category 5411, issuer 2. Account slot 42, approval slot 13,504.

```
f00300000000000000f0191813a56619
2a000000020001a03930000000000000
000000000000000068c01b9801000000
00000000000000000000000000000000
2a000000c03400004d00000023150200
00000000000000000000000000000000   (three times)
```

`record_crc32 = 0x981BC068`. As an egress record its status is `0x02` and its CRC `0x09C70499`.

## 4. Slots

Every slot is 64 bytes and starts as zeros. **Reserved bytes are zero at all times.** The column "By" says when a field is written: *I* at intake, *S* at settlement. No other bit of `legs` and `flags` than those named is ever set.

### 4.1 Zones

AUTH and APPROVAL are the only kinds a record can address. They share one zoning, so that a writer at intake owns the same bytes in both:

| Bytes | Zone | Written at intake by |
|---|---|---|
| `0..32` | issuer | the issuer's decision and record keeping |
| `32..40` | network | nothing in the slice; held for stand-in |
| `40..48` | slack | nothing; held for a rule added to a running year |
| `48..64` | settlement | nothing |

WORLD, LEDGER and STATEMENT are written at settlement only, in any byte.

### 4.2 WORLD

| Off | Type | Field | By | Meaning |
|---|---|---|---|---|
| 0 | u64 | `run_tag` | S | `RUN_TAG`, from the first accepted TICK on |
| 8 | u64 | `last_settle_ns` | S | timestamp of the last effective TICK; 0 before the first |
| 16 | u32 | `windows_settled` | S | effective TICKs so far, modulo `2^32` |
| 20 | u32 | `days_closed` | S | days closed so far |
| 24 | u32 | `ticks_ignored` | S | accepted TICKs that were not effective, modulo `2^32` |
| 28 | u32 | `recon_breaks` | S | account windows whose provisional holds did not match the approvals (§6.2) |
| 32 | 32 × u8 | reserved | — | |

### 4.3 AUTH

| Off | Type | Field | By | Meaning |
|---|---|---|---|---|
| 0 | u8 | `status` | I | 0 not open, 1 open |
| 1 | u8 | `cycle_day` | I | day of the month on which the cycle closes, 1 to 28 |
| 2 | u16 | `window_base` | S | request number of decision log entry 0; every lower number is decided for good |
| 4 | u16 | `window_next` | I | one more than the highest request number offered, never below `window_base` |
| 6 | 2 × u8 | reserved | — | |
| 8 | i64 | `open_to_buy` | I, S | credit limit minus posted balance minus confirmed holds, as each settlement step leaves it; an opening adds the limit (§5.1) |
| 16 | u64 | `decision_log` | I, S | entry `i` in bits `4i ..= 4i + 3`: 0 or the response code of request `window_base + i` |
| 24 | u32 | `credit_limit` | I | cents |
| 28 | u32 | `holds_window` | I, S | sum of the amounts approved in this window |
| 32 | 8 × u8 | reserved (network) | — | |
| 40 | 8 × u8 | reserved (slack) | — | |
| 48 | 16 × u8 | reserved | — | |

### 4.4 LEDGER

| Off | Type | Field | By | Meaning |
|---|---|---|---|---|
| 0 | i64 | `posted_balance` | S | what the account owes |
| 8 | i64 | `confirmed_holds` | S | sum of the holds of the account's open approvals |
| 16 | i64 | `cycle_purchases` | S | purchases posted since the last cycle close |
| 24 | u16 | `cycles_closed` | S | statements cut so far; index of the current cycle |
| 26 | u16 | `cycle_purchase_count` | S | number of postings in `cycle_purchases` |
| 28 | 36 × u8 | reserved | — | |

### 4.5 STATEMENT

Written once, when the cycle closes, and never changed.

| Off | Type | Field | By | Meaning |
|---|---|---|---|---|
| 0 | i64 | `previous_balance` | S | new balance of the cycle before; 0 for the first |
| 8 | i64 | `purchases` | S | purchases posted in the cycle |
| 16 | i64 | `new_balance` | S | balance at the close |
| 24 | u32 | `closing_day` | S | epoch day, the last day of the cycle |
| 28 | u32 | `cut_day` | S | epoch day of the settlement step that cut the statement; the statement counts as delivered on it |
| 32 | u32 | `due_day` | S | epoch day on which payment is due |
| 36 | u16 | `purchase_count` | S | postings in `purchases` |
| 38 | u16 | `cycle_index` | S | `c` |
| 40 | u8 | `status` | S | 1 once cut |
| 41 | 23 × u8 | reserved | — | |

### 4.6 APPROVAL

| Off | Type | Field | By | Meaning |
|---|---|---|---|---|
| 0 | u8 | `legs` | I | bit 0: `AUTH_RECORD` received; bit 1: `CLEARING` received |
| 1 | u8 | reserved | — | |
| 2 | u16 | `mcc` | I | from `AUTH_RECORD` |
| 4 | u32 | `request_amount` | I | from `AUTH_RECORD` |
| 8 | u32 | `request_s` | I | stored second of `AUTH_RECORD` |
| 12 | u32 | `merchant` | I | from `AUTH_RECORD` |
| 16 | u32 | `clearing_amount` | I | from `CLEARING` |
| 20 | u32 | `clearing_s` | I | stored second of `CLEARING` |
| 24 | 8 × u8 | reserved (issuer) | — | |
| 32 | 8 × u8 | reserved (network) | — | |
| 40 | 8 × u8 | reserved (slack) | — | |
| 48 | u8 | `state` | S | below |
| 49 | u8 | `response` | S | response code (§5.3); 0 until the request's window closes |
| 50 | u8 | `flags` | S | bit 0 `NO_APPROVAL`: posted without a confirmed approval; bit 1 `OVER_CLEARED`: posted above the approved amount |
| 51 | u8 | reserved | — | |
| 52 | u32 | `hold` | S | cents held; not zero only while `OPEN` |
| 56 | u32 | `posted` | S | cents posted to the ledger; 0 means not posted |
| 60 | u32 | `settled_s` | S | stored second of the step that last changed `state` or `posted` |

| `state` | Name | Meaning |
|---|---|---|
| 0 | `PENDING` | no outcome yet: a leg or the decision is missing |
| 1 | `OPEN` | approved, holding `request_amount` |
| 2 | `CLEARED` | posted; final |
| 3 | `DECLINED` | declined; final |

The only transitions are `PENDING` to any other state and `OPEN` to `CLEARED`.

## 5. Intake

Each accepted data record is applied to its slot at once, in stream order. The outcome of a leg is *emitted* (written to egress) or *dropped* (no output). A dropped leg may still have changed its slot. Each table covers every state of the slot.

### 5.1 `ACCOUNT_OPEN` on AUTH slot of account `a`

| Slot | Written | Outcome |
|---|---|---|
| `status = 0` | `status = 1`, `cycle_day`, `credit_limit = primary_value`, `open_to_buy = open_to_buy + primary_value`. No other field changes | dropped |
| `status = 1` (repeated opening, whatever its values) | nothing | dropped |

Before an opening, `open_to_buy` is 0, or minus the clearings already posted to the account (§6.3). Adding the limit keeps them, so the first decision after an opening already takes them into account.

### 5.2 `AUTH_DECIDE` on AUTH slot of account `a`

Let `n` be the request number of `approval_slot`, `x` the amount, and `i = n − window_base`. The first row that applies decides:

| Case | Written | Outcome |
|---|---|---|
| `n < window_base`: late, or repeated in a later window | nothing | dropped |
| `i >= 16`: beyond the decision log | `window_next = max(window_next, n + 1)` | dropped |
| log entry `i` is not 0: repeated within the window | nothing | dropped |
| otherwise | log entry `i` = code of §5.3; `window_next = max(window_next, n + 1)`; when the code is `APPROVED`, `holds_window += x` | emitted when `APPROVED`, else dropped |

The cases apply to an account that is not open as well.

At most one leg is ever emitted per approval: a second one finds its log entry taken or its number below `window_base`.

### 5.3 The credit decision and the response codes

The first test that fails gives the code:

| Order | Test | Code if it fails |
|---|---|---|
| 1 | `issuer = 1 + (a mod I)` | 4 `DECLINED_NO_ROUTE` |
| 2 | `status = 1` | 3 `DECLINED_NOT_OPEN` |
| 3 | `x <= open_to_buy − holds_window`, computed exactly (§2.3) | 2 `DECLINED_FUNDS` |
| — | all pass | 1 `APPROVED` |

`open_to_buy` may be negative. An amount equal to what is left is approved. There is no over-limit tolerance and no partial approval.

Code 15, `UNLOGGED`, is never written to the log. Settlement gives it to a request that its window passed over without a log entry (§6.2): the request was beyond the log's sixteen entries, or its `AUTH_DECIDE` leg had not arrived. It counts as declined. Codes 5 to 14 are reserved.

### 5.4 `AUTH_RECORD` on APPROVAL slot

| Slot | Written | Outcome |
|---|---|---|
| `legs` bit 0 clear, whatever `state`, `response` and bit 1 | `legs` bit 0 set, `mcc`, `request_amount`, `request_s`, `merchant` | dropped |
| `legs` bit 0 set | nothing | dropped |

### 5.5 `CLEARING` on APPROVAL slot

| Slot | Written | Outcome |
|---|---|---|
| `legs` bit 1 clear, whatever `state`, `response` and bit 0 | `legs` bit 1 set, `clearing_amount`, `clearing_s` | dropped |
| `legs` bit 1 set (a second presentment, whatever its amount) | nothing | dropped |

A clearing is never judged at intake. Settlement decides what it means.

## 6. Settlement

### 6.1 What a TICK does

At an accepted TICK with timestamp `S`:

1. `WORLD.run_tag = RUN_TAG`.
2. The TICK is **effective** when `START_NS <= S <= END_NS` and `S > WORLD.last_settle_ns`. Otherwise `WORLD.ticks_ignored += 1` and nothing else happens: the window stays open.
3. An effective TICK performs, in this order and over the whole table:
   1. for every account in ascending order, the window close (§6.2), then the approvals (§6.3);
   2. for every closed day in ascending order, the cycle closes (§6.4);
   3. for every account, `AUTH.open_to_buy = credit_limit − posted_balance − confirmed_holds`;
   4. on WORLD, `last_settle_ns = S` and `windows_settled += 1`.

An effect of a leg on any slot but its own is therefore seen from the settlement step that ends its window, not before. In particular a hold is released and a clearing is posted up to one window after the clearing arrives.

### 6.2 Window close of account `a`

With `B = window_base` and `X = window_next`:

1. For each request number `n` from `B` to `X − 1`: `approval(a, n).response` becomes log entry `n − B` when `n − B < 16` and that entry is not 0, else 15 `UNLOGGED`. This happens whether or not the approval's `AUTH_RECORD` leg has arrived.
2. Let `T` be the sum of `request_amount` over the approvals `approval(a, B + i)`, for all 16 log entries `i` in `0 ..= 15`, whose entry `i` is `APPROVED` and whose `legs` bit 0 is set. An entry counts also when `B + i` is not below `X`. An entry with `B + i >= N` is skipped, and the slot it would name is neither read nor written. If `T` differs from `holds_window`, `WORLD.recon_breaks += 1` (once per account and step).
3. `decision_log = 0`, `holds_window = 0`, `window_base = X`.

A break in step 2 means the two legs of some request disagree about the amount, or an `AUTH_RECORD` leg is missing. The converse does not hold: disagreements that cancel within one account and window are not counted. The amount of record is always that of the `AUTH_RECORD` leg.

### 6.3 Approvals of account `a`

For each approval of the account, in ascending request number, two rules in this order. Each applies at most once per step, and each takes its conditions and operands from the slot as it stands when the rule begins: the post rule sees what the confirm rule left, and none of its own effects.

**Confirm.** When `state = PENDING`, `legs` bit 0 is set and `response` is not 0:

- `response = APPROVED`: `state = OPEN`, `hold = request_amount`, `LEDGER.confirmed_holds += hold`;
- any other code, 2 to 15: `state = DECLINED`. The codes 5 to 14, which no stream produces, are treated like 2, 3, 4 and 15.

**Post.** When `legs` bit 1 is set and `posted = 0`, with `k = clearing_amount`:

| `state` after the confirm rule | Holds | Flags | New `state` |
|---|---|---|---|
| `OPEN` | `confirmed_holds −= hold`, then `hold = 0` | `OVER_CLEARED` when `k > request_amount` | `CLEARED` |
| `PENDING` | — | `NO_APPROVAL` | `CLEARED` |
| `DECLINED` | — | `NO_APPROVAL` | `DECLINED` |

and in every case `posted = k`, `LEDGER.posted_balance += k`, `LEDGER.cycle_purchases += k`, `LEDGER.cycle_purchase_count += 1`.

`settled_s` becomes the stored second of `S` whenever either rule applied. `flags` is written once, by the step that posts, and no later step changes it. A settlement step changes no byte that §6 does not name, and a leg none that §5 does not name.

Consequences:

- A clearing is posted in full at the first settlement step after it arrives, whatever the approval's state, also above the approved amount and also when the account is not open. It is flagged, never lost.
- The presentment is final: a clearing below the approved amount releases the whole hold.
- A request and its clearing that arrive in one window are confirmed and cleared in the same step.
- An approval cleared without a confirmed approval stays `CLEARED` when the missing leg or decision arrives later, and no hold is created. It keeps the flag `NO_APPROVAL`.
- An approved request whose `AUTH_RECORD` leg arrives in a later window is confirmed, and its hold created, at the step that ends that later window.

### 6.4 Day boundary: cycle close and statement

**Closed days.** Let `p = WORLD.last_settle_ns`, or `START_NS` when that is 0. The step closes every epoch day `d` with `p / DAY_NS <= d < S / DAY_NS`. `WORLD.days_closed` rises by their number. An ordinary step closes none, a step at 00:00 UTC closes one, and a step after missing TICKs may close several. The first effective TICK at `START_NS` closes none.

**Cycle close.** For each closed day `d` in ascending order, and each account in ascending order with `AUTH.status = 1`, `AUTH.cycle_day = dom(d)` and `LEDGER.cycles_closed < C`, with `c = LEDGER.cycles_closed`:

| Field of `statement(a, c)` | Value |
|---|---|
| `previous_balance` | `statement(a, c − 1).new_balance`, or 0 when `c = 0` |
| `purchases`, `purchase_count` | `LEDGER.cycle_purchases`, `LEDGER.cycle_purchase_count` |
| `new_balance` | `LEDGER.posted_balance` |
| `closing_day` | `d` |
| `cut_day` | `S / DAY_NS` |
| `due_day` | below |
| `cycle_index`, `status` | `c`, 1 |

then `LEDGER.cycle_purchases = 0`, `LEDGER.cycle_purchase_count = 0`, `LEDGER.cycles_closed = c + 1`.

- No stream brings an account past `C` closes: it closes at most once per calendar month, and `C` counts the months of the range. In a table whose `cycles_closed` already equals `C`, a closed day that is the account's cycle day closes nothing: the step skips the close and writes no statement.
- Everything in the window that ends at midnight is posted before the day closes, so it is on that day's statement. When one step closes several cycles of an account, all its postings are among the purchases of the first and of no other; `new_balance` includes them on each.
- A statement is cut for every open account in every cycle, also with a zero balance.
- The first cycle runs from the opening to the first cycle day, and may be short. An account opened in a window that closes several days takes part in all of them, also in those before its opening: `status` is read at the step, and no slot stores when an account was opened.
- Purchases posted after an account's last cycle close of the range stay in `cycle_purchases` and are on no statement of the run.

**Due date.** Let `e` be the account's due day of the month: `cycle_day + 23` when `cycle_day <= 5`, else `cycle_day − 5`. `due_day` is the earliest epoch day that is at least `cut_day + 21` and whose `dom` is `e`.

`e` lies between 1 and 28, so it exists in every month and is the same for every cycle of the account, as 12 CFR 1026.7(b)(11)(i)(A) requires. The bound of 21 days after delivery is that of 12 CFR 1026.5(b)(2)(ii)(A)(1), with the statement delivered on `cut_day`. When the statement is cut on the day after `closing_day`, the due date is 23 to 26 days after closing.

**Content.** The slice's statement carries what 12 CFR 1026.7(b) asks for and the slice has: the previous balance ((b)(1)), the closing date and new balance ((b)(10)), and the due date ((b)(11)(i)(A)). The new balance is that of the closing date when the day is closed by the step at its end; a later step includes everything it has posted itself. The purchases it identifies ((b)(2)) are the account's approvals posted by the settlement steps after the one that cut the previous statement, up to and including the one that cut this statement; for the first statement, all approvals posted so far; for a statement cut by the same step as the one before it, none. Interest, fees, credits, minimum payment and the repayment warnings have no counterpart until the account area adds them. The slice does not claim a complete Regulation Z statement.

## 7. Invariants

A *barrier* is an accepted CHECKPOINT of any stream, and the table as it stands there. A barrier is *clean* when no accepted data record stands between it and the last effective TICK before it, or between it and the start of the stream when there is no effective TICK before it. An accepted leg that changed nothing counts as well.

- **V1 to V13** need one table and the run parameters, nothing else. They hold at every barrier of every stream.
- **V14 to V16** are read from the same bytes but are claimed only at clean barriers. Whether a barrier is clean is a fact about the stream that the table does not record, so whoever checks a table alone must be told. At any other barrier they may be false without an error. A checker may evaluate them at fewer barriers than the clean ones, never at more.
- **V17** needs one table and the egress records written before the barrier. **V18** needs the tables of two barriers. Both hold at every barrier of every stream.

The invariants do not cover the choice among the decline codes 2, 3, 4 and 15: a table with the wrong one satisfies them all, and only a replay of the stream can check it.

| Id | Invariant | Holds at |
|---|---|---|
| V1 | For each account, `confirmed_holds` = sum of `hold` over its approvals | every barrier |
| V2 | For each account, `posted_balance` = sum of `posted` over its approvals | every barrier |
| V3 | For each account, `cycles_closed <= C`; a greater value violates V3, and no other invariant, at the LEDGER slot. For each `c` below both `cycles_closed` and `C`: `statement(a, c)` has `status = 1` and `cycle_index = c`; its `previous_balance` is the `new_balance` of `c − 1`, or 0; `new_balance = previous_balance + purchases` | every barrier |
| V4 | For each account, `posted_balance = L + cycle_purchases`, with `L` the `new_balance` of its last statement, that of the greatest `c` below both `cycles_closed` and `C`, or 0 | every barrier |
| V5 | A statement slot with `c >= cycles_closed` is all zero | every barrier |
| V6 | On each statement with `c` below both `cycles_closed` and `C`: `dom(closing_day) = cycle_day`, `closing_day < cut_day`, `due_day >= cut_day + 21`, `dom(due_day) = e` | every barrier |
| V7 | `approval(a, n).response` is not 0 exactly when `n < window_base` | every barrier |
| V8 | `hold` is not 0 exactly when `state = OPEN`; then `legs` bit 0 is set, `response = APPROVED` and `hold = request_amount` | every barrier |
| V9 | `posted` is 0 or equals `clearing_amount`; it is not 0 in state `CLEARED` and 0 in `PENDING` and `OPEN` | every barrier |
| V10 | `state = DECLINED` implies `legs` bit 0 set and `response` neither 0 nor `APPROVED`; there `posted` is not 0 exactly when `NO_APPROVAL` is set | every barrier |
| V11 | `OVER_CLEARED` implies `CLEARED`, `response = APPROVED`, `posted > request_amount` and `NO_APPROVAL` clear | every barrier |
| V12 | `days_closed = p / DAY_NS − START_DAY`, with `p` as in §6.4 | every barrier |
| V13 | Every reserved byte is zero | every barrier |
| V14 | `open_to_buy = credit_limit − posted_balance − confirmed_holds` | clean |
| V15 | `decision_log = 0`, `holds_window = 0`, `window_base = window_next` | clean |
| V16 | `posted` is not 0 exactly when `legs` bit 1 is set; no approval is `PENDING` with `legs` bit 0 set and `response` not 0 | clean |

Two relations need more than one table and the run parameters:

| Id | Relation |
|---|---|
| V17 | At every barrier, the number of egress records written equals the number of approvals with `response = APPROVED` plus the number of `APPROVED` entries in all decision logs, and each approval so counted has exactly one egress record. An `APPROVED` entry `i` with `window_base + i >= N` violates V17 at the AUTH slot; it never stands for another account's approval |
| V18 | From any barrier to any later one, `state` moves only along the transitions of §4.6, and a cut statement does not change |

For a well-formed stream (§9), `recon_breaks` and `ticks_ignored` are also 0 and no approval has a flag set, at every barrier.

## 8. Determinism

Every byte of every slot at every barrier, and every egress and dead-letter record, is a function of the run parameters and the records before that point. It does not depend on how many records are handled at a time, on how the work is divided between threads, on queue sizes, on how an implementation finds the approvals and accounts that need work, or on whether the run was stopped and resumed: the table at every barrier after the point of resumption, and the whole of both outputs, are then those of a run that was never stopped. An implementation may skip a slot that §6 would leave unchanged, and may treat accounts in any order within a sub-step of §6.1, because accounts share no slot but WORLD and add to it only by summation.

## 9. Well-Formed Streams

The generator (`../world/world-design.md`) produces streams with these properties. No rule above relies on them.

- **Windows.** TICK records stand at `START_NS + k × P` for `k = 0, 1, …` up to `END_NS`, with `sequence_id = k + 1`. `P` is the settlement period, a generator parameter that divides a day. A leg stands after every TICK stamped at or before its own timestamp and before the next TICK.
- **Openings.** Each account has one `ACCOUNT_OPEN`, before the first TICK.
- **Barriers.** A CHECKPOINT follows directly after each TICK at 00:00 UTC, with the TICK's timestamp and `sequence_id` 1, 2, 3, …. Every such barrier is clean.
- **End.** The stream ends with the TICK at `END_NS`, its CHECKPOINT, and END_OF_STREAM. The end of input commits nothing, so records after the last CHECKPOINT would reach egress and no savepoint.
- **Requests.** An account's requests take the numbers 0, 1, 2, … in stream order. The two legs of a request are adjacent, `AUTH_DECIDE` first, and agree in timestamp, amount and payload.
- **Clearings.** Each stands after both legs of the approved request it names, once, for its amount.
- **CRC.** Every record, control records included, has `CRC_PRESENT` set and a valid CRC.

## 10. Worked Example

`A = 2`, `START_DAY = 21,184`, `DAYS = 31`, `C = 1`, `N = 4`, `I = 4`. Slots: WORLD 0; AUTH 1, 2; LEDGER 3, 4; STATEMENT 5, 6; APPROVAL 7 to 10 for account 0 and 11 to 14 for account 1. `slot_count = 15`. TICKs are hourly; those not shown change only WORLD.

| Record | Effect |
|---|---|
| `ACCOUNT_OPEN` slot 1, limit 50,000, cycle day 1, 31 Dec 23:00 | AUTH 1: `status` 1, `cycle_day` 1, `credit_limit` and `open_to_buy` 50,000. Dropped |
| TICK 1 Jan 00:00 | effective; closes no day. WORLD: `windows_settled` 1 |
| CHECKPOINT 1 | commits |
| `AUTH_DECIDE` slot 1, approval 7, 30,000, issuer 1, 09:30 | `n = 0`, `i = 0`. 30,000 <= 50,000: `APPROVED`. Log `0x1`, `window_next` 1, `holds_window` 30,000. **Emitted** |
| `AUTH_RECORD` slot 7, 30,000 | `legs` 1, `request_amount` 30,000. Dropped |
| `AUTH_DECIDE` slot 1, approval 8, 25,000, issuer 1, 09:40 | `i = 1`. 25,000 > 50,000 − 30,000: `DECLINED_FUNDS`. Log `0x21`, `window_next` 2. Dropped |
| `AUTH_RECORD` slot 8, 25,000 | `legs` 1, `request_amount` 25,000. Dropped |
| TICK 10:00 | slot 7: `response` 1, `OPEN`, `hold` 30,000. Slot 8: `response` 2, `DECLINED`. LEDGER 3: `confirmed_holds` 30,000. AUTH 1: log 0, `holds_window` 0, `window_base` 2, `open_to_buy` 20,000 |
| `CLEARING` slot 7, 30,000, 15:15 | `legs` 3, `clearing_amount` 30,000. Dropped |
| TICK 16:00 | slot 7: `CLEARED`, `hold` 0, `posted` 30,000. LEDGER 3: `posted_balance` 30,000, `confirmed_holds` 0, `cycle_purchases` 30,000, `cycle_purchase_count` 1. AUTH 1: `open_to_buy` 20,000 |
| TICK 2 Jan 00:00 | closes day 21,184, whose `dom` is 1. STATEMENT 5: `previous_balance` 0, `purchases` 30,000, `new_balance` 30,000, `closing_day` 21,184, `cut_day` 21,185, `due_day` 21,207 (24 January), `purchase_count` 1, `cycle_index` 0, `status` 1. LEDGER 3: `cycle_purchases` 0, `cycle_purchase_count` 0, `cycles_closed` 1. WORLD: `days_closed` 1, `windows_settled` 25 |
| CHECKPOINT 2 | commits |

## 11. House Rules

Values and choices no published source settles. Each is the card year's own and, where the slice uses it, a named constant or parameter in code.

| Id | Rule | Value |
|---|---|---|
| HR-1 | Virtual time only; days are UTC | — |
| HR-2 | Range | January 2028 for the slice; the calendar year 2028, which contains 29 February, for the full run |
| HR-3 | One currency, whole cents | US dollar |
| HR-4 | `MAX_AMOUNT` | 99,999,999 cents |
| HR-5 | Accounts may be opened from one day before the range | `OPEN_NS` |
| HR-6 | Number of issuers, and which holds an account | `I = 4`; `1 + (a mod I)` |
| HR-7 | Decisions per account and window | 16 (`LOG_ENTRIES`) |
| HR-8 | Credit decision | open account, correct route, amount within open-to-buy; no tolerance, no partial approval |
| HR-9 | Response codes | the list of §5.3 |
| HR-10 | Clearing without a confirmed approval, or above the approved amount | posted in full and flagged |
| HR-11 | Presentments per approval | one, final; a second has no effect |
| HR-12 | Repeated legs | recognised by approval slot and leg kind, no second effect and no second answer |
| HR-13 | Cycle day | 1 to 28, fixed per account |
| HR-14 | Due day of the month | `cycle_day + 23` up to cycle day 5, else `cycle_day − 5` |
| HR-15 | Statement delivery | electronic, on the UTC day of the step that cuts it |
| HR-16 | Hold release and posting | at the settlement step that ends the window of the clearing |
| HR-17 | Accounts, and approvals per account, in the slice | `A = 1,000`, `N = 256` |
| HR-18 | Accepted run parameters | `START_DAY` 1 to 60,000; `DAYS` 1 to 3,660; `N` and `I` 1 to 65,535; `A` from 1, bounded by `slot_count <= 2^32 − 1`; `RUN_TAG` not 0 |
| HR-19 | Record kinds | 1 `ACCOUNT_OPEN`, 2 `AUTH_DECIDE`, 3 `AUTH_RECORD`, 4 `CLEARING` |
| HR-20 | Application layout | `0xA0` |
| HR-21 | Codes in slots | approval states 0 to 3 and the bits of `legs` and `flags` (§4.6); `status` 1 for an open account and for a cut statement |
| HR-22 | Resolution of stored times | whole seconds from `OPEN_NS` |
| HR-23 | First digit of card numbers, when the area of tokens and virtual card numbers brings them | 9 |
| HR-24 | Rules version | 1 |
| HR-25 | Settlement period | 3,600 virtual seconds by default. It is a parameter of the generator (`settlement_period_s` in `../world/world-design.md` §2.1, 60 to 86,400 and a divisor of 86,400). The rules never read it; they see only the TICKs |

## 12. Planned Areas

These areas are not designed here. The bytes listed are held for them and stay zero until the area that claims them is specified.

| Area | Bytes held |
|---|---|
| Stand-in processing | AUTH and APPROVAL `32..40`; payload `16..32` of the authorization legs |
| Life of an approval (reversal, partial clearing, expiry) | APPROVAL `1`, `24..32`, `51`; response, state and flag values not used here; new record kinds from 5 |
| The account under Regulation Z (payments, interest, minimum payment, fees) | LEDGER `28..64`; STATEMENT `41..64`; AUTH `6..8` |
| Clearing and settlement positions | WORLD `32..64` |
| A rule added to a running year | AUTH and APPROVAL `40..48` |
| Disputes | none held; the area sizes its own slots |
| Tokens and virtual card numbers | AUTH `48..64`; `secondary_value` and payload `32..64` of the authorization legs. Card numbers begin with 9 (HR-23) |

A new record kind or a new use of held bytes raises the rules version. A new slot kind changes `slot_count`, and so belongs to a new run.

## 13. Sources

Grades and full references are in the registry of `card-year-design.md` §8.

| Used for | Source | Grade |
|---|---|---|
| Due date at least 21 days after delivery | 12 CFR 1026.5(b)(2)(ii)(A)(1) | opened and verified |
| Same due day of the month every cycle | 12 CFR 1026.7(b)(11)(i)(A) | opened and verified |
| Statement contents | 12 CFR 1026.7(b)(1), (2), (10) | opened and verified |
| A statement is required for a cycle that ends with "a debit or credit balance of more than $1 or on which a finance charge has been imposed"; here one is cut regardless | 12 CFR 1026.5(b)(2)(i) | opened and verified |
| Monthly cycles on a fixed date count as equal; the first cycle is exempt | 12 CFR 1026.2(a)(4) and comment 2(a)(4)-3 | opened and verified |
| Names of the authorization and financial messages | ISO 20022 ATICA, cain.001 and cain.003 | reported, not opened |

No element path, field length or code value of ISO 20022 is used or claimed.

## 14. Specification Facets

| Facet | Owns |
|---|---|
| `WIRE` | §2 to §4: parameters, time, money, id plan, records, acceptance, output forms, slot layouts |
| `AUTH` | §5: intake |
| `SETTLE` | §6.1 to §6.3: effective TICK, window close, approvals, open-to-buy, WORLD |
| `STMT` | §6.4: day boundary, cycle close, statement |
| `INV` | §7, §8: invariants, determinism. `INV-001` to `INV-018` are V1 to V18 |

The properties of §9 are requirements on the generator and belong to `../world/`. The state after the worked example of §10 is specified in `SETTLE` and `STMT`.

## 15. Decisions & Alternatives

| Decision | Chosen | Rejected | Why |
|---|---|---|---|
| **Approval slot ids** | A block of `N` slots per account; the slot id gives account and request number | One dense range in stream order, with a window ordinal on both legs | A 4-bit log entry has no room to say which approval it belongs to. With dense ids, two requests that carry one ordinal, or a leg that arrives a window late, attach an approval to another request's decision. With blocks the entry's position names the approval exactly, and a leg whose account and approval disagree is rejected from its own bytes. Given up: slots an account does not use are still stored. |
| **Size of the blocks** | One size `N` for all accounts | A directory of exact block sizes | One number is the smaller interface. Every use goes through `approval(a, n)`, so a directory can replace it if unused slots cost too much at scale. |
| **Decision log** | 16 entries of a code each, addressed from `window_base` | 8 entries holding approval id and code; a separate log slot per account | Eight full entries fill half the account's slot and leave no room for stand-in counters, tokens or slack. A record can reach only one slot, so the log must be in the slot the decision reads. |
| **Window close writes every response** | Every request number below `window_next` gets a code, `UNLOGGED` where the log has none | Leaving such requests without a code | A number below `window_base` can never be decided again. Giving it a code makes that visible and makes V7 exact. |
| **Decision before record** | `AUTH_DECIDE` first, then `AUTH_RECORD` | The reverse | The answer does not wait for the record keeping. The rules accept either order. |
| **What decides a leg's window** | Its position between effective TICKs | Its timestamp | An account's slot cannot tell which window is current without a rewrite at each TICK, and a late leg must have an outcome in any case. |
| **TICKs that go back, repeat or leave the range** | Ignored and counted | Dead-lettered; treated as a settlement step | An accepted TICK has already passed the host checks. A step at an earlier time would close days twice. The range also bounds the number of days a step can close. |
| **Clearing against a declined request** | Posted, flagged, `state` stays `DECLINED` | Moved to `CLEARED`; not posted | A final state stays final, and the merchant's claim is not lost. The dispute area decides what follows. |
| **Clearing for an account that is not open** | Posted and flagged | Held until the account opens | Holding it would need a queue and could last for ever. The balance is on the ledger, and the account's first statement shows it. |
| **Opening an account that has postings** | The limit is added to `open_to_buy` | Setting `open_to_buy` to the limit and letting the next settlement step correct it | The clearings posted earlier would be forgotten until that step, and the account could be approved for more than its limit within one window. An ordinary opening gives the same result either way. |
| **Two legs that disagree on the amount** | The recorded leg's amount holds; a net difference per account and window is counted in `recon_breaks` | Storing amounts in the log | There is no room for sixteen amounts. The counter makes a net disagreement visible. |
| **Answer to a repeated request** | None | A second copy of the first answer | Egress holds each approval once, so its count can be checked against the table (V17). |
| **Routing** | An issuer number on the leg, checked against the account's issuer | A 16-digit card number with a check digit | The slice needs one routing decision, not card numbers. They arrive with tokens and virtual numbers, and `secondary_value` is held for them. |
| **CRC on data records** | Required; a record without it is rejected | Accepting it, as the host does | Otherwise one flipped flag bit switches off the check that would have caught it. |
| **Due date** | Earliest fixed day of the month at least 21 days after the cut | A fixed number of days after closing; an offset from `closing_day` | The first moves the day of the month. The second breaks the 21-day bound when a statement is cut late. |
| **Delivery day** | The day of the cutting step | A mailing lag of some days | The simulation has no mail. A lag can be added to `cut_day + 21`. |
| **Statement for a zero balance** | Always cut | Only when 12 CFR 1026.5(b)(2)(i) requires one | The regulation permits it, and the statement chain has no gaps. |
| **Confirmed holds** | On LEDGER, with `open_to_buy` as the one derived figure on AUTH | On AUTH beside the limit | The decision needs only the difference. AUTH keeps sixteen more bytes for tokens. |
| **Clean barrier before any effective TICK** | Clean when no accepted data record stands before it | Clean in every case, there being no TICK to count from | `AUTH_DECIDE, CHECKPOINT` at the start of a stream leaves a log entry in the table. Under the other reading that ordinary table would violate V15. |
| **A leg without effect and the clean barrier** | Any accepted data record makes the barrier not clean | Only one that changed a slot | Acceptance is decided from the record alone. Whether a leg changed its slot is known only to a program that follows the state. Given up: V14 to V16 are not claimed at some barriers where they hold. |
| **Clearings of a well-formed stream** | Each stands after both legs of the approved request it names | Anywhere in the stream | A clearing that settles a window before its request is posted with `NO_APPROVAL`, so a stream described as well formed would contain a flagged approval. |
| **Parameters out of range** | The run is refused before the first record | Clamping them to the range | A clamped run would answer a question nobody asked, and two programs could clamp differently. |
| **Flags of a posted approval** | Written by the step that posts, then frozen | Deriving them again at each step from response, legs and amounts | The flag records how the clearing was posted. An approval that arrives later does not change that, and nobody would see that it had been irregular. |
| **Partial record at the end** | The complete records are applied and the program fails | Ending as complete with a message | A cut file would pass for a whole one. |
| **Default `RUN_TAG`** | None; it must be given | A fixed value such as 1 | A default would bind unrelated runs to one another. |
| **Counts of TICKs** | Modulo `2^32` | Stopping at the greatest value; `u64` fields | Every stream has an outcome without a special case, and no realistic run comes near the bound. |
| **Stored times** | Whole seconds in a `u32` | Nanoseconds in a `u64` | Two times per approval leave room for the reversal fields. |

## 16. Open Questions & Future Decisions

1. Whether unused approval slots cost enough at full-year scale to replace the uniform block size with a directory.
2. Whether a retransmitted request should receive its first answer again. That needs an output record that is not an approval.

## 17. References

- `docs/intent/gym/card-year/card-year-design.md`: architecture, landing order, source registry
- `docs/intent/core/abi/abi-design.md` §3 to §6: envelope, status codes, validation order, output forms
- `../engine/engine-design.md`, `../world/world-design.md`, `../proof/proof-design.md`
