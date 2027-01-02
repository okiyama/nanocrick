"""Call 43: the examples CD24 to CD30 and PB21 of versions-together-examples.md, and the places that name the ranges.
python3 examples.py <worktree>      applies to a tree on which text.py has run; each edit exactly once.
The values are those of HAND.md, written before a model played them."""
import sys
ROOT = sys.argv[1]
D = ROOT + '/docs/intent/gym/card-year/'
n = 0


def edit(path, *pairs):
    global n
    s = open(path, encoding='utf-8').read()
    for old, new in pairs:
        assert s.count(old) == 1, (path, s.count(old), old[:90])
        s = s.replace(old, new)
    open(path, 'w', encoding='utf-8').write(s)
    n += 1


OPEN = '| When | Record | Outcome |\n|---|---|---|\n| 31 Dec 23:00 | `ACCOUNT_OPEN` account 0, limit %s, cycle day %s | dropped |\n'
ASK = '| %s | request: account 0, request %d, %s | **emitted** |\n'
PART = '| %s | `CLEARING` account 0, request %d, %s, part %d, `more` %d | dropped |\n'
REFUND = '| %s | `REFUND` account 0, refund %d of request 0, %s | dropped |\n'
CLAIM = '| %s | `DISPUTE_CLAIM` account 0, dispute %d about request 0, %s, posted on 1 January, statement 0%s | dropped |\n'
BACK = '| %s | `REFUND_TAKE_BACK` account 0, refund %d, %s, reason 2 | dropped |\n'
WON = '| %s | `DISPUTE_VERDICT` account 0, dispute %d, for the cardholder, %s | dropped |\n'
STATE = '| **%s** | **state** | %s |\n'


def one_day(first, second):
    return (OPEN % ('2,000,000', 15) + ASK % ('1 Jan 10:10', 0, '300,000') + PART % ('1 Jan 10:20', 0, '200,000', 0, 1)
            + REFUND % ('5 Jan 02:10', first, '100,000') + CLAIM % ('5 Jan 05:10', 0, '100,000', '') + REFUND % ('5 Jan 07:10', second, '100,000')
            + REFUND % ('5 Jan 09:10', 2, '10,000')
            + STATE % ('5 Jan 10:00', 'DISPUTE 21: `disputed` 100,000, `refunded` 100,000; LEDGER 3: `posted_balance` −10,000')
            + BACK % ('6 Jan 10:10', 2, '10,000')
            + STATE % ('6 Jan 11:00', 'REFUND 17: `state` 2, `stays` 0; DISPUTE 21: `refunded` 100,000; LEDGER 3: `posted_balance` 0')
            + PART % ('7 Jan 10:10', 0, '100,000', 1, 0) + WON % ('8 Jan 10:10', 0, '100,000')
            + STATE % ('8 Jan 11:00', 'DISPUTE 21: `state` 2, `credited` 0; LEDGER 3: `posted_balance` 100,000'))


