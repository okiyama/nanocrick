# Step 18: version 18, accounts that open during the year

Worktree `/home/julian/Projects/nanocrick-line`, branch `cc/line`. Not pushed.

| | Commit |
|---|---|
| Head before | `@@BEFORE@@` (corrections to 11, 14 and 15) |
| The text's head | `10ed4274` on `cc/openings-text` |
| Renumbered copy | `1845e052` |
| **The merge, and head after** | **`@@HEAD@@`** |
| One commit after it, for 15 | `215c190d`, see `14-15-FIXES.md` |

No file under `crates/`, `conformance/`, `gym/card-year/src`, `gym/card-year/tests` or `gym/card-year/oracle`, and not `BREAKS.md`, differs from the head before.

The text was written on version 7. Here it stands on 17, and 20 stands on it.

## What the texts do not decide

None is ruled here. Each has the reading that the lines give when they are read literally; both joined models play it.

| # | Question, with the smallest case | As the line has it | The other value |
|---|---|---|---|
| 1 | **An offer on an account that opens on its own cycle day** (16). `OFFER-037` counts from the first epoch day that has the cycle day. That is the opening day, although no cycle closes on it. Opened and offered on 10 January, cycle day 10, a window of one cycle (OA5) | 11 January to 10 February: the account's first cycle | 11 February to 10 March: the window begins with the first cycle after a close, as for every other account |
| 2 | **The last day of a dispute on such an account** (11). `DISP-055` counts cycle days by the date. Opened and claimed on 10 January, cycle day 10 (OA6) | 10 March, 60 days. Never later than the regulation allows | 9 April, the 90th day, by the closes that the account really has |
| 3 | **What the generator does with a number, an offer or an unnamed refund that is drawn for a time before the opening.** The text speaks of purchases (left out) and limits (at the opening) only | At the opening, in their order, as the limit (`WORLD-1512`). My line | Left out |

**Carried as the text has it, not decided again:** the day of the first statement (fork 1, third reading: the day that the message states, held inside its settlement window). Its three costs: a date a few hours early is enough to bill the day of the opening (16 of 148 added statements); 12 of 2,219 accounts pay more late fees than by the last day of the window, none fewer; 3 of the 145 owed statements that it keeps had $1 or less on the account at the closing day. The owner has not seen it.

## What the fresh reader should look at first

1. **`OPEN-033`, the one rule that is new here.** The text announced it for the join with interest: an account counts as open on a closed day from its opening day on. It is written through the lines that ask whether an account is open (`PAY-049`, `-050`, `-133`, `-134`, `DISP-097`, `-098`, `OFFER-054` to `-057`). Is the list complete? OA1 and OA3 play it: 10,000 and not 40,000 cent-days.
2. **`OPEN-015`, when 17 and 18 agree.** With interest the condition of the text is no longer enough, because a day before the opening can add to a sum without cutting a statement. It is stricter now, and sufficient, not exact.
3. **20 stands on 18.** Its comparisons, counts and defaults say 18 where they said 17: `ENTRY-002` to `-005`, `WORLD-1671` to `-1683`, `PROOF-2416` to `-2427`, `OPS-421` to `RUN-493`. The sets `limited` and `resolved` have `opening_permille = 0`, so their streams do not move.
4. **`TICK-221`, `-223`, `-224` end at 17**, with `TICK-239` and `-233` as counterparts.
5. **The world.** W38 takes the place of W8 from 18 on. A manifest has 194 lines at 18, 205 at 20 and 207 at 21; `MUTATION_KINDS` has 192.

## Settled as the brief asked

| Point | What the line has |
|---|---|
| AUTH `46..48` | `stated_day`, and LEDGER `30..32` `opening_day`. `rules-design.md` §12 has them as taken. Bounded: `ENTRY-026`, `-039`, `-040`, `-041`, `-051`, `TOKEN-063`, `-073`, `STANDIN-113`, `-114`, `-138`, `-157`, `DISP-045`, `-148`, `INTEREST-030`, `OFFER-058`, `TICK-037`, `OPS-063`, `OPS-360` |
| The two conflicts with `cc/v7-text` | `approval-parts-specs.md`: both sides are there. `world-design.md`: written anew with the lists of the line |
| P1, P2, P4 and R2 rest on `LIFE-117` | They pass on the lane models and on both joined models. P2 has 20,000 on 13 January |
| 8, interest | `OPEN-033` |
| 13, estimates | Nothing to do: the two terms count from the step that confirms. OA2: an estimate approved on the opening day, in a gap, holds until three days after that step |
| 14, a payout before the first statement | Allowed: an asked payout needs no statement. OA4: 20,000 paid on the 11th go out on the 16th, before the first close. An aged payout counts statements and cannot come first |
| 15, a return before the first close | HISTORY has the days before the opening as those of a closed account. OA3: the sum is that without the payment |
| 16, the rate of a first, short cycle | No rule of its own. Each day bears a day's interest at the rate of the opening message, and a cycle of one day is free until a statement is unpaid. Finding 1 for the window of an offer |
| 17, the network's answers | Its counters read neither day. An account that is not open can be lent to, as before |
| 20 | The points begin again with a close. A wrong close before the opening no longer sets them back |
| 21 | The opening binds the card's number. A request that stands before it finds no account and is a dead letter, and not `DECLINED_NOT_OPEN` |
| The year change | No change to or from 18. An account that opens after a change from 4 to 5, or 5 to 6, is one of 5 or 6, and the old fault stays possible for it (P3) |

