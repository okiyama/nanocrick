# Joined models, part 2

Branch `cc/line-model`. All in `gym/card-year/third-model/joined/`; no document changed. Python only, no Rust.

## In short

- Of 88 wrong readings in model A, 79 are noticed by a worked example, 8 more by a case or a stream, 1 by nothing. Of 15 in model B, 13 by an example, 2 by a case or a stream.
- 26 cases by hand and 9 more for the smallest streams: both models agree with every one. **No disagreement, and no place found where the text does not decide.**
- Neither model was changed. The five `vectors.json` are made again.
- The set `standin-parts` as drafted does not reach its floor: row 5 is empty. Three values changed, and it does.

## 1. Wrong readings (`joined_misread.py`)

Each is one or two text replacements in the model, which is then played against:

- *Example*: every worked example of the 13 pages, of the plant's version and later.
- *Case*: part 1's 15 cases and my 26.
- *Folder streams*: 20 seeds of each of the 12 folders' generators (what part 1's `compare` runs by default), state and outputs after every record, against the other model unplanted.
- *Joined streams*: 60 hostile and 24 well-formed streams of `joined_streams.py`, in which versions 6 to 21 meet.

Each column gives the first that notices; `-` is none. A stream is `folder seed`.

### Model A, 88 plants

| Sentence | Version | Plant | Example | Case | Folder streams | Joined streams |
|---|---|---|---|---|---|---|
| LIFE-118 | 7 | a part before the advice leaves it waiting | stand-in-complete S104 | interest on a part before the advice | front-of-path 2 | make 1 |
| LIFE-086 | 7 | the first part ends every approval by the network | - | part and advice in one window | - | make 2 |
| LIFE-072 | 7 | a part is posted before the advice of its window is read | stand-in-complete 68 examples of version 6 at version 17 | part and advice in one window | approval-parts 2 | make 1 |
| LIFE-119 | 7 | a reversal that waited for the advice ends the approval | - | - | - | make 5 |
| STANDIN-061 | 6 | the term of an approval by the network runs from the request | stand-in-complete S74 | term from the advice | stand-in 2 | make 1 |
| LIFE-118 | 7 | the network gets its count back when a part comes before the advice | stand-in-complete 68 examples of version 6 at version 17 | part before the block ends | front-of-path 11 | make 1 |
| LIFE-091 | 7 | over-cleared is marked beside no-approval too | front-of-path F25 | refused | approval-parts 1 | make 1 |
| LIFE-091 | 7 | over-cleared compares with the requested amount | approval-parts B4 | over cleared by a later reversal | approval-parts 4 | make 1 |
| LIFE-086 | 7 | a part renews the term | approval-parts P1 | - | approval-parts 6 | make 2 |
| LIFE-067 | 7 | reversals add up | approval-parts B3 | - | approval-parts 2 | make 1 |
| LIFE-078 | 7 | a purchase in parts is counted once | approval-parts P1 | - | approval-parts 2 | make 1 |
| LIFE-087 | 7 | without a final part an ended approval is reversed | approval-parts P8 | over cleared by a later reversal | approval-parts 4 | make 1 |
| LIFE-119 | 7 | a whole reversal ends an approval that waits for its advice | approval-parts B19 | taken back and reported after the block | - | make 1 |
| LIFE-082 | 7 | after-end is not set beside no-approval | approval-parts P12 | interest on a part before the advice | approval-parts 2 | make 1 |
| STANDIN-066 | 6 | an advice takes the mark no-approval away | stand-in-complete S109 | interest on a part before the advice | stand-in 2 | make 1 |
| STANDIN-044 | 6 | the request limit binds the network | stand-in-complete S112 | - | stand-in 2 | make 1 |
| STANDIN-069 | 6 | the count of the day starts again at every step | year-change J01 | changed year repeat | stand-in 0 | make 1 |
| STANDIN-042 | 6 | a request that is not routed does not reach the network | stand-in-complete S94 | - | stand-in 0 | make 1 |
| STANDIN-052 | 6 | an approval beyond the log uses nothing of the day | front-of-path F23 | late beyond the log | year-change 11 | make 16 |
| SWITCH-062 | 6 | a repeat after the change is not asked of the network | year-change J02 | changed year repeat | year-change 0 | - |
| SWITCH-063 | 6 | a repeat in time after the change is not seen by the network | year-change J13 | - | year-change 0 | - |
| SWITCH-064 | 6 | only an effective TICK levels the changed year | year-change J08 | - | year-change 2 | - |
| SWITCH-064 | 6 | only open accounts are levelled | year-change J05 | - | year-change 7 | - |
| INTEREST-020 | 8 | money of a late step is owed from the first day it closes | interest E28 | late step with a refund | interest 2 | make 2 |
| INTEREST-020 | 8 | money of a step at midnight is owed from the next day | interest E26 | late step at midnight | interest 0 | make 2 |
| REFUND-086 | 9 | what refunds gave back of the step stays out twice | refunds-interest RI11 | refund in one late step over the close | refunds 3 | make 13 |
| REFUND-086 | 9 | the refund comes off the money of the step first | - | - | - | - |
| REFUND-085 | 9 | a free cycle does not see refunds | refunds-interest RI2 | surplus of refunds | refunds 3 | make 3 |
| REFUND-085 | 9 | a free cycle sees the whole of each refund | refunds-interest RI7 | unnamed refund in a free cycle | refunds 3 | make 3 |
| REFUND-039 | 9 | a refund takes the money of the running cycle first | refunds-interest RI10 | surplus of refunds | refunds 7 | make 14 |
| REFUND-039 | 9 | the older money of a purchase can be refunded twice | refunds RF19 | surplus of refunds | refunds 15 | - |
| REFUND-041 | 9 | no-approval counts as not posted | - | refund before the charge | refunds 5 | make 3 |
| REFUND-042 | 9 | a refund of all that was posted is too much | refunds RF1 | refund after the due day in its step | refunds 5 | make 13 |
| REFUND-044 | 9 | after-test looks at the day of the step | refunds RF15 | refund after the due day in its step | refunds 3 | make 53 |
| REFUND-046 | 9 | a refund does not lower what must be paid | refunds RF1 | surplus of refunds | - | regular 18 |
| REFUND-048 | 9 | the late fee is bounded by the minimum of the statement | refunds RF3 | due test after a refund missed | - | - |
| REFUND-088 | 9 | the full balance is that of the statement | refunds-interest RI1 | surplus of refunds | refunds 17 | make 4 |
| REFUND-089 | 9 | interest from the cut on is on the whole statement | refunds-interest RI5 | due test after a refund missed | - | make 4 |
| REFUND-037 | 9 | a refund comes off the purchases of the cycle | refunds-interest RI2 | refund in one late step over the close | refunds 3 | make 3 |
| REFUND-036 | 9 | the day of a refund is the day of the step | refunds RF12 | - | refunds 3 | make 3 |
| REFUND-031 | 9 | what was posted in an older cycle counts as of this one | refunds-interest RI10 | surplus of refunds | refunds 1 | make 3 |
| INTEREST-051 | 8 | a charged cycle does not follow a missed one | refunds-interest RI6 | refund after the close | interest 2 | make 4 |
| INTEREST-026 | 8 | the late fee is in the balance of its own day | interest E22 | - | refunds 16 | - |
| INTEREST-032 | 8 | the due day is not among the days from the cut | refunds-interest RI2 | interest on the networks approval | interest 2 | make 4 |
| INTEREST-054 | 8 | the interest is not in the minimum payment | refunds-interest RI8 | - | interest 2 | make 4 |
| INTEREST-031 | 8 | a purchase charged before its advice bears no interest | - | - | front-of-path 2 | make 2 |
| FRONT-030 | 10 | a wrong keyed value uses its request number | front-of-path F01 | refused | front-of-path 0 | make 7 |
| FRONT-040 | 10 | the approval keeps the claim of the wrong kind | front-of-path F06 | - | front-of-path 0 | make 4 |
| TOKEN-033 | 12 | an account that is not open says so of a bad token too | tokens T27 | - | tokens 5 | make 23 |
| TOKEN-040 | 12 | the network answers for a virtual card | tokens T18 | mark | tokens 1 | make 5 |
| TOKEN-051 | 12 | only the plain single-use card ends with its use | tokens T15 | - | entry-limits 16 | make 17 |
| TOKEN-057 | 12 | a number ends with the first day of its last good month | tokens T30 | - | tokens 1 | make 5 |
| TOKEN-029 | 12 | a token of a merchant file is good at any merchant | tokens T02 | - | tokens 1 | make 24 |
| TOKEN-045 | 12 | a bad number uses no place of the request limit | card-numbers N04 | - | tokens 1 | make 6 |
| STANDIN-119 | 17 | every day of a block allows what the first does | stand-in-complete S89 | block over a late step | stand-in-complete 16 | make 8 |
| STANDIN-125 | 17 | an overtaken request in time marks the block | stand-in-complete S94 | - | stand-in-complete 5 | - |
| STANDIN-124 | 17 | only a request that the credit covers marks the block | stand-in-complete S73 | - | stand-in-complete 0 | make 16 |
| STANDIN-125 | 17 | a bad token marks the block | - | mark | entry-limits 1 | make 7 |
| STANDIN-148 | 17 | a late step is one day of the block | stand-in-complete S98 | block over a late step | stand-in-complete 9 | make 16 |
| STANDIN-148 | 17 | a block has three days | stand-in-complete S89 | taken back and reported after the block | stand-in-complete 2 | make 7 |
| STANDIN-151 | 17 | a late yes is not known to the issuer | stand-in-complete S73 | late yes of another amount | - | make 16 |
| STANDIN-153 | 17 | only a waiting approval is marked unreported | stand-in-complete S109 | part before the block ends | stand-in-complete 11 | make 7 |
| STANDIN-151 | 17 | the block is compared after reversals | - | late yes after a reversal and a part | - | make 16 |
| STANDIN-129 | 17 | a late yes does not look at the request limit | stand-in-complete S112 | - | stand-in-complete 2 | make 33 |
| STANDIN-142 | 17 | a late yes waits for the advice as well | stand-in-complete S73 | late yes | stand-in-complete 16 | make 16 |
| STANDIN-136 | 17 | an advice of another amount counts | stand-in-complete S106 | - | stand-in-complete 0 | make 7 |
| STANDIN-141 | 17 | a late yes is not in the sum of the window | stand-in-complete S73 | - | stand-in-complete 2 | make 16 |
| STANDIN-139 | 17 | the block starts at the first request after the step | stand-in-complete S73 | late yes of another amount | stand-in-complete 0 | make 7 |
| ENTRY-059 | 20 | a proven request can be out of reach | entry-limits E36 | late yes | entry-limits 4 | make 16 |
| ENTRY-058 | 20 | the reach is fifteen | entry-limits E36 | fifteen dead letters | entry-limits 2 | make 26 |
| ENTRY-058 | 20 | the reach is counted from the window | entry-limits E04 | silence until the step | entry-limits 2 | make 16 |
| ENTRY-058 | 20 | a late request is never out of reach | entry-limits E36 | late yes | entry-limits 7 | make 7 |
| ENTRY-013 | 20 | a late request uses points | entry-limits E07 | - | entry-limits 0 | make 8 |
| STANDIN-132 | 20 | a late yes uses points | - | late yes | - | make 16 |
| ENTRY-029 | 20 | a virtual card gets back what is charged | entry-limits E19 | virtual card taken back | entry-limits 1 | make 7 |
| ENTRY-031 | 20 | an approval that comes after the charge gives nothing back | entry-limits E23 | charge before the answer | entry-limits 14 | - |
| ENTRY-029 | 20 | a hold that expires is not given back | entry-limits E21 | virtual card expires | entry-limits 14 | make 16 |
| ENTRY-029 | 20 | a reversal is not given back | - | virtual card taken back | - | - |
| ENTRY-006 | 20 | the cost is rounded up | entry-limits E02 | virtual card taken back | entry-limits 2 | make 16 |
| ENTRY-012 | 20 | a bad virtual card uses no points | entry-limits E06 | numbers that are not good | entry-limits 1 | make 16 |
| ENTRY-013 | 20 | a proven request uses points | entry-limits E01 | - | entry-limits 0 | make 8 |
| ENTRY-016 | 20 | the entry limits come before the request limit | entry-limits E13 | - | entry-limits 2 | - |
| ENTRY-027 | 20 | a purchase that was charged before its record is marked too | entry-limits E24 | - | entry-limits 12 | make 17 |
| ENTRY-008 | 20 | an overtaken request can pass the entry test | entry-limits E08 | - | entry-limits 7 | - |
| NUMBER-015 | 21 | an end binds its number | card-numbers N05 | end before the issue 21 | card-numbers 10 | - |
| NUMBER-012 | 21 | an end settles nothing | card-numbers N05 | end before the issue 21 | card-numbers 2 | make 17 |
| NUMBER-014 | 21 | a number goes to its last account | card-numbers N07 | - | card-numbers 2 | - |
| NUMBER-019 | 21 | a leg that names a slot is taken when its number is known | card-numbers N18 | - | card-numbers 11 | - |

