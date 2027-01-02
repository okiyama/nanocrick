"""Call 45: the entries of gym/card-year/BREAKS.md that the call changes (B-147 to B-150) and adds (B-152 to B-154).

python3 breaks45.py TREE DRAWN TIGHT R1N FLOORN FLOORMAX     the five figures are those of drawsum.py"""
import sys

TREE, DRAWN, TIGHT, R1N, FLOORN, FLOORMAX = sys.argv[1], *[format(int(x), ',') for x in sys.argv[2:7]]
P = TREE + '/gym/card-year/BREAKS.md'
s = open(P, encoding='utf-8').read()


def entry(no):
    a = s.index('## B-%d ' % no)
    b = s.index('\n## ', a + 1)
    return a, b


def put(no, **lines):
    """Replaces the named lines (up to the next line that begins with '- ') of an entry."""
    global s
    a, b = entry(no)
    e = s[a:b]
    for key, text in lines.items():
        head = '- %s: ' % key.replace('_', ' ')
        i = e.index(head)
        j = e.find('\n- ', i + 1)
        j = len(e.rstrip('\n')) if j < 0 else j
        e = e[:i] + head + text + e[j:]
    s = s[:a] + e + s[b:]


OLD = 'with `JOINED=<tree at 5cd61a91>/gym/card-year/third-model/joined`'
put(147, Status='fixed (the line asks whether a payment that has come back stood when the claim was taken)',
    Fix='''NC-GYM-CARD-RULES-PAY-201 and both joined models judge a claim again only where a payment that has come back
  stood on it: credited by the day of the claim and not yet taken back, the day of the return counting for the step
  that takes the payment back. The cure named here before, `credited_day <= opened_on < returned_day`, was not
  built: B-152. PB24 and PB25 end as the account without the payments. Of %s drawn runs three end otherwise than a
  copy of joined model A that is told which payments stood when each claim was taken: B-153''' % DRAWN,
    Guard='''examples PB24 and PB25, and the plant "a claim on which no payment stood is judged again" on both joined
  models. No Rust test''')
put(148, Status='fixed (a closed day below 0 counts as 0 where a cycle is formed anew)',
    Fix='''NC-GYM-CARD-RULES-PAY-142 and NC-GYM-CARD-RULES-PAY-144 take the greater of 0 and `purchases(d)`, and both
  joined models do. The six seeds and the two cases end as the account without the payment, on both models, and no
  other example changes. The price is B-154''',
    Guard='example PB27 and the plants "a day below 0 counts as it stands" on both joined models. No Rust test')
put(149, Status='fixed (the beginning of a cycle is compared with the kept book before the step, `LEDGER.grace` for the running one)',
    Fix='''NC-GYM-CARD-RULES-PAY-201 says against what both are compared, and both joined models compare the beginning of
  a cycle with the kept book before the step. The five seeds end as the account without the payment. The other
  reading is in `docs/intent/gym/card-year/rules/payments-design.md` §17 with its price''',
    Guard='example PB28 and the plant "a claim is judged again only where the test has another end" on both joined models. No Rust test')
put(150, Status='fixed with B-148',
    Fix='''that of B-148. The case forms the closed cycle with 690,000 cent-days again and adds no interest, on both joined
  models''',
    Guard='none of its own')
for no in (147, 148, 149, 150):
    a, b = entry(no)
    e = s[a:b]
    assert e.count('with `JOINED=<clone>/gym/card-year/third-model/joined`') == 1, no
    s = s[:a] + e.replace('with `JOINED=<clone>/gym/card-year/third-model/joined`', 'on the models before the fix, ' + OLD) + s[b:]

