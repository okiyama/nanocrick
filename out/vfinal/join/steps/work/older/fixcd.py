def ed(f,*prs):
    s=open(f).read()
    for a,b in zip(prs[::2],prs[1::2]):
        if s.count(a)!=1: print('ERR',f,s.count(a),a[:80]); continue
        s=s.replace(a,b)
    open(f,'w').write(s)
J='gym/card-year/third-model/joined/'
ed(J+'joined_rows.py',
"limit {n}, cycle day {n}', cell):\n        return lambda k: k.open(0, num(m[1]), num(m[2]))","limit {n}, cycle day {n}(?:, rate {n})?', cell):\n        return lambda k: k.open(0, num(m[1]), num(m[2]), num(m[3] or '0'))",
"{n}, posted on 1 January, statement 0', cell):\n        return lambda k: k.claim(0, num(m[1]), num(m[2]), num(m[3]), 1, 0)","{n}, posted on (1|2) January, statement 0', cell):\n        return lambda k: k.claim(0, num(m[1]), num(m[2]), num(m[3]), num(m[4]), 0)",
"    m = re.fullmatch(f'request: account 0,","""    if m := re.fullmatch(f'`PAYMENT` account 0, payment {n}, {n}', cell):
        return lambda k: k.pay(0, num(m[1]), num(m[2]))
    if m := re.fullmatch('`PAYOUT_REQUEST` account 0', cell):
        return lambda k: k.ask_payout(0)
    if m := re.fullmatch(f'`REFUND_TAKE_BACK` account 0, refund {n}, {n}, reason ([123])', cell):
        return lambda k: k.take_back(0, num(m[1]), num(m[2]), num(m[3]))
    m = re.fullmatch(f'request: account 0,""",
"{'APPROVAL': g.P0, 'REFUND': g.Q0, 'DISPUTE': g.D0}","{'STATEMENT': g.S0, 'APPROVAL': g.P0, 'REFUND': g.Q0, 'DISPUTE': g.D0, 'PAYOUT': g.Y0}",
"r'[MWTUX]\\d+'","r'[MWTUX]\\d+|CD\\d'","r'`(\\w) = (\\d+)`'","r'`(\\w+) = ([\\d,]+)`'")
ed(J+'joined_cases.py',"             'DISPUTE': g.D0 + a * g.D + n}[kind]","             'DISPUTE': g.D0 + a * g.D + n, 'PAYOUT': g.Y0 + a * g.Y + n}[kind]",
"    def buy(self, a, n, x):","""    def pay(self, a, n, x): return self.rec(5, self.g.L0 + a, x, (1 + a).to_bytes(4, 'little') + n.to_bytes(2, 'little'))
    def ask_payout(self, a): return self.rec(14, self.g.Y0 + a * self.g.Y, 1, (1 + a).to_bytes(4, 'little'))
    def take_back(self, a, k, x, why): return self.rec(15, self.g.Q0 + a * self.g.F + k, x, (1 + a).to_bytes(4, 'little') + bytes((why,)))
    def buy(self, a, n, x):""")
# credit_payouts uses the same builders
P='docs/intent/gym/card-year/rules/versions-together-examples.md'
s=open(P).read()
s=s.replace("a refund and a dispute | 13, 14, 17 and 20 |\n","a refund and a dispute | 13, 17 and 20 |\n| CD1 to CD8 | payouts and take-backs beside interest, disputes and estimates | 14 |\n")
s=s.replace("M1 to M8 and X1 to X5 have","M1 to M8, X1 to X5 and CD1 to CD8 have")
s=s.replace("In `legs`, 1 is the record leg, 4 the report and 32 a reversal;","In `legs` of an approval, 1 is the record leg, 4 the report and 32 a reversal;")
OPEN="| 31 Dec 23:00 | `ACCOUNT_OPEN` account 0, limit 100,000, cycle day %s | dropped |\n"
H="| When | Record | Outcome |\n|---|---|---|\n"
buy=lambda when,n,x,more=', estimate': f"| {when} | request: account 0, request {n}, {x} | **emitted** |\n"
def ex(title,run,text,cd,rows):
    out=f"### {title}\n\nRun: {run}.\n\n{text}\n\n"+H+OPEN%cd
    for w,r,o in rows: out+=f"| {w} | {r} | {o} |\n"
    return out+'\n'