CD = '''### CD24. Two refunds of one day whose numbers run against their times

Run: `R = 14`, `F = 3`, `D = 1`.

200,000 are posted. On 5 January a refund of 100,000 comes at 02:10 and has the number 1. At 05:10 100,000 are claimed. At 07:10 a refund of 100,000 comes with the number 0, and at 09:10 a third, of 10,000. The refund of 07:10 leaves nothing of the purchase and returns all that is in dispute: `refunded` is 100,000. The third refund is taken back on the 6th, and the purchase is played again without it. The two others are of one day and found 200,000 posted, so their stamps say which was first (`PAYOUT-146`): the one of 02:10, before the claim, which returns nothing of it (`PAYOUT-151`), and then the one of 07:10, which returns 100,000. `refunded` stays 100,000. 100,000 more are posted on the 7th. The claim is won on the 8th and credits nothing, and `300,000 − 200,000 = 100,000` are owed. A program that plays the two by their numbers has the refund of 07:10 first, which leaves 100,000, and then the one of 02:10, which came before the claim. It sets `refunded` to 0, credits 100,000 and ends at 0: money that the merchant had returned is given a second time.

''' + one_day(1, 0) + '''
### CD25. The same refunds, numbered as they came

Run: `R = 14`, `F = 3`, `D = 1`.

CD24 with the number 0 on the refund of 02:10 and the number 1 on the refund of 07:10. Every value is the same: where the stamps of two refunds differ, their numbers decide nothing when the purchase is played again.

''' + one_day(0, 1) + '''
### CD26. What the slots do not tell: two verdicts, and then more is posted

Run: `R = 14`, `F = 2`, `D = 2`.

**A limit, with its price** (`credit-balance-design.md` §17, item 11). CD23 without its third refund. 200,000 are posted, 150,000 and 50,000 of them are in dispute, and a refund of 100,000 stands. A second refund, of 200,000, comes on 5 January, and then both claims are won and credit nothing. On the 6th 100,000 more are posted, and the second refund is taken back. Without it 100,000 were left on the 5th: the first dispute had credited them and the second nothing, and `300,000 − 100,000 − 100,000 = 100,000` would be owed. But no slot holds what was posted when a dispute ended. `PAYOUT-152` takes the least of what is posted now and of the `posted_then` of the refunds of a later day, and there is none: it counts from 300,000. The first dispute has 100,000, and the second `300,000 − 100,000 − 100,000`, at most its 50,000. 150,000 stay of the refund, and 50,000 are owed: **50,000 for the cardholder, against the issuer**.

''' + (OPEN % ('2,000,000', 15) + ASK % ('1 Jan 10:10', 0, '300,000') + PART % ('1 Jan 10:20', 0, '200,000', 0, 1)
       + CLAIM % ('2 Jan 10:10', 0, '150,000', '') + CLAIM % ('2 Jan 10:20', 1, '50,000', ', reason 1') + REFUND % ('3 Jan 10:10', 0, '100,000')
       + REFUND % ('5 Jan 10:10', 1, '200,000') + WON % ('5 Jan 12:10', 0, '150,000') + WON % ('5 Jan 12:20', 1, '50,000')
       + STATE % ('5 Jan 13:00', 'DISPUTE 19: `credited` 0; DISPUTE 20: `credited` 0; LEDGER 3: `posted_balance` −100,000')
       + PART % ('6 Jan 09:10', 0, '100,000', 1, 0) + BACK % ('6 Jan 10:10', 1, '200,000')
       + STATE % ('6 Jan 11:00', 'REFUND 16: `state` 2, `stays` 150,000; DISPUTE 19: `refunded` 150,000; DISPUTE 20: `refunded` 50,000; LEDGER 3: `posted_balance` 50,000')) + '''
### CD27. What the slots do not tell: a late step credits refunds and then lets a dispute lapse

Run: `R = 14`, `F = 2`, `D = 2`, `DAYS = 100`. No TICK after 15 Mar 12:30 and before 18 Mar 11:30.

**A limit, with its price** (`credit-balance-design.md` §17, item 11). 200,000 are posted. 50,000 of them, claimed on 3 January, lapse on 15 March, and 150,000, claimed on 1 February, stay in dispute. Refunds of 100,000 and of 50,000 come on 15 March, and no step runs until the 18th. That step credits both refunds, and 50,000 are left. Then it closes the 15th, and the first dispute lapses and credits them. Its `credited_on` is 15 March (`DISP-066`), and the `credited_day` of both refunds is the 18th (`REFUND-036`). The first refund is taken back. Without it the other refund had left 150,000 and returned nothing of the 150,000 in dispute. But by the days of the slots the lapse comes before the refund (`PAYOUT-146`): of 200,000, 50,000 are credited and 50,000 refunded, 100,000 are left, and `refunded` of the open dispute is 50,000. 100,000 more are posted on the 19th. The dispute is won on the 20th and credits 100,000 of its 150,000. 100,000 are owed, and 50,000 would be right: **50,000 against the cardholder**.

''' + (OPEN % ('2,000,000', 15) + ASK % ('1 Jan 10:10', 0, '300,000') + PART % ('1 Jan 10:20', 0, '200,000', 0, 1)
       + CLAIM % ('3 Jan 10:10', 0, '50,000', '') + CLAIM % ('1 Feb 10:10', 1, '150,000', ', reason 1')
       + REFUND % ('15 Mar 14:10', 0, '100,000') + REFUND % ('15 Mar 15:10', 1, '50,000')
       + STATE % ('18 Mar 12:00', 'DISPUTE 25: `state` 5, `credited` 50,000; DISPUTE 26: `refunded` 100,000; LEDGER 3: `posted_balance` 0')
       + BACK % ('18 Mar 13:10', 0, '100,000')
       + STATE % ('18 Mar 14:00', 'REFUND 21: `state` 2, `stays` 0; DISPUTE 26: `refunded` 50,000; LEDGER 3: `posted_balance` 100,000')
       + PART % ('19 Mar 10:10', 0, '100,000', 1, 0) + WON % ('20 Mar 10:10', 1, '150,000')
       + STATE % ('20 Mar 11:00', 'DISPUTE 26: `state` 2, `credited` 100,000; LEDGER 3: `posted_balance` 100,000')) + '''
### CD28. A claim that was cut while a refund stood stays cut

Run: `R = 14`, `F = 1`, `D = 2`.

**A limit, with its price** (`credit-balance-design.md` §17, item 7). 100,000 are bought, and 60,000 of them are refunded on 5 January. Two hours later the whole 100,000 are claimed. 40,000 are left, so `disputed` is 40,000 (`DISP-053`), and `claim_amount` keeps the 100,000. The refund is taken back on the 6th, and 100,000 are owed again. No line raises `disputed` (`DISP-131`). The claim is won on the 7th, for the whole 100,000, and credits 40,000. 60,000 are owed, where the account to which the refund never came owes nothing. A second claim about the same purchase and for the same reason is a duplicate (`DISP-049`). **60,000 against the cardholder.**

''' + (OPEN % ('2,000,000', 15) + ASK % ('1 Jan 10:10', 0, '100,000') + PART % ('1 Jan 10:20', 0, '100,000', 0, 0)
       + REFUND % ('5 Jan 10:10', 0, '60,000') + CLAIM % ('5 Jan 12:10', 0, '100,000', '')
       + STATE % ('5 Jan 13:00', 'DISPUTE 17: `claim_amount` 100,000, `disputed` 40,000; LEDGER 3: `posted_balance` 40,000')
       + BACK % ('6 Jan 10:10', 0, '60,000')
       + STATE % ('6 Jan 11:00', 'REFUND 15: `state` 2, `stays` 0; DISPUTE 17: `disputed` 40,000, `refunded` 0; LEDGER 3: `posted_balance` 100,000')
       + WON % ('7 Jan 10:10', 0, '100,000')
       + STATE % ('7 Jan 11:00', 'DISPUTE 17: `state` 2, `credited` 40,000; LEDGER 3: `posted_balance` 60,000')
       + CLAIM % ('8 Jan 10:10', 1, '100,000', '')
       + STATE % ('8 Jan 11:00', 'DISPUTE 18: `state` 9; LEDGER 3: `posted_balance` 60,000')) + '''
### CD29. What a dispute has had returned is the most that a refund returned, not what the last one did

Run: `R = 14`, `F = 3`, `D = 1`.

100,000 are posted and claimed. A refund of 100,000 returns all of it: `refunded` is 100,000. Then 200,000 more are posted, and two refunds of 10,000 come. Each finds 300,000 posted and leaves more than the claim. The last is taken back, and the purchase is played again. The first refund returned 100,000 of the dispute. The second by itself returns nothing, and a dispute has had returned the greatest of what the refunds returned (`PAYOUT-151`): `refunded` stays 100,000. The claim is won and credits nothing, and `300,000 − 100,000 − 10,000 = 190,000` are owed. A program in which the last refund says what is returned sets `refunded` to 0, credits 100,000 and ends at 90,000: money that the merchant had returned is given a second time.

''' + (OPEN % ('2,000,000', 15) + ASK % ('1 Jan 10:10', 0, '300,000') + PART % ('1 Jan 10:20', 0, '100,000', 0, 1)
       + CLAIM % ('2 Jan 10:10', 0, '100,000', '') + REFUND % ('3 Jan 10:10', 0, '100,000')
       + STATE % ('3 Jan 11:00', 'DISPUTE 21: `refunded` 100,000; LEDGER 3: `posted_balance` 0')
       + PART % ('4 Jan 10:10', 0, '200,000', 1, 0) + REFUND % ('5 Jan 10:10', 1, '10,000') + REFUND % ('6 Jan 10:10', 2, '10,000')
       + STATE % ('6 Jan 11:00', 'REFUND 16: `posted_then` 300,000; DISPUTE 21: `refunded` 100,000; LEDGER 3: `posted_balance` 180,000')
       + BACK % ('7 Jan 10:10', 2, '10,000')
       + STATE % ('7 Jan 11:00', 'REFUND 17: `state` 2, `stays` 0; DISPUTE 21: `refunded` 100,000; LEDGER 3: `posted_balance` 190,000')
       + WON % ('8 Jan 10:10', 0, '100,000')
       + STATE % ('8 Jan 11:00', 'DISPUTE 21: `state` 2, `credited` 0; LEDGER 3: `posted_balance` 190,000')) + '''
### CD30. The room for a take-back is compared with what it puts on

Run: `R = 14`, `F = 1`, `D = 1`.

The limit is 100,000. 60,000 are bought, and 30,000 of them are claimed. On 10 January the 60,000 are refunded, and 70,000 are bought elsewhere: 30,000 are left to buy with. The claim is won on the 11th and credits nothing, since the refund had returned it. Then the refund is taken back. Without it the dispute had credited its 30,000, so 30,000 stay (`PAYOUT-143`), and the take-back puts on `60,000 − 30,000 = 30,000`. That is what the room is compared with (`PAYOUT-104`). 30,000 fit: the take-back is accepted, and 100,000 are owed. A program that compares the room with the 60,000 which the refund took off refuses the take-back and ends at 70,000.

''' + (OPEN % ('100,000', 15) + ASK % ('1 Jan 10:10', 0, '60,000') + PART % ('1 Jan 10:20', 0, '60,000', 0, 0)
       + CLAIM % ('5 Jan 13:10', 0, '30,000', '') + REFUND % ('10 Jan 10:10', 0, '60,000')
       + STATE % ('10 Jan 11:00', 'DISPUTE 17: `refunded` 30,000; LEDGER 3: `posted_balance` 0')
       + ASK % ('10 Jan 14:10', 1, '70,000') + PART % ('10 Jan 14:20', 1, '70,000', 0, 0) + WON % ('11 Jan 10:10', 0, '30,000')
       + STATE % ('11 Jan 11:00', 'DISPUTE 17: `state` 2, `credited` 0; LEDGER 3: `posted_balance` 70,000')
       + BACK % ('11 Jan 11:10', 0, '60,000')
       + STATE % ('11 Jan 12:00', 'REFUND 15: `state` 2, `stays` 30,000; DISPUTE 17: `refunded` 30,000; LEDGER 3: `posted_balance` 100,000')) + '''
## Payments that come back beside payouts, refunds and disputes
'''