Noticed by an example 79, by a case 56, by the folder streams 77, by the joined streams 72.

### Model B, 15 plants

| Sentence | Version | Plant | Example | Case | Folder streams | Joined streams |
|---|---|---|---|---|---|---|
| LIFE-086 | 7 | the first part ends every approval by the network | - | part and advice in one window | - | make 2 |
| LIFE-119 | 7 | a reversal that waited for the advice ends the approval | - | - | - | make 5 |
| STANDIN-061 | 6 | the term of an approval by the network runs from the request | stand-in-complete S74 | term from the advice | stand-in 2 | make 1 |
| LIFE-091 | 7 | over-cleared is marked beside no-approval too | front-of-path F25 | refused | approval-parts 1 | make 1 |
| REFUND-039 | 9 | a refund takes the money of the running cycle first | refunds-interest RI10 | surplus of refunds | refunds 7 | make 14 |
| REFUND-086 | 9 | what refunds gave back of the step stays out twice | refunds-interest RI11 | refund in one late step over the close | refunds 3 | make 13 |
| REFUND-046 | 9 | a refund does not lower what must be paid | refunds RF1 | surplus of refunds | - | regular 18 |
| REFUND-044 | 9 | after-test looks at the day of the step | refunds RF15 | refund after the due day in its step | refunds 3 | make 53 |
| TOKEN-040 | 12 | the network answers for a virtual card | tokens T18 | mark | tokens 1 | make 5 |
| STANDIN-151 | 17 | a late yes is not known to the issuer | stand-in-complete S73 | late yes of another amount | - | make 16 |
| ENTRY-058 | 20 | the reach is fifteen | entry-limits E36 | fifteen dead letters | entry-limits 2 | make 26 |
| ENTRY-059 | 20 | a proven request can be out of reach | entry-limits E36 | late yes | entry-limits 4 | make 16 |
| ENTRY-031 | 20 | an approval that comes after the charge gives nothing back | entry-limits E23 | charge before the answer | entry-limits 14 | - |
| NUMBER-012 | 21 | an end settles nothing | card-numbers N05 | end before the issue 21 | card-numbers 2 | make 17 |
| SWITCH-062 | 6 | a repeat after the change is not asked of the network | year-change J02 | changed year repeat | year-change 0 | - |

### Findings: nine sentences that no worked example holds

Ordered by what the misreading moves. "Part 1" is what part 1 had: its 15 cases and the folder streams. The tables are in annex A; each is checked on both models, and on the planted one, by `joined_least.py`.

| Sentence | Misreading | What it moves in the smallest stream | Part 1 notices | Now noticed by |
|---|---|---|---|---|
| LIFE-119 | a partial reversal that waited for the advice ends the approval | a hold of 15,000 is never made | no | joined streams, `standin-parts` |
| LIFE-086 | the first part ends an approval by the network | a hold of 8,000 is freed | no | hand case, joined streams, `standin-parts` |
| ENTRY-029 | a reversal gives the virtual card nothing back | 8,000 of the card's limit | no | hand case, W01 to W11 |
| STANDIN-125 | a bad token marks the block | the network's count of 10,000 ends at midnight, not on day 4 | yes, `mark` | the same |
| INTEREST-031 | what is charged before its advice bears no interest | 20,000 cent-days a day | yes, streams | the same, `standin-interest` |
| REFUND-086 | a refund is taken off the money of the step first | 2,000 cent-days | no | **only `joined_least.py`** |
| STANDIN-151 | a block is compared after reversals | a false break | no | hand case, joined streams |
| STANDIN-132 | a late yes uses points | 2 points | yes, `late_yes` | the same |
| REFUND-041 | no-approval counts as not posted | a false mark | yes, streams | the same |

The brief asked for the ten that move the most money among those that nothing notices. Only nine escape the examples, so all nine have a stream. I propose the eight without W01 as new examples.

## 2. Independence (`joined_hand.py`)

26 cases, 400 values with 8 checks of pairs of a changed year. Each expected number raised by one: 258, all noticed (model A).

How independent they are: I planned the cases and mostly calculated them from the requirement lines before I opened a function of either model. Before I wrote the final file I had seen part 1's cases and check, the first 110 lines of `joined_a.py` (its tables of parameters, fields, records and rules) and the readers' pages, so their cases were known to me.

