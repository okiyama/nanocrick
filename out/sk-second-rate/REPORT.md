# Second interest rate and payment allocation: report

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