PB = '''### PB21. A claim from before the payment that came back keeps what it found

Run: `R = 15`, `D = 1`, `DAYS = 100`.

30,000 are bought on 1 January and not paid by the 24th, so interest runs: 970 cents by 1 February. 40,000 are paid on the 26th, and 60,000 are bought on the 28th. On 6 February the 30,000 are claimed. Interest is running, so nothing is set aside (`DISP-056`), and `marks` is 0. 100,000 are paid on 25 February, a day after the due day. On the 26th 15,000 of the claim are found wrong. The first statement then asks for 15,000, which the 40,000 of January cover: January's interest goes back, and the cycle of the claim no longer begins charged (`DISP-144`). On the 27th the 100,000 come back. The test of 24 February had not failed with them and fails without them, and a return judges the claims of such a cycle again, but only those that were opened on or after the day on which the earliest returned payment was credited (`PAY-201`). This claim is of 6 February and the payment of the 25th: what the claim found, it found without the payment. `marks` stays 0. The 35,000 that are owed bear interest on all 29 days of the cycle, `35,000 × 29 = 1,015,000` cent-days, and 36,015 are owed on 2 March and 37,131 on 2 April, as on the account to which the payment never came. A program that judges this claim again finds its cycle free at the start now, keeps the 15,000 out that stay owed of the claim, and ends at 36,693: 438 cents that nobody is owed.

| When | Record | Outcome |
|---|---|---|
| 31 Dec 23:00 | `ACCOUNT_OPEN` account 0, limit 200,000, cycle day 1, rate 3,650 | dropped |
| 1 Jan 10:10 | request: account 0, request 0, 30,000 | **emitted** |
| 1 Jan 10:20 | `CLEARING` account 0, request 0, 30,000, part 0, `more` 0 | dropped |
| 26 Jan 10:10 | `PAYMENT` account 0, payment 0, 40,000 | dropped |
| 28 Jan 10:10 | request: account 0, request 1, 60,000 | **emitted** |
| 28 Jan 10:20 | `CLEARING` account 0, request 1, 60,000, part 0, `more` 0 | dropped |
| 6 Feb 10:10 | `DISPUTE_CLAIM` account 0, dispute 0 about request 0, 30,000, posted on 1 January, statement 0 | dropped |
| **6 Feb 11:00** | **state** | DISPUTE 21: `marks` 0, `disputed` 30,000; LEDGER 3: `posted_balance` 50,970 |
| 25 Feb 10:10 | `PAYMENT` account 0, payment 1, 100,000 | dropped |
| 26 Feb 10:10 | `DISPUTE_VERDICT` account 0, dispute 0, for the cardholder, 15,000 | dropped |
| **26 Feb 11:00** | **state** | DISPUTE 21: `state` 3, `credited` 15,000, `interest_credited` 970; LEDGER 3: `posted_balance` −65,000 |
| 27 Feb 10:10 | `PAYMENT_RETURN` account 0, payment 1, 100,000 of 25 Feb 10:10 | dropped |
| **27 Feb 11:00** | **state** | DISPUTE 21: `marks` 0; LEDGER 3: `posted_balance` 35,000, `interest_sum` 875,000, `grace` 2 |
| **2 Mar 12:00** | **state** | LEDGER 3: `posted_balance` 36,015 |
| **2 Apr 12:00** | **state** | LEDGER 3: `posted_balance` 37,131 |

## An offer beside refunds, estimates and a silent issuer
'''

