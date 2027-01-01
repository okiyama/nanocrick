# Step 16: version 16, a second rate and the division of payments

Worktree `/home/julian/Projects/nanocrick-line`, branch `cc/line`. Not pushed.

| | Commit |
|---|---|
| Head before | `442f1bf1` (step 15) |
| The text's head | `8a5eca49` on `cc/rate-text` |
| Renumbered copy | `8512f510` |
| **The merge, and head after** | **`@@HEAD@@`** |

No file under `crates/`, `conformance/`, `gym/card-year/src`, `gym/card-year/tests` or `gym/card-year/oracle`, and not `BREAKS.md`, differs from `442f1bf1`.

The text was written on version 8. Here it stands on version 15: its slots lie behind the HISTORY slots, and an account with a running offer has its own counterpart for each line of versions 8 to 15 that reads "the balance".

## What the texts do not decide

None of these is ruled here. 1 and 2 have no line at all: the checker names the account as skipped (`OFFER-134`), both joined models stop there with the word `Undecided`, and the generator gives an account with an offer no dispute and no return (`WORLD-1401`, `-1402`).

| # | Question, with the smallest case | As the line has it | The other value |
|---|---|---|---|
| 1 | **Question (d) of 15: a payment beside an offer comes back.** The principle is decided: `payments-design.md` §14 says that the payment has completed no offer, for 60 days. Sofa 60,000 bought on 10 February, deferred, last day 1 September, 24%; a cheque for all of it on 20 August comes back on 4 September: 11,520,000 cent-days, 7,574. The *lines* cannot be written on the slots as they are: HISTORY keeps one balance a day, and a slot of a payment does not say what it took from which balance | Open | 7,574 by the principle, 0 if the return is taken as a new debt |
| 2 | **A dispute beside an offer** (11). The principle is decided by comment 53-3 and `DISP-163`: back at the rate at which it was charged, the undisputed amounts paid first. The kept book has one balance and one rate. 10,000 of a purchase of the offer at 7.30% disputed on an account at 36.50%, won after 30 charged days | Open | 60 cents at the offer's rate, 300 at the account's |
| 3 | **Interest accrued on goods that went back.** 60,000 deferred at 24%, refunded in full after 151 days; one cent of another purchase is left on the last day | `accrued_sum` stays: 5,957 are charged (`OFFER-133`), as `REFUND-092` gives back no interest | 0. The text's §12 leaned to giving back |
| 4 | **Which amount of an estimate is held against the least amount** (13). Least 10,000; 5,000 extended by 8,000, cleared with 13,000 | The field of the approval when something is first posted: of the offer (RO7). An estimate of 30,000 that expired has 0 there, and a clearing after it is standard | By the first request: standard, and of the offer |
| 5 | **Where a surplus goes back to when a refund is taken back** (14). An unnamed refund of 100 whose surplus paid 100 of a new purchase of the offer | To the standard balance; no slot says where it went | To the offer: 100 cents at another rate for the rest of the cycle |
| 6 | **A refund above its purchase** (9): the excess | Of the purchase's balance | Standard |

My recommendation for 1 and 2 is one piece of work of its own: a second figure for each day in HISTORY, and two fields in the PAYMENT slot, of which 12 bytes are free (`12..16`, `36..40`, `60..64`).

**Carried as it stands in the text, not decided again:** a purchase of the offer that posts in the last two cycles of deferred interest (`second-rate-design.md` §12 and §14): 6,266 of accrued interest by the last statement, 0 by the balances of the day. Comment 53-2 allows both.

## What the fresh reader should look at first

1. **The new lines on refunds, `OFFER-122` to `-129`, `-131` and `-133`.** They say what a refund and a take-back do to two balances. §6.10 of the design is their prose, RO1 to RO6 their examples. The one that moves money between balances is `-123`: with 2,500 paid for the offer's sofa and the sofa returned, the 2,500 pay the other debt.
2. **`OFFER-045`, `-050`, `-051` and the word *have taken*.** The division is no longer of payments alone.
3. **Who is confirmed** (*Words*, `OFFER-040`, `-041`): response 1, 6 once the report is there, 12 from 17 on. RO8.
4. **Lines of 8 to 15 that are bounded to "an account without a running offer"**, listed at the end of §16 of the design. Each should have a counterpart in `second-rate-specs.md`, and no account should have two.
5. **Every table from 16 on is longer with `OFFERS = 1`, the default.** The sets of 17, 20 and 21 have `offers_per_account = 0` (`WORLD-1421`, `-1677`, `-1778`), as they have 0 for returns.
6. **Version 17 now stands on 16.** Its lines that said "as at 15" say 16: `OPS-352`, `-360`, `TICK-221`, `-223`, `-224`, `SETTLE-266`, `RUN-449`, `STANDIN-096`, `-100` and ten world lines.

