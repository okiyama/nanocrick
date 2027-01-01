from ed import *
CS=D+'rules/credit-balance-specs.md'; CD=D+'rules/credit-balance-design.md'; PS=D+'rules/payments-specs.md'; PD=D+'rules/payments-design.md'
def line(area,n,text): return '- [ ] **NC-GYM-CARD-RULES-%s-%03d** — %s\n'%(area,n,text)
R14='Where the run parameter `R` is 14 or higher, '; R15='Where the run parameter `R` is 15 or higher, '; R17='Where the run parameter `R` is 17 or higher, '
CP='when a CHECKPOINT is accepted in any stream (a barrier), '
def swap(f,area,n,*p):
    """Changes one line of a specs file, found by its number."""
    t=open(W+f,encoding='utf-8').read(); k='- [ ] **NC-GYM-CARD-RULES-%s-%03d** '%(area,n); assert t.count(k)==1,(area,n)
    i=t.index(k); j=t.index('\n',i); s=t[i:j]
    for a,b in p:
        assert s.count(a)==1,(area,n,s.count(a),a); s=s.replace(a,b)
    open(W+f,'w',encoding='utf-8').write(t[:i]+s+t[j:])
def after(f,area,n,new):
    t=open(W+f,encoding='utf-8').read(); k='- [ ] **NC-GYM-CARD-RULES-%s-%03d** '%(area,n); i=t.index(k); j=t.index('\n',i)+1
    open(W+f,'w',encoding='utf-8').write(t[:j]+new+t[j:])
def drop(f,area,n):
    t=open(W+f,encoding='utf-8').read(); k='- [ ] **NC-GYM-CARD-RULES-%s-%03d** '%(area,n); i=t.index(k); j=t.index('\n',i)+1
    open(W+f,'w',encoding='utf-8').write(t[:i]+t[j:])

# ---- credit-balance-specs.md
ed(CS,("What a refund *takes off* is its `refund_amount − debit` (`DISP-157`), also of one that was taken back.",
"What a refund *takes off* is its `refund_amount − debit` (`DISP-157`), also of one that was taken back. What a take-back *puts on* is what the refund takes off less its `REFUND.stays` (`u32` at byte 36)."),
("- A refund that was taken back counts in the balance,","- A refund with `REFUND.stays` above 0 counts as the two refunds of `PAYOUT-144`.\n- A refund that was taken back counts in the balance,"))
swap(CS,'PAYOUT',24,('reserved bytes 32 to 47,','`REFUND.raised` (`u32` at byte 32), `REFUND.stays` (`u32` at byte 36), reserved bytes 40 to 47,'))
swap(CS,'PAYOUT',39,('shall add what the refund takes off, its `refund_amount` less its `debit`, to','shall add what it puts on, the refund\'s `refund_amount` less its `debit` and less its `stays` (`PAYOUT-143`), to'))
swap(CS,'PAYOUT',104,('less what the refund takes off is below 0','less what the take-back would put on is below 0'))
swap(CS,'PAYOUT',46,('bytes 48, 51 and 60 to 63 by one that is accepted','bytes 32 to 35 by the take-back of another refund (`PAYOUT-150`), bytes 36 to 39, 48, 51 and 60 to 63 by one that is accepted'))
swap(CS,'PAYOUT',140,('the card year shall lower `refunded` (`u32` at byte 36) of each open dispute with that number as `approval_slot` and a `reason` of 1 or 3 by what the refund takes off, but not below 0.',
 'the card year shall set `refunded` (`u32` at byte 36) of each open dispute with that number as `approval_slot` and a `reason` of 1 or 3 to the lesser of its value and the greatest of 0, its value less the refund\'s `REFUND.raised` (`u32` at byte 32), and its `disputed` less what is left of the approval (`DISP-142`) after the take-back.'))
swap(CS,'PAYOUT',138,('the card year shall take a refund that was taken back as a credited one for','the card year shall, except for the part that `DISP-161` names, which `PAYOUT-137` decides, take a refund that was taken back as a credited one for'))
swap(CS,'PAYOUT',139,('less what the refunds take off whose `REFUND.taken_back_cycle` (`u8` at byte 51) is `c`','less what the take-backs put on of the refunds whose `REFUND.taken_back_cycle` (`u8` at byte 51) is `c`'))
swap(CS,'PAYOUT',76,('bytes 1, 20 to 27, 51 and 60 to 63 of every REFUND slot excepted','bytes 1, 20 to 27, 32 to 39, 51 and 60 to 63 of every REFUND slot excepted'))
swap(CS,'PAYOUT',85,('less the held money of the account on day `d + 1`, plus','less the held money of the account on day `d + 1`, plus'),
 ('(VC5)','; the line speaks of no account with an approval whose `APPROVAL.response` (`u8` at byte 49) is 6 or 12 (VC5)'))
