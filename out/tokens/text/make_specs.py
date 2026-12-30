"""Writes tokens-specs.md and the specification map of tokens-design.md from one list, so ids, sections and citations agree."""
import re, sys
sys.path.insert(0, '/home/julian/Projects/nanocrick-v12-text/gym/card-year/third-model/tokens')
sys.dont_write_bytecode = True
import tokens_examples as ex
from tokens_a import u
R = '/home/julian/Projects/nanocrick-v12-text/docs/intent/gym/card-year/rules/'
issue, leg = ex.known()
hx = lambda b: ' '.join(b[i:i + 4].hex() for i in range(0, len(b), 4))
W = 'Where the run parameter `R` is 12 or higher, '
D = 'the card year shall dead-letter it with `dlq_reason = 11` and `dlq_op_index = 0`.'
C = 'a `CREDENTIAL` record (`category_code = 12`) passes every host check'
ASK = 'an accepted `AUTH_DECIDE` record'
AS = '`AUTH.status` (`u8` at byte 0)'
LEFT, WORD, T1, T2 = '`AUTH.card_left` (`u32` at byte 56)', '`AUTH.card_word` (`u32` at byte 60)', '`AUTH.token_1` (`u32` at byte 48)', '`AUTH.token_2` (`u32` at byte 52)'
SV, PV = '`secondary_value` (`u64` at record byte 32)', '`primary_value` (`i64` at record byte 24)'
L = [
 ('parameters and versions', '§2, §11', [
  ('accepted parameters', 'When the run parameter `R` is 12, every run parameter that exists at `R = 10` is in the range that `FRONT-001` gives and `(A − 1) div I <= 99,999,999`, the card year shall accept the run parameters.'),
  ('a ninth digit', 'If the run parameter `R` is 12 and `(A − 1) div I > 99,999,999`, then the card year shall refuse the run parameters under the name of `I` before it reads a record.'),
  ('no part of a slot or a run beyond these', W + 'the card year shall have the slot kinds, the slot addresses and the `slot_count` that it has at `R = 10` for equal run parameters.'),
  ('versions 10 and 12', 'When a stream has no data record with `category_code` (`u16` at record byte 20) 12 and no `AUTH_DECIDE` or `AUTH_RECORD` record with a `secondary_value` (`u64` at record byte 32) other than 0, and is run with `R = 10` and with `R = 12` and equal other run parameters, `RUN_TAG` included, the card year shall produce the same egress bytes, the same dead letters and, at every barrier, the same bytes in every slot.')]),
 ('the number', '§2', [
  ('the digits', W + 'the card year shall take as the number of class `c` (1, 2 or 3) of account `a` the integer `9 × 10^15 + c × 10^14 + (1 + a mod I) × 10^9 + (a div I) × 10 + k`, with `k` the check digit of `TOKEN-006`.'),
  ('the check digit', W + 'the card year shall take as the check digit of a number the `k` in `0 ..= 9` for which this sum over its 16 decimal digits is a multiple of 10: the 2nd, 4th, …, 16th digit from the left as they are, and for the 1st, 3rd, …, 15th the sum of the decimal digits of its double.'),
  ('known numbers', W + 'the card year shall take for account 41 with `I = 4` the numbers 9100002000000105, 9200002000000104 and 9300002000000103 of the classes 1, 2 and 3.')]),
 ('the authorization legs', '§3.1', [
  ('a number that is none', W + 'if a data record (`status_flag = 0x01`) passes every host check and is an `AUTH_DECIDE` or `AUTH_RECORD` (`category_code` 2 or 3) whose ' + SV + ' is neither 0 nor one of the numbers of class 1, 2 and 3 of the account `account_slot − 1` (`account_slot` (`u32` at record byte 64)), a number of class 0 and the number of another account included, then ' + D),
  ('accepted', W + 'when an `AUTH_DECIDE` or `AUTH_RECORD` record meets the conditions of `FRONT-011` except that its ' + SV + ' is a number of class 1, 2 or 3 of the account that its `account_slot` names, the card year shall accept it and not dead-letter it, whether or not the number was ever issued.'),
  ('every other kind', W + 'if a data record (`status_flag = 0x01`) passes every host check, has a `category_code` (`u16` at record byte 20) other than 2, 3 and 12 and a ' + SV + ' other than 0, then ' + D),
  ('the legs may disagree', W + 'when an accepted `AUTH_RECORD` record is applied, the card year shall leave the same bytes whatever number its ' + SV + ' is, given the same result by `FRONT-019` to `FRONT-021`.')]),
 ('`CREDENTIAL`', '§3.2', [
  ('payload', W + 'the card year shall read the payload of a `CREDENTIAL` record (`category_code = 12`) as `action` (`u8` at record byte 64), `kind` (`u8` at record byte 65), `last_month` (`u8` at record byte 66), a zero byte 67, `merchant` (`u32` at record byte 68) and zero bytes 72 to 127, with `action` 1 for an issue and 2 for an end.'),
  ('its slot and its number', W + 'if ' + C + ' and its `domain_id` (`u32` at record byte 16) is not an AUTH slot (`1 ..= A`), or its ' + SV + ' is not a number of class 1, 2 or 3 of account `domain_id − 1`, then ' + D),
  ('an unknown action', W + 'if ' + C + ' and its `action` (`u8` at record byte 64) is neither 1 nor 2, then ' + D),
  ('a malformed issue', W + 'if ' + C + ' and has `action` (`u8` at record byte 64) 1 and a `kind` (`u8` at record byte 65) outside `1 ..= 3` with a number of class 1 or 2 or outside `4 ..= 7` with one of class 3, a `last_month` (`u8` at record byte 66) above 127, or a `merchant` (`u32` at record byte 68) that is above 1,048,575, or not 0 with a `kind` of 1, 3, 4 or 5, then ' + D),
  ('a malformed end', W + 'if ' + C + ' and has `action` (`u8` at record byte 64) 2 and a non-zero byte among record bytes 65 to 71, then ' + D),
  ('the amount', W + 'if ' + C + ' and its ' + PV + ' is outside `1 ..= 99,999,999`, or is not 99,999,999 although the record is an end or its number has class 1 or 2, then ' + D),
  ('zero bytes', W + 'if ' + C + ' and has a non-zero byte among record bytes 67 and 72 to 127, then ' + D),
  ('accepted', W + 'when ' + C + ', has bit 0 (`CRC_PRESENT`) of `record_flags` set and `OPEN_NS <= timestamp_ns < END_NS`, and none of `TOKEN-013` to `TOKEN-018` rejects it, the card year shall accept it and not dead-letter it, whatever any slot holds, also when the account is not open and when its last good month is over.'),
  ('no money of the account', W + 'the card year shall store and sum the ' + PV + ' of no `CREDENTIAL` record (`category_code = 12`) except as `TOKEN-025` states.'),
  ('record kinds', W + 'if a data record (`status_flag = 0x01`) passes every host check and has a `category_code` (`u16` at record byte 20) other than 1, 2, 3, 4, 5, 6, 7 and 12, then ' + D),
  ('a known record', 'The card year shall encode with run parameters `A = 2`, `I = 4` and `R = 12` the `CREDENTIAL` that issues the virtual card of account 1 for single use at merchant 901 with a limit of 25,000 cents and last good month 11, `sequence_id` 1,020, `timestamp_ns` 1,830,294,600,000,000,000 (2027-12-31T23:10:00Z), `status_flag = 0x01` and `record_flags = 0x01`, as record bytes 0 to 71 `%s` followed by zeros, with `record_crc32` `0x%08X`.' % (hx(issue[:72]), u(issue, 40, 4)))]),
 ('what an account holds', '§4.1, §4.2', [
  ('the slot', W + 'the card year shall lay out an AUTH slot as `STANDIN-026` states at `R = 6` for bytes 0 to 47, and then `AUTH.token_1` (`u32` at byte 48), `AUTH.token_2` (`u32` at byte 52), `AUTH.card_left` (`u32` at byte 56) and `AUTH.card_word` (`u32` at byte 60).'),
  ('a word', W + 'the card year shall hold in each of ' + T1 + ', ' + T2 + ' and ' + WORD + ' a kind in bits 0 to 2 (0 none, 1 device wallet, 2 merchant\'s file, 3 online checkout, 4 reusable, 5 single use, 6 reusable at one merchant, 7 single use at one merchant), a state in bits 3 to 4 (0 never issued, 1 active, 2 ended), the last good month in bits 5 to 11 and a merchant in bits 12 to 31; the words belong to the numbers of class 1, 2 and 3 in this order.'),
  ('an issue', W + 'when an accepted `CREDENTIAL` with `action` (`u8` at record byte 64) 1 finds state 0 in the word of its number, the card year shall write the record\'s `kind`, state 1, the record\'s `last_month` and the record\'s `merchant` into the word and, for a number of class 3, the ' + PV + ' into ' + LEFT + '.'),
  ('an issue that comes too late', W + 'when an accepted `CREDENTIAL` with `action` (`u8` at record byte 64) 1 finds a state other than 0 in the word of its number, the card year shall leave every byte of the slot unchanged.'),
  ('an end', W + 'when an accepted `CREDENTIAL` with `action` (`u8` at record byte 64) 2 is applied, the card year shall set the state in the word of its number to 2, whatever the state was, 0 included, and leave the kind, the month and the merchant of the word and ' + LEFT + ' unchanged.'),
  ('an account that is not open', W + 'when an accepted `CREDENTIAL` is applied, the card year shall make the same writes to bytes 48 to 63 of the slot whatever bytes 0 to 47 of it hold, ' + AS + ' 0 included.')]),
 ('when a number is good', '§5.1', [
  ('a token', W + 'the card year shall take the number of class 1 or 2 on ' + ASK + ' as *good* when its word has state 1 and either kind 1 and the record `entry_mode` (`u8` at record byte 84) 2, or kind 2, `entry_mode` 5 and a merchant in the word equal to the record\'s `merchant` (`u32` at record byte 72) in all 32 bits, or kind 3 and `entry_mode` 6, whatever its authentication code; and otherwise as not good.'),
  ('a virtual card', W + 'the card year shall take the number of class 3 on ' + ASK + ' as *good* when ' + WORD + ' has state 1 and the record `entry_mode` (`u8` at record byte 84) 4, 5 or 6, and otherwise as not good.'),
  ('no date', W + 'the card year shall take a number as good or not good whatever the `timestamp_ns` of the record and the last good month in the word.')]),
 ('the answer', '§5.2', [
  ('not routed', W + 'when ' + ASK + ' is not routed, the card year shall use 4 (`DECLINED_NO_ROUTE`) as its response code, whatever number it carries and whether that is good.'),
  ('a token that is not good', W + 'when ' + ASK + ' is routed and carries a token that is not good, the card year shall take no credit decision on it and use 9 (`DECLINED_CREDENTIAL`) as its response code, in time and late, also when ' + AS + ' is 0, when it is refused, when the limit test refuses it, when it is overtaken and when a stand-in limit would decline it.'),
  ('a virtual card that is not good, in time', W + 'when ' + ASK + ' is routed and in time and carries a virtual card that is not good, the card year shall take no credit decision on it and use 9 (`DECLINED_CREDENTIAL`) as its response code, also when ' + AS + ' is 0, when it is refused and when the limit test refuses it.'),
  ('not open', W + 'when ' + ASK + ' is routed and in time, carries no number or a good one, and ' + AS + ' is 0, the card year shall use 3 (`DECLINED_NOT_OPEN`) as its response code, also when it is refused and when a control of the virtual card would refuse it.'),
  ('refused in time', W + 'when ' + ASK + ' is refused, routed and in time, carries no number or a good one, and ' + AS + ' is 1, the card year shall take no credit decision on it and use 8 (`DECLINED_PRESENTATION`) as its response code, also when the limit test refuses it, when a control of the virtual card would refuse it and when its amount exceeds the credit available.'),
  ('a control', W + 'when ' + ASK + ' is proven or claimed, routed and in time and carries a good virtual card, ' + AS + ' is 1, the limit test takes it as within the limit, and either `x` is greater than ' + LEFT + ' or ' + WORD + ' has kind 6 or 7 and a merchant other than the record\'s `merchant` (`u32` at record byte 72) in any of 32 bits, the card year shall use 10 (`DECLINED_CONTROL`) as its response code, also when `x` exceeds `open_to_buy − holds_window`.'),
  ('the credit decision', W + 'when ' + ASK + ' is proven or claimed, routed and in time, an `answer_ms` (`u32` at record byte 80) equal to `STANDIN_TIMER_MS` included, and none of `TOKEN-033`, `TOKEN-034` and `TOKEN-037` applies to it, the card year shall take the credit decision as at `R = 5` and use its response code (1, 2, 3 or 5), an `x` equal to `card_left` included.'),
  ('refused late', W + 'when ' + ASK + ' is refused, routed and late and does not carry a token that is not good, the card year shall take no credit decision on it and use 8 (`DECLINED_PRESENTATION`) as its response code, also when it carries a virtual card, in whatever state, when it is overtaken, when a stand-in limit would decline it, when ' + AS + ' is 0 and when the limit test refuses it.'),
  ('a virtual card and a late issuer', W + 'when ' + ASK + ' is proven or claimed, routed and late and carries a virtual card, the card year shall take it as declined by the network and use 7 (`STANDIN_DECLINED`) as its response code, whatever ' + LEFT + ' and ' + WORD + ' hold.'),
  ('the network\'s answer', W + 'when ' + ASK + ' is proven or claimed, routed and late and carries no number or a good token, the card year shall take no credit decision on it and use as its response code 6 when the network approves and 7 when the network declines.'),
  ('the network approves', W + 'when ' + ASK + ' is one of those of `TOKEN-041` and has `n >= network_next`, `x <= STANDIN_MAX_AMOUNT`, `standin_sum + x <= STANDIN_DAY_SUM` and `standin_count + 1 <= STANDIN_DAY_COUNT` (`AUTH.network_next` (`u16` at byte 36), `AUTH.standin_sum` (`u32` at byte 32) and `AUTH.standin_count` (`u8` at byte 38) before the record), equality included in all four, the network shall approve the whole amount `x`.'),
  ('what the network reads', W + 'when ' + ASK + ' is routed and late, the card year shall take the network\'s answer from the record, the four stand-in parameters and bytes 32 to 38 and 48 to 55 of the AUTH slot alone, so that no other byte of the slot ever changes that answer, among them those of `status`, `open_to_buy`, `request_limit`, `card_left` and `card_word`.')]),
 ('what a refused request leaves', '§5.3', [
  ('the counters of the network', W + 'when a routed ' + ASK[3:] + ' carries a token that is not good, or a virtual card, the card year shall leave `AUTH.standin_sum` (`u32` at byte 32) and `AUTH.standin_count` (`u8` at byte 38) unchanged, also when `i >= 16`.'),
  ('the limit test', W + 'when ' + ASK + ' carries a number, the card year shall make the limit test of `LIMIT-021` to `LIMIT-024` on it, with the same result and the same writes as on the same record with `secondary_value` 0, and leave the addition to `AUTH.cycle_requests` (`u16` at byte 42) standing when the response code is 9 or 10.'),
  ('the network\'s answer stands', W + 'when the limit test refuses a routed, late `AUTH_DECIDE` record, the card year shall let the answer of the network, 6, 7, 8 or 9, stand as its response code.'),
  ('the log entry', W + 'when ' + ASK + ' (`category_code = 2`) for request number `n` has `0 <= i <= 15` and log entry `i` (bits `4i` to `4i + 3` of `AUTH.decision_log` (`u64` at byte 16)) is 0, the card year shall write the response code that one of `TOKEN-032` to `TOKEN-041` gives (1 to 10) into log entry `i`.'),
  ('no egress and no hold', W + 'when response code 9 or 10 is written into the decision log, the card year shall write nothing to egress for the record and leave `AUTH.holds_window` (`u32` at byte 28) unchanged.'),
  ('`window_next`', W + 'when response code 9 or 10 is written into the decision log, the card year shall set `AUTH.window_next` (`u16` at byte 4) to the greater of its value and `n + 1`.')]),
 ('the money of a virtual card', '§5.4', [
  ('an approval', W + 'when response code 1 is written into the decision log for an `AUTH_DECIDE` record that carries a virtual card, the card year shall subtract `x` from ' + LEFT + ' with that record.'),
  ('a single use', W + 'when response code 1 is written into the decision log for an `AUTH_DECIDE` record that carries a virtual card and ' + WORD + ' has kind 5 or 7, the card year shall set the state in `card_word` to 2 with that record and leave the kind, the month and the merchant unchanged.'),
  ('nothing else spends', W + 'when an `AUTH_DECIDE` record is given a response code other than 1, or no code, because `i < 0`, `i >= 16` or its log entry is taken, the card year shall leave bytes 48 to 63 of the AUTH slot unchanged.'),
  ('nothing gives back', W + 'the card year shall increase ' + LEFT + ' with no record and no TICK other than the issue of `TOKEN-025`, whatever a clearing charges and whichever hold expires.'),
  ('no other record', W + 'when an accepted data record other than an `AUTH_DECIDE` or a `CREDENTIAL` is applied, the card year shall leave bytes 48 to 63 of every AUTH slot unchanged, and accept and post a clearing whether or not the number that its request carried is still active.'),
  ('egress', W + 'when the card year writes an approved `AUTH_DECIDE` record to egress, it shall leave the record\'s ' + SV + ' as the record carried it.')]),
 ('the last good month', '§4.3', [
  ('the month of a day', W + 'the card year shall take as the month of a TICK stamped `S` the number of calendar months from the month of the day `START_DAY` to the month of the day `S div 86,400,000,000,000`, 0 for the month of `START_DAY` itself.'),
  ('the step ends a number', W + 'when an effective TICK stamped `S` is applied, the card year shall set the state to 2 in each of ' + T1 + ', ' + T2 + ' and ' + WORD + ' of every account whose state is 1 and whose last good month is less than the month of the TICK, and leave the kind, the month and the merchant of the word and ' + LEFT + ' unchanged.'),
  ('nothing else does', W + 'when a TICK is ignored, or is effective and its month is not greater than the last good month of a word, the card year shall leave that word unchanged.'),
  ('what a TICK changes', W + 'when an effective TICK is applied, the card year shall change no bytes of any slot other than those that `SETTLE-057` names for `R = 4`, bytes 42 to 43 of AUTH slots, bytes 32 to 35 and 38 of AUTH slots and bytes 48 to 55 and 60 to 63 of AUTH slots, and these only as a SETTLE, STMT, LIFE, LIMIT, STANDIN or TOKEN line states.')]),
 ('codes and bytes', '§5.2, §3', [
  ('response codes', W + 'the card year shall encode a response code as `FRONT-044` states at `R = 10` for 0 to 8 and 15, as 9 `DECLINED_CREDENTIAL` or as 10 `DECLINED_CONTROL` in `APPROVAL.response` (`u8` at byte 49) and in decision log entries, and never hold another value in either place, 15 in `APPROVAL.response` only.'),
  ('declines', W + 'when a settlement step reaches an approval that, after the step\'s window close, has `APPROVAL.state` (`u8` at byte 48) 0 (`PENDING`), bit 0 of `APPROVAL.legs` (`u8` at byte 0) set and an `APPROVAL.response` (`u8` at byte 49) of 2 to 5 or 7 to 15 (11 to 14, which no stream produces, like the others), the card year shall set `state` to 3 (`DECLINED`), before the post rule is applied to the same approval and whether or not bit 2 of `legs` is set.'),
  ('bytes of each kind', W + 'when a data record is accepted, the card year shall change no bytes of the addressed slot other than those that `FRONT-043` names for its kind at `R = 10` and, for an `AUTH_DECIDE`, bytes 56 to 63, for a `CREDENTIAL`, bytes 48 to 63 alone; and these only as an AUTH, a LIMIT, a STANDIN, a FRONT or a TOKEN line states.'),
  ('half slots', W + 'when a data record is accepted, the card year shall change no byte in bytes 32 to 63 of the AUTH or APPROVAL slot the record addresses other than bytes 32 to 38, 40 to 45 and 48 to 63 of an AUTH slot.')]),
 ('the keyed value', '§6', [
  ('the value covers the number', W + 'when an `AUTH_DECIDE` or `AUTH_RECORD` record carries a number, the card year shall compare the value it carries with the evidence value of the record as it is, its ' + SV + ' included, so that a value made for the same request with another `secondary_value`, 0 included, is wrong.'),
  ('a known request', 'The card year shall encode with run parameters `A = 2`, `C = 1`, `I = 4` and `R = 12` the `AUTH_DECIDE` of account 0 for request 0 (account slot 1, approval slot 7) with 15,000 cents and the first token, 9100001000000008, presented contactless with the correct evidence value, `sequence_id` 1,021, `timestamp_ns` 1,830,331,800,000,000,000 (2028-01-01T09:30:00Z), merchant 77, category 5411, issuer 1, `answer_ms` 0, `status_flag = 0x01` and `record_flags = 0x01`, as record bytes 0 to 95 `%s` followed by zeros, with `record_crc32` `0x%08X`.' % (hx(leg[:96]), u(leg, 40, 4)))]),
 ('invariants', '§8', [
  ('VT1', W + 'when a CHECKPOINT is accepted in any stream (a barrier), each of `AUTH.token_1`, `AUTH.token_2` and `AUTH.card_word` (`u32` at bytes 48, 52 and 60) shall be 0 or have a state (bits 3 to 4) of 1 or 2, a kind (bits 0 to 2) of 0 or, in the first two, of 1 to 3 and, in the third, of 4 to 7, with kind 0 the state 2 and zero in all other bits, and zero in bits 12 to 31 unless its kind is 2, 6 or 7, and ' + LEFT + ' be at most 99,999,999, and 0 where `card_word` has kind 0 (VT1).'),
  ('VT2', W + 'when a CHECKPOINT is accepted in any stream (a barrier), the kind, the month and the merchant of each of the three words of an account shall be those of the first accepted issue for its number before the barrier that no accepted end for the number precedes, and 0 when there is none, its state 0 if and only if no accepted `CREDENTIAL` for the number stands before the barrier, and 2 when an accepted end does, and only when an accepted end does, when kind 5 or 7 has an egress record with the number, or when the month is less than that of `WORLD.last_settle_ns` (`u64` at byte 24) (VT2).'),
  ('VT3', W + 'when a CHECKPOINT is accepted in any stream (a barrier), for each account whose virtual card was issued, the limit of the issue that `TOKEN-067` names less ' + LEFT + ' shall equal the sum of the ' + PV + ' of all egress records before the barrier that carry the number of its virtual card, with at most one such record for kind 5 or 7 and, when there is one, the state 2 (VT3).'),
  ('VT4', W + 'when a CHECKPOINT is accepted in any stream (a barrier), each egress record before it that carries a number shall be that of an `AUTH_DECIDE` record which stands after the issue and before every end of the number, has an `entry_mode` with which the kind is good, and has the merchant of the issue where the kind is 2, 6 or 7 (VT4).'),
  ('VT5', W + 'when a CHECKPOINT is accepted and the last record before it that is not an ignored TICK or a rejected CHECKPOINT is an effective TICK, no word with state 1 shall have a last good month less than the month of `WORLD.last_settle_ns` (`u64` at byte 24) (VT5).'),
  ('VT6', W + 'when two CHECKPOINTs are accepted, each word shall have at the second a state not less than at the first and, when its state at the first is not 0, the same kind, month and merchant, and ' + LEFT + ' be no greater at the second than at the first when the state in `card_word` at the first is not 0 (VT6).'),
  ('VT7', W + 'when a CHECKPOINT is accepted in any stream (a barrier), for each request with one accepted `AUTH_DECIDE` record before the barrier, its code, as VF2 takes it, shall be neither 9 nor 10 when the record carries no number, not 10 when it carries a token and not 6 when it carries a virtual card (VT7).'),
  ('V13', W + 'when a CHECKPOINT is accepted in any stream (a barrier), the reserved bytes of an AUTH slot that `INV-013` names shall be 6 to 7, 39 and 46 to 47 (V13).'),
  ('VF2', W + 'and each request of the stream has one `AUTH_DECIDE` record and one `AUTH_RECORD` record that agree as `FRONT-047` states, when a CHECKPOINT is accepted, for each approval with bit 0 of `APPROVAL.legs` (`u8` at byte 0) set, its code as `FRONT-047` takes it shall be 0, 3, 4, 8, 9 or 15 when bits 5 to 6 of `APPROVAL.presentation` (`u8` at byte 1) are 3, and not 8 when they are 1 or 2 (VF2).'),
  ('VF4', W + 'when a CHECKPOINT is accepted in any stream (a barrier), for each request with one accepted `AUTH_DECIDE` record before the barrier and a code, as VF2 takes it, other than 0, 9 and 15, that code shall be 8 if and only if the record is routed and refused, and is late or the code is not 3 (VF4).'),
  ('VS5', W + 'and each request of the stream has one `AUTH_DECIDE` record, as in every well-formed stream, when a CHECKPOINT is accepted, each approval `approval(a, n)` with `n < window_base` (`AUTH.window_base` (`u16` at byte 2)) and an `APPROVAL.response` (`u8` at byte 49) other than 4, 8, 9 and 15 shall have a `response` of 6 or 7 if and only if the `AUTH_DECIDE` record for it is late (VS5).')]),
 ('the checker', '§8', [
  ('one table', W + 'when a checker of the card year\'s invariants is given the bytes of one table and the run parameters, and nothing else, it shall evaluate VT1 beside the invariants that `FRONT-051` names for `R = 10`, with V13 as `TOKEN-073` states it, and name VT2, VT3, VT4 and VT7, which need the ingress, VT5, which needs to know what stands before the barrier, and VT6, which needs an earlier image, as skipped.'),
  ('below version 12', 'Where the run parameter `R` is 11 or lower, a checker of the card year\'s invariants shall evaluate none of VT1 to VT7 and name none of them, neither as evaluated nor as skipped, so that a byte other than 0 among bytes 48 to 63 of an AUTH slot is reported as a violation of V13 (`INV-013`) alone.'),
  ('the slot reported', 'When a checker of the card year\'s invariants finds one of VT1 to VT6 violated, it shall report the AUTH slot of the account, and for VT7 the APPROVAL slot of the request.')]),
]
OLD = [('`WIRE-074`', '008, 010, 013'), ('`STANDIN-018`', '021'), ('`STANDIN-026`', '023'), ('`STANDIN-029`', '063'), ('`STANDIN-034`', '043'), ('`STANDIN-072`', '059'),
       ('`FRONT-024`', '035'), ('`FRONT-025`', '036'), ('`FRONT-026`', '038'), ('`FRONT-027`', '039'), ('`FRONT-028`', '040, 041'), ('`FRONT-029`', '042'), ('`FRONT-033`', '046'),
       ('`FRONT-034`', '047'), ('`FRONT-043`', '062'), ('`FRONT-044`', '060'), ('`FRONT-045`', '061'), ('`FRONT-047`', '074'), ('`FRONT-049`', '075'), ('`FRONT-050`', '076'), ('`FRONT-051`', '077')]
