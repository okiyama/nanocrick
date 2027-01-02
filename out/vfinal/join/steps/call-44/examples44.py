"""Call 44: the examples CD31 and PB22 to PB25 of versions-together-examples.md, and the places that name the ranges.
python3 examples44.py TREE [COUNT_BEFORE]     applies once to a tree; each edit exactly once.  COUNT_BEFORE: the number of examples
that joined_rows.py asserts before (114 on the head of call 43).  The values are those of HAND.md."""
import sys
ROOT = sys.argv[1]
BEFORE = int(sys.argv[2]) if len(sys.argv) > 2 else 114
D = ROOT + '/docs/intent/gym/card-year/'


def edit(path, *pairs):
    s = open(path, encoding='utf-8').read()
    for old, new in pairs:
        assert s.count(old) == 1, (path, s.count(old), old[:90])
        s = s.replace(old, new)
    open(path, 'w', encoding='utf-8').write(s)


HEAD = '| When | Record | Outcome |\n|---|---|---|\n'
OPEN15 = HEAD + '| 31 Dec 23:00 | `ACCOUNT_OPEN` account 0, limit 200,000, cycle day 1, rate 3,650 | dropped |\n'
BUY = '| %s:10 | request: account 0, request %d, %s | **emitted** |\n| %s:20 | `CLEARING` account 0, request %d, %s, part 0, `more` 0 | dropped |\n'
PAY = '| %s | `PAYMENT` account 0, payment %d, %s | dropped |\n'
BACK = '| %s | `PAYMENT_RETURN` account 0, payment %d, %s of %s | dropped |\n'
CLAIM = '| %s | `DISPUTE_CLAIM` account 0, dispute %d about request 0, %s, posted on 1 January, statement 0%s | dropped |\n'
WON = '| %s | `DISPUTE_VERDICT` account 0, dispute %d, for the cardholder, %s | dropped |\n'
STATE = '| **%s** | **state** | %s |\n'
two = BUY % ('1 Jan 10', 0, '30,000', '1 Jan 10', 0, '30,000') + BUY % ('10 Jan 10', 1, '20,000', '10 Jan 10', 1, '20,000')
ends = lambda a, b, c: STATE % ('2 Feb 12:00', 'LEDGER 3: `posted_balance` %s' % a) + STATE % ('2 Mar 12:00', 'LEDGER 3: `posted_balance` %s' % b) + STATE % ('2 Apr 12:00', 'LEDGER 3: `posted_balance` %s' % c)

PB22 = '''### PB22. Two payments come back in two steps

Run: `R = 15`, `D = 1`, `DAYS = 100`.

30,000 and 20,000 are bought on 1 and 10 January. The 30,000 of the first statement are paid on the 20th, in time, and claimed on the 26th, while nothing runs: `marks` is 1. 15,000 more are paid on the 27th, and on the 28th half of the claim is found wrong. On the 29th the payment of the 20th comes back. Nothing stands for the statement by its due day now, but it asks for 15,000 less than it did, and the 15,000 that were paid late cover that (`PAY-197`): the test of the 24th fails neither before nor after, and the claim keeps what it found. On the 30th the 15,000 come back too, and the test fails. The claim of the 26th is older than this payment. It is judged again all the same, because the earliest credit among all payments that have come back by now is that of the 20th (`PAY-201`): the test failed and the due day lies before the claim, so `marks` becomes 0 and the 15,000 that stay owed of the claim are in the days. `15,000 × 23 + 20,000 × 15 + 35,000 × 8 = 925,000` cent-days in the first cycle, then 35,925 on 29 days and 36,966 on 31: 38,111 are owed on 2 April, as on the account to which neither payment came, and as where both come back in one step (PB23). A program that looks only at the payments of the step keeps `marks` at 1 and ends at 37,644: 467 cents that depend on how the returns fall into steps.

''' + OPEN15 + two + PAY % ('20 Jan 10:10', 0, '30,000') + CLAIM % ('26 Jan 10:10', 0, '30,000', '') \
    + STATE % ('26 Jan 11:00', 'DISPUTE 21: `marks` 1; LEDGER 3: `posted_balance` 20,000, `grace` 0') + PAY % ('27 Jan 10:10', 1, '15,000') + WON % ('28 Jan 10:10', 0, '15,000') \
    + STATE % ('28 Jan 11:00', 'DISPUTE 21: `state` 3, `credited` 15,000; LEDGER 3: `posted_balance` −10,000') + BACK % ('29 Jan 10:10', 0, '30,000', '20 Jan 10:10') \
    + STATE % ('29 Jan 11:00', 'DISPUTE 21: `marks` 1; LEDGER 3: `posted_balance` 20,000, `grace` 0') + BACK % ('30 Jan 10:10', 1, '15,000', '27 Jan 10:10') \
    + STATE % ('30 Jan 11:00', 'DISPUTE 21: `marks` 0; LEDGER 3: `posted_balance` 35,000, `interest_sum` 820,000, `grace` 2') + ends('35,925', '36,966', '38,111')