swap(CS,'PAYOUT',124,('less `LEDGER.confirmed_holds` (`i64` at byte 8) of its account is below 0, and clear otherwise (VC5)',
 'less `LEDGER.confirmed_holds` (`i64` at byte 8) of its account and, where `R` is 15 or higher, less the held money of the account on day `d + 1` is below 0, and clear otherwise; the line speaks of no account with an approval whose `APPROVAL.response` (`u8` at byte 49) is 6 or 12 (VC5)'))
swap(CS,'PAYOUT',86,('unless `LEDGER.confirmed_holds` (`i64` at byte 8) exceeds `AUTH.credit_limit` (`u32` at byte 24) (VC6)',
 'unless `LEDGER.confirmed_holds` (`i64` at byte 8) plus, where `R` is 15 or higher, the held money of the account on day `d + 1` exceeds `AUTH.credit_limit` (`u32` at byte 24), or the account has an approval whose `APPROVAL.response` (`u8` at byte 49) is 6 or 12 (VC6)'))
swap(CS,'PAYOUT',92,('`LEDGER.cycle_payments` (`i64` at byte 48) what its refunds whose `REFUND.state` (`u8` at byte 48) is 1 take off,','`LEDGER.cycle_payments` (`i64` at byte 48), what its refunds whose `REFUND.state` (`u8` at byte 48) is 1 take off, the `REFUND.stays` (`u32` at byte 36) of those that were taken back,'))
after(CS,'PAYOUT',140,
 line('PAYOUT',142,R14+'when a step credits a refund, the card year shall set `REFUND.raised` (`u32` at byte 32) of its slot to the greatest amount by which `DISP-167` raises the `refunded` of one dispute on behalf of this refund, and to 0 when it raises none.')
+line('PAYOUT',146,R14+'when a step accepts a take-back of a refund that names an approval, the card year shall take as the *own share* of each dispute with that number as `approval_slot`, a `reason` of 1 or 3, a `state` of 2 to 5 and a `credited_on` that is not before the `REFUND.credited_day` (`u32` at byte 52), and of which something was found wrong, the lesser of two amounts, and not below 0: what is left of the approval (`DISP-142`) without this refund; and the lesser of what was found wrong and `disputed` less the greater of 0 and `refunded − raised`, less `credited`.')
+line('PAYOUT',143,R14+'when a step accepts a take-back, the card year shall set `REFUND.stays` (`u32` at byte 36) of its slot to the lesser of what the refund takes off and the sum of the own shares of `PAYOUT-146`, so that the cardholder keeps what was found wrong and only the refund has returned.')
+line('PAYOUT',147,R14+'when a step accepts a take-back, the card year shall set `refunded` (`u32` at byte 36) of each dispute for which `PAYOUT-146` names an own share to the lesser of its value and the sum of that share and the greatest of 0, `refunded − raised`, and `disputed − credited` less what is left of the approval (`DISP-142`) without this refund.')
+line('PAYOUT',150,R14+'when `PAYOUT-140` or `PAYOUT-147` leaves the `refunded` of a dispute, its own share apart, above the greater of 0 and its value less the `raised` of the refund that was taken back, the card year shall add the greatest such excess to `REFUND.raised` (`u32` at byte 32) of the credited refund that names the approval and has the latest `REFUND.credited_day` (`u32` at byte 52), of several the one with the highest slot id, but not beyond its `refund_amount`.')
+line('PAYOUT',144,R14+'the card year shall take a taken-back refund with `REFUND.stays` above 0, in every line that counts refunds, as two with the bytes of its slot and a `debit` of 0: a credited one of `stays`, and one of the rest of what it takes off that was taken back; of its `new_part` (`u32` at byte 56) the second has as much as it can hold, and the first what is left.')
+line('PAYOUT',145,R17+'when a step makes an asked or an aged payout, the card year shall take `AUTH.standin_sum`, as it stands at that point of the step, off the room (`PAYOUT-037`) in `PAYOUT-049` and `PAYOUT-054`.'))
after(CS,'PAYOUT',87,
 line('PAYOUT',148,R14+CP+'each REFUND slot shall have a `REFUND.raised` (`u32` at byte 32) of 0 when its `REFUND.state` (`u8` at byte 48) is 0, and never one above its `refund_amount` (VC7).')
+line('PAYOUT',149,R14+CP+'each REFUND slot shall have a `REFUND.stays` (`u32` at byte 36) of 0 when its `REFUND.state` (`u8` at byte 48) is not 2, and never one above what the refund takes off (VC7).'))

