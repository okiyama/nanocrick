# Step 15: version 15, payments completed

Worktree `/home/julian/Projects/nanocrick-line`, branch `cc/line`. Not pushed.

| | Commit |
|---|---|
| Head before | `@@H14@@` (step 14) |
| The text's head | `1e0409fd` on `cc/pay-text` |
| Renumbered copy | `9bcee3e1` |
| The merge | `5808332c` |
| **Head after** | **`@@HEAD@@`**: three lists of versions in the world leaf that lacked 15, seen after the merge (`WORLD-1215` and two sentences) |

No file under `crates/`, `conformance/`, `gym/card-year/src`, `gym/card-year/tests` or `gym/card-year/oracle`, and not `BREAKS.md`, differs from `ea557ead`.

## What the texts do not decide

None of these is ruled here.

| # | Question, with the smallest case | As the line has it | The other value |
|---|---|---|---|
| 1 | **(c) A late fee went back with a dispute, and then the payment behind the test comes back** (`payments-design.md` §19, item 5). 30,000 on a statement, minimum 2,500; 28,000 disputed; the 2,000 that are left are paid one day late, so the fee of 2,500 is charged and goes back whole (`DISP-089`). Then the 2,000 come back | `PAY-065` charges nothing: the minimum is recorded as missed already. 0 | 2,000. `disputes-design.md` §13 wants the kept book worked out anew, and without the payment both joined models charge 2,000. A second dispute that ends later could also give 2,000 back again, 4,500 of a fee of 2,500 in all |
| 2 | **The interest of a disputed account when a payment comes back** (§19, item 6). Late fees 0; purchase of 30,000 on 1 January, 28,000 disputed on the 3rd, 2,000 paid on the 20th, back on the 28th | 696,000 cent-days, from HISTORY as it was written at the cut: no line says that a claim lowers what is kept there, nor what the end of a dispute does to it and to interest already charged | 52,000, what the same account has without the payment (both joined models, played) |
| 3 | **(a) A corrected payment that comes back**, and **(b) HISTORY too short for a payment that is moved** | Open, carried to the statement text (22). §19, item 3 | |
| 4 | **(d) The second rate** | Waits for 16 | |

Because of 1 and 2 the invariants that recount fees and interest are **not evaluated for a disputed account with a returned payment** (`PAY-193`; the checker names them as skipped), and both joined models **stop** there with the word `Undecided` and give no value.

## What the fresh reader should look at first

1. **The eight new lines, `PAY-187` to `-194`.** What is kept as missing on a statement falls with a refund and rises with its take-back (`-190`, `-191`); what a returned payment changes in the fee and the payments that a dispute looks at (`-188`, `-189`); held money off the room (`-192`); and the two scopes of the checker (`-193`, `-194`). Their examples are PB1 to PB8.
2. **The three kinds of account.** One without a dispute follows the lines of 15 alone; a disputed one without a returned payment those of 11 to 14, with `O`, `B`, `Q`, `U` and `V`; a disputed one with a returned payment is open. `PAY-055`, `-056` and `-136` carry both of the first two. Check that exactly one line holds for each at every version.
3. **DISP-099 to `-104`, `-113` to `-117`, `-150`, INTEREST-033 to `-038`, `-058`, `-059`, REFUND-049 and PAYOUT-008, `-065`, `-073` to `-075` end at 14.** Their forms of 15 are in `payments-specs.md`.
4. **The table of every version from 15 on is longer again**: with 31 days 54 PAYMENT places and 24 HISTORY slots an account. N18, S42 and S117 name 219. A payment goes to its place and no longer to LEDGER, also at 17, 20 and 21.
5. **`DISP-127` and `-128` (DV4, DV5) no longer speak of an account with a returned payment.** The seeded runs showed why: on an account without any dispute, the fee and the interest that a return adds are not what the kept book of the disputes works out, so both invariants fail on a right table.
6. **S81 has other days.** 50,000 paid on 1 January are held for sixty days, and the example needs them free. It runs 80 days now and asks on 10 March.

## Settled as the brief asked

