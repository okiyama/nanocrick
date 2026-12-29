"""Reads worked-example requirement lines, builds the stream from their words, compares every stated value with the model."""
import re,sys
from model import *
SPEC=sys.argv[1]; pat=sys.argv[2] if len(sys.argv)>2 else None
num=lambda s:int(s.replace(',','').replace('−','-'))
T=r'(\d{4}-\d\d-\d\d(?:T\d\d:\d\d(?::\d\d)?Z)?)'
tot=bad=nl=0
for ln in open(SPEC,encoding='utf8'):
    m=re.match(r'- \[.\] \*\*NC-GYM-CARD-RULES-(\S+?)\*\* — (.*)',ln)
    if not m or 'the stream consists of' not in m[2] or '`R = 3`' not in m[2]: continue
    lid,txt=m.groups()
    if pat and not re.search(pat,lid): continue
    g=lambda k:num(re.search(r'`%s = ([\d,]+)`'%k,txt)[1])
    start,days,first,repeat=g('START_DAY'),g('DAYS'),g('LATE_FEE_FIRST'),g('LATE_FEE_REPEAT')
    # split stream / response
    cut=re.search(r', (the card year shall|a program of the card year that)',txt); st,resp=txt[:cut.start()],txt[cut.start():]
    ev=[]; C=Model(start,days).C
    o=re.search(r'credit limit ([\d,]+), cycle day (\d+), stamped (\S+?Z)\)',st); ev.append((ns(o[3]),'open',0,num(o[1]),int(o[2])))
    if '`ACCOUNT_OPEN` for slot 2' in st: ev.append((ns(o[3]),'open',1,num(o[1]),int(o[2])))
    d0=str(date(start))
    for q in re.finditer(r'(?:on the first day of the range|on (\d{4}-\d\d-\d\d)) at (\d\d:\d\d) an `AUTH_DECIDE` and an `AUTH_RECORD` for approval slot (\d+) \(([\d,]+) cents, issuer \d\) and at (\d\d:\d\d) a `CLEARING` for approval slot \3',st):
        a=(int(q[3])-(1+4+2*C))//4; d=q[1] or d0; amt=num(q[4])
        ev+= [(ns(f'{d}T{q[2]}Z'),'auth',a,amt),(ns(f'{d}T{q[5]}Z'),'clear',a,amt)]
    pays=[]
    for q in re.finditer(r'`PAYMENT` (?:to slot (\d) )?of ([\d,]+) cents \(`payment_number` ([\d,]+)\) (directly after the TICK (?:and the CHECKPOINT )?(?:at|of) |at )'+T,st):
        mid=['mid'] if q[4].startswith('directly after the TICK') and 'CHECKPOINT' not in q[4] else []
        pays.append((ns(q[5]),'pay',int(q[1] or 3)-3,num(q[3]),num(q[2]),*mid))
    if '`PAYMENT` records to slot 3 of' in st:
        for i,q in enumerate(re.finditer(r'([\d,]+) cents at '+T,st[st.index('`PAYMENT` records'):])): pays.append((ns(q[2]),'pay',0,i,num(q[1])))
    assert pays or 'no `PAYMENT`' in st,lid
    ev+=pays
    gaps=[(ns(a),ns(b)) for a,b in re.findall(r'after '+T+r' and before '+T,st)]+[(ns(a),ns(b)) for a,b in re.findall(r'up to '+T+r', and again one at '+T,st)]
    # response: checkpoints in time
    checks=[]
    if 'as text' in resp: 
        slots=[int(x) for x in re.findall(r'\d+',re.search(r'statements? in slots? ((?:\d+|, | and )+)',resp)[1])]
    else:
        for seg in re.split(r'(?=(?:, |; |and )(?:after|before) (?:the TICK|that TICK|the `PAYMENT`|a restart))',resp):
            w=re.search(r'(after|before) the (TICK|`PAYMENT` with number ([\d,]+)(?: of [\d,]+ cents)?) at (`END_NS`|'+T+')',seg)
            if not w: continue
            t=(start+days)*DAY if 'END_NS' in w[4] else ns(w[4])
            vals=[]
            for sl in re.finditer(r'in slot (\d+) ((?:(?!in slot).)*)',seg):
                for f in re.finditer(r'`(\w+)` (−?[\d,]*\d)',sl[2]): vals.append((int(sl[1]),f[1],num(f[2])))
            checks.append((t,w[2][:4],w[1],num(w[3]) if w[3] else None,vals))
    done=set()
    def cmp(m,vals):
        global tot,bad
        for slot,f,v in vals:
            if slot in(1,2): got=m.ledger(slot-1)[f]
            elif slot in(3,4): got=m.ledger(slot-3)[f]
            else: got=m.acc[(slot-5)//C].stm[(slot-5)%C][f]
            tot+=1
            if got!=v: bad+=1; print('DIFF',lid,slot,f,'stated',v,'model',got)
    def watch(m,t,what,info):
        for i,(ct,kind,ab,n,vals) in enumerate(checks):
            if i in done: continue
            if kind=='TICK' and what=='tick' and t==ct or kind.startswith('`PAY') and what=='pay' and t==ct and info[0]==n:
                done.add(i); cmp(m,vals)
    m=run(start,days,ev,first,repeat,3,lambda t:any(a<t<b for a,b in gaps),watch,cd=int(o[2]))
    nl+=1
    if 'as text' in resp:
        tail=resp.split('shall')[1]
        if '`statement account' in tail:
            for s in re.findall(r'`(statement account[^`]*)`',tail):
                c=int(re.search(r'cycle (\d+)',s)[1]); tot+=1
                if m.text(0,c)!=s: bad+=1; print('DIFF text',lid,'\n ',s,'\n ',m.text(0,c))
        else:
            want=[num(x) for x in re.findall(r'\d[\d,]*\d|\d',re.search(r'to date ([\d, and]+) cents',tail)[1].replace(', ',' ').replace('and',' '))]
            got=[m.ytd(0,s-5) for s in slots]; tot+=len(got)
            if got!=want: bad+=1; print('DIFF ytd',lid,want,got)
    elif len(done)!=len(checks) or not checks: bad+=1; print('NOT ALL CHECKS PLACED',lid,len(done),len(checks))
print(nl,'lines',tot,'values',bad,'faults')
