"""Call 44: BREAKS.md: B-135 and B-138 get their status, B-147 to B-151 are added before the surviving mutants.  python3 breaks44.py TREE ; applies once."""
import sys, textwrap
p = sys.argv[1] + '/gym/card-year/BREAKS.md'
s = open(p).read()
R = 'NC-GYM-CARD-RULES-'
def swap(old, new):
    global s
    assert s.count(old) == 1, old[:60]
    s = s.replace(old, new)
def entry(title, **f):
    out = ['## ' + title, '']
    for k, v in f.items():
        out += textwrap.wrap('- %s: %s' % (k.replace('_', ' '), v), 118, subsequent_indent='  ', break_long_words=False, break_on_hyphens=False)
    return '\n'.join(out) + '\n\n'
a, b = s.index('## B-135 '), s.index('## B-136 ')
s = s[:a] + entry('B-135 Two payments that come back in two steps: a claim keeps what it found with a payment that an earlier step took back',
    Class='rules text',
    Status='mitigated (corrected with this entry; documents and joined models only. B-147 has what the correction costs)',
    Claim='after a payment came back the sum is that of the account without the payment (%sPAY-213)' % R,
    Found_by='inspection of the condition that B-127 put into %sPAY-201, with a case worked by hand before it was played. Drawn since by `ret44.py`, which returns several payments of an account in separate steps: seeds 4416133 (281 cents), 4416966 (454), 4430493 and 4431553 (940) are wrong with the condition of B-127 and not with the corrected one' % R,
    Reproduce='with `JOINED=<clone>/gym/card-year/third-model/joined`: `python3 wrong44.py PB22 PB23` plays both returns in two steps and in one, as built, with the condition of B-127 and without the payments; `python3 ret44.py show 4416133` a drawn run',
    What_happened='30,000 of a first statement are paid in time and claimed two days after the due day, while nothing runs; 15,000 are paid a day later and half of the claim is found wrong. The first payment comes back and the test does not fail, since the late 15,000 cover what the credit left of the statement (%sPAY-197). Then the 15,000 come back. Expected, `SET_ASIDE` clear and 38,111 owed on 2 April, as without the two payments. Observed on both joined models before the correction, `SET_ASIDE` set and 37,644: 467 cents for the cardholder, against the issuer. With both returns in one step 38,111' % R,
    Root_cause='the condition asked which payments this step takes back. What the claim found depended on a payment that an earlier step took back, whose return did not turn the test while the later payment stood',
    Fix='%sPAY-201 takes the least `credited_day` of all payments of the account that have come back, those of earlier steps among them, and both joined models do; %sPAY-213 says that it holds whether one step took the payments back or several' % (R, R),
    Guard='examples PB22 (two steps) and PB23 (one step) of `docs/intent/gym/card-year/rules/versions-together-examples.md`, 38,111 in both; the plants "only the payments of this step say from when claims are judged again" and "the payment credited last says from when claims are judged again" in both lists of `joined_misread.py`, each noticed by PB22. No Rust test') + s[b:]
a, b = s.index('## B-138 '), s.index('## B-139 ')
s = s[:a] + entry('B-138 A refund cost a dispute more than its own amount, and what stays of it when it is taken back is bounded by that amount',
    Class='rules text',
    Status='open (named in the text as a limit with its price, and held by an example; a cure was tried on copies of both joined models and is for the owner)',
    Claim='after a take-back the account owes what it would owe had the refund never come (%sPAYOUT-143)' % R,
    Found_by='`dense43.py late`, seed 4331031, rules version 14: 1 of 2,000 runs with a step after each record, and none of 1,000 with one step a day',
    Reproduce='with `JOINED=<clone>/gym/card-year/third-model/joined`: `python3 dense43.py late 4331031 1` prints the run cut down to ten records; `python3 cure44.py cost` plays the example CD31, its form with a refund of 1 cent and a second case on both joined models and on two copies of each',
    What_happened='200,000 posted, two claims of 100,000 open. A refund of 50,000 raises no `refunded`, since each claim alone is covered by the 150,000 left. The first claim credits 100,000. A refund of 10,000 sets `refunded` of the second to 60,000. 200,000 more are posted, the second claim credits 40,000, and a later step of the day takes the 10,000 back. Expected, 150,000 owed, as without that refund. Observed on both joined models, 200,000: 50,000 cents against the cardholder. With a refund of 1 cent the same 50,000',
    Root_cause='%sPAYOUT-143 bounds `stays` by what the refund takes off. The play again finds 60,000 missing of the second claim and can let 10,000 stay' % R,
    Fix='none. `docs/intent/gym/card-year/rules/credit-balance-design.md` §17, item 13, names the limit and its price. Two cures were played on copies of both joined models. Without any bound, CD31 ends at 150,000, and a refund of 1 cent taken back after two verdicts and a later part leaves 50,000 owed where 100,000 are: 50,000 cents against the issuer. With the bound at the greater of what the refund takes off and what it cost the disputes (for each dispute `refunded` less what the play again finds, where that is above 0), CD31, its 1-cent form and that case end right, seed 4331031 ends equal to the run without the refund, and no table of 6,000 drawn runs and no value of an example changes. Either cure lets a take-back lower what is owed and changes %sPAYOUT-143, %sPAYOUT-144 and %sPAYOUT-104' % (R, R, R),
    Guard='example CD31 holds what the rules give, 200,000; the plant "more can stay than the refund takes off" in both lists of `joined_misread.py` is noticed by it. No Rust test') + s[b:]
