# Notes: text of limits by entry method and giving back (rules version 20)

Worktree `/home/julian/Projects/nanocrick-entry-text`, branch `cc/entry-text`, base `ace46660`.

## Checked on the base

- AUTH `39` is free: stand-in ends at `38` (`standin_count`), and `TOKEN-073` (V13) names 6 to 7, 39 and 46 to 47 as reserved.
- Bit 7 of APPROVAL byte 1 is free: `front-of-path-design.md` keeps it for limits by the way a card was presented.

## Outside texts, read as text by me

- Transaction Processing Rules, 9 June 2026: 2.2 (Europe), 2.2.2 (global, Europe, US), 2.8, 2.11.3, 3.1.1, 3.1.2, 3.2, 3.3.1 (part), 7.6, 7.6.1. Whole text searched: the word "floor" occurs 0 times. 3.1.1: a typed number is no sufficient proof of card presence in a fraud dispute. 3.1.2: for the debit brand the issuer is not responsible for a typed purchase that was fraudulent. 3.3.1: every purchase goes online but chip purchases approved offline up to USD 200, and some devices. 2.2.2 US: for credit programs stand-in limits at or above the network's defaults; only debit may go lower. 7.6: a chip terminal completes by the chip; the liability shift is left to the Chargeback Guide.
- Security rules: "floor limits" once, in what a specialty merchant's registration describes. No figure. The share of typed numbers above an acquirer's threshold is a sign of fraud; threshold is the acquirer's.
- Min/max fact sheet, February 2015: a US merchant may set a minimum of up to 10 dollars for credit; a maximum only for government and three kinds of schools. It binds merchants and says nothing of an issuer's ceiling.
- 12 CFR 1026.12(b), comments 12(b)(2)(iii)-1 to -3 (eCFR, issue 2026-12-22).
- No text gives an issuer's figure by entry method.

## Giving back: the cases, by hand, before any model

Card limit 10,000, approvals of the virtual card, settlement hourly, hold 7 days, unless said. "Left" after each step.

| # | Steps | Arithmetic | Left |
|---|---|---|---|
| 1 | 8,000 approved; confirmed; charged 6,000 in a later step | 10,000 - 8,000 = 2,000; confirming 0; use 8,000 to 6,000: + 2,000 | 4,000 |
| 2 | the same, all in one step | decision 2,000; the step: confirming 0, + 2,000 | 4,000 |
| 3 | 8,000 approved, charged 8,000 | use 8,000 to 8,000 | 2,000 |
| 4 | 8,000 approved, charged 9,500 | 2,000 - 1,500 | 500 |
| 5 | 8,000 approved, charged 10,500 | 2,000 - 2,500 | -500; a request of 1 cent gets 10 |
| 6 | 8,000 approved, hold ends | 2,000 + 8,000 | 10,000 |
| 7 | as 6, then charged 8,000 after all | 10,000 - 8,000 | 2,000 |
| 8 | as 6, 5,000 approved, the 8,000 charged late, the 5,000 ends | 10,000; 5,000; -3,000; 2,000 | 2,000 |
| 9 | single use, 8,000 approved, charged 6,000 | 2,000 + 2,000; the card stays ended | 4,000, next request 9 |
| 10 | card ended by a record while 8,000 is held; the hold ends | 2,000 + 8,000 | 10,000, ended |
| 11 | record and charge of 4,000 in step 1, decision 4,000 in step 2 | - 4,000 = 6,000; - 4,000 = 2,000; step 2 finds the approval closed: + 4,000 | 6,000 |
| 12 | decision 4,000 and charge 1,000 in step 1, record in step 2 | 6,000; charge before the record leg: no mark | 6,000 (exact would be 9,000) |
| 13 | charge 4,000 in step 1, decision and record 4,000 in step 2 | no mark: - 4,000 only | 6,000 (exact) |
| 13b | as 13 if the mark were set all the same | - 4,000, + 4,000: a merchant who charges first is never limited | 10,000 (wrong) |
| 14 | 200,000 declined for funds, then charged 3,000 | 0 for the decline; - 3,000 | 7,000 |
| 15 | limit 99,999,999; 99,999,999 approved and charged; 22 declined, each charged 99,999,999 | 0; 21 x = -2,099,999,979; the 22nd to -2,199,999,978, below the lowest | -2,147,483,648 |
| 16 | decision by the card itself 5,000, record says virtual 5,000, hold ends | 10,000; + 5,000 | 15,000 |
| 17 | decision virtual 100, record virtual 9,000, hold ends | 9,900; + 9,000 | 18,900 |
| 18 | limit 99,999,999; decision virtual 100, record 99,999,999, hold ends | 99,999,899 + 99,999,999 | 99,999,999 (upper stop) |
| 19 | 3,000 and 4,000 approved; 3,000 charged 1,000, the 4,000 ends | 3,000; + 2,000; + 4,000 | 9,000 |
| 20 | 8,000 approved, the record leg never comes | nothing says that it was the virtual card | 2,000 for good |
| 21 | never issued: request 9, then charged 500 | no card, nothing moves | 0 |
| 22 | late request 5,000 (code 7), charged 500 all the same | 0; - 500 | 9,500 |

