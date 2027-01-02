"""Step 19: the requirement lines of the rules leaf.  usage: rules.py CLONE"""
from ed19 import *
S='rules/acquirers-specs.md'; W='Where the run parameter `R` is 19 or higher, '
Q='bytes 100 and 101 are the field of `ACQUIRER-009` where the run parameter `R` is 19 or higher'
X=', bytes 100 and 101 excepted where the run parameter `R` is 19 or higher,'
# ---- lines of the versions before
line('rules/approval-kinds-specs.md','LIFE-139',('and 28 bytes that must be zero (record bytes 100 to 127).','and 28 bytes that must be zero (record bytes 100 to 127; %s).'%Q))
line('rules/approval-kinds-specs.md','LIFE-143',('among its record bytes 96 and 100 to 127 is not zero','among its record bytes 96 and 100 to 127'+X+' is not zero'))
line('rules/approval-kinds-specs.md','LIFE-154',('equals `1 + (a mod I)`, while','equals `1 + (a mod I)` and that, where `R` is 19 or higher, comes from the right bank (`acquirers-specs.md`), while'))
line('rules/approval-kinds-specs.md','LIFE-190',('and `APPROVAL.last_cycle_posted` (`u32` at byte 32, `REFUND-030`, `REFUND-031`).','`APPROVAL.last_cycle_posted` (`u32` at byte 32, `REFUND-030`, `REFUND-031`), and, where `R` is 19 or higher, `APPROVAL.acquirer` (`u16` at byte 40, `ACQUIRER-030`, `ACQUIRER-031`).'))
line('rules/approval-parts-specs.md','LIFE-050',('bytes 80 to 127, the card','bytes 80 to 127'+X+' the card'))
R='rules/refunds-specs.md'
line(R,'REFUND-011',('(record bytes 80 to 127).','(record bytes 80 to 127; %s).'%Q))
line(R,'REFUND-015',('record bytes 80 to 127 is not zero','record bytes 80 to 127'+X+' is not zero'))
line(R,'REFUND-016',('zero in record bytes 80 to 127, the card','zero in record bytes 80 to 127'+X+' the card'))
line(R,'REFUND-022',('and bytes 44 to 47 where it is 13 or higher (`LIFE-148`).','bytes 44 to 47 where it is 13 or higher (`LIFE-148`) and bytes 40 to 41 where it is 19 or higher (`ACQUIRER-020`).'))
P='rules/credit-balance-specs.md'
line(P,'PAYOUT-024',('reserved bytes 2 and 3, bytes 4','reserved bytes 2 and 3, of which byte 2 is the field of `ACQUIRER-021` where `R` is 19 or higher, bytes 4'))
line(P,'PAYOUT-076',('and 60 to 63 of every REFUND slot excepted (V13).','and 60 to 63 of every REFUND slot excepted and, where `R` is 19 or higher, byte 2 of every REFUND slot and bytes 40 to 41 of every APPROVAL slot, for which `ACQUIRER-044` speaks (V13).'))
M='rules/mid-year-rule-specs.md'; RB=' and that, where `R` is 19 or higher, comes from the right bank (`acquirers-specs.md`)'
line(M,'LIMIT-028',('equals `1 + (a mod I)` and whose account has','equals `1 + (a mod I)`, which, where `R` is 19 or higher, comes from the right bank (`acquirers-specs.md`) and whose account has'))
line(M,'LIMIT-029',('to which `AUTH-025` or `AUTH-026` applies,','to which `AUTH-025`, `AUTH-026` or, where `R` is 19 or higher, `ACQUIRER-024` applies,'))
for i in 'LIMIT-030','LIMIT-031': line(M,i,('equals `1 + (a mod I)`, while','equals `1 + (a mod I)`'+RB+', while'))
G='rules/rules-specs.md'
line(G,'AUTH-026',('Where the run parameter `R` is 18 or lower, when the card','When the card'),('equals `1 + (a mod I)` while','equals `1 + (a mod I)`, and which, where the run parameter `R` is 19 or higher, comes from the right bank (`acquirers-specs.md`), while'))
line(G,'WIRE-083',('a `more` of 0 or 1 (`LIFE-044`),','a `more` of 0 or 1 (`LIFE-044`) and where it is 19 or higher an `acquirer` that `ACQUIRER-011` does not refuse,'))
line(G,'WIRE-084',('or `mcc` (`u16` at record byte 76).','or `mcc` (`u16` at record byte 76), except, where `R` is 19 or higher, a `merchant` of a `CLEARING` whose bank `ACQUIRER-011` finds to be another than its `acquirer`.'))
ed(G,('**Rules version 19.** The lines of what version 19 adds, acquirers, are in `acquirers-specs.md`. A line here or in one of the files named above that says "where `R` is 18 or lower", or gives a range that ends with 18, has a counterpart there for 19 and higher; every other line that holds at version 9 holds at version 19 as well. No rules on this tree have a number from 10 to 18.',
 '**Rules version 19.** The lines of what version 19 adds, the banks on the merchants\' side, are in `acquirers-specs.md`. A line here or in one of the files named above that says "where `R` is 18 or lower", or gives a range that ends with 18, has a counterpart there for 19 and higher; every other line that holds at version 18 holds at version 19 as well.'))
