# Call 42 on the joined line

One commit on `cc/line`, made from `6a00c67e`: **`7d935085`**. Documents, the two joined models, the two models of `credit-balance/`, and their checks. No Rust file. Not pushed.

**In short.** Every ruling of call 42 is carried out. The cause of the 7 of 438 is found, and with it questions 2 and 3 are cured together, without a new byte. What is left wrong there needs two steps within one day, two claims, and a later part of the purchase: 13 of 12,000 runs drawn for the purpose, and 0 of 12,000 with one step a day. Five limits now stand in the text with their figures and their price. Two of them nobody had seen before.

**Words.** A *return* is a payment that the cardholder's bank sends back. A *take-back* is the merchant withdrawing a refund. A *cent-day* is one cent owed for one day; at a rate of 3,650 (36.5%), 1,000 of them are 1 cent. Amounts are cents. Short ids stand for `NC-GYM-CARD-RULES-…`. CD, PB, RO, OA are examples of `docs/intent/gym/card-year/rules/versions-together-examples.md`. Seeds are those of the named script.

## 1. The rulings

| Ruling | Done | Where | Figures, right / before |
|---|---|---|---|
| Finding 1: a fee charged again counts once, from the day of the return | yes | `PAY-198`; `payments-design.md` §8.6; PB10 with a rate, PB15 | PB10: 52,000 / 104,000 cent-days, 52 cents against the cardholder. PB15: 62 cents for January, 76 before |
| Finding 2: no whole-balance test in a cycle that closed before the due day | yes | `PAY-197`; PB16 | 0 / 2,021 cents, against the cardholder |
| Finding 3: compare whether the test failed before and after | yes, both models; the line was right | PB17 | 663 / 491 cents, 172 against the issuer |
| Finding 8: the sentences about free bytes; no place for a return beside an offer | yes | `rules-design.md` §12 (twice), `disputes-design.md`, `stand-in-complete-design.md`, `credit-balance-design.md` §14.2, `second-rate-design.md` §12 | none |
| Finding 9: cycle 0 begins at the opening day | yes | `DISP-074`, `OPEN-033`; OA7 | 80,000 / 40,000 cent-days, 40 cents against the issuer |
| Question 1: `PAY-219` as a value | yes, in the ruling's wording | `PAY-219`, `PAY-213`; PB18; `joined_payouts.py without` | PB18: 1,110,000 with the return, 1,050,000 without: 60 cents, as ruled |
| Question 2: cure (b) | yes, in a stronger form (section 2) | `PAYOUT-140`, `-142`, `-143`, `-144`, `-146` to `-149`, new `-151`, `-152`; `-150` is gone; CD7, CD10, CD12 played again; CD14, CD15, CD18, CD23 | CD14, CD15: 50,000 owed / 100,000 |
| Question 3: (ii), tried | **cured**, no limit needed | `PAYOUT-143`, `-144`; CD16, CD17, CD19 | CD16: 50,000 / 100,000, against the cardholder. CD17: 0 / 100,000 in credit, against the issuer |
| Question 4: the limit of `OFFER-129` named, RO2's sentence put right | yes, not cured, as ruled | `second-rate-design.md` §17, item 10; RO9; RO2 | 11,500,000 / right 11,100,000: 400 cents against the cardholder |
| The check: new seeds, and what nobody judges is named | yes | section 4 | |

`6a00c67e` has been read; section 6.

## 2. The 7 of 438, and the cure

**Why they were wrong.** Three faults, all in working out one figure at a time.

1. Each of two claims was given a share of *everything* that is left of the purchase. Two claims that were both won could be given the same money twice. CD18: 200,000 in two halves of 100,000, refunds of 150,000 and 200,000, the second goes: 50,000 are left for both together; 100,000 were given.
2. "What is left without this refund" was formed as what is left now, but not below 0, plus the refund. Where the purchase has been returned more than once, that is too much by the surplus.
3. One number on the refund (`raised`) spoke for two claims.

**The rule now.** At a take-back the purchase is *played again* without that refund and without those that went before it: the refunds and verdicts in their order, each against what was posted to the purchase when the refund came (`posted_then`, REFUND `32..36`, in the place of `raised`). The result says for every claim what refunds have returned of it and what it would have credited. The difference to what was credited is `stays` (REFUND `36..40`), and it is now signed. Below 0 it is the `debit` of the refund that goes, which outlives it. That is the twin of question 3, so the two cures are one.

