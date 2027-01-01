**All four pieces hold with corrections, and step 15 is not ready to build. The rule written at the join for refunds of a disputed purchase, `DISP-168`, charges the cardholder interest he does not owe once a second refund comes on a later day. Two checker lines of step 14, `PAYOUT-124` and `PAYOUT-086`, were not told of the held money of step 15 and report right tables. The open point of step 15, a disputed account whose payment comes back, is wider than its page says: a claim denied months ago is enough, and default settings can produce it.** No finding changes a value in an existing example.

# Fresh reading of steps 14 and 15, of the corrections to 11 and 13, and of the joined models' second part

Read at commit `442f1bf1` of `cc/line`, in a clone of my own. The pieces are `4503fa7d` (A), `ea557ead` (B), `449a2433` (C), `5808332c` with `442f1bf1` (D); the line before them is `9fa2e703`. Nothing in a repository was changed, nothing committed, no Rust run.

**Words.** A *part* is one clearing of a purchase that clears in several. A *claim* is the cardholder's dispute, *upheld* means decided for the cardholder. A *take-back* is the merchant withdrawing a refund that was already credited. A *return* is a payment that the cardholder's bank sends back. *Held money* is what a payment brings beyond what is owed; for 60 days it gives no room. The *room* is the limit less the balance, the holds and, from 15 on, the held money. A *cent-day* is one cent owed for one day. At 73%, 500 cent-days are 1 cent.

**How I know** is given each time: *read*, *by hand*, *played* (on both joined models), *by script*. Paths are relative to `docs/intent/gym/card-year/` unless they begin with `gym/`. Amounts are cents. `DISP-`, `PAYOUT-`, `PAY-`, `LIFE-` and the like stand for `NC-GYM-CARD-RULES-…`.

| Piece | Verdict | Reason |
|---|---|---|
| A, joined models, part 2 | holds with corrections | The work is as described. Two models by one author share misreadings: finding 1 is one. The invariants judged beside them are fewer than the pages say (finding 9) |
| B, corrections to 11 and 13 | holds with corrections | The ruling (call 39) is carried out rightly. `DISP-168`, which goes beyond it, is wrong for two refunds on different days (finding 1) |
| C, step 14 | holds with corrections | Findings 5 to 8. None changes an example |
| D, step 15 | holds with corrections; do not build yet | Findings 2, 3 and 4. Finding 4 needs a ruling |

## To settle before building

| Before building | What |
|---|---|
| version 11 | Finding 1 (correct the line) |
| version 14 | Question 14-3 (ruling about money), question 14-6 (a byte in the REFUND slot, cheap now), finding 5 (one clause) |
| version 15 | Finding 4 with questions 15-1 and 15-2 (ruling), findings 2 and 3 (correct two checker lines) |
| version 17 | Question 14-7 |

## Findings, by weight

### 1. `DISP-168` charges interest again for days before a second refund (B)

- **Place:** `rules/disputes-specs.md:138`; `disputes-design.md` §13.1; `Book.lives` in `gym/card-year/third-model/disputes/disputes_refunds.py`.
- **What is wrong:** the line caps what is set aside on a day at `disputed − refunded`. `refunded` is one total without days. After a second refund, the days between the two are worked out with the total of both, as if the second had come with the first. This goes against the cardholder, and against §13.1, which says that the days before a refund keep the whole amount.
- **Smallest case** (version 11, 73%, late fees 0): 100,000 and 500,000 bought on 1 January, nothing paid, so interest runs. Claim of 100,000 on 28 January, refunds of 40,000 on 5 February and 60,000 on 15 February, upheld on 20 February.

| Refunds | `interest_sum` after 20 February |
|---|---|
| 40,000 and 60,000, as the line has it | 10,689,000 |
| 40,000 alone, 60,000 alone, or 100,000 on 15 February | 10,089,000 |
| 40,000 and 60,000, without `DISP-168` | 10,089,000 |

  The 600,000 cent-days are 60,000 on ten days, 1,200 cents. Upheld on 5 March instead: 7,159 given back where 8,359 is right, balance 562,998 instead of 561,798.
- **Scope:** accounts on which interest was already running at the claim, and two refunds on different days. With the free period kept I found no difference in eleven variants.
- **How I know:** by hand and played. Both models give the wrong value and no invariant speaks.
- **Smallest correction:** cap at `disputed` less that part of `refunded` which comes from refunds that have come off *by that day* (or on that statement): `disputed − max(0, refunded − what the later refunds take off)`. Tried in a copy of model A's book: the case gives 10,089,000, the examples of refunds and disputes stay right, 200 random runs break nothing. Add the case as an example.

