# Payments completed: report on the draft

Draft: `docs/intent/gym/card-year/decisions/payments.md` on `cc/sk-payments`, worktree `/home/julian/Projects/nanocrick-sk-payments`, base `c73a4fde`. One commit, not pushed. Documents only.

**No engine change is needed** (`crates/**`, `conformance/**`). By reading, not by a build.

## Questions (numbers as in section 6 of the draft)

| # | Question | Recommended | For the specialist first |
|---|---|---|---|
| 1 | A slot for each payment | yes | |
| 2 | Start refused below `2 × C + 8` places per account | yes | |
| 3 | A payment beyond the last place is a dead letter, not credited | yes | |
| 4 | A payment is always returned whole | yes | |
| 5 | A return before its payment waits for it | yes | |
| 6 | A return with the wrong amount is refused and marked | yes | |
| 7 | The statement shows payment and return as two items | yes | |
| 8 | The minimum is tested again after a return, up to the end of the next cycle | yes | **yes** |
| 9 | At most one late fee per cycle, also with two missed minimums | yes | **yes** |
| 10 | For the repeat amount, lateness counts in the cycle of the return | yes | **yes** (inference) |
| 11 | A fee a cycle late is limited to the lesser of the two minimums already due | yes | |
| 12 | Returned after the close: interest from the day of the return only | yes | **yes** |
| 13 | Returned before the close: full-balance test remade by the ordinary rule | yes | |
| 14 | A credit is paid out although its payment could still come back | yes | |
| 15 | No hold on new money | yes, stated omission | |
| 16 | No returned-payment fee | yes, stated omission | |
| 17 | A fee found out by a return may fall on an account now in credit | yes | |
| 18 | LEDGER `32..40` zero and free from this version on | yes | |
| 19 | No change into this version in mid-year | yes | |

Question 17 breaks a sentence of the tree and of the refunds draft: "a late fee never uses up a credit balance". It needs a decision, not just a nod. The alternative costs one mark in the slot.

## Numbers and bytes (nothing claimed)

| Needed | Found |
|---|---|
| one record kind | 20, held for this area in `ALLOCATION.md`. `PAYMENT` keeps 5, but is addressed to its own slot |
| one slot kind, PAYMENT | 32 places per account in `year`: 32,000 slots, 2 MB, 1.6% more |
| one bit of `LEDGER.grace` (byte 57) | bits 2 to 7 are zero in the interest text. **Not in `ALLOCATION.md`; please allot** |
| one run parameter and manifest line | places per account |
| response codes, bytes of STATEMENT, APPROVAL, AUTH | none |
| set free | LEDGER `32..40` from version N. Versions 3 to N−1 keep it. Only `card.network` may write it at intake |
| letters | VQ, unused by the drafts I know of |

## What others have to know

- **Statement completeness** takes the PAYMENT slot from here. The first bytes (`legs` 0, `amount` 4, `state` 48, `credited_cycle` 50, `credited_day` 52) are where its draft has them.
- **Interest:** V26 and V27 must allow for the new bit. V30 no longer needs the stream.
- **Refunds, disputes:** what was left, or in dispute, on a past due day must be computable later.
- **Second rate:** must say which balance rises when a payment comes back after a close.

## Sources

| Source | How read |
|---|---|
| 12 CFR 1026.5, .7, .10, .11, .13, .52 to .55 and Supplement I, eCFR issue 2026-12-22 | downloaded as text; the passages named in the draft read |
| 12 CFR 229.31, 1005.6, 1005.11, same issue | downloaded as text; 1005.6 and 1005.11 read for their time limits only. A first request got HTTP 406 with the message that compression is required; sent again with compression, as the message asks |
| Transaction Processing Rules, 9 June 2026 | searched for payments; 6.1, 6.1.1, 6.1.2, 6.11.7 read in part. The search found nothing on a cardholder paying the bill from a bank account |

The eCFR text puts the late fee at $8 with no higher repeat amount. The draft keeps the card year's 3,000 and 4,100, as the rules do.

**To fetch by hand:** the Nacha Operating Rules on return time frames, https://www.nacha.org/rules (I did not try to download them; address from memory). No value rests on them.

## Checked and not checked

- The late fees of choices F and G, the interest of choice I (I1 to I3 and the never-paid figure) and the full case of section 4 come from a small Python model that I wrote. It reproduces 930 for interest example E1. The I4 column is separate arithmetic.
- All other tables (A to E, H, J, K, L and return with refund) are worked by hand. A partial run of the model agrees with choice H1.
- **One author, one model, no second reader.** The model has no refunds, disputes or payouts, and one TICK a day.
- Not verified: the claim that version N gives the same balances and statements as N−1 on ordinary streams; the effect of missing TICKs; that a remade test can be computed from the refund and dispute slots; the rates of returns (invented).
- `cc/sk-second-rate`, `cc/sk-account-changes` and disputes were searched for payments, not read whole.