# ---- credit-balance-design.md
ed(CD,("| 24 | u32 | `take_back_amount` | I | |\n","| 24 | u32 | `take_back_amount` | I | |\n| 32 | u32 | `raised` | S | by how much its credit raised `refunded` of an open dispute (§14.1) |\n| 36 | u32 | `stays` | S | what stays of a refund that was taken back (§14.1) |\n"),
("2 to 3 and 32 to 47 stay free.","2 to 3 and 40 to 47 stay free."),
("6. the room is at 0 or above afterwards.\n\nThen the balance rises by what the refund has taken off it, which is the amount less the `debit` of a dispute (§14.1), and","6. the room is at 0 or above afterwards.\n\nThen the balance rises by what the refund has taken off it, which is the amount less the `debit` of a dispute, and less what was found wrong meanwhile and only the refund has returned (§14.1), and"),
("    paid = max(0, min(credit, room))                (HR-C2)\n","    paid = max(0, min(credit, room))                (HR-C2)\n\nFrom version 15 on the room is less by held money, and from version 17 on by what the network has approved in the open block (§14.1).\n"),
("| VC5 | one table | the barrier behind the step that pays, when that step ends at midnight | After an asked payout the balance is the lesser of 0 and the limit less the holds |","| VC5 | one table | the barrier behind the step that pays, when that step ends at midnight | After an asked payout the balance is the lesser of 0 and the limit less the holds and, from version 15 on, less the held money. `HELD_BACK` says that the second was less. An account for which the network has answered is left out |"),
("Where the last `PAYOUT_CYCLES` statements are all in credit, the holds are larger than the limit |","Where the last `PAYOUT_CYCLES` statements are all in credit, the holds and the held money are larger than the limit. An account for which the network has answered is left out |"),
("plus interest and late fees. An account for which the network has answered is left out |","plus interest and late fees and, from version 15 on, its returned payments. An account for which the network has answered is left out |"),
("| A late issuer (versions 6 and 17) | An approval of the network that no record has reported yet has no hold, so the room does not know of it |",
 "| A late issuer (versions 6 and 17) | An approval of the network that no record has reported yet has no hold. From version 17 on `AUTH.standin_sum` has the sum of the open block, and a payout leaves room for it (`PAYOUT-145`, CD13 of `versions-together-examples.md`). One that was reported while the block is open counts twice for the days that the block lasts, and what is kept back can be asked for again. Under version 6 the room does not know of it |"),
("It puts 30,000 on again","It puts 30,000 on again") if 0 else ("| VC12 | one table | every barrier | An account was never paid more than came in for it,","| VC12 | one table | every barrier | An account was never paid more than came in for it, what stays of a refund and"),
)
t=open(W+CD,encoding='utf-8').read()
i=t.index('*The cap of an open dispute rises again* (HR-C15).'); j=t.index('\n',i)
t=t[:i]+'''*The cap of an open dispute rises again* (HR-C15). A refund lowers what an open dispute can still credit (`DISP-167`), and its slot keeps by how much, in `raised` (`PAYOUT-142`). Taken back, it gives that much back and no more (`PAYOUT-140`). 100,000 are in dispute; a refund of 60,000 returns 60,000 of them; a part of 200,000 is posted that nobody disputes; a second refund of 100,000 then returns nothing of the dispute, and when it goes, `refunded` stays 60,000 (CD12 of `versions-together-examples.md`). `raised` is one number for a refund. Where it raised `refunded` of several open disputes by different amounts it is the greatest, and each of them gets that much back, as far as the purchase still bears it. What a second refund returns as well as the first counts as raised by the second once the first is gone (`PAYOUT-150`). The other way round the slot says too little: where two refunds return the disputed part only together, the later one has raised `refunded`, and when the earlier one goes, the dispute does not get the part back (§17).

*A claim that was won stays won.* A dispute that ends while its purchase stands refunded credits only what the refund has not returned. When the refund is then taken back, the dispute is judged again: what was found wrong and only the refund has returned *stays* of it (`PAYOUT-146`, `PAYOUT-143`). The take-back puts on the rest. 60,000 claimed, refunded, found wrong and taken back leave 0 owed (CD7). With a refund of 30,000 the dispute credits the other 30,000, and the take-back again puts on nothing (CD10). `stays` is the merchant's loss, as the credit would have been had the dispute ended after the take-back. Everything that reads refunds reads such a slot as two, one that stands and one that went (`PAYOUT-144`), so the balance of a day, a statement and a later claim come out as if the merchant had refunded only what stays. Since nothing is owed, no later statement asks for a minimum and no late fee follows, and that the same claim cannot be made twice costs nothing.

A dispute that was refused because nothing was left stays refused (§17).'''+t[j:]
for a,b in (('| HR-C15 | What a take-back does to an open dispute about the purchase | the credit it can get rises again by what the refund took off |','| HR-C15 | What a take-back does to a dispute about the purchase | the credit an open one can get rises again by what the refund had taken from it; of one that was won the cardholder keeps what was found wrong |'),
 ('| §7.2, a take-back | 038 to 042, 045, 046, 099 to 106 |','| §7.2, a take-back | 038 to 042, 045, 046, 099 to 106 |'),
 ('| §14.1, interest and disputes | 135 to 138, 140 |','| §14.1, interest, disputes and the network\'s approvals | 135 to 138, 140, 142 to 147, 150 |'),
 ('| §10, VC1 to VC12 | 081 to 092, 116 to 128, 131 to 133 |','| §10, VC1 to VC12 | 081 to 092, 116 to 128, 131 to 133, 148, 149 |'),
 ('| **How a take-back knows of a payout** |','| **A claim that was won while the refund stood** | What was found wrong stays of the refund | The dispute credits it at the take-back, or the take-back is refused | A credit of an ended dispute would change a statement\'s story after its cut and need a day of its own. A refusal would leave the merchant without what nobody found wrong. |\n| **How much of `refunded` goes back** | What the refund had raised, kept in its slot | All that it takes off | The second gives a dispute money that another refund has returned already: 100,000 credited in CD12, where 40,000 are right. |\n| **How a take-back knows of a payout** |')):
    assert t.count(a)==1,a; t=t.replace(a,b)
