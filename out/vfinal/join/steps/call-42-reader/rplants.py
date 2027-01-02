"""Misreadings planted by the reader in model A, in the lines that call 42 touched: what notices each?
 rows: the 98 examples of versions-together-examples.md and the joined cases; cb: credit-balance-examples.md; pay: 150 runs of joined_payouts.drawn at 14 and 150 at 15 against model B;
 dense: 250 runs of rdense.py against model B; again: none"""
from rh import *
import cured, joined_misread as jm, joined_payouts as jp, rdense, joined_rows, time
F='disputes_refunds.found'
PL=[
('verdicts before refunds on one day','PAYOUT-146',("[(e.credited_day, 0, e.posted_then","[(e.credited_day, 1, e.posted_then"),("[(day(d), 1, 0, d.o, d)","[(day(d), 0, 0, d.o, d)"),("for at, verdict, posted, o, e in plays:","for at, verdict, posted, o, e in [(x[0], not x[1], *x[2:]) for x in plays]:")),
('the last refund alone says what is returned of a dispute','PAYOUT-151',("out[n][0] = max(out[n][0], d.disputed - max(0, posted - amounts - won))","out[n][0] = max(0, d.disputed - max(0, posted - amounts - won))")),
('a verdict credits all that is in dispute, not what was found wrong','PAYOUT-152',("out[o][1] = min(disputes_refunds.found(e), max(","out[o][1] = min(e.disputed, max(")),
('what stays of refunds that went before is forgotten','PAYOUT-143',(" - sum(e.stays for e in rs)\n","\n")),
('more can stay than the refund takes off','PAYOUT-143',("max(-r.debit, min(r.refund_amount - r.debit, stays))","max(-r.debit, stays)")),
('a refund of the day of a verdict returns nothing of the dispute','PAYOUT-151',("or at <= day(d))","or at < day(d))")),
('a verdict counts from the refunds of its own day too','PAYOUT-152',("if x.credited_day > at]","if x.credited_day >= at]")),
('a verdict does not look at refunds that were taken back','PAYOUT-152',("[x.posted_then for x in rs if x.credited_day > at]","[x.posted_then for x in rs if x.credited_day > at and x.state == 1]")),
('refunded of an ended dispute keeps what it has credited','PAYOUT-147',("max(0, sum(without[d.o]) - d.credited)","sum(without[d.o])")),
('the room is judged by all that the refund took off','PAYOUT-104',("r.marks & PAID_SINCE or room < off:","r.marks & PAID_SINCE or room < off + stays:")),
('what stays has no part in the new money','PAYOUT-144',("Piece(r, 0, -r.stays, r.new_part - min(r.new_part, r.refund_amount - r.debit - r.stays), state=1)","Piece(r, 0, -r.stays, 0, state=1)")),
('the refunds of one day go by their stamp (the better reading)','PAYOUT-146',*cured.STAMPS),
('the interest that comes with an earlier cycle is not missing on the statement','PAY-208',("self.known(a, k - 1, 'missing') + paid + more)","self.known(a, k - 1, 'missing') + paid)")),
('a claim is judged again only where the test turned','PAY-201',("if (other or turned) and DISPUTED","if turned and DISPUTED")),
('the fee charged again goes to the payment credited last','PAY-203',("first = min(back, key=lambda y: y.credited_cycle)","first = max(back, key=lambda y: y.credited_cycle)")),
('the running cycle never has its test turned','PAY-201',("turned = z.due_day <= end and","turned = k < v and z.due_day <= end and")),
('the old part is raised by all that is put on','PAY-191',("+ off - min(r.new_part, off))","+ off - r.new_part)")),
('the first day of a dispute is the day after the opening','DISP-074',("self.m.opened(self.a))","self.m.opened(self.a) + 1)")),
]
def payruns(make,R,first,n):
    for s in range(first,first+n):
        par,recs=jp.drawn(s,R); a,b=make(par),joined_b.Model(**par)
        for x in recs:
            a.push(x); b.push(x)
            if x[22]==0xFC and bytes(a.t)!=bytes(b.t): return 'seed %d'%s
    return '-'
def dense(make,first,n):
    for s in range(first,first+n):
        rows=rdense.draw(s); M=lambda **p:make(p)
        if bytes(rdense.run(rows,M).t)!=bytes(rdense.run(rows,joined_b.Model).t): return 'seed %d'%s
    return '-'
def page(make):
    ex=jm.ex; _,sections,example=ex.PAGES['credit-balance-examples.md']; named=ex.named_by_the_page('credit-balance-examples.md',ex.placed(make))
    for sec in sections():
        try:
            if example(sec,named)[1]: return ex.name(sec)
        except Exception as e: return ex.name(sec)+' '+type(e).__name__
    return '-'
def guard(f,*a):
    try: return f(*a)
    except Exception as e: return type(e).__name__
lo,hi=(int(sys.argv[1]),int(sys.argv[2])) if len(sys.argv)>2 else (0,99)
for name,line,*ed in PL[lo:hi]:
    try: C=cured.make(*ed)
    except AssertionError as e: print('NOT PLANTED',name,e); continue
    mk=lambda par,C=C:C(**par)
    print(' | '.join((name,line,'rows '+guard(jm.cases,mk),'cb '+guard(page,mk),'pay14 '+guard(payruns,mk,14,760000,150),'pay15 '+guard(payruns,mk,15,761001,150),'dense '+guard(dense,mk,762000,250))),flush=True)
