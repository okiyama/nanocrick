"""Call 43, sixth pass: the second way in which the sum formed from the days is below that of DISP-092 (seed 4380578 of the fresh runs).
python3 text6.py <worktree>; once, after text5.py."""
import sys
p = sys.argv[1] + '/docs/intent/gym/card-year/rules/payments-design.md'
s = open(p, encoding='utf-8').read()
for old, new in (("The two sums can differ the other way as well, where a refund was credited in the cycle before the credit of the dispute and that credit gives the cycle before it its grace back.",
                  "The two sums can differ the other way as well. One case: a refund was credited in the cycle before the credit of the dispute, and that credit gives the cycle before it its grace back."),
                 ("171 cents at 24%, which the account owes less after the return than the account to which the payment never came.",
                  "171 cents at 24%, which the account owes less after the return than the account to which the payment never came. "
                  "A drawn run has a second: 3,000 are credited of a purchase that a statement showed which nobody paid. Formed from the days, what is missing on that statement is 3,000 less on each of the 23 days from its cut to its due day, "
                  "and `DISP-092` took nothing off for them: 69,000 cent-days, 45 cents at 24%, again for the account with the return.")):
    assert s.count(old) == 1, old[:60]
    s = s.replace(old, new)
open(p, 'w', encoding='utf-8').write(s)
print('1 file')