# Revision (after `REVIEW.md`)

The draft now has **26 questions**. The tables above this heading describe the first draft; where they differ, this section holds. Still no engine change.

## Where I did not take the call as written

1. **"Interest from the day of the return" does not close finding 1.** Neither the reviewer's rule nor the call covers cheques that overlap. A cheque for the whole balance on the 3rd of each month, each returned on the 3rd of the next, when the new one arrives: the returned money is never outstanding at the end of a day, and the year costs **0**. The draft adds one rule: a payment that comes back has repaid nothing, so the days it covered returned money are charged when it comes back (question 16). With it the stream costs 870,000, 930,000 and 900,000 cent-days for its three months, which is 30,000 for 29, 31 and 30 days. The first month, before the first return, stays free. The 1,505 and 552 stand.
2. **A payment under a used number cannot be dead-lettered.** Only operator 0 may reject (`NC-CORE-ABI-053`, `abi-design.md` verdict table), and it may not read a slot. A dead letter would need an engine change. Instead the slot counts the refused payments and sums their amounts. A second payment of the *same* amount is caught too, by its time stamp; two minimum payments of 2,500 are the likely case in `mutate`'s streams.
3. **The reviewer's K3 (room at most the limit while a payment is fresh) does not bound the loss at one limit.** Every step finds the room full again: 3,650,000 on a limit of 50,000 in three days of hourly steps. The draft holds the part of a payment beyond what was owed.

## Findings

| Finding | What the draft does now |
|---|---|
| 1, 2 interest | Choice I rewritten: returned money has a sum of its own, statement-first order, no day twice (1,505), purchases paid in time free (552), second return in one cycle 496. The words of 1026.54(b)(2) are quoted for the days a covering cheque had stood. Needs on the interest text are listed; I wrote nothing there |
| 3 used number | Refused, counted and summed in the slot; departure from 1026.10(a), (c) stated |
| 4 places | `P = 2 × C + 51`, so every flood and shift of `mutate` fits; below that a start is refused. Only number 65,535 and numbers written by hand are dead letters. `year`: 75 places, 4.8 MB, 3.6% |
| 5 loss | Six options, six cases. Recommended: hold the part beyond what was owed for 60 days, and refuse a return after 60 days. **Loss: at most one credit limit for each returned payment.** 99,999,999 becomes 50,000 on a limit of 50,000. The credit-balance draft is answered in so many words in choice K. New departure: a credit above the limit from a fresh payment is not paid out within seven business days (1026.11(a)(2)) |
| 6 untested statement | Only a test that was made can be remade; the reviewer's case is in the text |
| Question 17 (now 22) | Names the sentence, `rules-design.md` §6.6 "No fee without a minimum": true for versions 3 to N−1, limited from N on. Added: by question 13 it can only happen until the next due day |
| Version 2 | Named in G2 and choice L, with what each version keeps |
| Statement completeness | Rule in choice F: a corrected statement is not tested again |
| Second rate | Decided: accrued interest is charged when the payment comes back in the offer's last cycle or the next, not later. Case: 7,574 |
| O1, O3 to O10 | taken: where the fee stands, what "the same" means, the smaller fee (question 11), the stray return, the two sentences of the credit-balance draft, comment 14(c)-5 dropped, the $8 cap named |

## Bytes: please change the allocation

- **LEDGER `32..40` is needed by this area** for the sum of returned money. It is not free from version N on, as `ALLOCATION.md` says.
- **Bit 2 of `LEDGER.grace` is not needed** and can go back.
- The PAYMENT slot is now full but for bytes `24..32` and `60..64`. Record kind 20 as given. One more run parameter: the 60 days.

## Questions, new and old numbers