B=lambda day,n,x:[(f'{day} 10:10',f'request: account 0, request {n}, {x}','**emitted**'),(f'{day} 10:20',f'`CLEARING` account 0, request {n}, {x}, part 0, `more` 0','dropped')]
D='dropped'; st=lambda w,f:(f'**{w}**','**state**',f)
RD='`R = 14`, `F = 1`, `D = 1`'
t="""
## Payouts and take-backs beside interest, disputes and estimates

The slots of account 0 behind its approvals follow from `DAYS`, `F` and `D`; each example names those that it reads.

"""
t+=ex("CD1. A request ends on the day on which a dispute lapses",RD+", `DAYS = 80`","TEXT1",15,[*B('1 Jan',0,'30,000'),('1 Jan 13:10','`DISPUTE_CLAIM` account 0, dispute 0 about request 0, 30,000, posted on 1 January, statement 0',D),('2 Jan 10:10','`PAYMENT` account 0, payment 0, 30,000',D),('10 Mar 12:10','`PAYOUT_REQUEST` account 0',D),
 st('15 Mar 23:00','LEDGER 3: `posted_balance` 0; DISPUTE 21: `state` 1; PAYOUT 23: `state` 1, `received_day` 21,253'),
 st('16 Mar 00:00','DISPUTE 21: `state` 5, `credited` 30,000; PAYOUT 23: `state` 0, `ended` 1; PAYOUT 36: `state` 1, `amount` 30,000, `day` 21,258, `cycle` 2, `marks` 0; LEDGER 3: `posted_balance` 0; STATEMENT 7: `new_balance` 0')])
t+=ex("CD2. A dispute is credited and paid out, and then the merchant returns the money",RD,"TEXT2",15,[*B('1 Jan',0,'30,000'),('1 Jan 13:10','`DISPUTE_CLAIM` account 0, dispute 0 about request 0, 30,000, posted on 1 January, statement 0',D),('2 Jan 10:10','`PAYMENT` account 0, payment 0, 30,000',D),('2 Jan 11:10','`DISPUTE_VERDICT` account 0, dispute 0, for the cardholder, 30,000',D),('2 Jan 12:10','`PAYOUT_REQUEST` account 0',D),
 st('8 Jan 00:00','LEDGER 3: `posted_balance` 0; PAYOUT 21: `amount` 30,000, `day` 21,190'),
 ('9 Jan 10:10','`REFUND` account 0, refund 0 of request 0, 30,000',D),st('9 Jan 11:00','REFUND 15: `state` 1, `debit` 30,000, `marks` 0; LEDGER 3: `posted_balance` 0'),
 ('9 Jan 12:10','`REFUND_TAKE_BACK` account 0, refund 0, 30,000, reason 2',D),st('9 Jan 13:00','REFUND 15: `state` 2; LEDGER 3: `posted_balance` 0; AUTH 1: `open_to_buy` 100,000')])
def cd3(title,ref,back,text,sts):
    return ex(title,'`R = 14`, `F = 1`, `DAYS = 91`',text,'1, rate 2,400',[*B('10 Feb',0,'100,000'),(f'{ref} 10:10','`REFUND` account 0, refund 0 of request 0, 100,000',D),(f'{back} 10:10','`REFUND_TAKE_BACK` account 0, refund 0, 100,000, reason 1',D),*sts])
