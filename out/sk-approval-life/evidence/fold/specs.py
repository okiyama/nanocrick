import sys, struct; sys.path.insert(0,'/home/claude/nc/scratch/sk-approval-life/model')
from gen import rec,T
L=[]; n=0
def h(t): L.append(('h',t))
def p(t): L.append(('p',t))
def s(t,src='house rule'):
    global n; n+=1; L.append(('s',f"- [ ] **NC-GYM-CARD-RULES-LIFE-{n:03d}** — {t} *Source: {src}.*"))
W4="Where the run parameter `R` is 4 or higher, "; O4="Where the run parameter `R` is 4, "; W5="Where the run parameter `R` is 5, "
TPR="Transaction Processing Rules "
DL="then the card year shall dead-letter it with `dlq_reason = 11` and `dlq_op_index = 0`."
HC="if a data record (`status_flag = 0x01`) passes every host check and is a "
STATE="`APPROVAL.state` (`u8` at byte 48)"; LEGS="`APPROVAL.legs` (`u8` at byte 0)"; FL="`APPROVAL.flags` (`u8` at byte 50)"; HOLD="`APPROVAL.hold` (`u32` at byte 52)"; POSTED="`APPROVAL.posted` (`u32` at byte 56)"; SET="`APPROVAL.settled_s` (`u32` at byte 60)"; REQ="`APPROVAL.request_amount` (`u32` at byte 4)"; CLR="`APPROVAL.clearing_amount` (`u32` at byte 16)"; PARTS="`APPROVAL.parts` (`u32` at byte 24)"; REV="`APPROVAL.reversed_amount` (`u32` at byte 28)"
CH="`LEDGER.confirmed_holds` (`i64` at byte 8)"
h("LIFE: run parameters")
s("If the run parameter `R` (the rules version the run follows) is none of 1, 2, 3, 4 and 5, then the card year shall refuse the run.")
s(W4+"if the run parameter `HOLD_DAYS` (the term of a hold, in days) lies outside `1 ..= 3,660`, then the card year shall refuse the run.")
s(W5+"if the run parameter `N` (approval slots per account) is greater than 2,047, then the card year shall refuse the run.")
s(W4+"when `HOLD_DAYS` is in `1 ..= 3,660`, `N` is in `1 ..= 65,535` where `R` is 4 and in `1 ..= 2,047` where it is 5, and every other run parameter is in the range that `WIRE-008` gives for `R = 3`, `1 + A × (2 + C + N) <= 2^32 − 1` included, the card year shall accept the run parameters.")
s(W4+"when the flags or the named parameter set from which the manifest of a run is made give no value for `HOLD_DAYS`, the card year shall state the value 7 for it in that manifest.","house rule; the figure is that of "+TPR+"2.7 and 2.8 for a final authorization of a purchase")
s(W4+"if the manifest of a run states no value for `HOLD_DAYS`, then the card year shall refuse the run.")
s("Where the run parameter `R` is 3 or lower, if a program is handed a value for `HOLD_DAYS` other than by a manifest, as in the oracle's `Params`, then the card year shall give the outcome that these rules define without it, whatever the value.")
s("When two runs of one stream have the same run parameters, `RUN_TAG` included, except that `R` is 3 in one and 4 in the other, and no approval of the run with `R = 4` has "+STATE+" 4 (`EXPIRED`) after any TICK, the card year shall produce equal egress, equal dead letters and equal slots.")
s("When two runs of one stream have the same run parameters, `RUN_TAG` included, except that `R` is 4 in one and 5 in the other, and the stream contains no data record with `category_code` 6 and no `CLEARING` record with a non-zero byte among record bytes 80 to 81, the card year shall produce equal egress, equal dead letters and equal slots, except "+PARTS+" and bit 2 of "+LEGS+".")
s("Where a program records the version of the rules it follows, in a manifest, a report or its output, it shall record the run parameter `R` (1 to 5), in a manifest as the value of its line `rules_version`.")
h("LIFE: records")
s(W5+"the card year shall treat a data record with `category_code = 6` as a `REVERSAL`, whose `domain_id` is an APPROVAL slot.",TPR+"2.11 for the message; house rule for its form")
s(W5+"the card year shall take the `primary_value` (`i64` at record byte 24) of a `REVERSAL` record as the total, in cents, that has been reversed of the approval so far, not as an amount to add to earlier reversals and not as the amount that remains approved.","house rule; the message of "+TPR+"2.11 states the amount that remains")
s(W5+"the card year shall read the payload of a `REVERSAL` record as `account_slot` (`u32` at record byte 64), `approval_slot` (`u32` at record byte 68), `merchant` (`u32` at record byte 72), `mcc` (`u16` at record byte 76), `issuer` (`u16` at record byte 78) and 48 bytes that must be zero (record bytes 80 to 127).")
s(W5+"the card year shall read the payload of a `CLEARING` record as `account_slot` (`u32` at record byte 64), `approval_slot` (`u32` at record byte 68), `merchant` (`u32` at record byte 72), `mcc` (`u16` at record byte 76), `issuer` (`u16` at record byte 78), `part` (`u8` at record byte 80), `more` (`u8` at record byte 81) and 46 bytes that must be zero (record bytes 82 to 127).",TPR+"2.10.1.1 for several clearings with a marked last one; house rule for the bytes")
s(W5+"the card year shall take a `CLEARING` record as part number `part` of its approval's clearing, with `primary_value` (`i64` at record byte 24) the amount of that part alone in cents, `more = 0` marking the final part and `more = 1` a part that others may follow, so that a `CLEARING` with zero in record bytes 80 and 81 is part 0 and final.",TPR+"2.10.1.1; house rule for the encoding")
s("If a data record (`status_flag = 0x01`) passes every host check and has a `category_code` (`u16` at record byte 20) other than 1 to 5 where the run parameter `R` is 4, or other than 1 to 6 where it is 5, "+DL)
C=HC+"`CLEARING` (`category_code = 4`) "; V=HC+"`REVERSAL` (`category_code = 6`) "
s(W5+C+"whose `part` (`u8` at record byte 80) is greater than 31, "+DL)
s(W5+C+"whose `more` (`u8` at record byte 81) is neither 0 nor 1, "+DL)
s(W5+C+"with a non-zero byte among record bytes 82 to 127, "+DL)
s(W5+V+"whose `domain_id` (`u32` at record byte 16) is not an APPROVAL slot (`1 + 2A + A × C ..= slot_count − 1`), "+DL)
s(W5+V+"whose `account_slot` (`u32` at record byte 64) is not an AUTH slot (`1 ..= A`), "+DL)
s(W5+V+"whose `approval_slot` (`u32` at record byte 68) is not an APPROVAL slot of the account that its `account_slot` (`u32` at record byte 64) names, "+DL)
s(W5+V+"whose `domain_id` (`u32` at record byte 16) differs from its `approval_slot` (`u32` at record byte 68), "+DL)
s(W5+V+"with a non-zero byte among record bytes 80 to 127, "+DL)
s(W5+"when a `REVERSAL` record is checked, the card year shall not reject it on account of any value of `merchant` (`u32` at record byte 72), `mcc` (`u16` at record byte 76) or `issuer` (`u16` at record byte 78).")
s(W5+"when a `REVERSAL` or `CLEARING` record (`category_code` 6 or 4) passes every host check, has bit 0 (`CRC_PRESENT`) of `record_flags` set, `OPEN_NS <= timestamp_ns < END_NS`, `1 <= primary_value <= 99,999,999`, `secondary_value = 0`, an `account_slot` and an `approval_slot` of one account, `domain_id` equal to `approval_slot`, for a `CLEARING` a `part` of at most 31 and a `more` of 0 or 1, and zero in the payload bytes that must be zero, the card year shall accept it and not dead-letter it.")
s(W5+"the card year shall take the account and the request number of an accepted `REVERSAL` record from the slot id in its `approval_slot` (`u32` at record byte 68), as `WIRE-115` does for a `CLEARING`.")
def kat(what,b,c):
    x=b.hex(); q=' '.join(x[i:i+32] for i in range(0,192,32))
    s(W5+f"the card year shall encode with run parameters `A = 2`, `START_DAY = 21,184`, `DAYS = 31`, `N = 4`, `I = 4` {what}, merchant 77, category 5411, issuer 1, with `status_flag = 0x01`, `layout_id = 0xA0` and `record_flags = 0x01`, as the record bytes `{q}` followed by 32 zero bytes, whose `record_crc32` is `0x{c:08X}`.")