NEW = '''## B-152 The cure named for B-147 leaves a claim set aside when a later step of its day takes the payment back

- Class: rules text
- Status: fixed (found before the cure was built; the line as built counts the day of the return for the step that
  takes the payment back)
- Claim: after a payment came back the sum is that of the account without the payment (NC-GYM-CARD-RULES-PAY-213)
- Found by: a hand case made to break the cure of B-147, worked before it was played; then drawn by `d45.py`, rules
  versions 15 to 21: seed 4410385 of the range of `ret44.py`, and seeds 4500642 (2,562 cents against the issuer) and
  4501115 of a fresh range, %(R1N)s of %(DRAWN)s runs
- Reproduce: %(OLD)s: `python3 hc45.py H1` plays the case
  under each reading of the line; `python3 d45.py show ret 4500642 15 0 R1.G.F R4.G.F`
- What happened: 30,000 of a first statement are paid in time. On 26 January at 10:10 they are claimed; the step of
  11:00 takes the claim, finds the test met and sets it aside. At 12:10 the payment comes back, and the step of 13:00
  takes it back: its `returned_day` is the day of the claim. Expected, the claim loses `SET_ASIDE` and 54,519 are owed
  on 2 April, as without the payment. Observed on copies of both joined models with the cure, the payment counts as
  gone on the day of the claim, the claim stays set aside, and 53,585 are owed: 934 cents against the issuer
- Root cause: `returned_day` is the first open day of the step that takes a payment back, and a claim of that day can
  have been taken by a step before it. The days alone do not say which
- Fix: NC-GYM-CARD-RULES-PAY-201 takes a payment that the step takes back, and that an earlier step credited, as one
  that stood on every dispute that is there
- Guard: example PB29 and the plant "a payment is gone for every claim of the day of its return" on both joined
  models. No Rust test

## B-153 A payment of the day of the claim that a later step credited counts as one that stood

- Class: rules text
- Status: open (a named limit with its price, for the owner)
- Claim: after a payment came back the sum is that of the account without the payment (NC-GYM-CARD-RULES-PAY-213)
- Found by: a hand case made to break the line as built, worked before it was played. Of %(DRAWN)s runs of `d45.py`,
  %(TIGHT)s of them with every record near a due day, four steps a day and late steps, three end otherwise than a copy
  of joined model A that is told which payments stood: seeds 4527517 (rules version 19, 306 cents against the
  cardholder), 4610287 (104) and 4611903 (the same balance, another `SET_ASIDE`), each with a claim that a late step
  took. The three were not read record by record
- Reproduce: example PB30; %(OLD)s: `python3 hc45.py H3`,
  and `python3 d45.py show ret 4527517 19 0 R4.G.F X.G.F`, `python3 d45.py show tight 4610287 15 3000 R4.G.F X.G.F`
- What happened: the case of PB24, but the 15,000 are paid two hours after the claim of 25 January and credited by a
  later step of that day. `credited_day` of the payment is `opened_on` of the claim, as where the payment was there
  when the claim was taken (PB26). When the 15,000 come back the claim is judged by its day and loses `SET_ASIDE`.
  Expected, 37,629 owed on 2 April, as without the payments. Observed on both joined models, which do what the line
  says, 38,111: 482 cents against the cardholder
- Root cause: the slots keep the days of a credit, a return and a claim, and not the steps. It costs something only
  where the claim was taken by a step that closed the due day behind it, the late step of PB19
- Fix: none. `docs/intent/gym/card-year/rules/payments-design.md` §19, item 7: the second bit in `DISPUTE.marks` that
  cures PB19 cures this
- Guard: example PB30 holds what the rules give. No Rust test

## B-154 A return ends the favour of a credit for a day on which the purchase had not yet counted

- Class: rules text
- Status: open (named in the text with its price; it is what the fix of B-148 costs)
- Claim: after a payment came back the sum is that of the account without the payment (NC-GYM-CARD-RULES-PAY-213), at
  the credit of a dispute the sum formed from the closed days, each at least 0 (NC-GYM-CARD-RULES-PAY-219)
- Found by: the draw of `d45.py`, rules versions 15 to 21: %(FLOORN)s of %(DRAWN)s runs end higher than on copies that
  count the day as it stands, by 6,444 cents together and %(FLOORMAX)s at most (seed 4511288, a run with a late fee;
  then 4523241 with 289, and 4510797, 4600674 and 4622097 with 192 each). 126 of them owed what the account without
  the payments owes and now owe more; 15 owed less and now owe the same. Seven owe neither that nor what
  NC-GYM-CARD-RULES-PAY-219 names: seeds 4602135 (40 cents more than the account without the payments), 4602361,
  4602681, 4610853, 4610942 (42), 4611030 (10) and 4621117 (15). Of the seven, 4610942 was read day by day
- Reproduce: %(OLD)s: `python3 d45.py show ret 4502369 15 0
  R4.G.F R4.G` (96 cents); `python3 looks45.py tight 4610942 15 3000 20 33 R4.G.F R4.G` for the seven; with the tree of
  the line itself, `python3 examples45.py <tree>` prints the smallest case, F144
- What happened: 30,000 of 1 January are paid in time. 10,000 are bought on the 10th and taken by a step that closes
  the 9th, 10th and 11th, so they count from the 11th; 5,000 are bought on the 12th. The 10,000 are claimed on the
  19th and found wrong in full on the 21st: nine days are taken off a sum in which they had counted on eight
  (NC-GYM-CARD-RULES-DISP-092), and the 26th ends with 65,000 cent-days. 1,000 are paid on the 27th and come back the
  same day. Expected by NC-GYM-CARD-RULES-PAY-219, and observed on both joined models, 75,000. The account to which
  the 1,000 never came keeps 65,000: 10 cents less, if the next statement is not paid in full. In seed 4610942 a
  second dispute is credited a day after the return, in the cycle that the return formed: its days are taken off as
  they stand (NC-GYM-CARD-RULES-DISP-092, NC-GYM-CARD-RULES-PAY-200), and the cycle ends with 23,040 cents owed where
  the account without the payments owes 23,000 and the sum of NC-GYM-CARD-RULES-PAY-219 gives 23,050
- Root cause: NC-GYM-CARD-RULES-DISP-092 takes a day off on which the purchase was not yet in the figure, and the sum
  has other purchases to take it from. A sum formed anew counts that day as 0
- Fix: none. `docs/intent/gym/card-year/rules/payments-design.md` §17 and §19, item 5. Counting the day as it stands
  is B-148
- Guard: none

''' % dict(R1N=R1N, DRAWN=DRAWN, TIGHT=TIGHT, FLOORN=FLOORN, FLOORMAX=FLOORMAX, OLD=OLD)
at = s.index('## Surviving mutants')
assert '## B-152 ' not in s
s = s[:at] + NEW + s[at:]
open(P, 'w', encoding='utf-8').write(s)
print('written', P)
