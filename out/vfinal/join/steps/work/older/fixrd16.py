def ed(f,*prs):
    s=open(f).read()
    for a,b in zip(prs[::2],prs[1::2]):
        if s.count(a)!=1: print('ERR',f,s.count(a),a[:90]); continue
        s=s.replace(a,b)
    open(f,'w').write(s)
D='gym/card-year/third-model/disputes/'
ed(D+'disputes_a.py',"            e.disputed for e in others if e.state == OPENED and e.approval_slot == d.approval_slot)","            e.disputed - self.returned_of(e) for e in others if e.state == OPENED and e.approval_slot == d.approval_slot)",
"    def open(self, a, d):\n","    def returned_of(self, d): return 0                      # `refunded` of DISP-052; without refunds there is none\n\n    def open(self, a, d):\n")
ed(D+'disputes_refunds.py',"    def left(self, a, h):\n","    def returned_of(self, d): return 0 if 'T9' in WRONG else d.refunded\n\n    def left(self, a, h):\n",
"15: dict(new_part=30_000, day_sum=20_000)}),\n","15: dict(new_part=30_000, day_sum=20_000)}),\n    ('RD16', [(1, 'buy', 0, 60_000, 1), (5, 'claim', 0, 0, 60_000, 1, 0), (10, 'refund', 0, 0, 40_000), (15, 'part', 0, 50_000, 1), (20, 'claim', 1, 0, 50_000, 15, 1, 1),\n              UPHELD(25, 60_000), (25, 'found', 1, 1, 50_000)], {}, {20: dict(open_second=50_000), 25: dict(credited=20_000, second=50_000, posted_balance=0)}),\n",
"second=m.dispute(0, 1).credited)","second=m.dispute(0, 1).credited,\n                    open_second=m.dispute(0, 1).disputed)",
"'T6', 'T7', 'T8'):\n        WRONG.clear()","'T6', 'T7', 'T8', 'T9'):\n        WRONG.clear()")
P='docs/intent/gym/card-year/'
ed(P+'rules/disputes-refunds-examples.md',"**The eight rules**","**The nine rules**",
"and the older before the newer in each | `DISP-165` |\n","and the older before the newer in each | `DISP-165` |\n| T9, a claim after the refund | what an open dispute of the purchase has lost to a refund does not stand in the way of a new claim | `DISP-052`, `DISP-053` |\n")
s=open(P+'rules/disputes-refunds-examples.md').read().rstrip('\n')
s+="""

## RD16: a claim about a part that is posted after the refund

60,000 are posted on 1 January and claimed on the 5th, and on the 10th the merchant returns 40,000 of them, so the dispute has 40,000 `refunded` and can still credit 20,000. On 15 January a second part of 50,000 is posted, and on the 20th it is claimed. `110,000 − 40,000 = 70,000` are left, and the open dispute claims `60,000 − 40,000 = 20,000` of them, so the new one is opened for the whole 50,000 (T9). Both are upheld on 25 January and credit 20,000 and 50,000: the balance is 0. *The first at its full amount* leaves `70,000 − 60,000 = 10,000` for the second, and the cardholder owes 40,000 after two disputes that were both found right.
"""
open(P+'rules/disputes-refunds-examples.md','w').write(s)
ed(P+'proof/proof-design.md',"**24 streams of a refund beside a dispute**","**25 streams of a refund beside a dispute**","RD10, RD11 and RD14 as they stand","RD10, RD11, RD14 and RD16 as they stand",
"| A refund is asked whether it covers all disputes of its purchase together | RD15 |\n","| A refund is asked whether it covers all disputes of its purchase together | RD15 |\n| A new claim finds an older one in its way for what a refund has returned of it | RD16 |\n")