**Measured.** `dense.py`: one purchase, one or two claims, two or three refunds of which half go; the balance against the run without the refunds that went. "Not judged": a claim or a refund has another answer there, so the two runs cannot be compared.

| Model A | Seeds | 1 claim, 1 part | 1 claim, parts | 2 claims, 1 part | 2 claims, parts |
|---|---|---|---|---|---|
| before (`6a00c67e`) | 50000–50599 | 65 wrong | 46 | 49 | 54 |
| now, the same seeds | 50000–50599 | 0 | 0 | 0 | 3 |
| now, fresh, a step after every record | 110000–112999 | 0 of 3,000 | 0 of 3,000 | 0 of 3,000 | 13 of 3,000 |
| now, fresh, one step a day | 110000–112999 | 0 | 0 | 0 | 0 |
| now, fresh, at the commit | 130000–132999 | 0 of 3,000 | 0 of 3,000 | 0 of 3,000 | 11 of 3,000 |

I read all 13 record by record, and the three of the second row. Each is CD20: a verdict and a refund on one day, in two steps, with another claim open and a part posted later. All 13 are for the cardholder, and so are the 11 of the last row, which I have not read one by one. On an account that bears interest (`dense.py … charged`, seeds 135000–135799, 3,200 runs) it is 2, of the same kind by sign and size.

**Found by the fresh seeds on the way.** Seed 81636, one claim, was wrong by 100,000 *against the cardholder*: a claim made later on the day of a refund was taken to have been there before it. The stamps are in both slots, so `PAYOUT-151` goes by them. CD22 is the case. The fresh rows above were drawn after that correction.

## 3. Limits named in the text, with their price

| Limit | Example | Price | Found |
|---|---|---|---|
| A verdict and a refund of one day, in two steps, another claim open, more posted later (`credit-balance-design.md` §17, item 11) | CD20 | 50,000 against the issuer there; 100,000 in the worst drawn run | left over from the cure |
| `OFFER-129`, a refund as large as the offer, taken back a day later (`second-rate-design.md` §17, item 10) | RO9 | 400 against the cardholder | question 4 |
| A fee charged again and a statement cut before the return (`payments-design.md` §19, item 6) | two figures there | 70 cents against the cardholder (the whole-balance test fails on a fee that no statement shows); 4 cents for him | **new** |
| One late step takes a claim and closes the due day before it, and a payment that had met the test comes back (§19, item 7) | PB19 | 80 cents against the cardholder, 20 a day on 20,000; 713 in the worst drawn run | known in §8.6, **now with its price** |
| A claim that came before a credit that ended the interest, then a return (§19, item 7) | PB20 | 560 cents for the cardholder, 20 a day on 20,000 | **new** |

Each has its cure in the text, and none is cheap: the first needs a field of four bytes on REFUND, the fourth a bit in `DISPUTE.marks`. `PAY-213` names the last three as exceptions, or the line would be false.

## 4. The models compared

**How independent.** Model B was written from the text and not from A's patch. But one author wrote the text and both models, so a misreading of a ruling that I share with myself would not show. The examples are worked by hand.

**Both models, equal tables after every step, seeds nobody had used:**

| Script | Version: runs (first seed) | Differ |
|---|---|---|
| `joined_payouts.py`: payouts, take-backs, disputes, returns, with the invariants of money | 14: 1,000 (400000); 15: 1,500 (401000) and 1,000 (410000); 17: 600 (403000); 20: 500 (404000); 21: 600 (405000) | 0 of 5,200 |
| `feeab.py`: disputes and returns in every run, late fee 3,000 | 15: 1,000 (210000) and 1,000 (214000) | 0 of 2,000 |
| `again.py`: drawn so that a fee is charged again, which the other two never reach | 15: 1,500 (300000) and 1,500 (310000); 17: 500 (302000); 21: 500 (303000) and 700 (312000) | 0 of 4,700 |
| `dense.py` | 14: 12,000 (130000); 15: 3,200 (135000) | 0 of 15,200 |

