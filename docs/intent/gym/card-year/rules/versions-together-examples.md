# rules — Worked Examples Where Rules of Several Versions Meet

Each example here needs the rules of two or more rules versions at once, so that the models of one version cannot play it. Every value follows from the requirement lines of the versions; no example adds a rule. The two models that have every version, `gym/card-year/third-model/joined/joined_a.py` and `joined_b.py`, give every value below. `joined_rows.py` in that folder reads the tables of this page, and raises each value by one, one at a time, and sees that the example then disagrees.

| Examples | Show | Rules version |
|---|---|---|
| M1 to M8 | single sentences that no example of their own version holds fast | 7, 8, 9, 17, 18 and 20 |
| W01 to W11 | what a virtual card gets back with reversals and clearing in parts | 20 |
| T1 to T14 | reversals beside an issuer that answers late or never | 17 |
| U1 | a request with a wrong proof while the issuer is silent | 17 |
| X1 to X5 | extending requests beside the issuer's late answer, a virtual card, a refund and a dispute | 13, 17, 18 and 20 |
| CD1 to CD13 | payouts and take-backs beside interest, disputes, estimates and the network's approvals | 14 and 17 |
| PB1 to PB14 | payments that come back beside payouts, refunds and disputes | 15 |
| RO1 to RO8 | an offer beside refunds, take-backs, estimates and a silent issuer | 16 and 17 |
| OA1 to OA6 | an account that opens during the year beside interest, an estimate, a return, a payout, an offer and a dispute | 18 |

**Common to all examples**, unless one says otherwise:

- `A = 2`, `START_DAY = 21,184` (1 January 2028), `DAYS = 31`, `I = 4`, `RUN_TAG = 1`, `HOLD_DAYS = 7`, `D = 0`, and the parameters of stand-in and of entry limits that `stand-in-complete-examples.md` and `entry-limits-examples.md` name. `OFFERS` is 0 but in RO1 to RO8 and OA5. M1 to M8, X1 to X5, CD1 to CD13, PB1 to PB14, RO1 to RO8 and OA1 to OA6 have `N = 4`, `LATE_FEE_FIRST = 0`, `LATE_FEE_REPEAT = 0` and `F = 0`; the others `N = 20`, `LATE_FEE_FIRST = 3,000`, `LATE_FEE_REPEAT = 4,100` and `F = 4`. The line "Run" names `R` and what else differs.
- The slots of account 0 are AUTH 1, LEDGER 3, `statement(0, 0)` 5 and APPROVAL `7 + n` for request `n`. With `N = 4` and `F = 1` the REFUND slot of account 0 is 15, and with `D = 1` beside it the DISPUTE slot is 17.
- A TICK stands at 1 January 00:00 and at every full hour after it, before any other record of that instant, and a CHECKPOINT after each one at 00:00. They are not listed.
- "Request:" stands for the two authorization legs, which go to issuer 1. They read the chip and carry the correct value for it, unless the row names another entry; `answer_ms` is 0 where the row names none, and "never" is 4,294,967,295. From version 20 on "virtual card" is the number of class 3 of the account.
- "Dropped" means accepted without output, "**emitted**" that the decision leg went out, and "refused" two dead letters of reason 11. A row **state** gives fields after every record above it and every TICK up to its time.
- `REVERSAL` states the total taken back so far. `state` is 1 open, 2 cleared, 3 declined, 4 expired, 5 reversed and 6 served. In `legs` of an approval, 1 is the record leg, 4 the report and 32 a reversal; in `flags`, 1 is `NO_APPROVAL`, 2 `OVER_CLEARED`, 4 `AFTER_END` and 32 `UNREPORTED`.

## Single sentences

### M1. A first part leaves the rest of an approval by the network held

Run: `R = 7`.

20,000 are approved by the network and reported. The first part takes 12,000 and is not the last, so 8,000 stay held (`LIFE-086`), and `100,000 − 12,000 − 8,000 = 80,000` are left to buy with. A program that ends such an approval with its first part shows 88,000.

| When | Record | Outcome |
|---|---|---|
| 31 Dec 23:00 | `ACCOUNT_OPEN` account 0, limit 100,000, cycle day 15 | dropped |
| 1 Jan 09:30 | request: account 0, request 0, 20,000, `answer_ms` never | **emitted** |
| 1 Jan 09:40 | `ADVICE` account 0, request 0, 20,000 | dropped |
| 1 Jan 10:30 | `CLEARING` account 0, request 0, 12,000, part 0, `more` 1 | dropped |
| **1 Jan 11:30** | **state** | APPROVAL 7: `state` 1, `hold` 8,000, `posted` 12,000, `flags` 0; AUTH 1: `open_to_buy` 80,000 |

### M2. A partial reversal waits for the advice and leaves the rest held

Run: `R = 7`.

5,000 of 20,000 are taken back before the network's report. The step finds both: the report opens the approval with 20,000, and the same step leaves 15,000 held (`LIFE-119`, `LIFE-086`). A program that takes a reversal before the report as the end of the approval holds nothing.

| When | Record | Outcome |
|---|---|---|
| 31 Dec 23:00 | `ACCOUNT_OPEN` account 0, limit 100,000, cycle day 15 | dropped |
| 1 Jan 09:30 | request: account 0, request 0, 20,000, `answer_ms` never | **emitted** |
| 1 Jan 09:35 | `REVERSAL` account 0, request 0, 5,000 | dropped |
| 1 Jan 09:40 | `ADVICE` account 0, request 0, 20,000 | dropped |
| **1 Jan 10:30** | **state** | APPROVAL 7: `state` 1, `hold` 15,000, `flags` 0; AUTH 1: `open_to_buy` 85,000 |

### M3. A purchase charged before its advice bears interest

Run: `R = 8`.

The charge posts 20,000 without an approval (`LIFE-080`). The day adds what is posted, whoever approved it (`INTEREST-031`): `20,000 × 1` cent-days.

| When | Record | Outcome |
|---|---|---|
| 31 Dec 23:00 | `ACCOUNT_OPEN` account 0, limit 100,000, cycle day 15 | dropped |
| 1 Jan 09:30 | request: account 0, request 0, 20,000, `answer_ms` never | **emitted** |
| 1 Jan 10:30 | `CLEARING` account 0, request 0, 20,000, part 0, `more` 0 | dropped |
| **2 Jan 00:30** | **state** | APPROVAL 7: `flags` 1; LEDGER 3: `posted_balance` 20,000, `interest_sum` 20,000 |

### M4. One step posts, credits a refund and closes a day

Run: `R = 9`, `F = 1`. No TICK after 2 Jan 23:00 and before 3 Jan 01:00.

1 January ends with 5,000 posted and adds 5,000. The step of 3 Jan 01:00 posts 3,000, credits 2,000 and closes 2 January. Of its money `u = min(3,000, 8,000 − 2,000) = 3,000` is owed from the end of the step on only (`REFUND-086`), so 2 January adds `8,000 − 2,000 − 3,000 = 3,000` (`REFUND-085`), and the sum is 8,000. A program that takes the refund off the money of the step first has `u = 1,000` and a sum of 10,000.

| When | Record | Outcome |
|---|---|---|
| 31 Dec 23:00 | `ACCOUNT_OPEN` account 0, limit 100,000, cycle day 15 | dropped |
| 1 Jan 09:30 | request: account 0, request 0, 10,000 | **emitted** |
| 1 Jan 10:30 | `CLEARING` account 0, request 0, 5,000, part 0, `more` 1 | dropped |
| **2 Jan 00:30** | **state** | LEDGER 3: `interest_sum` 5,000 |
| 2 Jan 23:30 | `CLEARING` account 0, request 0, 3,000, part 1, `more` 1 | dropped |
| 2 Jan 23:40 | `REFUND` account 0, refund 0 of request 0, 2,000 | dropped |
| **3 Jan 01:30** | **state** | LEDGER 3: `interest_sum` 8,000, `posted_balance` 6,000; REFUND 15: `new_part` 2,000 |

### M5. A refund of a purchase that was charged without an approval

Run: `R = 9`, `F = 1`.

20,000 are posted, so the refund finds something posted, with an approval or without one (`REFUND-041`): `marks` is 0, and all 5,000 are of the running cycle.

| When | Record | Outcome |
|---|---|---|
| 31 Dec 23:00 | `ACCOUNT_OPEN` account 0, limit 100,000, cycle day 15 | dropped |
| 1 Jan 09:30 | request: account 0, request 0, 20,000, `answer_ms` never | **emitted** |
| 1 Jan 09:40 | `CLEARING` account 0, request 0, 20,000, part 0, `more` 0 | dropped |
| 1 Jan 10:20 | `REFUND` account 0, refund 0 of request 0, 5,000 | dropped |
| **1 Jan 11:30** | **state** | APPROVAL 7: `flags` 1; REFUND 15: `state` 1, `marks` 0, `new_part` 5,000 |

### M6. A bad number does not mark a block

Run: `R = 17`.

The request with the number of a token that was never issued gets code 9, and the issuer sees no purchase (`STANDIN-125`). The block goes on and is at its second day on 2 January with its 10,000. A program that takes this answer for a sign of the issuer ends the block at midnight.

| When | Record | Outcome |
|---|---|---|
| 31 Dec 23:00 | `ACCOUNT_OPEN` account 0, limit 100,000, cycle day 15 | dropped |
| 1 Jan 09:30 | request: account 0, request 0, 10,000, `answer_ms` never | **emitted** |
| 1 Jan 09:32 | request: account 0, request 1, 100, contactless, first token | dropped |
| **1 Jan 09:33** | **state** | AUTH 1: `decision_log` `0x96`, `standin_block` 1 |
| **2 Jan 00:30** | **state** | AUTH 1: `standin_block` 2, `standin_sum` 10,000 |

### M7. A block is compared by what was approved, not by what is left

Run: `R = 17`.

The network approved 20,000, and the issuer knows the purchase with 20,000, of which 5,000 were taken back. The comparison takes the 20,000 on both sides (`STANDIN-151`): no break.

| When | Record | Outcome |
|---|---|---|
| 31 Dec 23:00 | `ACCOUNT_OPEN` account 0, limit 100,000, cycle day 15 | dropped |
| 1 Jan 09:30 | request: account 0, request 0, 20,000, `answer_ms` never | **emitted** |
| 1 Jan 09:31 | `LATE_ANSWER` account 0, request 0, 20,000 | dropped |
| 1 Jan 09:32 | `REVERSAL` account 0, request 0, 5,000 | dropped |
| **1 Jan 10:30** | **state** | APPROVAL 7: `state` 1, `hold` 15,000 |
| **5 Jan 00:30** | **state** | AUTH 1: `standin_block` 0; WORLD 0: `standin_breaks` 0 |

### M8. A late yes uses no points

Run: `R = 20`.

The network answered a typed purchase of 10,000. The yes of the issuer that comes after it uses none of the points either (`STANDIN-132`, `ENTRY-013`).

| When | Record | Outcome |
|---|---|---|
| 31 Dec 23:00 | `ACCOUNT_OPEN` account 0, limit 100,000, cycle day 15 | dropped |
| 1 Jan 09:30 | request: account 0, request 0, 10,000, `answer_ms` never, keyed | **emitted** |
| 1 Jan 09:31 | `LATE_ANSWER` account 0, request 0, 10,000 | dropped |
| **1 Jan 09:32** | **state** | AUTH 1: `decision_log` `0xc`, `entry_points` 0 |

## What a virtual card gets back with reversals and parts

A part and a reversal change the use of an approval, and `ENTRY-029` moves the amount left by the opposite of that change, as one sum for each approval and step. What version 7 says of the hold is taken as it stands: the step confirms with the whole amount, posts what is not posted, lowers the hold to the rest, and ends what has no rest. In each example one account has credit enough and one virtual card with a limit of 10,000, reusable unless the table says otherwise. The run has `R = 20`.

### W01. A purchase is reversed

Nothing is left of the use, so all 80 come back in the step.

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

### W02. A part of it is reversed, the rest is charged

30 come back with the reversal. The charge for the other 50 changes a hold into a posting, and the use stays 50.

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

### W03. Reversed before it is confirmed

One step confirms the whole amount and releases it. The confirmation moves nothing, the release gives 80 back. The reversal does not prevent the mark when it comes before the record leg: `posted` stays 0.

| When | Record | Outcome |
|---|---|---|
| 31 Dec 23:00 | `ACCOUNT_OPEN` account 0, limit 1,000,000, cycle day 15 | dropped |
| 31 Dec 23:00 | `CREDENTIAL` account 0, issue virtual card, reusable, 10,000, last month 3 | dropped |
| 1 Jan 09:30 | request: account 0, request 0, 8,000, online, virtual card | **emitted** |
| **1 Jan 09:30** | **state** | AUTH 1: `card_left` 2,000 |
| 1 Jan 09:40 | `REVERSAL` account 0, request 0, 8,000 | dropped |
| **1 Jan 09:40** | **state** | AUTH 1: `card_left` 2,000 |
| **1 Jan 10:00** | **state** | AUTH 1: `card_left` 10,000; APPROVAL 7: `state` 5, `hold` 0, `posted` 0 |

### W04. Two parts, together less than the approval

After the first part 30 are posted and 50 held: the use is still 80. The final part ends the hold, and the 10 that nobody claimed come back.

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

### W05. Three parts and a reversal in one step