### 2. `PAYOUT-124` reports a right payout as wrong from 15 on (D)

- **Place:** `rules/credit-balance-specs.md:181`; the row VC5 of `credit-balance-design.md` §10.
- **What is wrong:** the mark `HELD_BACK` must be set exactly when limit less holds is below 0. From 15 on the payout also keeps held money back (`PAY-192`). `PAYOUT-085` two lines up was given the held money, `-124` was not.
- **Case:** the page's own example PB1: limit 50,000, no holds, mark 1. By the line it must be 0.
- **How I know:** read. The random runs do not show it, because their program uses the right form and not the line's.
- **Smallest correction:** after "`LEDGER.confirmed_holds` … of its account" add "and, where `R` is 15 or higher, less the held money of the account on day `d + 1`".

### 3. `PAYOUT-086` does the same for a payout that nobody asked for (D)

- **Place:** `rules/credit-balance-specs.md:182`.
- **What is wrong:** it forbids `PAYOUT_CYCLES` statements in credit in a row unless the holds exceed the limit. Held money also stops that payout, and the line does not excuse it.
- **Case:** version 15, `PAYOUT_CYCLES` 2, limit 50,000, 200,000 paid on 3 January. Statements 0 and 1 both stand at −200,000 and nothing is paid out, which is right, because the money is held for 60 days. VC6 reports it.
- **How I know:** played for the table, read for the line. No program checks VC6 at 15.
- **Smallest correction:** "exceeds `AUTH.credit_limit`" becomes "plus, where `R` is 15 or higher, the held money exceeds …".

### 4. The open point of 15 is wider than its page says (D)

- **Place:** questions 1 and 2 of `15.md`; `PAY-193`; `payments-design.md` §19, items 5 and 6; `proof/proof-design.md:4336`.
- **What is wrong:**
  1. *Disputed* means any account with a claim in state 1 to 6, for good. A claim of 1,000 denied in January leaves an ordinary returned payment in February undefined: both models stop on day 41. In another order (return first, then a claim) they stop at the next due day.
  2. `proof-design.md` says no stream of this version has both. Nothing requires that: the default world has disputes (20 per mille) and returns (10 per mille), and I found no `WORLD` line that keeps them apart. So a default run of 15, 17, 20 or 21 can meet it.
  3. `PAY-193` then switches the interest and fee checks off for that account.
- **Is the page honest?** For the models, yes: they stop and say so. A build cannot stop. It will do something that no line gives and no checker sees.
- **How I know:** played for 1; read for 2 and 3. I ran no generator.
- **Smallest correction:** a ruling on questions 15-1 and 15-2. Until then, a line that keeps returns away from accounts with a claim in every generated stream, and a true sentence in `proof-design.md`.

### 5. `PAYOUT-138` and `-137` give two answers for a refund withdrawn before the due day (C)

- **Place:** `rules/credit-balance-specs.md:95` and `:97`.
- **What is wrong:** `-137` leaves such a refund out of the refunded part of the statement. `-138`, for `DISP-162`, counts it, because its `taken_back_cycle` is above `i`. Read literally, the disputed amount is then asked for.
- **Case:** 60,000 bought on 1 January and disputed on the 3rd, refunded on the 10th, taken back on the 11th, due day the 24th, unpaid. Meant, and given by both models: nothing due, `interest_sum` 0. Literally: 1,320,000 cent-days on 25 January, 2,640 cents by the cut.
- **How I know:** by hand; the literal reading planted in model A. No example from 14 on notices it, 8 of 150 random runs do.
- **Smallest correction:** in `-138`, "for the part that `DISP-161` names, `PAYOUT-137` decides". Add the case as an example.

### 6. "No byte is free for it" is not true (C, question 14-6)

- **Place:** question 6 of `14.md`; `credit-balance-design.md:124` says that bytes 32 to 47 of the REFUND slot stay free.
- **What it costs:** 100,000 disputed; on 5 January a refund of 60,000, another part of 200,000, then a refund of 100,000; the second refund is taken back on the 6th; upheld. Credited 100,000, balance 140,000. Right is 40,000 and 200,000. The cardholder gets 60,000 too much.
- **How I know:** by hand and played.
- **Smallest correction:** keep in the REFUND slot by how much it raised `refunded`, and lower it by that.

### 7. Question 14-3 is understated (C)

- **Place:** question 3 of `14.md`, example CD7.
- **What is missing:** after the take-back the cardholder does not only owe 60,000. The next statement asks a minimum of 2,500 and charges a late fee of 2,500 when it is missed, and a new claim on the same part is refused as a duplicate. The partial form is not named: refund of 30,000 on a claim of 60,000, upheld, then taken back leaves 30,000 owed for a claim that was won.
- **How I know:** played.

