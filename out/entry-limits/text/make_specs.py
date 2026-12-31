"""Writes entry-limits-specs.md: ids are given in order, by the names used below."""
import re
OUT = '/home/julian/Projects/nanocrick-entry-text/docs/intent/gym/card-year/rules/entry-limits-specs.md'
HEAD = '''# rules — EARS Specs for Limits by Entry Method and Giving Back (`NC-GYM-CARD-RULES-ENTRY`)

Design: `entry-limits-design.md`. Worked examples: `entry-limits-examples.md`. Markers and the paragraphs *Who is bound*, *Words*, *Notation* and *Tables outside the rules* are those of `rules-specs.md`, and `WIRE-…`, `AUTH-…`, `SETTLE-…`, `STMT-…`, `INV-…`, `LIFE-…`, `LIMIT-…`, `SWITCH-…`, `STANDIN-…`, `FRONT-…`, `TOKEN-…` and `ENTRY-…` abbreviate ids of `NC-GYM-CARD-RULES`. These are the lines of rules version 20.

**Who is bound.** The pipeline and the oracle satisfy these lines, except @one@ to @scope@ and @records@, which bind the invariant checker.

**A type.** A line of `tokens-specs.md` that holds here and calls `AUTH.card_left` a `u32` means the signed number of @layout@. Wherever such a line reads or writes the field, its value is not negative.

**A request out of reach.** Where `R` is 20 or higher, @reach@ says all that an accepted `AUTH_DECIDE` record does that is out of reach. A line here or in another specs file that says what an accepted `AUTH_DECIDE` record does, or that counts such records, says it of the others.

**The version below.** What a line here takes from `R = 12`, it takes from the highest rules version below 20 that this tree has.

**What no record says.** Whether the entry mode that a terminal names is the true one, and whether whoever sent a claimed request may use the account.

**Words.** Of an accepted `AUTH_DECIDE` record, `a`, `n`, `x`, `i`, *routed*, *in time* and *late* are those of `stand-in-specs.md`, *proven*, *claimed* and *refused* those of `front-of-path-specs.md`, and *number*, *token*, *virtual card*, *issue* and *good* those of `tokens-specs.md`. The *credit decision* is the issuer's: where `R` is 20 or higher a routed request has none when it is late, when it carries a number that is not good, when it is refused and its account is open, and when @eleven@ or @control@ applies to it.

| Word | Meaning |
|---|---|
| *out of reach* | of an accepted `AUTH_DECIDE` record: it is not proven, and `n >= network_next + 16` with `AUTH.network_next` (`u16` at byte 36) before the record, on integers that hold the sum |
| *fresh* | of an accepted `AUTH_DECIDE` record that is not out of reach: `i >= 16`, or `0 <= i <= 15` and log entry `i` is 0 before the record |
| *limited* | of an accepted `AUTH_DECIDE` record: it is fresh, routed, in time and claimed, and carries no number, a token that is good, or a virtual card, good or not |
| *ceiling* | of a limited request: `ENTRY_MAX_SWIPED`, `ENTRY_MAX_KEYED`, `ENTRY_MAX_ON_FILE` or `ENTRY_MAX_ONLINE`, for `entry_mode` (`u8` at record byte 84) 3, 4, 5 and 6 |
| *cost* | of a limited request: @cost@ |
| *entry test* | @ceiling@ to @passes@. A limited request *passes* it or *fails* it |
| *marked* | of an approval: bit 7 of `APPROVAL.presentation` (`u8` at byte 1) is set |
| *use* | of an approval: `APPROVAL.hold` (`u32` at byte 52) + `APPROVAL.posted` (`u32` at byte 56) |

'''
AD = 'an accepted `AUTH_DECIDE` record'
PT = '`AUTH.entry_points` (`u8` at byte 39)'
LEFT = '`AUTH.card_left` (`i32` at byte 56)'
WORD = '`AUTH.card_word` (`u32` at byte 60)'
PRES = '`APPROVAL.presentation` (`u8` at byte 1)'
LEGS = '`APPROVAL.legs` (`u8` at byte 0)'
STATE = '`APPROVAL.state` (`u8` at byte 48)'
RESP = '`APPROVAL.response` (`u8` at byte 49)'
REQ = '`APPROVAL.request_amount` (`u32` at byte 4)'
NEXT = '`AUTH.network_next` (`u16` at byte 36)'
STATUS = '`AUTH.status` (`u8` at byte 0)'
AT = 'when a CHECKPOINT is accepted in any stream (a barrier), '
L = [
'## ENTRY: parameters and versions',
('params', 'When the run parameter `R` is 20, every run parameter that exists at `R = 12` is in the range that `TOKEN-001` gives, each of `ENTRY_MAX_SWIPED`, `ENTRY_MAX_KEYED`, `ENTRY_MAX_ON_FILE` and `ENTRY_MAX_ONLINE` is in `0 ..= 99,999,999` and `ENTRY_POINTS` is in `0 ..= 255`, the card year shall accept the run parameters.', 1),
('refused', 'If the run parameter `R` is 20 and one of `ENTRY_MAX_SWIPED`, `ENTRY_MAX_KEYED`, `ENTRY_MAX_ON_FILE` and `ENTRY_MAX_ONLINE` is above 99,999,999 or `ENTRY_POINTS` is above 255, then the card year shall refuse the run parameters under the name of that parameter before it reads a record.', 1),
('same_records', 'the card year shall have the slot kinds, the slot addresses, the `slot_count` and the record kinds that it has at `R = 12` for equal other run parameters, and dead-letter exactly the records that it dead-letters there, with the same `dlq_reason` and `dlq_op_index`.'),
('off', 'When a stream has no `CREDENTIAL`, `AUTH_DECIDE` or `AUTH_RECORD` record whose `secondary_value` (`u64` at record byte 32) is a number of class 3, and is run with `R = 12` and with `R = 20` and equal other run parameters, `RUN_TAG` included, and the four ceilings and `ENTRY_POINTS` are 0 and no record is out of reach, the card year shall produce the same egress bytes, the same dead letters and, at every barrier, the same bytes in every slot.', 1),
('proven', 'When a stream has no record of the kinds that @off@ excludes and no accepted `AUTH_DECIDE` record that is claimed and in time or, with `R = 20`, out of reach, and is run with `R = 12` and with `R = 20` and equal other run parameters, `RUN_TAG` included, the card year shall produce the same egress bytes, the same dead letters and, at every barrier, the same bytes in every slot, whatever the four ceilings and `ENTRY_POINTS` are.', 1),
'## ENTRY: the entry test',
('cost', 'the card year shall take as the cost of a limited request `1 + x div 10,000`, on integers that hold every such value up to 10,000 exactly.'),
('ceiling', 'when a limited request has a ceiling other than 0 and `x` is greater than it, the request shall fail the entry test, whatever `ENTRY_POINTS` is.'),
('overtaken', 'when `ENTRY_POINTS` is not 0 and a limited request has `n < network_next` (%s before the record), the request shall fail the entry test, however few points are used.' % NEXT),
('dear', 'when `ENTRY_POINTS` is not 0 and for a limited request `entry_points` + its cost (%s before the record) is greater than `ENTRY_POINTS`, the request shall fail the entry test.' % PT),
('passes', 'when none of @ceiling@, @overtaken@ and @dear@ applies to a limited request, it shall pass the entry test, an `x` equal to its ceiling and a sum equal to `ENTRY_POINTS` included.'),
('pays', 'when a limited request passes the entry test and `ENTRY_POINTS` is not 0, the card year shall add its cost to %s with that record, also when `i >= 16`.' % PT),
('stands', 'when a limited request that passed the entry test is then given response code 2, 3, 5, 9 or 10, or no code because `i >= 16`, the card year shall leave the addition of @pays@ standing.'),
('free', 'when a limited request fails the entry test, or `ENTRY_POINTS` is 0, or %s is not limited, because it is proven or refused, late, not routed or not fresh or carries a token that is not good, the card year shall leave %s unchanged with that record.' % (AD, PT)),
('reads', 'the card year shall take the result of the entry test from the record, the run parameters and bytes 36 to 37, 39 and 48 to 55 of the AUTH slot alone, so that no other byte of the slot ever changes it, among them those of `status`, `open_to_buy`, `standin_count`, `cycle_requests`, `card_left` and `card_word`.'),
('late', 'when %s is routed and late, the card year shall give it the response code that `TOKEN-033` and `TOKEN-039` to `TOKEN-042` name, whatever the four ceilings, `ENTRY_POINTS` and %s are.' % (AD, PT)),
'## ENTRY: the answer',
('eleven', 'when a limited request fails the entry test, carries no virtual card or a good one, %s is 1 and the limit test takes the request as within the limit, the card year shall take no credit decision on it and use 11 (`DECLINED_ENTRY`) as its response code, also when a control of the virtual card would refuse it and when `x` exceeds `open_to_buy − holds_window`.' % STATUS),
('control', 'when %s is proven or claimed, routed and in time and carries a good virtual card, %s is 1, the limit test takes it as within the limit, it does not fail the entry test, and either `x` is greater than %s or %s has kind 6 or 7 and a merchant other than the record\'s `merchant` (`u32` at record byte 72) in any of 32 bits, the card year shall use 10 (`DECLINED_CONTROL`) as its response code, also when `x` exceeds `open_to_buy − holds_window`.' % (AD, STATUS, LEFT, WORD)),
('credit', 'when %s is proven or claimed, routed and in time, an `answer_ms` (`u32` at record byte 80) equal to `STANDIN_TIMER_MS` included, and none of `TOKEN-033`, `TOKEN-034`, @eleven@ and @control@ applies to it, the card year shall take the credit decision as at `R = 5` and use its response code (1, 2, 3 or 5), an `x` equal to `card_left` included.' % AD),
('counted', 'when response code 11 is given to %s, the card year shall leave an addition to `AUTH.cycle_requests` (`u16` at byte 42) that the limit test made on it standing.' % AD),
('log', 'when %s (`category_code = 2`) for request number `n` has `0 <= i <= 15` and log entry `i` (bits `4i` to `4i + 3` of `AUTH.decision_log` (`u64` at byte 16)) is 0, the card year shall write the response code that one of `TOKEN-032` to `TOKEN-036`, `TOKEN-039` to `TOKEN-041` and @eleven@ to @credit@ gives (1 to 11) into log entry `i`.' % AD),
('leaves', 'when response code 11 is written into the decision log, the card year shall write nothing to egress for the record and leave `AUTH.holds_window` (`u32` at byte 28) and bytes 32 to 35, 38 and 48 to 63 of the AUTH slot unchanged.'),
('nexts', 'when response code 11 is written into the decision log, the card year shall set `AUTH.window_next` (`u16` at byte 4) and %s each to the greater of its value and `n + 1`.' % NEXT),
('beyond', 'when %s (`category_code = 2`) for request number `n` finds `i >= 16`, the card year shall change no byte of the slot other than `AUTH.window_next` (`u16` at byte 4), bytes 42 to 45, %s, %s by @pays@ and, when the network approves the request, `AUTH.standin_sum` (`u32` at byte 32) and `AUTH.standin_count` (`u8` at byte 38), and write nothing to egress for it, also when the network approves it.' % (AD, NEXT, PT)),
'## ENTRY: the cycle',
('close', 'when a cycle closes for account `a` (`STMT-005`), the card year shall set %s of `auth(a)` to 0.' % PT),
('keeps', 'when an accepted TICK closes no cycle of account `a`, because it is ignored, closes no day or closes only days on which no cycle of `a` closes, the card year shall leave %s of `auth(a)` unchanged.' % PT),
'## ENTRY: the mark of a virtual card',
('layout', 'the card year shall lay out an AUTH slot as `TOKEN-023` states at `R = 12`, except that byte 39 is %s and bytes 56 to 59 are %s, a signed number.' % (PT, LEFT)),
('mark', 'when an accepted `AUTH_RECORD` record is addressed to an APPROVAL slot whose %s has bit 0 clear, the card year shall set %s to `entry_mode + 8 × code + 32 × result`, with the record\'s own `entry_mode` (`u8` at record byte 84), authentication code (bits 1 to 2 of `evidence`, `u8` at record byte 85) and result (1 proven, 2 claimed, 3 refused), plus 128 when the record carries a number of class 3 and `APPROVAL.posted` (`u32` at byte 56) is 0 before the record.' % (LEGS, PRES)),
('numbers', 'when an accepted `AUTH_RECORD` record is applied, the card year shall leave the same bytes whatever number its `secondary_value` (`u64` at record byte 32) is, given the same result by `FRONT-019` to `FRONT-021`, except bit 7 of %s as @mark@ states.' % PRES),
'## ENTRY: giving back',
('moves', 'when a settlement step applies the confirm rule with the outcome `OPEN`, the post rule or the expiry rule to a marked approval of account `a`, and %s of `auth(a)` has a kind other than 0, the card year shall add to %s of `auth(a)`, as one sum, the use of the approval before the step, plus its %s when the confirm rule of this step sets %s to 1 (`OPEN`), less its use after the step.' % (WORD, LEFT, REQ, STATE)),
('confirm', 'when a settlement step sets a marked approval from %s 0 (`PENDING`) to 1 (`OPEN`) and neither the post rule nor the expiry rule applies to it in the same step, the card year shall leave %s unchanged on its behalf.' % (STATE, LEFT)),
('ended', 'when the window close of a settlement step writes %s 1 to a marked approval whose %s is not 0 (`PENDING`) and %s of its account has a kind other than 0, the card year shall add its %s to %s.' % (RESP, STATE, WORD, REQ, LEFT)),
('order', 'when a settlement step changes %s of an account, the card year shall make the additions of @ended@ first, in ascending request number, and then those of @moves@, in ascending request number, one sum for each approval, and after each addition replace a value below −2,147,483,648 by −2,147,483,648 and one above 99,999,999 by 99,999,999.' % LEFT),
('unmarked', 'when an approval is not marked, or %s of its account has kind 0, the card year shall leave %s unchanged on its behalf in every settlement step.' % (WORD, LEFT)),
('dead', 'when a settlement step changes %s, the card year shall make no change to %s for that reason, and make the change also when the state in it is 2.' % (LEFT, WORD)),
('else', 'the card year shall change %s with no record other than the issue of `TOKEN-025` and the approval of `TOKEN-050`, and with no TICK other than as @moves@, @ended@ and @order@ state.' % LEFT),
('month', 'when an effective TICK stamped `S` is applied, the card year shall set the state to 2 in each of `AUTH.token_1` (`u32` at byte 48), `AUTH.token_2` (`u32` at byte 52) and %s of every account whose state is 1 and whose last good month is less than the month of the TICK, leave the kind, the month and the merchant of the word unchanged, and make no change to %s for that reason.' % (WORD, LEFT)),
'## ENTRY: codes and bytes',
('codes', 'the card year shall encode a response code as `TOKEN-060` states at `R = 12` for 0 to 10 and 15, or as 11 `DECLINED_ENTRY` in %s and in decision log entries, and never hold another value in either place, 15 in `APPROVAL.response` only.' % RESP),
('declines', 'when a settlement step reaches an approval that, after the step\'s window close, has %s 0 (`PENDING`), bit 0 of %s set and an %s of 2 to 5 or 7 to 15 (12 to 14, which no stream produces, like the others), the card year shall set `state` to 3 (`DECLINED`), before the post rule is applied to the same approval and whether or not bit 2 of `legs` is set.' % (STATE, LEGS, RESP)),
('bytes', 'when a data record is accepted, the card year shall change no bytes of the addressed slot other than those that `TOKEN-062` names for its kind at `R = 12` and, for an `AUTH_DECIDE`, byte 39; and these only as an AUTH, a LIMIT, a STANDIN, a FRONT, a TOKEN or an ENTRY line states.'),
('half', 'when a data record is accepted, the card year shall change no byte in bytes 32 to 63 of the AUTH or APPROVAL slot the record addresses other than bytes 32 to 45 and 48 to 63 of an AUTH slot.'),
('tick', 'when an effective TICK is applied, the card year shall change no bytes of any slot other than those that `SETTLE-057` names for `R = 4`, bytes 42 to 43 of AUTH slots, bytes 32 to 35, 38 and 39 of AUTH slots and bytes 48 to 63 of AUTH slots, and these only as a SETTLE, STMT, LIFE, LIMIT, STANDIN, TOKEN or ENTRY line states.'),
'## ENTRY: invariants',
('ve1', AT + '%s shall be at most `ENTRY_POINTS`, %s be 0 where `card_word` has kind 0 and at most 99,999,999, and bit 7 of %s be clear in every approval whose %s has bit 0 clear (VE1).' % (PT, LEFT, PRES, LEGS)),
('ve2', AT + 'an approval shall be marked if and only if the first accepted `AUTH_RECORD` record before the barrier that is addressed to it carries a number of class 3 and no settlement step has run after an accepted `CLEARING` record for it and before that record (VE2).'),
('ve3', AT + 'each egress record before it that is claimed and in time shall have an amount of at most its ceiling where that is not 0 and, where `ENTRY_POINTS` is not 0, the costs of those of account `a` that come from records after the last close of a cycle of `a` sum to at most %s of `auth(a)` (VE3).' % PT),
('ve4', AT + 'for each request with one accepted `AUTH_DECIDE` record before the barrier whose code, as VF2 takes it, is 11, that record shall be routed, in time and claimed (VE4).'),
('ve5', 'and the stream is well formed, when a CHECKPOINT is accepted at a clean barrier, for each account whose virtual card was issued and for which @order@ has replaced no value, the limit of the issue less %s shall equal the sum of the use of its marked approvals (VE5).' % LEFT),
('ve6', 'when two CHECKPOINTs are accepted, each approval whose %s has bit 0 set at the first shall be marked at the second if and only if it is at the first, and %s be no smaller at the second than at the first where `LEDGER.cycles_closed` (`u16` at byte 24) of the account is the same at both (VE6).' % (LEGS, PT)),
('vt1', AT + 'each of `AUTH.token_1`, `AUTH.token_2` and `AUTH.card_word` (`u32` at bytes 48, 52 and 60) shall be 0 or have a state (bits 3 to 4) of 1 or 2, a kind (bits 0 to 2) of 0 or, in the first two, of 1 to 3 and, in the third, of 4 to 7, with kind 0 the state 2 and zero in all other bits, and zero in bits 12 to 31 unless its kind is 2, 6 or 7 (VT1).'),
('vt3', AT + 'at most one egress record before the barrier shall carry the number of a virtual card of kind 5 or 7 and, when there is one, the state in %s be 2 (VT3).' % WORD),
('vt6', 'when two CHECKPOINTs are accepted, each word shall have at the second a state not less than at the first and, when its state at the first is not 0, the same kind, month and merchant (VT6).'),
('v13', AT + 'the reserved bytes of an AUTH slot that `INV-013` names shall be 6 to 7 and 46 to 47 (V13).'),
('vf1', AT + 'each APPROVAL slot shall have %s 0 when bit 0 of %s is clear, and otherwise one with bits 0 to 2 a mode `m` of 1 to 6, bits 3 to 4 a code `c` of 0 to 2 and bits 5 to 6 a result `r` of 1 to 3, where `r = 1` only with `m` 1 or 2 and `c = 0` or with `m = 6` and `c = 2`, and `r = 2` only with `m` 3 to 5 and `c = 0` or with `m = 6` and `c` 0 or 1, whatever bit 7 is (VF1).' % (PRES, LEGS)),
('vf3', AT + 'for each APPROVAL slot, bits 0 to 6 of %s shall equal those of the value that @mark@ gives for the first accepted `AUTH_RECORD` record before the barrier that is addressed to the slot, and be 0 when there is none (VF3).' % PRES),
'## ENTRY: the checker',
('one', 'when a checker of the card year\'s invariants is given the bytes of one table and the run parameters, and nothing else, it shall evaluate VE1 beside the invariants that `TOKEN-077` names for `R = 12`, with V13, VT1 and VF1 as @v13@, @vt1@ and @vf1@ state them, and name VE2, VE3, VE4 and VE5, which need the ingress, VE6, which needs an earlier image, and VE7, VE8 and VE9, which need the slot before and after a record, as skipped.'),
('below', 'Where the run parameter `R` is 19 or lower, a checker of the card year\'s invariants shall evaluate none of VE1 to VE9 and name none of them, neither as evaluated nor as skipped, so that a byte 39 of an AUTH slot other than 0 is reported as a violation of V13 (`INV-013`) alone, and a set bit 7 in byte 1 of an APPROVAL slot as one of VF1 (`FRONT-046`) where `R` is 10 to 19 and of V13 where it is lower.', 1),
('slot', 'When a checker of the card year\'s invariants finds one of VE1 to VE9 violated, it shall report the APPROVAL slot where the mark or the code of one approval is wrong, and the AUTH slot of the account otherwise.', 1),
('scope', 'if a stream is not well formed, then a checker of the card year\'s invariants shall not report VE5 as violated.'),
'## ENTRY: numbers out of reach',
('reach', 'when %s is out of reach, the card year shall change no byte of any slot with it and write nothing to egress and no dead letter for it, whether it is claimed or refused, in time or late, routed or not, and whatever the four ceilings and `ENTRY_POINTS` are.' % AD),
('within', 'when %s is proven, or has `n <= network_next + 15` (%s before the record), the card year shall apply it as the other lines state, a proven one however far its `n` is above `network_next`.' % (AD, NEXT)),
('uncounted', 'when a checker of the card year\'s invariants evaluates an invariant from the ingress, it shall take an accepted `AUTH_DECIDE` record that is out of reach for a record that the stream does not have.'),
'## ENTRY: invariants over one record',
('ve7', 'when a data record or a TICK has been applied, %s of an account shall be what it was before, plus the cost where the record is a limited request of the account that passes the entry test and `ENTRY_POINTS` is not 0, and 0 where the record is a TICK that closes a cycle of the account (VE7).' % PT),
('ve8', 'when %s with `0 <= i <= 15` and an empty log entry `i` has been applied, log entry `i` shall be 1, 2 or 10 on a limited request only when it passes the entry test, and 11 only on a limited request that fails it, whose %s is 1, that carries no virtual card or a good one, and that the limit test takes as within the limit, all by the bytes of the slot before the record (VE8).' % (AD, STATUS)),
('ve9', 'when %s that is out of reach has been applied, the AUTH slot that it addresses shall have the bytes that it had before (VE9).' % AD),
('records', 'when a checker of the card year\'s invariants is given, from before and from after a record, the slots that a data record addresses, or for a TICK the AUTH and LEDGER slots of every account, it shall evaluate VE7 for that record, and VE8 and VE9 as well for a data record.'),
]
ENDS = [('STANDIN-052', 'beyond'), ('FRONT-040', 'mark'), ('FRONT-046', 'vf1'), ('FRONT-048', 'vf3'), ('TOKEN-011', 'numbers'), ('TOKEN-023', 'layout'), ('TOKEN-037', 'eleven', 'control'), ('TOKEN-038', 'credit'),
        ('TOKEN-047', 'log'), ('TOKEN-053', 'else'), ('TOKEN-057', 'month'), ('TOKEN-059', 'tick'), ('TOKEN-060', 'codes'), ('TOKEN-061', 'declines'), ('TOKEN-062', 'bytes'), ('TOKEN-063', 'half'),
        ('TOKEN-066', 've1', 'vt1'), ('TOKEN-068', 've5', 'vt3'), ('TOKEN-071', 'vt6'), ('TOKEN-073', 'v13'), ('TOKEN-077', 'one')]
ids, n = {}, 0
for e in L:
    if not isinstance(e, str):
        n += 1
        ids[e[0]] = 'ENTRY-%03d' % n
fill = lambda t: re.sub(r'@(\w+)@', lambda m: '`%s`' % ids[m[1]], t)
if __name__ == '__main__':
    out = [HEAD]
    for e in L:
        if isinstance(e, str):
            out.append('\n' + e + '\n\n')
        else:
            out.append('- [ ] **NC-GYM-CARD-RULES-%s** — %s\n' % (ids[e[0]], e[1] if len(e) > 2 else 'Where the run parameter `R` is 20 or higher, ' + e[1]))
    out.append('\n## Lines that end at version 19\n\n| Line | Its counterpart where `R` is 20 or higher |\n|---|---|\n' + ''.join('| `%s` | %s |\n' % (a, ', '.join('@%s@' % x for x in b)) for a, *b in ENDS))
    t = fill(''.join(out)).replace('\n\n\n', '\n\n')
    t = t.replace('Where the run parameter `R` is 20 or higher, and the stream', 'Where the run parameter `R` is 20 or higher and the stream')
    open(OUT, 'w', encoding='utf-8').write(t)
    print(n, ids)
