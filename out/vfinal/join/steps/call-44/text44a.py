"""Call 44, the edits to the documents for the wider reading of PAY-201.  python3 text44a.py TREE   (applies once; stops when a text is not there exactly once)"""
import sys
T = sys.argv[1] + '/docs/intent/gym/card-year/'
def sub(path, *pairs):
    s = open(T + path).read()
    for o, n in pairs:
        assert s.count(o) == 1, (path, s.count(o), o[:80])
        s = s.replace(o, n)
    open(T + path, 'w').write(s)

sub('rules/payments-specs.md',
    ("and is not before the least `PAYMENT.credited_day` of the group, to 0 when",
     "and is not before the least `PAYMENT.credited_day` (`u16` at byte 52) of the payments of the account whose `PAYMENT.state` (`u8` at byte 48) is 2, those of the group and those that an earlier step took back, to 0 when"),
    ("shall equal those of the account without the returned payments, a late fee",
     "shall equal those of the account without the returned payments, whether one step took them back or several, a late fee"),
    ("because one step took the claim and closed the `due_day` before its `opened_on`, or because",
     "because one step took the claim and closed the `due_day` before its `opened_on`, also where no payment that has come back was credited and not yet returned on the day of the claim, or because"))

sub('rules/payments-design.md',
    ("So does a claim of a day before the first payment of this step was credited: none of them can have changed what it found, though a credit that the dispute itself got since then can have made the cycle look free (PB21). A payment that an earlier step took back is not looked at (§19, item 7).",
     "So does a claim of a day before the first credit of any payment of the account that has come back, in this step or in an earlier one: none of them can have changed what it found, though a credit that the dispute itself got since then can have made the cycle look free (PB21). The payments of earlier steps count with those of this step, because what an account owes must not depend on how the day is cut into steps: a payment that met the test goes first and turns nothing, since a later payment and a credit cover the statement; the later payment goes a step after it and turns the test; and the claim that had found both, or the first alone, is judged as if they had gone together (PB22, PB23)."),
    ("A claim of a day before the first payment of the step was credited is not judged again at all, since it found the same with those payments and without them (PB21). *Returns in two steps* (open, for the owner). That condition asks which payments this step takes back. 30,000 of a first statement are paid in time and claimed two days after the due day, while nothing runs. 15,000 more are paid a day later, and half of the claim is found wrong. The first payment comes back, and the test does not fail: the late 15,000 cover what the credit has left of the statement (`PAY-197`). Then the 15,000 come back. The test fails now, but the claim is older than that payment and keeps its `SET_ASIDE`, though the payment that it had found went a step before. 37,644 are owed on 2 April, where the account without the two payments owes 38,111: **467 cents for the cardholder, against the issuer**, 15 cents for each day on which the 15,000 stay out, and `PAY-213` does not hold there. With both returns in one step the claim is judged again and every figure is that of the account without the payments. The cure asks whether a payment that stood on the day of the claim has come back by now, in this step or an earlier one.",
     "A claim of a day before the first credit of every payment that has come back is not judged again at all, since it found the same with those payments and without them (PB21). *A payment that was back before the claim* (named limit, for the owner). The rule asks for the earliest credit among the payments that have come back, in this step or an earlier one, and not whether one of them stood on the day of the claim. 30,000 of a first statement are paid in time, and the payment comes back before the due day. The 30,000 are claimed a day after the due day and taken by a step that closes the due day behind the claim, so the claim finds nothing running; the account without the payment has the same. 15,000 are paid two days later, half of the claim is found wrong, and the late 15,000 cover what is left of the statement. Then the 15,000 come back, the test fails again, and the claim is judged again because a payment from before it has come back: 38,111 are owed on 2 April, where the account without the two payments owes 37,629: **482 cents against the cardholder** (PB24), 15 cents for each day on which the 15,000 would have stayed out. It is the late step of PB19 reached by another way, and it grows as that does. With a step on every day the claim finds the failed test itself and the three accounts are equal. The cure judges a claim again only where a payment that has come back was credited and not yet returned on the day of the claim; the slots have both days."))
print('ok')

sub('rules/credit-balance-design.md',
    ("13. A refund that has cost a dispute more than its own amount (for the owner). A **named limit**; no example states it. What stays",
     "13. A refund that has cost a dispute more than its own amount (for the owner). A **named limit** (CD31, which states what the rules give). What stays"))
