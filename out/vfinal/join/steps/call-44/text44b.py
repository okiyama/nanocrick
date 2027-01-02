"""Call 44, second set of edits (after text44a.py and examples44.py): the two ways of the new limit of PAY-201 in payments-design.md §19,
item 7; PAY-213 without the clause that text44a.py added to it; item 13 of credit-balance-design.md §17 with what the cure would cost.
python3 text44b.py TREE"""
import sys
T = sys.argv[1] + '/docs/intent/gym/card-year/'
def sub(path, *pairs):
    s = open(T + path).read()
    for o, n in pairs:
        assert s.count(o) == 1, (path, s.count(o), o[:80])
        s = s.replace(o, n)
    open(T + path, 'w').write(s)

sub('rules/payments-specs.md',
    ("before its `opened_on`, also where no payment that has come back was credited and not yet returned on the day of the claim, or because", "before its `opened_on`, or because"))
sub('rules/payments-design.md',
    ("*A payment that was back before the claim* (named limit, for the owner). The rule asks for the earliest credit among the payments that have come back, in this step or an earlier one, and not whether one of them stood on the day of the claim. 30,000 of a first statement are paid in time, and the payment comes back before the due day.",
     "*A payment that was back before the claim* (named limit, for the owner). The rule asks for the earliest credit among the payments that have come back, in this step or an earlier one, and not whether one of them stood on the day of the claim. So a payment that came and went before a claim leaves the claim open to be judged again at every later return that turns its cycle, though the claim found the account without that payment. It goes both ways. *Against the cardholder:* 30,000 of a first statement are paid in time, and the payment comes back before the due day."),
    ("It is the late step of PB19 reached by another way, and it grows as that does. With a step on every day the claim finds the failed test itself and the three accounts are equal. The cure judges",
     "It is the late step of PB19 reached by another way, and it grows as that does. With a step on every day the claim finds the failed test itself and the three accounts are equal. *Against the issuer:* PB21, with 1,000 that are paid on 5 January and come back on the 7th. When the 100,000 of February come back, the claim of 6 February is no longer older than every payment that has come back. It is judged again, finds its cycle free at the start, and its 15,000 are set aside after all: 36,693 are owed on 2 April against 37,131, **438 cents against the issuer** (PB25), the figure that PB21 keeps away where no earlier payment has come back. It grows as PB20 does. The cure judges"))
sub('rules/credit-balance-design.md',
    ("With one step a day the take-back of that day comes first, finds the claim open and clears its `refunded`. A cure lets a take-back credit a dispute that has ended, and then a step that takes a refund back can lower what is owed.",
     "With one step a day the take-back of that day comes first, finds the claim open and clears its `refunded`. A cure lets more stay than the refund takes off, and then a step that takes a refund back can lower what is owed. Its bound has to be what the refund cost the disputes, the amount by which it raised their `refunded`: without any bound the play again of item 11 hands out what it wrongly finds missing, 50,000 against the issuer for a refund of one cent that is taken back after two verdicts and a later part."))
print('ok')
