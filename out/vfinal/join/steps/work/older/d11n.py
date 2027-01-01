import re
p='gym/card-year/third-model/disputes/disputes_refunds.py'; t=open(p,encoding='utf-8').read()
def r(a,b,n=1):
    global t
    assert t.count(a)==n,(a,t.count(a)); t=t.replace(a,b)
r("def left_out(whole, credits, charged):","def left_out(whole, credits, charged, rule='T2'):")
r("or 'T2' in WRONG else","or rule in WRONG else")
r("lambda app: book.on_day(v, False, app, d, True)).values())","lambda app: book.on_day(v, False, app, d, True), 'T5').values())")
r("('T1', 'T2', 'T3', 'T4', 'T6')","('T1', 'T2', 'T3', 'T4', 'T5', 'T6')")
r("    ('RD1', [*TWO, CLAIM], {}, {5: dict(asked=50_000, need=2_500)}),\n","    ('RD1', [*TWO, CLAIM], {}, {5: dict(asked=50_000, need=2_500)}),              # `asked`: in full; `need`: the minimum\n")
open(p,'w',encoding='utf-8').write(t)
p='docs/intent/gym/card-year/rules/disputes-refunds-examples.md'; t=open(p,encoding='utf-8').read()
a=t.index('Design: `disputes-design.md` §13.'); b=t.index('## RD1:')
t=t[:a]+'''Specs: `disputes-specs.md`. Design: `disputes-design.md` §13.1. A refund is the matter of `refunds-design.md`, a dispute of `disputes-design.md`; here both concern one purchase. `gym/card-year/third-model/disputes/disputes_refunds.py` plays every example.

**The six rules**, by the names that the examples use:

| Rule | In short | Lines |
|---|---|---|
| T1, one figure | what is left of an approval is what was posted, less what its refunds take off, less what its ended disputes credited | `DISP-142` |
| T2, the refund first | beside a refund no more comes off a statement for the disputes than what it still charges for the purchase | `DISP-139`, `DISP-161`, `DISP-162` |
| T3, the credit | a dispute that ends credits at most what T1 leaves at that moment | `DISP-143` |
| T4, the charges | fees and interest come back on the whole amount that was found wrong, also where a refund has returned it | `DISP-160` |
| T5, a purchase of the running cycle | it leaves the sum of a free cycle once, for the refund first | `DISP-163`, `DISP-165` |
| T6, a refund after the credit | what refunds and credits together are above the posting, at most the credit, is taken back by the step that credits the refund, and stands in `REFUND.debit` | `DISP-156` to `DISP-159` |

**The run of every example** is that of `disputes-examples.md`, with `F = 8` places for refunds. "S`c`" is `statement(0, c)`; S0 is cut on 2 January and due on 24 January. Every record stands at 12:00 of the day named, and the late fees are 2,500 (first) and 3,500 (repeat) where an example states one. A claim is of `reason` 3 and names the day on which its purchase was posted and the first statement that shows it, where no other is named. Every refund names the disputed purchase. *Both off* is what a program finds that takes the refund and the dispute off without looking at each other.

'''+t[b:]
def d(a,b,n=1):
    global t
    assert t.count(a)==n,(a,t.count(a)); t=t.replace(a,b)
d("The cardholder claims a credit of that day that is missing: `reason` 4, 100,000, `shown_on` 1.","On 8 January the cardholder claims a credit of 5 January that is missing: `reason` 4, 100,000, `shown_on` 1.")
t=t.rstrip('\n')+'''

## RD11: the refund and the verdict in one step

As RD1, but the refund and the verdict that upholds the 100,000 both come on 20 January. One step finds both. It credits the refund first (`DISP-042`), so nothing is left for the dispute: it ends in state 2 with a `credited` of 0, the refund has a `debit` of 0, and the balance is `150,000 − 100,000 = 50,000`. In the other order `credited` and `debit` would both be 100,000, and the balance the same.
'''
open(p,'w',encoding='utf-8').write(t)
