# Second interest rate and payment allocation: report

**The section "Revision" at the end replaces what it contradicts above it: question numbers, bytes, invariant names (now VA1 to VA7) and the sources of question 10.**

Draft: `/home/julian/Projects/nanocrick-sk-second-rate/docs/intent/gym/card-year/decisions/second-rate.md`, branch `cc/sk-second-rate`, commit ac802c4c. Not pushed. No test or build was run.

**Engine change: none found necessary.** This rests on the design texts (operators' masks, intake and settlement), not on a reading of `crates/**`.

## Questions for Julian

| # | Question | Recommended |
|---|---|---|
| 1 | Second balance from a promotional rate on purchases of a period | yes |
| 2 | Also a deferred-interest offer | yes |
| 3 | Leave the penalty rate out of this version | yes |
| 4 | One offer per account and run, so at most two rates | yes |
| 5 | An offer covers purchases of at least a stated amount | yes |
| 6 | The day of the purchase decides, not of posting | yes |
| 7 | Payments divided by the last statement's balances | yes |
| 8 | Money beyond the statement stays in hand until the cut | yes; may shift between new purchases, no source describes that |
| 9 | Minimum payment to the lowest rate first | yes, **least certain; no source found** |
| 10 | Purchases keep their grace while the offer is carried | yes; the CFPB bulletin of 2014 describes the opposite practice |
| 11 | Offer interest stays at the offer's rate | yes; house rule |
| 12 | A refund or dispute credit lowers its purchase's balance | yes; house rule |
| 13 | A refund that names no purchase: higher rate first | yes; house rule |
| 14 | One cent left of deferred interest: all of it is charged | yes |
| 15 | That interest enters the next minimum in full | yes; no source read; decides past-due marks |
| 16 | An offer survives a payment more than 60 days late | yes |

## Numbers and bytes: needed, and found free

- Rules version: 15, as planned.
- One record kind. Free on the tree from 7; 7 and 8 go to versions 6 and 7, 9 and 10 are held for disputes, 11 for refunds, then tokens. So the first free is about 12 or 13.
- Two slot kinds: one slot per account (50 bytes) and one per account and cycle (42 bytes), both beside the network's eight bytes. In `year` 13 slots per account on 1,104 with refunds: 832,000 bytes for 1,000 accounts. `slot_count` changes, so **no change into the version in mid-year**.
- One run parameter (offers per account, 0 or 1).
- No response code, no `legs` or `flags` bit, no byte on AUTH, LEDGER, STATEMENT or APPROVAL.
- Why existing slots do not do: LEDGER has `28..32` and `60..64` free, STATEMENT no byte; three numbers of eight bytes are needed.
- Needs of others: interest applied to each balance by itself; refunds' new and old part for each balance; from disputes the disputed amount for each balance; from version 7 a fixed clearing second and amount for a posting without a confirmed approval.

## Sources

| Source | How read |
|---|---|
| 12 CFR 1026.53, 1026.54 with all comments | as text |
| 1026.55 | section; comments 55(a), 55(b)-1 to -5, (b)(1), (3), (4), 55(c) to (e). Comments to (b)(2), (5) to (7) not read |
| 1026.7(b) | section; comments 7(b)-1 and (4) to (8) |
| 1026.9 | (g) and (c)(2)(v)(B) with comments 9(c)(2)(v)-1 to -14; the rest in part; comments 9(g) not |
| 1026.16(g)(2), (h)(2); 1026.59 | definitions; section only |
| CFPB Bulletin 2014-02 (PDF, fetched, 200) | text extraction, body read except the last page |
| CFPB credit card market report 2017 (PDF, fetched, 200) | only the passages on deferred interest, allocation and grace |
| Card-network manual | **not opened** for this area |

SHA-256, not in the registry of `card-year-design.md` §8.2:
- 1026.9 `b8138c272d7d7d3c0ff9383000a574cb736fcf96152790085fa6c903d18f344b`
- 1026.16 `7b38ba8552f0f774526da4913ca7603114bf54b680890eb80ed8e9a88d1ede19`
- 1026.59 `bc15e2cd77380d3d6c77d7aac1c8ef5d6e46870c8187496adc1704e8f15a51da`
- bulletin `89ce157bb4c50c683a5a87763c9176310d2fdc774581fbb98db2073ab49de865`, https://files.consumerfinance.gov/f/201409_cfpb_bulletin_marketing-credit-card-promotional-apr-offers.pdf
- report 2017 `33864e9528cda7ab586cd89b6a7f67606169a4ced596be329d76698625973b61`, https://files.consumerfinance.gov/f/documents/cfpb_consumer-credit-card-market-report_2017.pdf

The other Regulation Z files match the registry's hashes. The PDFs are in scratch only, in no repository.

**To fetch by hand:** nothing was refused. A cardholder agreement of a large issuer, for how it applies the minimum payment, would settle question 9; none was looked for.

## How the cases were worked

By a small Python model of a cycle in scratch (`/tmp/claude-1000/s/932045526554/scratchpad/sr/model/`), not all by hand. Its first run left standard interest out of the balance; that was found, fixed, and every table that depends on it was replaced. Recounted by hand after that: the no-offer 1,854 and 2,038, the 276 and 327 behind choices E and F, the 9,113 of deferred interest, and the worked cycle of section 4. The other interest figures rest on the model alone. The split reproduces the regulation's examples 53-2.i and .ii, 53-3.i and .ii, 53-5.i, .ii and .v.

I1 was tried on 38,688 small combinations of payment, minimum, parts and new debits: its conditions left exactly one split in each, the same as the rule's. That is no proof for large amounts.

## Rested on and not verified

- Interest, refunds and disputes as their provisional or draft texts stand; the reworked interest text and the reworked disputes were not available. Bytes found free follow from those texts.
- That lowest rate first is common for the minimum payment: belief, not a finding.
- That a surplus may move between new purchases after its day of crediting (question 8): comment 53-2 does not describe it. A reviewer should look here first.
- That intake can address a new slot kind without an engine change: from the design texts and the refunds draft.

## Revision

Commit `11405646` on `cc/sk-second-rate`, not pushed. Documents only; no test or build was run. No finding of the review was refuted. Two of its statements needed correcting, below.

### The findings

| Finding | Checked how | What was done |
|---|---|---|
| F1, wrong interest-free amount in the last two cycles | Reworked: 683, then 1,105, as the reviewer has it | `S + min(m, O)` as a rule, `S + O` for payments in the last two cycles. Seven rows worked around the offer's end (choice F). New question 12, because an issuer may waive the loss of grace. Edge and planted defect added |
| F2, surplus | Reworked: 3,373 against 2,985. Own 1,500 streams for each kind of offer | Strict rule taken. No byte. **What it gives up is stated:** for promotional offers it is always the dearer or equal rule (2,985 against 248 at 0%), and for deferred interest the shifting rule was dearer in 336 streams and *cheaper* in 811. The reviewer's 721 of 1,356 comes from other streams. The case for the strict rule is comment 53-2.ii, not that it is cheaper on the whole |
| F3, grace of what joins | 49 / 88, 0 / 1,518, 2,021 / 2,051 by hand | Takes the standard balance's mark. New question 19. Comenity's agreement charges the rest of one of its plans from the first day: stated as evidence against |
| F4, membership without a confirmed approval | Version 7's text: sum and second change with every part | Settled once, in the step that first posts something of the approval, by settlement, in `IN_OFFER`, `APPROVAL.flags` bit 4. It is set for confirmed approvals too, so that one rule serves all. New question 7 |
| F5, accrued interest on returned goods | 5,957 reproduced. Interpretations searched for "deferred interest" with return, refund, credit: nothing settles it. Confirmed | New question 16, both options worked, **given back** recommended. In the worked full returns the result equals that of an account that never bought the goods. No byte needed |
| F6, credit at the close | 203 by hand | Interest is set against a credit in the same step: -12,297 / 0 |
| F7, window after a missing TICK | Followed through the order of settlement | The window begins with the first cycle whose first day lies after the day in which the step's window ends |
| F8, refund beyond its balance | Four cases | Statement parts first, own then other; the rest is surplus and stays. Part of question 14 |
| F9, minimum to the lowest rate | The five agreements read by me, the passages that matter | Said plainly: least favourable order by rate that 1026.53 allows, and practice. The third order (interest and fee first) added as an option with figures. E1 kept |

Other findings: O1 to O11 are all taken into the draft. O4: the ingress is named, no byte spent. O3: exempted, with one further exception found (a request time that lies ahead).

**Corrections to the review.** Petal's agreement is of February 2019, so not all five are from 2016 or 2017; and neither Petal's nor Comenity's names lowest-first as its rule: Petal's says any method, usually interest first, and Comenity's only warns of it. I reworded question 10 accordingly.

### How it was checked

The model was rewritten for the strict rule. It gives every unchanged table of the first draft again. A program that keeps every debit and pays it cent by cent agrees with the rule on slot fields alone in 60,000 random cycles, refunds included. VA1 without its old condition on new debits leaves one split of the statement in 37,440 small cases; in 4,852 of them it leaves open which new debit a surplus covered, which only the ingress shows. Models are in `/tmp/claude-1000/s/932045526554/scratchpad/sr/model/` (`strict.py`, `n.py`, `cases.py`, `c2.py` to `c4.py`). Most figures rest on them; the ones named in the table were also done by hand.

### Numbers

Record kind 16 `RATE_OFFER`; slot kinds OFFER (50 bytes) and OFFER_STATEMENT (42 bytes); `APPROVAL.flags` bit 4 `IN_OFFER`; no other byte or bit on an existing slot. No engine change.

### The questions, 16 before and 20 now

| New | Old | Question | Recommended | Changed |
|---|---|---|---|---|
| 1 | 1 | promotional rate on purchases of a period | yes | |
| 2 | 2 | deferred-interest offer as well | yes | effect on grace named |
| 3 | 3 | penalty rate left out | yes | |
| 4 | 4 | one offer per account and run | yes | |
| 5 | 5 | least amount of a purchase | yes | |
| 6 | 6 | day of the purchase decides | yes | the evening-before case added |
| 7 | | unapproved purchase judged once, at its first charge | yes | **new** |
| 8 | 7 | split by the last statement | yes | |
| 9 | 8 | a surplus stays where it was put | yes | **answer reversed** |
| 10 | 9 | minimum to the lowest rate first | yes | **reworded, sources added** |
| 11 | 10 | purchases keep grace while the offer is carried | yes | sources added |
| 12 | | purchases may lose grace in the last two cycles | yes | **new** |
| 13 | 11 | offer interest stays at the offer's rate | yes | |
| 14 | 12 | refund or dispute credit to its own balance, the excess to the other | yes | widened |
| 15 | 13 | unnamed refund to the higher rate first | yes | |
| 16 | | accrued interest on returned goods given back | yes | **new** |
| 17 | 14 | one cent left charges all | yes | source added |
| 18 | 15 | accrued interest in the next minimum | yes, announced before | sources added |
| 19 | | what joins at the end takes the other purchases' grace | yes | **new** |
| 20 | 16 | an offer runs to its last day | yes | |

### For the neighbouring areas

- **Payments completed** (lands before): needs and assumptions are in "What the neighbours need". It has to keep amount, day and cycle of each payment. It must not assume one balance, one test for grace, or that a payment which completed an offer is final. Its branch had no draft to read.
- **An account that changes during the year** (lands after): can use the two slot kinds for an old balance at an old rate. An offer and an old balance then exclude each other, and a change of the standard rate during a deferred-interest offer needs a rule.
- **Interest**: its page on `cc/v8-text` (`87e16208`) was read this time. VI2 and VI3 change in this area.

### Not closed, and why

- **A payment that completed a deferred-interest offer and comes back after its end:** whether the accrued interest is then charged is left to the text written second. The amount is kept.
- **A dispute opened after a payment of the same cycle was placed:** the draft asks for the disputed amount for each balance and leaves the rest to that area.
- **Current agreements.** To fetch by hand: a present cardholder agreement of a large issuer and one of a store-card issuer. Questions 10, 11, 16, 18 and 19 would gain.
- The agreements were read from the reviewer's downloads, not fetched again; their hashes match those the review prints.
