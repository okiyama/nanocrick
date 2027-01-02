#!/usr/bin/env python3
"""Builds BRIEF-FOR-SPECIALIST.md from parts/: python3 assemble.py
Order and summary rows are below; results.txt holds 'KEY<TAB>text' lines for model results."""
import re, os
H = os.path.dirname(os.path.abspath(__file__))
# name, question in eight words, dollars in the smallest case, ruling, judgement, version, asked
ROWS = [
 ('payout', 'May a requested credit balance be partly withheld?', '$400.00 of $500.00 kept back', 'yes, in four cases (coordinator)', '**contradicts** Regulation Z (read in its text); for approved purchases it turns on one word of a comment', '14 (15, 17, 24); not built', 'may pending authorizations or uncollected payments delay a refund'),
 ('feecorr', 'Payment booked late by the issuer: fee stays?', '$25.00 late fee', 'fee stays (Julian); correction from version 22 (coordinator)', '**contradicts** Regulation Z (read in its text), until version 22', '2 and 3, built; 22', 'does a waived fee count for the repeat fee'),
 ('chargeback', 'Chargeback days, tolerance, and who bears a loss', '$600.00 lost exchange; $120.00 tolerance', '60 and 30 days, 30% for all, issuer bears (coordinator)', '**contradicts** Rules 6.2.3 and TPR 3.3.1 in two places; the credit that stays agrees with Regulation Z', '23; not built', 'the real time limits; is a credited cardholder re-billed'),
 ('takeback', 'Until when may a merchant reverse a refund?', '$600.00', 'the day after the credit, whole refund only (coordinator)', 'agrees; **contradicts** TPR 2.11.1, 2.13 in two details', '14; not built', 'who bears a refused reversal'),
 ('holds', 'How long does a hold reserve credit?', '$100.00 held too little', '7 days; 30 and at most 90 for estimates', 'agrees; **contradicts** TPR 2.8 in one detail', '4, built; 7, 13', 'zero-amount extension over the limit; longest life'),
 ('nohold', 'Must a charge without a live hold post?', '$500.00 above the limit; $1,500.00 in cash', 'posted in full (Julian); remedy undecided (call 38)', 'agrees; remedy not covered', '4, built; 14; 23', 'when may the issuer charge such a posting back'),
 ('standin', 'What may the network approve for a silent issuer?', '$200.00 above the limit', 'issuer bears; $200/$500 limits (Julian), outside fraud limits (coordinator)', 'agrees; figures not covered', '6, next to be built; 17, 20', 'the default stand-in limits'),
 ('advice', 'Part charged before the stand-in report: hold the rest?', '$180.00 above the limit', 'no (coordinator)', 'not covered; nearest rule leans the other way', '7; not built', 'hold the rest: yes or no'),
 ('interest', 'Interest after payment in full, and on fees', '$8.04', 'charged (Julian; author)', 'agrees with Regulation Z (read in its text); interest on fees not covered', '8; not built', 'interest on interest and fees allowed; the condition for the free period'),
 ('latefee', 'Which late-fee amounts are in force?', '$25.00 and $41.00', '$30.00 and $41.00 (Julian)', 'differs from the printed text ($8.00); what is in force is not verified', '3, built', 'the two amounts in force'),
 ('refmin', 'Does a refund lower the minimum due?', '$20.00 against $25.00', 'only to what is left of the statement (coordinator)', 'not covered', '9; not built', 'which of three practices'),
 ('returned', 'Payment returned: interest, fees, and for how long?', '$11.89 against $5.98', 'as if never paid; 60 days (coordinator)', 'interest agrees with Regulation Z; a legal doubt the text does not settle; 60 days not covered', '15; not built', 'return periods; interest on a statement paid in time'),
 ('dispute', 'What does a dispute hold back and credit?', '$78.05 forgone by the issuer', 'credit in full, also without a verdict (Julian; authors)', 'agrees with Rules 6.3 and with Regulation Z (read in its text)', '11; not built', 'what a missed deadline costs the issuer'),
 ('refdisp', 'Refund and dispute credit on one purchase', '$100.00 or $300.00 taken back', 'only the surplus; capped (coordinator, calls 39, 40)', 'covered in part by Regulation Z: both readings allowed', '9, 11, 23; not built', 'how much the issuer takes back'),
 ('retdisp', 'Payment returned on an account with a dispute', '$3.29', 'as without the payment, with named exceptions (calls 40 to 42)', 'not covered', '11 and 15; not built', 'does an issuer re-judge a dispute credit then'),
 ('offers', 'Deferred interest: payments, the last cent, returned goods', '$59.57', 'charged (join, against ruling D-381)', 'order of payments agrees with Regulation Z; D-653 and D-650 **contradict** it; returned goods not covered', '16; not built', 'interest on returned goods: yes or no'),
 ('lateanswer', 'Issuer answers after the network did', '$100.00 above the limit', "the network's answer stands (coordinator)", 'agrees; two assumed facts not covered', '17; not built', 'is the issuer told, and how'),
 ('fraud', 'Who bears fraud on unproven purchases?', '$80.00; up to $9,999.90 a cycle', 'the issuer, always; no card can be blocked', 'agrees with Rules 6.3; split with merchant not covered', '10, 12, 20, 21; not built', 'issuer or merchant for card-not-present fraud'),
 ('account', 'New accounts, and a limit that is cut', '$100.00 above the new limit', 'approvals stand, no fee; duties left out', 'not covered by the network; a statement can be lost, which **contradicts** Regulation Z (read in its text)', '18, 24; not built', 'may a charge approved before the cut be declined'),
 ('acquirer', 'Which bank is owed a mis-named charge?', '$100.00', "the approved shop's bank (coordinator)", 'not covered; Rules 3.3 leans the other way', '19; not built', 'presenting bank or authorized merchant\'s bank'),
]
num = {r[0]: i + 1 for i, r in enumerate(ROWS)}
res = {}
rp = os.path.join(H, 'results.txt')
if os.path.exists(rp):
    for line in open(rp):
        if '\t' in line:
            k, v = line.rstrip('\n').split('\t', 1); res[k] = v