| New | Old | Question in short (all recommended: yes) | Changed |
|---|---|---|---|
| 1 | 1 | a slot for each payment | |
| 2 | 2 | start refused below `2 × C + 51` places | yes |
| 3 | 3 | beyond the last place: dead letter, uncredited | reworded |
| 4 | — | a used number: refused, counted, summed | **new** |
| 5 | 4 | a payment is returned whole | |
| 6 | 5 | a return before its payment waits | |
| 7 | 6 | a return with the wrong amount is refused | |
| 8 | 7 | two items on the statement | |
| 9 | 8 | a minimum that was tested is tested again, up to the end of the next cycle | yes |
| 10 | 9 | at most one late fee per cycle | |
| 11 | — | the first fee stands, not the larger | **new** |
| 12 | 10 | for the repeat amount: late in the cycle of the return | better source |
| 13 | 11 | limit: the lesser of the two minimums due | |
| 14 | 12 | interest from the day of the return, even if no test fails | yes |
| 15 | — | on the returned money alone | **new** |
| 16 | — | days a bad payment had covered are charged | **new** |
| 17 | 13 | before the close: only what became newly unpaid | yes |
| 18 | — | a return after 60 days is refused | **new** |
| 19 | 15 | money beyond what was owed is held (was: no hold) | **reversed** |
| 20 | 14 | a payout leaves held money out beyond the limit (was: paid regardless) | **reversed** |
| 21 | 16 | no returned-payment fee | |
| 22 | 17 | a fee found out by a return may fall on a credit | bounded |
| 23 | 18 | LEDGER `32..40` holds the sum (was: free) | **reversed** |
| 24 | — | a corrected statement is not tested again | **new** |
| 25 | — | accrued deferred interest is charged up to the next cycle | **new** |
| 26 | 19 | no change in mid-year | |

Specialist first: 14, 15, 16, 19, 20, 25, then 9, 10, 12.

## Not closed