| Case | Sentences and working | Outcome |
|---|---|---|
| term from the advice | STANDIN-061, LIFE-117: the term runs from the step that took the advice. 3 Jan 13:00 + 7 days = 10 Jan 13:00, so the first step that closes a day and is as late stands on 11 Jan 00:00 | both agree |
| late yes of another amount | STANDIN-131, -141, -143: the window counts 15,000, the hold is 20,000, so the account breaks once in recon_breaks; term from 1 Jan 10:00, ends 9 Jan 00:00. STANDIN-151: 20,000 known of 20,000 | both agree |
| part and advice in one window | LIFE-072, -074, -085: confirm first: hold 20,000, posted 12,000, rest 8,000 | both agree |
| taken back and reported after the block | LIFE-119, STANDIN-148, -149, -151, -153, -155: days 1 to 4, ends 5 Jan 00:00; nothing known of 1; UNREPORTED stays; the advice then opens 20,000 and releases it in one step: REVERSED | both agree |
| taken back then charged | LIFE-075, -080, -082, -091: NO_APPROVAL, never OVER_CLEARED beside it; the second part adds AFTER_END | both agree |
| surplus of refunds | REFUND-039: e = 10,000, c = 6,000. First 12,000: min(6,000, 12,000 - 10,000) = 2,000. Second 9,000: T = 12,000, T_new = 2,000: min(4,000, 9,000 - 0) = 4,000. Third: min(0, ...) = 0. REFUND-085: two days at 6,000, then 6,000 - 6,000 | both agree |
| late step with a refund | REFUND-086: S is 06:00, so u = min(30,000, 30,000 - 10,000) = 20,000 on every closed day: 30,000 - 10,000 - 20,000 = 0; the next day 20,000 | both agree |
| late step at midnight | REFUND-086: u = 0 for the last closed day alone: 0 + 0 + 20,000 | both agree |
| refund before the charge | REFUND-039, -041, -042: nothing posted: marks 2, new 0; then T = 5,000, T_new = 0, e = 0: min(20,000, 18,000 - 0) = 18,000; 20,000 < 23,000: OVER_REFUNDED. LIFE-118: posted without the advice | both agree |
| virtual card taken back | ENTRY-027, -029: 25,000 - 10,000 = 15,000; use 10,000 -> 6,000 -> 5,000 gives back 4,000 and 1,000; cost 1 + 1 stays | both agree |
| virtual card expires | ENTRY-029: use 10,000 -> 3,000 at the expiry gives back 7,000; a part of 2,000 after the end takes 2,000 | both agree |
| charge before the answer | ENTRY-029, -031: posted 5,000 while PENDING: -5,000; approved 10,000: -10,000; the code 1 for a purchase that is no longer PENDING gives 10,000 back: 25,000 - 5,000 | both agree |
| out of reach | ENTRY-058, -059, -011: 17 >= 1 + 16 is dropped, 16 is not; then 17 <= 17 + 15 is applied, beyond the log, and costs a point | both agree |
| late beyond the log | ENTRY-059, STANDIN-122, -126, -139, -151, -153: a proven one is approved by the network without an answer: a block opens, code 15; at the end 0 known of 1: a break, and no UNREPORTED, whose code must be 6 | both agree |
| numbers that are not good | ENTRY *limited*, -007, -012, -013, -016; STANDIN-124, -125: a bad virtual card uses points and marks the block, a bad token neither | both agree |
| changed year repeat | SWITCH-062, -063, -064, STANDIN-035: a repeat before the first TICK is asked of the network: 10,000 + 15,000; the second repeat has 0 < 2: declined | both agree |
| over cleared by a later reversal | LIFE-087, -091, -095: 20,000 - 8,000 = 12,000 posted: CLEARED; stands at 10,000 later: OVER_CLEARED, settled_s stays | both agree |
| due test after a refund met | REFUND-046, -047, -088: left 2,000, required min(2,500, 2,000) = 2,000, paid 2,000 | both agree |
| due test after a refund missed | REFUND-048, -089, INTEREST-026: fee min(2,000, 3,000); 1 x 23; then 2,001 x 8 = 16,008; 16,031 / 1,000 = 16; 2,017 | both agree |
| refund after the due day in its step | REFUND-051, -090, -044: due 24 Jan, step from 23 Jan 12:00: 24 < 23 is false: no AFTER_TEST and the refund counts; the next one has AFTER_TEST and OVER_REFUNDED | both agree |
| part before the block ends | LIFE-118, STANDIN-124, -149, -151, -153: marked, ends 2 Jan 00:00; 1 + 32, not known; the next part adds 4 | both agree |
| late yes after a reversal and a part | LIFE-074, -085, STANDIN-142, -151: 20,000 - 10,000 posted - 5,000 = 5,000 held; known 1 of 1 | both agree |
| end before the issue 21 | NUMBER-012, -015, -016, -022: the end settles the place and binds nothing; the issue is for a settled place: a dead letter | both agree |
| end before the issue 20 | TOKEN-026, -027, -033: the word has state 2 and no kind: 9 | both agree |
| block over a late step | STANDIN-119, -148, -149: 1 + 3 = 4 stays open with 75,000: 60,000 yes, 80,000 no, 75,000 yes | both agree |
| unnamed refund in a free cycle | REFUND-040, -085: it lowers the balance and not the daily addition: 3 x 10,000 | both agree |

## 3. Worlds with silent issuers (`joined_world.py`)

One generator from the authors' three; without parts and reversals it gives the bytes of `standin`. Counts are approvals by the network. A and B agree after every record of each.

| Floor | `standin-parts`, version 7 | `standin-interest`, 8 | `standin-refunds`, 9 |
|---|---|---|---|
| records | 5,845 | 9,865 | 11,426 |
| 1 advised before its first part, two steps or more post, flags 0 | 11 | 25 | 25 |
| 2 advice and first part in one step, stays open | 4 | 9 | 9 |
| 3 partial reversal before the advice, hold is the rest | 3 | 5 | 5 |
| 4 expired with something posted, no flag | 5 | 16 | 16 |
| 5 part before the advice, then a refusal for the day's sum or number | 2 | 3 | 3 |
| 6 ends with flags 1 / with 5 | 37 / 76 | 79 / 173 | 79 / 173 |
| 7 posted to in a charged cycle | | 202 | 179 |
| 8 to 10 the same: before its advice / after a partial reversal / by two steps | | 155 / 26 / 124 | 137 / 24 / 110 |
| 11 to 13 refunded: all new / all old / some of each | | | 83 / 46 / 7 |
| 14 to 17 refunded: in a charged cycle / after a part before the advice / after a partial reversal / before the due test | | | 78 / 90 / 30 / 100 |

SHA-256 of the streams: `bd70d162…4d5`, `3f4883aa…930`, `edd7c7a3…101`; the program prints them whole.

**The drafted values do not reach the floor.** With `split_permille` 400, `split_open_permille` 250 and `standin`'s two steps a day, row 5 is 0 at the default seed (and at 3 of the next 4). With `settlement_period_s = 21600`, 700 and 350 every row has at least 2.

**The five wrong programs of the version 7 reader** are each noticed on `standin-parts` (first different record): first part ends every approval by the network 381; part posted before the advice of its hour 37; a reversal that waited ends the approval 724; term from the request 209; the network's count given back 55. On `standin-interest` all interest plants show, on `standin-refunds` all refund plants, but for three that the worlds cannot show: INTEREST-020 (first plant) and both of REFUND-086 need missed TICKs, and REFUND-048 a late fee above a minimum that a refund lowered, which this set has not. Which examples notice these is in the table above; for the second plant of REFUND-086 there is none.

**Versions 10 to 21.** No world, but 40 well-formed streams of `joined_streams.py` with late issuers, parts, reversals, refunds and interest, five of each version from 7 on; A and B agree. Rows 1 to 4, 6 (flags 1), 11 to 13, 16 and 17 have cases at every version from 10 on. Rows 7 to 10 are almost empty (version 17: 1 case; version 21: 2), row 14 has none at 12 and 20, and rows 5 and 15 are thin.

## 4. The examples that waited (`joined_waiting.py`)

W01 to W11, T1 to T14, U1: every value of the two pages holds on both models, at versions 17 (W at 20), 20 and 21: 26 examples, 459 values, 0 differences; each of 281 stated values raised by one is noticed. For T and U the page has sentences; I put them into rows, and stated a few fields more. T13 needs two reports, which the page does not name: they stand in the rows at 10:30. Tables in annex B.

The two pages can then go. Not tried: whether the readers `entry_examples.py` and `complete_examples.py` read rows with `REVERSAL`, `part`/`more` or `keyed` as I wrote them.

## 5. The five `vectors.json` (`joined_vectors.py`)

Made from the streams of each folder's own script, played on both models. `check` plays them again from the file. `params` now names every parameter. "Equal" leaves out `params`.

| Folder | Vectors | Records | Equal to the old | Another stream | Another egress | Another table |
|---|---|---|---|---|---|---|
| front-of-path | 40 | 2,677 | 31 | 1 | 0 | 9 |
| tokens | 40 | 3,415 | 32 | 3 | 3 | 8 |
| stand-in-complete | 100 | 16,733 | 4 | 96 | 85 | 92 |
| entry-limits | 100 | 11,943 | 26 | 0 | 2 | 74 |
| card-numbers | 40 | 3,366 | 19 | 0 | 3 | 21 |

- *front-of-path, tokens*: the tables differ in the fields of versions 7 to 9 (`parts`, `legs`, `last_cycle`, `last_cycle_posted`, `interest_sum`); all else is in the four new streams.
- *stand-in-complete*: every request now reads the chip, as the page says, so 96 streams and the bytes of their egress are new. No dead letter differs.
- *entry-limits*: egress differs at seeds 33 and 48, where a block of version 17 goes on over midnight and the old model began a new day.
- *card-numbers*: egress differs at seeds 3, 9 and 16: the reach and the give-back of version 20, and a block of version 17. I looked at the first different record of each of these five, and at none of the other table differences one by one.
- The lists `values` and `numbers` are unchanged.

**The two scripts that no longer gave their streams.** Neither the join nor a change of behaviour:

- F17: commit `7d730d73` gave the example a `LIMIT_SET` row, and the file was not made again.
- tokens, seeds 0, 2, 4: at `53984272` the script gives all 40 streams. `12094df7` brought the final `front_streams.py` of version 10, whose streams it reworks, and the file was not made again.

For the joining agent: `NC-GYM-CARD-PROOF-2482` can end after "`card-numbers/vectors.json`", since the file now has the parameters of versions 17 and 20.

## 6. Version 21 with kills (`joined_kills.py`)

- `lives 4`: 12 streams, both models, 3,024 restarts from an accepted CHECKPOINT, with the file as committed, with later entries behind it, and with half an entry more: 0 other ends.
- `steps`: `numbers_kills.py`'s engine with model A as its rules, a kill at every step, a second one, and power cuts: 27638 runs with one or two kills, 0 other ends {}
steps ok
- `defects`: each of its 15 planted defects shows.
- `numbers_kills.py` alone refuses an `ACCOUNT_OPEN` with a rate, since it was written without version 8. In my harness the joined model says which record is accepted. My first run failed for that reason; it was my harness, not the models.

## 7. Texts for the joining agent: the set `standin-parts`

From the draft, with the values above and 75 days in place of 74 (1 January to 15 March 2028). Each place was found once in the worktree at `f0302cba`.

In `docs/intent/gym/card-year/world/world-specs.md`, after `NC-GYM-CARD-WORLD-591`:

- [ ] **NC-GYM-CARD-WORLD-675** — The named parameter set `standin-parts` shall have the values that `world-design.md` §15.1 gives for it: those of the set `standin`, but for rules version 7, `settlement_period_s = 21600`, `split_permille = 700`, `split_open_permille = 350` and `reversal_permille = 200`, and the default for `split_parts_max`.

In `docs/intent/gym/card-year/world/world-specs.md`, after `NC-GYM-CARD-WORLD-628`:

- [ ] **NC-GYM-CARD-WORLD-676** — When the `nc-gym-card-oracle` model has taken the stream that `world::generate` makes for the parameter set `standin-parts`, an approval with `response` 6 shall have `flags` 0 and have had its `posted` raised by at least two steps.
- [ ] **NC-GYM-CARD-WORLD-677** — When the `nc-gym-card-oracle` model has taken the stream that `world::generate` makes for the parameter set `standin-parts`, a step shall have ended the window in which bit 2 (`ADVISED`) of the `legs` of an approval with `response` 6 was set, have raised its `posted` from 0 and have left its `state` 1 (`OPEN`).
- [ ] **NC-GYM-CARD-WORLD-678** — When the `nc-gym-card-oracle` model has taken the stream that `world::generate` makes for the parameter set `standin-parts`, a step shall have changed an approval with `response` 6 from `state` 0 (`PENDING`) to 1 (`OPEN`) and have left it a `hold` other than 0 that is its `request_amount` less its `reversed_amount`, where the ingress has its first `REVERSAL` in an earlier window than its `ADVICE`.
- [ ] **NC-GYM-CARD-WORLD-679** — When the `nc-gym-card-oracle` model has taken the stream that `world::generate` makes for the parameter set `standin-parts`, an approval shall have `response` 6, `state` 4 (`EXPIRED`), a `posted` other than 0 and `flags` 0.
- [ ] **NC-GYM-CARD-WORLD-680** — When the `nc-gym-card-oracle` model has taken the stream that `world::generate` makes for the parameter set `standin-parts`, an approval with `response` 6 shall have had its `posted` raised before bit 2 (`ADVISED`) of its `legs` was set, by a step that ended a window of the day of its request, and a later request of that account and day shall have been declined by the network for `STANDIN_DAY_SUM` or `STANDIN_DAY_COUNT`.
- [ ] **NC-GYM-CARD-WORLD-681** — When the `nc-gym-card-oracle` model has taken the stream that `world::generate` makes for the parameter set `standin-parts`, an approval shall have `response` 6 and `flags` 1 (`NO_APPROVAL`), and another `response` 6 and `flags` 5 (`NO_APPROVAL` and `AFTER_END`).

In `docs/intent/gym/card-year/world/world-specs.md`, after `NC-GYM-CARD-WORLD-616`:

- [ ] **NC-GYM-CARD-WORLD-682** — If the stream of the parameter set `standin-parts` has another `ingress_sha256` or another stream identity than the ones the repository holds for the current `GENERATOR_VERSION`, or the repository holds none for it, then the `world` module's version test shall fail.

In `docs/intent/gym/card-year/world/world-design.md`, in place of

> ### 15.2 What a merchant sends

write

**The set `standin-parts`** is `standin` (§2.8) with `rules_version = 7`, `settlement_period_s = 21600`, `split_permille = 700`, `split_open_permille = 350` and `reversal_permille = 200`, and `split_parts_max` at its default (`NC-GYM-CARD-WORLD-675`). Its issuers fall silent, so purchases that the network approved are cleared in parts and taken back, before their advice and after it. The oracle shows for it:

| Situation | What there is |
|---|---|
| Parts after the advice (`NC-GYM-CARD-WORLD-676`) | an approval with `response` 6 and `flags` 0 whose `posted` at least two steps raised |
| Advice and part in one step (`NC-GYM-CARD-WORLD-677`) | an approval by the network whose advice and first part one step takes, and which that step leaves open |
| A partial reversal before the advice (`NC-GYM-CARD-WORLD-678`) | an approval by the network that was taken back in part before its advice, and that its advice opens with a `hold` of the rest |
| Expired after a part (`NC-GYM-CARD-WORLD-679`) | an approval by the network that is `EXPIRED` with a `posted` other than 0 and no flag |
| A part before the advice frees no count (`NC-GYM-CARD-WORLD-680`) | an approval by the network whose first part is posted before its advice, and a later request of the same account and day that the network declines for its daily sum or number |
| Flags of a part before the advice (`NC-GYM-CARD-WORLD-681`) | an approval that ends with `flags` 1 and one that ends with 5 |

### 15.2 What a merchant sends

In `docs/intent/gym/card-year/world/world-design.md`, in place of

> What parts and reversals do to an approval that waits for its advice is not in this stream.

write

What parts and reversals do to an approval that waits for its advice is in the set `standin-parts` below.

In `docs/intent/gym/card-year/world/world-design.md`, in place of

> - `parts`: `expiry` as a version 7 world, with purchases cleared in parts and taken back (§15.1).

write

- `parts`: `expiry` as a version 7 world, with purchases cleared in parts and taken back (§15.1).
- `standin-parts`: `standin` as a version 7 world, with parts and reversals of purchases that the network approved (§15.1).

In `docs/intent/gym/card-year/world/world-design.md`, in place of

> which also holds the text of a version 7 manifest (`NC-GYM-CARD-WORLD-615`);

write

which also holds the text of a version 7 manifest (`NC-GYM-CARD-WORLD-615`);
- the set `standin-parts` (§15.1), by its `ingress_sha256` and its stream identity (`NC-GYM-CARD-WORLD-682`);

In `docs/intent/gym/card-year/proof/proof-specs.md`, after `NC-GYM-CARD-PROOF-1459`:

- [ ] **NC-GYM-CARD-PROOF-1508** — The fixture `standin-parts` shall be the world parameter set `standin-parts` of the world leaf, with every parameter as in that set.

In `docs/intent/gym/card-year/proof/proof-specs.md`, after `NC-GYM-CARD-PROOF-1464`:

- [ ] **NC-GYM-CARD-PROOF-1509** — When `card-year attack oracle` runs, it shall also compare every barrier of `standin-parts`, at every scale.

In `docs/intent/gym/card-year/proof/proof-specs.md`, after `NC-GYM-CARD-PROOF-1466`:

- [ ] **NC-GYM-CARD-PROOF-1510** — When `card-year attack invariants` runs, it shall also evaluate the invariants at every barrier of `standin-parts`, at every scale, those of `NC-GYM-CARD-PROOF-1507` among them.

In `docs/intent/gym/card-year/proof/proof-design.md`, in place of

> | `hostile-parts` | `parts` with the mutation kinds

write

| `standin-parts` | The world leaf's set `standin-parts`: silent issuers, and purchases approved by the network that are cleared in parts and taken back before and after the advice. Well formed; 75 days (`NC-GYM-CARD-PROOF-1508`) |
| `hostile-parts` | `parts` with the mutation kinds

In `docs/intent/gym/card-year/proof/proof-design.md`, in place of

> | `oracle` | `parts`, `hostile-parts`, every barrier (`NC-GYM-CARD-PROOF-1464`)

write

| `oracle` | `parts`, `hostile-parts`, every barrier (`NC-GYM-CARD-PROOF-1464`); `standin-parts`, every barrier (`NC-GYM-CARD-PROOF-1509`)

In `docs/intent/gym/card-year/proof/proof-design.md`, in place of

> | `invariants` | `parts`, `hostile-parts` (`NC-GYM-CARD-PROOF-1466`)

write

| `invariants` | `parts`, `hostile-parts` (`NC-GYM-CARD-PROOF-1466`), `standin-parts` (`NC-GYM-CARD-PROOF-1510`)

In `docs/intent/gym/card-year/proof/proof-design.md`, in place of