i=t.index('7. What becomes of a dispute that was decided while'); j=t.index('8. Which comes first on a day on which a request ends')
t=t[:i]+'''7. Whether a claim that was refused because a refund had returned everything is judged again when the refund is taken back. 60,000 refunded on 10 January, claimed on the 11th and taken back in the same window: the claim is refused (state 11), and 60,000 are owed and not in dispute. Judged again they would be in dispute.
'''+t[j:]
t=t.rstrip('\n')+'''
10. Which comes first in one step, a take-back or a claim. Here the take-back (`PAYOUT-036`), so the claim of the same window sees the purchase as it stands without the refund.
11. What a dispute gets back when two refunds have returned the disputed part only together and the earlier one is taken back. 200,000 posted, 50,000 of them in dispute, two refunds of 100,000: the second raises `refunded` to 50,000. When the first goes, 100,000 of the purchase stand, and the dispute can still credit nothing. Without the first refund it would credit 50,000. The slot says what a refund raised and not what it would have raised alone.
12. A part that is posted on the day on which a refund is taken back. The days between the cut and the due day count the refund on its day whole (`PAYOUT-136`), so that day is given back for the part too: a part of 100,000 costs 100,000 cent-days less, 200 cents at 73% a year, in the cardholder's favour.
'''
open(W+CD,'w',encoding='utf-8').write(t)

# ---- payments-specs.md
t=head(PS)
i=t.index('**What is open.**'); j=t.index('\n\n',i)
t=t[:i]+'''**A disputed account.** `PAY-069`, `PAY-145` to `PAY-148`, `PAY-152`, `PAY-169` to `PAY-175`, `PAY-177`, `PAY-178` and `PAY-187` are stated for an account that is not disputed. For a disputed one the paragraph *A payment that comes back to a disputed account* stands in their place. What is left open for an account with an offer, `OFFER-134` names.'''+t[j:]
def rep(a,b):
    global t
    assert t.count(a)==1,(t.count(a),a[:100]); t=t.replace(a,b)