### 8. Small errors of text

| Place | What is wrong | Correction |
|---|---|---|
| `payments-design.md:211` | "the refunds, the claims, the take-backs, the payouts and the verdicts, as at version 14". `PAYOUT-036` has refunds, take-backs, claims, verdicts, and payouts within the closed days. This order is the subject of questions 14-2 and 14-5 | Give the order of `PAYOUT-036` |
| `PAYOUT-092` (VC12), `credit-balance-specs.md:195` | A comma is lost between `LEDGER.cycle_payments` and "what its refunds … take off" | Restore it |
| `PAYOUT-089` (VC9) | At the join it was switched off for every account with an approval by the network and given more terms. The page names VC9 only in question 1 | Name the change in the page's text |
| `credit-balance` text on take-backs | When a part is posted on the day of a refund that is later taken back, that day is given back whole. 100,000 cent-days, 200 cents, in the cardholder's favour | Name it, or accept it in §17 |

### 9. Fewer invariants are judged beside the joined models than the pages suggest (A, C, D)

`broken()` in `gym/card-year/third-model/joined/joined_payouts.py` judges V2, V3, DV4, DV5, VR1, VC2, VC3, VC5, VC8, VC9 and VC12. VI5 (`PAYOUT-141`) and VC6 are not among them, and DV4 and DV5 use the same book as model A, so finding 1 stays silent there. VC5 is checked in its right form and not in the form of its line (finding 2). **Smallest correction:** say so on both pages.

## What the joining agent wrote itself

| Lines | One reading? | From the texts, or new | Judgement |
|---|---|---|---|
| `DISPUTE.refunded`, `DISP-031`, `-143`, `-167` | yes | From the ruling (call 39) | sound. RD16: 20,000 and 50,000 credited, balance 0 |
| `DISP-164` | yes | From the ruling | sound |
| **`DISP-168`** | yes | New; goes beyond the ruling. Other reading: the whole amount stays set aside, as before | **wrong for two refunds on different days, finding 1.** For one refund sound: 160,240 against 58,640, recomputed by hand |
| `DISP-163` corrected, `DISP-165` (question 11-5), `LIFE-218`, `ENTRY-017` | yes | From the first reader's page and the calls | sound (read) |
| Stand-in count, `approval-kinds-design.md` §17 | — | A warning with options | sound: it is stated as open |
| Evidence value over `kind` and `first` | yes | From the first reader's page | sound. The claim that no `vectors.json` changes is **true**: the commit touches none, and of 69,709 authorization records in the vectors one has both a mark and a value, and it is a dead letter |
| `PAYOUT-135`, `-136` | yes | New. Other reading: the refund never counted | sound |
| `PAYOUT-137` | yes | New; follows house rule HR-C10 | sound |
| `PAYOUT-138` | **two, finding 5** | New | sound as meant |
| `PAYOUT-139` | yes | New | sound |
| `PAYOUT-140` | yes | New. Other reading: `refunded` never falls | sound but for question 14-6 |
| `PAYOUT-141` | yes | The pattern of VI5 | sound (read); no joined run judges it |
| `PAY-187`, `-194` | yes | New: a form of the due test for accounts without a claim, and three checks skipped for accounts with one | sound (read) |
| `PAY-188`, `-189` | yes | From `disputes-design.md` §13 | sound. A return that charges the fee of an earlier statement does not count as the fee of the next one |
| `PAY-190`, `-191` | yes | From the refund text's due day rule | sound |
| `PAY-192` | yes | From `payments-design.md` §9 | sound; findings 2 and 3 are where it was not carried on |
| `PAY-193` | yes | New | honest as a stopgap only, finding 4 |

**The remaining effect of 60,000 and 40,000** (B) is as described, and it also occurs when the other part was posted *before* the refund. It follows from the ruling and is named.

**The repair of model A** (a refund taken back was counted twice when a dispute was won) is right: CD9 holds it, by hand 75,000 cent-days on fifteen days and nothing left. No line changed with it. The values of CD1 to CD8 and of all 77 examples of step 14 pass on the repaired model, so none of them rested on the error.

## The open questions

Ranked by what must be settled first. These are my leanings, not rulings. Each is undecided by the texts, except where I say otherwise.