A='rules/stand-in-specs.md'
ed(A,('| *routed* | the record\'s `issuer` (`u16` at record byte 78) equals `1 + (a mod I)` |','| *routed* | the record\'s `issuer` (`u16` at record byte 78) equals `1 + (a mod I)` and, where `R` is 19 or higher, the record comes from the right bank (`acquirers-specs.md`). A `LATE_ANSWER` names no bank, and its `issuer` alone decides |'))
B='rules/stand-in-complete-specs.md'
line(B,'STANDIN-105',('15, 16, 17, 18 and 20, then','15, 16, 17 and 20, then'))
line(B,'STANDIN-138',('for an `ACCOUNT_OPEN` bytes 46 to 47, and, where it is 14','for an `ACCOUNT_OPEN` bytes 46 to 47, and, where it is 19, for a `REFUND` byte 2 (`ACQUIRER-028`), and, where it is 14'),('a TOKEN or an OPEN line','a TOKEN, an OPEN or an ACQUIRER line'))
line(B,'STANDIN-157',('and bytes 32 to 35 of the WORLD slot, and,','and bytes 32 to 35 of the WORLD slot, and, where `R` is 19, bytes 40 to 41 of APPROVAL slots and 0 to 27 of PARTY slots (`ACQUIRER-042`), and,'),('TOKEN or OPEN line','TOKEN, OPEN or ACQUIRER line'))
line('rules/payments-specs.md','PAY-008',('`R` is 15 or higher and `OFFERS` is not 1','`R` is 15 to 18 and `OFFERS` is not 1'))
line('rules/second-rate-specs.md','OFFER-008',('Where the run parameter `OFFERS` is 1,','Where the run parameter `OFFERS` is 1 and `R` is 18 or lower,'))
# ---- version 20 stands on 19
E='rules/entry-limits-specs.md'
ed(E,('**The version below.** Version 20 stands on version 18. Where a line of `tokens-specs.md` or an older file ends below 18,','**The version below.** Version 20 stands on version 19. Where a line of `tokens-specs.md` or an older file ends below 18,'))
line(E,'ENTRY-001',('exists at `R = 18` is in the range that `STANDIN-096` gives','exists at `R = 19` is in the range that `ACQUIRER-003` gives'))
line(E,'ENTRY-003',('has at `R = 18`','has at `R = 19`'))
for i in 'ENTRY-004','ENTRY-005': line(E,i,('run with `R = 18` and','run with `R = 19` and'))
for i in 'ENTRY-026','ENTRY-037','ENTRY-039','ENTRY-041': line(E,i,('`R = 18`','`R = 19`'))
line(E,'ENTRY-039',('an OPEN or an ENTRY line','an OPEN, an ACQUIRER or an ENTRY line'))
line(E,'ENTRY-041',('OPEN or ENTRY line','OPEN, ACQUIRER or ENTRY line'))
line(E,'ENTRY-051',('`R = 18`','`R = 19`'))
line(E,'ENTRY-054',('`OPEN-021` names for `R = 18`','`ACQUIRER-054` names for `R = 19`'))
# ---- its own
ed(S,('`SWITCH-…`, `REFUND-…` and `ACQUIRER-…` abbreviate','`SWITCH-…`, `REFUND-…`, `STANDIN-…`, `PAYOUT-…`, `PAY-…`, `OFFER-…`, `TOKEN-…`, `OPEN-…`, `ENTRY-…` and `ACQUIRER-…` abbreviate'),
 ('A line of the other files that says "`R` is 9", "9 to 18", "5 to 18" or "18 or lower" has a counterpart here for 19 and higher; every other line that holds at version 9 holds at version 19 as well.','Every line of the files of versions 1 to 18 that holds at an `R` of 18 and does not end there holds beside the lines here.'),
 ('- `Q` is the run parameter *number of acquirers*.','- `PARTIES` is the number of slots that the table has at `R = 18` for the same other run parameters (`PAY-008`, `OFFER-008`): `BASE + A × (PLACES + 25) + OFFERS × A × (1 + C)`, with `BASE` that of `payments-specs.md`.\n- `Q` is the run parameter *number of acquirers*.'),
 ('a *received* and a *credited* refund are those of `refunds-specs.md`;','a *received* and a *credited* refund are those of `refunds-specs.md`; a refund that was taken back (`REFUND.state` 2) is no credited one;'))