head = '''# rules — EARS Specs for Tokens and Virtual Card Numbers (`NC-GYM-CARD-RULES-TOKEN`)

Design: `tokens-design.md`. Worked examples: `tokens-examples.md`. Markers and the paragraphs *Who is bound*, *Words*, *Notation* and *Tables outside the rules* are those of `rules-specs.md`, and `WIRE-…`, `AUTH-…`, `SETTLE-…`, `STMT-…`, `INV-…`, `LIFE-…`, `LIMIT-…`, `SWITCH-…`, `STANDIN-…`, `FRONT-…` and `TOKEN-…` abbreviate ids of `NC-GYM-CARD-RULES`. These are the lines of rules version 12.

**Who is bound.** The pipeline and the oracle satisfy these lines, except `TOKEN-%s` and `TOKEN-%s`, which bind the encoder, and `TOKEN-077` to `TOKEN-079`, which bind the invariant checker.

**What no record says.** Whether the account's owner asked for a `CREDENTIAL`, and whether whoever sent a number may use it. A number names the account that `account_slot` names already; no line here replaces one by the other.

**Words.** Of an accepted `AUTH_DECIDE` record, `a`, `n`, `x`, `i`, *routed*, *in time*, *late* and *overtaken* are those of `stand-in-specs.md`, and *proven*, *claimed* and *refused* those of `front-of-path-specs.md`. The *credit decision* is the issuer's: where `R` is 12 or higher a routed request has none when it is late, when it carries a number that is not good, when it is refused and its account is open, and when `TOKEN-037` applies to it.

| Word | Meaning |
|---|---|
| *number* | an integer of 16 digits by `TOKEN-005`. A record *carries* the number that its `secondary_value` is, and none when that is 0 |
| *token*; *virtual card* | a number of class 1 or 2; of class 3 |
| *word* of a number | `token_1`, `token_2` or `card_word`, for class 1, 2 and 3 |
| *issue*; *end* | a `CREDENTIAL` with `action` 1; with `action` 2 |
| *good* | of the number that an `AUTH_DECIDE` record carries: `TOKEN-029`, `TOKEN-030` |
| *month* | of a day or a TICK: `TOKEN-056`. A *last good month* is one of these numbers |

'''
n, out, maps, ids = 0, [], [], {}
for title, sect, lines in L:
    out.append('\n## TOKEN: ' + title + '\n')
    cells = []
    for short, body in lines:
        n += 1
        ids[short] = '%03d' % n
        assert '  ' not in body and body.endswith(('.', ').')), short
        out.append('- [ ] **NC-GYM-CARD-RULES-TOKEN-%03d** — %s' % (n, body))
        cells.append('%03d %s' % (n, short))
    maps.append('| %s, %s | %s |' % (sect, title, ', '.join(cells)))
if __name__ == '__main__':
    for k in ids.items(): print(*k[::-1])
    out.append('\n## Lines that end at version 11\n\n| Line | Its counterpart where `R` is 12 or higher |\n|---|---|')
    for a, b in OLD:
        out.append('| %s | %s |' % (a, ', '.join('`TOKEN-%s`' % x for x in b.split(', '))))
    text = head % (ids['a known record'], ids['a known request']) + '\n'.join(out) + '\n'
    open(R + 'tokens-specs.md', 'w', encoding='utf-8').write(text)
    table = '| Section | Lines of `TOKEN` |\n|---|---|\n' + '\n'.join(maps)
    p = R + 'tokens-design.md'
    s = open(p, encoding='utf-8').read()
    s = re.sub(r'(## 16\. Specification Map\n\n).*?(\n\n## 17)', lambda g: g[1] + table + g[2], s, flags=re.S)
    open(p, 'w', encoding='utf-8').write(s)
