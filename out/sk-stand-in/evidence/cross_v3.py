"""model.py at R = 2 and 3 against the earlier session's independent Python oracle (run-notes/pyoracle-a), on hostile streams."""
import sys,random; sys.path.append('/home/claude/nc/out/run-notes/pyoracle-a')
import oracle; from model import *
def run(seed):
    g=random.Random(seed); N=g.choice([4,24]); D=g.choice([31,120]); R=g.choice([2,3])
    m=Model(N=N,DAYS=D,R=R); p=oracle.Params(2,21184,D,N,4,R,1,3000,4100); o=oracle.Model(p); tab=bytearray(64*m.slots); t=m.OPEN; k=0
    for _ in range(300):
        t=min(t+g.randrange(0,(4 if D==31 else 20)*3600)*SEC,m.END); a=g.randrange(2); n=min(N-1,g.randrange(3)+(m.g(m.au(a),'window_next') if g.random()<.7 else g.randrange(N))); s=m.ap(a,n)
        amt=g.choice([1,100,20000,90000]); c=g.choice([0,0,0,1,2,2,3,3,4,5,6]); u=min(t,m.END-1); pl=struct.pack('<IIIHH',1+a,s,1,1,1+a if g.random()<.9 else 3)
        if c==0: k+=1; b=rec(0,0,0,g.choice([t,t//DAY*DAY]),k,status=0xFC)
        elif c==1: b=rec(1,1+a,100000,u,0,bytes([g.randrange(1,29)]))
        elif c==5: b=rec(5,m.le(a),amt,u,0,struct.pack('<IH',1+a,g.randrange(9)))
        else: b=rec(c,1+a if c==2 else s,amt,u,0,pl)
        ne,nd=len(m.egress),len(m.dlq); m.push(b); e,d,_=o.push(b); o.write_changes(tab)
        assert [e] if e else []==m.egress[ne:]; assert (m.egress[ne:]==([e] if e else [])) and m.dlq[nd:]==([d] if d else []); assert tab==m.t,(seed,_)
n=int(sys.argv[1]); [run(s) for s in range(n)]; print(n,'streams, every table, egress and dead-letter record equal')
