"""Hostile random streams: invariants after every record at R=4 (V8, V10, V11, V17, VS1, VS2 by examples.inv; VS3 after each midnight step), and STANDIN-011 (R=3 against R=4)."""
import random,sys
from model import *; from examples import inv
def run(seed):
    g=random.Random(seed); quiet=seed%3==0; N=g.choice([4,24,40]); p=dict(N=N,DAYS=g.choice([3,31]),STANDIN_TIMER_MS=g.choice([0,2000]),STANDIN_DAY_COUNT=g.choice([1,5,255]))
    m=Model(**p); o=Model(**{**p,'R':3}) if quiet else None; t=m.OPEN; k=0
    for _ in range(400):
        t=min(t+g.randrange(0,4*3600)*SEC,m.END); a=g.randrange(2); n=min(N-1,g.randrange(0,3)+(m.g(m.au(a),'window_next') if g.random()<.7 else g.randrange(N)))
        s=m.ap(a,n); amt=g.choice([1,100,10000,20000,20001,30000]); ans=0 if quiet else g.choice([0,1999,2000,2001,2**32-1]); c=g.choice([0,0,1,2,2,2,2,3,3,4,5]+([] if quiet else [6,6]))
        iss=1+a if g.random()<.95 else 3; pl=struct.pack('<IIIHH',1+a,s,1,1,iss); u=min(t,m.END-1)
        if c==0: k+=1; b=rec(0,0,0,g.choice([t,t,t//DAY*DAY]),k,status=0xFC)
        elif c==1: b=rec(1,1+a,g.choice([5000,100000]),u,0,bytes([g.randrange(1,29)]))
        elif c in(2,3): b=rec(c,1+a if c==2 else s,amt,u,0,pl+struct.pack('<I',ans))
        elif c==5: b=rec(5,m.le(a),amt,u,0,struct.pack('<IH',1+a,g.randrange(5)))
        else: b=rec(c,s,amt,u,0,pl)
        r=m.push(b); inv(m); L=m.g(0,'last_settle_ns')
        if r==('effective',) and L%DAY==0 and L>m.START: assert not any(m.g(m.au(x),f) for x in(0,1) for f in('standin_sum','standin_count'))
        if o:
            assert o.push(b)==r; x=bytearray(m.t)
            for z in(1,2): x[64*z+36:64*z+38]=b'\0\0'
            assert x==o.t and m.egress==o.egress and m.dlq==o.dlq
    return len(m.egress)
print('streams',int(sys.argv[1]),'egress records',sum(run(s) for s in range(int(sys.argv[1]))),'no violation')
