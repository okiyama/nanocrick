# Card year: numbered and byte-level resources, used and claimed

Snapshot 30 December 2026, 13:15 EST. Facts only. "Code" is `cc/v5` at `eb745c0f`. Several lanes moved while this was read.

| Lane | Head read | State |
|---|---|---|
| version 6 text (`v6`), version 7 text (`v7`) | `11759274`, `8836746e` | committed text |
| interest (`v8`) | `ee68cff0` | **in progress**: examples and models committed, no design or specs |
| front of path (`fop-text`) | `11759274` | **in progress**: nothing committed; design, examples, specs and models are untracked and were not read |
| refunds | `c2b994eb` | draft |
| kinds of authorization, entry limits, credit balance, chargebacks, second rate, stand-in completed | `18b6780a`, `a4399cad`, `3dbadb09`, `83e2f21f`, `ac802c4c`, `e5780c61` | **in progress** drafts (versions 13, 17, 14, 19, 15, 16) |
| statement completeness | `c73a4fde` | **in progress**: nothing committed (statement-completeness.md untracked, not read). Its claims are NOT in this inventory |
| provisional: interest, disputes, front of path, tokens | `28933484`, `e54ee8ec`, `463002be`, `d3dcc9c5` | old base |

Path shorthand: `v5:`, `v6:`, `v7:`, `v8:` = that worktree (`/home/julian/Projects/nanocrick-v5`, `-v6-text`, `-v7-text`, `-v8-text`). `CY` = `docs/intent/gym/card-year`. `src` = `v5:gym/card-year/src`. `ref:`, `auth:`, `entry:`, `credit:`, `cb:`, `rate:`, `stc:` = the decision page under `CY/decisions/` in `nanocrick-sk-refunds` (refunds.md), `-sk-auth-kinds` (authorization-kinds.md), `-sk-entry-limits` (entry-limits.md), `-sk-credit-balance` (credit-balance.md), `-sk-chargebacks` (chargebacks.md), `-sk-second-rate` (second-rate.md), `-sk-standin-complete` (stand-in-complete.md). `int:`, `disp:`, `pfop:`, `tok:` = the same files on `origin/claude/sk-interest`, `-disputes`, `-front-of-path`, `-tokens-vcn`.

---

## Summary

**Bytes claimed by no design, per 64-byte slot (all claims above counted)**