rep('`PAY-158` to `PAY-185`, `PAY-193` and `PAY-194` the invariant checker.','`PAY-158` to `PAY-185`, `PAY-194` and `PAY-215` to `PAY-218` the invariant checker.')
rep('in which every answer to a request, every late fee, every payout and every take-back is that of the run itself, with its amount and its day.','in which every answer to a request, every late fee, every payout and every take-back is that of the run itself, with its amount and its day.\n- The *kept book* of a disputed account is what `disputes-specs.md` works out from its slots: `J(i, t)`, `K(i, t)` and what rests on them. Its *cut statements without the returned payments* are those of `PAY-210`, `PAY-196` and `PAY-197`.')
i=t.index('## PAY: money beyond what was owed')
new='## PAY: a payment that comes back to a disputed account\n\n'
L=lambda n,x: line('PAY',n,R15+x)
BACK='when a step takes payments back from a disputed account, '
new+=L(195,'when a step takes payments back, the card year shall, for each cycle `k` with `k0 <= k < v` and each returned payment of the account with `credited_cycle <= k < returned_cycle`, set the `PAYMENT.sum` of number `k − credited_cycle` (`u32` at byte 12 for 0, at byte 36 for 1 and at byte 60 for 2) to the lesser of `q(k)` and `2^32 − 1`, whether or not the account is disputed.')
new+=L(210,'when the card year reads a cut `statement(a, k)` for the kept book of an account and a returned payment of the account has `credited_cycle <= k < returned_cycle`, it shall take `PAYMENT.sum` of number `k − credited_cycle` of that payment in the place of `STATEMENT.interest_sum`.')
new+=L(196,'when the card year reads a cut `statement(a, k)` for the kept book of an account with a returned payment and `credited_cycle <= k < returned_cycle`, it shall take in the place of `STATEMENT.new_balance` the sum of `STATEMENT.purchases` up to `k`, `K(h, k)` for `h < k`, `J(h, k)` for `h <= k` and the payouts up to `k`, less the payments that stand and were credited up to `k`, less what the refunds take off that stood at the cut, and less the `credited` of the disputes with a `closed_cycle` up to `k`.')
new+=L(197,'when the card year reads a cut `statement(a, k)` for the kept book of an account with a returned payment and `credited_cycle <= k < returned_cycle`, it shall take `NO_GRACE` as set exactly when `k > 0`, what stands for `statement(a, k − 1)` is less than `B(k − 1, k)`, and not both `B(k − 1, k) < B(k − 1, k − 1)` and `P(k − 1) >= B(k − 1, k)`.')
new+=L(198,BACK+'the card year shall take for each cycle `k` from `k0` to `v`, in ascending order, as `y(k)` the sum of `J(h, k) + K(h, k)` over `h < k` after the cycles below `k` were formed anew, less the same sum as it was before the step.')
new+=L(207,BACK+'the card year shall for each cycle `k` from `k0` to `v`, before it takes `q(k)`, add `y(k)` to `balance(d)` of each closed day `d` of cycle `k` on which the account was open.')
new+=L(208,BACK+'the card year shall for each cycle `k` from `k0` to `v` with `k > 0`, before it takes `q(k)`, add `y(k)` to `missing(k − 1)`.')
new+=L(211,BACK+'the card year shall take a cycle `k` from `k0` to `v` as begun charged when `G(k − 1, k)` holds, and its test as failed when the `due_day` of `statement(a, k − 1)` is among its closed days and `PAY-197` gives `NO_GRACE` for it.')
new+=L(201,BACK+'the card year shall for each cycle `k` from `k0` to `v`, before it takes `q(k)`, set `SET_ASIDE` of each dispute of the account with a `state` of 1 to 6 whose posting day, `opened_on`, lies in the cycle, or is `f`, to 0 when the cycle began charged, or when its test failed and the due day lies before `opened_on`, and to 1 otherwise, as the claim would have found it.')
new+=L(202,BACK+'the card year shall, when `PAY-201` changes a `SET_ASIDE`, move `balance(d)` and `purchases(d)` of each closed day by what `DISP-096` sets aside on the day for them before the change less what it does after it.')
new+=L(212,BACK+'the card year shall take as the interest added the sum of `J(h, v)` over `h < v` after the step less the same sum before it, in the place of the sum of `x(k)` in `PAY-071`, `PAY-151` and `PAY-152`.')
new+=L(209,BACK+'the card year shall take as the fee *charged again* the sum of `K(h, v)` over `h < v` after the step less the same sum before it, and add it to `LEDGER.posted_balance` (`i64` at byte 0), also when `LEDGER.cycle_late_fee` (`u16` at byte 58) is not 0 or a fee was charged for the same statement before.')
new+=L(203,BACK+'the card year shall, when the fee charged again is not 0, write it into `PAYMENT.fee_charged` (`u16` at byte 58) and set bit 2 (`FEE_AGAIN`) of `PAYMENT.marks` (`u8` at byte 49), both of the payment of the group with the lowest `credited_cycle`, and of several such the one with the lowest number.')
new+=L(204,BACK+'the card year shall make the test of the minimum again after the interest as `PAY-060` to `PAY-065` say, with `Q`, `U` and `V` of the kept book as the interest formed again leaves it.')
new+=L(205,'when a settlement step processes the `due_day` of the last statement `statement(a, m − 1)` of a disputed account, the card year shall set `missing(m − 1)` to the amount that `DISP-102` and `PAY-136` multiply for it, also below 0, whether or not the test fails.')
new+=L(199,'when a dispute ends with something found wrong, the card year shall lower `balance(d)` of each closed day `d` of the running cycle whose addition is in `LEDGER.interest_sum` by what `DISP-096` sets aside on it with this credit less what it sets aside without it, by the interest that `DISP-090` gives back, and by the fees that it gives back, one for missing `statement(a, v − 1)` on the days after its `due_day` alone.')
new+=L(200,'when a dispute ends with something found wrong, the card year shall lower `purchases(d)` of each closed day `d` of the running cycle whose addition is in `LEDGER.interest_sum` by what `DISP-098` leaves out on it with this credit less what it leaves out without it, also below 0.')
new+=L(206,'when a dispute ends with something found wrong after the addition of the `due_day` of `statement(a, v − 1)`, the card year shall move `missing(v − 1)` by the amount that `DISP-102` multiplies with this credit less what it multiplies without it.')
new+=L(213,'when a step that takes payments back from a disputed account is applied, and at every later step, `LEDGER.posted_balance` (`i64` at byte 0), `LEDGER.interest_sum` (`i64` at byte 40) and `LEDGER.grace` (`u8` at byte 57) of the account shall equal those of the account without the returned payments, a late fee that was charged at a return (`PAY-140`, `PAY-209`) owed there from the day of the return on; but for an account on which the credit of a dispute left a closed day of its cycle with a `balance(d)` below 0, where `payments-design.md` §19 has the difference.')
new+=L(214,'when disputes of an account have given fees back, the card year shall keep the sum of their `fee_credited` at most the sum of its charged late fees and of `PAYMENT.fee_charged` of its payments with `FEE_AGAIN`.')
t=t[:i]+new+'\n'+t[i:]
open(W+PS,'w',encoding='utf-8').write(t)
swap(PS,'PAY',33,('reserved bytes 12 to 15,','`PAYMENT.sum0` (`u32` at byte 12),'),('reserved bytes 36 to 39,','`PAYMENT.sum1` (`u32` at byte 36),'),('`PAYMENT.returned_day` (`u16` at byte 56), `PAYMENT.fee_charged` (`u16` at byte 58) and reserved bytes 60 to 63.','`PAYMENT.returned_day` (`u16` at byte 56), `PAYMENT.fee_charged` (`u16` at byte 58) and `PAYMENT.sum2` (`u32` at byte 60).'))
swap(PS,'PAY',34,('for `TOO_LATE` and bit 1 for `MINIMUM_MISSED`,','for `TOO_LATE`, bit 1 for `MINIMUM_MISSED` and bit 2 for `FEE_AGAIN`,'))
swap(PS,'PAY',186,('the card year shall change none of the bytes 32 to 63 of that slot in the step.','the card year shall change none of the bytes 32 to 63 of that slot in the step but 36 to 39 and 60 to 63 (`PAY-195`).'))
swap(PS,'PAY',183,('shall have the bytes 32 to 63 that it had there','shall have the bytes 32 to 35 and 40 to 59 that it had there'))
swap(PS,'PAY',89,('bytes 1, 12 to 15, 36 to 39 and 60 to 63 of every PAYMENT slot','byte 1 of every PAYMENT slot'))
swap(PS,'PAY',164,('bytes 40 to 47 and 54 to 59 zero and `MINIMUM_MISSED` not set','bytes 12 to 15, 36 to 47 and 54 to 63 zero and neither `MINIMUM_MISSED` nor `FEE_AGAIN` set'))
swap(PS,'PAY',161,('bytes 32 to 59 of','bytes 12 to 15 and 32 to 63 of'))
swap(PS,'PAY',99,('bytes 0 to 31, `state`','bytes 0 to 11 and 16 to 31, `state`'))
swap(PS,'PAY',188,('the sum of `PAYMENT.fee_charged` (`u16` at byte 58) over the account\'s returned payments whose','the sum of `PAYMENT.fee_charged` (`u16` at byte 58) over the account\'s returned payments without `FEE_AGAIN` whose'),('has a `fee_charged` other than 0.','has a `fee_charged` other than 0 without `FEE_AGAIN`.'))
swap(PS,'PAY',136,('for an account that is not disputed, `missing(m − 1) ×','for an account that is not disputed, `missing(m − 1) ×')) if 0 else None
drop(PS,'PAY',193)
swap(PS,'PAY',102,('and every invariant that `PAYOUT-093` names for the version of the run and that none of `PAY-091`, `PAY-193` and `PAY-194` leaves out.','and every invariant that `PAYOUT-093` names for the version of the run and that neither `PAY-091` nor `PAY-194` leaves out, DV4 and DV5 in the form of `PAY-215` and `PAY-216` where these speak of the account.'))
swap(PS,'PAY',194,('for a disputed account that has no returned payment, none of VY5, VY7 and VY9, and name them as skipped.',
 'for a disputed account, none of VY5, VY7 and VY9 nor `PAY-178` and `PAY-218` of VY8, and, when it has a returned payment, none of V19, V20, V24, V25, VI1, VI2 and VI5 either, and name them as skipped.'))