> Attacked by P24 and B19 alone, stopped and resumed as well. No request of `parts` is late, so in no generated stream of the suites is an approval by the network cleared in parts or taken back, and no kill falls between a part or a reversal and the advice.

write

Attacked by P24 and B19, stopped and resumed as well, and by `standin-parts` in `oracle` and `invariants`. No request of `parts` is late, so no kill of the suites falls between a part or a reversal and the advice but those over the two examples.


## Not verified

- No Rust was run: nothing here says that the pipeline or the oracle agrees with the models, the new vectors or the worlds.
- One agent wrote both models, and I read both in full after the hand cases. What all of us read the same wrong way is not excluded.
- The plants are my choice; "nothing notices" means none of the runs named above.
- The project's invariants were not run on the three worlds or on the new vectors.
- The Rust generator may give another stream for `standin-parts` than this Python one.
- Part 1's `examples` (every example ok) and `compare 5` (ok) were run again by me at the start, not at the end. The models have not changed since; `joined_cases.py` has (two lines), and its 15 cases were run again after it.
- For about ten minutes three of my Python processes ran at once, not two. Their memory was not measured.

## Annex A: rows for eight new examples (and W01)

`A = 2`, `N = 4`, `I = 4`, `DAYS = 31`, no late fees, stand-in and entry parameters at their defaults, `F = 1` at version 9. Versions: 7, 7, 9, 8, 9, 17, 17, 20, 20, in this order. TICKs every full hour; in the third, none between 2 January 23:00 and 3 January 01:00.

### the first part ends every approval by the network

| When | Record | Outcome |
|---|---|---|
| 31 Dec 23:00 | `ACCOUNT_OPEN` account 0, limit 100,000, cycle day 15 | dropped |
| 1 Jan 09:30 | request: account 0, request 0, 20,000, `answer_ms` never | **emitted** |
| 1 Jan 09:40 | `ADVICE` account 0, request 0, 20,000 | dropped |
| 1 Jan 10:30 | `CLEARING` account 0, request 0, 12,000, part 0, `more` 1 | dropped |
| **1 Jan 11:30** | **state** | APPROVAL 7: `state` 1, `hold` 8,000, `posted` 12,000, `flags` 0; AUTH 1: `open_to_buy` 80,000 |

### a reversal that waited for the advice ends the approval

| When | Record | Outcome |
|---|---|---|
| 31 Dec 23:00 | `ACCOUNT_OPEN` account 0, limit 100,000, cycle day 15 | dropped |
| 1 Jan 09:30 | request: account 0, request 0, 20,000, `answer_ms` never | **emitted** |
| 1 Jan 09:35 | `REVERSAL` account 0, request 0, 5,000 | dropped |
| 1 Jan 09:40 | `ADVICE` account 0, request 0, 20,000 | dropped |
| **1 Jan 10:30** | **state** | APPROVAL 7: `state` 1, `hold` 15,000, `flags` 0; AUTH 1: `open_to_buy` 85,000 |

### the refund comes off the money of the step first

| When | Record | Outcome |
|---|---|---|
| 31 Dec 23:00 | `ACCOUNT_OPEN` account 0, limit 100,000, cycle day 15 | dropped |
| 1 Jan 09:30 | request: account 0, request 0, 10,000 | **emitted** |
| 1 Jan 10:30 | `CLEARING` account 0, request 0, 5,000, part 0, `more` 1 | dropped |
| **2 Jan 00:30** | **state** | LEDGER 3: `interest_sum` 5,000 |
| 2 Jan 23:30 | `CLEARING` account 0, request 0, 3,000, part 1, `more` 1 | dropped |
| 2 Jan 23:40 | `REFUND` account 0, refund 0 of request 0, 2,000 | dropped |
| **3 Jan 01:30** | **state** | LEDGER 3: `interest_sum` 8,000, `posted_balance` 6,000; REFUND 15: `new_part` 2,000 |

### a purchase charged before its advice bears no interest

| When | Record | Outcome |
|---|---|---|
| 31 Dec 23:00 | `ACCOUNT_OPEN` account 0, limit 100,000, cycle day 15 | dropped |
| 1 Jan 09:30 | request: account 0, request 0, 20,000, `answer_ms` never | **emitted** |
| 1 Jan 10:30 | `CLEARING` account 0, request 0, 20,000, part 0, `more` 0 | dropped |
| **2 Jan 00:30** | **state** | APPROVAL 7: `flags` 1; LEDGER 3: `posted_balance` 20,000, `interest_sum` 20,000 |

### no-approval counts as not posted

| When | Record | Outcome |
|---|---|---|
| 31 Dec 23:00 | `ACCOUNT_OPEN` account 0, limit 100,000, cycle day 15 | dropped |
| 1 Jan 09:30 | request: account 0, request 0, 20,000, `answer_ms` never | **emitted** |
| 1 Jan 09:40 | `CLEARING` account 0, request 0, 20,000, part 0, `more` 0 | dropped |
| 1 Jan 10:20 | `REFUND` account 0, refund 0 of request 0, 5,000 | dropped |
| **1 Jan 11:30** | **state** | APPROVAL 7: `flags` 1; REFUND 15: `state` 1, `marks` 0, `new_part` 5,000 |

### a bad token marks the block

| When | Record | Outcome |
|---|---|---|
| 31 Dec 23:00 | `ACCOUNT_OPEN` account 0, limit 100,000, cycle day 15 | dropped |
| 1 Jan 09:30 | request: account 0, request 0, 10,000, `answer_ms` never | **emitted** |
| 1 Jan 09:32 | request: account 0, request 1, 100, contactless, first token | dropped |
| **1 Jan 09:33** | **state** | AUTH 1: `decision_log` `0x96`, `standin_block` 1 |
| **2 Jan 00:30** | **state** | AUTH 1: `standin_block` 2, `standin_sum` 10,000 |

### the block is compared after reversals

| When | Record | Outcome |
|---|---|---|
| 31 Dec 23:00 | `ACCOUNT_OPEN` account 0, limit 100,000, cycle day 15 | dropped |
| 1 Jan 09:30 | request: account 0, request 0, 20,000, `answer_ms` never | **emitted** |
| 1 Jan 09:31 | `LATE_ANSWER` account 0, request 0, 20,000 | dropped |
| 1 Jan 09:32 | `REVERSAL` account 0, request 0, 5,000 | dropped |
| **1 Jan 10:30** | **state** | APPROVAL 7: `state` 1, `hold` 15,000 |
| **5 Jan 00:30** | **state** | AUTH 1: `standin_block` 0; WORLD 0: `standin_breaks` 0 |

### a late yes uses points

| When | Record | Outcome |
|---|---|---|
| 31 Dec 23:00 | `ACCOUNT_OPEN` account 0, limit 100,000, cycle day 15 | dropped |
| 1 Jan 09:30 | request: account 0, request 0, 10,000, `answer_ms` never, keyed | **emitted** |
| 1 Jan 09:31 | `LATE_ANSWER` account 0, request 0, 10,000 | dropped |
| **1 Jan 09:32** | **state** | AUTH 1: `decision_log` `0xc`, `entry_points` 0 |

### a reversal is not given back

| When | Record | Outcome |
|---|---|---|
| 31 Dec 23:00 | `ACCOUNT_OPEN` account 0, limit 100,000, cycle day 15 | dropped |
| 31 Dec 23:00 | `CREDENTIAL` account 0, issue virtual card, reusable, 10,000, last month 3 | dropped |
| 1 Jan 09:30 | request: account 0, request 0, 8,000, online, virtual card | **emitted** |
| **1 Jan 10:20** | **state** | AUTH 1: `card_left` 2,000 |
| 1 Jan 10:30 | `REVERSAL` account 0, request 0, 8,000 | dropped |
| **1 Jan 11:30** | **state** | APPROVAL 7: `state` 5; AUTH 1: `card_left` 10,000 |


## Annex B: rows for W01 to W11, T1 to T14 and U1

Common parameters of the two pages, `N = 20`; W at version 20, T and U at 17.

### W01

| When | Record | Outcome |
|---|---|---|
| 31 Dec 23:00 | `ACCOUNT_OPEN` account 0, limit 1,000,000, cycle day 15 | dropped |
| 31 Dec 23:00 | `CREDENTIAL` account 0, issue virtual card, reusable, 10,000, last month 3 | dropped |
| 1 Jan 09:30 | request: account 0, request 0, 8,000, online, virtual card | **emitted** |
| **1 Jan 09:30** | **state** | AUTH 1: `card_left` 2,000 |
| **1 Jan 10:00** | **state** | AUTH 1: `card_left` 2,000; APPROVAL 7: `state` 1, `hold` 8,000, `posted` 0 |
| 2 Jan 09:30 | `REVERSAL` account 0, request 0, 8,000 | dropped |
| **2 Jan 09:30** | **state** | AUTH 1: `card_left` 2,000 |
| **2 Jan 10:00** | **state** | AUTH 1: `card_left` 10,000; APPROVAL 7: `state` 5, `hold` 0, `posted` 0 |

### W02

