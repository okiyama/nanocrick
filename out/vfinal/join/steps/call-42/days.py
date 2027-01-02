"""Charged account (an old purchase unpaid), events 50 days in. After the last take-back and the last verdict the additions of every day, the statements'
sums and the balances have to go on as in the run without the refunds that were taken back, but for the cents of the days on which those stood.
days.py FIRST N R"""
from cure import *
import os
A=joined_a; MAKE=__import__('joined_'+os.environ.get('MODEL','a')).Model; OFF=50
def shifted(rows):
    class K:
        def __init__(s,k): s.k=k
        def __getattr__(s,n):
            f=getattr(s.k,n)
            return (lambda a,j,q,x,day,shown,*r:f(a,j,q,x,day+OFF,2,*r)) if n=='claim' else f
    out=[rows[0],(ns('1 Jan 09:10'),lambda k:k.ask(0,1,40000),None),(ns('1 Jan 09:20'),lambda k:k.clear(0,1,40000,0,0),None)]
    return out+[(t+OFF*DAY,(lambda k,f=f:f(K(k))),z) for t,f,z in rows[1:]]
def play(rows,R):
    p={**c.RUN,'R':R,'DAYS':90,'F':3,'D':3,'N':2,'LATE_FEE_FIRST':0,'LATE_FEE_REPEAT':0}; k=c.Records(p); m=MAKE(**p)
    rows=sorted(rows,key=lambda x:x[0]); ts=sorted({k.g.START_NS+i*DAY for i in range(88)}|{(t//HOUR+1)*HOUR for t,_,_ in rows}); n=0; seen={}
    def step(t):
        m.push(tick(t))
        if t%DAY==0 or True:
            l=m.ledger(0); seen[t]=(l.posted_balance,l.interest_sum,l.cycles_closed)
    for t,f,_ in rows:
        while n<len(ts) and ts[n]<=t: step(ts[n]); n+=1
        rs=f(k)
        for x in rs if isinstance(rs,list) else [rs]: m.push(seal(x[:8]+t.to_bytes(8,'little')+x[16:]))
    for t in ts[n:]: step(t)
    return m,seen,k
if __name__=='__main__':
    first,N,R=map(int,sys.argv[1:4])
    for two in (0,1):
      for multi in (0,1):
        res=collections.Counter(); ex=[]
        for seed in range(first,first+N):
            rows=shifted(draw(random.Random(seed),two,multi)); a,sa,k=play(rows,R); gone=[i for i,q in enumerate(a.refunds(0)) if q.state==2]
            if not gone: continue
            b,sb,_=play([x for x in rows if x[2] not in gone],R)
            if [(d.state,d.disputed) for d in a.disputes(0)]!=[(d.state,d.disputed) for d in b.disputes(0)] or [q.state for i,q in enumerate(a.refunds(0)) if i not in gone]!=[q.state for i,q in enumerate(b.refunds(0)) if i not in gone]:
                res['another answer']+=1; continue
            last=max(t for t,_,_ in rows)+DAY; days=[t for t in sa if t in sb and t%DAY==0 and t>last]
            inc=lambda s:[s[u][1]-s[t][1] for t,u in zip(days,days[1:]) if s[u][2]==s[t][2]]
            diff=[x-y for x,y in zip(inc(sa),inc(sb))]; bal=sa[days[0]][0]-sb[days[0]][0]; worst=max(map(abs,diff))
            sumd=sa[days[0]][1]-sb[days[0]][1]
            kind='same days' if worst==0 else 'days differ with the cents of interest' if worst<=2000 and len(set(diff[:5]))==1 and abs(bal)==worst else 'WRONG'
            stay='stays ' if any(q.stays for q in a.refunds(0)) else ''
            res[stay+kind]+=1
            if kind=='WRONG': ex.append((seed,bal,diff[0],max(diff,key=abs)))
            elif bal: res['cents']+=1
        print(R,'disputes',two+1,'several' if multi else 'one',dict(res),ex[:8],flush=True)