line(S,'ACQUIRER-002',('`1 + A × (2 + C + N + F) + I + Q + 1`','`PARTIES + I + Q + 1`'))
body(S,'ACQUIRER-003','When the run parameter `R` is 19, `Q` is in `1 ..= 65,534`, every other run parameter is in the range that `OPEN-001` gives for `R = 18` and `PARTIES + I + Q + 1` is at most `2^32 − 1`, the card year shall accept the run parameters.')
line(S,'ACQUIRER-006',('`R` is 9 in one and 19 in the other','`R` is 18 in one and 19 in the other'),('a `domain_id` of `1 + A × (2 + C + N + F)` or more, and the stream with `R = 9`','a `domain_id` (`u32` at record byte 16) of `PARTIES` or more, and the stream with `R = 18`'),
 ('equal slots 0 to `A × (2 + C + N + F)`, except','equal slots 0 to `PARTIES − 1`, except'),('which is 0 in the run with `R = 9`','which is 0 in the run with `R = 18`'))
line(S,'ACQUIRER-007',('`slot_count = 1 + A × (2 + C + N + F) + I + Q + 1`','`slot_count = PARTIES + I + Q + 1`'))
line(S,'ACQUIRER-008',('`issuer_party(i) = 1 + A × (2 + C + N + F) + i − 1`','`issuer_party(i) = PARTIES + i − 1`'),('`acquirer_party(q) = 1 + A × (2 + C + N + F) + I + q − 1`','`acquirer_party(q) = PARTIES + I + q − 1`'),('every slot below `1 + A × (2 + C + N + F)` as `REFUND-009` says.','every slot below `PARTIES` as at `R = 18`.'))
line(S,'ACQUIRER-009',('as `WIRE-040`, `LIFE-042`, `LIFE-044` and `REFUND-011` say, so that every other byte that has to be zero there still has to be.','as `LIFE-139`, `LIFE-042`, `LIFE-044` and `REFUND-011` say, so that every other byte that has to be zero there still has to be; a record of another kind names no bank, and all its bytes that have to be zero still have to be.'))
line(S,'ACQUIRER-014',('is `1 + A × (2 + C + N + F)` or more','is `PARTIES` or more'))
drop(S,'ACQUIRER-015'); drop(S,'ACQUIRER-022')
line(S,'ACQUIRER-020',('lay out every other byte of the slot as `REFUND-022` says for `R = 9`.','lay out every other byte of the slot as `REFUND-022` says.'))
line(S,'ACQUIRER-021',('lay out every other byte of the slot as `REFUND-020` says for `R = 9`.','lay out every other byte of the slot as `PAYOUT-024` says.'))
body(S,'ACQUIRER-024',W+'when an accepted `AUTH_DECIDE` record of account `a` whose `issuer` (`u16` at record byte 78) equals `1 + (a mod I)` has an `acquirer` (`u16` at record byte 100) that differs from `1 + (merchant mod Q)`, with `merchant` the `u32` at record byte 72, the card year shall take it as not routed and use 4 (`DECLINED_NO_ROUTE`) as its response code, also when the account is not open, the limit test refuses the request, the amount exceeds what is left, its `answer_ms` (`u32` at record byte 80) is above `STANDIN_TIMER_MS`, or it carries a number that is not good.')
body(S,'ACQUIRER-025',W+'when an accepted `AUTH_DECIDE` record has an `acquirer` (`u16` at record byte 100) that equals `1 + (merchant mod Q)`, with `merchant` the `u32` at record byte 72, the card year shall give it the response code that the lines of the other files give to a request with its `issuer` (`u16` at record byte 78).')
body(S,'ACQUIRER-029',W+'when a data record is accepted, the card year shall change no byte of a PARTY slot and neither byte 40 nor byte 41 of an APPROVAL slot, and byte 2 of a REFUND slot only as `ACQUIRER-028` states.')
line(S,'ACQUIRER-039',('other than by `ACQUIRER-034` to `ACQUIRER-037`, so that a payment, a late fee, an expiry, a reversal and a cut statement move none.','other than by `ACQUIRER-034` to `ACQUIRER-037`, `ACQUIRER-061` and `ACQUIRER-062`, so that a payment, one that comes back, interest, a late fee, an offer, a payout, the credit of a dispute, an expiry, a reversal and a cut statement move none.'))
after(S,'ACQUIRER-038',
 ('ACQUIRER-061',W+'when a step accepts a take-back of a refund of account `a`, the card year shall subtract its `REFUND.refund_amount` (`u32` at byte 8) from `PARTY.position` (`i64` at byte 0) and from `PARTY.day_net` (`i64` at byte 8) of `issuer_party(1 + (a mod I))`, whatever its `REFUND.debit` (`u32` at byte 28) and its `REFUND.stays` (`i32` at byte 36).'),
 ('ACQUIRER-062',W+'when a step accepts a take-back of a refund, the card year shall add its `REFUND.refund_amount` (`u32` at byte 8) to `PARTY.position` (`i64` at byte 0) and to `PARTY.day_net` (`i64` at byte 8) of `acquirer_party(1 + (merchant mod Q))`, with `merchant` the `REFUND.merchant` (`u32` at byte 16) of its slot, whatever its `REFUND.wrong_bank` (`u8` at byte 2), its `debit` and its `stays`.'),
 ('ACQUIRER-063',W+'when a step refuses a take-back, the card year shall leave every PARTY slot unchanged on its behalf.'))