| When | Record | Outcome |
|---|---|---|
| 31 Dec 23:00 | `ACCOUNT_OPEN` account 0, limit 1,000,000, cycle day 15 | dropped |
| 31 Dec 23:00 | `CREDENTIAL` account 0, issue virtual card, reusable, 10,000, last month 3 | dropped |
| 1 Jan 09:30 | request: account 0, request 0, 8,000, online, virtual card | **emitted** |
| **1 Jan 09:30** | **state** | AUTH 1: `card_left` 2,000 |
| **1 Jan 10:00** | **state** | AUTH 1: `card_left` 2,000; APPROVAL 7: `state` 1, `hold` 8,000, `posted` 0 |
| 2 Jan 09:30 | `REVERSAL` account 0, request 0, 3,000 | dropped |
| **2 Jan 09:30** | **state** | AUTH 1: `card_left` 2,000 |
| **2 Jan 10:00** | **state** | AUTH 1: `card_left` 5,000; APPROVAL 7: `state` 1, `hold` 5,000, `posted` 0 |
| 3 Jan 09:30 | `CLEARING` account 0, request 0, 5,000, part 0, `more` 0 | dropped |
| **3 Jan 09:30** | **state** | AUTH 1: `card_left` 5,000 |
| **3 Jan 10:00** | **state** | AUTH 1: `card_left` 5,000; APPROVAL 7: `state` 2, `hold` 0, `posted` 5,000 |

### W03

| When | Record | Outcome |
|---|---|---|
| 31 Dec 23:00 | `ACCOUNT_OPEN` account 0, limit 1,000,000, cycle day 15 | dropped |
| 31 Dec 23:00 | `CREDENTIAL` account 0, issue virtual card, reusable, 10,000, last month 3 | dropped |
| 1 Jan 09:30 | request: account 0, request 0, 8,000, online, virtual card | **emitted** |
| **1 Jan 09:30** | **state** | AUTH 1: `card_left` 2,000 |
| 1 Jan 09:40 | `REVERSAL` account 0, request 0, 8,000 | dropped |
| **1 Jan 09:40** | **state** | AUTH 1: `card_left` 2,000 |
| **1 Jan 10:00** | **state** | AUTH 1: `card_left` 10,000; APPROVAL 7: `state` 5, `hold` 0, `posted` 0 |

### W04

| When | Record | Outcome |
|---|---|---|
| 31 Dec 23:00 | `ACCOUNT_OPEN` account 0, limit 1,000,000, cycle day 15 | dropped |
| 31 Dec 23:00 | `CREDENTIAL` account 0, issue virtual card, reusable, 10,000, last month 3 | dropped |
| 1 Jan 09:30 | request: account 0, request 0, 8,000, online, virtual card | **emitted** |
| **1 Jan 09:30** | **state** | AUTH 1: `card_left` 2,000 |
| **1 Jan 10:00** | **state** | AUTH 1: `card_left` 2,000; APPROVAL 7: `state` 1, `hold` 8,000, `posted` 0 |
| 2 Jan 09:30 | `CLEARING` account 0, request 0, 3,000, part 0, `more` 1 | dropped |
| **2 Jan 09:30** | **state** | AUTH 1: `card_left` 2,000 |
| **2 Jan 10:00** | **state** | AUTH 1: `card_left` 2,000; APPROVAL 7: `state` 1, `hold` 5,000, `posted` 3,000 |
| 3 Jan 09:30 | `CLEARING` account 0, request 0, 4,000, part 1, `more` 0 | dropped |
| **3 Jan 09:30** | **state** | AUTH 1: `card_left` 2,000 |
| **3 Jan 10:00** | **state** | AUTH 1: `card_left` 3,000; APPROVAL 7: `state` 2, `hold` 0, `posted` 7,000 |

### W05

| When | Record | Outcome |
|---|---|---|
| 31 Dec 23:00 | `ACCOUNT_OPEN` account 0, limit 1,000,000, cycle day 15 | dropped |
| 31 Dec 23:00 | `CREDENTIAL` account 0, issue virtual card, reusable, 10,000, last month 3 | dropped |
| 1 Jan 09:30 | request: account 0, request 0, 8,000, online, virtual card | **emitted** |
| **1 Jan 09:30** | **state** | AUTH 1: `card_left` 2,000 |
| **1 Jan 10:00** | **state** | AUTH 1: `card_left` 2,000; APPROVAL 7: `state` 1, `hold` 8,000, `posted` 0 |
| 2 Jan 09:10 | `CLEARING` account 0, request 0, 1,000, part 0, `more` 1 | dropped |
| **2 Jan 09:10** | **state** | AUTH 1: `card_left` 2,000 |
| 2 Jan 09:20 | `CLEARING` account 0, request 0, 2,000, part 1, `more` 1 | dropped |
| **2 Jan 09:20** | **state** | AUTH 1: `card_left` 2,000 |
| 2 Jan 09:30 | `REVERSAL` account 0, request 0, 2,500 | dropped |
| **2 Jan 09:30** | **state** | AUTH 1: `card_left` 2,000 |
| 2 Jan 09:40 | `CLEARING` account 0, request 0, 1,500, part 2, `more` 1 | dropped |
| **2 Jan 09:40** | **state** | AUTH 1: `card_left` 2,000 |
| **2 Jan 10:00** | **state** | AUTH 1: `card_left` 4,500; APPROVAL 7: `state` 1, `hold` 1,000, `posted` 4,500 |

### W06

| When | Record | Outcome |
|---|---|---|
| 31 Dec 23:00 | `ACCOUNT_OPEN` account 0, limit 1,000,000, cycle day 15 | dropped |
| 31 Dec 23:00 | `CREDENTIAL` account 0, issue virtual card, reusable, 10,000, last month 3 | dropped |
| 1 Jan 09:30 | request: account 0, request 0, 8,000, online, virtual card | **emitted** |
| **1 Jan 09:30** | **state** | AUTH 1: `card_left` 2,000 |
| **1 Jan 10:00** | **state** | AUTH 1: `card_left` 2,000; APPROVAL 7: `state` 1, `hold` 8,000, `posted` 0 |
| 2 Jan 09:30 | `CLEARING` account 0, request 0, 3,000, part 0, `more` 1 | dropped |
| **2 Jan 09:30** | **state** | AUTH 1: `card_left` 2,000 |
| **2 Jan 10:00** | **state** | AUTH 1: `card_left` 2,000; APPROVAL 7: `state` 1, `hold` 5,000, `posted` 3,000 |
| **9 Jan 00:00** | **state** | AUTH 1: `card_left` 7,000; APPROVAL 7: `state` 4, `hold` 0, `posted` 3,000 |
| 9 Jan 09:30 | `CLEARING` account 0, request 0, 5,000, part 1, `more` 0 | dropped |
| **9 Jan 09:30** | **state** | AUTH 1: `card_left` 7,000 |
| **9 Jan 10:00** | **state** | AUTH 1: `card_left` 2,000; APPROVAL 7: `state` 4, `hold` 0, `posted` 8,000 |

### W07

| When | Record | Outcome |
|---|---|---|
| 31 Dec 23:00 | `ACCOUNT_OPEN` account 0, limit 1,000,000, cycle day 15 | dropped |
| 31 Dec 23:00 | `CREDENTIAL` account 0, issue virtual card, reusable, 10,000, last month 3 | dropped |
| 1 Jan 09:10 | request: account 0, request 0, 10,000, online, virtual card | **emitted** |
| **1 Jan 09:10** | **state** | AUTH 1: `card_left` 0 |
| 1 Jan 09:20 | `REVERSAL` account 0, request 0, 10,000 | dropped |
| **1 Jan 09:20** | **state** | AUTH 1: `card_left` 0 |
| **1 Jan 10:00** | **state** | AUTH 1: `card_left` 10,000; APPROVAL 7: `state` 5, `hold` 0, `posted` 0 |
| 1 Jan 10:10 | request: account 0, request 1, 10,000, online, virtual card | **emitted** |
| **1 Jan 10:10** | **state** | AUTH 1: `card_left` 0 |
| 1 Jan 10:20 | `REVERSAL` account 0, request 1, 10,000 | dropped |
| **1 Jan 10:20** | **state** | AUTH 1: `card_left` 0 |
| **1 Jan 11:00** | **state** | AUTH 1: `card_left` 10,000; APPROVAL 8: `state` 5, `hold` 0, `posted` 0 |
| 1 Jan 11:10 | request: account 0, request 2, 10,000, online, virtual card | **emitted** |
| **1 Jan 11:10** | **state** | AUTH 1: `card_left` 0 |
| 1 Jan 11:20 | `REVERSAL` account 0, request 2, 10,000 | dropped |
| **1 Jan 11:20** | **state** | AUTH 1: `card_left` 0 |
| **1 Jan 12:00** | **state** | AUTH 1: `card_left` 10,000; APPROVAL 9: `state` 5, `hold` 0, `posted` 0 |
| 1 Jan 12:10 | `CLEARING` account 0, request 0, 10,000, part 0, `more` 0 | dropped |
| **1 Jan 12:10** | **state** | AUTH 1: `card_left` 10,000 |
| 1 Jan 12:20 | `CLEARING` account 0, request 1, 10,000, part 0, `more` 0 | dropped |
| **1 Jan 12:20** | **state** | AUTH 1: `card_left` 10,000 |
| 1 Jan 12:30 | `CLEARING` account 0, request 2, 10,000, part 0, `more` 0 | dropped |
| **1 Jan 12:30** | **state** | AUTH 1: `card_left` 10,000 |
| **1 Jan 13:00** | **state** | AUTH 1: `card_left` −20,000; APPROVAL 9: `state` 5, `hold` 0, `posted` 10,000 |