| # | Question | I would take | Why, and the figure |
|---|---|---|---|
| 15-2 | Interest of a disputed account when a payment comes back | 52,000 cent-days, not 696,000 | The texts' own reasons point there: a returned payment counts as never made (`PAY-073`, §8.2), and disputed money bears no interest while it is open. At 24%: 34 cents against 457. Costs: claims and verdicts must move what HISTORY keeps as missing |
| 15-1 | Late fee given back with a dispute, then the payment behind it comes back | 2,000 | §13 of the disputes text and `PAY-189` point there; the same account without the payment is charged 2,000. As it stands 0. Costs an exception to "one fee a cycle", because that cycle has had its fee |
| 14-3 | Dispute decided while refunded, then the refund taken back | Judge the dispute's credit again by what the take-back puts on | 60,000 owed for a claim that was won, and no second claim possible (finding 7). Second best: refuse the take-back |
| 14-6 | `refunded` too low after a take-back | Store it in the REFUND slot | 60,000 in my case (finding 6). Cheap before 14 is built |
| 14-7 | Approval by the network that the issuer does not know yet | Count the sum of the block in the room | Limit 10,000, credit 30,000, approval of 20,000: with the hold known 10,000 stay owed, without it 20,000. `AUTH.standin_sum` exists. Due at 17 |
| 14-2 | Payout on the day a dispute lapses | Keep: disputes first | 30,000 paid out that day, or at the next request. Nobody loses |
| 14-5 | Take-back and claim in one window | Keep: take-backs first | The claim then sees 60,000; the other order refuses it and has the harm of 14-3 |
| 14-4 | Refund and take-back in one window, far apart | Keep: accept | One day is known for both. No interest arises |
| 14-1 | Charges that no hold covers | Waits for 23 | Honestly stated: 5,000,000 owed on a limit of 100,000, repeatable, and VC9 names the sum without forbidding it |
| 15-3, 15-4 | Waiting for 22 and 16 | Keep waiting | Set; nothing in 15 depends on them |

## My hand cases

Played on both joined models, which agree with each other in all of them, and worked from the lines. Some I worked only after I had seen the played value, so they are weaker evidence than a blind calculation.

| Case | Result |
|---|---|
| Payout asked for the day a dispute lapses (15 March), and for the day before | The day itself: 30,000 paid out. The day before: nothing, and −30,000 stays. As the lines say |
| Dispute upheld while refunded, then taken back | 60,000 owed, then minimum and late fee (finding 7) |
| Refund of the 10th and take-back of the 11th or 14th in one window, 9 to 16 January | Both accepted; 1,380,000 cent-days, as without them. But the minimum counts as met although nothing was paid (`past_due` 0 instead of 1) |
| Take-back between two refunds with a part posted between | 100,000 credited, 40,000 right (finding 6) |
| Payout of 30,000, then the payment behind it comes back | 30,000 owed, no fee, no interest |
| Return with an estimate of 30,000 held; limit 100,000, 150,000 paid | Held 120,000, payout 100,000, balance −50,000, nothing open to buy; after the return 100,000 owed. Within the bound |
| Payout on an account in stand-in | 20,000 owed on a limit of 10,000; 10,000 with the hold known (question 14-7) |
| Take-back and claim in one window | 60,000 in dispute |
| 5,000,000 paid on a limit of 100,000, asked on the 3rd and on 5 March (version 15) | 100,000 with the mark, then 4,900,000 |
| Statement of 100,000, 60,000 paid, refund of 40,000 on the 23rd, taken back on the due day, payment returned on the 28th | 1,680,000 cent-days: 60,000 on 23 days and 100,000 on three. Late fee 2,500 |
| Refund taken back before the due day, purchase in dispute | Nothing due (finding 5) |

## What single authorship leaves unchecked (A)

MODEL-LANDED says plainly that one agent wrote both models. Ten misreadings I think likeliest to be shared, with the first nine from its own list of sentences that no example holds:

1. `LIFE-119`, a reversal that waited for the advice ends the approval. 2. `LIFE-086`, the first part ends an approval by the network. 3. `REFUND-086`, a refund comes off the money of the late step first. 4. `ENTRY-029`, a reversal gives the virtual card nothing back. 5. `STANDIN-125`, a bad token marks the block. 6. `INTEREST-031`, no interest on a part before its advice. 7. `STANDIN-151`, the block is compared after reversals. 8. `STANDIN-132`, a late yes uses points. 9. `REFUND-041`, no-approval counts as not posted. 10. `DISP-168`, one total read as if it had days. **The tenth is shared: finding 1.**

Three worked by hand and played:

| Sentence | Case | By hand | Both models |
|---|---|---|---|
| `LIFE-119` | Network approves 20,000, reversal of 5,000, then the advice (versions 7 and 17) | Nothing held, then 15,000 held, approval open | the same |
| `LIFE-086` | The same approval, advice and a part of 12,000 in one window | 8,000 still held, 12,000 posted, open | the same |
| `REFUND-086` | 73%; 10,000 posted in January; on 3 February a part of 5,000 and a refund of 12,000, step on 6 February 06:00 | 3,000 of the step stay out: three days of 53,720, 161,160 cent-days. The misreading gives 170,160 | 161,160 |

Versions 11, 13, 14 and 15 are in both models. Examples that pass on both:

| Version | Examples | Values |
|---|---|---|
| 11 | 97 and 16 | 4,739 and 87 |
| 13 | 82 | 8,596 |
| 14 | 77 | 2,086 |
| 15 | 62 | 1,803 |

## The samples of changed lines

By script I compared each line with its text branch (own lines) or with the line before the step (older ones), and sorted by how many words other than version numbers changed. I read from the top, so these are where a change of meaning is likeliest, not random samples.

| | Changed | Only numbers and bounds | Read |
|---|---|---|---|
| Step 14, own lines | 91 | 19 | 42 |
| Step 14, older lines | 285 | 242 | 44 |
| Step 15, own lines | 92 | 31 | 44 |
| Step 15, older lines | 392 | 256 | 44 |

Seven lines of step 14 and eight of step 15 are in neither text; they are the ones judged above. No line is gone. What is required changed, without being named in the page's text, in `PAYOUT-089` (finding 8). The other changes of meaning are named there, such as the narrower scope of `DISP-127` and `-128`. The rest bound, renumber or name a further version.

## Ids

By script, over all specs files: 6,348 ids, none twice, 5,759 of them of the card year; no id of the card year is cited that is not defined. `PROOF-676` to `-699`: none defined, none cited.

## Checks repeated

Python only, at low priority, in a copy of my clone. Two checks ran beside each other, and for some minutes a short third script of mine.

| Check | Result |
|---|---|
| `joined_check.py examples`, `later`, `cases`; `joined_rows.py`; `joined_hand.py` | exit 0; every example of every version on both models; CD1 to CD9 and PB1 to PB8: 0 differ |
| `joined_check.py compare 20`; `beside 200` at version 11; `joined_least.py` | exit 0 |
| `joined_payouts.py`: 200 runs at 14, 200 at 15, 100 at 17 | 0 wrong, by the invariants of finding 9 |
| `credit_check.py examples`, `compare 200`, `planted`, `vectors` | 77 of 77 examples; 200 streams, no difference; 123 vectors, 0 differences |
| `pay_check.py examples`, `compare 200`, `planted`, `vectors` | 62 examples; no difference, 242 streams with a return; 133 vectors, 0 wrong |
| `disputes_check.py examples`, `vectors`; `disputes_refunds.py`, `runs 200` | 97 of 97; 132 vectors, 0 differences; 200 runs, 0 broken. The case of finding 1 is not among them |
| `joined_vectors.py check` | exit 0 |
| Document checks: `credit_prose.py`, `pay_prose.py`, `disputes_prose.py`, `kinds_prose.py`, `kinds_lines.py`, `refunds_prose.py`, `interest_prose.py` | exit 0. `pay_prose.py` reports 5 of 282 raised numbers as not noticed |
| **`parts_prose.py`** | **exit 1 from `5808332c` on**, exit 0 up to `449a2433`. It reads `proof-design.md` from §17 to the end and takes the example names P29 to P62 of the payments for its own. The texts are right, the script's range is too long. The step page does not mention it. Correction: stop its range before the section of version 15 (not tried) |

## Not verified

- No Rust, so nothing about the built programs. Nothing of 11 to 15 is built.
- That a default world really produces an account with a claim and a return: read from the rules for the settings, not generated.
- The corrected `DISP-168` was tried in model A's book only, and the corrected lines of findings 2, 3 and 5 not at all.
- The changed lines that the script ranked lower and did not count as numbers only: I did not read their differences.
- `WORLD`, `PROOF` and `ENGINE` lines were judged by reading, and only where a step page or a finding led to them.
- The two inspections of the texts of 14 and 15 I did not read.
- That step 14's page values are unchanged by the repair rests on their passing now; I did not run the old model beside the new.
- Not run: the `lines`, `facts` and `docs` scripts of the other folders (tokens, front of path, stand-in, stand-in complete, entry limits, card numbers, year change); `joined_misread.py`; `joined_world.py`.
- `joined_check.py compare` ran with 20 streams for each folder, not with 200.

## Clock

Begun 1 January about 00:47; page finished 01:17.
