"""Parses every worked-example line (SETTLE-077..090, STMT-065..077) and runs it through model.py."""
import re,sys
from model import *
SPEC=sys.argv[1]; VAR=sys.argv[2] if len(sys.argv)>2 else None
import mutdefs; V=mutdefs.V.get(VAR)
num=lambda s:int(s.replace(',','').replace('−','-'))
bad=ok=0
for l in open(SPEC,encoding='utf8'):
    m=re.match(r'- \[.\] \*\*NC-GYM-CARD-RULES-((SETTLE|STMT)-(\d+))\*\* — (.*)',l)
    if not m: continue
    n=int(m[3])
    if not((m[2]=='SETTLE' and 77<=n<=90) or (m[2]=='STMT' and 65<=n<=77 )): continue
    t=m[4]
    g=lambda k:num(re.search(r'`%s = ([\d,]+)`'%k,t)[1])
    cd=int(re.search(r'cycle day (\d+)',t)[1]); START=g('START_DAY'); DAYS=g('DAYS')
    ou=re.search(r'cycle day \d+, stamped ([\dT:Z-]+)\)',t)[1]; assert ts(ou)==START*DAY-3600,m[1]
    first=ts(re.search(r'one TICK at ([\dT:Z-]+)',t)[1]); assert first==START*DAY,m[1]
    pm=re.search(r'approval slot (\d+) \(([\d,]+) cents',t); pur=num(pm[2]) if pm else 0
    pays=[]
    for a,b in re.findall(r'([\d,]+) cents (?:\(`payment_number` 0\) )?at (20[\dT:Z-]+)',t): pays.append((ts(b),num(a)))
    gm=re.search(r'full hour up to (20[\dT:Z-]+), and again one at (20[\dT:Z-]+)',t); gap=(ts(gm[1]),ts(gm[2])) if gm else None
    res=t.split('the card year shall, ')[-1] if 'the card year shall, ' in t else None
    if res is None: # STMT-075
        md=run(DAYS,pur,pays,START,cd,gap,variant=V); print(m[1],'late fees',[s['late_fee'] for s in md.a[0].st],'ytd',[md.ytd(0,c) for c in range(4)],'closing',[str(date(s['closing_day'])) for s in md.a[0].st]); continue
    at=ts(re.search(r'after the TICK at ([\dT:Z-]+)',res)[1])
    md=run(DAYS,pur,pays,START,cd,gap,upto=at,variant=V)
    if pm: assert int(pm[1])==1+2*2+2*md.C,(m[1],'approval slot')
    errs=[]
    for part in re.split(r'(?:hold )?in slot (?=\d)',res)[1:]:
        slot=int(re.match(r'\d+',part)[0])
        src=md.ledger(0) if slot==3 else dict(open_to_buy=md.a[0].otb) if slot==1 else (md.a[0].st[slot-5] or {})
        for k,v in re.findall(r'`(\w+)` ([−\d,]*\d)',part):
            if k in src:
                if src[k]!=num(v): errs.append((slot,k,v,src[k]))
                else: ok+=1
            else: errs.append((slot,k,'unknown'))
    if errs or not VAR: print(m[1],'OK' if not errs else errs,'purchase',pur,'pays',len(pays)); bad+=len(errs)
print('fields ok',ok,'bad',bad)