### W08

| When | Record | Outcome |
|---|---|---|
| 31 Dec 23:00 | `ACCOUNT_OPEN` account 0, limit 1,000,000, cycle day 15 | dropped |
| 31 Dec 23:00 | `CREDENTIAL` account 0, issue virtual card, reusable, 10,000, last month 3 | dropped |
| 1 Jan 09:30 | request: account 0, request 0, 8,000, online, virtual card | **emitted** |
| **1 Jan 09:30** | **state** | AUTH 1: `card_left` 2,000 |
| **1 Jan 10:00** | **state** | AUTH 1: `card_left` 2,000; APPROVAL 7: `state` 1, `hold` 8,000, `posted` 0 |
| 2 Jan 09:30 | `REVERSAL` account 0, request 0, 12,000 | dropped |
| **2 Jan 09:30** | **state** | AUTH 1: `card_left` 2,000 |
| **2 Jan 10:00** | **state** | AUTH 1: `card_left` 10,000; APPROVAL 7: `state` 5, `hold` 0, `posted` 0 |

### W09

| When | Record | Outcome |
|---|---|---|
| 31 Dec 23:00 | `ACCOUNT_OPEN` account 0, limit 1,000,000, cycle day 15 | dropped |
| 31 Dec 23:00 | `CREDENTIAL` account 0, issue virtual card, reusable, 10,000, last month 3 | dropped |
| 1 Jan 09:30 | request: account 0, request 0, 8,000, online, virtual card | **emitted** |
| **1 Jan 09:30** | **state** | AUTH 1: `card_left` 2,000 |
| **1 Jan 10:00** | **state** | AUTH 1: `card_left` 2,000; APPROVAL 7: `state` 1, `hold` 8,000, `posted` 0 |
| 2 Jan 09:30 | `CLEARING` account 0, request 0, 8,000, part 0, `more` 0 | dropped |
| **2 Jan 09:30** | **state** | AUTH 1: `card_left` 2,000 |
| **2 Jan 10:00** | **state** | AUTH 1: `card_left` 2,000; APPROVAL 7: `state` 2, `hold` 0, `posted` 8,000 |
| 3 Jan 09:30 | `REVERSAL` account 0, request 0, 8,000 | dropped |
| **3 Jan 09:30** | **state** | AUTH 1: `card_left` 2,000 |
| **3 Jan 10:00** | **state** | AUTH 1: `card_left` 2,000; APPROVAL 7: `state` 2, `hold` 0, `posted` 8,000 |

### W10

| When | Record | Outcome |
|---|---|---|
| 31 Dec 23:00 | `ACCOUNT_OPEN` account 0, limit 1,000,000, cycle day 15 | dropped |
| 31 Dec 23:00 | `CREDENTIAL` account 0, issue virtual card, single use, 10,000, last month 3 | dropped |
| 1 Jan 09:30 | request: account 0, request 0, 8,000, online, virtual card | **emitted** |
| **1 Jan 09:30** | **state** | AUTH 1: `card_left` 2,000 |
| **1 Jan 10:00** | **state** | AUTH 1: `card_left` 2,000; APPROVAL 7: `state` 1, `hold` 8,000, `posted` 0 |
| 2 Jan 09:30 | `REVERSAL` account 0, request 0, 8,000 | dropped |
| **2 Jan 09:30** | **state** | AUTH 1: `card_left` 2,000 |
| **2 Jan 10:00** | **state** | AUTH 1: `card_left` 10,000; APPROVAL 7: `state` 5, `hold` 0, `posted` 0 |
| 2 Jan 10:30 | request: account 0, request 1, 100, online, virtual card | dropped |
| **2 Jan 10:30** | **state** | AUTH 1: `decision_log` `0x9` |
| **2 Jan 10:30** | **state** | AUTH 1: `card_left` 10,000 |

### W11

| When | Record | Outcome |
|---|---|---|
| 31 Dec 23:00 | `ACCOUNT_OPEN` account 0, limit 1,000,000, cycle day 15 | dropped |
| 31 Dec 23:00 | `CREDENTIAL` account 0, issue virtual card, reusable, 10,000, last month 3 | dropped |
| 1 Jan 09:30 | request: account 0, request 0, 5,000, online, by the card itself; its `AUTH_RECORD` by the virtual card | **emitted** |
| **1 Jan 09:30** | **state** | AUTH 1: `card_left` 10,000 |
| **1 Jan 10:00** | **state** | AUTH 1: `card_left` 10,000; APPROVAL 7: `state` 1, `hold` 5,000, `posted` 0 |
| 2 Jan 09:30 | `REVERSAL` account 0, request 0, 5,000 | dropped |
| **2 Jan 09:30** | **state** | AUTH 1: `card_left` 10,000 |
| **2 Jan 10:00** | **state** | AUTH 1: `card_left` 15,000; APPROVAL 7: `state` 5, `hold` 0, `posted` 0 |

### T1

| When | Record | Outcome |
|---|---|---|
| 31 Dec 23:00 | `ACCOUNT_OPEN` account 0, limit 50,000, cycle day 15 | dropped |
| 1 Jan 09:30 | request: account 0, request 0, 20,000 | **emitted** |
| 1 Jan 09:30:40 | `REVERSAL` account 0, request 0, 20,000 | dropped |
| **1 Jan 10:00** | **state** | APPROVAL 7: `state` 5, `response` 1, `legs` 33, `hold` 0, `settled_s` 122,400, `posted` 0; AUTH 1: `open_to_buy` 50,000; LEDGER 3: `confirmed_holds` 0 |

### T2

| When | Record | Outcome |
|---|---|---|
| 31 Dec 23:00 | `ACCOUNT_OPEN` account 0, limit 50,000, cycle day 15 | dropped |
| 1 Jan 09:30 | request: account 0, request 0, 20,000 | **emitted** |
| **1 Jan 10:00** | **state** | APPROVAL 7: `state` 1, `hold` 20,000; AUTH 1: `open_to_buy` 30,000 |
| 1 Jan 10:20 | `REVERSAL` account 0, request 0, 20,000 | dropped |
| **1 Jan 11:00** | **state** | APPROVAL 7: `state` 5, `legs` 33, `hold` 0, `settled_s` 126,000; AUTH 1: `open_to_buy` 50,000 |

### T3

| When | Record | Outcome |
|---|---|---|
| 31 Dec 23:00 | `ACCOUNT_OPEN` account 0, limit 50,000, cycle day 15 | dropped |
| 1 Jan 09:30 | `REVERSAL` account 0, request 0, 20,000 | dropped |
| 1 Jan 09:31 | request: account 0, request 0, 20,000 | **emitted** |
| **1 Jan 10:00** | **state** | APPROVAL 7: `state` 5, `response` 1, `legs` 33, `hold` 0, `settled_s` 122,400, `posted` 0; AUTH 1: `open_to_buy` 50,000; LEDGER 3: `confirmed_holds` 0 |

### T4

| When | Record | Outcome |
|---|---|---|
| 31 Dec 23:00 | `ACCOUNT_OPEN` account 0, limit 50,000, cycle day 15 | dropped |
| 1 Jan 09:30 | request: account 0, request 0, 20,000 | **emitted** |
| **8 Jan 23:00** | **state** | APPROVAL 7: `state` 1, `hold` 20,000; AUTH 1: `open_to_buy` 30,000 |
| **9 Jan 00:00** | **state** | APPROVAL 7: `state` 4, `hold` 0; AUTH 1: `open_to_buy` 50,000 |

### T5

| When | Record | Outcome |
|---|---|---|
| 31 Dec 23:00 | `ACCOUNT_OPEN` account 0, limit 50,000, cycle day 15 | dropped |
| 1 Jan 09:30 | request: account 0, request 0, 20,000 | **emitted** |
| 1 Jan 09:30:40 | `REVERSAL` account 0, request 0, 20,000 | dropped |
| **1 Jan 10:00** | **state** | APPROVAL 7: `state` 5, `response` 1, `legs` 33, `hold` 0, `settled_s` 122,400, `posted` 0; AUTH 1: `open_to_buy` 50,000; LEDGER 3: `confirmed_holds` 0 |
| 3 Jan 12:20 | `CLEARING` account 0, request 0, 20,000, part 0, `more` 0 | dropped |
| **3 Jan 13:00** | **state** | APPROVAL 7: `state` 5, `posted` 20,000, `flags` 6; LEDGER 3: `posted_balance` 20,000; AUTH 1: `open_to_buy` 30,000 |

### T6

| When | Record | Outcome |
|---|---|---|
| 31 Dec 23:00 | `ACCOUNT_OPEN` account 0, limit 50,000, cycle day 15 | dropped |
| 1 Jan 09:30 | request: account 0, request 0, 60,000 | dropped |
| 1 Jan 09:30:40 | `REVERSAL` account 0, request 0, 60,000 | dropped |
| **1 Jan 10:00** | **state** | APPROVAL 7: `state` 3, `response` 2, `hold` 0; AUTH 1: `open_to_buy` 50,000 |