P=lambda *e: struct.pack('<IIIHH',1,7,77,5411,1)+bytes(e)
kat("the `REVERSAL` of account 0 for request number 0 (account slot 1, approval slot 7), 10,000 cents, `sequence_id` 20, `timestamp_ns` 1,830,429,000,000,000,000 (2028-01-02T12:30:00Z)",*rec(20,T(2,12,30),7,6,10000,P()))
kat("the `CLEARING` of account 0 for request number 0 (account slot 1, approval slot 7), `part` 1, `more` 0, 18,000 cents, `sequence_id` 21, `timestamp_ns` 1,830,601,800,000,000,000 (2028-01-04T12:30:00Z)",*rec(21,T(4,12,30),7,4,18000,P(1,0)))
kat("the `CLEARING` of account 0 for request number 0 (account slot 1, approval slot 7), `part` 0, `more` 1, 12,000 cents, `sequence_id` 22, `timestamp_ns` 1,830,429,000,000,000,000 (2028-01-02T12:30:00Z)",*rec(22,T(2,12,30),7,4,12000,P(0,1)))
h("LIFE: slots")
s(W5+"the card year shall lay out bytes 24 to 31 of an APPROVAL slot as "+PARTS+" and "+REV+", and every other byte as `WIRE-106` does.")
s("Where the run parameter `R` is 4 or lower, the card year shall keep bytes 24 to 31 of every APPROVAL slot zero at all times.")
s("The card year shall encode "+STATE+" as 0 `PENDING`, 1 `OPEN`, 2 `CLEARED`, 3 `DECLINED`, 4 `EXPIRED` where the run parameter `R` is 4 or higher, and 5 `REVERSED` where it is 5, and never hold another value there.")
s(W4+"the card year shall use bit 0 of "+FL+" for `NO_APPROVAL`, bit 1 for `OVER_CLEARED` and bit 2 for `AFTER_END`, and keep bits 3 to 7 zero.")
s(W5+"the card year shall use bit 0 of "+LEGS+" for \"an accepted `AUTH_RECORD` was received\", bit 1 for \"at least one part was taken\", bit 2 for \"a final part was taken\", bit 3 for \"a second final part was taken\" and bit 4 for \"an accepted `REVERSAL` was received\", and keep bits 5 to 7 zero.")
s(W5+"the card year shall use bit `k` (`0 <= k <= 31`) of "+PARTS+" for \"part `k` was taken\".")
s(W5+"the card year shall keep `LEDGER.posted_balance` (`i64` at byte 0) within `−65,535 × 99,999,999 ..= 32 × N × 99,999,999 + C × 65,535`.")
s(W5+"the card year shall keep each of "+CLR+" and "+POSTED+" within `0 ..= 32 × 99,999,999`.")
h("LIFE: intake of a clearing (version 5)")
AC=W5+"when an accepted `CLEARING` record (`category_code = 4`) with `part = k` is addressed to an APPROVAL slot whose bit `k` of "+PARTS+" is clear, whatever the slot's `state`, `response` and `legs`, the card year shall "
S10=TPR+"2.10.1.1 for several clearings against one approval; house rule for the arithmetic"
s(AC+"*take* the part: set that bit, leaving the other bits of `parts` unchanged.",S10)
s(AC+"add the record's `primary_value` to "+CLR+".",S10)
s(AC+"set `APPROVAL.clearing_s` (`u32` at byte 20) to `(timestamp_ns − OPEN_NS) / 1,000,000,000` of the record, truncated, also when an earlier part carried a later timestamp.")
s(AC+"set bit 1 of "+LEGS+".")
s(AC+"set bit 2 of "+LEGS+" if the record's `more` (`u8` at record byte 81) is 0 and bit 2 was clear before the record.",TPR+"2.10.1.1")
s(AC+"set bit 3 of "+LEGS+" if the record's `more` (`u8` at record byte 81) is 0 and bit 2 was set before the record.")
s(AC+"leave bits 2 and 3 of "+LEGS+" unchanged if the record's `more` (`u8` at record byte 81) is 1.")
s(W5+"when an accepted `CLEARING` record (`category_code = 4`) with `part = k` is addressed to an APPROVAL slot whose bit `k` of "+PARTS+" is set, the card year shall leave every byte of the slot unchanged, whatever the record's amount, timestamp and `more`.","house rule, as `AUTH-046`")
s(W5+"when an accepted `CLEARING` record (`category_code = 4`) is applied, the card year shall change no byte of the addressed slot other than bytes 0 and 16 to 27.")
h("LIFE: intake of a reversal (version 5)")
AR=W5+"when an accepted `REVERSAL` record (`category_code = 6`) is applied, whatever the `state`, `response` and `legs` of the APPROVAL slot it addresses, the card year shall "
s(AR+"set "+REV+" to the greater of its value and the record's `primary_value`, also when that exceeds "+REQ+" and also when no `AUTH_RECORD` has been received.")
s(AR+"set bit 4 of "+LEGS+", leaving its other bits unchanged.")
s(AR+"change no byte of that slot other than bytes 0 and 28 to 31.")
s(AR+"write nothing to egress for it.")
s(AR+"leave `AUTH.open_to_buy` (`i64` at byte 8) and "+CH+" of the account unchanged on its behalf until the next effective TICK.","house rule; a settlement period of at most 3,600 seconds keeps the release within the 60 minutes of "+TPR+"2.11.2")
h("LIFE: the order of a settlement step")
s(O4+"when a settlement step reaches an approval, the card year shall apply to it, in this order, the confirm rule, the post rule and the expiry rule, each on the slot as the rule before left it, and keep the rest of the order of `SETTLE-009`.")
s(W5+"when a settlement step reaches an approval, the card year shall apply to it, in this order, the confirm rule, the post rule, the release rule, the over-clearing rule and the expiry rule, each on the slot as the rule before left it, and keep the rest of the order of `SETTLE-009`.")
s(W4+"the card year shall apply the confirm rule as `SETTLE-023` to `SETTLE-030` state it, with the whole "+REQ+" as the hold, also when "+REV+" is not 0.")
s(W4+"when a settlement step applies the confirm rule to an approval, the card year shall set "+SET+" to the stored second of the step's `S`.","house rule, as `SETTLE-047`")
h("LIFE: the expiry rule")
EX=W4+"when a settlement step that closes at least one day applies the expiry rule to an approval with "+STATE+" = 1 (`OPEN`) for which `now − settled_s >= HOLD_DAYS × 86,400`, with `now` the stored second of the step's `S` and `settled_s` the `u32` at byte 60, evaluated on exact integers, the card year shall "
SX="house rule; that a hold ends a set time after the approval follows "+TPR+"2.8"
s(EX+"set `state` to 4 (`EXPIRED`).",SX)
s(EX+"subtract the approval's "+HOLD+", as the rules before left it, from "+CH+" of its account.",SX)
s(EX+"set "+HOLD+" to 0 after it has been subtracted.",SX)
s(EX+"set `settled_s` to `now`.")
s(EX+"leave "+POSTED+", "+FL+", `LEDGER.posted_balance` (`i64` at byte 0), `LEDGER.cycle_purchases` (`i64` at byte 16) and `LEDGER.cycle_purchase_count` (`u16` at byte 26) as the rules before left them.")
s(W4+"when a settlement step closes no day, the card year shall expire no approval, however old its hold is.")
s(W4+"when a settlement step applies the expiry rule to an approval in "+STATE+" 1 (`OPEN`) for which `now − settled_s < HOLD_DAYS × 86,400`, the card year shall leave its `state` and "+HOLD+" as the rules before left them.")
s(W4+"when a settlement step confirms an approval, the card year shall not expire that approval in the same step, however old the request is and however many days the step closes.")
s(W4+"the card year shall expire no approval whose "+STATE+" is other than 1 (`OPEN`), so that an approval without its `AUTH_RECORD` record stays `PENDING`.")
s(W5+"when a settlement step posts to an approval that stays in "+STATE+" 1 (`OPEN`) after the release rule, the card year shall leave its "+SET+" unchanged by the posting, so that the term still runs from the step that confirmed the approval.",TPR+"2.8 and 2.10.1.1: the period runs from the approval, and a partial presentment does not restart it")
s(W4+"when a settlement step expires approvals of an account, the card year shall include the released amounts in the `AUTH.open_to_buy` (`i64` at byte 8) that `SETTLE-050` sets in the same step.")
h("LIFE: the post rule in version 4")
PX=O4+"when the post rule of a settlement step reaches an approval with "+STATE+" = 4 (`EXPIRED`), bit 1 of "+LEGS+" set and "+POSTED+" = 0, the card year shall "
SL="house rule; comment 56(b)(2)-1 to 12 CFR 1026.56 allows an issuer to pay a transaction that exceeds the credit limit, without a fee"
s(PX+"post "+CLR+" in full, by `SETTLE-032` to `SETTLE-035`, whatever the account's open-to-buy.",SL)
s(PX+"leave `state` at 4.")
s(PX+"set "+FL+" to 4 (`AFTER_END` alone) if `clearing_amount` `<=` "+REQ+", and to 6 (`AFTER_END` and `OVER_CLEARED`) if it is greater.")
s(PX+"leave "+CH+" unchanged on behalf of this approval.")
s(PX+"set "+SET+" to the stored second of the step's `S`.")
s(O4+"when the post rule reaches an approval in "+STATE+" 0, 1 or 3, the card year shall act as `SETTLE-032` to `SETTLE-048` and `SETTLE-056` state.")
h("LIFE: the post rule in version 5")
PV=W5+"when the post rule of a settlement step reaches an approval whose `d = clearing_amount − posted` ("+CLR+", "+POSTED+"; exact integers, values before the rule) is greater than 0, the card year shall "
s(PV+"add `d` to `posted`, whatever the approval's `state`, also when `posted` then exceeds what was approved.",SL)
s(PV+"add `d` to `LEDGER.posted_balance` (`i64` at byte 0) of the account.")
s(PV+"add `d` to `LEDGER.cycle_purchases` (`i64` at byte 16) of the account.")
s(PV+"add 1 to `LEDGER.cycle_purchase_count` (`u16` at byte 26) of the account, once for the step, however many parts were taken since the last one.")
s(PV+"set "+SET+" to the stored second of the step's `S` if `state` was other than 1 (`OPEN`) before the rule.")
s(PV+"set "+STATE+" to 2 (`CLEARED`) if it was 0 (`PENDING`) before the rule, whether or not a final part was taken.")
s(PV+"leave "+STATE+" unchanged by this rule if it was other than 0 (`PENDING`) before it.")
s(PV+"set bit 0 (`NO_APPROVAL`) of "+FL+" if `state` was 0 (`PENDING`) or 3 (`DECLINED`) before the rule.")
s(PV+"set bit 2 (`AFTER_END`) of "+FL+" if `state` was 2 (`CLEARED`), 4 (`EXPIRED`) or 5 (`REVERSED`) before the rule.","house rule; "+TPR+"2.10.1.1 allows no clearing after the final one, and 2.8 counts an amount past its period as zero")
s(PV+"leave every bit of "+FL+" that no line of this section sets for the case as it was.")
s(W5+"when the post rule reaches an approval whose `clearing_amount` equals its `posted`, the card year shall change nothing on its behalf by this rule.")
h("LIFE: the release rule (version 5)")
p("`stands = max(0, request_amount − reversed_amount)`, from the `u32` at bytes 4 and 28 of the slot, on exact integers, is what the approval still stands at. `rest` is 0 when bit 2 of `legs` (a final part was taken) is set, and otherwise `max(0, stands − posted)` with `posted` as the post rule left it.")
RL=W5+"when the release rule of a settlement step reaches an approval with "+STATE+" = 1 (`OPEN`), the card year shall "
S11=TPR+"2.10.1.1 and 2.11 for the release of what is cleared, closed or reversed; house rule for the arithmetic"
s(RL+"subtract `hold − rest` from "+CH+" of its account, with `hold` the `u32` at byte 52 before the rule.",S11)
s(RL+"set "+HOLD+" to `rest`.",S11)
s(RL+"leave `state` at 1 if `rest` is greater than 0.")
s(RL+"set `state` to 2 (`CLEARED`) if `rest` is 0 and "+POSTED+" is not 0.")
s(RL+"set `state` to 5 (`REVERSED`) if `rest` is 0 and "+POSTED+" is 0.")
s(RL+"set "+SET+" to the stored second of the step's `S` if `rest` is 0.")
s(RL+"leave "+SET+" unchanged by this rule if `rest` is greater than 0, so that a partial reversal does not renew the term.",TPR+"2.8 and 2.9: only a further preauthorization extends the period")
s(W5+"when the release rule reaches an approval whose "+STATE+" is not 1 (`OPEN`), the card year shall change nothing on its behalf by this rule, whatever its "+REV+".")
s(W5+"when a `REVERSAL` has been received for an approval, the card year shall subtract nothing from `LEDGER.posted_balance` (`i64` at byte 0) and nothing from "+POSTED+" on its account.","house rule; a refund of a posted purchase is a message of its own, 12 CFR 1026.12(e)(2)")
h("LIFE: the over-clearing rule (version 5)")
s(W5+"when a settlement step applies the over-clearing rule to an approval with "+STATE+" 2, 4 or 5, bit 0 (`NO_APPROVAL`) of "+FL+" clear and "+POSTED+" greater than `stands`, the card year shall set bit 1 (`OVER_CLEARED`) of `flags`, also when nothing was posted in this step.")
s(W5+"when the over-clearing rule reaches an approval for which one of these conditions does not hold, the card year shall leave "+FL+" unchanged by this rule.")
s(W4+"once a bit of "+FL+" is set, the card year shall never clear it.")
s(W4+"when a settlement step changes neither "+STATE+" nor "+POSTED+" of an approval, the card year shall leave its "+SET+" unchanged, also when it lowers its "+HOLD+" or sets a bit of its "+FL+".")
s(W4+"when a settlement step changes `state`, `hold` and `posted` of no approval of an account, closes no cycle of it, finds its `LEDGER.payments_window` (`u48` at byte 32) at 0 and closes no day that is the `STATEMENT.due_day` (`u32` at byte 32) of its last statement, the card year shall leave every byte of the account's LEDGER slot unchanged.")
h("LIFE: what does not depend on order")
s(W5+"when two streams contain the same accepted `AUTH_DECIDE`, `AUTH_RECORD`, `CLEARING` and `REVERSAL` records of one approval, no two of its `CLEARING` records having one `part` and different amounts, each at least once, in any order, any number of times and with any TICKs between them, and an effective TICK stands after all of them in both, the card year shall hold after that TICK the same "+POSTED+", "+CLR+", "+PARTS+" and "+REV+" for both.")
h("LIFE: invariants")
p("Each line is one predicate over the table at a barrier and the run parameters; the second and the third read the table of an earlier barrier as well. *Clean* is used as in `INV-014`.")
BAR="when a CHECKPOINT is accepted in any stream (a barrier), "; B4=W4+BAR; B5=W5+BAR; B4o=O4+BAR; C5=W5+"when a CHECKPOINT is accepted at a clean barrier, "
s(B4+"each APPROVAL slot with "+STATE+" = 1 (`OPEN`) shall satisfy `(D − OPEN_NS) / 1,000,000,000 − settled_s < HOLD_DAYS × 86,400`, with `D = (p / DAY_NS) × DAY_NS`, `p` the `WORLD.last_settle_ns` (`u64` at byte 8) or `START_NS` when that is 0, and `settled_s` the `u32` at byte 60: no open approval has reached its term by the last closed day.")
s(B4+"each approval with "+STATE+" 1 (`OPEN`) at an earlier barrier of the stream and 4 (`EXPIRED`) at this one shall have "+SET+" at this barrier at least `HOLD_DAYS × 86,400` greater than at the earlier one: no hold expires too soon.")
s(B4+"the "+STATE+" of an approval shall differ from that at an earlier barrier of the stream only by a move from 0 to another state or from 1 to 2, 4 or 5, with 5 only where `R` is 5; and no byte of a STATEMENT slot whose `STATEMENT.status` (`u8` at byte 40) was 1 at the earlier barrier shall differ.")
s(B4o+"bit 2 (`AFTER_END`) of "+FL+" shall be set if and only if "+STATE+" is 4 (`EXPIRED`) and "+POSTED+" is not 0.")
s(B4+"each APPROVAL slot with "+STATE+" 4 or 5 shall have bit 0 of "+LEGS+" set, `APPROVAL.response` (`u8` at byte 49) = 1, "+HOLD+" = 0 and bit 0 (`NO_APPROVAL`) of "+FL+" clear.")
s(B4o+"each APPROVAL slot with bit 1 (`OVER_CLEARED`) of "+FL+" set shall have "+STATE+" 2 or 4, `APPROVAL.response` (`u8` at byte 49) = 1, "+POSTED+" `>` "+REQ+" and bit 0 (`NO_APPROVAL`) clear.")
s(B5+"each APPROVAL slot shall have "+HOLD+" non-zero if and only if "+STATE+" is 1 (`OPEN`), with, in state 1, bit 0 of "+LEGS+" set, `APPROVAL.response` (`u8` at byte 49) = 1, "+FL+" = 0 and `hold + posted <= request_amount` ("+POSTED+", "+REQ+").")
s(C5+"each APPROVAL slot with "+STATE+" = 1 (`OPEN`) shall have bit 2 of "+LEGS+" clear and `hold = request_amount − reversed_amount − posted` (the `u32` at bytes 52, 4, 28 and 56).")
s(B5+"each APPROVAL slot shall have "+POSTED+" at most "+CLR+", 0 in state 0 (`PENDING`) and not 0 in state 2 (`CLEARED`).")
s(C5+"each APPROVAL slot shall have "+POSTED+" equal to "+CLR+", and not have "+STATE+" = 0 together with bit 0 of "+LEGS+" set and `APPROVAL.response` (`u8` at byte 49) non-zero.")
s(B5+"each APPROVAL slot, with `c` the number of bits set in "+PARTS+", shall have `c <= clearing_amount <= c × 99,999,999` ("+CLR+"), bit 1 of "+LEGS+" set if and only if `c > 0`, bit 2 set only if bit 1 is, bit 3 set only if bit 2 is and `c >= 2`, and bit 4 set if and only if "+REV+" is not 0.")
s(B5+"each APPROVAL slot with bit 1 (`OVER_CLEARED`) of "+FL+" set shall have "+STATE+" 2, 4 or 5, `APPROVAL.response` (`u8` at byte 49) = 1, bit 0 (`NO_APPROVAL`) clear and "+POSTED+" `> max(0, request_amount − reversed_amount)` (the `u32` at bytes 4 and 28).")
s(C5+"each APPROVAL slot with "+STATE+" 2, 4 or 5, bit 0 (`NO_APPROVAL`) of "+FL+" clear and "+POSTED+" `> max(0, request_amount − reversed_amount)` (the `u32` at bytes 4 and 28) shall have bit 1 (`OVER_CLEARED`) of `flags` set.")
s(B5+"each APPROVAL slot with bit 2 (`AFTER_END`) of "+FL+" set shall have "+STATE+" 2, 4 or 5 and "+POSTED+" not 0.")
s(B5+"each APPROVAL slot with "+STATE+" = 5 (`REVERSED`) shall have "+REV+" `>=` "+REQ+", and "+FL+" 0 when "+POSTED+" is 0 and 6 when it is not.")
s(B4+"the reserved bytes shall be zero as `INV-013` states for `R = 3`, except that where `R` is 5 bytes 24 to 31 of an APPROVAL slot are not reserved.")
s(W4+"when a checker of the card year's invariants is given the bytes of one table, it shall be given `HOLD_DAYS` beside the run parameters that `INV-021` names.")
s("Where the run parameter `R` is 3 or lower, a checker of the card year's invariants shall evaluate no invariant of this section and name none, neither as evaluated nor as skipped.")
s(W4+"where every accepted `CLEARING` record of a stream stands after both an `AUTH_DECIDE` record for the same `approval_slot` that the run writes to egress and the first accepted `AUTH_RECORD` record for that slot, no accepted `CLEARING` stands after an effective TICK that ended its approval, and no approval is cleared for more than it stands at at the end of the stream, "+FL+" of every APPROVAL slot shall be 0 at every barrier.")
intro='''Provisional: built on the draft's recommended option. Julian has not ruled.

# rules — EARS Specs for the Life of an Approval (`NC-GYM-CARD-RULES-LIFE`)

Design: `approval-life-design.md`. Decision draft: `../decisions/approval-life.md`. Base: `rules-specs.md`. Markers: `[x]` implemented, `[ ]` active gap, `[D]` deferred.

**What these lines cover.** Rules version 4 is version 3 with expiry. Rules version 5 is version 4 with reversal and clearing in parts. For a run with `R` 4 or 5, every line of `rules-specs.md` holds that names no version or whose condition is "3 or higher" or "2 or higher", with the exceptions of the next table. A run with `R` 1 to 3 is governed by `rules-specs.md`, and by the lines here that name such a run.

| Lines of `rules-specs.md` | For runs with `R` 4 | For runs with `R` 5 |
|---|---|---|
| `WIRE-008`, `WIRE-013`, `WIRE-124` | replaced by "run parameters" | the same; `WIRE-004` is narrowed as well |
| `WIRE-143`, which names `R = 3` | holds, read as "3 or higher" | the same |
| `WIRE-023`, the bound of `posted_balance` | holds | replaced by "slots" |
| `WIRE-038`; `WIRE-040`, `WIRE-082` and `WIRE-083` for a `CLEARING` | hold | replaced by "records" |
| `WIRE-070` | replaced by "records" | the same |
| `WIRE-106`, `WIRE-110` | hold | replaced by "slots" |
| `WIRE-108`, `WIRE-111` | replaced by "slots" | the same |
| `AUTH-042` to `AUTH-046`; `AUTH-048` for a `CLEARING` | hold | replaced by "intake of a clearing" |
| `SETTLE-009`, the rules applied to one approval | replaced by "the order of a settlement step" | the same |
| `SETTLE-031` | holds | replaced by the post, release and over-clearing rules |
| `SETTLE-032` to `SETTLE-047`, `SETTLE-056` | hold for states 0, 1 and 3; state 4 is added | replaced by the confirm line under "order" and the post, release and over-clearing rules |
| `SETTLE-048`, `SETTLE-058` | replaced by the lines that end "the over-clearing rule" | the same |
| `INV-008`, `INV-009`, `INV-016` | hold | replaced by "invariants" |
| `INV-011`, `INV-013`, `INV-018`, `INV-024`, and the list of parameters in `INV-021` | replaced by "invariants" | the same |

**Who is bound.** As in `rules-specs.md`. The lines about manifests, recorded versions, the encoder and the checker do not bind the oracle. The oracle receives `HOLD_DAYS` as the field `hold_days: u32` of its `Params`; in a manifest it is the line `hold_days`.

**Words and notation** are those of `rules-specs.md`. In addition: a *settlement step* is the work done at an effective TICK (`SETTLE-002`), and `S` is that TICK's timestamp. The step *closes a day* when `S / DAY_NS > p / DAY_NS`, with `p` the `WORLD.last_settle_ns` (`u64` at byte 8) before the step, or `START_NS` when that is 0. The *stored second* of `S` is `(S − OPEN_NS) / 1,000,000,000`, truncated. An approval has *ended* when its `state` is 2, 3, 4 or 5.

**Sources.** Each line ends with its source. "House rule" means the card year's own. "Transaction Processing Rules" is the public Mastercard manual of 9 June 2026, opened through a summarising reader and not as text (`approval-life-design.md` §11).

'''
out=intro; prev=None
for k,t in L:
    if k=='h': out+=('' if prev is None else '\n')+f"## {t}\n\n"
    elif k=='p': out+=t+"\n\n"
    else: out+=t+"\n"
    prev=k
open('/home/claude/nc/wt/sk-approval-life/docs/intent/gym/card-year/rules/approval-life-specs.md','w').write(out); print(n)
