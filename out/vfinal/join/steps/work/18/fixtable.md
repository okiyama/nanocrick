| What | Script | Result |
|---|---|---|
| Examples of every page and every later version on both joined models; the 79 cases by hand | `joined_check.py examples`, `cases`, `later`; `joined_rows.py`; `joined_hand.py` | exit 0 |
| 14 folders' streams on both joined models and their own | `joined_check.py compare` | exit 0 |
| Payouts and take-backs, 200 streams each at 14, 15, 17, 20 and 21: 0 wrong | `joined_payouts.py` | exit 0 |
| The same records without the returned payments, 200 streams at 15: 0 wrong, and 1 left out (item 1) | `joined_payouts.py without` | exit 0 |
| Offers beside refunds, 200 streams each at 16 and 21 | `joined_rate.py runs`, `lane` | exit 0 |
| Folder of 11: examples, 200 streams | `disputes_check.py`, `disputes_refunds.py` | exit 0 |
| Folder of 14: examples, 200 streams, vectors | `credit_check.py` | exit 0 |
| Folder of 15: examples, planted images, 200 streams, vectors | `pay_check.py` | exit 0 |
| Folder of 15: 53 of 60 misreadings are noticed, the same seven are not as at step 16 | `pay_check.py misreadings` | exit 1 |
| Vectors of the joined models | `joined_vectors.py check` | exit 0 |
| The documents: numbers, lines, facts | the `_prose` and `_docs` scripts of ten folders | exit 0 |