t+=cd3("CD3. Taken back before the due day, and nothing paid",'5 Mar','6 Mar',"TEXT3",[st('25 Mar 00:00','STATEMENT 6: `new_balance` 100,000, `cut_day` 21,245, `due_day` 21,267; LEDGER 3: `past_due` 0, `cycle_late_fee` 0, `grace` 2, `interest_sum` 2,200,000, `posted_balance` 100,000')])
t+=cd3("CD4. Taken back after the due day",'24 Mar','25 Mar',"TEXT4",[st('26 Mar 00:00','REFUND 19: `state` 2, `old` 0; LEDGER 3: `past_due` 0, `grace` 0, `interest_sum` 0, `posted_balance` 100,000')])
t+=ex("CD5. An estimate keeps its money back for thirty days",'`R = 14`',"TEXT5",15,[('3 Jan 10:10','`PAYMENT` account 0, payment 0, 50,000',D),('3 Jan 11:10','request: account 0, request 0, 140,000, estimate','**emitted**'),('18 Jan 10:10','`PAYOUT_REQUEST` account 0',D),
 st('24 Jan 00:00','APPROVAL 7: `state` 1, `hold` 140,000; PAYOUT 19: `amount` 10,000, `marks` 1; LEDGER 3: `posted_balance` −40,000; AUTH 1: `open_to_buy` 0'),
 ('25 Jan 10:10','`CLEARING` account 0, request 0, 140,000, part 0, `more` 0',D),st('25 Jan 11:00','LEDGER 3: `posted_balance` 100,000, `confirmed_holds` 0')])
t+=ex("CD6. The refund of a disputed purchase is taken back while the claim is open",RD,"TEXT6",15,[*B('1 Jan',0,'60,000'),('1 Jan 13:10','`DISPUTE_CLAIM` account 0, dispute 0 about request 0, 60,000, posted on 1 January, statement 0',D),('10 Jan 10:10','`REFUND` account 0, refund 0 of request 0, 60,000',D),
 st('10 Jan 11:00','DISPUTE 17: `state` 1, `refunded` 60,000; LEDGER 3: `posted_balance` 0'),('11 Jan 10:10','`REFUND_TAKE_BACK` account 0, refund 0, 60,000, reason 2',D),st('11 Jan 11:00','DISPUTE 17: `state` 1, `refunded` 0; LEDGER 3: `posted_balance` 60,000'),
 ('12 Jan 10:10','`DISPUTE_VERDICT` account 0, dispute 0, for the cardholder, 60,000',D),st('12 Jan 11:00','DISPUTE 17: `state` 2, `credited` 60,000; LEDGER 3: `posted_balance` 0')])
t+=ex("CD7. The dispute is decided before the refund is taken back",RD,"TEXT7",15,[*B('1 Jan',0,'60,000'),('5 Jan 13:10','`DISPUTE_CLAIM` account 0, dispute 0 about request 0, 60,000, posted on 1 January, statement 0',D),('10 Jan 10:10','`REFUND` account 0, refund 0 of request 0, 60,000',D),
 ('11 Jan 10:10','`DISPUTE_VERDICT` account 0, dispute 0, for the cardholder, 60,000',D),('11 Jan 11:10','`REFUND_TAKE_BACK` account 0, refund 0, 60,000, reason 2',D),st('11 Jan 12:00','DISPUTE 17: `state` 2, `credited` 0, `refunded` 60,000; REFUND 15: `state` 2; LEDGER 3: `posted_balance` 60,000')])
t+=ex("CD8. The interest of the cycle comes before the payout of an old credit",'`R = 14`, `PAYOUT_CYCLES = 2`, `DAYS = 91`',"TEXT8",'1, rate 2,400',[*B('10 Jan',0,'50,000'),('1 Mar 10:10','`PAYMENT` account 0, payment 0, 60,000',D),*B('5 Mar',1,'90,000'),('15 Mar 10:10','`PAYMENT` account 0, payment 1, 90,000',D),
 st('2 Mar 00:00','STATEMENT 6: `new_balance` 0'),st('31 Mar 23:00','LEDGER 3: `posted_balance` 0, `grace` 1, `interest_sum` 0')])
open('../cd.txt','w').write(t)
s=s.rstrip('\n')+'\n'+t.rstrip('\n')+'\n'
open(P,'w').write(s)