Before the last corrections to the models the same scripts ran on other fresh seeds: 1,500 from 40000, 3,900 from 100000, 3,000 from 210000, 12,000 and 2,000 from 80000, 12,000 and 2,000 from 110000. They brought the first two of the disagreements below.

**Disagreements, all of them:**

| Seed | What | Cause | Settled by |
|---|---|---|---|
| `joined_payouts.py` 40075, version 15 | 50 cents of interest at a verdict | Old error of **model A**: on a day before a missed due day on which a refund stood that was taken back, it bounded the credit by the whole purchase and not by what the statement had of it | `DISP-163`; new example CD21 |
| `feeab.py` 210325, version 15, fee 3,000 | 3 cents in a free cycle | Old error of **model B**: a refund that was taken back bounded days after it had gone | `PAYOUT-138`. No example; it needs a claim that names the wrong statement |
| `joined_payouts.py` 405207, version 21 | Both models agree; the check of V2 fails by 2,000 cents | Error of the **text** and the check: a fee charged again stands on no statement and on no `late_fee`, so V2, V3, V4 and VC9 called a right table wrong. Older than this commit: `6a00c67e` fails on the same seed | `PAY-086`, `-087`, `-088`, `PAYOUT-089` name it; `again.py` now checks the invariants too |
| CD19, before any run | 60,000 | My first model B gave a `debit` only where a dispute had credited, not where something stays | `PAYOUT-144` |

**Returned payments against the same account without them** (`joined_payouts.py without`, model A):

| Seeds | Fee | Runs | No limit explains it | `PAY-219` gives another sum | PB19, PB20 | Another answer, *not judged* | Other late fees, *not judged* |
|---|---|---|---|---|---|---|---|
| 200000–202999 | 0 | 3,000 | 0 | 5 | 2 | 10 | |
| 220000–222999 | 0 | 3,000 | 0 | 4 | 3 | 17 | |
| 230000–232999, drawn after the last change | 0 | 3,000 | 0 | 5 | 0 | 13 | |
| 233000–233999 | 3,000 | 1,000 | 0 | 2 | 0 | 3 | 74 |

Of the first 9,000, 3,430 have no return. Seeds 1000–3999, the reader's, had 8 wrong at `6a00c67e`, as he says, and 0 now (run with the models as they were before the correction of model B, which this check does not use).

- *Judged by nobody:* runs in which a take-back or a claim has another answer, and with a fee those whose late fees differ. They are counted above. The fee kind is compared between the models only (`again.py`, `feeab.py`).
- 222546 was the only run of these that no named limit explained. It gave PB20.
- 202480 was an error of the check, not of the models: it read what is missing on a statement before the credit had lowered it. Corrected.
- `PAY-219` costs up to 761 cents (202080), not 140 as call 42 had it from the runs then drawn. **The ruling's price is higher than the coordinator knew.**

## 5. Where I had to choose

Each is for review. "Other" is the reading not taken.

| Question | Taken | Other | Figures |
|---|---|---|---|
| Ruling 3 says the debits of the standing refunds "are formed again" | The difference goes into `stays` of the refund that goes; the other slot is not changed | Change the `debit` of the standing refund | Same balance (CD16: 50,000). The other would rewrite days on which both stood; cents not measured. Cheaper to reverse: one slot is touched |
| What `stays` is for later refunds | The credit of a dispute | Money from the merchant | CD19: 0 owed, or 60,000 in credit |
| Refund and verdict on one day, order unknown | Refund first, as within a step | Verdict first | Of about 1,150 runs (seeds 60000–61499) 3 wrong for the cardholder, or 4 wrong against him |
| A claim on the day of a refund | By the stamps | By the day alone | CD22: 100,000 credited, or 0 |
| A fee charged again on a statement cut before | Named, not cured | Owed only from the return on | 12,292 paid: 70 cents, or 0. 210,500 or 215,000 cent-days |
| Claims judged by another day (PB19, PB20) | Named, not cured: outside call 42 | A mark on the dispute; the test judged once more | 80 and 560 cents |
| `stays` is `i32` and not `u32`; `PAYOUT-151`, `-152` lie beyond the block that ended at 150 | as said | | `ALLOCATION.md`, `ID-PLAN.md` and `id-plan.json` have it (block now to 160). No branch used these numbers |