The approval stands at 8,000 − 2,500 = 5,500. Of that 1,000 + 2,000 + 1,500 = 4,500 are posted and 1,000 stay held. The use falls from 8,000 to 5,500, and 2,500 come back as one sum.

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

### W06. A part, the end of the hold, a late part

The end of the hold gives back the 50 that are still held. The late part takes them again.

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

### W07. Approved, reversed, approved again

A merchant reverses each approval and charges all of them afterwards. He need not wait for a hold to end: every hour gives him the whole limit anew. A charge after a reversal is posted in full. Three rounds bring 300 dollars from a card limited to 100.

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

### W08. A reversal of more than was approved

The approval stands at 0 and not below. No more comes back than was taken.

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

### W09. A reversal after the charge

Nothing is held any more, and a reversal does not lower what is posted. The card gets nothing back. The account still owes the 80.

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

### W10. A single-use card

The amount comes back and the card stays ended: the next request gets 9.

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

### W11. Legs that contradict each other, reversed

The decision was made for the card itself. The virtual card gets 50 that it never gave, as in E27 of `entry-limits-examples.md`.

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

### What reversals and virtual cards leave open

- **How often W07 can be repeated.** The credit limit bounds each approval, and what is charged counts against it. A claimed purchase also uses points: with 100 points a merchant gets at most 100 rounds of 99.99 dollars in a cycle, 9,999 dollars, or 50 rounds of 100.00. A purchase with a confirmed online authentication uses none, and then only the number of steps and of request numbers bounds the rounds. The figure of `entry-limits-design.md` §5.3 holds without reversals.
- **Rule 3 of `entry-limits-design.md` §5 and the state 5.** Only an approval that was open is reversed, and its answer is on it already. So a window close never meets a marked approval in state 5 whose answer it still has to write, and `ENTRY-031` needs no change.
- **The mark and the parts.** Bit 1 of `legs` says in version 7 that a part was taken. The mark does not look at it but at `posted`, the sum of the parts that a step has posted: one of them before the record leg prevents the mark, as the one charge does here.
- **A reversal alone in front of the record leg** leaves `posted` at 0. The mark is set (W03).

## A shop that hears nothing takes its request back

The source gives the shop's side a general duty: when the answer cannot be delivered, the request is reversed in full. The run has `R = 17`, account 0 a limit of 50,000, and the purchase is one of 20,000 at 1 January 09:30, request 0. In T1 to T6 the issuer answered in time and the answer was lost on the way to the shop. In T7 to T14 the issuer is silent or late, the network approves and counts 20,000, and its answer does not reach the shop.

### T1. Taken back within the hour

One step opens the hold and frees it.

| When | Record | Outcome |
|---|---|---|
| 31 Dec 23:00 | `ACCOUNT_OPEN` account 0, limit 50,000, cycle day 15 | dropped |
| 1 Jan 09:30 | request: account 0, request 0, 20,000 | **emitted** |
| 1 Jan 09:30:40 | `REVERSAL` account 0, request 0, 20,000 | dropped |
| **1 Jan 10:00** | **state** | APPROVAL 7: `state` 5, `response` 1, `legs` 33, `hold` 0, `settled_s` 122,400, `posted` 0; AUTH 1: `open_to_buy` 50,000; LEDGER 3: `confirmed_holds` 0 |

### T2. Taken back after the step

The hold is freed one step later.

| When | Record | Outcome |
|---|---|---|
| 31 Dec 23:00 | `ACCOUNT_OPEN` account 0, limit 50,000, cycle day 15 | dropped |
| 1 Jan 09:30 | request: account 0, request 0, 20,000 | **emitted** |
| **1 Jan 10:00** | **state** | APPROVAL 7: `state` 1, `hold` 20,000; AUTH 1: `open_to_buy` 30,000 |
| 1 Jan 10:20 | `REVERSAL` account 0, request 0, 20,000 | dropped |
| **1 Jan 11:00** | **state** | APPROVAL 7: `state` 5, `legs` 33, `hold` 0, `settled_s` 126,000; AUTH 1: `open_to_buy` 50,000 |

### T3. The reversal overtakes the request

The reversal stands in the approval's slot and waits for the request. The values are those of T1.

| When | Record | Outcome |
|---|---|---|
| 31 Dec 23:00 | `ACCOUNT_OPEN` account 0, limit 50,000, cycle day 15 | dropped |
| 1 Jan 09:30 | `REVERSAL` account 0, request 0, 20,000 | dropped |
| 1 Jan 09:31 | request: account 0, request 0, 20,000 | **emitted** |
| **1 Jan 10:00** | **state** | APPROVAL 7: `state` 5, `response` 1, `legs` 33, `hold` 0, `settled_s` 122,400, `posted` 0; AUTH 1: `open_to_buy` 50,000; LEDGER 3: `confirmed_holds` 0 |

### T4. The reversal is lost

Nothing but its term ends the hold.

| When | Record | Outcome |
|---|---|---|
| 31 Dec 23:00 | `ACCOUNT_OPEN` account 0, limit 50,000, cycle day 15 | dropped |
| 1 Jan 09:30 | request: account 0, request 0, 20,000 | **emitted** |
| **8 Jan 23:00** | **state** | APPROVAL 7: `state` 1, `hold` 20,000; AUTH 1: `open_to_buy` 30,000 |
| **9 Jan 00:00** | **state** | APPROVAL 7: `state` 4, `hold` 0; AUTH 1: `open_to_buy` 50,000 |

### T5. Taken back and charged all the same

A charge always posts and is flagged: nothing was left to claim, so `flags` is `4 + 2 = 6`.

| When | Record | Outcome |
|---|---|---|
| 31 Dec 23:00 | `ACCOUNT_OPEN` account 0, limit 50,000, cycle day 15 | dropped |
| 1 Jan 09:30 | request: account 0, request 0, 20,000 | **emitted** |
| 1 Jan 09:30:40 | `REVERSAL` account 0, request 0, 20,000 | dropped |
| **1 Jan 10:00** | **state** | APPROVAL 7: `state` 5, `response` 1, `legs` 33, `hold` 0, `settled_s` 122,400, `posted` 0; AUTH 1: `open_to_buy` 50,000; LEDGER 3: `confirmed_holds` 0 |
| 3 Jan 12:20 | `CLEARING` account 0, request 0, 20,000, part 0, `more` 0 | dropped |
| **3 Jan 13:00** | **state** | APPROVAL 7: `state` 5, `posted` 20,000, `flags` 6; LEDGER 3: `posted_balance` 20,000; AUTH 1: `open_to_buy` 30,000 |

### T6. The issuer had refused

There is nothing to free.

| When | Record | Outcome |
|---|---|---|
| 31 Dec 23:00 | `ACCOUNT_OPEN` account 0, limit 50,000, cycle day 15 | dropped |
| 1 Jan 09:30 | request: account 0, request 0, 60,000 | dropped |
| 1 Jan 09:30:40 | `REVERSAL` account 0, request 0, 60,000 | dropped |
| **1 Jan 10:00** | **state** | APPROVAL 7: `state` 3, `response` 2, `hold` 0; AUTH 1: `open_to_buy` 50,000 |

### T7. Taken back before the report

The reversal waits, and the report leaves no hold behind. The network's count does not go back: the block still counts 1 and 20,000, so `50,000 − 20,000 = 30,000` is left for its first day. The limits bound what the network promised in the issuer's name. A shop that takes a purchase back gives the promise up, and the network could count it back; nothing read says that it does. The error is towards fewer approvals and ends with the block.

| When | Record | Outcome |
|---|---|---|
| 31 Dec 23:00 | `ACCOUNT_OPEN` account 0, limit 50,000, cycle day 15 | dropped |
| 1 Jan 09:30 | request: account 0, request 0, 20,000, `answer_ms` never | **emitted** |
| 1 Jan 09:30:40 | `REVERSAL` account 0, request 0, 20,000 | dropped |
| **1 Jan 10:00** | **state** | APPROVAL 7: `state` 0, `response` 6, `legs` 33, `hold` 0; AUTH 1: `open_to_buy` 50,000 |
| 1 Jan 10:30 | `ADVICE` account 0, request 0, 20,000 | dropped |
| **1 Jan 11:00** | **state** | APPROVAL 7: `state` 5, `legs` 37, `hold` 0, `flags` 0; AUTH 1: `open_to_buy` 50,000, `standin_count` 1, `standin_sum` 20,000 |

### T8. Taken back after the report

`REVERSED` stands beside `response` 6.

| When | Record | Outcome |
|---|---|---|
| 31 Dec 23:00 | `ACCOUNT_OPEN` account 0, limit 50,000, cycle day 15 | dropped |
| 1 Jan 09:30 | request: account 0, request 0, 20,000, `answer_ms` never | **emitted** |
| 1 Jan 10:30 | `ADVICE` account 0, request 0, 20,000 | dropped |
| **1 Jan 11:00** | **state** | APPROVAL 7: `state` 1, `response` 6, `hold` 20,000; AUTH 1: `open_to_buy` 30,000 |
| 1 Jan 11:20 | `REVERSAL` account 0, request 0, 20,000 | dropped |
| **1 Jan 12:00** | **state** | APPROVAL 7: `state` 5, `response` 6, `hold` 0; AUTH 1: `open_to_buy` 50,000 |

### T9. Taken back after a late yes

Until the step the 20,000 are reserved, so the request for 40,000 is refused. `recon_breaks` stays 0, since the late yes and the record agree, and `REVERSED` stands beside `response` 12.

| When | Record | Outcome |
|---|---|---|
| 31 Dec 23:00 | `ACCOUNT_OPEN` account 0, limit 50,000, cycle day 15 | dropped |
| 1 Jan 09:30 | request: account 0, request 0, 20,000, `answer_ms` 9,000 | **emitted** |
| 1 Jan 09:30:09 | `LATE_ANSWER` account 0, request 0, 20,000 | dropped |
| 1 Jan 09:30:40 | `REVERSAL` account 0, request 0, 20,000 | dropped |
| 1 Jan 09:40 | request: account 0, request 1, 40,000 | dropped |
| **1 Jan 09:40** | **state** | AUTH 1: `decision_log` `0x2c`, `holds_window` 20,000 |
| **1 Jan 10:00** | **state** | APPROVAL 7: `state` 5, `response` 12, `hold` 0; AUTH 1: `open_to_buy` 50,000; WORLD 0: `recon_breaks` 0 |

### T10. The network refused

The shop, told nothing, reverses what the network had refused (`response` 7).

| When | Record | Outcome |
|---|---|---|
| 31 Dec 23:00 | `ACCOUNT_OPEN` account 0, limit 50,000, cycle day 15 | dropped |
| 1 Jan 09:30 | request: account 0, request 0, 20,001, `answer_ms` never | dropped |
| 1 Jan 09:30:40 | `REVERSAL` account 0, request 0, 20,001 | dropped |
| **1 Jan 10:00** | **state** | APPROVAL 7: `state` 3, `response` 7, `hold` 0; AUTH 1: `open_to_buy` 50,000 |

### T11. The report comes after the end of the block

An answer in time to another request ends the block at midnight, before any report. The mark and `REVERSED` stand together in the end, so an invariant that wants `flags` 0 on a reversed approval leaves bit 5 out.

| When | Record | Outcome |
|---|---|---|
| 31 Dec 23:00 | `ACCOUNT_OPEN` account 0, limit 50,000, cycle day 15 | dropped |
| 1 Jan 09:30 | request: account 0, request 0, 20,000, `answer_ms` never | **emitted** |
| 1 Jan 09:30:40 | `REVERSAL` account 0, request 0, 20,000 | dropped |
| 1 Jan 12:30 | request: account 0, request 1, 100 | **emitted** |
| **2 Jan 00:00** | **state** | APPROVAL 7: `state` 0, `flags` 32; WORLD 0: `standin_breaks` 1; AUTH 1: `standin_block` 0 |
| 2 Jan 09:30 | `ADVICE` account 0, request 0, 20,000 | dropped |
| **2 Jan 10:00** | **state** | APPROVAL 7: `state` 5, `flags` 32, `hold` 0; WORLD 0: `standin_breaks` 1; AUTH 1: `open_to_buy` 49,900 |

### T12. Approved beyond the log

The seventeenth request of an hour has no entry in the log: the shop hears nothing in any case, and reverses. The reversal does not mend the count, and the block ends with a break.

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

### T13. Taken back and asked again

The shop asks again as request 1, late as well. The network counts both, 40,000 on the first day, and the reversal of request 0 frees request 0 alone.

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

### T14. Neither a reversal nor a report

No report comes either. The approval is `PENDING` for good and marked at the end of the block. It has no hold, so there is nothing to free.

| When | Record | Outcome |
|---|---|---|
| 31 Dec 23:00 | `ACCOUNT_OPEN` account 0, limit 50,000, cycle day 15 | dropped |
| 1 Jan 09:30 | request: account 0, request 0, 20,000, `answer_ms` never | **emitted** |
| **5 Jan 00:00** | **state** | APPROVAL 7: `state` 0, `response` 6, `flags` 32, `hold` 0; WORLD 0: `standin_breaks` 1; AUTH 1: `standin_block` 0, `open_to_buy` 50,000 |
| **20 Jan 00:00** | **state** | APPROVAL 7: `state` 0, `flags` 32, `hold` 0; AUTH 1: `open_to_buy` 50,000 |

## A failed check while the issuer is silent

### U1. A wrong value, and a late answer that names it

