"""The model under $JOINED against itself without the refunds that were taken back: one purchase, one to three disputes.
trial.py FIRST N [show]   the balance, credits+stays-debits, refunded of open disputes, and the day's additions after the last take-back"""
from cure import draw, run as _run
from h import *
import random, collections, os
A=joined_a
MAKE=__import__('joined_'+os.environ.get('MODEL','a')).Model
GRACE=os.environ.get('GRACE')
class Seen(MAKE):
    def push(s,rec):
        x=super().push(rec)
        return x
def key(m):
    return m.ledger(0).posted_balance
def run(rows): return _run(Seen,rows)
if __name__=='__main__':
    first,N=int(sys.argv[1]),int(sys.argv[2]); bad=0
    for two in (0,1):
      for multi in (0,1):
        res=collections.Counter(); ex=[]
        for seed in range(first,first+N):
            rows=draw(random.Random(seed),two,multi); a=run(rows); gone=[i for i,q in enumerate(a.refunds(0)) if q.state==2]
            if not gone: res['nothing was taken back']+=1; continue
            b=run([x for x in rows if x[2] not in gone])
            sb=[(d.state,d.disputed) for d in b.disputes(0)]
            if [(d.state,d.disputed) for d in a.disputes(0)]!=sb: res['another answer to a claim']+=1; continue
            if [q.state for i,q in enumerate(a.refunds(0)) if i not in gone]!=[q.state for i,q in enumerate(b.refunds(0)) if i not in gone]:
                res['another answer to a take-back']+=1; continue
            x=key(a)-key(b); deb='debit: ' if any(q.debit for g_ in (a,b) for q in g_.refunds(0)) else ''
            res[deb+('same' if not x else 'wrong')]+=1
            if x: ex.append((seed,x))
        print('disputes',1+two,'several parts' if multi else 'one part',dict(res),ex[:12],flush=True)