after(PS,'PAY',194,
 L(215,CP+'for each disputed account with a returned payment, the sum of `fee_credited` over its ended disputes shall equal the sum of `F(i) − K(i, m)` over `i < m`, plus the sum of `PAYMENT.fee_charged` over its payments with `FEE_AGAIN` (DV4).')
+L(216,CP+'for each disputed account with a returned payment, the sum of `interest_credited` over its ended disputes shall equal the interest of its cut statements as printed, plus the sum of `PAYMENT.interest_added` over its payments, less the sum of `J(i, m)` over `i < m` (DV5).')
+L(217,CP+'`PAYMENT.sum` of number `j` of every PAYMENT slot shall be 0 unless its `state` is 2 and `credited_cycle + j < returned_cycle` (VY2).')
+L(218,CP+'`PAYMENT.sum` of number `j` of each returned payment of an account that is not disputed and that `PAY-100` does not leave out, with `credited_cycle + j < returned_cycle`, shall be the lesser of `2^32 − 1` and the cent-days that the recount of `PAY-100` gives for cycle `credited_cycle + j` (VY8).'))
t=open(W+PS,encoding='utf-8').read(); t=t.replace('**NC-GYM-CARD-RULES-PAY-100** —','**NC-GYM-CARD-RULES-PAY-100** —')
open(W+PS,'w',encoding='utf-8').write(t)

