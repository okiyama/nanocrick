# An account that changes during the year: report

Draft: `/home/julian/Projects/nanocrick-sk-account-changes/docs/intent/gym/card-year/decisions/account-changes.md`, branch `cc/sk-account-changes`, commit `17d2b897`, on `cc/v5` at `c73a4fde`. Not pushed. Documents only; no build or test was run.

**Engine change: none found necessary.** This rests on the design texts and on a look at the card year's settlement code, not on a reading of `crates/**`.

## Finding: what is worth building, in order

| # | Part | Finding |
|---|---|---|
| 1 | Openings during the year, opening day stored | A small version of its own. Keep it even if time is short |
| 2 | Credit limit raised, lowered | Worth a version for the proof alone (first message whose order decides). No published rule needs it |
| 3 | Cycle day moved | Same version as 2 |
| 4 | Request limit raised, lowered, removed | Only as a rider on 2 |
| 5 | Token or virtual card suspended, resumed | Stated omission |
| 6 | Rate changed | Stated omission |

If time is short, drop 2 to 4 together. No money is wrong without them.

This departs from the triage's proposal in three ways: two versions instead of one, no suspension, no rate.

## Questions for Julian

| # | Question | Recommended |
|---|---|---|
| 1 | Accounts open during the year, in a small version of its own | yes |
| 2 | Open from the day in which the hour of its opening ends | yes |
| 3 | First statement on a later day than the opening | yes |
| 4 | A changed credit limit is worth a version, though no published rule needs it | yes, unless time is short |
| 5 | Numbered places, eight per account and run, a ninth rejected | yes; the eight is a guess |
| 6 | Highest number wins, a late lower one has no effect | yes; house rule |
| 7 | A limit holds from the next settlement step | yes; an issuer would act at once |
| 8 | A limit below the debt leaves approvals standing, no fee | yes |
| 9 | Regulation B notice and ability-to-pay check left out | yes, stated |
| 10 | The cycle day may move | yes |
| 11 | After a move the next close waits for the old due day and a new month | yes; **least certain, no source on how issuers bridge the gap** |
| 12 | One move per billing cycle, a second waits | yes; house rule |
| 13 | Request limit changed by the same message | yes, only with 4 |
| 14 | Request limit lowered below the count: refuse until the next statement | yes; house rule |
| 15 | Suspension left out | yes |
| 16 | Rate changes left out, "the card year never raises a rate" | yes |

## Numbers and bytes: needed, and found free

- First version: two of LEDGER `28..32` (free, **held by the coordinator**; needs a grant). Nothing else.
- Second version: record kind 21 (held for this area), one slot kind, one run parameter (`Q`, 0 to 255, default 8; 512 bytes per account). `slot_count` changes, so **no change into it in mid-year**.
- No response code, approval state, `legs` or `flags` bit, and no byte of AUTH, STATEMENT or APPROVAL.
- Settlement would write `credit_limit`, `cycle_day` and `request_limit` on AUTH, which only intake writes today. `NC-GYM-CARD-RULES-SETTLE-022` and `NC-GYM-CARD-ENGINE-TICK-037` need restating, as do V6, VL1, VL2, VL4, VL5 and `NC-GYM-CARD-RULES-STMT-008`.

## What other areas should hear now

- **Credit balance:** counting six statements can pay later than six months after a moved cycle. Count calendar months between closing days.
- **Second rate:** six cycles can be up to four days shorter than six months after a move. End an offer by date.
- **Interest:** its proof that a sum fits 64 bits counts 31 days a cycle. With 61 the stated bound no longer proves it.
- **Disputes:** a stored last day has to be computed again when a move brings a close forward.

These matter only if question 10 is answered yes.

## Sources

Regulation text: eCFR versioner service, issue of 2026-12-22.

| Source | How read |
|---|---|
| 12 CFR 1026.2(a)(4), 1026.5, 1026.9(c)(2) and (g), 1026.51, 1026.55 | as text |
| 1026.7 | (b)(11) as text; the rest searched |
| 1026.6 | searched, not read whole |
| 1026.12 | (b) as text |
| 1026.56 | section as text; its comments in part |
| 1002.2(c), 1002.9(a) (Regulation B) | as text |
| Supplement I | comments 2(a)(4); 5(b)(2)(ii)-1 to -6; 7(b)(11)-1 to -9; 9(c)(2)-1 to -4; 9(c)(2)(i), (iii); 9(c)(2)(v)-1 and part of -2; 51(a)(1)(i)-1 to -3; 55(b)-1 to -5; 55(b)(3)-1 to -7; 55(c); 55(d) |
| Card-network manual, 9 June 2026 | searched for "credit limit", "credit line", "suspend"; nothing on account changes |

Supplement I and 1026.11 were refused with 429 (too many requests). 1026.11 was not fetched again and not read; the draft names its six months from the credit-balance draft. For Supplement I, I used the copy another session had fetched; its SHA-256 equals the registry's.

The files for 1026.2, .5, .7, .12 and .55 match the registry of `card-year-design.md` §8.2. SHA-256 of those it does not hold:

- 1026.6 `1317bd9301b8bf98f6ac270be694d9700e532a13bb89105394e08f97a1105309`
- 1026.9 `b8138c272d7d7d3c0ff9383000a574cb736fcf96152790085fa6c903d18f344b`
- 1026.51 `3c406116cd9b9b036ca75dd7d1029540bced8a015bdea76e9d514c34181dc03f`
- 1002.2 `199ede030254d4e57aadd78d83bad96c93eb5a6cf93025efd7a2806d3165fbbe`
- 1002.9 `34cbda7be6c3f3479a6b020be68b823f7a340fb47cc30be800ce78e96d40a5c0`

**To fetch by hand:** nothing the draft needs. Useful for questions 7 and 11: a large issuer's cardholder agreement or help page on changing a due date. None was looked for.

## How the cases were worked

- Cycle-day cases M1 to M6, and the opening cases' dates: small Python scripts in `/tmp/claude-1000/s/932045526554/scratchpad/acctchg/calc/`.
- F3 over all 27,216 pairs of closing day (2027 to 2029) and new day: moved cycles of 24 to 58 days, due day 23 to 26 days after the close, never two closes in a month. The longest first cycle is 61 days.
- "Highest number wins": 20,000 random arrival orders with repeats and waiting moves; the final value was always that of the highest number. This is a toy model, not the card year.
- Money in L1 to L6, N1 to N6 and Q1 to Q6: by hand.

## Rested on and not verified

- The free bytes follow from the allotment and other areas' drafts, several of them unaccepted.
- That settlement may write any AUTH byte: from `engine-design.md` §4.3, not tried.
- That no published rule needs a changed limit shown: from the sections above, not from the whole of Regulation Z, state law or issuers' agreements.
- Interest was read on `cc/v8-text` at `87e16208`, disputes in its provisional text; the interest bound was recomputed only from that text's own figures.
- All rates of occurrence for the generator are invented.
- No cold reader has read the draft.