The yearly figure by hand: a hold confirmed by the step at midnight ends at the first day-closing step 7 x 86,400 s or more later, so at midnight 7 days on. The next approval is in the hour after it, confirmed one hour later, and that hold ends at midnight 8 days after. Confirmed at day 0, then ends at 7, 15, 23, ... 7 + 8k. In 366 days with the last approval before the end: 1 + floor((365 - 7) / 8) + 1 = 46 approvals; 460,000 cents.

## Bound on a thief, by hand

A purchase of x costs c = 1 + x div 10,000, so x <= 10,000 c - 1. k purchases with sum of c <= 100 are together at most 1,000,000 - k. k = 1 needs x = 999,999, above every ceiling; with on file at most 99,999... 100,000 costs 11 and is the ceiling; 99,999 costs 10. Ten of 99,999: 999,990. Fewer than ten purchases of at most 100,000 are at most 900,000. So the most is 999,990.

## Second part of the work, 30 December, after 18:00

- Shared edits applied by `shared_edits.py list` from `ace46660`; the diff read through afterwards. 147 old lines have another wording, 61 of them `[x]`, all in lists only (`changed-lines.md`).
- Four misreadings did not show everywhere. One broke no example (a token sets the mark): E15 states two `presentation` bytes, by hand 2 + 32 = 34 and 5 + 64 = 69. Three showed on no stream: the form `stops` of `entry_streams.py` is for them, one seed in twenty.
- The run of 56 misreadings over 60 streams was made with the streams as they were before `stops`; seeds 14, 34 and 54 differ from today's. The four that were missed were run again with today's files (`stops.py` in scratch): each shows on seed 14 or 34 or, for the token, on 32 of the 60 seeds and in E15.
- Table of mutants: "missed" now means silent over every example that breaks.
- Kind 90 trips the function `w23` of `tokens_world.py`, which reports differing legs. In the documents that is W9, as for kind 80; the column "Breaks" stays.

## Fix round, 30 and 31 December

- By hand for E45: no ceilings, no points; request 0, then 17 (out of reach: 17 >= 1 + 16), then 1: `network_next` 2, log `0x11`.
- The reach by hand: a claimed request may have `network_next + 15` at most, so with N = 256 a walk to 255 takes numbers 15, 31, ..., 255: 16 requests; N = 2,048: 128.
- A silent issuer across a close: 999,990 + 50,000 on each side: 2 x 1,049,990 = 2,099,980 cents, 13 approvals a side.
- The run of 30 December, 21:17 to 21:31, ended before the suspend of 21:43 and is not used; everything was run again on 31 December.

## Last round, 31 December

By hand before the models: E24 account 1: 100 - 40 = 60; the step takes 10 for the charge and gives 40 back: 90, `presentation` 6 + 64 + 128 = 198. E44: 100 - 80 = 20; + 80 - 95: 5. E46: no mark, 20 and 20, `presentation` 70.
