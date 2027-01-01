# Steps 11 and 13: what the fresh reading found, settled

Findings: `11-13-READER.md`. Rulings: call 39 of `../../CALLS-IN-MESSAGES.md`. One commit on `cc/line`, **`ea557ead`**, on top of `4503fa7d` (the joined models). No file under `crates/`, `conformance/`, `gym/card-year/src`, `tests` or `oracle` is changed.

**Every finding held when I worked it again. None is refused.** One ruling could not be carried out as worded (13-2): no free place for the amount was found, so its options are written instead, as the ruling asks.

## Point by point

| Point | What I checked | What the line says now |
|---|---|---|
| **1. `DISP-163`** | Both cases by hand and on the models: 6,200 before, 5,600 after, no false DV5 | `last_cycle_posted` comes off where `last_cycle` is above `j`. Both cases are RD13. Design §13.1 names what stays: a part posted later within cycle `j`. `DISP-166` stays at "more than two" |
| **2. The cap** | The reader's two rows ended 100,000 apart; they now both end at 150,000 | `DISPUTE.refunded`, bytes 36 to 39: `DISP-031`, `-143`, `-164`, new `-167`. RD12. VR1 judges the field |
| **3. 11-5** | The reader's case | The undisputed money first, older before newer: `DISP-165`. RD14 |
| **4. 13-1** | Read, then played | New `LIFE-218`; the exception in `WIRE-073`. On an account over its limit the late 0 is a late no and changes nothing (`STANDIN-129`), and the extension joins with the network's report. X1, X2. S117 of the stand-in examples had the 0 as a dead letter; the page and both models of version 17 now accept it |
| **5. 13-2** | Played: a block whose extension joins outside it breaks with no report lost (X5) | The comparison stays. `STANDIN-151` and `-162` say that with extending requests the count is no sign of a lost report. The ways with their prices are question 6 of approval-kinds design §17 |
| **6. 13-6** | — | `FRONT-012`, `-015`: `kind` and `first` are under the key where one of them is not 0. Two record examples have new values (`LIFE-146`, `-147`). **No `vectors.json` changes**: none holds an accepted leg with both a mark and a proof |
| **7. 13-4** | Played at 20 | The exception is in `ENTRY-017`. X3 |
| **8. The step pages** | The posting under a joined number, on both joined models | `13.md` and `11.md` corrected; X4 shows 35,000 back for a purchase of 25,000 |

## Kept as joined, with the reader's price

| Question | Kept | Price |
|---|---|---|
| 11-1 | the line, after the correction | 4,040 to the issuer in the worked case, and the checks of such accounts are off |
| 11-2 | the refund before the verdict in one step | none, the balance is the same |
| 11-3 | the minimum of 15,000 | 5,000 would be kinder, and would change the refund rule for every refund |
| 11-4 | the fee, when the refund comes after the test | the cardholder keeps a fee that an earlier refund would have spared |
| 11-6 | the last day of a long step as `credited_day` | none, no amount hangs on it |
| 13-3 | a single-use card is not extended | a stay booked with one cannot be renewed |
| 13-5 | an extension for 0 takes its points | the count is about unproven tries, not money |
| 13-7 | one direction in VS2 and VS7 | a tighter bound needs a count of its own |
| HR-D15 | the step takes the surplus back by itself | the owner has not seen it |

## What the cap needed beyond the ruling

1. **`DISP-168`, my own line, for the reader.** The cap alone left the returned part set aside for as long as the dispute was open. An undisputed later part of 100,000 then bore no interest in its place: in one worked case 58,640 cent-days a day and not 160,240. From the refund on, what it returned is no longer set aside.
2. **T9, a claim after the refund.** `DISP-052` counts an open dispute at `disputed − refunded`. The disputes model still counted the whole. Comparing it with the two joined models showed this in 1 of 200 runs; no example had. RD16 now does: a second claim of 50,000 is opened in full and not for 10,000.
3. **One effect stays**, named in §13.1. With 60,000 and 40,000 of one part in two disputes, a refund of 30,000 lowers neither. After a later part of 30,000 or more they credit 60,000 and 40,000 instead of 60,000 and 10,000, in the cardholder's favour.
4. **For version 14:** taking a refund back has to raise what the dispute can credit again (`PAYOUT-140`, step 14).

## Runs

| Check | Result |
|---|---|
| `disputes_refunds.py` | 25 runs of 16 examples, 87 values; each of the nine rules left out is noticed |
| `disputes_refunds.py runs 200` | 0 broken, VR1's part about `refunded` judged too |
| Refunds beside disputes, 200 runs each at 11, 13 and 20 | At 11 the disputes model and both joined ones agree, after the repair in point 2 above. At 13 and 20 the two joined ones agree |
| Disputes: examples, vectors, 200 streams | 97 (4,739 values), 132, 0 differences |
| Kinds: examples, vectors, 200 streams | 82 (8,596 values), 160, 0 differences |
| Pages of every version on both joined models | every example agrees |
| `versions-together-examples.md` | 39 examples, 633 values, both models; each value raised by one is noticed |
| The document checks of every folder; `joined_check.py --landed 1,…,13,17,20,21` | exit 0; no errors |

The second model of `DISP-155` to `-168` is `joined_b.py`. I wrote both joined models, so it guards against slips, not against a misreading of mine. The Rust document run (exit 0 at 442f1bf1 (1 January 2027, 00:42 to 00:45): 234 passed; 74 passed, 2 ignored; no suspend during the run) came with the last step of this turn.