## Settled as the brief asked

| Point | What the line has |
|---|---|
| 8 | Interest of both balances is made from the same additions, each balance and its sum for itself. `INTEREST-029` to `-031`, `-041` to `-043`, `-052`, `-060` to `-062` and `-078` hold for an account without an offer |
| 9 | A refund belongs to the balance of its purchase; one that names none, or whose purchase is not posted, to the standard balance (`OFFER-122` to `-124`) |
| 11 | Finding 2. Its meeting with `DISP-168`, which is being corrected, waits with it |
| 12 | No meeting but the number of the record kind |
| 13 | RO7, finding 4 |
| 14, a take-back | In the cycle of the refund it undoes it, and the day on which the refund stood costs nothing at the rate of its balance; later it is a new debit of that balance (`OFFER-127`, `-128`, `-129`; RO2, RO3) |
| 14, a payout | Nothing to do: an account has a credit only while its offer balance is 0 |
| 15 | Finding 1. HISTORY and held money speak of the whole account (`OFFER-130`), so a run without returns needs nothing more |
| 17, 20, 21 | `RATE_OFFER` is an exact copy in each list of record kinds. One more response confirms |
| The year change | No change to or from 16, as for 15 |
| `shared_edits.py` of the text | Not run. It lives in the notes folder alone (`out/rate/text/`), not in the repository, and refuses to run by itself. Nothing of it is on the line |
| `OFFER-032` | Gone. It fixed bits of `legs` that 6, 7 and 13 use |

Seen on the way and repaired: `OPS-272`, `TICK-161` and `TICK-162` still said "14 to 16", beside the lines of 15 that say otherwise. `WORLD-1422`, `-1424`, `-1671`, `-1771` and `-1427` did not name the settings of 14 and 15. `X4` of the estimates gave 16 as a version that does not exist; it gives 18 now.

## The old lines against version 16

- **Versions 12, 13, 17 and 20** by `checks/old_lines_v16.py`, on the 33 streams of the page of 16 and the joined model A at 16, 17 and 20: @@OLD@@
- **In the other direction**: all pages on both joined models with version 16 in them, and the pages of 11, 13, 14, 15 and 16 at every later version: @@LATER@@

## Examples of the joined version

RO1 to RO8 in `versions-together-examples.md`: @@ROWS@@. I worked the cent-days of each by hand beside what the models gave, after I had seen the played values, so this is weaker than a blind calculation. Ten misreadings of the lines on refunds and on *confirmed* were planted in model A: @@MISREAD@@

`joined_rate.py runs` draws offers beside refunds, take-backs, estimates, parts, reversals and payouts, and compares both models after every TICK, a run that goes on from its table, and VA1 to VA3 and VA6 by a program of its own: @@RUNS@@. `joined_rate.py lane` plays the text's own streams on the joined models and the text's: @@LANE@@.

The 38 examples of `second-rate-examples.md` give their 2,744 values on both joined models at 16, 17 and 20, and on the text's two models. `vectors.json` is made with the joined models: 80 vectors, 14 of them streams with refunds.

## Numbers moved

OFFER 1–121 stay, without 32; `OFFER-122` to `-136` are new. OPS → 331–336, TICK → 201–209, SETTLE → 251–253, RUN → 421–427, WORLD → 1341–1400 with 1401 and 1402 new, PROOF → 2121–2174 with 2175 new; mutation kinds 159–163, property W36, concerns 36 and 37; engine §20, world §24, proof §26; category code 16. 5,759 lines before, 6,036 after. 19 rules versions, 188 mutation kinds, 21 named sets, 84 allocation cases. Manifests: 177 lines at 16, 190 at 17, 201 at 20, 203 at 21.

@@CHECKS@@

## Not verified

- VA4, VA5 and VA7 were judged on the text's own streams alone. On the streams with refunds nothing judges them; there the two models are compared with each other.
- Both joined models are mine and share my reading of `OFFER-122` to `-133`.
- No generated world has an offer beside refunds or payouts. The set `offers` has neither, and `joined_rate.py` is the only source of such streams.
- `WORLD-1401` and `-1402` were written, and no generator was run with them.
- Of the 144 places that the merge settled by rule I read those in the rules leaf and the counts; of the others I read the ones that a search for versions, slot formulas and counts brought up.
- Nothing of version 16 is built.
