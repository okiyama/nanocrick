"""Step 18: the examples OA1 to OA6 of versions-together-examples.md, values taken from both joined models.  usage: together.py CLONE [-v]"""
import re,sys
W=sys.argv[1]+'/'; T='gym/card-year/third-model/joined/'; V='docs/intent/gym/card-year/rules/versions-together-examples.md'
def ed(f,*p):
    t=open(W+f,encoding='utf-8').read()
    for a,b in p:
        if b in t and a not in t: continue
        assert t.count(a)==1,(f,t.count(a),a[:100]); t=t.replace(a,b)
    open(W+f,'w',encoding='utf-8').write(t)
ed(T+'joined_rows.py',("posted on (1|2|5) January","posted on (1|2|5|10) January"),("(CD|PB|RO)\\d+","(CD|PB|RO|OA)\\d+"),("assert len(out) == 73","assert len(out) == 79"))
op=lambda when,limit,day,rate='': (when,'`ACCOUNT_OPEN` account 0, limit %s, cycle day %d%s'%(limit,day,rate and ', rate %s'%rate))
buy=lambda when,n,x: [(when+':10','request: account 0, request %d, %s'%(n,x)),(when+':20','`CLEARING` account 0, request %d, %s, part 0, `more` 0'%(n,x))]
S=lambda when,**f: (when,f)
EX={
'OA1': ("The days before the opening bear no interest","`R = 18`. No TICK after 2 Jan 00:00 and before 6 Jan 00:00",
"A purchase of 10,000 that was never requested is cleared on 1 January, and the account opens on the 5th. The step of 6 January closes the 2nd to the 5th. The opening message states the 5th, so that day alone is added to the daily sum: `10,000 × 1`, and not `10,000 × 4` as up to version 17 (`OPEN-033`, `INTEREST-030`). The sum goes unused when the first statement is paid in full.",
[('1 Jan 10:10','`CLEARING` account 0, request 0, 10,000, part 0, `more` 0'),op('5 Jan 14:00','50,000',15,'2,500'),S('6 Jan 00:00',LEDGER='opening_day posted_balance interest_sum',AUTH='stated_day open_to_buy'),S('7 Jan 00:00',LEDGER='interest_sum')]),
'OA2': ("An estimate on an account that opens in a gap","`R = 18`, `ESTIMATE_DAYS = 3`. No TICK after 10 Jan 10:00 and before 12 Jan 00:00",
"The account opens on 10 January, its cycle day, and an estimate of 20,000 is approved at once. The step that finds the account is that of 12 January. It confirms the request as well, and the term of three days counts from there and not from the opening day, which is the 10th (`OPEN-005`, `LIFE-117`). The hold stands until the 15th. The 10th closes no cycle.",
[op('10 Jan 10:10','50,000',10),('10 Jan 10:20','request: account 0, request 0, 20,000, estimate'),S('12 Jan 00:00',LEDGER='opening_day cycles_closed confirmed_holds',APPROVAL0='state hold'),S('14 Jan 23:00',APPROVAL0='state hold'),S('15 Jan 00:00',APPROVAL0='state hold',AUTH='open_to_buy')]),
'OA3': ("A payment comes back before the first statement","`R = 18`. No TICK after 2 Jan 00:00 and before 6 Jan 00:00",
"The records of OA1 with a payment of 10,000 on 7 January that comes back on the 9th. The running cycle is the account's first, and its sum is formed again from the days that HISTORY keeps. The 2nd to the 4th stand there as days on which the account was not open (`PAY-050`, `OPEN-033`). The sum is that of the 5th to the 8th, `10,000 × 4`, as without the payment; a program that forgets the opening day there has `10,000 × 7`. No statement is cut, so no fee and no minimum are judged again.",
[('1 Jan 10:10','`CLEARING` account 0, request 0, 10,000, part 0, `more` 0'),op('5 Jan 14:00','50,000',15,'2,500'),('7 Jan 10:10','`PAYMENT` account 0, payment 0, 10,000'),S('9 Jan 00:00',LEDGER='posted_balance interest_sum'),('9 Jan 10:10','`PAYMENT_RETURN` account 0, payment 0, 10,000 of 7 Jan 10:10'),S('9 Jan 11:00',PAYMENT0='state',LEDGER='posted_balance interest_sum cycle_late_fee cycles_closed')]),
'OA4': ("A payout before the first statement","`R = 18`, `DAYS = 60`",
"The account opens on 10 January with cycle day 5. 20,000 too many are paid on the 11th, and the customer asks for them. No statement has been cut, and none is needed: the request ends on the 16th and pays the whole credit (`PAYOUT-049`). The first statement, of 5 February, has the payment and a balance of 0.",
[op('10 Jan 10:10','50,000',5),('11 Jan 10:10','`PAYMENT` account 0, payment 0, 20,000'),('11 Jan 10:20','`PAYOUT_REQUEST` account 0'),S('17 Jan 00:00',PAYOUT3='state amount day cycle',LEDGER='posted_balance cycles_closed'),S('6 Feb 00:00',STATEMENT0='payments new_balance',LEDGER='cycles_closed')]),
'OA5': ("An offer on an account that opens on its own cycle day","`R = 18`, `OFFERS = 1`, `DAYS = 60`",
"The account opens on 10 January with cycle day 10, and an offer for one cycle comes with it. `OFFER-037` counts from the first day with the cycle day from the last day of the step on. That is the 10th, although no cycle closes on it. The offer runs from 11 January to 10 February: for the account's first cycle, all but the day of its opening. Counted from the first close it would run from 11 February to 10 March.",
[op('10 Jan 10:10','100,000',10,'2,500'),('10 Jan 10:20','`RATE_OFFER` account 0, promotional at 500, least 1, window 1, further 6'),*buy('12 Jan 10',0,'30,000'),S('12 Jan 11:00',OFFER0='state first_day last_day offer_purchases',LEDGER='opening_day cycles_closed'),S('11 Feb 00:00',LEDGER='cycles_closed',STATEMENT0='new_balance')]),
'OA6': ("A claim on the day of the opening","`R = 18`, `D = 1`, `DAYS = 120`",
"The account opens on 10 January with cycle day 10, buys for 10,000 and disputes the purchase on the same day. `DISP-055` counts the 10th as a cycle day, so the issuer has until 10 March, day 21,253. By the account's closes, which begin on 10 February, it would have until 9 April, the 90th day. Nobody decides, and the claim lapses in the cardholder's favour on 10 March.",
[op('10 Jan 10:10','50,000',10),*buy('10 Jan 11',0,'10,000'),('10 Jan 12:10','`DISPUTE_CLAIM` account 0, dispute 0 about request 0, 10,000, posted on 10 January, statement 0'),S('10 Jan 13:00',DISPUTE0='state opened_on resolve_on',LEDGER='posted_balance'),S('10 Mar 00:00',DISPUTE0='state'),S('11 Mar 00:00',DISPUTE0='state credited')]),
}
sys.dont_write_bytecode=True; sys.path.insert(0,W+T)
import joined_cases as c, joined_rows as r, joined_a, joined_b
num=lambda v: ('−' if v<0 else '')+f'{abs(v):,}'
def body(name):
    title,run,prose,rows=EX[name]; par={k:r.num(v) for k,v in re.findall(r'`(\w+) = ([\d,]+)`',run)}
    gap=re.search(r'No TICK after (.*?\d\d:\d\d) and before (.*?\d\d:\d\d)$',run); g=c.Geometry(**{**c.RUN,**par})
    base=dict(STATEMENT=g.S0,REFUND=g.Q0,DISPUTE=g.D0,PAYOUT=g.Y0,PAYMENT=g.M0,LEDGER=g.L0,AUTH=1,APPROVAL=g.P0,OFFER=g.O0); case=[]; spots=[]
    for when,what in rows:
        if isinstance(what,dict):
            want={}
            for k,f in what.items():
                kind=k.rstrip('0123456789'); n=int(k[len(kind):] or 0)
                for x in f.split(): want[kind,0,x,n]=0
            case.append((when,want))
        else:
            out='**emitted**' if what.startswith('request') else 'dropped'
            case.append((when,r.reader(what),r.OUTCOMES[out],*[r.DROPPED]*what.startswith('request')))
    got=[c.play(lambda p,M=M: M.Model(**p),(par,gap and gap.groups(),case))[1] for M in (joined_a,joined_b)]
    assert got[0]==got[1],(name,[x for x in got[0] if x not in got[1]][:3],[x for x in got[1] if x not in got[0]][:3])
    for e in got[0]: assert len(e[0])==6,(name,e)
    have={e[0]:e[2] for e in got[0]}
    if '-v' in sys.argv: print(name,got[0])
    return title,run,prose,rows,have,base