def fill(s, n=None):
    def sub(m):
        k = m.group(1)
        if k == 'N': return str(n)
        if k in num: return str(num[k])
        xp = os.path.join(H, 'parts', 'x-%s.md' % k.lower())
        if os.path.exists(xp): return fill(open(xp).read().rstrip('\n'))
        return res.get(k, '**run pending**')
    return re.sub(r'\{([A-Za-z0-9]+)\}', sub, s)
out = [fill(open(os.path.join(H, 'parts', '00-head.md')).read())]
out.append('# Summary\n\nItems 1 to 5 hold the contradictions that carry money; two smaller ones are in items 16 and 19. After them the order is by the money at stake and by how soon the version is built. Versions 1 to 5 exist as a program; version 6 is built next. The section after this table lists every contradiction.\n\n| # | The question | Dollars in the smallest case | Ruling | My judgement | Version | Asked of the specialist |\n|---|---|---|---|---|---|---|\n')
titles = {}
for name, *_ in ROWS:
    t = open(os.path.join(H, 'parts', 'i-%s.md' % name)).read()
    titles[name] = re.match(r'## \{N\}\. (.*)', t).group(1)
for i, (name, q, d, r, j, v, a) in enumerate(ROWS):
    out[-1] += '| %d | %s | %s | %s | %s | %s | %s |\n' % (i + 1, q, d, r, j, v, a)
out.append(fill(open(os.path.join(H, 'parts', 'z0-top.md')).read()) if os.path.exists(os.path.join(H, 'parts', 'z0-top.md')) else '')
out.append('# The items\n')
for i, (name, *_) in enumerate(ROWS):
    out.append(fill(open(os.path.join(H, 'parts', 'i-%s.md' % name)).read(), i + 1))
out.append(fill(open(os.path.join(H, 'parts', 'z1-change.md')).read()))
open(os.path.join(H, 'BRIEF-FOR-SPECIALIST.md'), 'w').write('\n'.join(x.rstrip('\n') + '\n' for x in out if x))
print('items', len(ROWS), 'pending', open(os.path.join(H, 'BRIEF-FOR-SPECIALIST.md')).read().count('run pending'))