body(S,'ACQUIRER-042',W+'when an effective TICK is applied, the card year shall change bytes 40 and 41 of APPROVAL slots and bytes 0 to 27 of PARTY slots only as an ACQUIRER line states.')
body(S,'ACQUIRER-043',W+'when an effective TICK is applied, the card year shall leave bytes 42 and 43 of every APPROVAL slot, byte 2 of every REFUND slot and bytes 28 to 63 of every PARTY slot unchanged.')
body(S,'ACQUIRER-044',W+'when a CHECKPOINT is accepted in any stream (a barrier), these shall be zero beside the bytes that `PAY-089` and, where `OFFERS` is 1, `OFFER-096` name: bits 1 to 7 of `REFUND.wrong_bank` (`u8` at byte 2) of every REFUND slot, and all of `wrong_bank` where the slot is not received, and bytes 28 to 63 of every PARTY slot (V13).')
line(S,'ACQUIRER-058',('is 1 (`APPROVED`) or whose entry `n − window_base` of `AUTH.decision_log` (`u64` at byte 16) is 1,','is 1, 6 or 12 (`APPROVED` or approved by the network) or whose entry `n − window_base` of `AUTH.decision_log` (`u64` at byte 16) is one of these,'))
line(S,'ACQUIRER-054',('beside the invariants that `REFUND-078` names,','beside the invariants that `OPEN-021` names for `R = 18`,'))
print('bad',BAD[0])
