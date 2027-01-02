"""Call 43, third pass: what the two-step case (twosteps.py, HAND.md) makes of two sentences of payments-design.md.
python3 text3.py <worktree>; each edit exactly once, on a tree on which text.py has run."""
import sys
p = sys.argv[1] + '/docs/intent/gym/card-year/rules/payments-design.md'
s = open(p, encoding='utf-8').read()
for old, new in (
    ("So does a claim of a day before the first of these payments was credited: no payment that came later can have changed what it found, though a credit that the dispute itself got since then can have made the cycle look free (PB21).",
     "So does a claim of a day before the first payment of this step was credited: none of them can have changed what it found, though a credit that the dispute itself got since then can have made the cycle look free (PB21). A payment that an earlier step took back is not looked at (§19, item 7)."),
    ("A claim of a day before the first of the returned payments was credited is not judged again at all, since it found the same with them and without them (PB21).",
     "A claim of a day before the first payment of the step was credited is not judged again at all, since it found the same with those payments and without them (PB21). *Returns in two steps* (open, for the owner). That condition asks which payments this step takes back. "
     "30,000 of a first statement are paid in time and claimed two days after the due day, while nothing runs. 15,000 more are paid a day later, and half of the claim is found wrong. The first payment comes back, and the test does not fail: "
     "the late 15,000 cover what the credit has left of the statement (`PAY-197`). Then the 15,000 come back. The test fails now, but the claim is older than that payment and keeps its `SET_ASIDE`, "
     "though the payment that it had found went a step before. 37,644 are owed on 2 April, where the account without the two payments owes 38,111: **467 cents for the cardholder, against the issuer**, 15 cents for each day on which the 15,000 stay out, "
     "and `PAY-213` does not hold there. With both returns in one step the claim is judged again and every figure is that of the account without the payments. "
     "The cure asks whether a payment that stood on the day of the claim has come back by now, in this step or an earlier one."),
):
    assert s.count(old) == 1, old
    s = s.replace(old, new)
open(p, 'w', encoding='utf-8').write(s)
print('1 file')