| Slot | Free in code today (v1 to v5) | Claimed by nobody |
|---|---|---|
| AUTH | 28 (`6..8`, `32..40`, `46..64`) | **0** (3 if entry limits' controls are dropped: `39`, `46..48`) |
| STATEMENT | 8 (`56..64`) | **0** (`flags` bits 3 to 7 remain) |
| APPROVAL | 26 (`1`, `24..48`, `51`) | **0, apart from `40..48`** (8, held for "a rule added to a running year"; no design uses it). `36..40` is claimed three times |
| LEDGER | 17 (`28..32`, `40..48`, `57`, `60..64`) | **8** (`28..32`, `60..64`; two separate u32) |
| WORLD | 32 (`32..64`) | **24** (chargebacks wants 8, offset not fixed) |
| new slot kinds | n/a | REFUND 22, DISPUTE 21, CHARGEBACK 23, PARTY 36, PAYOUT about 45, OFFER about 6, OFFER_STATEMENT about 14 (see §4.6) |

**Free bits:** `APPROVAL.legs` none (if kinds of authorization takes 6 and 7); `APPROVAL.flags` 4 to 7; `STATEMENT.flags` 3 to 7; `APPROVAL` byte 1 none. Response codes: 12, 13, 14 are unnamed, but stand-in completed asks for two of 11 to 14 and entry limits expects 11, which leaves **one**.

**Conflicts** (detail in §11)

1. `APPROVAL 36..40`: kinds of authorization, entry limits (`36..38`) and chargebacks.
2. REFUND slot `20..28` and `60..64`, its `legs` and `state`: kinds of authorization and credit balance.
3. Record kinds from 12 up: tokens, kinds of authorization, credit balance (2), second rate, stand-in completed, chargebacks (2) all count on the next free ones.
4. Versions 6 and 7: mutation kinds 54 to 64, draw concerns 14 and 15, stream rank 7, world property W21, and requirement ids in six facets.
5. Stale provisional texts: record kinds 6 and 7, `STATEMENT.flags` bit 1, `APPROVAL` byte 51, V26 to V31, HR-37, "version 4".
6. Design reservations that other areas were given: `APPROVAL 32..40`, `APPROVAL 1` and `51`, `AUTH 46..48`, payload `16..32` and `33..64`, `LEDGER 40..48` (also under `card.limit`'s mask).
7. DISPUTE and REFUND slots are both placed "after the approvals".
8. Ruling pages and drafts disagree on version numbers and on what versions 10 and 17 hold.
9. Code: the wire format, operators and oracle know version 5, the world code on `cc/v5` does not, so a run follows 1 to 4 only.

**Code against design layouts, versions 1 to 5:** no disagreement found in any slot or payload offset.

---

## 1. Record kinds

Every record is 128 bytes. The kind is `category_code`, a **u16** at envelope byte 20 (`v5:crates/nanocrick-abi/src/lib.rs:148`). Control records (TICK, CHECKPOINT, END_OF_STREAM) carry 0 and are told apart by `status_flag` (`v5:crates/nanocrick-core/src/validate.rs:42`; `CY/rules/rules-design.md` §3.1).

**Limit:** no table of fixed size in the engine; it reads the field only to require 0 on control records. In the card year the known kinds are an enum and a list: `src/wire/record.rs:17` (`RecordKind`, `repr(u16)`), `:34` (`all`), `:54` (`from_code`).

**Highest number: 6 in code, 8 in committed text.**

| No. | Name | Sent by / stands for | Addressed to | Used by | Source |
|---|---|---|---|---|---|
| 1 | `ACCOUNT_OPEN` | issuer's own event | AUTH | v1, built | `v5:CY/rules/rules-design.md` §3.2 |
| 2 | `AUTH_DECIDE` | network (cain.001), account's part | AUTH | v1, built | same |
| 3 | `AUTH_RECORD` | same message, approval's part | APPROVAL | v1, built | same |
| 4 | `CLEARING` | presentment (cain.003) | APPROVAL | v1, built | same |
| 5 | `PAYMENT` | issuer's own event | LEDGER | v2, built | same |
| 6 | `LIMIT_SET` | issuer's own event | AUTH | v5, built | `src/wire/record.rs:30`; `CY/rules/mid-year-rule-design.md` §3 |
| 7 | `ADVICE` | network, after a stand-in approval | APPROVAL | v6 text | `v6:CY/rules/stand-in-design.md:55` |
| 8 | `REVERSAL` | merchant's cancellation | APPROVAL | v7 text | `v7:CY/rules/approval-parts-design.md:51` |
| 9, 10 | `DISPUTE_CLAIM`, `DISPUTE_VERDICT` | cardholder's claim; issuer's finding | DISPUTE | ruled for disputes; its text still says 6, 7 | `out/rulings/RULINGS-LIST.md:318`; `disp:rules/disputes-design.md:26-27` |
| 11 | `REFUND` | merchant through the network | REFUND | refunds ("expected") | `out/sk-refunds/RULINGS-REFUNDS.md:10,25`; `ref:302` |
| next free | `CREDENTIAL` (issue or end) | sender not stated | AUTH | tokens (was pencilled 11) | `tok:169`; `RULINGS-LIST.md:323` |
| "12 and up" | `REFUND_ANNOUNCE` | merchant | REFUND | kinds of authorization | `auth:348` |
| next free | `PAYOUT_REQUEST` | cardholder's request | PAYOUT | credit balance | `credit:264,276` |
| next free | `REFUND_TAKE_BACK` | refund's sender, in error | REFUND | credit balance | `credit:276` |
| "from 12 on" | late answer (name not fixed) | network, as the request it answers | AUTH | stand-in completed | `stc:364,390` |
| next free | `RATE_OFFER` | issuer | OFFER | second rate | `rate:243` |
| "about 13 and up" | `CHARGEBACK`, `SECOND_PRESENTMENT` | issuer; merchant's side | CHARGEBACK | chargebacks | `cb:352` |

Front of the path and entry limits add no kind (`out/fop/RULINGS-FOP.md:10`; `entry:` §4).

## 2. Payload layout per record kind (payload byte offsets, 64 bytes; record byte = offset + 64)

Envelope: `secondary_value` (u64 at record byte 32) is zero on every data record today; **tokens** claim it on the two authorization legs (`tok:168`). Bytes 45 to 63 (DLQ fields, `op_scratch`) are zero on ingress.

| Kind | Used bytes (built) | Zero today | Claims on the zero bytes | Claimed by nobody | Source |
|---|---|---|---|---|---|
| `ACCOUNT_OPEN` | `0` cycle_day | `1..64` | `2..4` u16 rate (interest; `1` stays zero) | `1`, `4..64` | `src/wire/layout.rs:616`; `int:rules/interest-design.md:47` |
| `AUTH_DECIDE`, `AUTH_RECORD` | `0..4` account_slot, `4..8` approval_slot, `8..12` merchant, `12..14` mcc, `14..16` issuer | `16..64` | `16..20` u32 answer_ms (v6); `20` entry_mode, `21` evidence, `24..32` evidence_value (front of path); `22..24` counter (entry limits); `32` channel (tokens, dropped if front of path lands first); 3 bytes within `33..64` (kinds of authorization: u8 kind, u16 first approval); u16 `acquirer`, offset not fixed (entry limits); `32..64` held for tokens | at most `32..64` less 3 and less 2, so 27, **if** tokens takes no payload byte; `32..64` is nominally held for tokens | `layout.rs:621,634`; `v6:…stand-in-design.md:47`; `pfop:155-160`; `entry:292,341`; `tok:168`; `auth:349` |
| `CLEARING` | as above, `0..16` | `16..64` | `16` part, `17` more (v7); u16 `acquirer` (entry limits) | 44 bytes of `18..64` | `v7:…approval-parts-design.md:59-62`; `entry:292` |
| `PAYMENT` | `0..4` account_slot, `4..6` payment_number | `6..64` | none | `6..64` | `layout.rs:646` |
| `LIMIT_SET` | none | `0..64` | none | `0..64` | `src/ops/edge.rs` (`rec.payload == [0; 64]`) |
| `ADVICE` | as `CLEARING` `0..16` | `16..64` | none (entry limits: carries no acquirer) | `16..64` | `v6:…stand-in-design.md:57` |
| `REVERSAL` | as above `0..16` | `16..64` | u16 `acquirer` | 46 bytes | `v7:…approval-parts-design.md:51-57` |
| `DISPUTE_CLAIM` | `0..4` account_slot, `4..8` approval_slot, `8` reason | `9..64` | none | `9..64` | `disp:rules/disputes-specs.md:35` |
| `DISPUTE_VERDICT` | `0..4` account_slot, `8` verdict | `4..8`, `9..64` | none | same | `disp:…disputes-specs.md:38` |
| `REFUND` | "layout of a `CLEARING`": account_slot, approval_slot or 0, merchant | offsets of the rest not stated | u16 `acquirer` | not established | `ref:302` |
| late answer | "that of the request it answers" | as `AUTH_DECIDE` | none | | `stc:364` |
| `RATE_OFFER` | account slot, offer kind, rate, window length, cycles to the last day; **no offsets** | not established | | | `rate:243` |
| `CREDENTIAL`, `REFUND_ANNOUNCE`, `PAYOUT_REQUEST`, `REFUND_TAKE_BACK`, `CHARGEBACK`, `SECOND_PRESENTMENT` | fields named, **no offsets stated** | not established | | | `tok:169`; `auth:355`; `credit:276`; `cb:` §4 "Records" |

## 3. Response codes

4 bits each: 16 entries in one u64 `decision_log` (`src/wire/consts.rs:29`; `layout.rs` `log_entry`). **Ceiling 15, and 15 is taken.**

| Code | Meaning | Used by | Source |
|---|---|---|---|
| 0 | none | v1 | `src/wire/consts.rs:46` (module `response`) |
| 1, 2, 3, 4 | approved; declined funds, not open, no route | v1 | same |
| 5 | `DECLINED_LIMIT` | v5 | same |
| 6, 7 | `STANDIN_APPROVED`, `STANDIN_DECLINED` | v6 | `v6:…stand-in-design.md:76` |
| 8 | `DECLINED_PRESENTATION` | front of path | `out/fop/RULINGS-FOP.md:10` |
| 9, 10 | `DECLINED_CREDENTIAL`, `DECLINED_CONTROL` | tokens | `RULINGS-LIST.md:323`; `tok:` §4 |
| 11 | `DECLINED_ENTRY` ("expected") | entry limits | `entry:341` and choice C |
| two of 11 to 14 | late answer outcomes, names not read here | stand-in completed (16) | `stc:391` |
| **12, 13, 14** | **no named code; 4 codes (11 to 14) for 3 askers, so one is left** | | |
| 15 | `UNLOGGED` | v1 | `v5:CY/rules/rules-design.md:451` |

Second rate, kinds of authorization, credit balance and chargebacks ask for none. Proof code's list `RESPONSES: [u8; 6]` (`src/proof/digest.rs:160`) has no code 5.

## 4. Slot kinds and their bytes

**Slot size 64 is fixed by the engine crates** (`NC_STATE_SLOT_SIZE`, `v5:crates/nanocrick-abi/src/lib.rs:17`; ownership mask `u64`, one bit per byte, `crates/nanocrick-core/src/pipeline/mod.rs:75`). **The number of slot kinds is fixed by the card year** (`SlotKind`, `src/wire/plan.rs:93`); the engine knows none.

**Operator masks apply to every slot kind** (`CY/engine/engine-design.md:76`): `card.issuer` `0..32`, `card.network` `32..40`, `card.limit` `40..48` (v5), nobody `48..64`. Settlement ignores masks (§4.3 there). In the tables "writer" is **I** `card.issuer`, **N** `card.network`, **L** `card.limit`, **S** settlement.

### 4.1 WORLD (one per run), `src/wire/layout.rs:407-422`

| Bytes | Field | Writer | Used by |
|---|---|---|---|
| `0..8`, `8..16` | run_tag, last_settle_ns | S | v1 |
| `16..20`, `20..24`, `24..28`, `28..32` | windows_settled, days_closed, ticks_ignored, recon_breaks | S | v1 |
| `32..64` | reserved; "Clearing and settlement positions" | | held (`rules-design.md` §12) |
| 8 bytes within `32..64` | `late_not_honoured` sum | S | chargebacks (`cb:355`) |
| **24 bytes of `32..64`** | **nobody** | | |

### 4.2 AUTH (one per account), `layout.rs:427-455`

| Bytes | Field | Writer | Used or claimed by |
|---|---|---|---|
| `0`, `1` | status, cycle_day | I | v1 |
| `2..4`, `4..6` | window_base, window_next | S, I | v1 |
| `6..8` | u16 rate (reserved in code) | I | interest (`int:…interest-design.md:41`; `v8:…third-model/interest/interest_a.py:10`) |
| `8..16`, `16..24` | open_to_buy, decision_log | I, S | v1 |
| `24..28`, `28..32` | credit_limit, holds_window | I; I, S | v1 |
| `32..36`, `36..38`, `38` | standin_sum, network_next, standin_count | N, S (`38`, `32..36`) | v6 (`v6:…stand-in-design.md:65-69`). Stand-in completed puts a 3-bit day of the block into `38` and holds the count to 31 (`stc:132,392`) |
| `39` | count of claimed requests (v6 leaves it reserved) | N, S | entry limits (`entry:341`). Stand-in completed names it as the alternative for its 3 bits (`stc:392`) |
| `40..42`, `42..44`, `44..46` | request_limit, cycle_requests, limit_next | L (`42..44` also S) | v5 |
| `46..48` | chip counter (held for "a further rule added to a running year") | L | entry limits (`entry:224,341`) |
| `48..52`, `52..56`, `56..60`, `60..64` | two token words, card_left, virtual card word | N (`48..56`), I (`56..64`), by new masks | tokens (`tok:141-154`) |
| **none** | **nobody** | | |

### 4.3 LEDGER (one per account), `layout.rs:460-488`

| Bytes | Field | Writer | Used or claimed by |
|---|---|---|---|
| `0..8`, `8..16`, `16..24`, `24..26`, `26..28` | posted_balance, confirmed_holds, cycle_purchases, cycles_closed, cycle_purchase_count | S | v1 |
| `28..32` | reserved | | **nobody** |
| `32..38` | payments_window (48 bits at v2; 43 bits from v3), payments_owed (bits 43 to 47, v3) | N, S | v2, v3 |
| `38..40` | payment_next | N | v2 |
| `40..48` | i64 interest_sum (cent-days) | S | interest (`int:…:42`; `v8:…interest_a.py:11`) |
| `48..56`, `56` | cycle_payments, past_due | S | v2 |
| `57` | u8 grace, bits 0 and 1 | S | interest (`int:…:43`) |
| `58..60` | cycle_late_fee | S | v3 |
| `60..64` | reserved | | **nobody** |

Refunds, disputes, v6, v7, entry limits add no LEDGER byte. The credit-balance draft names `28..32` and `60..64` only in an option it does not take (`credit:` choice A2). `28..32` lies in `card.issuer`'s mask; `60..64` in none.

### 4.4 STATEMENT (C per account), `layout.rs:493-525`

| Bytes | Field | Used or claimed by |
|---|---|---|
| `0..24` | previous_balance, purchases, new_balance | v1 |
| `24..36` | closing_day, cut_day, due_day | v1 |
| `36..40`, `40` | purchase_count, cycle_index, status | v1 |
| `41` | flags | v2 |
| `42..44` | late_fee | v3 |
| `44..48`, `48..56` | minimum_due, payments | v2 |
| `56..64` | i64 interest_sum (reserved in code) | interest (`int:…:45`) |
| **none** | **nobody** | |

Written by settlement alone. No operator has a STATEMENT slot.

### 4.5 APPROVAL (N per account), `layout.rs:577-606`

| Bytes | Field | Writer | Used or claimed by |
|---|---|---|---|
| `0` | legs | I | v1; more bits v6, v7, kinds of authorization |
| `1` | 7 bits entry mode, authentication, result; 1 bit "virtual card" | I | front of path (`pfop:182`); entry limits, the last bit (`entry:341`) |
| `2..4` | mcc | I | v1. Kinds of authorization reuses it on an extending request's own slot for the first approval's number (`auth:351`) |
| `4..24` | request_amount, request_s, merchant, clearing_amount, clearing_s | I | v1 |
| `24..28`, `28..32` | parts, reversed_amount | I | v7 (`v7:…approval-parts-design.md:78-79`) |
| `32..36` | last_cycle_posted | S | refunds (`ref:296`; `ref:` "Settlement") |
| `36..38` | acquirer | N | entry limits (`entry:302`) |
| `36..40` | added_amount | S | kinds of authorization (`auth:352`) |
| `36..40` | late_not_honoured amount | S | chargebacks (`cb:356`) |
| `40..48` | reserved, "slack" | | held for a rule added to a running year; **no design claims it** |
| `48`, `49`, `50` | state, response, flags | S | v1 |
| `51` | last_cycle | S | refunds (`RULINGS-REFUNDS.md:11,32`). Disputes' `posted_cycle` wanted it (`disp:…disputes-design.md:62`) |
| `52..56`, `56..60`, `60..64` | hold, posted, settled_s | S | v1 |

`APPROVAL.state`: 0 to 3 (v1), 4 `EXPIRED` (v4), 5 `REVERSED` (v7), 6 `SERVED` (kinds of authorization, `auth:353`). `src/proof/digest.rs:163` lists 0 to 3 only.

### 4.6 Slot kinds that only drafts have

**REFUND** (`F` per account; `ref:306-314`)

| Bytes | Field | Claimed by |
|---|---|---|
| `0` | legs, bit 0 | refunds |
| `1` | take-back reason | credit balance (`credit:289`) |
| `4..20` | approval_slot, refund_amount, refund_s, merchant | refunds |
| `20..28` | announced amount and time | kinds of authorization (`auth:355`) |
| `20..28` | second of take-back receipt (`20`), amount (`24`) | credit balance (`credit:289`) |
| `48`, `49`, `50` | state, marks, credited_cycle | refunds |
| `51` | take-back cycle | credit balance |
| `52..56`, `56..60` | credited_day, new_part | refunds |
| `60..64` | second of the step (pending, refused, lapsed) | kinds of authorization |
| `60..64` | take-back day | credit balance |
| **`2..4`, `28..48`** | **nobody (22)** | |

**DISPUTE** (`D` per account; `disp:rules/disputes-design.md:33-45`)

| Bytes | Field | Claimed by |
|---|---|---|
| `0`, `1`, `2` | legs, reason, verdict | disputes |
| `4..28` | approval_slot, claim_amount, claim_s, verdict_amount, verdict_s, fee_credited | disputes |
| `32..40` | held for the network's side | given back by chargebacks (`cb:360`) |
| `48`, `49` | state, closed_cycle | disputes |
| `50..52` | day of the credit | chargebacks (`cb:357`); the disputes text names the same bytes for the same day, for interest (`disp:…:138`) |
| `52..64` | opened_day, resolve_by, credited | disputes |
| **`3`, `28..48`** | **nobody (21)**; the text also calls `28..32` free and leaves `40..48` as slack | |

**OFFER** (0 or 1 per account) and **OFFER_STATEMENT** (with offers, one per account and cycle): second rate (`rate:237-261`). 50 and 42 bytes of fields; "offsets are for the design text"; the network's zone `32..40` "stays untouched"; six bytes of OFFER are said to remain free (`rate:317`). OFFER_STATEMENT: 22 bytes unused, 14 if the network's zone is left out.

**PARTY** (`I + Q` per run; `entry:304`): `0..8` position, `8..16` day_net, `16..24` last_net, `24..28` last_day. Nobody: `28..64` (36).

**PAYOUT** (`Q` plus aged places per account; `credit:278-287`): `0` legs, `4..8` request_s, `48` state, `50` cycle, `52` day, `56..64` amount. Widths of cycle and day are not stated. Nobody: `1..4`, `8..48`, `49`, `51`.

**CHARGEBACK** (`K` per account; `cb:364` and table): `0` legs, `1` reason, `4..20` approval_slot, dispute_slot, amount, answer_amount, `20..28` sent_s, answer_s, `48..51` state, marks, ended_cycle, `52..64` answer_by, ended_day, credited, new_part. Nobody: `2..4`, `28..48`, `51` (23).

## 5. Flags, legs and other bit fields

| Field | Bit: meaning (who) | Free | Source |
|---|---|---|---|
| `APPROVAL.legs` | 0 `AUTH_RECORD`, 1 `CLEARING` (v1); 2 advice (v6); 3, 4, 5 final part, second final, reversal (v7); 6, 7 estimate, extending (kinds of authorization) | **none** | `src/wire/consts.rs:106`; `v6:…stand-in-design.md:74`; `v7:…approval-parts-design.md:75`; `auth:350` |
| `APPROVAL.flags` | 0 `NO_APPROVAL`, 1 `OVER_CLEARED` (v1); 2 `AFTER_END` (v4; v7 widens its meaning); 3 `UNMATCHED` (kinds of authorization) | 4 to 7 | `consts.rs:115`; `auth:354`; `digest.rs:165` lists 0 and 1 only |
| `STATEMENT.flags` | 0 `PAST_DUE` (v2); 1 `NO_GRACE` (interest); 2 `IN_DISPUTE` (ruled; the disputes text says 1) | 3 to 7 | `consts.rs:134`; `RULINGS-LIST.md:321`; `disp:…:62` |
| `AUTH` byte 38 | count of stand-in approvals (v6); with stand-in completed 5 bits count, 3 bits day of the block, positions not stated | none | `stc:132` |
| `APPROVAL` byte 1 | bits for front of path (7) and entry limits (1) | **none** | `pfop:182`; `entry:341` |
| `LEDGER.grace` (byte 57) | 0, 1 (interest) | 2 to 7 | `int:…:43` |
| `LEDGER` 48 bits at `32` | 0..43 payments_window, 43..48 payments_owed | none | `layout.rs:531` |
| REFUND `legs` | 0 received (refunds); a further bit, unnumbered (kinds of authorization); 1 take-back (credit balance) | from 2, less one if the unnumbered bit is not 1 | `ref:308`; `auth:355`; `credit:289` |
| REFUND `marks` | `OVER_REFUNDED`, `NOT_POSTED`, `AFTER_TEST`; refused take-back | bit numbers not stated; 4 of 8 used | `ref:` slot table; `credit:289` |
| payload `21` evidence | 0 value present; 1, 2 authentication | 3 to 7 (dead letter if set) | `pfop:158` |
| token words (`AUTH 48..64`) | kind 3, state 2, month 7, merchant 20 bits | none | `tok:` §4 |
| Envelope `record_flags` | 0 `CRC_PRESENT`; all other bits must be zero | engine's | `lib.rs` `record_flags` |

## 6. Slots per account and `slot_count`

| Kind | Number | Fixed by | Source |
|---|---|---|---|
| WORLD | 1 per run | id plan | `v5:CY/rules/rules-design.md:126` (§2.4) |
| AUTH, LEDGER | 1 each per account | id plan | same |
| STATEMENT | `C` per account | months touched by `START_DAY`, `DAYS` | §2.1; `src/wire/plan.rs` `months_touched` |
| APPROVAL | `N` per account, `1..65,535`; **v7: at most 2,047** | run parameter | `v7:…approval-parts-design.md:41` |
| REFUND | `F` per account, `0..65,535` (year: 66) | refunds | `ref:300` |
| DISPUTE | `D` per account, `0..65,535`, default 8 | disputes | `disp:…:22` |
| PARTY | `I + Q` per run | entry limits | `entry:304` |
| PAYOUT | `Q` (0..255, default 4) plus `ceil(C/k)` aged places per account | credit balance | `credit:95,272` |
| CHARGEBACK | `K` per account | chargebacks | `cb:353` |
| OFFER, OFFER_STATEMENT | `O` (0 or 1) and `O × C` per account (`O` is this page's letter) | second rate | `rate:237,241` |

- **Today:** `slot_count = 1 + A × (2 + C + N)`, at most `2^32 − 1` (`rules-design.md` §2.4; `plan.rs` `slot_count_of`; `consts.rs:42`). The ceiling comes from `u32` slot ids (`domain_id`); the engine takes `slot_count` as `u64` (`crates/nanocrick-core/src/state.rs:31`).
- **With the draft kinds:** `1 + A × (2 + C + N + F + D + payout + K + O × (1 + C)) + I + Q`. No page gives this whole sum; `entry:239` writes it with `F` and `D`. Image and table size are 64 bytes per slot.
- **A new slot kind or a larger number** changes `slot_count`, so no run changes into that version mid-year (`rules-design.md` §12 last paragraph; `ref:298`; `credit:266`; `entry:360`; `rate:` §4). Code that holds the kinds: `SlotKind`, `SlotId`, `locate`, `slots`, `slot_count_of` (`plan.rs`), `layout()` (`layout.rs`), `RunParams`. Records addressed to a new kind: settlement's list of addressed slots (`engine-design.md` §4.1) must hold it (`ref:` choice table; `cb:360`).

## 7. Operators and the chain

| Index | Operator | Slot mask | Scratch byte | Verdicts | From | Source |
|---|---|---|---|---|---|---|
| 0 | `card.edge` | none | none (**front of path takes byte 0**) | REJECT, PASS | v1 | `src/ops/edge.rs:14-16`; `engine-design.md:71` |
| 1 | `card.network` | `32..40` (tokens adds `48..56`) | 1 (route; v6 also who answers: values 1 to 4) | PASS | v1 | `src/ops/network.rs:11-15`; `v6:CY/engine/engine-design.md:109` |
| 2 | `card.limit` | `40..48` | 2 (1 within, 2 refused) | PASS | **v5** | `src/ops/limit.rs:11-15` |
| last (2, or 3 from v5) | `card.issuer` | `0..32` (tokens adds `56..64`) | none | EMIT, DROP | v1 | `src/ops/issuer.rs:16-18` |

- Order: `src/ops/chain.rs:9-28`. Versions 6 and 7 add no operator or mask; second rate and stand-in completed add none.
- Engine rules: at most **16** operators; operator `k` may claim only scratch byte `k`; masks pairwise disjoint (`crates/nanocrick-core/src/pipeline/mod.rs:689-698`). Only index 0 may REJECT, only the last may EMIT.
- Engine leaf: an operator added later goes between network and issuer, as `card.limit` does (`engine-design.md:126`). Partitions are compositions of the chain length (§2 there).
- `engine-design.md:74` has a garbled index cell, "2, at `R >= 5` 3".
- `tok:154` says the chain keeps three operators and four partitions; from v5 it has four operators.
- `entry:302` has `card.network` write on APPROVAL, which the engine leaf does not grant today.

## 8. Invariants, house rules, world properties, mutation kinds, concerns, ranks, exit codes

**Highest in use per branch**

| Series | cc/v5 | v6 | v7 | Drafts and provisional | Collision | Source |
|---|---|---|---|---|---|---|
| `V` | V30 (V26 to V30 are v4) | V30 | V30 | interest provisional V31 (uses V26 to V31) | interest V26 to V30 | `CY/rules/approval-life-design.md:97-101`; `int:…:186-191` |
| `VL` | VL5 | VL5 | VL5 | | none | `mid-year-rule-design.md:139` |
| `VS`, `VP` | none | VS6 | VP8 | | none | `stand-in-design.md:182-187`; `approval-parts-design.md:177-184` |
| `VI`, `DV` | | | | VI1 to VI6 ruled for interest; DV1 to DV13 disputes | none | `RULINGS-V8.md:10`; `disp:…` §7.1 |
| `HR-n` | HR-37 | HR-37 | HR-37 | interest provisional HR-37 to HR-43 | **HR-37** | `rules-design.md:1086`; `int:…:234-240` |
| `HR-L`, `HR-M` | L3, M9 | L3, M9 | **L10**, M9 | | none | `approval-life-design.md:136-138`; `approval-parts-design.md:240-246` |
| `HR-S`, `HR-I`, `HR-D`, `HR-W` | | S16 | | I ruled, unnumbered; D11 disputes; W9 wire edge | none | `stand-in-design.md:235-250`; `disp:…:149-159` |
| World `W` | W20 | W21 | W22 | | **W21** (v6, v7) | `CY/world/world-design.md` (v6 `:808`, v7 `:1364-1365`) |
| Mutation kinds | 53 in design; 46 in `cc/v5` code; 53 on `cc/v5-world` | 64 | 68 | none numbered later | **54 to 64** (v6 `advice_*`…; v7 `part_*`, `reversal_*`) | v6 `world-design.md:947-957`; v7 `:1375-1389`; `src/world/request.rs:9` |
| Draw concerns | 13 (code: 12) | 16 | 15 | | **14, 15** | v6 `:356-358`; v7 `:1336-1337`; `src/world/draw.rs:8` |
| Stream ranks (§5.1) | 6 | 7 (Advice) | 7 (Reversal) | | **7** | `world-design.md` v5 `:461-470`, v6 `:540`, v7 `:474` |
| Exit codes | 78 (in use 0, 1, 2, 64, 65, 66, 70, 74, 75, 78) | no new one | no new one | none | none | `CY/proof/proof-design.md:121-131`; `engine-design.md` §5.6 |

No page states an upper limit for any of these series.

## 9. Requirement-line ids per specs file (all `NC-GYM-CARD-…`)

| Facet | File (`CY/…-specs.md`) | Highest on cc/v5 | v6 took | v7 took | Collision |
|---|---|---|---|---|---|
| ENGINE-OPS | engine/engine | 078 | 079-099 | 079-089 | **079-089** |
| ENGINE-RUN | engine/engine | 227 | 228-234 | 228-235 | **228-234** |
| ENGINE-SETTLE | engine/engine | 088 | 089-092 | 089-094 | **089-092** |
| ENGINE-TICK | engine/engine | 038 | 039-045 | 039-043 | **039-043** |
| PROOF | proof/proof | 1317 | 1318-1375 | 1318-1373 | **1318-1373** |
| WORLD | world/world | 464 | 465-535 | 465-548 | **465-535** |
| RULES-STANDIN | rules/stand-in | none | 001-091 | | |
| RULES-LIFE | rules/approval-life, approval-parts | 037 | | 038-116 | |
| RULES-AUTH | rules/rules | 074 | | | interest provisional 055-056 |
| RULES-INV | rules/rules | 038 | | | (interest provisional 039-056) |
| RULES-SETTLE | rules/rules | 093 | | | interest provisional 092-110 (092-093) |
| RULES-STMT | rules/rules | 108 | | | interest provisional 102-124 (102-108) |
| RULES-WIRE | rules/rules | 149 | | | interest provisional 148-162 (148-149) |
| RULES-LIMIT | rules/mid-year-rule | 051 | | | |
| RULES-SWITCH | rules/mid-year-rule | 053 | | | |
| RULES-DISP | rules/disputes (provisional) | none | | | disputes 001-084 |

Ruled: interest takes a facet `INTEREST` (`RULINGS-V8.md`). Front of path, tokens and wire edge add no ids on their committed branches.

## 10. Rules-version numbers

**Code on `cc/v5`**

| Place | Accepts | Source |
|---|---|---|
| Wire constant, parameter check | 1 to 5 | `src/wire/consts.rs:6`; `src/wire/plan.rs:245` |
| Record kinds, layouts, chain, settlement | 1 to 5 | `record.rs:34,54`; `layout.rs` `layout()`; `chain.rs:23`; `src/settle/settlement.rs:385` |
| Oracle | 1 to 5 | `v5:gym/card-year/oracle/src/plan.rs:47` |
| World parameters and manifest | **1 to 4** | `src/world/params.rs:305-311,539-547`; `src/world/request.rs:62` |
| What a run follows | wire range **and** world knows it, so **1 to 4** | `src/run/inputs.rs:56` |
| Version 5 world | on `cc/v5-world` (`2f149e3c`), not merged into `cc/v5` | |
| Proof tables | no code 5, no `EXPIRED`, no `AFTER_END` | `src/proof/digest.rs:159-165` |

There is no one list: the known versions live in the places above.

**Numbers as now assigned** (`out/vfinal/PLAN.md:10-18`; `RULINGS-FOP.md:14`): 6 stand-in, 7 reversal and parts, 8 interest, 9 refunds, 10 front of path, 11 disputes, 12 tokens, 13 kinds of authorization, 14 credit balance, 15 second rate, 16 stand-in completed, 17 acquirers and entry limits, 18 statement, 19 chargebacks.

**Texts that say otherwise**

| Text | Says | Now | Lines |
|---|---|---|---|
| `int:decisions/interest.md` | version 4 | 8 | 7, 129, 137, 143 |
| `int:rules/interest-design.md`, `-examples.md`, `-specs.md` | version 4 | 8 | design 3, 8, 10, 14 on; examples 3, 9, 432-433; specs 3, 5, 25 |
| the interest branch's copy of `rules-design.md` | interest is version 4 | 8 | 870, 996 |
| `disp:rules/disputes-design.md`, `-examples.md`, `-specs.md` | version 4; kinds 6, 7 | 11; 9, 10 | design 3, 12, 18, 142; examples 3, 9; specs 5, 7, 23, 30 |
| `out/rulings/RULINGS-LIST.md` table | disputes 9 | 11 | 317 |
| `out/sk-refunds/RULINGS-REFUNDS.md` | disputes 10 | 11 | 10 |
| `out/vfinal/PLAN.md` | version 10 "with acquirers" | acquirers split off to 17 (`RULINGS-FOP.md`) | 11 |
| `entry:286` | two rules versions | the plan has one number, 17 | |

`pfop:` and `tok:` say "the next free number". Refunds says "expected 9" (`ref:294`), credit balance "14 as planned" (`credit:264`), chargebacks "planned as 19" (`cb:` §4), second rate 15 (`rate:` §4), stand-in completed 16 (`stc:360`), kinds of authorization "the next one".

## 11. Conflicts

**Two claimants for one thing**

| # | What | Claimants | Source | Ruled? |
|---|---|---|---|---|
| 1 | `APPROVAL 36..40` | added_amount (kinds of authorization); acquirer at `36..38` (entry limits); late_not_honoured (chargebacks, which notes it is "asked for twice") | `auth:352`; `entry:302`; `cb:356` | no |
| 2 | REFUND `20..28`, `60..64`; a `legs` bit; `state` values | kinds of authorization; credit balance | `auth:355`; `credit:289` | no |
| 3 | Record kinds 12 and up | tokens, kinds of authorization, credit balance (2), second rate, stand-in completed, chargebacks (2) | §1 | no; numbers go by landing order (`RULINGS-LIST.md` §5, N3) |
| 4 | Mutation kinds 54-64, concerns 14-15, rank 7, W21, requirement ids | v6, v7 (both on v5) | §8, §9 | rulings pages leave renumbering to merges for break numbers; nothing read rules on these |
| 5 | `STATEMENT.flags` bit 1 | interest, disputes | `int:…:44`; `disp:…:62` | yes: interest 1, disputes 2 |
| 6 | `APPROVAL` byte 51 | refunds, disputes | `ref:296`; `disp:…:62` | yes: refunds; disputes reworked |
| 7 | Record kinds 6, 7 | disputes text against built `LIMIT_SET` and v6 `ADVICE` | §1 | yes: disputes 9, 10 |
| 8 | V26-V31, HR-37 | interest provisional against v4 and v3 | §8 | yes: VI, HR-I |
| 9 | Slot ids "after the approvals" | DISPUTE and REFUND both; PARTY "after all others"; PAYOUT, CHARGEBACK and OFFER order not stated | `disp:…:22`; `ref:300`; `entry:304` | no |
| 10 | Response codes 11 to 14 | entry limits (11 expected), stand-in completed (two of the four) | `entry:341`; `stc:391` | no |

**A design sentence reserving bytes that another area was given**

| Reservation | Says | Given or claimed to | Source |
|---|---|---|---|
| AUTH and APPROVAL `32..40`, payload `16..32` | stand-in | v6 uses AUTH `32..39` and payload `16..20` only and releases the rest; refunds `32..36`, entry limits and others `36..40`; front of path `20..32` | `v5:…rules-design.md` §12; `v7:…rules-design.md:1105` still holds it; `v6:…stand-in-design.md:72` |
| APPROVAL `32..40` mask | `card.network`'s zone | refunds and kinds of authorization have settlement write there; entry limits has the network write `36..38` | `engine-design.md:72` |
| APPROVAL `1`, `51` | "a later area that keeps something on an approval" (v7); reversal and parts (v5, v6) | front of path and entry limits (`1`); refunds (`51`) | `v7:…rules-design.md:1106`; `v5:` §12 |
| AUTH `46..48` | a further rule added to a running year | entry limits | `rules-design.md` §12 |
| Payload `32..64` | tokens | kinds of authorization (3 bytes from `33`), entry limits (2 bytes, unfixed) | §2 |
| AUTH `6..8`, LEDGER `57`, STATEMENT `56..64` | the rest of the account | interest (consistent) | `rules-design.md` §12 |
| LEDGER `40..48` | both "rest of the account" and "rule added to a running year"; open question 6 | interest takes it | `rules-design.md` §12, §16; `RULINGS-LIST.md` §5 |
| LEDGER `40..48` under `card.limit`'s mask | the mask lets the operator write interest_sum; only requirement `ENGINE-OPS-064` forbids it | | `engine-design.md:76,150`; `int:…` §7 |
| WORLD `32..64` | clearing and settlement positions | chargebacks takes 8 for another sum; entry limits keeps positions in PARTY slots instead | `cb:355`; `entry:81-106` |

## 12. Not established

- Payload offsets of the six kinds listed last in §2, and the unstated REFUND payload bytes.
- Field widths in PAYOUT; bit numbers in REFUND `marks`; the offset of `acquirer` and of the three bytes of kinds of authorization.
- The claims of statement completeness (nothing committed). `stand-in-design.md:319` names "one free byte" on AUTH (`39`) for limits over a multi-day outage, the byte entry limits claims; the stand-in completed draft recommends byte `38` instead.
- Field offsets of the second rate's two slot kinds and record; names of the stand-in completed record kind and codes.
- The untracked front-of-path design was not read: its offsets here are from the provisional draft and the rulings.
- Whether drafts committed after 13:15 changed a claim.