page = D + 'rules/versions-together-examples.md'
edit(page,
     ('| CD1 to CD23 | payouts', '| CD1 to CD30 | payouts'),
     ('| PB1 to PB20 | payments', '| PB1 to PB21 | payments'),
     ('CD1 to CD23, PB1 to PB20, RO1 to RO9, OA1 to OA7 and BQ1 to BQ8 have `N = 4`', 'CD1 to CD30, PB1 to PB21, RO1 to RO9, OA1 to OA7 and BQ1 to BQ8 have `N = 4`'),
     ('\n## Payments that come back beside payouts, refunds and disputes\n', '\n' + CD),
     ('\n## An offer beside refunds, estimates and a silent issuer\n', '\n' + PB))
edit(D + 'proof/proof-specs.md', ('X5, CD1 to CD23, PB1 to PB20 or RO1 to RO9 of `../rules/versions-together-examples.md`', 'X5, CD1 to CD30, PB1 to PB21 or RO1 to RO9 of `../rules/versions-together-examples.md`'))
edit(D + 'proof/proof-design.md', ('X5, CD1 to CD23, PB1 to PB20 and RO1 to RO9 are run from that version on', 'X5, CD1 to CD30, PB1 to PB21 and RO1 to RO9 are run from that version on'))
edit(ROOT + '/gym/card-year/third-model/joined/joined_rows.py', ('assert len(out) == 106, sorted(out)', 'assert len(out) == 114, sorted(out)'))
print(n, 'files')