PB23 = '''
### PB23. The same two payments come back in one step

Run: `R = 15`, `D = 1`, `DAYS = 100`.

PB22, but both payments come back on 29 January. The test of the 24th fails after the step and had not failed before it, and the earliest credit of the group is that of the 20th, before the claim: `marks` becomes 0 in that step (`PAY-201`). Every figure from then on is that of PB22 after its second return, and of the account to which neither payment came (`PAY-213`). A program that takes the payment credited last to say from when claims are judged again keeps `marks` at 1 and ends at 37,644.

''' + OPEN15 + two + PAY % ('20 Jan 10:10', 0, '30,000') + CLAIM % ('26 Jan 10:10', 0, '30,000', '') \
    + STATE % ('26 Jan 11:00', 'DISPUTE 21: `marks` 1; LEDGER 3: `posted_balance` 20,000, `grace` 0') + PAY % ('27 Jan 10:10', 1, '15,000') + WON % ('28 Jan 10:10', 0, '15,000') \
    + STATE % ('28 Jan 11:00', 'DISPUTE 21: `state` 3, `credited` 15,000; LEDGER 3: `posted_balance` −10,000') + BACK % ('29 Jan 10:10', 0, '30,000', '20 Jan 10:10') \
    + BACK % ('29 Jan 10:20', 1, '15,000', '27 Jan 10:10') \
    + STATE % ('29 Jan 11:00', 'DISPUTE 21: `marks` 0; LEDGER 3: `posted_balance` 35,000, `interest_sum` 785,000, `grace` 2') + ends('35,925', '36,966', '38,111')

PB24 = '''
### PB24. A payment that was back before the claim, and a late step

Run: `R = 15`, `D = 1`, `DAYS = 100`. No TICK after 24 Jan 23:00 and before 25 Jan 11:00.

**A limit, with its price** (`payments-design.md` §19, item 7). The purchases of PB22. The 30,000 are paid on 20 January, and the payment comes back on the 22nd, before the due day. The claim of the 25th is taken by a step that closes the 24th behind it, so it finds nothing running: `marks` is 1, as on the account to which no payment came. 15,000 are paid on the 27th, half of the claim is found wrong on the 28th, and the late 15,000 cover what the statement still asks for. On the 30th they come back and the test of the 24th fails again. No payment that has come back stood on the day of the claim, but the earliest credit among them, that of the 20th, is not after it, so the claim is judged again (`PAY-201`) and taken to have found interest running: `marks` 0. 38,111 are owed on 2 April. The account to which neither payment came keeps `marks` at 1 and the 15,000 out of the days from the claim to 24 February: `925,000 − 15,000 × 8 = 805,000` cent-days in the first cycle, 35,805 on 2 February, 36,498 on 2 March, 37,629 on 2 April. **482 cents against the cardholder.** With a step on every day the claim finds the failed test itself, and the two accounts are equal.

''' + OPEN15 + two + PAY % ('20 Jan 10:10', 0, '30,000') + BACK % ('22 Jan 10:10', 0, '30,000', '20 Jan 10:10') + CLAIM % ('25 Jan 10:10', 0, '30,000', '') \
    + STATE % ('25 Jan 11:30', 'DISPUTE 21: `marks` 1; LEDGER 3: `posted_balance` 50,000') + PAY % ('27 Jan 10:10', 1, '15,000') + WON % ('28 Jan 10:10', 0, '15,000') \
    + STATE % ('28 Jan 11:00', 'DISPUTE 21: `state` 3, `credited` 15,000, `marks` 1; LEDGER 3: `posted_balance` 20,000') + BACK % ('30 Jan 10:10', 1, '15,000', '27 Jan 10:10') \
    + STATE % ('30 Jan 11:00', 'DISPUTE 21: `marks` 0; LEDGER 3: `posted_balance` 35,000') + ends('35,925', '36,966', '38,111')

