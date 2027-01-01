F='docs/intent/gym/card-year/rules/versions-together-examples.md'; s=open(F).read()
def r(a,b):
    global s
    assert s.count(a)==1,(s.count(a),a); s=s.replace(a,b)
r("| CD1 to CD8 | payouts and take-backs beside interest, disputes and estimates | 14 |\n","| CD1 to CD8 | payouts and take-backs beside interest, disputes and estimates | 14 |\n| PB1 to PB7 | payments that come back beside payouts, refunds and disputes | 15 |\n")
r("M1 to M8, X1 to X5 and CD1 to CD8 have `N = 4`","M1 to M8, X1 to X5, CD1 to CD8 and PB1 to PB7 have `N = 4`")
O="| 31 Dec 23:00 | `ACCOUNT_OPEN` account 0, limit %s, cycle day %d%s | dropped |\n"
def buy(d,n,x): return f"| {d} 10:10 | request: account 0, request {n}, {x} | **emitted** |\n| {d} 10:20 | `CLEARING` account 0, request {n}, {x}, part 0, `more` 0 | dropped |\n"
H="| When | Record | Outcome |\n|---|---|---|\n"
pay=lambda d,n,x: f"| {d} | `PAYMENT` account 0, payment {n}, {x} | dropped |\n"
back=lambda d,n,x,t: f"| {d} | `PAYMENT_RETURN` account 0, payment {n}, {x} of {t} | dropped |\n"
st=lambda d,x: f"| **{d}** | **state** | {x} |\n"
t="""
## Payments that come back beside payouts, refunds and disputes

`PAYMENT_RETURN` names the payment by its number, its amount and its time. The place of payment `m` of account 0 is the PAYMENT slot that each example names. `PLACES` is the least that is allowed.

### PB1. A payment is paid out and comes back

Run: `R = 15`.

99,999,999 are paid to an account that owes nothing and has a limit of 50,000. All of it is held (`PAY-075`), so the room on the pay day is `50,000 + 99,999,999 − 99,999,999 = 50,000` (`PAY-192`), and 50,000 go out with the mark `HELD_BACK`. The payment comes back two days later. The payout stands, and 50,000 are owed. A program that pays out the whole credit has lost 99,999,999.

"""+H+O%('50,000',15,'')+pay('3 Jan 10:10',0,'99,999,999')+"| 3 Jan 11:10 | `PAYOUT_REQUEST` account 0 | dropped |\n"+st('9 Jan 00:00','@1')+back('10 Jan 10:10',0,'99,999,999','3 Jan 10:10')+st('10 Jan 11:00','@2')+"""
### PB2. Held money leaves no room for a take-back

Run: `R = 15`, `F = 1`.

A purchase of 50,000 is refunded, and 30,000 are paid that nobody owes. With a hold of 10,000 the take-back of the refund needs `−30,000 + 10,000 + 50,000 = 30,000` of the limit of 50,000. But the 30,000 can still come back, and then 60,000 would be owed: the take-back is refused (`PAY-192`, `PAYOUT-038`). A program that leaves held money out of the room accepts it.

"""+H+O%('50,000',15,'')+buy('1 Jan',0,'50,000')+"| 2 Jan 10:10 | `REFUND` account 0, refund 0 of request 0, 50,000 | dropped |\n"+pay('2 Jan 12:10',0,'30,000')+"| 3 Jan 08:10 | request: account 0, request 1, 10,000 | **emitted** |\n"+"| 3 Jan 10:10 | `REFUND_TAKE_BACK` account 0, refund 0, 50,000, reason 1 | dropped |\n"+st('3 Jan 11:00','@3')+"""
### PB3. A refund and a payment settle a statement, and the payment comes back

Run: `R = 15`, `F = 1`, `DAYS = 60`, `LATE_FEE_FIRST = 3,000`.

Statement 0 closes on 1 January with 100,000, due on 24 January. 40,000 are refunded and 60,000 paid. On 28 January the 60,000 come back, and they alone are missing, since the refund has lowered what is kept as missing (`PAY-190`): `60,000 × 23 + 60,000 × 3 = 1,560,000` for the days from the cut to 24 January and the three since. The minimum of 2,500 is missed and its fee charged. A program that keeps the statement's whole balance as missing counts `100,000 × 23`.

"""+H+O%('200,000',1,', rate 3,650')+buy('1 Jan',0,'100,000')+"| 10 Jan 10:10 | `REFUND` account 0, refund 0 of request 0, 40,000 | dropped |\n"+pay('20 Jan 10:10',0,'60,000')+st('25 Jan 00:00','@4')+back('28 Jan 10:10',0,'60,000','20 Jan 10:10')+st('28 Jan 11:00','@5')+"""
### PB4. The same with a refund that was taken back

Run: `R = 15`, `F = 1`, `DAYS = 60`.

The refund of 40,000 stands on 10 January only, and the whole 100,000 are paid on the 20th. When they come back, 100,000 are missing again (`PAY-191`). The day on which the refund stood is taken off (`PAY-142`, `PAYOUT-136`): `100,000 × 23 − 40,000 × 1 + 100,000 × 3 = 2,560,000`.

"""+H+O%('200,000',1,', rate 3,650')+buy('1 Jan',0,'100,000')+"| 10 Jan 10:10 | `REFUND` account 0, refund 0 of request 0, 40,000 | dropped |\n"+"| 11 Jan 10:10 | `REFUND_TAKE_BACK` account 0, refund 0, 40,000, reason 1 | dropped |\n"+pay('20 Jan 10:10',0,'100,000')+back('28 Jan 10:10',0,'100,000','20 Jan 10:10')+st('28 Jan 11:00','@6')+"""
### PB5. The fee after a refund that left less than the minimum

Run: `R = 15`, `F = 1`, `LATE_FEE_FIRST = 3,000`.

10,000 stand on statement 0, with a minimum of 2,500. A refund of 9,000 leaves 1,000 to pay, so 1,000 is what the payment of 2,500 had to cover. When it comes back, the fee is no more than that (`PAY-063`): 1,000. A program that reads `minimum_due` charges 2,500.

"""+H+O%('100,000',1,'')+buy('1 Jan',0,'10,000')+"| 10 Jan 10:10 | `REFUND` account 0, refund 0 of request 0, 9,000 | dropped |\n"+pay('20 Jan 10:10',0,'2,500')+back('28 Jan 10:10',0,'2,500','20 Jan 10:10')+st('28 Jan 11:00','@7')+"""
### PB6. A dispute that is won after the payment came back

Run: `R = 15`, `D = 1`, `LATE_FEE_FIRST = 3,000`.

The payment of the whole statement comes back, and the minimum of 2,500 is charged as a fee. Then 28,000 of the 30,000 turn out to be wrong. The statement should have asked for 2,000, and nothing that stands was paid on it (`PAY-189`). So the fee is not undone; it may be 2,000 at most, and 500 go back (`DISP-089`). A program that counts the 30,000 that came back as paid gives the whole fee back.

"""+H+O%('100,000',1,'')+buy('1 Jan',0,'30,000')+pay('20 Jan 10:10',0,'30,000')+back('28 Jan 10:10',0,'30,000','20 Jan 10:10')+st('28 Jan 11:00','@8')+"| 29 Jan 10:10 | `DISPUTE_CLAIM` account 0, dispute 0 about request 0, 28,000, posted on 1 January, statement 0 | dropped |\n| 30 Jan 10:10 | `DISPUTE_VERDICT` account 0, dispute 0, for the cardholder, 28,000 | dropped |\n"+st('30 Jan 11:00','@9')+"""
### PB7. The same after the next statement

Run: `R = 15`, `D = 1`, `DAYS = 60`, `LATE_FEE_FIRST = 3,000`.

The payment comes back on 5 February, when statement 1 is cut with a balance of 0. The fee is charged in the cycle of statement 2, but it is the fee for missing statement 0, and the place of the payment says so (`PAY-188`). So the dispute gives 500 of it back here too. A program that takes it for the fee of statement 1, which asked for nothing, gives back nothing.

"""+H+O%('100,000',1,'')+buy('1 Jan',0,'30,000')+pay('20 Jan 10:10',0,'30,000')+back('5 Feb 10:10',0,'30,000','20 Jan 10:10')+st('5 Feb 11:00','@10')+"| 6 Feb 10:10 | `DISPUTE_CLAIM` account 0, dispute 0 about request 0, 28,000, posted on 1 January, statement 0 | dropped |\n| 7 Feb 10:10 | `DISPUTE_VERDICT` account 0, dispute 0, for the cardholder, 28,000 | dropped |\n"+st('7 Feb 11:00','@11')
import sys; sys.path.insert(0,'gym/card-year/third-model/joined')
from joined_a import Model as G
g1=G(R=15,F=0,D=0); g=lambda **k: G(**{**dict(R=15,F=0,D=0),**k})
y=g1.Y0; 
S={1:f"PAYOUT {g1.Y0+1+ (21191-21184)//6}: `state` 1, `amount` 50,000, `day` 21,191, `marks` 1; LEDGER 3: `posted_balance` −99,949,999; AUTH 1: `open_to_buy` 0; PAYMENT {g1.M0}: `state` 1, `held` 99,999,999",
2:f"PAYMENT {g1.M0}: `state` 2, `returned_day` 21,193; LEDGER 3: `posted_balance` 50,000; AUTH 1: `open_to_buy` 0"}
a=g(F=1); S[3]=f"REFUND {a.Q0}: `state` 1, `legs` 1, `marks` 8; LEDGER 3: `posted_balance` −30,000; PAYMENT {a.M0}: `held` 30,000; AUTH 1: `open_to_buy` 40,000"
b=g(F=1,DAYS=60); S[4]="LEDGER 3: `posted_balance` 0, `interest_sum` 0, `grace` 0, `past_due` 0"
S[5]=f"LEDGER 3: `posted_balance` 62,500, `interest_sum` 1,560,000, `grace` 2, `past_due` 1, `cycle_late_fee` 2,500; PAYMENT {b.M0}: `state` 2, `marks` 2, `fee_charged` 2,500"
S[6]="LEDGER 3: `posted_balance` 100,000, `interest_sum` 2,560,000, `grace` 2, `past_due` 1, `cycle_late_fee` 0"
S[7]=f"LEDGER 3: `posted_balance` 2,000, `past_due` 1, `cycle_late_fee` 1,000; PAYMENT {a.M0}: `held` 1,500, `fee_charged` 1,000"
c=g(D=1); S[8]=f"LEDGER 3: `posted_balance` 32,500, `cycle_late_fee` 2,500; PAYMENT {c.M0}: `state` 2, `fee_charged` 2,500"
S[9]=f"DISPUTE {c.D0}: `state` 2, `credited` 28,000, `fee_credited` 500; LEDGER 3: `posted_balance` 4,000"
d=g(D=1,DAYS=60); S[10]=f"STATEMENT 6: `new_balance` 0, `payments` 30,000, `late_fee` 0; LEDGER 3: `posted_balance` 32,500, `past_due` 0, `cycle_late_fee` 2,500; PAYMENT {d.M0}: `state` 2, `marks` 2, `credited_cycle` 1, `returned_cycle` 2, `fee_charged` 2,500"
S[11]=f"DISPUTE {d.D0}: `state` 2, `credited` 28,000, `fee_credited` 500; LEDGER 3: `posted_balance` 4,000"
for k in sorted(S,reverse=True): t=t.replace('@%d'%k,S[k])
assert '@' not in t.replace('`@','')
s=s.rstrip('\n')+'\n'+t
open(F,'w').write(s)
f='gym/card-year/third-model/joined/joined_cases.py'; s=open(f).read()
r("    def pay(self, a, n, x): return self.rec(5, self.g.L0 + a, x, (1 + a).to_bytes(4, 'little') + n.to_bytes(2, 'little'))\n","""    def place(self, a, n): return self.g.M0 + a * (self.g.PLACES + 1) + min(n, self.g.PLACES) if self.R >= 15 else self.g.L0 + a
    def pay(self, a, n, x): return self.rec(5, self.place(a, n), x, (1 + a).to_bytes(4, 'little') + n.to_bytes(2, 'little'))
    def bounce(self, a, n, x, paid): return self.rec(20, self.place(a, n), x, (1 + a).to_bytes(4, 'little') + n.to_bytes(4, 'little') + ns(paid).to_bytes(8, 'little'))
""")
r("'PAYOUT': g.Y0 + a * g.Y + n}[kind]","'PAYOUT': g.Y0 + a * g.Y + n,\n             'PAYMENT': g.M0 + a * (g.PLACES + 1) + n}[kind]")
open(f,'w').write(s)
f='gym/card-year/third-model/joined/joined_rows.py'; s=open(f).read()
r("    if m := re.fullmatch('`PAYOUT_REQUEST` account 0', cell):\n","    if m := re.fullmatch(f'`PAYMENT_RETURN` account 0, payment {n}, {n} of (\\\\d+ \\\\w+ \\\\d+:\\\\d+)', cell):\n        return lambda k: k.bounce(0, num(m[1]), num(m[2]), m[3])\n    if m := re.fullmatch('`PAYOUT_REQUEST` account 0', cell):\n")
r("'PAYOUT': g.Y0}.get(kind, int(h))","'PAYOUT': g.Y0, 'PAYMENT': g.M0}.get(kind, int(h))")
r("r'[MWTUX]\\d+|CD\\d'","r'[MWTUX]\\d+|(CD|PB)\\d'")
r("len(out) == 47","len(out) == 54")
open(f,'w').write(s)