The run has `R = 17`. The value that proves the card is wrong, in a request with an `answer_ms` of 9,000. It is a dead letter before the network or the issuer sees it: no log entry, no count, no sum, no block, and its number stays free. Nine seconds later a late answer names it all the same, finds entry 0 and has no effect, as when nothing was asked (S82 of `stand-in-complete-examples.md`). An open block is not marked by such a request either, in time or late: nobody answered it. The genuine request with the same number is answered as if nothing had come before it, and in time it marks.

| When | Record | Outcome |
|---|---|---|
| 31 Dec 23:00 | `ACCOUNT_OPEN` account 0, limit 50,000, cycle day 15 | dropped |
| 1 Jan 09:30 | request: account 0, request 0, 20,000, `answer_ms` 9,000 with a wrong value | refused |
| 1 Jan 09:30:09 | `LATE_ANSWER` account 0, request 0, 20,000 | dropped |
| **1 Jan 09:30:09** | **state** | AUTH 1: `decision_log` `0x0`, `standin_count` 0, `standin_sum` 0, `standin_block` 0, `network_next` 0, `window_next` 0, `holds_window` 0 |
| **1 Jan 10:00** | **state** | APPROVAL 7: `state` 0, `response` 0, `legs` 0, `hold` 0; AUTH 1: `open_to_buy` 50,000 |
| 1 Jan 10:30 | request: account 0, request 0, 20,000 | **emitted** |
| **1 Jan 11:00** | **state** | APPROVAL 7: `state` 1, `response` 1, `hold` 20,000; AUTH 1: `open_to_buy` 30,000 |

## Extending requests beside later versions

An *estimate* is a request whose amount can still be raised, and a request that *extends* it adds to it, also for 0, which only renews its term (`approval-kinds-design.md` §2).

### X1. A late answer to an extension for 0

Run: `R = 17`.

The issuer answers the extension after nine seconds. Its answer has the amount 0 as the request has, and is accepted (`LIFE-218`). It is a yes, so the log entry becomes 12 and nothing is reserved (`STANDIN-130`, `STANDIN-131`). The step confirms the extension by it, and it joins: no money moves, and the term of the estimate starts anew at 11:00.

| When | Record | Outcome |
|---|---|---|
| 31 Dec 23:00 | `ACCOUNT_OPEN` account 0, limit 50,000, cycle day 15 | dropped |
| 1 Jan 09:30 | request: account 0, request 0, 30,000, estimate | **emitted** |
| **1 Jan 10:00** | **state** | APPROVAL 7: `state` 1, `hold` 30,000, `settled_s` 122,400 |
| 1 Jan 10:30 | request: account 0, request 1, 0, extends request 0, `answer_ms` 9,000 | **emitted** |
| 1 Jan 10:30:09 | `LATE_ANSWER` account 0, request 1, 0 | dropped |
| **1 Jan 10:30:09** | **state** | AUTH 1: `decision_log` `0xc`, `holds_window` 0 |
| **1 Jan 11:00** | **state** | APPROVAL 7: `state` 1, `hold` 30,000, `settled_s` 126,000; APPROVAL 8: `state` 6, `response` 12 |

### X2. The same on an account over its limit

Run: `R = 17`.

A charge without an approval leaves the account 40,000 over what it may owe. The late answer asks whether 0 is at most `open_to_buy − holds_window`, which is below 0, so it is a late no and changes nothing (`STANDIN-129`). In time the same request would have been approved (`LIFE-154`). The network's approval stands all the same, and the extension joins with its report, an hour later than in X1.

| When | Record | Outcome |
|---|---|---|
| 31 Dec 23:00 | `ACCOUNT_OPEN` account 0, limit 50,000, cycle day 15 | dropped |
| 1 Jan 09:30 | request: account 0, request 0, 30,000, estimate | **emitted** |
| 1 Jan 09:40 | `CLEARING` account 0, request 3, 60,000, part 0, `more` 0 | dropped |
| **1 Jan 10:00** | **state** | APPROVAL 7: `state` 1, `hold` 30,000, `settled_s` 122,400; AUTH 1: `open_to_buy` −40,000 |
| 1 Jan 10:30 | request: account 0, request 1, 0, extends request 0, `answer_ms` 9,000 | **emitted** |
| 1 Jan 10:30:09 | `LATE_ANSWER` account 0, request 1, 0 | dropped |
| **1 Jan 10:30:09** | **state** | AUTH 1: `decision_log` `0x6`, `holds_window` 0 |
| **1 Jan 11:00** | **state** | APPROVAL 7: `settled_s` 122,400; APPROVAL 8: `state` 0, `response` 6 |
| 1 Jan 11:10 | `ADVICE` account 0, request 1, 0 | dropped |
| **1 Jan 12:00** | **state** | APPROVAL 7: `state` 1, `hold` 30,000, `settled_s` 129,600; APPROVAL 8: `state` 6, `response` 6 |

### X3. An extension for 0 on a virtual card that is overdrawn

Run: `R = 20`.

A charge under an approval that was taken back leaves 10,000 less than nothing on the card. The extension for 0 takes nothing from it and is approved (`ENTRY-017`), as it is on an account over its limit (`LIFE-154`). One for 1 cent is declined by the card.

| When | Record | Outcome |
|---|---|---|
| 31 Dec 23:00 | `ACCOUNT_OPEN` account 0, limit 1,000,000, cycle day 15 | dropped |
| 31 Dec 23:00 | `CREDENTIAL` account 0, issue virtual card, reusable, 10,000, last month 3 | dropped |
| 1 Jan 09:10 | request: account 0, request 0, 10,000, online, virtual card | **emitted** |
| 1 Jan 09:20 | `REVERSAL` account 0, request 0, 10,000 | dropped |
| 1 Jan 10:10 | request: account 0, request 1, 10,000, estimate, online, virtual card | **emitted** |
| 1 Jan 10:20 | `CLEARING` account 0, request 0, 10,000, part 0, `more` 0 | dropped |
| **1 Jan 11:00** | **state** | AUTH 1: `card_left` −10,000; APPROVAL 8: `state` 1, `hold` 10,000, `settled_s` 126,000 |
| 1 Jan 11:10 | request: account 0, request 2, 0, extends request 1, online, virtual card | **emitted** |
| 1 Jan 11:20 | request: account 0, request 3, 1, extends request 1, online, virtual card | dropped |
| **1 Jan 12:00** | **state** | AUTH 1: `card_left` −10,000; APPROVAL 8: `state` 1, `hold` 10,000, `settled_s` 129,600; APPROVAL 9: `state` 6, `response` 1; APPROVAL 10: `state` 3, `response` 10 |

### X4. Cleared, refunded and disputed under two numbers

Run: `R = 13`, `F = 1`, `D = 1`.

A merchant clears the extension under its own number, although its amount has joined the estimate (`approval-kinds-design.md` §7.5). Then the 25,000 of the purchase come back under the first number, and the cardholder disputes the 10,000 under the second. Refunds and disputes meet by number, so neither sees the other: the refund goes beyond what number 0 has posted, and the dispute finds its 10,000 untouched. Both count in full, and the cardholder has 35,000 for a purchase of 25,000.

| When | Record | Outcome |
|---|---|---|
| 31 Dec 23:00 | `ACCOUNT_OPEN` account 0, limit 50,000, cycle day 15 | dropped |
| 1 Jan 09:30 | request: account 0, request 0, 15,000, estimate | **emitted** |
| 1 Jan 10:30 | request: account 0, request 1, 10,000, extends request 0 | **emitted** |
| **1 Jan 11:00** | **state** | APPROVAL 7: `state` 1, `hold` 25,000, `request_amount` 25,000; APPROVAL 8: `state` 6, `request_amount` 0 |
| 1 Jan 11:10 | `CLEARING` account 0, request 0, 15,000, part 0, `more` 0 | dropped |
| 1 Jan 11:20 | `CLEARING` account 0, request 1, 10,000, part 0, `more` 0 | dropped |
| **1 Jan 12:00** | **state** | APPROVAL 7: `state` 2, `posted` 15,000; APPROVAL 8: `state` 6, `posted` 10,000, `flags` 0; LEDGER 3: `posted_balance` 25,000 |
| 1 Jan 12:10 | `REFUND` account 0, refund 0 of request 0, 25,000 | dropped |
| 1 Jan 13:10 | `DISPUTE_CLAIM` account 0, dispute 0 about request 1, 10,000, posted on 1 January, statement 0 | dropped |
| 1 Jan 13:20 | `DISPUTE_VERDICT` account 0, dispute 0, for the cardholder, 10,000 | dropped |
| **1 Jan 14:00** | **state** | REFUND 15: `marks` 1; DISPUTE 17: `state` 2, `credited` 10,000, `refunded` 0; LEDGER 3: `posted_balance` −10,000 |

### X5. A join takes an amount out of a block

Run: `R = 17`.

The network approves an extension of 10,000 and reports it, and nothing is lost. The extension joins an estimate that the issuer had approved, and its own amount becomes 0. When the block ends, the sum of its approvals is 0 and the network's sum 10,000, so `standin_breaks` rises (`STANDIN-151`). With extending requests the count is no sign of a lost report (`approval-kinds-design.md` §17).

| When | Record | Outcome |
|---|---|---|
| 31 Dec 23:00 | `ACCOUNT_OPEN` account 0, limit 50,000, cycle day 15 | dropped |
| 1 Jan 09:30 | request: account 0, request 0, 15,000, estimate | **emitted** |
| 1 Jan 10:30 | request: account 0, request 1, 10,000, extends request 0, `answer_ms` never | **emitted** |
| 1 Jan 10:40 | `ADVICE` account 0, request 1, 10,000 | dropped |
| **1 Jan 11:00** | **state** | APPROVAL 7: `state` 1, `hold` 25,000; APPROVAL 8: `state` 6, `request_amount` 0; AUTH 1: `standin_sum` 10,000, `standin_count` 1 |
| 1 Jan 11:30 | request: account 0, request 2, 1,000 | **emitted** |
| **2 Jan 00:30** | **state** | AUTH 1: `standin_sum` 0, `standin_count` 0; WORLD 0: `standin_breaks` 1 |

## Payouts and take-backs beside interest, disputes and estimates

The slots of account 0 behind its approvals follow from `DAYS`, `F` and `D`; each example names those that it reads.

### CD1. A request ends on the day on which a dispute lapses

Run: `R = 14`, `F = 1`, `D = 1`, `DAYS = 80`.

The cardholder claims 30,000 of 1 January, pays the balance and has no credit while the claim is open. The asked payout of the 10th falls on 15 March, the day on which the dispute lapses in the cardholder's favour. The disputes come first (`PAYOUT-036`), so the credit of that day is paid out: 30,000. A program that pays before the lapse finds a balance of 0, ends the request and leaves 30,000 on the account.

| When | Record | Outcome |
|---|---|---|
| 31 Dec 23:00 | `ACCOUNT_OPEN` account 0, limit 100,000, cycle day 15 | dropped |
| 1 Jan 10:10 | request: account 0, request 0, 30,000 | **emitted** |
| 1 Jan 10:20 | `CLEARING` account 0, request 0, 30,000, part 0, `more` 0 | dropped |
| 1 Jan 13:10 | `DISPUTE_CLAIM` account 0, dispute 0 about request 0, 30,000, posted on 1 January, statement 0 | dropped |
| 2 Jan 10:10 | `PAYMENT` account 0, payment 0, 30,000 | dropped |
| 10 Mar 12:10 | `PAYOUT_REQUEST` account 0 | dropped |
| **15 Mar 23:00** | **state** | LEDGER 3: `posted_balance` 0; DISPUTE 21: `state` 1; PAYOUT 23: `state` 1, `received_day` 21,253 |
| **16 Mar 00:00** | **state** | DISPUTE 21: `state` 5, `credited` 30,000; PAYOUT 23: `state` 0, `ended` 1; PAYOUT 36: `state` 1, `amount` 30,000, `day` 21,258, `cycle` 2, `marks` 0; LEDGER 3: `posted_balance` 0; STATEMENT 7: `new_balance` 0 |

### CD2. A dispute is credited and paid out, and then the merchant returns the money

Run: `R = 14`, `F = 1`, `D = 1`.

The credit of the dispute goes out on 7 January. The refund that follows names the same purchase, whose 30,000 the bank has already given back, so it takes nothing off (`DISP-156`): `debit` 30,000, and no debt and no second credit. Its take-back then adds nothing either, since it adds only what the refund took off (`PAYOUT-039`).

| When | Record | Outcome |
|---|---|---|
| 31 Dec 23:00 | `ACCOUNT_OPEN` account 0, limit 100,000, cycle day 15 | dropped |
| 1 Jan 10:10 | request: account 0, request 0, 30,000 | **emitted** |
| 1 Jan 10:20 | `CLEARING` account 0, request 0, 30,000, part 0, `more` 0 | dropped |
| 1 Jan 13:10 | `DISPUTE_CLAIM` account 0, dispute 0 about request 0, 30,000, posted on 1 January, statement 0 | dropped |
| 2 Jan 10:10 | `PAYMENT` account 0, payment 0, 30,000 | dropped |
| 2 Jan 11:10 | `DISPUTE_VERDICT` account 0, dispute 0, for the cardholder, 30,000 | dropped |
| 2 Jan 12:10 | `PAYOUT_REQUEST` account 0 | dropped |
| **8 Jan 00:00** | **state** | LEDGER 3: `posted_balance` 0; PAYOUT 21: `amount` 30,000, `day` 21,190 |
| 9 Jan 10:10 | `REFUND` account 0, refund 0 of request 0, 30,000 | dropped |
| **9 Jan 11:00** | **state** | REFUND 15: `state` 1, `debit` 30,000, `marks` 0; LEDGER 3: `posted_balance` 0 |
| 9 Jan 12:10 | `REFUND_TAKE_BACK` account 0, refund 0, 30,000, reason 2 | dropped |
| **9 Jan 13:00** | **state** | REFUND 15: `state` 2; LEDGER 3: `posted_balance` 0; AUTH 1: `open_to_buy` 100,000 |