PB25 = '''
### PB25. PB21 after a payment that came back before the claim

Run: `R = 15`, `D = 1`, `DAYS = 100`.

**A limit, with its price** (`payments-design.md` §19, item 7). PB21, and 1,000 that are paid on 5 January and come back on the 7th. They change nothing of the account: they come and go before the first due day. But when the 100,000 come back on 27 February, the earliest credit among the payments that have come back is that of 5 January, and the claim of 6 February is not older than it. So the claim is judged again (`PAY-201`), finds its cycle free at the start, since January's interest went back with the credit, and `marks` becomes 1: the 15,000 that stay owed of the claim are kept out of the six days after the due day of February and of the 23 days to the due day of March. 35,925 are owed on 2 March and 36,693 on 2 April, where PB21 and the account to which neither payment came owe 36,015 and 37,131. **438 cents against the issuer.**

''' + OPEN15 + BUY % ('1 Jan 10', 0, '30,000', '1 Jan 10', 0, '30,000') + PAY % ('5 Jan 10:10', 2, '1,000') + BACK % ('7 Jan 10:10', 2, '1,000', '5 Jan 10:10') \
    + PAY % ('26 Jan 10:10', 0, '40,000') + BUY % ('28 Jan 10', 1, '60,000', '28 Jan 10', 1, '60,000') + CLAIM % ('6 Feb 10:10', 0, '30,000', '') \
    + STATE % ('6 Feb 11:00', 'DISPUTE 21: `marks` 0, `disputed` 30,000; LEDGER 3: `posted_balance` 50,970') + PAY % ('25 Feb 10:10', 1, '100,000') + WON % ('26 Feb 10:10', 0, '15,000') \
    + STATE % ('26 Feb 11:00', 'DISPUTE 21: `state` 3, `credited` 15,000, `interest_credited` 970; LEDGER 3: `posted_balance` −65,000') + BACK % ('27 Feb 10:10', 1, '100,000', '25 Feb 10:10') \
    + STATE % ('27 Feb 11:00', 'DISPUTE 21: `marks` 1; LEDGER 3: `posted_balance` 35,000') \
    + STATE % ('2 Mar 12:00', 'LEDGER 3: `posted_balance` 35,925') + STATE % ('2 Apr 12:00', 'LEDGER 3: `posted_balance` 36,693')

