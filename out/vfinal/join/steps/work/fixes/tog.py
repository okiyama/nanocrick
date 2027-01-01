from ed import *
import sys
V=D+'rules/versions-together-examples.md'
ed(T+'joined/joined_cases.py',("    def claim(self, a, k, n, x, day, shown, part=0):        # of reason 3; day 1 is the first day of the run\n","    def claim(self, a, k, n, x, day, shown, part=0, reason=3):                               # day 1 is the first day of the run\n"),("bytes((3, part, shown, 0))","bytes((reason, part, shown, 0))"))
ed(T+'joined/joined_rows.py',
("posted on (1|2|5) January, statement ([01])', cell):","posted on (1|2|5) January, statement ([01])(?:, reason ([1-4]))?', cell):"),
("num(m[3]), num(m[4]), num(m[5]))","num(m[3]), num(m[4]), num(m[5]), reason=num(m[6] or '3'))"),
("dispute {n}, for the cardholder, {n}', cell):","dispute {n}, (for|against) the cardholder, {n}', cell):"),
("k.verdict(0, num(m[1]), num(m[2]))","k.verdict(0, num(m[1]), num(m[3]), 1 + (m[2] == 'against'))"),
("(CD|PB|RO)\\d'","(CD|PB|RO)\\d+'"),("assert len(out) == 64","assert len(out) == 73"))
OPEN=lambda limit,day,rate='': ('31 Dec 23:00','`ACCOUNT_OPEN` account 0, limit %s, cycle day %d%s'%(limit,day,rate and ', rate %s'%rate))
def buy(n,x,day='1 Jan',h=10): return [('%s %d:10'%(day,h),'request: account 0, request %d, %s'%(n,x)),('%s %d:20'%(day,h),'`CLEARING` account 0, request %d, %s, part 0, `more` 0'%(n,x))]
S=lambda when,**f: (when,f)
claim=lambda when,k,x,more='',on='1 January',g=0: (when,'`DISPUTE_CLAIM` account 0, dispute %d about request 0, %s, posted on %s, statement %d%s'%(k,x,on,g,more))
won=lambda when,k,x,how='for': (when,'`DISPUTE_VERDICT` account 0, dispute %d, %s the cardholder, %s'%(k,how,x))
R3=', rate 3,650'
EX={
'CD7': ("The dispute is decided before the refund is taken back","`R = 14`, `F = 1`, `D = 2`, `DAYS = 60`, `LATE_FEE_FIRST = 3,000`",
"The same records with the verdict before the take-back. The dispute credits nothing, since the refund has returned the money. The take-back would leave the cardholder owing 60,000 for a claim that was won. So what was found wrong stays of the refund, here all of it (`PAYOUT-143`, `PAYOUT-144`), and nothing is owed: the next statement asks for nothing, no late fee follows, and that the same claim cannot be made again costs nobody anything.",
[OPEN('100,000',15),*buy(0,'60,000'),('5 Jan 13:10',claim('',0,'60,000')[1]),('10 Jan 10:10','`REFUND` account 0, refund 0 of request 0, 60,000'),won('11 Jan 10:10',0,'60,000'),('11 Jan 11:10','`REFUND_TAKE_BACK` account 0, refund 0, 60,000, reason 2'),
 S('11 Jan 12:00',DISPUTE0='state credited refunded',REFUND0='state raised stays',LEDGER='posted_balance'),claim('12 Jan 10:10',1,'60,000'),S('12 Jan 12:00',DISPUTE1='state'),S('11 Feb 00:00',STATEMENT0='new_balance minimum_due',LEDGER='posted_balance past_due cycle_late_fee')]),
'CD10': ("A refund of a part, taken back after the verdict","`R = 14`, `F = 1`, `D = 1`",
"30,000 of the 60,000 in dispute come back before the verdict, so the dispute credits the other 30,000. All 60,000 were found wrong. The take-back puts nothing on again: `min(60,000, 60,000 − 0) − 30,000 = 30,000` stay of the refund. A program that judges nothing again leaves 30,000 owed.",
[OPEN('100,000',15),*buy(0,'60,000'),claim('5 Jan 13:10',0,'60,000'),('10 Jan 10:10','`REFUND` account 0, refund 0 of request 0, 30,000'),won('11 Jan 10:10',0,'60,000'),S('11 Jan 11:00',DISPUTE0='state credited refunded',LEDGER='posted_balance'),('11 Jan 11:10','`REFUND_TAKE_BACK` account 0, refund 0, 30,000, reason 2'),
 S('11 Jan 12:00',REFUND0='state raised stays',DISPUTE0='credited refunded',LEDGER='posted_balance')]),
'CD11': ("A refund that goes before the due day leaves the dispute as it was","`R = 14`, `F = 1`, `D = 1`, `DAYS = 60`",
"60,000 are in dispute, so the statement asks for nothing. The refund of the 10th is gone on the 11th. For the statement it never came (`PAYOUT-137`), and neither does it count in the most that the dispute can leave out of it (`PAYOUT-138`). Counted there, the 60,000 would be asked for, and the day after the due day would show `60,000 × 22 = 1,320,000` cent-days: the 23 days up to the due day, without the one on which the refund stood.",
[OPEN('100,000',1,'3,650'),*buy(0,'60,000'),claim('3 Jan 13:10',0,'60,000'),('10 Jan 10:10','`REFUND` account 0, refund 0 of request 0, 60,000'),('11 Jan 10:10','`REFUND_TAKE_BACK` account 0, refund 0, 60,000, reason 2'),S('11 Jan 11:00',DISPUTE0='state refunded',LEDGER='posted_balance'),S('25 Jan 00:00',LEDGER='posted_balance interest_sum past_due')]),
'CD12': ("The second refund goes, and what the first has returned stays returned","`R = 14`, `F = 2`, `D = 1`",
"100,000 are in dispute, and the first refund returns 60,000 of them. Then a part of 200,000 is posted that nobody disputes, so the second refund, of 100,000, returns nothing of the dispute, and its `raised` is 0 (`PAYOUT-142`). When it is taken back, `refunded` stays 60,000, and the dispute credits `100,000 − 60,000 = 40,000`. `300,000 − 60,000 − 40,000 = 200,000` are owed. A program that lowers `refunded` by all that the second refund takes off credits 100,000.",
[OPEN('400,000',15),('1 Jan 10:10','request: account 0, request 0, 300,000'),('1 Jan 10:20','`CLEARING` account 0, request 0, 100,000, part 0, `more` 1'),claim('3 Jan 13:10',0,'100,000'),('5 Jan 10:10','`REFUND` account 0, refund 0 of request 0, 60,000'),('5 Jan 11:10','`CLEARING` account 0, request 0, 200,000, part 1, `more` 0'),('5 Jan 12:10','`REFUND` account 0, refund 1 of request 0, 100,000'),
 S('5 Jan 13:00',REFUND0='raised',REFUND1='raised',DISPUTE0='refunded'),('6 Jan 10:10','`REFUND_TAKE_BACK` account 0, refund 1, 100,000, reason 2'),S('6 Jan 11:00',DISPUTE0='refunded',LEDGER='posted_balance'),won('7 Jan 10:10',0,'100,000'),S('7 Jan 11:00',DISPUTE0='state credited',LEDGER='posted_balance')]),
'CD13': ("What the network has approved and nobody has reported stays in the account","`R = 17`, `F = 1`, `PAYOUT_DAYS = 2`",
"A refund that names no purchase leaves a credit of 30,000 on an account with a limit of 10,000. While the issuer is silent the network approves 20,000. No hold shows them before the report or the charge comes, but `AUTH.standin_sum` does. The payout of 5 January leaves room for them: `10,000 + 30,000 − 20,000 = 20,000` go out with the mark `HELD_BACK` (`PAYOUT-145`), and after the charge 10,000 are owed, the limit. A program that looks at the holds alone pays 30,000 and leaves 20,000 owed.",
[OPEN('10,000',15),('3 Jan 10:10','`REFUND` account 0, refund 0 of no request, 30,000'),('3 Jan 11:10','`PAYOUT_REQUEST` account 0'),('5 Jan 10:10','request: account 0, request 0, 20,000, `answer_ms` never'),S('5 Jan 11:00',AUTH='standin_sum',LEDGER='posted_balance confirmed_holds'),S('6 Jan 00:00',PAYOUT2='state amount day marks',LEDGER='posted_balance'),('6 Jan 10:10','`CLEARING` account 0, request 0, 20,000, part 0, `more` 0'),S('6 Jan 11:00',LEDGER='posted_balance')]),
'PB9': ("The interest of a disputed account","`R = 15`, `D = 1`",
"28,000 of 30,000 are in dispute, and the 2,000 that are left are paid and come back. The account is then that of the same records without the payment: the statement stands unpaid with 2,000, `2,000 × 23 = 46,000` cent-days up to its due day, and `2,000 × 3 = 6,000` since (`PAY-205`). A program that keeps what was missing when the statement was cut charges the 28,000 too: `30,000 × 23 + 2,000 × 3 = 696,000`. When the cardholder wins, nothing of the sum goes back, for the 28,000 were never in it.",
[OPEN('100,000',1,'3,650'),*buy(0,'30,000'),claim('3 Jan 10:10',0,'28,000'),('20 Jan 10:10','`PAYMENT` account 0, payment 0, 2,000'),S('28 Jan 00:00',LEDGER='posted_balance interest_sum grace'),('28 Jan 10:10','`PAYMENT_RETURN` account 0, payment 0, 2,000 of 20 Jan 10:10'),S('28 Jan 11:00',LEDGER='posted_balance interest_sum grace',PAYMENT='state interest_added'),won('29 Jan 10:10',0,'28,000'),S('29 Jan 11:00',DISPUTE0='state credited interest_credited',LEDGER='posted_balance interest_sum')]),
'PB10': ("A late fee that a dispute gave back is charged again, and given back once","`R = 15`, `D = 2`, `LATE_FEE_FIRST = 3,000`",
"The minimum of 2,500 is missed, and the fee is 2,500. Then 28,000 of the 30,000 are found wrong. The statement should have asked for the 2,000 that were paid a day late, so the fee goes back whole. When the 2,000 come back, nothing was paid on it, and the fee is `min(2,500, 2,000) = 2,000`, as on the same account without the payment (`PAY-209`), although the cycle has had its fee. The 2,000 stand on the payment with the mark `FEE_AGAIN` (4). A second claim is won for the other 2,000: the statement should have asked for nothing, and the 2,000 go back. 2,500 and 2,000 were charged, and the same was given back. A program that lets the second dispute give back a part of the fee without charging it again has given back 4,500 of 2,500.",
[OPEN('100,000',1),*buy(0,'30,000'),('25 Jan 10:10','`PAYMENT` account 0, payment 0, 2,000'),S('25 Jan 11:00',LEDGER='posted_balance cycle_late_fee'),claim('26 Jan 10:10',0,'28,000'),won('27 Jan 10:10',0,'28,000'),S('27 Jan 11:00',DISPUTE0='credited fee_credited',LEDGER='posted_balance'),('28 Jan 10:10','`PAYMENT_RETURN` account 0, payment 0, 2,000 of 25 Jan 10:10'),
 S('28 Jan 11:00',DISPUTE0='fee_credited',LEDGER='posted_balance cycle_late_fee',PAYMENT='marks fee_charged interest_added'),claim('29 Jan 10:10',1,'2,000',', reason 1'),won('30 Jan 10:10',1,'2,000'),S('30 Jan 11:00',DISPUTE0='fee_credited',DISPUTE1='state credited fee_credited',LEDGER='posted_balance')]),
'PB11': ("A claim that was denied long ago","`R = 15`, `D = 1`, `DAYS = 60`",
"1,000 of 30,000 were in dispute for three days in January, and the claim was denied. The payment of the whole statement comes back on 10 February. The account is then that of the same records without the payment. The 1,000 bear no interest up to 24 February, the due day of the statement after the denial (`DISP-140`), so S1 should have charged 29,000 on each of the 31 days from 2 January to 1 February: 899,000 cent-days or 899 cents. The running cycle has `(30,899 − 1,000) × 8 = 239,192`.",
[OPEN('100,000',1,'3,650'),*buy(0,'30,000'),claim('5 Jan 10:10',0,'1,000'),won('8 Jan 10:10',0,'1,000','against'),('20 Jan 10:10','`PAYMENT` account 0, payment 0, 30,000'),S('10 Feb 00:00',LEDGER='posted_balance interest_sum grace',DISPUTE0='state'),('10 Feb 10:10','`PAYMENT_RETURN` account 0, payment 0, 30,000 of 20 Jan 10:10'),S('10 Feb 11:00',LEDGER='posted_balance interest_sum grace',PAYMENT='interest_added sum0')]),
'PB12': ("The payment comes back first, and then a claim is won","`R = 15`, `D = 1`, `DAYS = 60`",
"The same account without a claim in January. After the return 1,000 of the purchase are claimed and found wrong. They come back with their interest in S1 as it stands without the payment, `1,000 × 31` cent-days or 31 cents, although the printed statement shows no interest at all (`PAY-195`, `PAY-210`). `30,930 − 1,000 − 31 = 29,899` are owed, and `29,899 × 23 = 687,677` cent-days stand in the sum after the due day of S1.",
[OPEN('100,000',1,'3,650'),*buy(0,'30,000'),('20 Jan 10:10','`PAYMENT` account 0, payment 0, 30,000'),('10 Feb 10:10','`PAYMENT_RETURN` account 0, payment 0, 30,000 of 20 Jan 10:10'),claim('11 Feb 10:10',0,'1,000'),won('12 Feb 10:10',0,'1,000'),S('12 Feb 11:00',STATEMENT1='interest_sum',DISPUTE0='state credited interest_credited',LEDGER='posted_balance interest_sum'),S('25 Feb 00:00',LEDGER='posted_balance interest_sum past_due grace')]),
 'PB13': ("Money that can still come back is not paid out after its statements","`R = 15`, `DAYS = 80`, `PAYOUT_CYCLES = 2`",
"200,000 are paid to an account that owes nothing and has a limit of 50,000. After the second statement in a row that ends in credit an aged payout is due. But the whole 200,000 can come back until the 60th day after the payment (`PAY-043`), and that is more than the limit: nothing goes out at the close of 15 February, and VC6 does not ask for it (`PAYOUT-086`). At the close of 15 March the money is free, and all of it goes out. A program that leaves held money out of the room pays 200,000 in February, far above the limit, and has lost them if the payment comes back.",
[OPEN('50,000',15),('3 Jan 10:10','`PAYMENT` account 0, payment 0, 200,000'),S('16 Feb 00:00',STATEMENT0='new_balance',STATEMENT1='new_balance',PAYMENT0='held',LEDGER='posted_balance'),S('16 Mar 00:00',STATEMENT2='new_balance',PAYMENT0='held',LEDGER='posted_balance')]),
}
sys.path.insert(0,W+T+'joined')
if __name__=='__main__':
    import joined_cases as c, joined_rows as r, joined_a, joined_b
    num=lambda v: ('−' if v<0 else '')+f'{abs(v):,}'
    def body(name):
        title,run,prose,rows=EX[name]
        par={**{k:r.num(v) for k,v in re.findall(r'`(\w+) = ([\d,]+)`',run)}}
        g=c.Geometry(**{**c.RUN,**par}); base=dict(STATEMENT=g.S0,REFUND=g.Q0,DISPUTE=g.D0,PAYOUT=g.Y0,PAYMENT=g.M0,LEDGER=g.L0,AUTH=1)
        case=[]; spots=[]
        for when,what in rows:
            if isinstance(what,dict):
                want={}
                for k,f in what.items():
                    kind=k.rstrip('0123456789'); n=int(k[len(kind):] or 0)
                    for x in f.split(): want[(kind,0,x,n)]=None
                case.append((when,want)); spots.append(want)
            else:
                out='**emitted**' if what.startswith('request') else 'dropped'
                case.append((when,r.reader(what),r.OUTCOMES[out],*[r.DROPPED]*what.startswith('request')))
        got=[]
        for M in (joined_a,joined_b):
            vals=[{k:0 for k in w} for w in spots]; cs=[]; i=0
            for row in case:
                if isinstance(row[1],dict): cs.append((row[0],vals[i])); i+=1
                else: cs.append(row)
            n,err=c.play(lambda p,M=M: M.Model(**p),(par,None,cs)); got.append((n,err))
        return title,run,prose,rows,spots,got,base
    page=head(V); show='-v' in sys.argv
    sections={}
    for name in EX:
        title,run,prose,rows,spots,got,base=body(name)
        assert got[0][1]==got[1][1],(name,[x for x in got[0][1] if x not in got[1][1]][:3],[x for x in got[1][1] if x not in got[0][1]][:3])
        have={}
        for (i,when,kind,_,f,n),_,v,*_ in got[0][1]: have[i,kind,f,n]=v
        if show: print(name,{k:v for k,v in have.items()})
        out=['### %s. %s'%(name,title),'','Run: %s.'%run,'',prose,'','| When | Record | Outcome |','|---|---|---|']
        k=-1
        for i,(when,what) in enumerate(rows):
            if isinstance(what,dict):
                cells=[]; 
                for key,f in what.items():
                    kind=key.rstrip('0123456789'); n=int(key[len(kind):] or 0)
                    cells.append('%s %d: '%(kind,base[kind]+n)+', '.join('`%s` %s'%(x,num(have.get((i,kind,x,n),0))) for x in f.split()))
                out.append('| **%s** | **state** | %s |'%(when,'; '.join(cells)))
            else: out.append('| %s | %s | %s |'%(when,what,'**emitted**' if what.startswith('request') else 'dropped'))
        sections[name]='\n'.join(out)+'\n'
    def after(page,mark,new):
        i=page.index('\n### %s. '%mark)+1; j=min(x for x in (page.find('\n### ',i),page.find('\n## ',i),len(page)) if x>0)
        return page[:j+1]+new+'\n'+page[j+1:] if j<len(page) else page.rstrip('\n')+'\n\n'+new
    i=page.index('### CD7. '); j=page.index('### CD8. '); page=page[:i]+sections['CD7']+'\n'+page[j:]
    for m,n in ('CD9','CD10'),('CD10','CD11'),('CD11','CD12'),('CD12','CD13'),('PB8','PB9'),('PB9','PB10'),('PB10','PB11'),('PB11','PB12'),('PB12','PB13'): page=after(page,m,sections[n])
    for a,b in (('| CD1 to CD9 | payouts and take-backs beside interest, disputes and estimates | 14 |','| CD1 to CD13 | payouts and take-backs beside interest, disputes, estimates and the network\'s approvals | 14 and 17 |'),('| PB1 to PB8 |','| PB1 to PB13 |'),('CD1 to CD9, PB1 to PB8 and RO1','CD1 to CD13, PB1 to PB13 and RO1')):
        assert page.count(a)==1,a; page=page.replace(a,b)
    assert '\n\n\n' not in page
    open(W+V,'w',encoding='utf-8').write(page); print('together ok')