### CD3. Taken back before the due day, and nothing paid

Run: `R = 14`, `F = 1`, `DAYS = 91`.

Statement 2 closes on 1 March with 100,000, due on 24 March (day 21,267). The refund stands on 5 March only. Nothing is paid, so interest counts from the cut: 23 days from 2 to 24 March at 100,000, less the one day on which the refund stood (`PAYOUT-136`), 2,200,000. Nothing is past due: the minimum is asked only of what a refund never took off. A program that forgets the day shows 2,300,000, and one that leaves the refund on the statement shows 0.

| When | Record | Outcome |
|---|---|---|
| 31 Dec 23:00 | `ACCOUNT_OPEN` account 0, limit 100,000, cycle day 1, rate 2,400 | dropped |
| 10 Feb 10:10 | request: account 0, request 0, 100,000 | **emitted** |
| 10 Feb 10:20 | `CLEARING` account 0, request 0, 100,000, part 0, `more` 0 | dropped |
| 5 Mar 10:10 | `REFUND` account 0, refund 0 of request 0, 100,000 | dropped |
| 6 Mar 10:10 | `REFUND_TAKE_BACK` account 0, refund 0, 100,000, reason 1 | dropped |
| **25 Mar 00:00** | **state** | STATEMENT 7: `new_balance` 100,000, `cut_day` 21,245, `due_day` 21,267; LEDGER 3: `past_due` 0, `cycle_late_fee` 0, `grace` 2, `interest_sum` 2,200,000, `posted_balance` 100,000 |

### CD4. Taken back after the due day

Run: `R = 14`, `F = 1`, `DAYS = 91`.

The refund stands on the due day, 24 March, so the statement counts as paid in full (`PAYOUT-137`), and the next day's take-back does not open it again: no interest and nothing past due, and 100,000 owed in the new cycle. A program that judges the due day again from the table of the 26th charges 2,300,000.

| When | Record | Outcome |
|---|---|---|
| 31 Dec 23:00 | `ACCOUNT_OPEN` account 0, limit 100,000, cycle day 1, rate 2,400 | dropped |
| 10 Feb 10:10 | request: account 0, request 0, 100,000 | **emitted** |
| 10 Feb 10:20 | `CLEARING` account 0, request 0, 100,000, part 0, `more` 0 | dropped |
| 24 Mar 10:10 | `REFUND` account 0, refund 0 of request 0, 100,000 | dropped |
| 25 Mar 10:10 | `REFUND_TAKE_BACK` account 0, refund 0, 100,000, reason 1 | dropped |
| **26 Mar 00:00** | **state** | REFUND 19: `state` 2; LEDGER 3: `past_due` 0, `grace` 0, `interest_sum` 0, `posted_balance` 100,000 |

### CD5. An estimate keeps its money back for thirty days

Run: `R = 14`.

An estimate of 140,000 is approved against a limit of 100,000 and a credit of 50,000, and its hold lasts thirty days (rules version 13). On 23 January, after an ordinary hold would have ended, the room is `100,000 − 140,000 = −40,000`: 10,000 of the 50,000 go out, and the payout is marked as held back. The clearing then ends at the limit. A program that ends the hold after seven days pays 50,000, and the clearing leaves 140,000 owed.

| When | Record | Outcome |
|---|---|---|
| 31 Dec 23:00 | `ACCOUNT_OPEN` account 0, limit 100,000, cycle day 15 | dropped |
| 3 Jan 10:10 | `PAYMENT` account 0, payment 0, 50,000 | dropped |
| 3 Jan 11:10 | request: account 0, request 0, 140,000, estimate | **emitted** |
| 18 Jan 10:10 | `PAYOUT_REQUEST` account 0 | dropped |
| **24 Jan 00:00** | **state** | APPROVAL 7: `state` 1, `hold` 140,000; PAYOUT 19: `amount` 10,000, `marks` 1; LEDGER 3: `posted_balance` −40,000; AUTH 1: `open_to_buy` 0 |
| 25 Jan 10:10 | `CLEARING` account 0, request 0, 140,000, part 0, `more` 0 | dropped |
| **25 Jan 11:00** | **state** | LEDGER 3: `posted_balance` 100,000, `confirmed_holds` 0 |

### CD6. The refund of a disputed purchase is taken back while the claim is open

Run: `R = 14`, `F = 1`, `D = 1`.

The refund lowers what the dispute can still credit (`DISP-164`); its take-back raises it again (`PAYOUT-140`). The verdict then credits the whole 60,000. A program that leaves `refunded` at 60,000 credits nothing, and the cardholder wins the dispute and owes the purchase.

| When | Record | Outcome |
|---|---|---|
| 31 Dec 23:00 | `ACCOUNT_OPEN` account 0, limit 100,000, cycle day 15 | dropped |
| 1 Jan 10:10 | request: account 0, request 0, 60,000 | **emitted** |
| 1 Jan 10:20 | `CLEARING` account 0, request 0, 60,000, part 0, `more` 0 | dropped |
| 1 Jan 13:10 | `DISPUTE_CLAIM` account 0, dispute 0 about request 0, 60,000, posted on 1 January, statement 0 | dropped |
| 10 Jan 10:10 | `REFUND` account 0, refund 0 of request 0, 60,000 | dropped |
| **10 Jan 11:00** | **state** | DISPUTE 17: `state` 1, `refunded` 60,000; LEDGER 3: `posted_balance` 0 |
| 11 Jan 10:10 | `REFUND_TAKE_BACK` account 0, refund 0, 60,000, reason 2 | dropped |
| **11 Jan 11:00** | **state** | DISPUTE 17: `state` 1, `refunded` 0; LEDGER 3: `posted_balance` 60,000 |
| 12 Jan 10:10 | `DISPUTE_VERDICT` account 0, dispute 0, for the cardholder, 60,000 | dropped |
| **12 Jan 11:00** | **state** | DISPUTE 17: `state` 2, `credited` 60,000; LEDGER 3: `posted_balance` 0 |

### CD7. The dispute is decided before the refund is taken back

Run: `R = 14`, `F = 1`, `D = 2`, `DAYS = 60`, `LATE_FEE_FIRST = 3,000`.

The same records with the verdict before the take-back. The dispute credits nothing, since the refund has returned the money. The take-back would leave the cardholder owing 60,000 for a claim that was won. So what was found wrong stays of the refund, here all of it (`PAYOUT-143`, `PAYOUT-144`), and nothing is owed: the next statement asks for nothing, no late fee follows, and that the same claim cannot be made again costs nobody anything.

| When | Record | Outcome |
|---|---|---|
| 31 Dec 23:00 | `ACCOUNT_OPEN` account 0, limit 100,000, cycle day 15 | dropped |
| 1 Jan 10:10 | request: account 0, request 0, 60,000 | **emitted** |
| 1 Jan 10:20 | `CLEARING` account 0, request 0, 60,000, part 0, `more` 0 | dropped |
| 5 Jan 13:10 | `DISPUTE_CLAIM` account 0, dispute 0 about request 0, 60,000, posted on 1 January, statement 0 | dropped |
| 10 Jan 10:10 | `REFUND` account 0, refund 0 of request 0, 60,000 | dropped |
| 11 Jan 10:10 | `DISPUTE_VERDICT` account 0, dispute 0, for the cardholder, 60,000 | dropped |
| 11 Jan 11:10 | `REFUND_TAKE_BACK` account 0, refund 0, 60,000, reason 2 | dropped |
| **11 Jan 12:00** | **state** | DISPUTE 19: `state` 2, `credited` 0, `refunded` 60,000; REFUND 17: `state` 2, `raised` 60,000, `stays` 60,000; LEDGER 3: `posted_balance` 0 |
| 12 Jan 10:10 | `DISPUTE_CLAIM` account 0, dispute 1 about request 0, 60,000, posted on 1 January, statement 0 | dropped |
| **12 Jan 12:00** | **state** | DISPUTE 20: `state` 9 |
| **11 Feb 00:00** | **state** | STATEMENT 5: `new_balance` 0, `minimum_due` 0; LEDGER 3: `posted_balance` 0, `past_due` 0, `cycle_late_fee` 0 |

### CD8. The interest of the cycle comes before the payout of an old credit

Run: `R = 14`, `PAYOUT_CYCLES = 2`, `DAYS = 92`.

The statement of 1 February is not paid by its due day, so February charges 50,000 for 28 days, 920, and the payment of 60,000 leaves a credit of 9,080 on the statement of 1 March. The purchase of 90,000 on 5 March stands for ten days, on which `90,000 − 9,080` are owed: 809,200 cent-days, 532 of interest. The statement of 1 April would be the second in credit, so the credit goes out at that close, after the interest (`PAYOUT-036`): 8,548. A program that pays before the interest sends 9,080 and leaves a statement of 532.

| When | Record | Outcome |
|---|---|---|
| 31 Dec 23:00 | `ACCOUNT_OPEN` account 0, limit 100,000, cycle day 1, rate 2,400 | dropped |
| 10 Jan 10:10 | request: account 0, request 0, 50,000 | **emitted** |
| 10 Jan 10:20 | `CLEARING` account 0, request 0, 50,000, part 0, `more` 0 | dropped |
| 1 Mar 10:10 | `PAYMENT` account 0, payment 0, 60,000 | dropped |
| **2 Mar 00:00** | **state** | STATEMENT 7: `new_balance` −9,080, `interest_sum` 1,400,000 |
| 5 Mar 10:10 | request: account 0, request 1, 90,000 | **emitted** |
| 5 Mar 10:20 | `CLEARING` account 0, request 1, 90,000, part 0, `more` 0 | dropped |
| 15 Mar 10:10 | `PAYMENT` account 0, payment 1, 90,000 | dropped |
| **2 Apr 00:00** | **state** | STATEMENT 8: `new_balance` 0, `interest_sum` 809,200; PAYOUT 39: `state` 1, `amount` 8,548, `day` 21,275, `cycle` 3, `marks` 0; LEDGER 3: `posted_balance` 0 |

### CD9. The day on which a refund stood is not given back a second time

Run: `R = 14`, `F = 1`, `D = 1`, `DAYS = 60`.

5,000 are bought on 5 January, refunded on the 13th and the refund is taken back on the 14th. Up to the 20th the purchase counts on fifteen days, the 13th left out: 75,000 cent-days. From the day of the claim on it is set aside. When the cardholder wins, those fifteen days go back and nothing is left. The 13th brought nothing and gives nothing back (`PAYOUT-138`). A program that takes the refund off that day twice leaves 5,000.

| When | Record | Outcome |
|---|---|---|
| 31 Dec 23:00 | `ACCOUNT_OPEN` account 0, limit 100,000, cycle day 1, rate 3,650 | dropped |
| 5 Jan 10:10 | request: account 0, request 0, 5,000 | **emitted** |
| 5 Jan 10:20 | `CLEARING` account 0, request 0, 5,000, part 0, `more` 0 | dropped |
| 13 Jan 10:10 | `REFUND` account 0, refund 0 of request 0, 5,000 | dropped |
| 14 Jan 10:10 | `REFUND_TAKE_BACK` account 0, refund 0, 5,000, reason 1 | dropped |
| 21 Jan 10:10 | `DISPUTE_CLAIM` account 0, dispute 0 about request 0, 5,000, posted on 5 January, statement 1 | dropped |
| **24 Jan 00:00** | **state** | LEDGER 3: `interest_sum` 75,000, `posted_balance` 5,000 |
| 24 Jan 10:10 | `DISPUTE_VERDICT` account 0, dispute 0, for the cardholder, 5,000 | dropped |
| **25 Jan 00:00** | **state** | LEDGER 3: `interest_sum` 0, `posted_balance` 0 |

### CD10. A refund of a part, taken back after the verdict

Run: `R = 14`, `F = 1`, `D = 1`.

30,000 of the 60,000 in dispute come back before the verdict, so the dispute credits the other 30,000. All 60,000 were found wrong. The take-back puts nothing on again: `min(60,000, 60,000 − 0) − 30,000 = 30,000` stay of the refund. A program that judges nothing again leaves 30,000 owed.

| When | Record | Outcome |
|---|---|---|
| 31 Dec 23:00 | `ACCOUNT_OPEN` account 0, limit 100,000, cycle day 15 | dropped |
| 1 Jan 10:10 | request: account 0, request 0, 60,000 | **emitted** |
| 1 Jan 10:20 | `CLEARING` account 0, request 0, 60,000, part 0, `more` 0 | dropped |
| 5 Jan 13:10 | `DISPUTE_CLAIM` account 0, dispute 0 about request 0, 60,000, posted on 1 January, statement 0 | dropped |
| 10 Jan 10:10 | `REFUND` account 0, refund 0 of request 0, 30,000 | dropped |
| 11 Jan 10:10 | `DISPUTE_VERDICT` account 0, dispute 0, for the cardholder, 60,000 | dropped |
| **11 Jan 11:00** | **state** | DISPUTE 17: `state` 2, `credited` 30,000, `refunded` 30,000; LEDGER 3: `posted_balance` 0 |
| 11 Jan 11:10 | `REFUND_TAKE_BACK` account 0, refund 0, 30,000, reason 2 | dropped |
| **11 Jan 12:00** | **state** | REFUND 15: `state` 2, `raised` 30,000, `stays` 30,000; DISPUTE 17: `credited` 30,000, `refunded` 30,000; LEDGER 3: `posted_balance` 0 |