| Point | What the line has |
|---|---|
| (c), the part that the texts do decide | What a dispute gives back counts a payment that came back as never made: `P(i)` leaves it out (`PAY-189`), and the fee it brought is found in the slot of the payment, also in the next cycle (`PAY-188`). 30,000 paid in time and come back, 28,000 of them won later: 500 of the 2,500 go back, not all (PB6, PB7) |
| 14: a payout of money that comes back | Held money is off the room (`PAY-192`): 99,999,999 paid on a limit of 50,000, and 50,000 go out with `HELD_BACK`, not 99,999,999. When the payment returns the payout stands and 50,000 are owed (PB1) |
| 14: a take-back beside held money | Refused, since the money could still go (PB2) |
| VC5, VC9, VC12 of 14 | VC5 has the held money, VC9 the returned amounts and added interest. VC12 holds as it is, because a slot keeps the amount that came back |
| 9 and 14: refund, take-back and return on one statement | PB3: 1,560,000 cent-days and a fee of 2,500; PB4: 2,560,000; PB5: the fee is 1,000, what the refund left of the minimum; PB8: 2,500, since a refund after the due day does not help |
| The order of a step | Payments, returns and what they make again stand before the refunds (`PAY-039` in the place that `PAYOUT-036` gives) |
| 12, 13 | No meeting but the open hold, which counts as owed when money is held |
| 17, 20, 21 | `PAYMENT` and `PAYMENT_RETURN` are exact copies by `PAY-031` in each list. Returns are 0 in the sets of 17, 20 and 21 |
| 16 | Every list of record kinds has room for it; `OPS-305` and two TICK lines end at 16 as the text planned |

## The old lines against version 15

- **Versions 12, 13, 17 and 20** by `checks/old_lines_v15.py`, on the page of 15 and the joined model A at 15, 17 and 20: @@OLD@@
- **Versions 1 to 9** by the author's `old_lines_v15.py` on the text's own model: @@OLD9@@
- **In the other direction**: all pages on both joined models with version 15 in them, and the pages of 11, 13 and 14 at every later version: @@LATER@@

## Examples of the joined version

PB1 to PB8 and CD9 in `versions-together-examples.md`: @@ROWS@@. They were worked by hand first, but for the 75,000 of CD9: I had 80,000, both models gave 75,000, and they were right, since the day of the claim is set aside already. Six misreadings of `PAY-188` to `-192` were planted in model A: each is noticed by a PB example, and five of the six by nothing else that `joined_misread.py` runs. `joined_payouts.py` draws returned payments from 15 on, each run with either disputes or returns: @@PAYOUTS@@.

The joined models take version 15 whole but for the open point above. The 62 examples of `payments-examples.md` give their 1,803 values on both. `vectors.json` of `payments` is made with them, 133 vectors, and those of 17, 20 and 21 were made again: a payment stands in its place, and held money changes six, three and one egress streams.

## Errors found in the joined models on the way

| Where | What | Example now |
|---|---|---|
| Model A, from step 14 | A day on which a refund stood that was taken back later lost the refund twice when a dispute was won. 5,000 cent-days were left of a purchase that was wrong as a whole | CD9 |
| Model A, step 15 | A refund after the due day lowered the limit of the fee that a return charges: 0 instead of 2,500 | PB8 |

Both were found by 600 seeded runs of `joined_payouts.py 600 20000 15`, where A and B differed. The text was right and was not changed.

## Numbers moved

PAY 1–186 stay. OPS → 301–308, TICK → 181–188, SETTLE → 231–234, RUN → 401–408, WORLD → 1241–1316, PROOF → 2041–2094; mutation kinds 149–158, warning W35, concern 35; engine §19, world §23, proof §25; category code 20. New: `PAY-187` to `-194`. 5,407 lines before, 5,759 after. 18 rules versions, 183 mutation kinds, 20 named sets, 80 allocation cases.

@@CHECKS@@

## Not verified

- A payment that comes back to an account that is disputed already was played on no model.
- No generated world has returns beside refunds, payouts or disputes; the seeded runs of `joined_payouts.py` are the only ones.
- Both joined models are mine and share my reading of `PAY-187` to `-192`.
- Nothing of version 15 is built.
