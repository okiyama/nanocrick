"""Numbers of rules-design.md 10.3, transcribed by hand from the tables, against model.py."""
from model import *
bad=0;ok=0
def eq(n,got,exp):
    global bad,ok
    if got!=exp: bad+=1; print('MISMATCH',n,'got',got,'text',exp)
    else: ok+=1
T=lambda s:ts(s)
def S(m,c,*ks): return tuple(m.a[0].st[c][k] for k in ks)
def L(m,*ks): d=m.ledger(0); return tuple(d[k] for k in ks)
tr=('past_due','cycle_late_fee','posted_balance')
at=lambda s,*a,**k: run(*a,upto=T(s),**k)
# F0/F1
A=(91,600000)
m=at('2028-01-02T00:00',*A); eq('F0 S0',S(m,0,'new_balance','late_fee','minimum_due','due_day','flags','payments','purchase_count'),(600000,0,6000,21207,0,0,1))
m=at('2028-01-25T00:00',*A); eq('F0 test',L(m,*tr,'cycle_purchases')+(m.a[0].otb,),(1,3000,603000,0,397000))
m=at('2028-02-02T00:00',*A); eq('F0 S1',S(m,1,'previous_balance','purchases','payments','late_fee','new_balance','minimum_due','closing_day','due_day','purchase_count','flags')+(m.ytd(0,1),),(600000,0,0,3000,603000,9030,21215,21238,0,1,3000)); eq('F0 led',L(m,'past_due','cycle_late_fee'),(0,0))
m=at('2028-02-25T00:00',*A); eq('F1',L(m,*tr),(1,4100,607100))
m=at('2028-03-02T00:00',*A); eq('F1 S2',S(m,2,'previous_balance','purchases','payments','late_fee','new_balance','minimum_due','closing_day','due_day','flags')+(m.ytd(0,2),),(603000,0,0,4100,607100,10171,21244,21267,1,7100))
m=at('2028-03-25T00:00',*A); eq('F1 end',L(m,'cycle_late_fee','posted_balance'),(4100,611200))
P5=[(T(f'2028-0{k}-20T12:00'),10000) for k in (2,3,4,5,6)]; P6=P5+[(T('2028-07-20T12:00'),10000)]
m=run(274,600000,P5); eq('C',m.C,9)
for c,row in enumerate([(0,3000,603000,9030,1),(10000,0,593000,5930,0),(10000,0,583000,5830,0),(10000,0,573000,5730,0),(10000,0,563000,5630,0),(10000,0,553000,5530,0),(0,4100,557100,9671,1),(0,4100,561200,9712,1)],1): eq(f'F2 S{c}',S(m,c,'payments','late_fee','new_balance','minimum_due','flags'),row)
eq('F2 ytd7',m.ytd(0,7),7100); eq('F2 end',L(m,*tr),(1,4100,565300))
m=run(274,600000,P6)
eq('F3 S7',S(m,7,'payments','late_fee','new_balance','minimum_due','flags'),(10000,0,543000,5430,0)); eq('F3 S8',S(m,8,'late_fee','new_balance','minimum_due','flags')+(m.ytd(0,8),),(3000,546000,8460,1,6000)); eq('F3 end',L(m,*tr),(1,4100,550100))
two={'F4':((30000,()),(30000,2500),(1,2500,32500),(0,2500,32500,2825,1),(1,2825,35325)),
'F5':((1500,()),(1500,1500),(1,1500,3000),(0,1500,3000,2500,1),(1,2500,5500)),
'F6':((30000,((T('2028-01-20T12:00'),2499),)),(30000,2500),(1,2500,30001),(2499,2500,30001,2800,1),(1,2800,32801)),
'F7':((0,((T('2028-01-01T15:15'),10000),)),(-10000,0),(0,0,-10000),(0,0,-10000,0,0),(0,0,-10000)),
'F8':((30000,((T('2028-01-24T23:59:59'),30000),)),(30000,2500),(0,0,0),(30000,0,0,0,0),(0,0,0)),
'F9':((30000,((T('2028-01-25T00:00:01'),30000),)),(30000,2500),(1,2500,32500),(30000,2500,2500,2500,1),(1,2500,5000))}
for k,((p,pay),s0,t,s1,end) in two.items():
    m=at('2028-01-25T00:00',60,p,pay); eq(k+' S0',S(m,0,'new_balance','minimum_due'),s0); eq(k+' test',L(m,*tr),t)
    m=run(60,p,pay); eq(k+' S1',S(m,1,'payments','late_fee','new_balance','minimum_due','flags'),s1); eq(k+' end',L(m,*tr),end); eq(k+' zero',L(m,'cycle_purchases','cycle_payments','payments_window'),(0,0,0))
m=run(60,0); eq('F7 no pay',[S(m,c,'new_balance','minimum_due','late_fee') for c in (0,1)],[(0,0,0)]*2)
for t in ('2028-01-25T00:00:00',):
    m=at('2028-01-25T01:00',60,30000,((T(t),30000),)); eq('F9 at 00:00:00',L(m,*tr),(1,2500,2500))
for st,days,due,chg,cl in((20850,59,20877,'2027-03-01T00:00',20882),(21215,60,21242,'2028-02-29T00:00',21248)):
    m=at(chg,days,600000,START=st,cd=5); eq('F10 chg',(S(m,0,'due_day','new_balance','minimum_due'),L(m,*tr)),((due,600000,6000),(1,3000,603000)))
    m=run(days,600000,START=st,cd=5); eq('F10 S1',S(m,1,'closing_day','late_fee','new_balance','minimum_due','flags'),(cl,3000,603000,9030,1)); eq('F10 end',L(m,*tr),(1,4100,607100))
m=run(123,600000,START=21458); eq('C',m.C,4)
for c,row in enumerate([(21458,0,600000,6000,0),(21489,3000,603000,9030,3000),(21519,4100,607100,10171,7100),(21550,4100,611200,10212,4100)]): eq(f'F11 S{c}',S(m,c,'closing_day','late_fee','new_balance','minimum_due')+(m.ytd(0,c),),row)
eq('F11 end',L(m,*tr),(1,4100,615300))
g=(T('2028-01-24T23:00'),T('2028-02-02T00:00'))
m=at('2028-02-02T00:00',60,600000,gap=g); eq('F12',L(m,*tr),(0,0,603000)); eq('F12 bytes', m.a[0].st[1], at('2028-02-02T00:00',*A).a[0].st[1]); eq('F12 end',L(run(60,600000,gap=g),*tr),(1,4100,607100))
p=((T('2028-01-26T12:00'),6000),)
m=run(60,600000,p,gap=g); eq('F13 S1',S(m,1,'payments','late_fee','new_balance','minimum_due','flags'),(6000,0,594000,5940,0)); eq('F13 end',L(m,*tr),(1,3000,597000))
print('groups ok',ok,'bad',bad)
m=at('2028-01-01T10:00',*A); print('open_to_buy after TICK 10:00 on day one:',m.a[0].otb,' 1,000,000 - posted_balance =',1000000-m.a[0].posted)