### CD11. A refund that goes before the due day leaves the dispute as it was

Run: `R = 14`, `F = 1`, `D = 1`, `DAYS = 60`.

60,000 are in dispute, so the statement asks for nothing. The refund of the 10th is gone on the 11th. For the statement it never came (`PAYOUT-137`), and neither does it count in the most that the dispute can leave out of it (`PAYOUT-138`). Counted there, the 60,000 would be asked for, and the day after the due day would show `60,000 × 22 = 1,320,000` cent-days: the 23 days up to the due day, without the one on which the refund stood.

| When | Record | Outcome |
|---|---|---|
| 31 Dec 23:00 | `ACCOUNT_OPEN` account 0, limit 100,000, cycle day 1, rate 3,650 | dropped |
| 1 Jan 10:10 | request: account 0, request 0, 60,000 | **emitted** |
| 1 Jan 10:20 | `CLEARING` account 0, request 0, 60,000, part 0, `more` 0 | dropped |
| 3 Jan 13:10 | `DISPUTE_CLAIM` account 0, dispute 0 about request 0, 60,000, posted on 1 January, statement 0 | dropped |
| 10 Jan 10:10 | `REFUND` account 0, refund 0 of request 0, 60,000 | dropped |
| 11 Jan 10:10 | `REFUND_TAKE_BACK` account 0, refund 0, 60,000, reason 2 | dropped |
| **11 Jan 11:00** | **state** | DISPUTE 19: `state` 1, `refunded` 0; LEDGER 3: `posted_balance` 60,000 |
| **25 Jan 00:00** | **state** | LEDGER 3: `posted_balance` 60,000, `interest_sum` 0, `past_due` 0 |

### CD12. The second refund goes, and what the first has returned stays returned

Run: `R = 14`, `F = 2`, `D = 1`.

100,000 are in dispute, and the first refund returns 60,000 of them. Then a part of 200,000 is posted that nobody disputes, so the second refund, of 100,000, returns nothing of the dispute, and its `raised` is 0 (`PAYOUT-142`). When it is taken back, `refunded` stays 60,000, and the dispute credits `100,000 − 60,000 = 40,000`. `300,000 − 60,000 − 40,000 = 200,000` are owed. A program that lowers `refunded` by all that the second refund takes off credits 100,000.

| When | Record | Outcome |
|---|---|---|
| 31 Dec 23:00 | `ACCOUNT_OPEN` account 0, limit 400,000, cycle day 15 | dropped |
| 1 Jan 10:10 | request: account 0, request 0, 300,000 | **emitted** |
| 1 Jan 10:20 | `CLEARING` account 0, request 0, 100,000, part 0, `more` 1 | dropped |
| 3 Jan 13:10 | `DISPUTE_CLAIM` account 0, dispute 0 about request 0, 100,000, posted on 1 January, statement 0 | dropped |
| 5 Jan 10:10 | `REFUND` account 0, refund 0 of request 0, 60,000 | dropped |
| 5 Jan 11:10 | `CLEARING` account 0, request 0, 200,000, part 1, `more` 0 | dropped |
| 5 Jan 12:10 | `REFUND` account 0, refund 1 of request 0, 100,000 | dropped |
| **5 Jan 13:00** | **state** | REFUND 15: `raised` 60,000; REFUND 16: `raised` 0; DISPUTE 19: `refunded` 60,000 |
| 6 Jan 10:10 | `REFUND_TAKE_BACK` account 0, refund 1, 100,000, reason 2 | dropped |
| **6 Jan 11:00** | **state** | DISPUTE 19: `refunded` 60,000; LEDGER 3: `posted_balance` 240,000 |
| 7 Jan 10:10 | `DISPUTE_VERDICT` account 0, dispute 0, for the cardholder, 100,000 | dropped |
| **7 Jan 11:00** | **state** | DISPUTE 19: `state` 2, `credited` 40,000; LEDGER 3: `posted_balance` 200,000 |

### CD13. What the network has approved and nobody has reported stays in the account

Run: `R = 17`, `F = 1`, `PAYOUT_DAYS = 2`.

A refund that names no purchase leaves a credit of 30,000 on an account with a limit of 10,000. While the issuer is silent the network approves 20,000. No hold shows them before the report or the charge comes, but `AUTH.standin_sum` does. The payout of 5 January leaves room for them: `10,000 + 30,000 − 20,000 = 20,000` go out with the mark `HELD_BACK` (`PAYOUT-145`), and after the charge 10,000 are owed, the limit. A program that looks at the holds alone pays 30,000 and leaves 20,000 owed.

| When | Record | Outcome |
|---|---|---|
| 31 Dec 23:00 | `ACCOUNT_OPEN` account 0, limit 10,000, cycle day 15 | dropped |
| 3 Jan 10:10 | `REFUND` account 0, refund 0 of no request, 30,000 | dropped |
| 3 Jan 11:10 | `PAYOUT_REQUEST` account 0 | dropped |
| 5 Jan 10:10 | request: account 0, request 0, 20,000, `answer_ms` never | **emitted** |
| **5 Jan 11:00** | **state** | AUTH 1: `standin_sum` 20,000; LEDGER 3: `posted_balance` −30,000, `confirmed_holds` 0 |
| **6 Jan 00:00** | **state** | PAYOUT 19: `state` 1, `amount` 20,000, `day` 21,188, `marks` 1; LEDGER 3: `posted_balance` −10,000 |
| 6 Jan 10:10 | `CLEARING` account 0, request 0, 20,000, part 0, `more` 0 | dropped |
| **6 Jan 11:00** | **state** | LEDGER 3: `posted_balance` 10,000 |

## Payments that come back beside payouts, refunds and disputes

`PAYMENT_RETURN` names the payment by its number, its amount and its time. The place of payment `m` of account 0 is the PAYMENT slot that each example names. `PLACES` is the least that is allowed.

### PB1. A payment is paid out and comes back

Run: `R = 15`.

99,999,999 are paid to an account that owes nothing and has a limit of 50,000. All of it is held (`PAY-075`), so the room on the pay day is `50,000 + 99,999,999 − 99,999,999 = 50,000` (`PAY-192`), and 50,000 go out with the mark `HELD_BACK`. The payment comes back two days later. The payout stands, and 50,000 are owed. A program that pays out the whole credit has lost 99,999,999.

| When | Record | Outcome |
|---|---|---|
| 31 Dec 23:00 | `ACCOUNT_OPEN` account 0, limit 50,000, cycle day 15 | dropped |
| 3 Jan 10:10 | `PAYMENT` account 0, payment 0, 99,999,999 | dropped |
| 3 Jan 11:10 | `PAYOUT_REQUEST` account 0 | dropped |
| **9 Jan 00:00** | **state** | PAYOUT 17: `state` 1, `amount` 50,000, `day` 21,191, `marks` 1; LEDGER 3: `posted_balance` −99,949,999; AUTH 1: `open_to_buy` 0; PAYMENT 31: `state` 1, `held` 99,999,999 |
| 10 Jan 10:10 | `PAYMENT_RETURN` account 0, payment 0, 99,999,999 of 3 Jan 10:10 | dropped |
| **10 Jan 11:00** | **state** | PAYMENT 31: `state` 2, `returned_day` 21,193; LEDGER 3: `posted_balance` 50,000; AUTH 1: `open_to_buy` 0 |

### PB2. Held money leaves no room for a take-back

Run: `R = 15`, `F = 1`.

A purchase of 50,000 is refunded, and 30,000 are paid that nobody owes. With a hold of 10,000 the take-back of the refund needs `−30,000 + 10,000 + 50,000 = 30,000` of the limit of 50,000. But the 30,000 can still come back, and then 60,000 would be owed: the take-back is refused (`PAY-192`, `PAYOUT-038`). A program that leaves held money out of the room accepts it.

| When | Record | Outcome |
|---|---|---|
| 31 Dec 23:00 | `ACCOUNT_OPEN` account 0, limit 50,000, cycle day 15 | dropped |
| 1 Jan 10:10 | request: account 0, request 0, 50,000 | **emitted** |
| 1 Jan 10:20 | `CLEARING` account 0, request 0, 50,000, part 0, `more` 0 | dropped |
| 2 Jan 10:10 | `REFUND` account 0, refund 0 of request 0, 50,000 | dropped |
| 2 Jan 12:10 | `PAYMENT` account 0, payment 0, 30,000 | dropped |
| 3 Jan 08:10 | request: account 0, request 1, 10,000 | **emitted** |
| 3 Jan 10:10 | `REFUND_TAKE_BACK` account 0, refund 0, 50,000, reason 1 | dropped |
| **3 Jan 11:00** | **state** | REFUND 15: `state` 1, `legs` 1, `marks` 8; LEDGER 3: `posted_balance` −30,000; PAYMENT 33: `held` 30,000; AUTH 1: `open_to_buy` 40,000 |

### PB3. A refund and a payment settle a statement, and the payment comes back

Run: `R = 15`, `F = 1`, `DAYS = 60`, `LATE_FEE_FIRST = 3,000`.

Statement 0 closes on 1 January with 100,000, due on 24 January. 40,000 are refunded and 60,000 paid. On 28 January the 60,000 come back, and they alone are missing, since the refund has lowered what is kept as missing (`PAY-190`): `60,000 × 23 + 60,000 × 3 = 1,560,000` for the days from the cut to 24 January and the three since. The minimum of 2,500 is missed and its fee charged. A program that keeps the statement's whole balance as missing counts `100,000 × 23`.

| When | Record | Outcome |
|---|---|---|
| 31 Dec 23:00 | `ACCOUNT_OPEN` account 0, limit 200,000, cycle day 1, rate 3,650 | dropped |
| 1 Jan 10:10 | request: account 0, request 0, 100,000 | **emitted** |
| 1 Jan 10:20 | `CLEARING` account 0, request 0, 100,000, part 0, `more` 0 | dropped |
| 10 Jan 10:10 | `REFUND` account 0, refund 0 of request 0, 40,000 | dropped |
| 20 Jan 10:10 | `PAYMENT` account 0, payment 0, 60,000 | dropped |
| **25 Jan 00:00** | **state** | LEDGER 3: `posted_balance` 0, `interest_sum` 0, `grace` 0, `past_due` 0 |
| 28 Jan 10:10 | `PAYMENT_RETURN` account 0, payment 0, 60,000 of 20 Jan 10:10 | dropped |
| **28 Jan 11:00** | **state** | LEDGER 3: `posted_balance` 62,500, `interest_sum` 1,560,000, `grace` 2, `past_due` 1, `cycle_late_fee` 2,500; PAYMENT 43: `state` 2, `marks` 2, `fee_charged` 2,500 |

### PB4. The same with a refund that was taken back

Run: `R = 15`, `F = 1`, `DAYS = 60`.

The refund of 40,000 stands on 10 January only, and the whole 100,000 are paid on the 20th. When they come back, 100,000 are missing again (`PAY-191`). The day on which the refund stood is taken off (`PAY-142`, `PAYOUT-136`): `100,000 × 23 − 40,000 × 1 + 100,000 × 3 = 2,560,000`.

| When | Record | Outcome |
|---|---|---|
| 31 Dec 23:00 | `ACCOUNT_OPEN` account 0, limit 200,000, cycle day 1, rate 3,650 | dropped |
| 1 Jan 10:10 | request: account 0, request 0, 100,000 | **emitted** |
| 1 Jan 10:20 | `CLEARING` account 0, request 0, 100,000, part 0, `more` 0 | dropped |
| 10 Jan 10:10 | `REFUND` account 0, refund 0 of request 0, 40,000 | dropped |
| 11 Jan 10:10 | `REFUND_TAKE_BACK` account 0, refund 0, 40,000, reason 1 | dropped |
| 20 Jan 10:10 | `PAYMENT` account 0, payment 0, 100,000 | dropped |
| 28 Jan 10:10 | `PAYMENT_RETURN` account 0, payment 0, 100,000 of 20 Jan 10:10 | dropped |
| **28 Jan 11:00** | **state** | LEDGER 3: `posted_balance` 100,000, `interest_sum` 2,560,000, `grace` 2, `past_due` 1, `cycle_late_fee` 0 |

### PB5. The fee after a refund that left less than the minimum

Run: `R = 15`, `F = 1`, `LATE_FEE_FIRST = 3,000`.

10,000 stand on statement 0, with a minimum of 2,500. A refund of 9,000 leaves 1,000 to pay, so 1,000 is what the payment of 2,500 had to cover. When it comes back, the fee is no more than that (`PAY-063`): 1,000. A program that reads `minimum_due` charges 2,500.