**Not touched:** the rows on the card year in `docs/high-level-design.md` (P7) and `hld-gym.md`. They say what is built, and no step of the join has changed them.

## Found on the way

- **A number of a draw.** The text draws openings with the number 16, which is taken on the line; the copy has 39. So the spread of the default world is another one: 102 of 1,000 accounts open late (30, 25, 19 and 28 in the quarters), where the text has 91. The set `openings` still has every situation of its floor, counted by the author's Python generator with the new number.
- **The page's eight `flags`.** From 8 on, bit 1 of a statement says that the one before was not paid by its due day. Eight values of the page have it now; the folder's own models do not know the bit and are compared without it.
- **The vectors of `entry-limits` and `card-numbers`** are written anew: their tables at 20 and 21 have the two days now.
- **Counts that only scripts of other folders check:** the first 177 kinds are those of 18 and the first 183 those of 20 (`world-design.md` §8.3 said 173 and 179 for 17 and 20), and 178 to 187 name no kind. `X4` and `S119` gave 18 as a version that does not exist. They give 25 now.

- **The pages of version 11 at 18.** They open their account on 1 January, which is its own cycle day. From 18 on that account has no statement of 1 January, so 93 of the 97 examples give other values, and all but 5 of the 17 beside refunds stop. This is the rule at work and no fault: when the opening states the day before, all hold as they do at 17. `joined_check.py later` plays them so.
- **Places that a broad edit had spoilt**, found by the scripts and put right before the commit: seven rows of two pages of version 9 (`17, 20,000` read as a list of versions).

## The old lines against version 18

- **Versions 12, 13, 17 and 20** by `checks/old_lines_v18.py`, on the examples of the page of 18 and the joined model A at 18 and 20: 44 examples, 1,854 values at each; 70, 76 and 93 predicates of the old lines; faults 0. `X2` is left out: it is a change into 18 that no program offers.
- **In the other direction:** all pages on both joined models, and every page at every later version: @@LATER@@

## Examples, streams and wrong readings

- The 46 examples of `account-openings-examples.md` give their 1,913 values on the two models of the text and on both joined models at 18.
- `versions-together-examples.md` has 79 examples now, OA1 to OA6 among them. They are played at every version that has what they show, 0 differ.
- `joined_openings.py` takes streams of refunds, payouts, offers and the whole year, moves their openings into the year and plays them on both joined models: 200 runs (102 at 18, 50 at 20, 48 at 21), 255 accounts that open in the year, 91 of them on their cycle day, 0 wrong. VO1, VO2 and VO5 to VO7 are judged there from the records alone.
- `joined_openings.py below` plays 200 such runs at 17 and at 18. In 55 the condition of `OPEN-015` holds, and the tables are equal. In the other 145 it does not hold, and they differ, all of them.
- Eight wrong readings planted in model A and three in model B: each is shown by an example and by a stream. (For the other 15 of model B the example that the run names first, `S119`, is not evidence: that page was wrong at the time. Each of them is shown by a case or a stream as well.) All 18 of model B are shown, those of the corrections too.
- `vectors.json` is made with the joined models: 120 vectors, 116 of them at 18 and 4 at 17, where the text had 160 of its own models.

## Numbers moved

OPEN 1–32 stay, `OPEN-033` is new. OPS → 381–385, TICK → 231–239 (`-238` and `-239` new), SETTLE → 271–272, RUN → 461–463, WORLD → 1501–1553 and property W38, PROOF → 2251–2296 (`-2296` new); mutation kinds 174–177; engine §22, world §26, proof §28. 6,068 lines before, 6,219 after: 151 new, each with one `shall`, no duplicate, none lost. 20 rules versions, 192 mutation kinds.

## Limits

- Requests without an account are declined at 18 and 20 and dead letters at 21, so the examples R1 to R11 are played at 18 and 20 and not at 21.
- Six examples, OA1 to OA6, were written from the lines and their values taken from the two joined models, which agree. I worked the sums of OA1, OA3 and OA4 and the days of OA2, OA5 and OA6 by hand beside them. It is not a blind check.
- The world's floors for the set `openings` were counted by the author's Python generator, with the lane's model at 18. They have to be seen again on the Rust stream.
- Limits of versions 20 and 21, offers, disputes and returns are never drawn together with openings by a generator of the world: the set `openings` has none of them, and `limited` and `resolved` have no late opening. `joined_openings.py` is the only source of such streams.
- Both joined models have version 18 from me.
- Of the places that the merge settled by rule I read those that the scripts and a search for versions and counts brought up, not every one.
- Nothing of version 18 is built.

