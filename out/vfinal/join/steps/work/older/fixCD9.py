import re
def e(f,*ab):
    s=open(f).read()
    for a,b in ab:
        assert s.count(a)==1,(f,s.count(a),a); s=s.replace(a,b)
    open(f,'w').write(s)
J='gym/card-year/third-model/joined/'
e(J+'joined_a.py',("        self.back_ = [r for r in m.refunds(a) if r.state == TAKEN_BACK]\n","        self.stand, self.back_ = self.rs, [r for r in m.refunds(a) if r.state == TAKEN_BACK]\n"),
 ("    def on(self, day): return self.rs + [r","    def on(self, day): return self.stand + [r"))
F='docs/intent/gym/card-year/rules/versions-together-examples.md'
def buy(d,n,x): return f"| {d} 10:10 | request: account 0, request {n}, {x} | **emitted** |\n| {d} 10:20 | `CLEARING` account 0, request {n}, {x}, part 0, `more` 0 | dropped |\n"
H="| When | Record | Outcome |\n|---|---|---|\n"
CD9="""### CD9. The day on which a refund stood is not given back a second time

Run: `R = 14`, `F = 1`, `D = 1`, `DAYS = 60`.

5,000 are bought on 5 January, refunded on the 13th and the refund is taken back on the 14th. Up to the 21st the purchase counts on sixteen days, the 13th left out: 80,000 cent-days. From the claim on it is set aside. When the cardholder wins, those sixteen days go back and nothing is left. The 13th brought nothing and gives nothing back (`PAYOUT-138`). A program that takes the refund off that day twice leaves 5,000.

"""+H+"| 31 Dec 23:00 | `ACCOUNT_OPEN` account 0, limit 100,000, cycle day 1, rate 3,650 | dropped |\n"+buy('5 Jan',0,'5,000')+"""| 13 Jan 10:10 | `REFUND` account 0, refund 0 of request 0, 5,000 | dropped |
| 14 Jan 10:10 | `REFUND_TAKE_BACK` account 0, refund 0, 5,000, reason 1 | dropped |
| 21 Jan 10:10 | `DISPUTE_CLAIM` account 0, dispute 0 about request 0, 5,000, posted on 5 January, statement 1 | dropped |
| **24 Jan 00:00** | **state** | @ |
| 24 Jan 10:10 | `DISPUTE_VERDICT` account 0, dispute 0, for the cardholder, 5,000 | dropped |
| **25 Jan 00:00** | **state** | LEDGER 3: `interest_sum` 0, `posted_balance` 0 |

"""
PB8="""
### PB8. A refund after the due day does not help the payment that came back

Run: `R = 15`, `F = 1`, `LATE_FEE_FIRST = 3,000`.

As PB5, but the refund of 9,000 comes on 26 January, two days after the due day. The test had passed with the payment alone, and it is made again as it stood on that day (`DISP-161`, `AFTER_TEST`): 2,500 were missing and 2,500 are charged. A program that counts the refund charges 1,000.

"""+H+"| 31 Dec 23:00 | `ACCOUNT_OPEN` account 0, limit 100,000, cycle day 1 | dropped |\n"+buy('1 Jan',0,'10,000')+"| 20 Jan 10:10 | `PAYMENT` account 0, payment 0, 2,500 | dropped |\n| 26 Jan 10:10 | `REFUND` account 0, refund 0 of request 0, 9,000 | dropped |\n| 28 Jan 10:10 | `PAYMENT_RETURN` account 0, payment 0, 2,500 of 20 Jan 10:10 | dropped |\n| **28 Jan 11:00** | **state** | @ |\n"
import sys; sys.path.insert(0,J); sys.dont_write_bytecode=True
from joined_a import Model as G
g=G(R=15,F=1,D=0)
s=open(F).read()
i=s.index("## Payments that come back beside"); assert s[i-2:i]=='\n\n'
CD9=CD9.replace('@',"LEDGER 3: `interest_sum` 80,000, `posted_balance` 5,000")
PB8=PB8.replace('| @ |',"| REFUND %d: `marks` 4; LEDGER 3: `posted_balance` 3,500, `past_due` 1, `cycle_late_fee` 2,500; PAYMENT %d: `held` 0, `fee_charged` 2,500 |"%(g.Q0,g.M0))
s=s[:i]+CD9+s[i:].rstrip('\n')+'\n'+PB8
for a,b in (("| CD1 to CD8 |","| CD1 to CD9 |"),("| PB1 to PB7 |","| PB1 to PB8 |"),("CD1 to CD8 and PB1 to PB7 have","CD1 to CD9 and PB1 to PB8 have")):
    assert s.count(a)==1,a; s=s.replace(a,b)
open(F,'w').write(s)
e(J+'joined_rows.py',("len(out) == 54","len(out) == 56"),("posted on (1|2) January, statement 0'","posted on (1|2|5) January, statement ([01])'"),("num(m[3]), num(m[4]), 0)","num(m[3]), num(m[4]), num(m[5]))"))
e('docs/intent/gym/card-year/proof/proof-specs.md',("CD1 to CD8 or PB1 to PB7","CD1 to CD9 or PB1 to PB8"))
e('docs/intent/gym/card-year/proof/proof-design.md',("CD1 to CD8 and PB1 to PB7","CD1 to CD9 and PB1 to PB8"))
e('docs/intent/gym/card-year/rules/payments-design.md',("PB1 to PB7 of `versions","PB1 to PB8 of `versions"),("PB3 and PB5 of `versions","PB3, PB5 and PB8 of `versions"))