# ---- payments-design.md
ed(PD,("| 12 | 4 × u8 | reserved | — | |\n","| 12 | u32 | `sum0` | S | cent-days of the cycle of its credit as they are without the payments that came back (§8.6); stops at `2^32 − 1` |\n"),
("| 36 | 4 × u8 | reserved | — | |\n","| 36 | u32 | `sum1` | S | the same of the cycle after it |\n"),
("| 60 | 4 × u8 | reserved | — | |\n","| 60 | u32 | `sum2` | S | the same of the one after that |\n"),
("bit 1 `MINIMUM_MISSED`: a minimum was found unpaid because it came back |","bit 1 `MINIMUM_MISSED`: a minimum was found unpaid because it came back; bit 2 `FEE_AGAIN`: `fee_charged` is a fee that a dispute had given back (§8.6) |"),
("I is `card.issuer` at intake, S settlement.","I is `card.issuer` at intake, S settlement. A cycle that closed between a payment and its return is one of three (§8.3)."),
("the new purchases of the cycle less the same, never below 0 |","the new purchases of the cycle less the same, below 0 only where a dispute has given back what an earlier day had left out (`PAY-200`) |"),
("Then come the refunds, the claims, the take-backs, the payouts and the verdicts, as at version 14, and the closed days in ascending order, each with the day's addition, the due tests, the disputes that lapse and the cycle closes, and at the end the room (§9.2).",
 "Then come the refunds, the take-backs, the claims and the verdicts, as at version 14 (`PAYOUT-036`), and the closed days in ascending order, each with the day's addition, the due tests, the disputes that lapse, the asked payout and the cycle close with its aged payout, and at the end the room (§9.2)."),
("**One fee in a cycle** (HR-Y7).","**One fee in a cycle** (HR-Y7), with the exception of §8.6."),
("## 9. Money Beyond What Was Owed\n",'''### 8.6 An account with a dispute

**What a return does to an account is the same whether or not it has a dispute: it becomes the account without the payment** (HR-Y11). 30,000 are bought on 1 January and 28,000 of them disputed on the 3rd; 2,000 are paid on the 20th and come back on the 28th. The statement stands unpaid with 2,000, so 52,000 cent-days are in the sum after the step, and the 28,000 in dispute bear nothing (PB9 of `versions-together-examples.md`).

§8.1 cannot do that with what it keeps. What a dispute leaves out of a day, of a statement and of a minimum is worked out from the cut statements, by the kept book of `disputes-design.md` §7. A statement that was cut before the return says what was so with the payment. Three things are therefore read otherwise for a cycle that closed between the credit and the return:

| Of the cut statement | Read | Line |
|---|---|---|
| the cent-days | from `sum0` to `sum2` of the payment | `PAY-195`, `PAY-210` |
| the balance | added up from purchases, payments that stand, refunds, credits, payouts, fees and interest | `PAY-196` |
| whether its full-balance test failed | from the payments that stand and were in time | `PAY-197` |

Then the cycles are judged one after the other as in §8.1. For each the book says what every statement before it would have cost by then, in interest and in fees, and the difference to what it said before the step joins the days and what is missing. Whether a claim found interest running decides if its amount is set aside on the days (`SET_ASIDE`). That is judged again too: with the payment the cycle was free, without it it was not.

**A late fee can be charged again** (HR-Y12). A minimum is missed, the fee is charged, a dispute shows that what was paid late covered what was really due, and the fee goes back. Then the payment comes back. Nothing was paid, and the same account without the payment owes the fee, up to what the minimum would have been. It is charged at the return, although the cycle has had its fee, and stands on the payment with the mark `FEE_AGAIN`. 30,000, minimum 2,500, 28,000 of them disputed, 2,000 paid a day late: 2,500 charged, 2,500 back, and after the return 2,000 charged (PB10). What the dispute has given back stays written on it. A second dispute can give back what is charged and no more: 2,000 in PB10. Without the new charge on the payment the two would have given back 4,500 of 2,500 (`PAY-214`).

**The end of a dispute after a return, or before one,** moves the kept days of the running cycle and what is missing on the last statement by what it moves in the sum (`PAY-199`, `PAY-200`, `PAY-206`). The due day of a disputed account writes what was missing then (`PAY-205`). So a payment that comes back later finds the figures of the account as it is judged now, and a claim that was denied long ago changes nothing (PB11).

**How far it goes.** A `sum` stops at `2^32 − 1` cent-days, an average balance of 1,385,000 dollars over a cycle of 31 days. Beyond that the book of a disputed account reads too little for the cycle. The fee that is charged again is owed from the day of the return, like every fee of a return, so the interest on it is not that of the account without the payment. And a credit that leaves days in credit takes more off the sum of an account than those days had cost (`disputes-design.md` §7.4, item 1); a sum that is formed anew from the days does not (§19).

## 9. Money Beyond What Was Owed
'''),
("| V20, V24, V25 | VY5 takes their place |","| V20, V24, V25 | VY5 takes their place for an account without a dispute. For one with a dispute they hold as at version 14, as long as no payment has come back |"),
("| DV4, DV5 | evaluated for accounts without a returned payment (`DISP-127`, `DISP-128`). On others the fee and the interest that a return adds are not what the kept book of the disputes works out |",
 "| DV4, DV5 | at the end of each cycle for an account without a returned payment (`DISP-127`, `DISP-128`), and for the state of the table on one with a returned payment (`PAY-215`, `PAY-216`): what was printed and added less what the disputes gave back is what the book asks for |"),
("They are one gap: `held` is written once,",'''**A disputed account with a returned payment is judged by less.** Its printed minimum, its past-due marks and the sums of its statements rest on what was so before the return, and one table no longer has that. V19, V20, V24, V25, VI1, VI2, VI5, VY5, VY7 and VY9 are named as skipped for it (`PAY-194`). Balance, interest, grace, credits and fees are held by V2, V3, V4, DV4 and DV5, and by `PAY-213`: a second run of the same records without the payments that came back.

The three of the table are one gap: `held` is written once,'''),
("A payment can come back after a credit was given; both stand. What else a return does to an account with a dispute is open (§19) |","A payment can come back after a credit was given; both stand. Interest and fees are then those of the same account without the payment (§8.6, PB9 to PB12) |"),
("| HR-Y10 | Held money | what a payment brings beyond balance and open holds, for as long as it can come back |\n","| HR-Y10 | Held money | what a payment brings beyond balance and open holds, for as long as it can come back |\n| HR-Y11 | A return on an account with a dispute | interest, grace and fees become those of the account without the payment |\n| HR-Y12 | A fee that a dispute gave back | charged again when the payment behind it comes back, also in a cycle that has had its fee |\n"),
("| **Files** | A design, a specs and an examples file of its own | Sections in those of the versions before |",'''| **A return on an account with a dispute** | It becomes the account without the payment | What was missing when the statement was cut counts again | The second charges interest on money in dispute: 696,000 cent-days for 52,000 in PB9 |
| **A fee that a dispute gave back** | It is charged again when the payment behind it comes back | One fee in a cycle stays one | The second lets a bad payment undo a fee. 0 is charged in PB10, and 2,000 without the payment |
| **Where the cent-days of a closed cycle are kept** | On the payment that came back | In HISTORY, or worked out from the kept days | HISTORY has four statements, and a dispute can end years later. The days are kept for 92 |
| **Files** | A design, a specs and an examples file of its own | Sections in those of the versions before |'''),
("| `NC-GYM-CARD-RULES-PAY-193` to `NC-GYM-CARD-RULES-PAY-194` | What a checker passes over on a disputed account | 12, 19 |",
 "| `NC-GYM-CARD-RULES-PAY-194`, `NC-GYM-CARD-RULES-PAY-215` to `NC-GYM-CARD-RULES-PAY-218` | What a checker judges and passes over on a disputed account, and the kept cent-days | 12, 13 |\n| `NC-GYM-CARD-RULES-PAY-195` to `NC-GYM-CARD-RULES-PAY-214` | A payment that comes back to an account with a dispute | 8.6 |"))
t=open(W+PD,encoding='utf-8').read(); i=t.index('5. What becomes of a late fee that a dispute gave back'); t=t[:i].rstrip('\n')+'''
5. Whether a payment that comes back keeps a favour that a dispute has given. `DISP-092` takes `amount × days` off the sum of the running cycle and stops at 0 for the whole sum, so days that the credit leaves below 0 take something off the others. §8.1 forms the sum from the days, and each of them stops at 0 by itself. 100,000 bought on 1 January at 36.5%, nothing paid until 80,000 come on 10 February; 60,000 claimed on 5 February and found wrong on the 20th. The sum is 0 from then on. If 1,000 more were paid on 11 February and come back on the 25th, it is 329,920 cent-days, 329 cents more than without them. The sum would be the same in both if `DISP-092` read the days from version 15 on; then the account without the returned payment would be charged the 329 cents as well.
'''; open(W+PD,'w',encoding='utf-8').write(t)
print('pay ok')
