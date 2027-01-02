"""Call 43, fifth pass: the limit that the fresh draw found (dense43.py late, seed 4331031; cap43.py), named in the list of open questions.
python3 text5.py <worktree>; once, after text4.py."""
import sys
p = sys.argv[1] + '/docs/intent/gym/card-year/rules/credit-balance-design.md'
s = open(p, encoding='utf-8').read()
old = "12. A part that is posted on the day on which a refund is taken back. The days between the cut and the due day count the refund on its day whole (`PAYOUT-136`), so that day is given back for the part too: a part of 100,000 costs 100,000 cent-days less, 200 cents at 73% a year, in the cardholder's favour.\n"
new = old + ("13. A refund that has cost a dispute more than its own amount (for the owner). A **named limit**; no example states it. What stays of a refund is at most what the refund takes off (`PAYOUT-143`). "
             "200,000 are posted, and two claims of 100,000 each are open. A refund of 50,000 lowers neither, since each alone is still covered by the 150,000 that are left (`disputes-design.md`, *The refund that came first*). "
             "The first claim is won and credits 100,000. A refund of 10,000 comes: 40,000 are left, and the `refunded` of the second claim is 60,000. Then 200,000 more are posted, the second claim is won and credits 40,000, "
             "and a later step takes the refund of 10,000 back. The play again gives the second claim its 100,000, as on the account to which that refund never came. 60,000 are missing, and 10,000 of them stay. "
             "200,000 are owed, where that account owes 150,000: **50,000 cents against the cardholder**. The loss is what the first refund and the first credit together had left missing of the second claim. "
             "It grows with them, up to the whole claim, and not with the refund that goes: one of a single cent fixes `refunded` at 50,001, and the same 50,000 are lost. "
             "The part has to be posted after the refund is credited, and the verdict has to come in a step between the part and the take-back. With one step a day the take-back of that day comes first, finds the claim open and clears its `refunded`. "
             "A cure lets a take-back credit a dispute that has ended, and then a step that takes a refund back can lower what is owed.\n")
assert s.count(old) == 1
open(p, 'w', encoding='utf-8').write(s.replace(old, new))
print('1 file')