- **The rule of question 16 is not exact.** In 50,000 random streams, 4 were charged for more than the account would have owed without the returned payments, at worst 153 cents. All have three or more returns between large credits. It has to be sharpened, or its invariant limited, before a rules text.
- **A cheque every second month** still gets every second month free: 2,990 in place of 7,304 up to 1 December. Late fees of 18,182 follow, unless each minimum is paid with good money.
- **A purchase paid early by a bad cheque** costs more than one never paid early (335 in the draft's case).
- **One credit limit per returned payment** remains the issuer's loss. Holding everything after a first return would close it; not recommended, stated.
- 60 days is a house number; Nacha is still unread.

## Checked how

- A second Python model of mine, one step a day, without refunds, disputes or offers: all interest figures of choice I but column I5 (W3 and W4 of it by hand; W2 equals I2). 50,000 random streams for "no day twice".
- A small model of the room, one step an hour: rows R1 to R3 but K5's column, and 30,000 random streams for the bound of one limit per return. It has no open holds: purchases post at once.
- By hand: R4 to R6, the deferred-interest case, the untested statement, the tables of A, B, G, J.
- `mutate` was read (`edit.rs`, `targets.rs`), not run. Nothing was built. No second reader has seen the revision.
- The interest text was read as committed on `cc/v8-text` (`84f0e0a2`).

---

# Revision 2: interest after a returned payment

Commit `c98822e1` on `cc/sk-payments`, not pushed. Read against `cc/v8-text` `0b46ff5a`, whose worktree was not touched.

## Why four streams were overcharged

All four have one cause. The old rule kept, for each payment, the amount of returned money it had "covered" and the day from which it did. When that payment came back, it charged the amount owed **on the day of the return** for all days since the cover began. It never knew what was owed on those days. Money that had only been idle credit counted as repaid debt, and so did debt that only later purchases made. Nothing was counted twice in the four; the days are too many.

| Stream | Charged at the return | Owed on those days without the returned payments | Too much there | Charged too little elsewhere | Net, cent-days |
|---|---|---|---|---|---|
| 104615, day 101 | 31,169 for about 41 days: 1,271,789 | in credit to day 79, 11,700 for 6 days, 31,169 for 15: 537,735 | 734,054 | 502,572 | +231,482 |
| 204569, day 169 | 15,526 for 33 days: 512,358 | in credit to day 164, 15,526 for 4 days: 62,104 | 450,254 | 217,364 | +232,890 (153 cents) |
| 301819, day 162 | 6,639 for 24 days (129 to 152): 159,336 | in credit to day 147, 6,639 for 5 days: 33,195 | 126,141 | 91,301 | +34,840 |
| 401413, day 141 | 2,405,730 for 53 days (88 to 140) | 50,513, 13,302, 36,731, 44,200 in turn (good money of 37,211 on day 98): 1,828,181 | 577,549 | 516,412 | +61,137 |

The purchase that made the debt came on days 80 and 86, 165, and 148; in the fourth, good money had paid most of it in between.

## The rule, before and after

**Before (I4):** returned money bears interest from the day of the return; a payment that had covered such money is charged for the days it stood.

**After (I5):** a payment that comes back has repaid nothing. The day figures from its credit on rise by its amount, each cycle since is judged and summed again by version 8's own rules, and what the closed cycles were charged too little is added at the return and shown on the next statement. One division per cycle, as at a close, so **the result is equal to the cent and no bound is needed**. "Equal" is meant with all other movements the same, late fees as charged included.

**What it costs:** a second new slot kind, HISTORY, 24 slots per account (two figures for each of 92 days, four statements): 1.5 MB in the set `year`, 1.2%. The PAYMENT slot gives back `36..40`; `40..48` holds the interest added. LEDGER `32..40` holds the interest added in the cycle. Version 8's own rules do not change; my earlier need that new purchases stop counting after a passed due test falls away.

## Runs (scratch `payments2kK5/v8/gym/card-year/third-model/interest/`)

`returns_a.py` extends version 8's `interest_a.py`; the comparison is with the same stream in which the payments returned so far are credited with 0. Balance, running sum and grace marks are compared after the return and after every step until the next return, and after the last one to the end of the stream; so at the next statement and at the end.

| Run | Streams | Returned payments | States compared | Lowest | Highest difference |
|---|---|---|---|---|---|
| Version 8's own random streams with more payments and returns, up to 200 days, one or two accounts, missing TICKs, rates 0 to 100% | 52,000 | 341,731, of which 10,607 added interest for closed cycles | 3,501,834 | 0 | 0 |
| The whole year 2028, 1 to 24 payments, rates 15% to 100% | 5,000 | 32,140 | 1,396,227 | 0 | 0 |
| As the first row, with the kept state written into 24 slots of bytes and read back after every step | 2,000 | 12,815 | 136,296 | 0 | 0 |
| The four streams of the old rule, at 24% | 4 | all | 528 | 0 | 0 |

**No overcharge and no undercharge, at the next statement or at the end.** In streams with more than four steps that took returns back, the first run checks four of them, always the last among them.

- *The yardstick:* without returns the extended model equals version 8's `interest_a.py` in every byte after 120,306 steps of 581 streams. For that comparison I had to set the past-due mark in a copy (`fixed_a.py`); the model of the large runs leaves that mark out, and no amount or mark compared there reads it.
- *Planted defects:* six wrong versions of the rule each show in 6 to 13 of 60 streams.
- *With late fees by the rules of each side* and not as charged (5,000 years): at the year's end 848 end cheaper with the returned payments, by up to 43,418, and **10 dearer, by up to 2,549**; in between up to 4,142 dearer. This is a late fee more, not interest: see below.

## By hand

| Case | Before | After | Without the cheque |
|---|---|---|---|
| The 1,505 case (S1 not paid), S2 | 1,505 | 2,918 = 1,367 for the cycle to 1 February + 1,551 | 1,367 on S1, 1,551 on S2 |
| The same, S1 paid in time, S2 | 552 | 2,556 = 1,367 + 1,189 | 1,367, 1,189 |
| 10,000 of 15,000 back in its own cycle | 496 | 509 | 509 |
| Purchase in grace, paid early by a bad cheque | 335 | 0 | 0 |
| Bad cheque each month, replaced the day it bounces, to 1 December | 5,745 | 6,607; 8,064 on 1 January once the last is back | 7,304; 8,064 |
| Bad cheque each second month | 2,990 | 6,607; 8,064 | 7,304; 8,064 |

**The cheque every second month gains no interest any more.**

## Still given up

- Late fees, up to 1 January, for 30,000 never paid: 46,955. A bad cheque each month 2,708; each second month 22,977; back two closes later 2,519. The interest on those fees goes with them.
- **Sometimes a late fee more** (10 of 5,000 years). The interest and fee added at a return raise the next minimum, and a payment in time that would have met the smaller one misses it. I followed two streams through. Leaving the added interest out of the minimum would probably lessen it; not tried.
- A cheque that still stands at the end of the run has kept its interest away. A return after 60 days is refused.
- One credit limit per returned payment, as before.

## For a decision

- **Question 15, a legal doubt I did not settle.** S1 is paid in full by good money and in time, and I5 still charges interest on its purchases, because S0 turned out unpaid. 1026.54(b)(2) lifts 1026.54 only; 1026.5(b)(2)(ii)(B) has no such exception. The kinder reading would charge 598 and not 1,189 for that cycle. Criterion K3 (doubt favours the cardholder) speaks for it; your call for equality speaks against it. The draft follows your call and shows both.
- **Question 25 changed.** Accrued deferred interest now follows the same rule: charged whenever the return is accepted, 60 days, not only until the next close. No model of an offer was run.
- Questions 14 to 17 are new in substance, 20 and 23 reworded. The numbering and the list for the specialist stay.
- The departure from 1026.11(a)(2) stands in "What is given up"; choice K only points there.

## Not verified

- Refunds, payouts, disputes, corrections and offers are not in the model; how they meet the day figures is argued in the text.
- One model with returns, mine. Its yardstick is version 8's model, but no second program has the return rule.
- Nothing was built in Rust.