| When | Record | Outcome |
|---|---|---|
| 31 Dec 23:00 | `ACCOUNT_OPEN` account 0, limit 100,000, cycle day 1 | dropped |
| 1 Jan 10:10 | request: account 0, request 0, 10,000 | **emitted** |
| 1 Jan 10:20 | `CLEARING` account 0, request 0, 10,000, part 0, `more` 0 | dropped |
| 10 Jan 10:10 | `REFUND` account 0, refund 0 of request 0, 9,000 | dropped |
| 20 Jan 10:10 | `PAYMENT` account 0, payment 0, 2,500 | dropped |
| 28 Jan 10:10 | `PAYMENT_RETURN` account 0, payment 0, 2,500 of 20 Jan 10:10 | dropped |
| **28 Jan 11:00** | **state** | LEDGER 3: `posted_balance` 2,000, `past_due` 1, `cycle_late_fee` 1,000; PAYMENT 33: `held` 1,500, `fee_charged` 1,000 |

### PB6. A dispute that is won after the payment came back

Run: `R = 15`, `D = 1`, `LATE_FEE_FIRST = 3,000`.

The payment of the whole statement comes back, and the minimum of 2,500 is charged as a fee. Then 28,000 of the 30,000 turn out to be wrong. The statement should have asked for 2,000, and nothing that stands was paid on it (`PAY-189`). So the fee is not undone; it may be 2,000 at most, and 500 go back (`DISP-089`). A program that counts the 30,000 that came back as paid gives the whole fee back.

| When | Record | Outcome |
|---|---|---|
| 31 Dec 23:00 | `ACCOUNT_OPEN` account 0, limit 100,000, cycle day 1 | dropped |
| 1 Jan 10:10 | request: account 0, request 0, 30,000 | **emitted** |
| 1 Jan 10:20 | `CLEARING` account 0, request 0, 30,000, part 0, `more` 0 | dropped |
| 20 Jan 10:10 | `PAYMENT` account 0, payment 0, 30,000 | dropped |
| 28 Jan 10:10 | `PAYMENT_RETURN` account 0, payment 0, 30,000 of 20 Jan 10:10 | dropped |
| **28 Jan 11:00** | **state** | LEDGER 3: `posted_balance` 32,500, `cycle_late_fee` 2,500; PAYMENT 33: `state` 2, `fee_charged` 2,500 |
| 29 Jan 10:10 | `DISPUTE_CLAIM` account 0, dispute 0 about request 0, 28,000, posted on 1 January, statement 0 | dropped |
| 30 Jan 10:10 | `DISPUTE_VERDICT` account 0, dispute 0, for the cardholder, 28,000 | dropped |
| **30 Jan 11:00** | **state** | DISPUTE 15: `state` 2, `credited` 28,000, `fee_credited` 500; LEDGER 3: `posted_balance` 4,000 |

### PB7. The same after the next statement

Run: `R = 15`, `D = 1`, `DAYS = 40`, `LATE_FEE_FIRST = 3,000`.

The payment comes back on 5 February, when statement 1 is cut with a balance of 0. The fee is charged in the cycle of statement 2, but it is the fee for missing statement 0, and the place of the payment says so (`PAY-188`). So the dispute gives 500 of it back here too. A program that takes it for the fee of statement 1, which asked for nothing, gives back nothing.

| When | Record | Outcome |
|---|---|---|
| 31 Dec 23:00 | `ACCOUNT_OPEN` account 0, limit 100,000, cycle day 1 | dropped |
| 1 Jan 10:10 | request: account 0, request 0, 30,000 | **emitted** |
| 1 Jan 10:20 | `CLEARING` account 0, request 0, 30,000, part 0, `more` 0 | dropped |
| 20 Jan 10:10 | `PAYMENT` account 0, payment 0, 30,000 | dropped |
| 5 Feb 10:10 | `PAYMENT_RETURN` account 0, payment 0, 30,000 of 20 Jan 10:10 | dropped |
| **5 Feb 11:00** | **state** | STATEMENT 6: `new_balance` 0, `payments` 30,000, `late_fee` 0; LEDGER 3: `posted_balance` 32,500, `past_due` 0, `cycle_late_fee` 2,500; PAYMENT 37: `state` 2, `marks` 2, `credited_cycle` 1, `returned_cycle` 2, `fee_charged` 2,500 |
| 6 Feb 10:10 | `DISPUTE_CLAIM` account 0, dispute 0 about request 0, 28,000, posted on 1 January, statement 0 | dropped |
| 7 Feb 10:10 | `DISPUTE_VERDICT` account 0, dispute 0, for the cardholder, 28,000 | dropped |
| **7 Feb 11:00** | **state** | DISPUTE 17: `state` 2, `credited` 28,000, `fee_credited` 500; LEDGER 3: `posted_balance` 4,000 |

### PB8. A refund after the due day does not help the payment that came back

Run: `R = 15`, `F = 1`, `LATE_FEE_FIRST = 3,000`.

As PB5, but the refund of 9,000 comes on 26 January, two days after the due day. The test had passed with the payment alone, and it is made again as it stood on that day (`DISP-161`, `AFTER_TEST`): 2,500 were missing and 2,500 are charged. A program that counts the refund charges 1,000.

| When | Record | Outcome |
|---|---|---|
| 31 Dec 23:00 | `ACCOUNT_OPEN` account 0, limit 100,000, cycle day 1 | dropped |
| 1 Jan 10:10 | request: account 0, request 0, 10,000 | **emitted** |
| 1 Jan 10:20 | `CLEARING` account 0, request 0, 10,000, part 0, `more` 0 | dropped |
| 20 Jan 10:10 | `PAYMENT` account 0, payment 0, 2,500 | dropped |
| 26 Jan 10:10 | `REFUND` account 0, refund 0 of request 0, 9,000 | dropped |
| 28 Jan 10:10 | `PAYMENT_RETURN` account 0, payment 0, 2,500 of 20 Jan 10:10 | dropped |
| **28 Jan 11:00** | **state** | REFUND 15: `marks` 4; LEDGER 3: `posted_balance` 3,500, `past_due` 1, `cycle_late_fee` 2,500; PAYMENT 33: `held` 0, `fee_charged` 2,500 |

### PB9. The interest of a disputed account

Run: `R = 15`, `D = 1`.

28,000 of 30,000 are in dispute, and the 2,000 that are left are paid and come back. The account is then that of the same records without the payment: the statement stands unpaid with 2,000, `2,000 × 23 = 46,000` cent-days up to its due day, and `2,000 × 3 = 6,000` since (`PAY-205`). A program that keeps what was missing when the statement was cut charges the 28,000 too: `30,000 × 23 + 2,000 × 3 = 696,000`. When the cardholder wins, nothing of the sum goes back, for the 28,000 were never in it.

| When | Record | Outcome |
|---|---|---|
| 31 Dec 23:00 | `ACCOUNT_OPEN` account 0, limit 100,000, cycle day 1, rate 3,650 | dropped |
| 1 Jan 10:10 | request: account 0, request 0, 30,000 | **emitted** |
| 1 Jan 10:20 | `CLEARING` account 0, request 0, 30,000, part 0, `more` 0 | dropped |
| 3 Jan 10:10 | `DISPUTE_CLAIM` account 0, dispute 0 about request 0, 28,000, posted on 1 January, statement 0 | dropped |
| 20 Jan 10:10 | `PAYMENT` account 0, payment 0, 2,000 | dropped |
| **28 Jan 00:00** | **state** | LEDGER 3: `posted_balance` 28,000, `interest_sum` 0, `grace` 0 |
| 28 Jan 10:10 | `PAYMENT_RETURN` account 0, payment 0, 2,000 of 20 Jan 10:10 | dropped |
| **28 Jan 11:00** | **state** | LEDGER 3: `posted_balance` 30,000, `interest_sum` 52,000, `grace` 2; PAYMENT 33: `state` 2, `interest_added` 0 |
| 29 Jan 10:10 | `DISPUTE_VERDICT` account 0, dispute 0, for the cardholder, 28,000 | dropped |
| **29 Jan 11:00** | **state** | DISPUTE 15: `state` 2, `credited` 28,000, `interest_credited` 0; LEDGER 3: `posted_balance` 2,000, `interest_sum` 54,000 |

### PB10. A late fee that a dispute gave back is charged again, and given back once

Run: `R = 15`, `D = 2`, `LATE_FEE_FIRST = 3,000`.

The minimum of 2,500 is missed, and the fee is 2,500. Then 28,000 of the 30,000 are found wrong. The statement should have asked for the 2,000 that were paid a day late, so the fee goes back whole. When the 2,000 come back, nothing was paid on it, and the fee is `min(2,500, 2,000) = 2,000`, as on the same account without the payment (`PAY-209`), although the cycle has had its fee. The 2,000 stand on the payment with the mark `FEE_AGAIN` (4). A second claim is won for the other 2,000: the statement should have asked for nothing, and the 2,000 go back. 2,500 and 2,000 were charged, and the same was given back. A program that lets the second dispute give back a part of the fee without charging it again has given back 4,500 of 2,500.

| When | Record | Outcome |
|---|---|---|
| 31 Dec 23:00 | `ACCOUNT_OPEN` account 0, limit 100,000, cycle day 1 | dropped |
| 1 Jan 10:10 | request: account 0, request 0, 30,000 | **emitted** |
| 1 Jan 10:20 | `CLEARING` account 0, request 0, 30,000, part 0, `more` 0 | dropped |
| 25 Jan 10:10 | `PAYMENT` account 0, payment 0, 2,000 | dropped |
| **25 Jan 11:00** | **state** | LEDGER 3: `posted_balance` 30,500, `cycle_late_fee` 2,500 |
| 26 Jan 10:10 | `DISPUTE_CLAIM` account 0, dispute 0 about request 0, 28,000, posted on 1 January, statement 0 | dropped |
| 27 Jan 10:10 | `DISPUTE_VERDICT` account 0, dispute 0, for the cardholder, 28,000 | dropped |
| **27 Jan 11:00** | **state** | DISPUTE 15: `credited` 28,000, `fee_credited` 2,500; LEDGER 3: `posted_balance` 0 |
| 28 Jan 10:10 | `PAYMENT_RETURN` account 0, payment 0, 2,000 of 25 Jan 10:10 | dropped |
| **28 Jan 11:00** | **state** | DISPUTE 15: `fee_credited` 2,500; LEDGER 3: `posted_balance` 4,000, `cycle_late_fee` 2,500; PAYMENT 35: `marks` 4, `fee_charged` 2,000, `interest_added` 0 |
| 29 Jan 10:10 | `DISPUTE_CLAIM` account 0, dispute 1 about request 0, 2,000, posted on 1 January, statement 0, reason 1 | dropped |
| 30 Jan 10:10 | `DISPUTE_VERDICT` account 0, dispute 1, for the cardholder, 2,000 | dropped |
| **30 Jan 11:00** | **state** | DISPUTE 15: `fee_credited` 2,500; DISPUTE 16: `state` 2, `credited` 2,000, `fee_credited` 2,000; LEDGER 3: `posted_balance` 0 |

### PB11. A claim that was denied long ago

Run: `R = 15`, `D = 1`, `DAYS = 60`.

1,000 of 30,000 were in dispute for three days in January, and the claim was denied. The payment of the whole statement comes back on 10 February. The account is then that of the same records without the payment. The 1,000 bear no interest up to 24 February, the due day of the statement after the denial (`DISP-140`), so S1 should have charged 29,000 on each of the 31 days from 2 January to 1 February: 899,000 cent-days or 899 cents. The running cycle has `(30,899 − 1,000) × 8 = 239,192`.

| When | Record | Outcome |
|---|---|---|
| 31 Dec 23:00 | `ACCOUNT_OPEN` account 0, limit 100,000, cycle day 1, rate 3,650 | dropped |
| 1 Jan 10:10 | request: account 0, request 0, 30,000 | **emitted** |
| 1 Jan 10:20 | `CLEARING` account 0, request 0, 30,000, part 0, `more` 0 | dropped |
| 5 Jan 10:10 | `DISPUTE_CLAIM` account 0, dispute 0 about request 0, 1,000, posted on 1 January, statement 0 | dropped |
| 8 Jan 10:10 | `DISPUTE_VERDICT` account 0, dispute 0, against the cardholder, 1,000 | dropped |
| 20 Jan 10:10 | `PAYMENT` account 0, payment 0, 30,000 | dropped |
| **10 Feb 00:00** | **state** | LEDGER 3: `posted_balance` 0, `interest_sum` 0, `grace` 0; DISPUTE 17: `state` 4 |
| 10 Feb 10:10 | `PAYMENT_RETURN` account 0, payment 0, 30,000 of 20 Jan 10:10 | dropped |
| **10 Feb 11:00** | **state** | LEDGER 3: `posted_balance` 30,899, `interest_sum` 239,192, `grace` 1; PAYMENT 43: `interest_added` 899, `sum0` 899,000 |

### PB12. The payment comes back first, and then a claim is won

Run: `R = 15`, `D = 1`, `DAYS = 60`.

The same account without a claim in January. After the return 1,000 of the purchase are claimed and found wrong. They come back with their interest in S1 as it stands without the payment, `1,000 × 31` cent-days or 31 cents, although the printed statement shows no interest at all (`PAY-195`, `PAY-210`). `30,930 − 1,000 − 31 = 29,899` are owed, and `29,899 × 23 = 687,677` cent-days stand in the sum after the due day of S1.

