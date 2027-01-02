"""Call 45: the examples PB24, PB25 (written anew) and PB27 to PB30 of versions-together-examples.md, and three cases that are in no page.

python3 examples45.py TREE [write]     JOINED must be TREE's joined folder (the built models); through light.sh

Each example is a list of rows. The records are written as the page writes them and played on the built model A by the
record makers of call-43/rh.py; the rows of state take their values from that play, after the balances that HAND.md
forecast for the example were found in it (`want`). Without `write` the page is not touched and the tables are printed."""
import datetime
import sys
import hc45
from hc45 import rh, T

TREE = sys.argv[1]
PAGE = TREE + '/docs/intent/gym/card-year/rules/versions-together-examples.md'
n = lambda v: ('−' if v < 0 else '') + format(abs(v), ',')
day = lambda d: (datetime.date(2028, 1, 1) + datetime.timedelta(d - 1)).strftime('%-d %B')
OPEN = '| 31 Dec 23:00 | `ACCOUNT_OPEN` account 0, limit 200,000, cycle day 1, rate 3,650 | dropped |'


def table(rows, want, quiet=None, **par):
    """-> the lines of the table. rows: (time, kind, *args); kind 'state' has the fields to show, as 'D0.marks', 'L.grace', 'P1.state'."""
    out, play = ['| When | Record | Outcome |', '|---|---|---|', OPEN], [rh.opened(200000)]
    looks = {}
    for t, kind, *a in rows:
        if kind == 'buy':
            assert t.endswith(':10')
            out += ['| %s | request: account 0, request %d, %s | **emitted** |' % (t, a[0], n(a[1])),
                    '| %s | `CLEARING` account 0, request %d, %s, part 0, `more` 0 | dropped |' % (t[:-2] + '20', a[0], n(a[1]))]
            play.append(rh.buy(t, a[0], a[1]))
        elif kind == 'pay':
            out.append('| %s | `PAYMENT` account 0, payment %d, %s | dropped |' % (t, a[0], n(a[1])))
            play.append(rh.pay(t, a[0], a[1]))
        elif kind == 'back':
            out.append('| %s | `PAYMENT_RETURN` account 0, payment %d, %s of %s | dropped |' % (t, a[0], n(a[1]), a[2]))
            play.append(rh.bounce(t, a[0], a[1], a[2]))
        elif kind == 'claim':                               # dispute, request, amount, posted (day of the year), statement
            out.append('| %s | `DISPUTE_CLAIM` account 0, dispute %d about request %d, %s, posted on %s, statement %d | dropped |' % (t, a[0], a[1], n(a[2]), day(a[3]), a[4]))
            play.append(rh.claim(t, *a))
        elif kind == 'verdict':                             # dispute, 'for' or 'against', amount
            out.append('| %s | `DISPUTE_VERDICT` account 0, dispute %d, %s the cardholder, %s | dropped |' % (t, a[0], a[1], n(a[2])))
            play.append(rh.verdict(t, a[0], a[2]) if a[1] == 'for' else rh.verdict(t, a[0], a[2], 2))
        else:
            assert kind == 'state'
            looks[t] = a
            out.append((t, a))
            play.append((t,))
    ms, seen = hc45.go(play, quiet=quiet, a='W', say=False, **par)
    assert all(x[5] for x in seen), 'A and B differ'
    got = {x[0]: x[1] for x in seen}
    assert all(got[t] == v for t, v in want.items()), ({t: got[t] for t in want}, want)
    # the values of the rows of state: the play again, stopped at each look
    for i, line in enumerate(out):
        if isinstance(line, tuple):
            t, fields = line
            m = hc45.go([r for r in play if T(r[0]) <= T(t)], quiet=quiet, a='W', b='-', say=False, **par)[0]['A']
            slots = {'L': ('LEDGER', m.ledger(0)), **{'D%d' % k: ('DISPUTE', d) for k, d in enumerate(m.disputes(0))},
                     **{'P%d' % k: ('PAYMENT', y) for k, y in m.places(0)}}
            cells = []
            for name in dict.fromkeys(f.split('.')[0] for f in fields):
                kind, s = slots[name]
                cells.append('%s %d: %s' % (kind, s.o // 64, ', '.join('`%s` %s' % (f.split('.')[1], n(getattr(s, f.split('.')[1]))) for f in fields if f.split('.')[0] == name)))
            out[i] = '| **%s** | **state** | %s |' % (t, '; '.join(cells))
    return out


PB22 = [('1 Jan 10:10', 'buy', 0, 30000), ('10 Jan 10:10', 'buy', 1, 20000)]
ENDS = [(t, 'state', 'L.posted_balance') for t in ('2 Feb 12:00', '2 Mar 12:00', '2 Apr 12:00')]
EX = {}

EX['PB24'] = ('A payment that was back before the claim, and a late step', '`R = 15`, `D = 1`, `DAYS = 100`. No TICK after 24 Jan 23:00 and before 25 Jan 11:00.', '''
The purchases of PB22. The 30,000 are paid on 20 January, and the payment comes back on the 22nd, before the due day. The claim of the 25th is taken by a step that closes the 24th behind it, so it finds nothing running: `marks` is 1, as on the account to which no payment came. 15,000 are paid on the 27th, half of the claim is found wrong on the 28th, and the late 15,000 cover what the statement still asks for. On the 30th they come back and the test of the 24th fails again. Neither payment stood when the claim was taken: the first was back three days before it, the second came two days after it. So the claim keeps what it found (`PAY-201`), and the 15,000 that stay owed of it are out of the days from the claim to 24 February: `925,000 − 15,000 × 8 = 805,000` cent-days in the first cycle, 35,805 on 2 February, 36,498 on 2 March, 37,629 on 2 April, as on the account to which neither payment came. A rule that asks only whether a payment from before the claim has come back judges the claim by its day, takes it to have found interest running and ends at 38,111, 482 cents above.
''', PB22 + [('20 Jan 10:10', 'pay', 0, 30000), ('22 Jan 10:10', 'back', 0, 30000, '20 Jan 10:10'), ('25 Jan 10:10', 'claim', 0, 0, 30000, 1, 0),
            ('25 Jan 11:30', 'state', 'D0.marks', 'L.posted_balance'), ('27 Jan 10:10', 'pay', 1, 15000), ('28 Jan 10:10', 'verdict', 0, 'for', 15000),
            ('28 Jan 11:00', 'state', 'D0.state', 'D0.credited', 'D0.marks', 'L.posted_balance'), ('30 Jan 10:10', 'back', 1, 15000, '27 Jan 10:10'),
            ('30 Jan 11:00', 'state', 'D0.marks', 'L.posted_balance', 'L.grace')] + ENDS,
              {'30 Jan 11:00': 35000, '2 Feb 12:00': 35805, '2 Mar 12:00': 36498, '2 Apr 12:00': 37629}, dict(D=1, quiet=('24 Jan 23:00', '25 Jan 11:00')))

PB21 = [('1 Jan 10:10', 'buy', 0, 30000)]
EX['PB25'] = ('PB21 after a payment that came back before the claim', '`R = 15`, `D = 1`, `DAYS = 100`.', '''
PB21, with 1,000 that are paid on 5 January and come back on the 7th. They change nothing that the claim of 6 February finds: the test of 24 January fails, 50,970 are owed, interest runs, and `marks` is 0. When the 100,000 of February come back, two payments of the account have come back, and neither stood when the claim was taken: the 1,000 were gone a month before it, the 100,000 came nineteen days after it. The claim keeps what it found (`PAY-201`): 36,015 on 2 March and 37,131 on 2 April, the figures of PB21 and of the account to which neither payment came. A rule that asks only whether a payment from before the claim has come back judges the claim again, finds its cycle free at the start through the credit, sets the 15,000 aside and ends at 36,693, 438 cents below.
''', PB21 + [('5 Jan 10:10', 'pay', 2, 1000), ('7 Jan 10:10', 'back', 2, 1000, '5 Jan 10:10'), ('26 Jan 10:10', 'pay', 0, 40000), ('28 Jan 10:10', 'buy', 1, 60000),
            ('6 Feb 10:10', 'claim', 0, 0, 30000, 1, 0), ('6 Feb 11:00', 'state', 'D0.marks', 'L.posted_balance'), ('25 Feb 10:10', 'pay', 1, 100000),
            ('26 Feb 10:10', 'verdict', 0, 'for', 15000), ('26 Feb 11:00', 'state', 'D0.state', 'D0.credited', 'L.posted_balance'),
            ('27 Feb 10:10', 'back', 1, 100000, '25 Feb 10:10'), ('27 Feb 11:00', 'state', 'D0.marks', 'L.posted_balance', 'L.interest_sum', 'L.grace'),
            ('2 Mar 12:00', 'state', 'L.posted_balance'), ('2 Apr 12:00', 'state', 'L.posted_balance')],
              {'6 Feb 11:00': 50970, '27 Feb 11:00': 35000, '2 Mar 12:00': 36015, '2 Apr 12:00': 37131}, dict(D=1))

EX['PB28'] = ('A claim that a credit and a late payment had set aside, when the payment comes back', '`R = 15`, `D = 2`, `DAYS = 100`.', '''
30,000 and 20,000 are bought on 1 January, and nothing is paid by the 24th: the test fails. 10,000 of the second purchase are claimed on the 27th while interest runs. 60,000 are paid on 1 February, and on the 3rd the claim is found wrong in full: the statement asks for 40,000 now, the late 60,000 cover them, grace comes back (`DISP-144`) and January's 1,500 cents go back. February no longer begins charged: `grace` is 0. So the claim of the 5th, 30,000 of the first purchase, finds nothing running and is set aside. On the 6th the 60,000 come back. The test of 24 January failed before the step and fails after it. But the cycle of the claim began free before the step, as `LEDGER.grace` said, and begins charged after it, since without the payment the credit leaves 40,000 unpaid. That is a cycle of which the step changes whether it began charged, and the payment stood when the claim was taken: the claim is judged again (`PAY-201`) and loses `SET_ASIDE`. The four closed days of February bear the whole 41,240, `41,240 × 4 = 164,960` cent-days, and 42,435 are owed on 2 March and 43,750 on 2 April, as on the account to which the 60,000 never came. Were the beginning of the cycle read from the statement as it was cut, nothing would have changed, the 30,000 would stay set aside, and 42,016 would be owed on 2 April, 1,734 cents less.
''', [('1 Jan 10:10', 'buy', 0, 30000), ('1 Jan 11:10', 'buy', 1, 20000), ('27 Jan 10:10', 'claim', 0, 1, 10000, 1, 0), ('27 Jan 11:00', 'state', 'D0.marks', 'L.posted_balance', 'L.interest_sum', 'L.grace'),
     ('1 Feb 10:10', 'pay', 0, 60000), ('2 Feb 12:00', 'state', 'L.posted_balance', 'L.grace'), ('3 Feb 10:10', 'verdict', 0, 'for', 10000),
     ('3 Feb 11:00', 'state', 'D0.state', 'D0.credited', 'L.posted_balance', 'L.interest_sum', 'L.grace'), ('5 Feb 10:10', 'claim', 1, 0, 30000, 1, 0),
     ('5 Feb 11:00', 'state', 'D1.marks', 'L.posted_balance', 'L.grace'), ('6 Feb 10:10', 'back', 0, 60000, '1 Feb 10:10'),
     ('6 Feb 11:00', 'state', 'D1.marks', 'L.posted_balance', 'L.interest_sum', 'L.grace', 'P0.state', 'P0.interest_added'),
     ('2 Mar 12:00', 'state', 'L.posted_balance'), ('2 Apr 12:00', 'state', 'L.posted_balance')],
              {'27 Jan 11:00': 50000, '3 Feb 11:00': -20000, '6 Feb 11:00': 41240, '2 Mar 12:00': 42435, '2 Apr 12:00': 43750}, dict(D=2))

EX['PB27'] = ('A closed day that a credit had put below 0 counts as 0 when a payment comes back', '`R = 15`, `D = 1`, `DAYS = 62`. No TICK after 9 Jan 12:00 and before 12 Jan 00:00.', '''
30,000 of 1 January are never paid. 10,000 are bought on the 10th, and the step that takes them, on the 12th, closes the 9th, the 10th and the 11th: the purchase counts from the 11th (`REFUND-086`), and `purchases` of the 10th is 0. The 10,000 are claimed on the 19th and found wrong in full on the 21st. The credit comes off every closed day from the posting day of the claim (`PAY-200`): the 11th to the 18th go to 0, and the 10th, on which the purchase never counted, to −10,000. On the 24th the test fails, and by the 26th the sum has `30,000 × 23 + 30,000 × 2 = 750,000` cent-days. On the 27th 1,000 are paid and come back the same day. The cycle is formed anew from its days (`PAY-142`), and the day below 0 counts as 0: 750,000 again, 30,930 owed on 2 February and 31,826 on 2 March, as on the account to which the 1,000 never came. Counted as it stands, the day would take 10,000 cent-days off the others, and the account would owe 10 cents less for a payment that was not honoured.
''', [('1 Jan 10:10', 'buy', 0, 30000), ('10 Jan 10:10', 'buy', 1, 10000), ('12 Jan 00:00', 'state', 'L.posted_balance', 'L.interest_sum'), ('19 Jan 10:10', 'claim', 0, 1, 10000, 10, 1),
      ('21 Jan 10:10', 'verdict', 0, 'for', 10000), ('21 Jan 11:00', 'state', 'D0.state', 'D0.credited', 'D0.marks', 'L.posted_balance', 'L.interest_sum'),
      ('27 Jan 00:00', 'state', 'L.posted_balance', 'L.interest_sum', 'L.grace'), ('27 Jan 10:10', 'pay', 0, 1000), ('27 Jan 14:10', 'back', 0, 1000, '27 Jan 10:10'),
      ('27 Jan 15:00', 'state', 'L.posted_balance', 'L.interest_sum', 'L.grace', 'P0.state'), ('2 Feb 12:00', 'state', 'L.posted_balance'), ('2 Mar 12:00', 'state', 'L.posted_balance')],
              {'27 Jan 00:00': 30000, '27 Jan 15:00': 30000, '2 Feb 12:00': 30930, '2 Mar 12:00': 31826}, dict(D=1, DAYS=62, quiet=('9 Jan 12:00', '12 Jan 00:00')))

EX['F144'] = ('A day below 0 in a running cycle that is free', '`R = 15`, `D = 1`, `DAYS = 62`. No TICK after 9 Jan 12:00 and before 12 Jan 00:00.', '''
The case of PB27 with the first statement paid in time, 30,000 on 20 January, and 5,000 more bought on the 12th. The credit of the 21st takes `10,000 × 9 = 90,000` cent-days off a sum of 125,000 (`DISP-092`), one day more than the 10,000 had counted, and the 26th ends with 65,000. On the 27th 1,000 are paid and come back. They were in time for nothing and no test turns, but the cycle is formed anew from its days: it is free, so its cent-days are the `purchases` of its closed days (`PAY-144`), each at least 0. The 5,000 count on fifteen days, the 10th counts as 0 and not as −10,000: 75,000, the sum that `PAY-219` gives the account to which the 1,000 never came. Nothing is charged for them while the statements are paid in full.
''', [('1 Jan 10:10', 'buy', 0, 30000), ('10 Jan 10:10', 'buy', 1, 10000), ('12 Jan 10:10', 'buy', 2, 5000), ('19 Jan 10:10', 'claim', 0, 1, 10000, 10, 1), ('20 Jan 10:10', 'pay', 0, 30000),
      ('21 Jan 10:10', 'verdict', 0, 'for', 10000), ('21 Jan 11:00', 'state', 'D0.state', 'D0.credited', 'D0.marks', 'L.posted_balance', 'L.interest_sum'),
      ('27 Jan 00:00', 'state', 'L.posted_balance', 'L.interest_sum', 'L.grace'), ('27 Jan 10:10', 'pay', 1, 1000), ('27 Jan 14:10', 'back', 1, 1000, '27 Jan 10:10'),
      ('27 Jan 15:00', 'state', 'L.posted_balance', 'L.interest_sum', 'L.grace', 'P1.state'), ('2 Feb 12:00', 'state', 'L.posted_balance', 'L.grace')],
              {'27 Jan 00:00': 5000, '27 Jan 15:00': 5000, '2 Feb 12:00': 5000}, dict(D=1, DAYS=62, quiet=('9 Jan 12:00', '12 Jan 00:00')))

EX['PB29'] = ('A payment that comes back on the day of the claim, in a later step', '`R = 15`, `D = 1`, `DAYS = 100`.', '''
The purchases of PB22. 30,000 are paid on 20 January, in time. On the 26th at 10:10 the 30,000 of the first statement are claimed; the step of 11:00 takes the claim, finds the test met and nothing running, and sets it aside. At 12:10 the payment comes back, and the step of 13:00 takes it back. Its first open day is the 26th, so `returned_day` of the payment is the `opened_on` of the claim. The claim was there before the step, so the payment stood when it was taken; the test of the 24th fails now and had not; the claim is judged again (`PAY-201`) and loses `SET_ASIDE`, since the due day lies before it. The claim is denied on the 28th. 51,390 are owed on 2 February, 52,880 on 2 March and 54,519 on 2 April, as on the account to which the payment never came, where the claim finds the failed test itself. A rule that takes a payment as gone on its `returned_day` leaves the 30,000 set aside until 24 February and ends at 53,585, 934 cents below.
''', PB22 + [('20 Jan 10:10', 'pay', 0, 30000), ('26 Jan 10:10', 'claim', 0, 0, 30000, 1, 0), ('26 Jan 11:30', 'state', 'D0.marks', 'L.posted_balance', 'L.grace'),
            ('26 Jan 12:10', 'back', 0, 30000, '20 Jan 10:10'), ('26 Jan 13:30', 'state', 'D0.marks', 'L.posted_balance', 'L.interest_sum', 'L.grace', 'P0.credited_day', 'P0.returned_day'),
            ('28 Jan 10:10', 'verdict', 0, 'against', 30000)] + ENDS,
              {'26 Jan 11:30': 20000, '26 Jan 13:30': 50000, '2 Feb 12:00': 51390, '2 Mar 12:00': 52880, '2 Apr 12:00': 54519}, dict(D=1))

EX['H2'] = ('A payment that came back on the day of the claim, in an earlier step', '`R = 15`, `D = 1`, `DAYS = 100`.', '''
PB25, with the 1,000 of 5 January coming back on 6 February at 08:10. The step of 09:00 takes them back: without them January was not free, its 29 cents are added, and 50,970 are owed. The claim of 10:10 is taken by the step of 11:00 and finds interest running: `marks` 0. `returned_day` of the 1,000 is the `opened_on` of the claim, and the payment was gone when the claim was taken. When the 100,000 of February come back, the step is another one than that which took the 1,000 back, so they count as gone on their `returned_day`; the 100,000 came after the claim. The claim keeps what it found (`PAY-201`): 36,015 on 2 March, 37,131 on 2 April, as on the account to which neither payment came. A rule that takes a payment as still there on its `returned_day` judges the claim again and ends at 36,693, 438 cents below.
''', PB21 + [('5 Jan 10:10', 'pay', 2, 1000), ('26 Jan 10:10', 'pay', 0, 40000), ('28 Jan 10:10', 'buy', 1, 60000), ('6 Feb 08:10', 'back', 2, 1000, '5 Jan 10:10'),
            ('6 Feb 09:30', 'state', 'L.posted_balance', 'L.grace', 'P2.state', 'P2.returned_day'),
            ('6 Feb 10:10', 'claim', 0, 0, 30000, 1, 0), ('6 Feb 11:00', 'state', 'D0.marks', 'D0.opened_on', 'L.posted_balance'), ('25 Feb 10:10', 'pay', 1, 100000),
            ('26 Feb 10:10', 'verdict', 0, 'for', 15000), ('26 Feb 11:00', 'state', 'D0.state', 'D0.credited', 'L.posted_balance'),
            ('27 Feb 10:10', 'back', 1, 100000, '25 Feb 10:10'), ('27 Feb 11:00', 'state', 'D0.marks', 'L.posted_balance', 'L.interest_sum', 'L.grace'),
            ('2 Mar 12:00', 'state', 'L.posted_balance'), ('2 Apr 12:00', 'state', 'L.posted_balance')],
              {'6 Feb 11:00': 50970, '27 Feb 11:00': 35000, '2 Mar 12:00': 36015, '2 Apr 12:00': 37131}, dict(D=1))

LATE = '`R = 15`, `D = 1`, `DAYS = 100`. No TICK after 24 Jan 23:00 and before 25 Jan 11:00.'
EX['H10'] = ('A payment that one step credits and takes back never stood', LATE, '''
The purchases, the first payment and the late step of PB24: the claim of 25 January is taken by the step of 11:00, which closes the 24th behind it, and is set aside. At 11:40 half of it is found wrong. The statement asks for 15,000 that nothing covers, and the test stays failed. At 12:40 15,000 are paid, and at 12:50 they come back; the step of 13:00 credits them and takes them back. Seen from before the step the 15,000 would have covered the statement, so the test has another end by the step. But a payment that one step credits and takes back stood at no time: the claim keeps what it found (`PAY-201`), `marks` 1, and 35,805, 36,498 and 37,629 are owed on the three statement days, as on the account to which no payment came. A rule that counts every payment which the step takes back judges the claim by its day and ends at 38,111, 482 cents above.
''', PB22 + [('20 Jan 10:10', 'pay', 0, 30000), ('22 Jan 10:10', 'back', 0, 30000, '20 Jan 10:10'), ('25 Jan 10:10', 'claim', 0, 0, 30000, 1, 0),
            ('25 Jan 11:30', 'state', 'D0.marks', 'L.posted_balance', 'L.grace'), ('25 Jan 11:40', 'verdict', 0, 'for', 15000), ('25 Jan 12:30', 'state', 'D0.state', 'D0.credited', 'D0.marks', 'L.posted_balance'),
            ('25 Jan 12:40', 'pay', 1, 15000), ('25 Jan 12:50', 'back', 1, 15000, '25 Jan 12:40'),
            ('25 Jan 13:30', 'state', 'D0.marks', 'L.posted_balance', 'L.grace', 'P1.state', 'P1.credited_day', 'P1.returned_day')] + ENDS,
              {'25 Jan 13:30': 35000, '2 Feb 12:00': 35805, '2 Mar 12:00': 36498, '2 Apr 12:00': 37629}, dict(D=1, quiet=('24 Jan 23:00', '25 Jan 11:00')))

EX['PB30'] = ('A payment of the day of the claim that a later step credited, after a late step', LATE, '''
**A limit, with its price** (`payments-design.md` §19, item 7). PB24, but the 15,000 are paid on 25 January at 12:10, two hours after the claim, and credited by the step of 13:00. Its first open day is the 25th: `credited_day` of the payment is the `opened_on` of the claim, as in PB26, where the payment was there when the claim was taken. Here it was not. The days do not tell the two apart, and the payment counts as having stood. When it comes back on the 30th and the test of the 24th fails again, the claim is judged by its day (`PAY-201`) and taken to have found interest running: `marks` 0, and 38,111 are owed on 2 April. The account to which neither payment came keeps `marks` at 1 and ends at 37,629. **482 cents against the cardholder.** It needs a step that takes a claim and closes the due day behind it, a payment that a later step of the same day credits, and its return.
''', PB22 + [('20 Jan 10:10', 'pay', 0, 30000), ('22 Jan 10:10', 'back', 0, 30000, '20 Jan 10:10'), ('25 Jan 10:10', 'claim', 0, 0, 30000, 1, 0),
            ('25 Jan 11:30', 'state', 'D0.marks', 'D0.opened_on', 'L.posted_balance'), ('25 Jan 12:10', 'pay', 1, 15000), ('25 Jan 13:30', 'state', 'P1.state', 'P1.credited_day', 'L.posted_balance'),
            ('28 Jan 10:10', 'verdict', 0, 'for', 15000), ('28 Jan 11:00', 'state', 'D0.state', 'D0.credited', 'D0.marks', 'L.posted_balance'),
            ('30 Jan 10:10', 'back', 1, 15000, '25 Jan 12:10'), ('30 Jan 11:00', 'state', 'D0.marks', 'L.posted_balance', 'L.grace')] + ENDS,
              {'30 Jan 11:00': 35000, '2 Feb 12:00': 35925, '2 Mar 12:00': 36966, '2 Apr 12:00': 38111}, dict(D=1, quiet=('24 Jan 23:00', '25 Jan 11:00')))


WRITTEN = ('PB24', 'PB25', 'PB27', 'PB28', 'PB29', 'PB30')     # H2, H10 and F144 are worked in HAND.md and played here, and are in no page


def section(name):
    title, run, text, rows, want, par = EX[name]
    return '### %s. %s\n\nRun: %s\n%s\n%s\n' % (name, title, run, text, '\n'.join(table(rows, want, **par)))


if __name__ == '__main__':
    made = {name: section(name) for name in (EX if sys.argv[2:] != ['write'] else WRITTEN)}
    if sys.argv[2:] != ['write']:
        print('\n'.join(made.values()))
        sys.exit()
    s = open(PAGE, encoding='utf-8').read()
    cut = lambda name, nxt: (s.index('### %s. ' % name), s.index(nxt))
    a, b = cut('PB24', '### PB25. ')
    s = s[:a] + made['PB24'] + '\n' + s[b:]
    a, b = cut('PB25', '### PB26. ')
    s = s[:a] + made['PB25'] + '\n' + s[b:]
    end = s.index('## An offer beside refunds, estimates and a silent issuer')
    assert '### PB27. ' not in s
    s = s[:end] + '\n'.join(made[k] for k in WRITTEN[2:]) + '\n' + s[end:]
    open(PAGE, 'w', encoding='utf-8').write(s)
    print('written', PAGE)
