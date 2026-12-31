"""The two rare misreadings of the author: on how many of my streams, and which examples show them."""
import os, sys, time
sys.path[:0]=[os.environ['REF'], os.environ['MY']]
import refunds_check as rc, refunds_judge as j, refunds_examples as ex, refunds_streams as st
from random_v9 import make
RARE=[w for w in j.W if 'last window before the due day' in w[0] or 'bounded by the printed minimum' in w[0]]
assert len(RARE)==2
mods=[(w[0], j.plant(w[1:])) for w in RARE]
for what,mod in mods:
    mk=lambda d,mod=mod: rc.new_b(d,mod)
    print(what,'| examples', *[s.split(':')[0] for s in ex.sections() if ex.example(s,mk)[1]], flush=True)
    s=524 if 'window' in what else 124; c=st.make(s); print('  author seed',s,'shows', rc.life.differ(rc.new_a(c[0]),mk(c[0]),c[1]) is not None, flush=True)
t=time.time(); n=0; hits={w:[] for w,_ in mods}
while time.time()-t<float(sys.argv[1]):
    p,recs,_=make(30000+n)
    d=dict(R=9,F=p.F,A=p.A,START_DAY=p.START_DAY,DAYS=p.DAYS,N=p.N,I=p.I,RUN_TAG=p.RUN_TAG,LATE_FEE_FIRST=p.LATE_FEE_FIRST,LATE_FEE_REPEAT=p.LATE_FEE_REPEAT,HOLD_DAYS=p.HOLD_DAYS)
    for w,mod in mods:
        if rc.life.differ(rc.new_a(d), rc.new_b(d,mod), recs) is not None: hits[w].append(n)
    n+=1
    if n%25==0: print(n,{k[:40]:len(v) for k,v in hits.items()},flush=True)
