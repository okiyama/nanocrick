"""After step 18: example PB14 of versions-together-examples.md.  usage: pb14.py CLONE [-raw]"""
import sys,re
src=open(__file__.replace('pb14','together'),encoding='utf-8').read(); src=src[:src.index("out=[]\nfor name in EX:")]
src=src.replace("ed(T+'joined_rows.py'","0 and ed(T+'joined_rows.py'").replace("if '-raw' in sys.argv:","if 0:")
exec(src)
EX.clear()
ask=[('31 Dec 23:00','`ACCOUNT_OPEN` account 0, limit 200,000, cycle day 1, rate 3,650'),*buy('1 Jan 10',0,'30,000'),*buy('10 Jan 11',1,'20,000'),('25 Jan 10:10','`DISPUTE_CLAIM` account 0, dispute 0 about request 1, 20,000, posted on 10 January, statement 1'),S('26 Jan 12:00',DISPUTE0='marks',LEDGER='interest_sum grace')]
pay=[('27 Jan 10:10','`PAYMENT` account 0, payment 0, 1,000'),('29 Jan 10:10','`PAYMENT_RETURN` account 0, payment 0, 1,000 of 27 Jan 10:10')]
run="`R = 15`, `D = 1`, `DAYS = 60`. No TICK after 24 Jan 12:00 and before 26 Jan 12:00"
end=S('29 Jan 11:00',DISPUTE0='marks',LEDGER='posted_balance interest_sum grace')
EX['PB14']=("A claim keeps what it found when a payment comes back",run,"Two purchases of 30,000 and 20,000, none paid. One step takes the claim about the second and closes the 24th, the due day, behind it. So the claim came while no interest ran, and the 20,000 stay out of every day from the 25th on, though the opening day of the dispute lies after the due day. 1,000 are paid and come back. They were paid after the due day, so the return changes neither whether the cycle began charged nor how its test ended, and the claim keeps what it found (`PAY-201`): `30,000 × 23 + 20,000 × 15 + 30,000 × 4 = 1,110,000` cent-days, as without the payment. A program that judges the claim again has 1,190,000, 80 cents more.",[*ask,*pay,end])
EX['same']=("",run,"",[*ask,end])
if '-raw' in sys.argv:
    for n in EX: print(n,body(n)[4])
    sys.exit()

title,run,prose,rows,have,base=body('PB14'); twin=body('same')[4]
last=lambda h: {k[2:]:v for k,v in h.items() if k[1]=='29 Jan 11:00'}
assert last(have)==last(twin) and last(have)[('LEDGER',0,'interest_sum',0)]==1_110_000
L=['### PB14. %s'%title,'','Run: %s.'%run,'',prose,'','| When | Record | Outcome |','|---|---|---|']
for i,(when,what) in enumerate(rows):
    if isinstance(what,dict):
        cells=['%s %d: '%(k.rstrip('0123456789'),base[k.rstrip('0123456789')]+int(k[len(k.rstrip('0123456789')):] or 0))+', '.join('`%s` %s'%(x,num(have.get((i,when,k.rstrip('0123456789'),0,x,int(k[len(k.rstrip('0123456789')):] or 0)),0))) for x in f.split()) for k,f in what.items()]
        L.append('| **%s** | **state** | %s |'%(when,'; '.join(cells)))
    else: L.append('| %s | %s | %s |'%(when,what,'**emitted**' if what.startswith('request') else 'dropped'))
head='## An offer beside refunds, estimates and a silent issuer'
ed(V,(head,'\n'.join(L)+'\n\n'+head),('| PB1 to PB13 |','| PB1 to PB14 |'),('PB1 to PB13, RO1 to RO8 and OA1','PB1 to PB14, RO1 to RO8 and OA1'))
ed(T+'joined_rows.py',("assert len(out) == 79","assert len(out) == 80"))
ed(T+'joined_misread.py',("    ('a claim keeps what it found', 15,","    ('a claim is judged again at every return', 15, 'PAY-201', ('if (other or turned) and DISPUTED <= e.state', 'if DISPUTED <= e.state')),\n    ('a claim keeps what it found', 15,"))
for f in 'proof/proof-specs.md','proof/proof-design.md':
    f='docs/intent/gym/card-year/'+f; s=open(W+f,encoding='utf-8').read(); assert s.count('PB1 to PB13')==1,f; open(W+f,'w',encoding='utf-8').write(s.replace('PB1 to PB13','PB1 to PB14'))
print('PB14 done')
