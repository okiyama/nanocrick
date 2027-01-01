import sys; sys.path.insert(0,'.')
import disputes_check as C
A=C.disputes_a
# examples with a claim on a part that was posted in the same step, one TICK behind an earlier barrier
for s in C.ex.sections():
    if '| Time | Record |' not in s: continue
    d,recs,_=C.ex.records(s); m=C.new_a(d); since=set(); n=0
    for r in recs:
        m.push(r)
        if r[22]==1 and C.u(r,20,2)==4: since.add((C.u(r,16,4),r[80]))
        if r[22]==1 and C.u(r,20,2)==9 and (C.u(r,68,4),r[73]) in since and n: print(s[:40].split('\n')[0],n,(C.u(r,8,8)-m.START_NS)/A.DAY_NS)
        if r[22]==0xFC: n+=1; since=set()
