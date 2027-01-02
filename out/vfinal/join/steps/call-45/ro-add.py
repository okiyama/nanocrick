import sys
root=sys.argv[1]
p=root+'/docs/intent/gym/card-year/rules/versions-together-examples.md'; t=open(p,encoding='utf-8').read()
H='''| When | Record | Outcome |
|---|---|---|
| 31 Dec 23:00 | `ACCOUNT_OPEN` account 0, limit 1,000,000, cycle day 1, rate 3,650 | dropped |
| 1 Jan 10:10 | `RATE_OFFER` account 0, promotional at 730, least 10,000, window 1, further 6 | dropped |
| 10 Jan 10:10 | request: account 0, request 0, 9,000 | **emitted** |
| 10 Jan 10:20 | `CLEARING` account 0, request 0, 9,000, part 0, `more` 0 | dropped |
| 12 Jan 10:10 | request: account 0, request 1, 60,000 | **emitted** |
| 12 Jan 10:20 | `CLEARING` account 0, request 1, 60,000, part 0, `more` 0 | dropped |
'''
new='''### RO10. A refund in the cycle of its purchase, beside a purchase at the standard rate

Run: `R = 16`, `OFFERS = 1`, `F = 1`, `DAYS = 61`.

RO4 with 9,000 on the standard balance. The 20,000 are a new part and come off the balance to which their purchase belongs (`OFFER-124`): 40,000 of the offer and 9,000 of the standard balance stay. A program that takes a new part off the standard balance first leaves 49,000 on the offer balance and nothing beside it.

'''+H+'''| 15 Jan 10:10 | `REFUND` account 0, refund 0 of request 1, 20,000 | dropped |
| **15 Jan 11:00** | **state** | REFUND 19: `new_part` 20,000; LEDGER 3: `posted_balance` 49,000; OFFER 211: `offer_balance` 40,000, `offer_purchases` 60,000 |
| **2 Feb 00:00** | **state** | STATEMENT 6: `new_balance` 49,000; OFFER_STATEMENT 214: `offer_balance` 40,000, `offer_purchases` 60,000, `offer_paid` 20,000 |

### RO11. A refund that comes before the charge of its purchase

Run: `R = 16`, `OFFERS = 1`, `F = 1`, `DAYS = 61`.

The refund of 5 February names an approval that nothing is posted to (`REFUND-041`), so it is one of the standard balance (*Words* of `second-rate-specs.md`) and lowers the standard part of the statement from 9,000 to 5,000 (`OFFER-122`). It stays one when the charge comes the next day and the purchase belongs to the offer (`OFFER-040`). Of the 8,000 that are paid on the 10th the minimum of 2,500 goes to the offer part, 5,000 to the standard part and the last 500 to the offer part (`OFFER-046`). A program that looks only at the approval takes the refund from then on for one of the offer: it gives the standard part 5,500, and a credit of 500 stands beside an offer balance of 69,500.

'''+H+'''| 30 Jan 10:10 | request: account 0, request 2, 12,000 | **emitted** |
| 5 Feb 10:10 | `REFUND` account 0, refund 0 of request 2, 4,000 | dropped |
| **5 Feb 11:00** | **state** | REFUND 19: `marks` 2, `new_part` 0; LEDGER 3: `posted_balance` 65,000; OFFER 211: `offer_balance` 60,000 |
| 6 Feb 10:20 | `CLEARING` account 0, request 2, 12,000, part 0, `more` 0 | dropped |
| **6 Feb 11:00** | **state** | LEDGER 3: `posted_balance` 77,000; OFFER 211: `offer_balance` 72,000 |
| 10 Feb 10:10 | `PAYMENT` account 0, payment 0, 8,000 | dropped |
| **10 Feb 11:00** | **state** | LEDGER 3: `posted_balance` 69,000; OFFER 211: `offer_balance` 69,000 |

'''
k='## Accounts that open during the year'; assert t.count('\n'+k)==1
t=t.replace('\n'+k,'\n'+new+k); open(p,'w',encoding='utf-8').write(t)
q=root+'/gym/card-year/third-model/joined/joined_rows.py'; s=open(q).read(); assert s.count('len(out) == 125')==1; open(q,'w').write(s.replace('len(out) == 125','len(out) == 127'))
