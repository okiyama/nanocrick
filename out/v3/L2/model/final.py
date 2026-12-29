import re,sys
from gen import *
src=open('/home/julian/Projects/nanocrick-v3-text/docs/intent/gym/card-year/rules/rules-design.md',encoding='utf8').read()
s4=src[src.index('### 10.4 '):src.index('## 11. House')]; s3=src[src.index('### 10.3 '):src.index('### 10.4 ')]
num=lambda s:int(s.replace(',','').replace('−','-').replace('**',''))
def tables(s):
    out=[];cur=[]
    for l in s.split('\n')+['']:
        if l.startswith('|'): cur.append([c.strip() for c in l.strip().strip('|').split('|')])
        elif cur: out.append((cur[0],cur[2:])); cur=[]
    return out
n=bad=0
def ck(what,a,b):
    global n,bad
    n+=1
    if a!=b: bad+=1; print('DIFF',what,'text',a,'model',b)
def tm(s):
    d,m,h=s.split(); assert m=='Jan'; return ns('2028-01-%02dT%s'%(int(d),h))
(h1,t1),(h2,t2),(h3,t3)=tables(s4)
cases={};c=None
for r in t1:
    c=r[0] or c; cases.setdefault(c,[]).append((tm(r[1]),num(r[2]),num(r[3]),r[4],num(r[5]),r[6],num(r[7])))
if '--tamper' in sys.argv:
    pass
S1={r[0]:r[1:] for r in t3}; T={}
for r in t2: T.setdefault(r[0],{})[tm(r[1])]=r[2:]
assert set(cases)==set(S1)==set(T) and len(cases)==15
for c,pays in cases.items():
    amt=30000 if c=='T12' else 600000; i=[0]; seen=set()
    def w(m,t,what,info):
        l=m.ledger(0)
        if what=='pay':
            p=pays[i[0]]; i[0]+=1
            res={'taken':'taken','late':'taken out of turn','lost':'lost','repeat':'repeat, nothing'}[info[2]]
            ow=l['payments_owed']; nums=[l['payment_next']-2-k for k in range(5) if ow>>k&1]
            ck((c,i[0],'outcome'),p[3],res); ck((c,i[0],'win'),p[4],l['payments_window'])
            ck((c,i[0],'owed'),p[5],str(ow)+(' (%s)'%', '.join(f'{x:,}' for x in nums) if ow else '')); ck((c,i[0],'next'),p[6],l['payment_next'])
        elif what=='tick' and t in T[c]:
            seen.add(t); ck((c,t,'window'),0,l['payments_window'])
            for v,k in zip(T[c][t],('cycle_payments','posted_balance','payments_owed','past_due','cycle_late_fee')): ck((c,T_(t),k),num(v),l[k])
    T_=lambda t:t//10**9
    ev=[openacc(21184)]+purchase(21184,amt)+[(p[0],'pay',0,p[1],p[2])+(('mid',) if c=='T8' and j==0 else ()) for j,p in enumerate(pays)]
    m=run(21184,60,ev,3000,4100,3,watch=w); assert i[0]==len(pays) and seen==set(T[c])
    s=m.acc[0].stm[1]; l=m.ledger(0)
    for v,k in zip(S1[c][:5],('payments','late_fee','new_balance','minimum_due','flags')): ck((c,'S1',k),num(v),s[k])
    for v,k in zip(S1[c][5:],('payments_owed','payment_next','past_due','cycle_late_fee','posted_balance')): ck((c,'end',k),num(v),l[k])
    ck((c,'end window'),0,l['payments_window']); ck((c,'end cp'),0,l['cycle_payments'])
print('10.4:',n,'values',bad,'differences'); 
v=2**43+1000; ck('T8 int',8796093023208,v); ck('T8 bytes','e8 03 00 00 00 08',v.to_bytes(6,'little').hex(' ')); assert '8,796,093,023,208' in s4 and 'e8 03 00 00 00 08' in s4
for c in('T1','T12'):
    pays=cases[c]; m=run(21184,60,[openacc(21184)]+purchase(21184,30000 if c=='T12' else 600000)+[(p[0],'pay',0,p[1],p[2]) for p in pays],3000,4100,2)
    print(c,'R=2: S1 payments',m.acc[0].stm[1]['payments'],'flags',m.acc[0].stm[1]['flags'])
