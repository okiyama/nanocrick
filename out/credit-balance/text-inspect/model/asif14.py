"""Does an account whose refund was taken back end as if the refund had never come?  asif14.py STREAMS SEED"""
import sys,collections; sys.dont_write_bytecode=True
from live14 import *
from cardrules.model import Slot
def slotid(r): return struct.unpack_from('<I',r,16)[0]
def cat(r): return struct.unpack_from('<H',r,20)[0] if r[22]==1 else 0
def one(seed):
    p,recs,_=make(seed,hostile=False); m,ctl,_,_=play(p,recs); c=collections.Counter(); ex={}
    for a in range(p.A):
        for k in range(p.F):
            if m.refund(a,k).state!=2: continue
            s=p.refund(a,k); w,_,_,_=play(p,[r for r in recs if not(cat(r) in(11,15) and slotid(r)==s)]); c['taken back']+=1
            d=set(); fee=lambda x: sum(x.statement(a,j).late_fee for j in range(m.C))+x.ledger(a).cycle_late_fee
            if fee(m)!=fee(w): d.add('late fees'); c['late fees '+('lower' if fee(m)<fee(w) else 'higher')]+=1
            if [m.approval(a,n).response for n in range(p.N)]!=[w.approval(a,n).response for n in range(p.N)]: d.add('a purchase was approved or declined otherwise')
            pay=lambda x:[(q.day,q.amount) for q in (x.pay(a,y) for y in range(1,p.Y)) if q.state]
            if pay(m)!=pay(w): d.add('payouts')
            if [m.statement(a,j).minimum_due for j in range(m.C)]!=[w.statement(a,j).minimum_due for j in range(m.C)]: d.add('a printed minimum')
            if any((m.refund(a,i).new_part,m.refund(a,i).marks&7)!=(w.refund(a,i).new_part,w.refund(a,i).marks&7) for i in range(p.F) if i!=k): d.add('split or marks of another refund')
            if any(m.refund(a,i).state!=w.refund(a,i).state for i in range(p.F) if i!=k): d.add('another take-back judged otherwise')
            if any(m.statement(a,j).flags!=w.statement(a,j).flags for j in range(m.C)) or m.ledger(a).past_due!=w.ledger(a).past_due: d.add('past-due marks'); 
            nofee=(m.ledger(a).posted_balance-fee(m))-(w.ledger(a).posted_balance-fee(w))
            c['balance at the end equal' if m.ledger(a).posted_balance==w.ledger(a).posted_balance else 'balance at the end differs']+=1
            if m.ledger(a).posted_balance!=w.ledger(a).posted_balance:
                c['   differs by late fees alone' if nofee==0 else '   differs by approvals, payouts or another take-back']+=1
                if nofee and not d&{'a purchase was approved or declined otherwise','payouts','another take-back judged otherwise'}: c['   UNEXPLAINED']+=1; ex.setdefault('unexplained',(seed,a,k))
            if not d: c['nothing at all differs on the account']+=1
            for x in d: c['differs: '+x]+=1; ex.setdefault(x,(seed,a,k))
            if d=={'late fees','past-due marks'} : ex.setdefault('only fee',(seed,a,k))
    return c,ex
if __name__=='__main__':
    n,s=int(sys.argv[1]),int(sys.argv[2]); T=collections.Counter(); E={}
    with Pool(2) as pool:
        for c,e in pool.imap_unordered(one,range(s,s+n),4): T+=c; [E.setdefault(k,v) for k,v in e.items()]
    for k,v in sorted(T.items()): print(f'{k:62}{v}')
    print(E)