CD31 = '''### CD31. A refund that cost a dispute more than its own amount is taken back

Run: `R = 14`, `F = 2`, `D = 2`.

**A limit, with its price** (`credit-balance-design.md` §17, item 13). 200,000 are posted, and two claims of 100,000 each are open. A refund of 50,000 lowers neither, since each alone is still covered by the 150,000 that are left. The first claim is won on 3 January and credits 100,000. A refund of 10,000 comes that afternoon: 40,000 are left, so the `refunded` of the second claim is 60,000. On the 4th 200,000 more are posted, the second claim is won and credits 40,000, and a later step takes the refund of 10,000 back. The play again gives the second claim its 100,000, as on the account to which that refund never came: 60,000 are missing. What stays is at most what the refund takes off (`PAYOUT-143`): `stays` is 10,000, and the take-back puts nothing on. 200,000 are owed, where the account without the refund owes 150,000. **50,000 against the cardholder.** With a refund of one cent in place of the 10,000, `refunded` is 50,001, the claim credits 49,999, one cent stays, and the same 200,000 are owed.

''' + HEAD + '''| 31 Dec 23:00 | `ACCOUNT_OPEN` account 0, limit 2,000,000, cycle day 15 | dropped |
| 1 Jan 10:10 | request: account 0, request 0, 400,000 | **emitted** |
| 1 Jan 10:20 | `CLEARING` account 0, request 0, 200,000, part 0, `more` 1 | dropped |
''' + CLAIM % ('2 Jan 10:10', 0, '100,000', '') + CLAIM % ('2 Jan 10:20', 1, '100,000', ', reason 1') + '''| 2 Jan 16:10 | `REFUND` account 0, refund 0 of request 0, 50,000 | dropped |
''' + STATE % ('2 Jan 17:00', 'REFUND 15: `posted_then` 200,000; DISPUTE 19: `refunded` 0; DISPUTE 20: `refunded` 0; LEDGER 3: `posted_balance` 150,000') + WON % ('3 Jan 10:10', 0, '100,000') \
    + STATE % ('3 Jan 11:00', 'DISPUTE 19: `state` 2, `credited` 100,000; LEDGER 3: `posted_balance` 50,000') + '''| 3 Jan 16:10 | `REFUND` account 0, refund 1 of request 0, 10,000 | dropped |
''' + STATE % ('3 Jan 17:00', 'DISPUTE 20: `refunded` 60,000; LEDGER 3: `posted_balance` 40,000') + '''| 4 Jan 10:10 | `CLEARING` account 0, request 0, 200,000, part 1, `more` 0 | dropped |
''' + WON % ('4 Jan 12:10', 1, '100,000') + STATE % ('4 Jan 13:00', 'DISPUTE 20: `state` 2, `credited` 40,000; LEDGER 3: `posted_balance` 200,000') + '''| 4 Jan 16:10 | `REFUND_TAKE_BACK` account 0, refund 1, 10,000, reason 2 | dropped |
''' + STATE % ('4 Jan 17:00', 'REFUND 16: `state` 2, `stays` 10,000; DISPUTE 20: `refunded` 60,000; LEDGER 3: `posted_balance` 200,000') + '''
## Payments that come back beside payouts, refunds and disputes
'''

page = D + 'rules/versions-together-examples.md'
edit(page,
     ('| CD1 to CD30 | payouts', '| CD1 to CD31 | payouts'),
     ('| PB1 to PB21 | payments', '| PB1 to PB25 | payments'),
     ('CD1 to CD30, PB1 to PB21, RO1 to RO9', 'CD1 to CD31, PB1 to PB25, RO1 to RO9'),
     ('\n## Payments that come back beside payouts, refunds and disputes\n', '\n' + CD31),
     ('\n## An offer beside refunds, estimates and a silent issuer\n', '\n' + PB22 + PB23 + PB24 + PB25 + '\n## An offer beside refunds, estimates and a silent issuer\n'))
edit(D + 'proof/proof-specs.md', ('CD1 to CD30, PB1 to PB21 or RO1 to RO9', 'CD1 to CD31, PB1 to PB25 or RO1 to RO9'))
edit(D + 'proof/proof-design.md', ('CD1 to CD30, PB1 to PB21 and RO1 to RO9', 'CD1 to CD31, PB1 to PB25 and RO1 to RO9'))
edit(ROOT + '/gym/card-year/third-model/joined/joined_rows.py', ('assert len(out) == %d, sorted(out)' % BEFORE, 'assert len(out) == %d, sorted(out)' % (BEFORE + 5)))
print('ok')