| When | Record | Outcome |
|---|---|---|
| 31 Dec 23:00 | `ACCOUNT_OPEN` account 0, limit 100,000, cycle day 1, rate 3,650 | dropped |
| 1 Jan 10:10 | request: account 0, request 0, 30,000 | **emitted** |
| 1 Jan 10:20 | `CLEARING` account 0, request 0, 30,000, part 0, `more` 0 | dropped |
| 20 Jan 10:10 | `PAYMENT` account 0, payment 0, 30,000 | dropped |
| 10 Feb 10:10 | `PAYMENT_RETURN` account 0, payment 0, 30,000 of 20 Jan 10:10 | dropped |
| 11 Feb 10:10 | `DISPUTE_CLAIM` account 0, dispute 0 about request 0, 1,000, posted on 1 January, statement 0 | dropped |
| 12 Feb 10:10 | `DISPUTE_VERDICT` account 0, dispute 0, for the cardholder, 1,000 | dropped |
| **12 Feb 11:00** | **state** | STATEMENT 6: `interest_sum` 0; DISPUTE 17: `state` 2, `credited` 1,000, `interest_credited` 31; LEDGER 3: `posted_balance` 29,899, `interest_sum` 298,990 |
| **25 Feb 00:00** | **state** | LEDGER 3: `posted_balance` 29,899, `interest_sum` 687,677, `past_due` 1, `grace` 3 |

### PB13. Money that can still come back is not paid out after its statements

Run: `R = 15`, `DAYS = 80`, `PAYOUT_CYCLES = 2`.

200,000 are paid to an account that owes nothing and has a limit of 50,000. After the second statement in a row that ends in credit an aged payout is due. But the whole 200,000 can come back until the 60th day after the payment (`PAY-043`), and that is more than the limit: nothing goes out at the close of 15 February, and VC6 does not ask for it (`PAYOUT-086`). At the close of 15 March the money is free, and all of it goes out. A program that leaves held money out of the room pays 200,000 in February, far above the limit, and has lost them if the payment comes back.

| When | Record | Outcome |
|---|---|---|
| 31 Dec 23:00 | `ACCOUNT_OPEN` account 0, limit 50,000, cycle day 15 | dropped |
| 3 Jan 10:10 | `PAYMENT` account 0, payment 0, 200,000 | dropped |
| **16 Feb 00:00** | **state** | STATEMENT 5: `new_balance` −200,000; STATEMENT 6: `new_balance` −200,000; PAYMENT 53: `held` 200,000; LEDGER 3: `posted_balance` −200,000 |
| **16 Mar 00:00** | **state** | STATEMENT 7: `new_balance` 0; PAYMENT 53: `held` 200,000; LEDGER 3: `posted_balance` 0 |

### PB14. A claim keeps what it found when a payment comes back

Run: `R = 15`, `D = 1`, `DAYS = 60`. No TICK after 24 Jan 12:00 and before 26 Jan 12:00.

Two purchases of 30,000 and 20,000, none paid. One step takes the claim about the second and closes the 24th, the due day, behind it. So the claim came while no interest ran, and the 20,000 stay out of every day from the 25th on, though the opening day of the dispute lies after the due day. 1,000 are paid and come back. They were paid after the due day, so the return changes neither whether the cycle began charged nor how its test ended, and the claim keeps what it found (`PAY-201`): `30,000 × 23 + 20,000 × 15 + 30,000 × 4 = 1,110,000` cent-days, as without the payment. A program that judges the claim again has 1,190,000, 80 cents more.

| When | Record | Outcome |
|---|---|---|
| 31 Dec 23:00 | `ACCOUNT_OPEN` account 0, limit 200,000, cycle day 1, rate 3,650 | dropped |
| 1 Jan 10:10 | request: account 0, request 0, 30,000 | **emitted** |
| 1 Jan 10:20 | `CLEARING` account 0, request 0, 30,000, part 0, `more` 0 | dropped |
| 10 Jan 11:10 | request: account 0, request 1, 20,000 | **emitted** |
| 10 Jan 11:20 | `CLEARING` account 0, request 1, 20,000, part 0, `more` 0 | dropped |
| 25 Jan 10:10 | `DISPUTE_CLAIM` account 0, dispute 0 about request 1, 20,000, posted on 10 January, statement 1 | dropped |
| **26 Jan 12:00** | **state** | DISPUTE 17: `marks` 1; LEDGER 3: `interest_sum` 1,020,000, `grace` 2 |
| 27 Jan 10:10 | `PAYMENT` account 0, payment 0, 1,000 | dropped |
| 29 Jan 10:10 | `PAYMENT_RETURN` account 0, payment 0, 1,000 of 27 Jan 10:10 | dropped |
| **29 Jan 11:00** | **state** | DISPUTE 17: `marks` 1; LEDGER 3: `posted_balance` 50,000, `interest_sum` 1,110,000, `grace` 2 |

## An offer beside refunds, estimates and a silent issuer

Account 0 has the standard rate 3,650 and one offer, whose window is 2 January to 1 February and whose last day is 1 August. A purchase of 9,000 is below its least amount and standard, one of 60,000 belongs to it. So the statement of 1 February has the parts 9,000 and 60,000, and a minimum of 2,500, which goes to the offer first. The OFFER slot and the OFFER_STATEMENT slots of account 0 stand behind its PAYMENT and HISTORY slots.

### RO1. The goods of the offer go back, and the minimum pays the other debt

Run: `R = 16`, `OFFERS = 1`, `F = 1`, `DAYS = 61`.

The refund takes the whole offer part off the statement. The 2,500 that had paid for it now pay for the standard part (`OFFER-122`, `OFFER-123`), of which 6,500 are left on the due day: `6,500 × 23 + 6,500 × 6 = 188,500` cent-days, 188 cents. `offer_paid` has the refund in it. A program that takes the refund off the offer balance alone is left with a credit of 2,500 beside a debt of 9,000.

| When | Record | Outcome |
|---|---|---|
| 31 Dec 23:00 | `ACCOUNT_OPEN` account 0, limit 1,000,000, cycle day 1, rate 3,650 | dropped |
| 1 Jan 10:10 | `RATE_OFFER` account 0, promotional at 730, least 10,000, window 1, further 6 | dropped |
| 10 Jan 10:10 | request: account 0, request 0, 9,000 | **emitted** |
| 10 Jan 10:20 | `CLEARING` account 0, request 0, 9,000, part 0, `more` 0 | dropped |
| 12 Jan 10:10 | request: account 0, request 1, 60,000 | **emitted** |
| 12 Jan 10:20 | `CLEARING` account 0, request 1, 60,000, part 0, `more` 0 | dropped |
| 10 Feb 10:10 | `PAYMENT` account 0, payment 0, 2,500 | dropped |
| **10 Feb 11:00** | **state** | LEDGER 3: `posted_balance` 66,500; OFFER 211: `offer_balance` 57,500 |
| 12 Feb 10:10 | `REFUND` account 0, refund 0 of request 1, 60,000 | dropped |
| **12 Feb 11:00** | **state** | LEDGER 3: `posted_balance` 6,500; OFFER 211: `offer_balance` 0 |
| **2 Mar 00:00** | **state** | STATEMENT 7: `interest_sum` 188,500, `new_balance` 6,688; OFFER_STATEMENT 215: `offer_paid` 60,000, `offer_balance` 0, `offer_interest_sum` 0 |

### RO2. The same refund, taken back the next day

Run: `R = 16`, `OFFERS = 1`, `F = 1`, `DAYS = 61`.

Both balances are again what they were (`OFFER-127`). On the due day 57,500 of the offer part and 9,000 of the standard part are open. The refund stood on one day, 12 February, and for it the offer part costs nothing (`OFFER-129`): `57,500 × 23 + 57,500 × 6 − 57,500 = 1,610,000`, which at 730 are 322 cents. The standard part was no lower on that day: `9,000 × 23 + 9,000 × 6 = 261,000`. A program that forgets the day shows 1,667,500.

| When | Record | Outcome |
|---|---|---|
| 31 Dec 23:00 | `ACCOUNT_OPEN` account 0, limit 1,000,000, cycle day 1, rate 3,650 | dropped |
| 1 Jan 10:10 | `RATE_OFFER` account 0, promotional at 730, least 10,000, window 1, further 6 | dropped |
| 10 Jan 10:10 | request: account 0, request 0, 9,000 | **emitted** |
| 10 Jan 10:20 | `CLEARING` account 0, request 0, 9,000, part 0, `more` 0 | dropped |
| 12 Jan 10:10 | request: account 0, request 1, 60,000 | **emitted** |
| 12 Jan 10:20 | `CLEARING` account 0, request 1, 60,000, part 0, `more` 0 | dropped |
| 10 Feb 10:10 | `PAYMENT` account 0, payment 0, 2,500 | dropped |
| 12 Feb 10:10 | `REFUND` account 0, refund 0 of request 1, 60,000 | dropped |
| 13 Feb 10:10 | `REFUND_TAKE_BACK` account 0, refund 0, 60,000, reason 1 | dropped |
| **13 Feb 11:00** | **state** | REFUND 19: `state` 2; LEDGER 3: `posted_balance` 66,500; OFFER 211: `offer_balance` 57,500 |
| **2 Mar 00:00** | **state** | STATEMENT 7: `interest_sum` 261,000, `new_balance` 67,083; OFFER_STATEMENT 215: `offer_paid` 2,500, `offer_balance` 57,822, `offer_interest_sum` 1,610,000 |

### RO3. A take-back after the next statement

Run: `R = 16`, `OFFERS = 1`, `F = 1`, `DAYS = 62`.

The refund of 1 March comes after the test of 24 February and before the cut. The offer keeps the 322 cents that its days until then have cost. The take-back of 2 March falls into the next cycle, so all of the 60,000 is a new debit of the offer (`OFFER-128`), and the 2,500 stay with the standard balance. `offer_purchases` stays 0: nothing was bought.

| When | Record | Outcome |
|---|---|---|
| 31 Dec 23:00 | `ACCOUNT_OPEN` account 0, limit 1,000,000, cycle day 1, rate 3,650 | dropped |
| 1 Jan 10:10 | `RATE_OFFER` account 0, promotional at 730, least 10,000, window 1, further 6 | dropped |
| 10 Jan 10:10 | request: account 0, request 0, 9,000 | **emitted** |
| 10 Jan 10:20 | `CLEARING` account 0, request 0, 9,000, part 0, `more` 0 | dropped |
| 12 Jan 10:10 | request: account 0, request 1, 60,000 | **emitted** |
| 12 Jan 10:20 | `CLEARING` account 0, request 1, 60,000, part 0, `more` 0 | dropped |
| 10 Feb 10:10 | `PAYMENT` account 0, payment 0, 2,500 | dropped |
| 1 Mar 10:10 | `REFUND` account 0, refund 0 of request 1, 60,000 | dropped |
| **2 Mar 00:00** | **state** | LEDGER 3: `posted_balance` 7,080; OFFER 211: `offer_balance` 322; OFFER_STATEMENT 215: `offer_paid` 60,000, `offer_interest_sum` 1,610,000 |
| 2 Mar 10:10 | `REFUND_TAKE_BACK` account 0, refund 0, 60,000, reason 1 | dropped |
| **2 Mar 11:00** | **state** | LEDGER 3: `posted_balance` 67,080; OFFER 211: `offer_balance` 60,322, `offer_purchases` 0 |

### RO4. A refund in the cycle of its purchase

Run: `R = 16`, `OFFERS = 1`, `F = 1`, `DAYS = 61`.

All of the refund is a new part, and it comes off the offer (`OFFER-124`). `offer_purchases` stays what was posted, and the statement shows the refund in `offer_paid`.

| When | Record | Outcome |
|---|---|---|
| 31 Dec 23:00 | `ACCOUNT_OPEN` account 0, limit 1,000,000, cycle day 1, rate 3,650 | dropped |
| 1 Jan 10:10 | `RATE_OFFER` account 0, promotional at 730, least 10,000, window 1, further 6 | dropped |
| 12 Jan 10:10 | request: account 0, request 0, 60,000 | **emitted** |
| 12 Jan 10:20 | `CLEARING` account 0, request 0, 60,000, part 0, `more` 0 | dropped |
| 15 Jan 10:10 | `REFUND` account 0, refund 0 of request 0, 20,000 | dropped |
| **15 Jan 11:00** | **state** | REFUND 19: `new_part` 20,000; LEDGER 3: `posted_balance` 40,000; OFFER 211: `offer_balance` 40,000, `offer_purchases` 60,000 |
| **2 Feb 00:00** | **state** | OFFER_STATEMENT 214: `offer_balance` 40,000, `offer_purchases` 60,000, `offer_paid` 20,000 |

### RO5. A refund that names no purchase

Run: `R = 16`, `OFFERS = 1`, `F = 1`, `DAYS = 61`.

It is one of the standard balance, although the purchase of the offer is the larger one.

| When | Record | Outcome |
|---|---|---|
| 31 Dec 23:00 | `ACCOUNT_OPEN` account 0, limit 1,000,000, cycle day 1, rate 3,650 | dropped |
| 1 Jan 10:10 | `RATE_OFFER` account 0, promotional at 730, least 10,000, window 1, further 6 | dropped |
| 10 Jan 10:10 | request: account 0, request 0, 9,000 | **emitted** |
| 10 Jan 10:20 | `CLEARING` account 0, request 0, 9,000, part 0, `more` 0 | dropped |
| 12 Jan 10:10 | request: account 0, request 1, 60,000 | **emitted** |
| 12 Jan 10:20 | `CLEARING` account 0, request 1, 60,000, part 0, `more` 0 | dropped |
| 10 Feb 10:10 | `PAYMENT` account 0, payment 0, 2,500 | dropped |
| 12 Feb 10:10 | `REFUND` account 0, refund 0 of no request, 4,000 | dropped |
| **12 Feb 11:00** | **state** | LEDGER 3: `posted_balance` 62,500; OFFER 211: `offer_balance` 57,500 |