# F21, F22 and end-of-run rows
end={r[0]:[num(x) for x in r[1:]] for h,t in tables(s3) if h[:2]==['Case','`past_due`'] for r in t}
def E(name,m,a=0):
    l=m.ledger(a); ck((name,'end'),end[name],[l['past_due'],l['cycle_late_fee'],l['posted_balance']])
P=lambda t,k,a:(ns(t),'pay',0,k,a)
b=[openacc(21184)]+purchase(21184,600000); o=[openacc(21458)]+purchase(21458,600000)
m=run(21458,123,o+[P('2028-11-20T12:00',0,10000),P('2028-12-20T12:00',1,10000)]); E('F21',m)
f21=[t for h,t in tables(s3) if h[-1]=='Year-to-date total' and h[1]=='`payments`'][0]
for j,r in enumerate(f21,1):
    s=m.acc[0].stm[j]; ck(('F21',j),[num(x) for x in r[1:]],[s[k] for k in('payments','late_fee','new_balance','minimum_due','flags')]+[m.ytd(0,j)])
ck('F21 due',21573,m.acc[0].stm[3]['due_day'])
f22=s3[s3.index('**F22'):s3.index('**The end of each run')]
stated=re.findall(r'^statement account .*$',f22,re.M); got=[]
for nm,a,r in(('F22',4100,3000),('F22, both amounts 0',0,0)):
    m=run(21184,60,b,a,r); E(nm,m); got+=[m.text(0,0),m.text(0,1)]
ck('F22 lines',stated,got)
m=run(21184,91,b); E('F0, F1',m)
for j in(0,1):
    tail=m.text(0,j).split('minimum due ')[1].split(', ',1)[1]; ck('F0 line',True,f'`{tail}`' in f22)
J=lambda d,k,a:P('2028-'+d,k,a)
E('F2',run(21184,274,b+[J('%02d-20T12:00'%(2+i),i,10000) for i in range(5)])); E('F3',run(21184,274,b+[J('%02d-20T12:00'%(2+i),i,10000) for i in range(6)]))
p=lambda x:[openacc(21184)]+purchase(21184,x)
E('F4',run(21184,60,p(30000)));E('F5',run(21184,60,p(1500)));E('F6',run(21184,60,p(30000)+[J('01-20T12:00',0,2499)]))
E('F7',run(21184,60,[openacc(21184),J('01-01T15:15',0,10000)]));E('F8',run(21184,60,p(30000)+[J('01-24T23:59:59',0,30000)]));E('F9',run(21184,60,p(30000)+[J('01-25T00:00:01',0,30000)]))
E('F11',run(21458,123,o));E('F14',run(21184,60,b,0,4100));E('F20',run(21184,274,b,3000,0))
h=lambda x:ns(x); between=lambda a,b:(lambda t:h(a)<t<h(b))
for st,d in((20850,59),(21215,60)): E('F10, both ranges',run(st,d,[openacc(st,5)]+purchase(st,600000),cd=5))
g=between('2028-01-24T23:00','2028-02-02T00:00')
E('F12',run(21184,60,b,skip=g)); E('F13',run(21184,60,b+[J('01-26T12:00',0,6000)],skip=g))
E('F15',run(21184,60,p(30000)+purchase(21186,600000)))
two=[(e[0],e[1],1)+tuple(e[3:]) for e in b]; m=run(21184,60,b+two+[(ns('2028-01-20T12:00'),'pay',1,0,10000)]); E('F16, account 0',m); E('F16, account 1',m,1)
E('F17',run(21184,61,b,skip=between('2028-01-24T23:00','2028-03-02T00:00')))
g1=between('2028-01-01T23:00','2028-01-15T00:00'); g2=between('2028-01-31T23:00','2028-02-26T00:00'); E('F18',run(21184,60,b,skip=lambda t:g1(t) or g2(t)))
E('F19',run(21458,123,[openacc(21458,28)]+purchase(21458,600000),cd=28))
print('all:',n,'values',bad,'differences')