Also changed, since the lines would have been false: `PAYOUT-005` and CX4 (version 14 writes `posted_then` where 13 writes nothing), `PAYOUT-046`, V13 in `credit-balance-design.md` §10, and the ranges of examples in `PROOF-1511` and `PROOF-2296`. `vectors.json` of `credit-balance/`: same records, and only bytes 32 to 35 of REFUND slots differ, in 49 of 123 vectors.

## 6. `6a00c67e`

Read whole. No fault found. `PROOF-186` has the words it had at `442f1bf1`, before step 16. `OFFER-020`, `OPS-335`, `TICK-181`, `-182`, `-201` and `-202` are the lines of version 16 that end there, as the tables now say.

The Rust document run that `STATE.md` says was not made: made on this machine under the machine lock, 19:00:19 to 19:01:46, at `6a00c67e` with a clean tree: `proof-core` 234 passed, `proof-errors` 74 passed and 2 ignored (the scales release and long), exit 0. The clock log shows no step back. Output: `~/projects/nanocrick-line/target/line-head-6a00c67e.txt`.

## 7. Checks at the commit

The long runs ran on a clone of the change as it stood before the last three corrections, which changed no model: the invariants V2 to V4 and VC9, example CD23, and two planted images with their check. What those touch ran again on the commit; the message alone was reworded after that (same tree).

| Check | Result |
|---|---|
| `joined_rows.py`: every example of the page on the models | 98 examples, 0 values differ |
| `joined_check.py` cases, examples, compare, raised, beside, kills and the rest | exit 0 |
| `joined_vectors.py check` | 0 wrong in every folder. 14 vectors of `second-rate/` and 25 of `openings/` were written again: same records, only `posted_then` differs |
| `credit_check.py` examples, compare, vectors, planted, raised, dropped, misreadings, payer; `credit_prose.py` | exit 0, 77 of 77 examples on both models, 123 vectors with 0 differences, 19 planted images each reported as its row says |
| Checks of `payments/`, `disputes/`, `openings/`, `second-rate/` and the document checks of each version | exit 0. `pay_prose.py` raises 277 numbers and does not notice 5; they were known before |
| `old_lines_v18.py` | faults: 0 |
| Lines | 6,221, two new, `PAYOUT-150` gone, 23 reworded, none of them `[x]`, no marker changed, no network named |
| Misreadings planted in the models (138 in A, 25 in B) | All but three are noticed, each by an example or a stream. *A verdict knows no later refund* was noticed by nothing until CD23. The three that are not are of version 16 (`OFFER-122`, `OFFER-124`, *Words*), as `16.md` says |
| Rust: `proof-core`, `proof-errors` at the commit | 234 and 74 passed, 2 ignored, exit 0, clean tree, 19:51:55 to 19:53:16, under the machine lock. They read the documents; they do not run the new rules |

The clock log showed no step back during the runs; load 2 to 19.

## 8. Not verified

- **No Rust program follows these lines.** An engine or oracle that implements version 14 or 15 writes other values in REFUND `32..40` and for the accounts above. I have not looked for such code on other branches.
- No payments specialist has seen a ruling or a figure. I did not check the rulings against the rule documents; call 42 rests on its own reading of them.
- The 11 wrong `dense.py` runs at the commit and the 2 with interest are judged by sign and size, not read.
- Runs *not judged* (section 4) are compared between the models only.
- The price of the other reading in the first row of section 5 is not measured.
- The seeds that found an error are no longer fresh; the runs after the last change to a model are those in section 4.
- `gym/card-year/BREAKS.md` has no entry for the errors found here: like the earlier steps, I record findings in Python models on their step's page, with the seed. If the coordinator wants them there, they are in the table of section 4.

## 9. Scripts

Beside this page. `JOINED=<clone>/gym/card-year/third-model/joined python3 NAME`; each says at its top what it takes. `dense.py` (section 2), `feeab.py`, `again.py` (4), `wo.py`, `two.py`, `pair.py`, `show8.py`, `v2.py` (one seed, record by record), `checks.txt` (the check lists as run), `f1c.py`, `f1d.py` (the recharged fee), `revector.py`. `text.py DIR` and `examples.py DIR` made the document part of the commit from `6a00c67e`, in this order.