new = entry('B-147 A claim is judged again because a payment from before it has come back, though that payment was gone on the day of the claim',
    Class='rules text',
    Status='open (built as the line says; named in the text as a limit with both prices, and held by two examples)',
    Claim='after a payment came back the sum is that of the account without the payment (%sPAY-213)' % R,
    Found_by='a search by hand for a case in which the condition of B-135 is wrong, worked before it was played; then drawn by `ret44.py`, rules version 15: seeds 4410092 (314 cents against the cardholder) and 4410689 (9 against the issuer), 2 of 11,100 runs',
    Reproduce='with `JOINED=<clone>/gym/card-year/third-model/joined`: `python3 wrong44.py S1 S6` plays both cases as built, with the condition of B-127, with the cure and without the payments; `python3 ret44.py show 4410092`',
    What_happened='against the cardholder (PB24): 30,000 of a first statement are paid on 20 January, and the payment comes back on the 22nd. The 30,000 are claimed on the 25th and taken by a step that closes the due day behind the claim, so nothing runs for it. 15,000 are paid on the 27th, half of the claim is found wrong on the 28th, and the 15,000 come back on the 30th. Expected, 37,629 owed on 2 April, as without the two payments, whose claim the late step also sets aside. Observed on both joined models, the claim is judged again and 38,111 are owed: 482 cents. Against the issuer (PB25): the case of PB21 with 1,000 paid on 5 January and back on the 7th. Expected, 37,131 on 2 April, as without the payments. Observed, the claim of 6 February is judged again at the return of 27 February and set aside: 36,693, 438 cents',
    Root_cause='%sPAY-201 asks for the earliest credit among the payments that have come back, and not whether one of them stood on the day of the claim. A payment that came and went before the claim leaves it open to be judged again at every later return' % R,
    Fix='none. `docs/intent/gym/card-year/rules/payments-design.md` §19, item 7, names the limit, both prices and a cure: to judge a claim again only where a returned payment was credited and not yet returned on the day of the claim. On a copy of joined model A with that cure PB22, PB23, PB24, PB25 and a case with three returns end as the account without the payments, and so do the seeds 4410092, 4410689, 4416133 and 4416966. The cure was not played on the other examples or on model B',
    Guard='examples PB24 and PB25 hold what the rules give. No Rust test')
new += entry('B-148 A return forms a cycle with a closed day below 0, and the account owes less than without the payment',
    Class='rules text',
    Status='open (named in the text as an open question with its price)',
    Claim='after a payment came back the sum is that of the account without the payment (%sPAY-213), and a sum formed anew takes each day at least 0 (%sPAY-219)' % (R, R),
    Found_by='`ret44.py`, rules versions 15 and 19: seeds 4411504 (89 cents), 4412027 (10), 4412863 (41), 4413055 (32), 4416618 (16) and 4431491 (8), 6 of 11,100 runs; read record by record',
    Reproduce='with `JOINED=<clone>/gym/card-year/third-model/joined`: `python3 wrong8_cases.py N2 N1` plays the two smallest cases with and without the payment; `python3 wrong8_variant.py one 4411504` judges a drawn run on the built model and on a copy that takes each day at least 0',
    What_happened='30,000 of 1 January are never paid. 10,000 are bought on the 10th and taken by a step that closes the 9th, 10th and 11th, so they count from the 11th (%sREFUND-086). They are claimed on the 19th and found wrong in full on the 21st: the running sum stops at 0 (%sDISP-091), and the closed 10th stands at −10,000 (%sPAY-200). 1,000 are paid on the 27th and come back the same day. Expected, 750,000 cent-days and 31,826 owed on 2 March, as without the payment. Observed on both joined models, which do what the lines say, 740,000 and 31,816: 10 cents for the cardholder. With a purchase that a late step put on the statement before, 31 cents' % (R, R, R),
    Root_cause='%sPAY-200 lowers a closed day below 0 on a day on which the purchase was not in its figure, and %sPAY-142 adds that day to the rest of the cycle without a bound' % (R, R),
    Fix='none. `docs/intent/gym/card-year/rules/payments-design.md` §19, item 8. A copy of joined model A that takes each closed day at least 0 where the cycle is formed anew ends the six seeds equal; it was not played on the examples',
    Guard='none')