if '-raw' in sys.argv:
    for n in EX: print(n,body(n)[4])
    sys.exit()
out=[]
for name in EX:
    title,run,prose,rows,have,base=body(name)
    L=['### %s. %s'%(name,title),'','Run: %s.'%run,'',prose,'','| When | Record | Outcome |','|---|---|---|']
    for i,(when,what) in enumerate(rows):
        if isinstance(what,dict):
            cells=[]
            for key,f in what.items():
                kind=key.rstrip('0123456789'); n=int(key[len(kind):] or 0)
                cells.append('%s %d: '%(kind,base[kind]+n)+', '.join('`%s` %s'%(x,num(have.get((i,when,kind,0,x,n),0))) for x in f.split()))
            L.append('| **%s** | **state** | %s |'%(when,'; '.join(cells)))
        else: L.append('| %s | %s | %s |'%(when,what,'**emitted**' if what.startswith('request') else 'dropped'))
    out.append('\n'.join(L)+'\n')
page=open(W+V,encoding='utf-8').read(); head='## Accounts that open during the year\n\n'
if head in page: page=page[:page.index(head)].rstrip('\n')+'\n'
page=page.rstrip('\n')+'\n\n'+head+'An opening day is the number of a day, 1 for 31 December and 2 for 1 January (`account-openings-design.md` §3).\n\n'+'\n'.join(out)
open(W+V,'w',encoding='utf-8').write(page)
ed(V,('| RO1 to RO8 | an offer beside refunds, take-backs, estimates and a silent issuer | 16 and 17 |\n','| RO1 to RO8 | an offer beside refunds, take-backs, estimates and a silent issuer | 16 and 17 |\n| OA1 to OA6 | an account that opens during the year beside interest, an estimate, a return, a payout, an offer and a dispute | 18 |\n'),
 ('`OFFERS` is 0 but in RO1 to RO8.','`OFFERS` is 0 but in RO1 to RO8 and OA5.'),('PB1 to PB13 and RO1 to RO8 have `N = 4`','PB1 to PB13, RO1 to RO8 and OA1 to OA6 have `N = 4`'))
print('examples',len(EX))
