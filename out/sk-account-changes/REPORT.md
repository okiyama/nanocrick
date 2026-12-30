# An account that changes during the year: report

**Revised: see the section "Revision" at the end. The findings and questions before it are those of the first draft.**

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

---

# Revision (30 December, evening)

Commit `d54a2d63` on `cc/sk-account-changes`, not pushed. **This section replaces the findings and questions above.** There are now two documents:

- `/home/julian/Projects/nanocrick-sk-account-changes/docs/intent/gym/card-year/decisions/account-openings.md`: accounts that open during the year. Written so that a rules text can follow from it.
- `/home/julian/Projects/nanocrick-sk-account-changes/docs/intent/gym/card-year/decisions/account-changes.md`: the credit limit and the request limit, as numbered changes.

No engine change was found necessary for either.

## Two places where the instructions could not be followed as worded

1. **The second rate shows no protected balance.** The instruction for finding 5 said it does. 1026.55(c)(1) defines a protected balance only for a rise by notice under (b)(3), which is barred in the first year (comment 55(c)(1)-2), and `second-rate.md` says itself that none can arise. The draft says: the second rate shows a rate that ends and two balances with two rates; no protected balance is shown anywhere.
2. **A number too far ahead cannot be dead-lettered.** The record reaches its own place only, and nothing at intake knows the highest number. Settlement marks it as refused, in its place, and the run's report counts it.

## Each finding

| # | Checked how | Done |
|---|---|---|
| 1 Cycle day | the table of areas read against the drafts | taken: stated omission with the reasons (choice G); the bridge is an appendix |
| 2 61 and 87 days | recalculated, 828,576 cases: 24 to 61 days, 38.2% above 45, 37.6% skip a month; 87 days behind the late cut. All equal to the reviewer's | corrected in the appendix |
| 3 The table cannot say which day closes | by reading | taken: appendix, "still has to settle" |
| 4 1,052 cents | recalculated from the interest text: 1,442, 2,494, 456 | taken: choice G and appendix |
| 5 Rates | 1026.55(b)(1) to (7) and comments 55(b)(2), 55(b)(4) read in their words | taken: choice H names what is not shown. The reviewer's reason against lowering a rate is right and is case R4 |
| 6 Removed request limit | confirmed in `mid-year-rule-design.md` §5.2 | taken: 65,535 is "no limit" from this version on, case Q6 before and after. Versions 5 and later stay as built |
| 7 Payout after a cut | recalculated; 1026.11 read (the reviewer's copy, hash as in the registry) | new choice E and question 9. The reviewer's rule (each hold against the limit at its approval) needs a fact no slot has; the draft uses one amount stored with the cut |
| 8 One high number | toy model | new choice C, question 4 |
| 9 A number used twice | by reading | the first holds, as before; a mark now shows the contradiction. K1 and K2 reworded, question 5 |
| 10 to 13 | fall with the cycle day | the points are in the appendix |
| 14 Limit of 0 | by reading | range `0 ..= MAX_AMOUNT`, negative is a dead letter; question 8 |
| 15 Definition of D2 (was E2) | right | corrected: debt and holds together |
| 16 The value already in force | — | applied, uses its place |
| 17 How long the old limit lends | right | stated, with the bound |
| 18, 19 LEDGER `30..32`; interest E49 | by reading | in the openings page |

**Where I differ from the review:** comment 7(b)(11)-8 is about regular cycles of two or three months. It does not say that a skipped month after a move is lawful, only that such a month is not forbidden as such. The appendix says so.

Coordinator's call 8 is cases L7 to L10: late clearing, refund, an extension that raises an amount, an extension by 0.

## Questions: account-openings.md (4)

| # | Question | Recommended | Against the first draft |
|---|---|---|---|
| 1 | Accounts open during the year | yes | same |
| 2 | Open from the day in which the settlement hour of the opening ends | yes | same |
| 3 | First statement later than the opening day | yes | same |
| 4 | Check of the ability to pay before an opening left out | yes | new |

## Questions: account-changes.md (17)

| # | Question | Recommended | Against the first draft |
|---|---|---|---|
| 1 | A changed credit limit is worth a version | yes, unless time is short | same (4) |
| 2 | Numbered places, eight | yes | same (5) |
| 3 | The higher number wins | yes | same (6) |
| 4 | A change is refused when three or more numbers before it are missing | yes | **new** |
| 5 | A number used twice: the first holds, with a mark | yes | **new** |
| 6 | A limit holds from the next settlement step | yes | same (7) |
| 7 | A limit below the debt or the approvals changes neither, no fee | yes | same (8) |
| 8 | A credit limit of 0 is allowed | yes | **new** |
| 9 | After a cut, purchases approved before it do not stop a payout | yes | **new** |
| 10 | Regulation B notice left out | yes | split from (9) |
| 11 | Ability to pay before a rise left out | yes | split from (9) |
| 12 | Request limit changed by the same message | yes, only with 1 | same (13) |
| 13 | Removed means as if there had never been a limit | yes | **new** |
| 14 | Lowered below the count: refuse until the next statement | yes | same (14) |
| 15 | The cycle day stays for the whole run | yes | **reversed** (10; 11 and 12 fall) |
| 16 | Changes of a rate left out | yes | same answer, **other reason** (16) |
| 17 | Suspension left out | yes | same (15) |

Least certain: 4 (the number three is a guess, and it refuses some genuine changes) and 9 (case Y2: the issuer pays out what the old limit covered).

## Numbers and bytes

- Openings: LEDGER `30..32`, nothing else.
- Changes: record kind 21, one slot kind (it uses `40..48` for the open holds at a cut, written by settlement), one run parameter.

## What other areas should hear

- **Credit balance:** nothing to change now. The version with the changes restates its rule O3 and its invariant after a payout. After a cut its rule on mistaken refunds (H4) refuses more often.
- **Interest:** the rule that an account is open on all days its step closes (E49) is restated by the openings version. No money follows.
- The needs named above for credit balance, second rate, interest and disputes fall away with the moved cycle day.

## Checked with toy models, not with the card year's code

Scripts in `/tmp/claude-1000/s/932045526554/scratchpad/acctchg/calc/` (`rev.py`, `num.py`).

- Openings: 3,000 random accounts with and without missing TICKs. The exact count of statements held each time it was checked, and nothing differed from today's rule where the account opened before the range and no TICK was missing.
- Numbers: five changes in all 120 orders with every placement of TICKs (1,920 runs). The value in force was always that of the highest number not refused; 504 runs had a refused change.
- Payout: 200,000 random cases with one cut. A payout never left more owed and held than the old limit. Several cuts were tried in one case only.

## Not closed, and why

- The number three in choice C, the eight places and all generator rates have no source.
- Whether issuers set a lowered limit against a credit balance: no source was looked for beyond the regulation.
- `second-rate.md` was read only in the passages on 1026.55 and on accounts that are not open (it refuses an offer for one, for good).
- Tokens was read in the first draft, not in a later revision.
- No build or test was run, and no second cold reader has seen the revision.