new += entry('B-149 A claim that found nothing running through a credit and a late payment stays set aside when that payment comes back',
    Class='rules text',
    Status='open (the line can be read two ways; the joined models take one, and the text names both with the price)',
    Claim='after a payment came back the sum is that of the account without the payment (%sPAY-213); the claims of a cycle of which the step changes whether it began charged are judged again (%sPAY-201, %sPAY-211)' % (R, R, R),
    Found_by='`ret44.py`, rules versions 15 and 19: seeds 4410389 (405 cents), 4410982 (498), 4413124 (1,494), 4413582 (145) and 4431588 (489), 5 of 11,100 runs; read record by record',
    Reproduce='with `JOINED=<clone>/gym/card-year/third-model/joined`: `python3 wrong8_cases.py G` plays the smallest case with the payment, without it and on a copy of joined model A that judges the claim again',
    What_happened='30,000 and 20,000 of 1 January are not paid by the 24th. 10,000 are claimed on the 27th, 60,000 are paid on 1 February, and the claim is found wrong in full on the 3rd: the late payment covers what the statement still asks, grace comes back (%sDISP-144), and February no longer begins charged. 30,000 are claimed on the 5th and set aside. The 60,000 come back on the 6th. Expected by the line read against the ledger, the second claim loses `SET_ASIDE`, and 43,750 are owed on 2 April, as without the payment. Observed on both joined models, which ask whether the test of the statement as it was cut has another end, the claim stays set aside and 42,016 are owed: 1,734 cents for the cardholder' % R,
    Root_cause='%sPAY-201 does not say against what "began charged" is compared before the step: the ledger, which the credit had changed, or the statement as it was cut' % R,
    Fix='none. `docs/intent/gym/card-year/rules/payments-design.md` §19, item 9, has both readings and the price. A copy of joined model A that compares with the ledger for the running cycle ends the five seeds equal; it was not played on the examples, and a cut cycle was not tried',
    Guard='none')
new += entry('B-150 A return after the cut lowers the interest that the cut charged, and the returned interest of the ledger goes below 0',
    Class='rules text',
    Status='open (named in the text with B-148, of which it is a consequence)',
    Claim='`LEDGER.returned_interest` stays at or above 0 (%sPAY-123), and a step that takes payments back finds no added interest below 0 (%sPAY-072)' % (R, R),
    Found_by='reading seed 4411504 of `ret44.py`, rules version 15, where a return writes an added interest of −82',
    Reproduce='with `JOINED=<clone>/gym/card-year/third-model/joined`: `python3 wrong8_cases.py N1b`',
    What_happened='30,000 are bought on 2 February before the step that closes the 1st, claimed with statement 2 and found wrong in full on the 9th. 1,000 are paid on 28 February and come back on 5 March, after the cut. Expected, no figure falls. Observed on both joined models, the closed cycle is formed with 660,000 cent-days where the statement charged for 690,000, the balance falls by 30 cents and `returned_interest` is −30',
    Root_cause='the day below 0 of B-148, in a cycle that was cut before the return',
    Fix='none. `docs/intent/gym/card-year/rules/payments-design.md` §19, item 8',
    Guard='none')
new += entry('B-151 A purchase that a late step put on the statement before bears interest after it was credited in full',
    Class='rules text',
    Status='open (named in the text with B-148; whether the claim may name the later statement is not decided)',
    Claim='what a dispute credits is not asked for by the statement that shows the purchase (%sDISP-081)' % R,
    Found_by='reading seeds 4411504 and 4412863 of `ret44.py`, rules version 15',
    Reproduce='with `JOINED=<clone>/gym/card-year/third-model/joined`: `python3 wrong8_cases.py N1` plays the case with the claim naming statement 2 and statement 1',
    What_happened='no step runs at the midnight after a closing day. 30,000 are bought the next morning, and the step that takes them closes the closing day, so they stand on statement 1. The claim names statement 2, as the date of the purchase gives, and is accepted (%sDISP-048). The 30,000 are found wrong in full. Expected, nothing is owed for them. Observed on both joined models, with and without a returned payment, statement 1 goes on asking for them and the test of its due day fails: 690,000 cent-days, 690 cents at 36.5%%. With statement 1 named nothing is charged' % R,
    Root_cause='for a posting on the `cut_day` %sDISP-048 accepts either statement, and the credit comes off the one that the claim names' % R,
    Fix='none. `docs/intent/gym/card-year/rules/payments-design.md` §19, item 8',
    Guard='none')
swap('## Surviving mutants', new + '## Surviving mutants')
open(p, 'w').write(s)
