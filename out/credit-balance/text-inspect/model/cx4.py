"""CX4: every example of version 9 that is a stream, at version 14 with PAYOUT_CYCLES 6, against the same at version 9. Also the examples of version 9 themselves."""
import sys; sys.dont_write_bytecode=True
import stated_v14
import stated_v9 as s9, re
from cardrules import *
tot=diff=0; text=open(s9.FILE).read()
for name,title,body in s9.examples(text):
    if name in('RX4','RX6'): continue
    run=re.search(r'^Run: (.*)$',body,re.M)[1]; R,p=s9.params(run)
    if R!=9: print(name,'is at',R); continue
    p14=Params(*[getattr(p,k) for k in ('A','START_DAY','DAYS','N','I','RUN_TAG','LATE_FEE_FIRST','LATE_FEE_REPEAT','HOLD_DAYS','F')],5,6)
    a,b=Model(9,p),Model(14,p14); ok=True
    for t,_,r,tag in s9.stream(p,run,body):
        x,y=a.apply(r),b.apply(r)
        if tag=='C': ok&=bytes(b.table)[:len(a.table)]==bytes(a.table) and not any(b.table[len(a.table):])
        if x!=y: print(name,'outcome',x,y)
    ok&=a.egress==b.egress; tot+=1
    if not ok or a.dead!=b.dead: diff+=1; print(name,'slots and egress equal' if ok else 'DIFFERENT','dead letters differ' if a.dead!=b.dead else '')
print(tot,'streams',diff,'with a difference')
