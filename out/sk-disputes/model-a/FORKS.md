# FORKS: rules version 4 (disputes), model A

Written from `disputes-specs.md` and `rules-specs.md` alone, before `disputes-examples.md` was opened. "Impl." is what
`model.py` does. `forks.py` runs the inputs marked U; `selftest.py` holds 65 cases of its own, worked out by hand.
Shorthand of the inputs: account 0, cycle day 1, limit 1,000,000, `START_DAY` 2028-01-01, one TICK a day at 00:00Z, fees
3,000 / 4,100, item 0 of 600,000 bought on 01-01 unless said. `statement(0,0)` is due on 01-24 with minimum 6,000.

## A. Places where the lines contradict each other or leave a hole

| # | Place | Reading 1 | Reading 2 | Impl. | Input that tells them apart |
|---|---|---|---|---|---|
| F1 | `WIRE-017` has no condition on `R` and is not in the table of changed lines. It allows a changed `timestamp_ns` of one data record to show only in `APPROVAL.request_s` and `clearing_s` | It holds, so `claim_s` and `verdict_s` may not depend on the timestamp | `DISP-026`, `DISP-028` win; `WIRE-017` needs a row in the table | 2 | One claim stamped 01-10 12:00:00 or 12:00:01: `claim_s` 907,200 or 907,201. As written `R = 4` cannot meet both lines |
| F2 | "its stored second" (`DISP-026`, `-028`): `WIRE-016` defines stored seconds for three named APPROVAL fields only | `(ts − OPEN_NS) / 10^9`, truncated | undefined | 1 | the same claim |
| F3 | `SETTLE-009` states the whole order of a step and is not in the table of changed lines | The step has no dispute part | `DISP-031`, `-041`, `-046` insert it: take in, end by verdict, then per day due test, lapse, close | 2 | any claim |

## B. Places where the formula and the words that explain it part

The formula is implemented in each. The other reading is what the explaining words say.

| # | Line | Formula | Explaining words | Input | Formula gives | Words give |
|---|---|---|---|---|---|---|
| U2 | `DISP-061`, `-063` | `P(i)` is every payment credited until the next cut, those after the due day included | "the part of `F(i)` that would not have been charged without the credited amounts": only payments that the due test saw matter | claim 01-26 for 600,000; pay 2,500 on 01-27; verdict upheld 400,000 on 01-28 | `q` = M(200,000, 0) = 2,500, `P` = 2,500, `G` = 3,000 | paid by the due day 0 < 2,500, `G` = 3,000 − 2,500 = 500 |
| U3 | `DISP-063` | `q` of statement 1 takes off `Y`, not the fee of statement 0 that is credited with it, since the ending dispute *touches* and does not *count* (`W(1)` = 0) | the same words | no payment; claim 02-26 for 600,000; upheld in full 02-28 | `G(0)` = 3,000; `q(1)` = M(603,000 − 600,000, 3,000) = 3,000, `G(1)` = 4,100 − 3,000 = 1,100; the cardholder still owes 3,000 | without the item there is no balance and no fee: 7,100 back, 0 owed |
| U4 | `DISP-054` | `W(c)` takes off a touching fee in full, also the part another dispute already had credited before the statement was cut | `req(c)`, "what the cardholder has to have paid" | items 590,000 / 8,000 / 2,000; both first claimed 01-26; first upheld 01-28 (fee credited 500). Statement 1 = 12,500 | `req(1)` = M(12,500 − 8,000 − 3,000, 0) = 1,500 | 2,500 of the fee is still in the balance: M(12,500 − 8,000 − 2,500, 0) = 2,000 |
| U5 | `DISP-051`, `-053` | A dispute denied before the due day still counts for the statements cut before it ended | `req` for amounts in dispute | claim 01-10, denied 01-12, no payment | no due test failure on 01-24, `req(0)` = 0. `DISP-053` "also when it has ended since" makes this clearly meant | fee of 3,000 |
| U6 | `DISP-064` | `G` is evaluated when a dispute ends; a payment credited later raises `G` and nothing is credited for it until another dispute of the account ends, whose `fee_credited` then takes it | the outcome does not depend on the order of payment and verdict | as U2, the payment on 01-29 | `fee_credited` 500 against 3,000 in U2. `DISP-074` says "at most", so this is allowed for | equal |

## C. Two readings, one of them excluded by a sentence elsewhere

| # | Place | Readings | Impl. and the sentence that decides |
|---|---|---|---|
| C1 | `DISP-041`: "arrived in time" by the TICK or by the verdict's timestamp | last day of the step, or `verdict_s` | last day (`DISP-041`). Verdict stamped 03-30, no TICK until 04-04, `resolve_by` 04-01: `LAPSED`, not `DENIED` |
| C2 | `DISP-037`: day of opening | first day of the step, or the claim's own day | first day. Claim stamped 01-14 in a window that began 01-10: 01-10 |
| C3 | `DISP-032` code 8: does an ended dispute block? | yes, or only an open one | yes: "was opened" is open or ended |
| C4 | `DISP-047` on a lapse on the cycle day | `v` before or after that day's close | before (`DISP-046`): the credit stands in the balance of the statement cut that day |
| C5 | `DISP-038`, claim taken in on the cycle day itself | `e = r` or a month later | `e >= r`: `e = r`; 2028-07-01 gives 2028-09-01 |
| C6 | `DISP-034` for an item posted after the last statement (`posted_cycle = C = v`) | late test impossible, or against the last statement | never late (`DISP-036`) |
| C7 | `DISP-002`, `-007`: `D` = 65,536 with `R` = 3 | refuse, or ignore | ignore (`DISP-007`) |
| C8 | `DISP-020`: amount of a `DENIED` verdict | any, or 1 to 99,999,999 | 1 to 99,999,999, although it "decides nothing" |
| C9 | `DISP-064`: two disputes ending in one step | in turn, or together | in turn (`DISP-041` ascending `k`); the second gets what the first left. The difference cannot be negative: `Y(i)` and `P(i)` only grow, and `X(i)`, `W(i)`, `F(i)` are fixed once the due test is made |

## D. Orders that no input can show

- `DISP-046`, due test before lapse on one day: `resolve_by` never falls on a due day of the account. Checked for every
  cycle day and 1,500 opening days (`selftest.py`, last case). A mutation that swaps the two cannot be caught by the due day alone.