### T7

| When | Record | Outcome |
|---|---|---|
| 31 Dec 23:00 | `ACCOUNT_OPEN` account 0, limit 50,000, cycle day 15 | dropped |
| 1 Jan 09:30 | request: account 0, request 0, 20,000, `answer_ms` never | **emitted** |
| 1 Jan 09:30:40 | `REVERSAL` account 0, request 0, 20,000 | dropped |
| **1 Jan 10:00** | **state** | APPROVAL 7: `state` 0, `response` 6, `legs` 33, `hold` 0; AUTH 1: `open_to_buy` 50,000 |
| 1 Jan 10:30 | `ADVICE` account 0, request 0, 20,000 | dropped |
| **1 Jan 11:00** | **state** | APPROVAL 7: `state` 5, `legs` 37, `hold` 0, `flags` 0; AUTH 1: `open_to_buy` 50,000, `standin_count` 1, `standin_sum` 20,000 |

### T8

| When | Record | Outcome |
|---|---|---|
| 31 Dec 23:00 | `ACCOUNT_OPEN` account 0, limit 50,000, cycle day 15 | dropped |
| 1 Jan 09:30 | request: account 0, request 0, 20,000, `answer_ms` never | **emitted** |
| 1 Jan 10:30 | `ADVICE` account 0, request 0, 20,000 | dropped |
| **1 Jan 11:00** | **state** | APPROVAL 7: `state` 1, `response` 6, `hold` 20,000; AUTH 1: `open_to_buy` 30,000 |
| 1 Jan 11:20 | `REVERSAL` account 0, request 0, 20,000 | dropped |
| **1 Jan 12:00** | **state** | APPROVAL 7: `state` 5, `response` 6, `hold` 0; AUTH 1: `open_to_buy` 50,000 |

### T9

| When | Record | Outcome |
|---|---|---|
| 31 Dec 23:00 | `ACCOUNT_OPEN` account 0, limit 50,000, cycle day 15 | dropped |
| 1 Jan 09:30 | request: account 0, request 0, 20,000, `answer_ms` 9,000 | **emitted** |
| 1 Jan 09:30:09 | `LATE_ANSWER` account 0, request 0, 20,000 | dropped |
| 1 Jan 09:30:40 | `REVERSAL` account 0, request 0, 20,000 | dropped |
| 1 Jan 09:40 | request: account 0, request 1, 40,000 | dropped |
| **1 Jan 09:40** | **state** | AUTH 1: `decision_log` `0x2c`, `holds_window` 20,000 |
| **1 Jan 10:00** | **state** | APPROVAL 7: `state` 5, `response` 12, `hold` 0; AUTH 1: `open_to_buy` 50,000; WORLD 0: `recon_breaks` 0 |

### T10

| When | Record | Outcome |
|---|---|---|
| 31 Dec 23:00 | `ACCOUNT_OPEN` account 0, limit 50,000, cycle day 15 | dropped |
| 1 Jan 09:30 | request: account 0, request 0, 20,001, `answer_ms` never | dropped |
| 1 Jan 09:30:40 | `REVERSAL` account 0, request 0, 20,001 | dropped |
| **1 Jan 10:00** | **state** | APPROVAL 7: `state` 3, `response` 7, `hold` 0; AUTH 1: `open_to_buy` 50,000 |

### T11

| When | Record | Outcome |
|---|---|---|
| 31 Dec 23:00 | `ACCOUNT_OPEN` account 0, limit 50,000, cycle day 15 | dropped |
| 1 Jan 09:30 | request: account 0, request 0, 20,000, `answer_ms` never | **emitted** |
| 1 Jan 09:30:40 | `REVERSAL` account 0, request 0, 20,000 | dropped |
| 1 Jan 12:30 | request: account 0, request 1, 100 | **emitted** |
| **2 Jan 00:00** | **state** | APPROVAL 7: `state` 0, `flags` 32; WORLD 0: `standin_breaks` 1; AUTH 1: `standin_block` 0 |
| 2 Jan 09:30 | `ADVICE` account 0, request 0, 20,000 | dropped |
| **2 Jan 10:00** | **state** | APPROVAL 7: `state` 5, `flags` 32, `hold` 0; WORLD 0: `standin_breaks` 1; AUTH 1: `open_to_buy` 49,900 |

### T12

| When | Record | Outcome |
|---|---|---|
| 31 Dec 23:00 | `ACCOUNT_OPEN` account 0, limit 50,000, cycle day 15 | dropped |
| 1 Jan 09:30 | request: account 0, request 0, 100 | **emitted** |
| 1 Jan 09:30 | request: account 0, request 1, 100 | **emitted** |
| 1 Jan 09:30 | request: account 0, request 2, 100 | **emitted** |
| 1 Jan 09:30 | request: account 0, request 3, 100 | **emitted** |
| 1 Jan 09:30 | request: account 0, request 4, 100 | **emitted** |
| 1 Jan 09:30 | request: account 0, request 5, 100 | **emitted** |
| 1 Jan 09:30 | request: account 0, request 6, 100 | **emitted** |
| 1 Jan 09:30 | request: account 0, request 7, 100 | **emitted** |
| 1 Jan 09:30 | request: account 0, request 8, 100 | **emitted** |
| 1 Jan 09:30 | request: account 0, request 9, 100 | **emitted** |
| 1 Jan 09:30 | request: account 0, request 10, 100 | **emitted** |
| 1 Jan 09:30 | request: account 0, request 11, 100 | **emitted** |
| 1 Jan 09:30 | request: account 0, request 12, 100 | **emitted** |
| 1 Jan 09:30 | request: account 0, request 13, 100 | **emitted** |
| 1 Jan 09:30 | request: account 0, request 14, 100 | **emitted** |
| 1 Jan 09:30 | request: account 0, request 15, 100 | **emitted** |
| 1 Jan 09:31 | request: account 0, request 16, 100, `answer_ms` 9,000 | dropped |
| 1 Jan 09:31:40 | `REVERSAL` account 0, request 16, 100 | dropped |
| **1 Jan 10:00** | **state** | APPROVAL 23: `state` 3, `response` 15, `hold` 0; AUTH 1: `standin_block` 1 |
| **5 Jan 00:00** | **state** | WORLD 0: `standin_breaks` 1; AUTH 1: `standin_block` 0; APPROVAL 23: `state` 3, `flags` 0 |

### T13

| When | Record | Outcome |
|---|---|---|
| 31 Dec 23:00 | `ACCOUNT_OPEN` account 0, limit 50,000, cycle day 15 | dropped |
| 1 Jan 09:30 | request: account 0, request 0, 20,000, `answer_ms` never | **emitted** |
| 1 Jan 09:30:40 | `REVERSAL` account 0, request 0, 20,000 | dropped |
| 1 Jan 09:35 | request: account 0, request 1, 20,000, `answer_ms` never | **emitted** |
| **1 Jan 09:35** | **state** | AUTH 1: `standin_count` 2, `standin_sum` 40,000 |
| 1 Jan 10:30 | `ADVICE` account 0, request 0, 20,000 | dropped |
| 1 Jan 10:30 | `ADVICE` account 0, request 1, 20,000 | dropped |
| **1 Jan 11:00** | **state** | APPROVAL 7: `state` 5, `hold` 0; APPROVAL 8: `state` 1, `hold` 20,000; AUTH 1: `open_to_buy` 30,000, `standin_count` 2, `standin_sum` 40,000 |

### T14

| When | Record | Outcome |
|---|---|---|
| 31 Dec 23:00 | `ACCOUNT_OPEN` account 0, limit 50,000, cycle day 15 | dropped |
| 1 Jan 09:30 | request: account 0, request 0, 20,000, `answer_ms` never | **emitted** |
| **5 Jan 00:00** | **state** | APPROVAL 7: `state` 0, `response` 6, `flags` 32, `hold` 0; WORLD 0: `standin_breaks` 1; AUTH 1: `standin_block` 0, `open_to_buy` 50,000 |
| **20 Jan 00:00** | **state** | APPROVAL 7: `state` 0, `flags` 32, `hold` 0; AUTH 1: `open_to_buy` 50,000 |

### U1

| When | Record | Outcome |
|---|---|---|
| 31 Dec 23:00 | `ACCOUNT_OPEN` account 0, limit 50,000, cycle day 15 | dropped |
| 1 Jan 09:30 | request: account 0, request 0, 20,000, `answer_ms` 9,000 with a wrong value | refused |
| 1 Jan 09:30:09 | `LATE_ANSWER` account 0, request 0, 20,000 | dropped |
| **1 Jan 09:30:09** | **state** | AUTH 1: `decision_log` `0x0`, `standin_count` 0, `standin_sum` 0, `standin_block` 0, `network_next` 0, `window_next` 0, `holds_window` 0 |
| **1 Jan 10:00** | **state** | APPROVAL 7: `state` 0, `response` 0, `legs` 0, `hold` 0; AUTH 1: `open_to_buy` 50,000 |
| 1 Jan 10:30 | request: account 0, request 0, 20,000 | **emitted** |
| **1 Jan 11:00** | **state** | APPROVAL 7: `state` 1, `response` 1, `hold` 20,000; AUTH 1: `open_to_buy` 30,000 |