### RO6. Interest accrued on goods that went back

Run: `R = 16`, `OFFERS = 1`, `F = 1`, `DAYS = 215`.

Interest is deferred. The 60,000 accrue on 30 days until they are refunded, the 20,000 on 38 days until 19,999 of them are paid, and one cent on 164 days to the last: `60,000 × 30 + 20,000 × 38 + 1 × 164 = 2,560,164`. The refund leaves the sum (`OFFER-133`), so the one cent brings 2,560 of interest. The other reading of `second-rate-design.md` §17 takes `60,000 × 30` off and charges 760.

| When | Record | Outcome |
|---|---|---|
| 31 Dec 23:00 | `ACCOUNT_OPEN` account 0, limit 1,000,000, cycle day 1, rate 3,650 | dropped |
| 1 Jan 10:10 | `RATE_OFFER` account 0, deferred, least 10,000, window 1, further 6 | dropped |
| 12 Jan 10:10 | request: account 0, request 0, 60,000 | **emitted** |
| 12 Jan 10:20 | `CLEARING` account 0, request 0, 60,000, part 0, `more` 0 | dropped |
| 13 Jan 10:10 | request: account 0, request 1, 20,000 | **emitted** |
| 13 Jan 10:20 | `CLEARING` account 0, request 1, 20,000, part 0, `more` 0 | dropped |
| 11 Feb 10:10 | `REFUND` account 0, refund 0 of request 0, 60,000 | dropped |
| **11 Feb 11:00** | **state** | LEDGER 3: `posted_balance` 20,000; OFFER 293: `offer_balance` 20,000, `accrued_sum` 2,380,000 |
| 20 Feb 10:10 | `PAYMENT` account 0, payment 0, 19,999 | dropped |
| **2 Aug 00:00** | **state** | STATEMENT 12: `new_balance` 2,561; OFFER 293: `state` 2; OFFER_STATEMENT 302: `accrued_sum` 2,560,164 |

### RO7. An estimate that an extending request lifts over the least amount

Run: `R = 16`, `OFFERS = 1`, `DAYS = 61`.

The first approval asked for 5,000, and with the 8,000 that extend it for 13,000 when its clearing is posted. The purchase belongs to the offer (`OFFER-040`). A program that holds the first request against the least amount of 10,000 leaves it on the standard balance. `flags` is `IN_OFFER`.

| When | Record | Outcome |
|---|---|---|
| 31 Dec 23:00 | `ACCOUNT_OPEN` account 0, limit 1,000,000, cycle day 1, rate 3,650 | dropped |
| 1 Jan 10:10 | `RATE_OFFER` account 0, promotional at 730, least 10,000, window 1, further 6 | dropped |
| 10 Jan 10:10 | request: account 0, request 0, 5,000, estimate | **emitted** |
| 11 Jan 10:10 | request: account 0, request 1, 8,000, extends request 0 | **emitted** |
| 12 Jan 10:20 | `CLEARING` account 0, request 0, 13,000, part 0, `more` 0 | dropped |
| **12 Jan 11:00** | **state** | APPROVAL 11: `request_amount` 13,000, `flags` 16, `posted` 13,000; OFFER 209: `offer_balance` 13,000 |

### RO8. The network approves in the window, and the clearing comes after it

Run: `R = 17`, `OFFERS = 1`, `DAYS = 61`.

The issuer is silent for three requests of 10 January that are cleared on 3 February, after the window. The first is reported and the third gets the issuer's late yes, response 12: both are confirmed, and their requests decide. The second is not reported, so its clearing decides, and it is standard (`OFFER-041`). In `flags`, 4 is `AFTER_END`, 16 `IN_OFFER` and 32 `UNREPORTED`.

| When | Record | Outcome |
|---|---|---|
| 31 Dec 23:00 | `ACCOUNT_OPEN` account 0, limit 1,000,000, cycle day 1, rate 3,650 | dropped |
| 1 Jan 10:10 | `RATE_OFFER` account 0, promotional at 730, least 10,000, window 1, further 6 | dropped |
| 10 Jan 10:10 | request: account 0, request 0, 12,000, `answer_ms` never | **emitted** |
| 10 Jan 10:11 | request: account 0, request 1, 12,000, `answer_ms` never | **emitted** |
| 10 Jan 10:12 | request: account 0, request 2, 12,000, `answer_ms` never | **emitted** |
| 10 Jan 10:20 | `ADVICE` account 0, request 0, 12,000 | dropped |
| 10 Jan 10:21 | `LATE_ANSWER` account 0, request 2, 12,000 | dropped |
| 3 Feb 10:20 | `CLEARING` account 0, request 0, 12,000, part 0, `more` 0 | dropped |
| 3 Feb 10:21 | `CLEARING` account 0, request 1, 12,000, part 0, `more` 0 | dropped |
| 3 Feb 10:22 | `CLEARING` account 0, request 2, 12,000, part 0, `more` 0 | dropped |
| **3 Feb 11:00** | **state** | APPROVAL 11: `response` 6, `flags` 20; APPROVAL 12: `response` 6, `flags` 33; APPROVAL 13: `response` 12, `flags` 20; LEDGER 3: `posted_balance` 36,000; OFFER 209: `offer_balance` 24,000 |

## Accounts that open during the year

An opening day is the number of a day, 1 for 31 December and 2 for 1 January (`account-openings-design.md` §3).

### OA1. The days before the opening bear no interest

Run: `R = 18`. No TICK after 2 Jan 00:00 and before 6 Jan 00:00.

A purchase of 10,000 that was never requested is cleared on 1 January, and the account opens on the 5th. The step of 6 January closes the 2nd to the 5th. The opening message states the 5th, so that day alone is added to the daily sum: `10,000 × 1`, and not `10,000 × 4` as up to version 17 (`OPEN-033`, `INTEREST-030`). The sum goes unused when the first statement is paid in full.

| When | Record | Outcome |
|---|---|---|
| 1 Jan 10:10 | `CLEARING` account 0, request 0, 10,000, part 0, `more` 0 | dropped |
| 5 Jan 14:00 | `ACCOUNT_OPEN` account 0, limit 50,000, cycle day 15, rate 2,500 | dropped |
| **6 Jan 00:00** | **state** | LEDGER 3: `opening_day` 6, `posted_balance` 10,000, `interest_sum` 10,000; AUTH 1: `stated_day` 6, `open_to_buy` 40,000 |
| **7 Jan 00:00** | **state** | LEDGER 3: `interest_sum` 20,000 |

### OA2. An estimate on an account that opens in a gap

Run: `R = 18`, `ESTIMATE_DAYS = 3`. No TICK after 10 Jan 10:00 and before 12 Jan 00:00.

The account opens on 10 January, its cycle day, and an estimate of 20,000 is approved at once. The step that finds the account is that of 12 January. It confirms the request as well, and the term of three days counts from there and not from the opening day, which is the 10th (`OPEN-005`, `LIFE-117`). The hold stands until the 15th. The 10th closes no cycle.

| When | Record | Outcome |
|---|---|---|
| 10 Jan 10:10 | `ACCOUNT_OPEN` account 0, limit 50,000, cycle day 10 | dropped |
| 10 Jan 10:20 | request: account 0, request 0, 20,000, estimate | **emitted** |
| **12 Jan 00:00** | **state** | LEDGER 3: `opening_day` 11, `cycles_closed` 0, `confirmed_holds` 20,000; APPROVAL 7: `state` 1, `hold` 20,000 |
| **14 Jan 23:00** | **state** | APPROVAL 7: `state` 1, `hold` 20,000 |
| **15 Jan 00:00** | **state** | APPROVAL 7: `state` 4, `hold` 0; AUTH 1: `open_to_buy` 50,000 |

### OA3. A payment comes back before the first statement

Run: `R = 18`. No TICK after 2 Jan 00:00 and before 6 Jan 00:00.

The records of OA1 with a payment of 10,000 on 7 January that comes back on the 9th. The running cycle is the account's first, and its sum is formed again from the days that HISTORY keeps. The 2nd to the 4th stand there as days on which the account was not open (`PAY-050`, `OPEN-033`). The sum is that of the 5th to the 8th, `10,000 × 4`, as without the payment; a program that forgets the opening day there has `10,000 × 7`. No statement is cut, so no fee and no minimum are judged again.

| When | Record | Outcome |
|---|---|---|
| 1 Jan 10:10 | `CLEARING` account 0, request 0, 10,000, part 0, `more` 0 | dropped |
| 5 Jan 14:00 | `ACCOUNT_OPEN` account 0, limit 50,000, cycle day 15, rate 2,500 | dropped |
| 7 Jan 10:10 | `PAYMENT` account 0, payment 0, 10,000 | dropped |
| **9 Jan 00:00** | **state** | LEDGER 3: `posted_balance` 0, `interest_sum` 40,000 |
| 9 Jan 10:10 | `PAYMENT_RETURN` account 0, payment 0, 10,000 of 7 Jan 10:10 | dropped |
| **9 Jan 11:00** | **state** | PAYMENT 31: `state` 2; LEDGER 3: `posted_balance` 10,000, `interest_sum` 40,000, `cycle_late_fee` 0, `cycles_closed` 0 |

### OA4. A payout before the first statement

Run: `R = 18`, `DAYS = 60`.

The account opens on 10 January with cycle day 5. 20,000 too many are paid on the 11th, and the customer asks for them. No statement has been cut, and none is needed: the request ends on the 16th and pays the whole credit (`PAYOUT-049`). The first statement, of 5 February, has the payment and a balance of 0.

| When | Record | Outcome |
|---|---|---|
| 10 Jan 10:10 | `ACCOUNT_OPEN` account 0, limit 50,000, cycle day 5 | dropped |
| 11 Jan 10:10 | `PAYMENT` account 0, payment 0, 20,000 | dropped |
| 11 Jan 10:20 | `PAYOUT_REQUEST` account 0 | dropped |
| **17 Jan 00:00** | **state** | PAYOUT 20: `state` 1, `amount` 20,000, `day` 21,199, `cycle` 0; LEDGER 3: `posted_balance` 0, `cycles_closed` 0 |
| **6 Feb 00:00** | **state** | STATEMENT 5: `payments` 20,000, `new_balance` 0; LEDGER 3: `cycles_closed` 1 |

### OA5. An offer on an account that opens on its own cycle day

Run: `R = 18`, `OFFERS = 1`, `DAYS = 60`.

The account opens on 10 January with cycle day 10, and an offer for one cycle comes with it. `OFFER-037` counts from the first day with the cycle day from the last day of the step on. That is the 10th, although no cycle closes on it. The offer runs from 11 January to 10 February: for the account's first cycle, all but the day of its opening. Counted from the first close it would run from 11 February to 10 March.

| When | Record | Outcome |
|---|---|---|
| 10 Jan 10:10 | `ACCOUNT_OPEN` account 0, limit 100,000, cycle day 10, rate 2,500 | dropped |
| 10 Jan 10:20 | `RATE_OFFER` account 0, promotional at 500, least 1, window 1, further 6 | dropped |
| 12 Jan 10:10 | request: account 0, request 0, 30,000 | **emitted** |
| 12 Jan 10:20 | `CLEARING` account 0, request 0, 30,000, part 0, `more` 0 | dropped |
| **12 Jan 11:00** | **state** | OFFER 201: `state` 1, `first_day` 21,194, `last_day` 21,224, `offer_purchases` 30,000; LEDGER 3: `opening_day` 11, `cycles_closed` 0 |
| **11 Feb 00:00** | **state** | LEDGER 3: `cycles_closed` 1; STATEMENT 5: `new_balance` 30,000 |

### OA6. A claim on the day of the opening

Run: `R = 18`, `D = 1`, `DAYS = 120`.

The account opens on 10 January with cycle day 10, buys for 10,000 and disputes the purchase on the same day. `DISP-055` counts the 10th as a cycle day, so the issuer has until 10 March, day 21,253. By the account's closes, which begin on 10 February, it would have until 9 April, the 90th day. Nobody decides, and the claim lapses in the cardholder's favour on 10 March.

| When | Record | Outcome |
|---|---|---|
| 10 Jan 10:10 | `ACCOUNT_OPEN` account 0, limit 50,000, cycle day 10 | dropped |
| 10 Jan 11:10 | request: account 0, request 0, 10,000 | **emitted** |
| 10 Jan 11:20 | `CLEARING` account 0, request 0, 10,000, part 0, `more` 0 | dropped |
| 10 Jan 12:10 | `DISPUTE_CLAIM` account 0, dispute 0 about request 0, 10,000, posted on 10 January, statement 0 | dropped |
| **10 Jan 13:00** | **state** | DISPUTE 21: `state` 1, `opened_on` 9, `resolve_on` 69; LEDGER 3: `posted_balance` 10,000 |
| **10 Mar 00:00** | **state** | DISPUTE 21: `state` 1 |
| **11 Mar 00:00** | **state** | DISPUTE 21: `state` 5, `credited` 10,000 |
