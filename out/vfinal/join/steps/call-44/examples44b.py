"""Call 44: the examples PB26 and PB27 (the plants N5 and N8).  python3 examples44b.py TREE COUNT_BEFORE    after examples44.py"""
import sys
ROOT, BEFORE = sys.argv[1], int(sys.argv[2])
D = ROOT + '/docs/intent/gym/card-year/'
def edit(path, *pairs):
    s = open(path, encoding='utf-8').read()
    for old, new in pairs:
        assert s.count(old) == 1, (path, s.count(old), old[:90])
        s = s.replace(old, new)
    open(path, 'w', encoding='utf-8').write(s)
PB = '''
### PB26. A claim of the day on which the payment was credited is judged again

Run: `R = 15`, `D = 2`, `DAYS = 100`.

Nothing is paid by 24 January, and the test fails. On the 26th the 30,000 of the first statement are claimed while interest runs, and half of them are found wrong. On the 27th 15,000 are paid. They cover what the credit has left of the statement, so the test no longer counts as failed, and two hours later the 20,000 of the second purchase are claimed while nothing runs: `marks` is 1. On the 30th the payment comes back and the test fails again. The claim of the 26th is older than the payment and keeps its `marks`. The claim of the 27th is of the day on which the payment was credited, not before it: it is judged again (`PAY-201`), and since the test failed and the due day lies before the claim, its `marks` becomes 0, as on the account to which the payment never came. Nothing is set aside, and 38,111 are owed on 2 April. A program that lets a claim of the payment's own day keep what it found leaves 20,000 out of the days.

| When | Record | Outcome |
|---|---|---|
| 31 Dec 23:00 | `ACCOUNT_OPEN` account 0, limit 200,000, cycle day 1, rate 3,650 | dropped |
| 1 Jan 10:10 | request: account 0, request 0, 30,000 | **emitted** |
| 1 Jan 10:20 | `CLEARING` account 0, request 0, 30,000, part 0, `more` 0 | dropped |
| 10 Jan 10:10 | request: account 0, request 1, 20,000 | **emitted** |
| 10 Jan 10:20 | `CLEARING` account 0, request 1, 20,000, part 0, `more` 0 | dropped |
| 26 Jan 10:10 | `DISPUTE_CLAIM` account 0, dispute 0 about request 0, 30,000, posted on 1 January, statement 0 | dropped |
| 26 Jan 12:10 | `DISPUTE_VERDICT` account 0, dispute 0, for the cardholder, 15,000 | dropped |
| **26 Jan 13:00** | **state** | DISPUTE 21: `state` 3, `credited` 15,000, `marks` 0; LEDGER 3: `posted_balance` 35,000, `grace` 2 |
| 27 Jan 10:10 | `PAYMENT` account 0, payment 0, 15,000 | dropped |
| 27 Jan 12:10 | `DISPUTE_CLAIM` account 0, dispute 1 about request 1, 20,000, posted on 10 January, statement 1 | dropped |
| **27 Jan 13:00** | **state** | DISPUTE 22: `marks` 1; LEDGER 3: `posted_balance` 20,000, `grace` 0 |
| 30 Jan 10:10 | `PAYMENT_RETURN` account 0, payment 0, 15,000 of 27 Jan 10:10 | dropped |
| **30 Jan 11:00** | **state** | DISPUTE 21: `marks` 0; DISPUTE 22: `marks` 0; LEDGER 3: `posted_balance` 35,000, `grace` 2 |
| 31 Jan 10:10 | `DISPUTE_VERDICT` account 0, dispute 1, against the cardholder, 20,000 | dropped |
| **2 Feb 12:00** | **state** | LEDGER 3: `posted_balance` 35,925 |
| **2 Mar 12:00** | **state** | LEDGER 3: `posted_balance` 36,966 |
| **2 Apr 12:00** | **state** | LEDGER 3: `posted_balance` 38,111 |

### PB27. An open claim from before the payment keeps what it found

Run: `R = 15`, `D = 2`, `DAYS = 100`.

PB21 with a second claim: on 6 February 20,000 of the purchase of 28 January are claimed as well, and that claim stays open. Interest is running, so it is not set aside either. When the 100,000 come back on 27 February, both claims are older than the payment, and neither is judged again (`PAY-201`): every figure is PB21's. A program that judges an open claim again whenever it was opened finds the cycle free at the start and sets the 20,000 aside.

| When | Record | Outcome |
|---|---|---|
| 31 Dec 23:00 | `ACCOUNT_OPEN` account 0, limit 200,000, cycle day 1, rate 3,650 | dropped |
| 1 Jan 10:10 | request: account 0, request 0, 30,000 | **emitted** |
| 1 Jan 10:20 | `CLEARING` account 0, request 0, 30,000, part 0, `more` 0 | dropped |
| 26 Jan 10:10 | `PAYMENT` account 0, payment 0, 40,000 | dropped |
| 28 Jan 10:10 | request: account 0, request 1, 60,000 | **emitted** |
| 28 Jan 10:20 | `CLEARING` account 0, request 1, 60,000, part 0, `more` 0 | dropped |
| 6 Feb 10:10 | `DISPUTE_CLAIM` account 0, dispute 0 about request 0, 30,000, posted on 1 January, statement 0 | dropped |
| 6 Feb 10:20 | `DISPUTE_CLAIM` account 0, dispute 1 about request 1, 20,000, posted on 28 January, statement 1 | dropped |
| **6 Feb 11:00** | **state** | DISPUTE 21: `marks` 0, `disputed` 30,000; DISPUTE 22: `marks` 0, `disputed` 20,000; LEDGER 3: `posted_balance` 50,970 |
| 25 Feb 10:10 | `PAYMENT` account 0, payment 1, 100,000 | dropped |
| 26 Feb 10:10 | `DISPUTE_VERDICT` account 0, dispute 0, for the cardholder, 15,000 | dropped |
| **26 Feb 11:00** | **state** | DISPUTE 21: `state` 3, `credited` 15,000, `interest_credited` 970; LEDGER 3: `posted_balance` −65,000 |
| 27 Feb 10:10 | `PAYMENT_RETURN` account 0, payment 1, 100,000 of 25 Feb 10:10 | dropped |
| **27 Feb 11:00** | **state** | DISPUTE 21: `marks` 0; DISPUTE 22: `marks` 0; LEDGER 3: `posted_balance` 35,000, `interest_sum` 875,000, `grace` 2 |
| **2 Mar 12:00** | **state** | LEDGER 3: `posted_balance` 36,015 |
| **2 Apr 12:00** | **state** | LEDGER 3: `posted_balance` 37,131 |

## An offer beside refunds, estimates and a silent issuer
'''
edit(D + 'rules/versions-together-examples.md',
     ('| PB1 to PB25 | payments', '| PB1 to PB27 | payments'),
     ('CD1 to CD31, PB1 to PB25, RO1 to RO9', 'CD1 to CD31, PB1 to PB27, RO1 to RO9'),
     ('\n\n## An offer beside refunds, estimates and a silent issuer\n', '\n' + PB))
edit(D + 'proof/proof-specs.md', ('CD1 to CD31, PB1 to PB25 or RO1 to RO9', 'CD1 to CD31, PB1 to PB27 or RO1 to RO9'))
edit(D + 'proof/proof-design.md', ('CD1 to CD31, PB1 to PB25 and RO1 to RO9', 'CD1 to CD31, PB1 to PB27 and RO1 to RO9'))
edit(ROOT + '/gym/card-year/third-model/joined/joined_rows.py', ('assert len(out) == %d, sorted(out)' % BEFORE, 'assert len(out) == %d, sorted(out)' % (BEFORE + 2)))
print('ok')
