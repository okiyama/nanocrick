## 19. A Second Rate and the Division of Payments

What this document says of a version-8 stream or image holds for one of `RV` as well, with what this section adds. `RV` is the number of the version of `../rules/second-rate-design.md`, which stands in its §1, and an *offer stream* is one whose manifest gives this version and `offers_per_account = 1`.

### 19.1 Commands

- `--rules-version` with the number `RV` makes a stream of this version (`NC-GYM-CARD-PROOF-1427`). A set of a lower version gets the world leaf's defaults for what it lacks (`NC-GYM-CARD-PROOF-1429`). The settings of `../world/world-design.md` §17.1 have flags of their names, with `-` for `_`, which are usage errors at every other version (`NC-GYM-CARD-PROOF-1428`).
- `run` prints for an offer stream, after the line `interest`, the line `offers <n>, offer interest <cents>, accrued interest charged <cents>` (`NC-GYM-CARD-PROOF-1433`). The amount on the line `interest` is the whole interest of the statements, both of these included. In every other run no text names an offer or one of VA1 to VA7 (`NC-GYM-CARD-PROOF-1434`).
- `RV` is a version for a whole run. `--apply-rules` with another version is refused over a stream of it, and `--apply-rules` with `RV` over any other (`NC-GYM-CARD-PROOF-1435`). Two versions have two tables of different size, so nothing could be carried over.

**A statement line** of an offer stream speaks of the standard balance where one of version 8 speaks of the balance. In place of `, pay in full by <YYYY-MM-DD> to avoid interest` it has `, pay <x> by <YYYY-MM-DD> to keep purchases free of interest` (`NC-GYM-CARD-PROOF-1430`). Where the statement has an offer, there follows (`NC-GYM-CARD-PROOF-1431`):

- for a promotional offer `, offer promotional <r>%, balance <b>, purchases <p>, paid <q>, sum of daily balances <s>, interest <i>`, then where it applies `, pay in full by <YYYY-MM-DD> to avoid interest on the offer`;
- for deferred interest `, offer deferred, balance <b>, purchases <p>, paid <q>, interest accrued and not charged <x>, accrued interest charged <y>`, then where it applies `, anything left on the last day brings the accrued interest into the next minimum`;
- for both `, last day <YYYY-MM-DD>`, before `PAST_DUE` (`NC-GYM-CARD-PROOF-1432`).

The line of S1 of T1 ends in

```
, rate 36.50%, sum of daily balances 0, interest 0, interest this year 0, pay 11500 by 2028-02-24 to keep purchases free of interest, offer promotional 7.30%, balance 60000, purchases 60000, paid 0, sum of daily balances 0, interest 0, pay in full by 2028-02-24 to avoid interest on the offer, last day 2028-08-01
```

and that of S6 of T21 in

```
, rate 36.50%, sum of daily balances 600000, interest 600, interest this year 600, interest accrues until paid, offer deferred, balance 67500, purchases 0, paid 22500, interest accrued and not charged 16247, accrued interest charged 0, anything left on the last day brings the accrued interest into the next minimum, last day 2028-08-01
```

### 19.2 Streams in the suites

| Name | Stream |
|---|---|
| `offers` | The world leaf's set `offers`, its small world of this version. Well formed; ten months, with offers of both kinds that end, and accounts that pay the least amount that is enough, one cent less, and an offer to the cent (`NC-GYM-CARD-PROOF-1436`) |
| `hostile-offers` | `offers` with every mutation kind that the world leaf has for this version applied once (`NC-GYM-CARD-PROOF-1437`) |
| `hostile-offers-<kind>` | `offers` with one of the five kinds that version 8 does not have, applied three times (`NC-GYM-CARD-PROOF-1438`) |

What `offers` has to hold is required by the world leaf. `hostile-offers` has a floor of its own (`NC-GYM-CARD-PROOF-1439`).

| Suite | `fast` | `release` adds |
|---|---|---|
| `oracle` | `offers`, `hostile-offers`, every barrier (`NC-GYM-CARD-PROOF-1440`); the offer cases, the division cent by cent and the comparisons with version 8 (§19.3) | each `hostile-offers-<kind>`, every barrier (`NC-GYM-CARD-PROOF-1441`) |
| `invariants` | `offers`, `hostile-offers` (`NC-GYM-CARD-PROOF-1442`) | each `hostile-offers-<kind>` |
| `kills` | the stream of T17: the fixed plans and `T17-aimed` (§19.6) | `offers`: 3 seeds with 25 kills each (`NC-GYM-CARD-PROOF-1443`), some of them while interest accrues (`NC-GYM-CARD-PROOF-1444`) |
| `matrix` | — | `offers` in full (`NC-GYM-CARD-PROOF-1445`) |
| `determinism` | — | `offers` (`NC-GYM-CARD-PROOF-1446`) |

`long` adds nothing, and the other suites run no stream of this version. `matrix` and `determinism` are shown able to fail with one cent moved between two balances (`NC-GYM-CARD-PROOF-1447`). No stream of this version has goldens or texts.

### 19.3 Offer cases

The worked examples of `../rules/second-rate-examples.md` are cases of `attack oracle`, at every scale. Those with a line "Run" are one stream each, so the suite has **29 offer streams** and fails when it ran another number (`NC-GYM-CARD-PROOF-1457`). The others are tables, asked of the two programs directly (`NC-GYM-CARD-PROOF-1464`), or statements as text (`NC-GYM-CARD-PROOF-1465`).

- **Pipeline and oracle** must agree on both sinks and, at every barrier, on every slot (`NC-GYM-CARD-PROOF-1458`), and no invariant may be violated (`NC-GYM-CARD-PROOF-1459`).
- **The stated values.** Pipeline (`NC-GYM-CARD-PROOF-1460`) and oracle (`NC-GYM-CARD-PROOF-1461`) are each held by themselves to the values of the example. The check is shown able to fail for each value (`NC-GYM-CARD-PROOF-1462`).
- **Stopped and resumed.** Each stream is also run in two lives, the first of which ends while the offer has a balance (`NC-GYM-CARD-PROOF-1463`).
- **The oracle** accepts `R = RV` with both values of `OFFERS` (`NC-GYM-CARD-PROOF-1456`). It is written from the rules leaf alone. It keeps debits, not balances, for the division, and never reads `IN_OFFER` to learn where an approval belongs. An oracle that took either from the table would agree with every error.

**The division cent by cent** (`NC-GYM-CARD-PROOF-1466`). A cent on the wrong balance changes no total, so no comparison of sums finds it. The check reads the ingress and the statements:

1. Each posted part, late fee and interest is a list of cents with a day and a balance; the balance of a part follows from its request, or without a confirmed approval from its first clearing.
2. Each payment places its cents one at a time: while the payments of the cycle are below the minimum on a cent of the offer part of the last statement, else on the standard part; above it on the balance with the higher rate, and in the last two cycles of deferred interest on the offer; beyond the statement on the newer debits in the same order.
3. What is left on each balance at a cut must *equal* the pair on the two statement slots. One cent moved from one to the other fails (`NC-GYM-CARD-PROOF-1467`).

**This version and version 8.** The suite runs the records of `interest` at version 8 and at `RV`, once with each value of `OFFERS`. With 0 the two tables are equal, with 1 up to the last APPROVAL slot, and behind it every slot is zero (`NC-GYM-CARD-PROOF-1468`). The records of T1 show the check able to fail (`NC-GYM-CARD-PROOF-1469`).

### 19.4 Invariants

| Invariants | Need | Evaluated |
|---|---|---|
| VA1, VA3, VA4, VA6 and what one image shows of VA2 and VA7 | one image | at every barrier of any offer stream, clean or not (`NC-GYM-CARD-PROOF-1448`) |
| VA2, VA5 and VA7 in full | an image and the ingress, TICKs included | at every barrier, clean or not, for a run directory; VI5 is not evaluated there (`NC-GYM-CARD-PROOF-1449`) |
| VI6, and that `IN_OFFER` never changes | two images | wherever V18 is (`NC-GYM-CARD-PROOF-1450`) |

V2, V3, V8, V13, V18, V19, VP2, VP8 and VI2 have another form (`NC-GYM-CARD-PROOF-1451`). What cannot be judged is named as skipped (`NC-GYM-CARD-PROOF-1452`). A report names the slot and a field (`NC-GYM-CARD-PROOF-1453`).

VA5 is a second program for the division and for both sums, not a second call of the first one (`NC-GYM-CARD-PROOF-1454`).

In each image below the named fields are other ones than the example has, by the amount given, and every other byte is right. The checker must report the invariant of the row and nothing else (`NC-GYM-CARD-PROOF-1455`). A day is the barrier at its 00:00:

| Image | Judged with | Planted | Reported |
|---|---|---|---|
| T1, 2 Mar | — | slot 23 `offer_paid` +1, slot 23 `offer_balance` −1, slot 19 `offer_balance` −1 | VA1 |
| T1, 2 Mar | — | slot 23 `offer_paid` −1, slot 23 `offer_balance` +1, slot 19 `offer_balance` +1 | VA1 |
| T1, 26 Feb | — | slot 19 `offer_balance` −1 | VA1 |
| T23, 2 Jul | — | slot 35 `offer_paid` −1, slot 35 `offer_balance` +1, slot 27 `offer_balance` +1 | VA1 |
| T9, 2 Mar | its ingress | slot 23 `offer_paid` +1, slot 23 `offer_balance` −1, slot 19 `offer_balance` −1 | VA5 |
| T9, 2 Mar | — | the same | none |
| T15, 2 Mar | — | slot 11 `flags` +16 | VA2 |
| T15, 2 Mar | — | slot 12 `flags` −16 | VA2 |
| T15, 2 Mar | — | slot 19 `flags` −16 | VA2 |
| T3, 2 Mar | — | slot 23 `offer_balance` +1, slot 19 `offer_balance` +1 | VA3 |
| T5, 26 Feb | — | slot 3 `grace` −2 | VA4 |
| T5, 26 Feb | — | slot 19 `grace` −2 | VA4 |
| T1, 26 Feb | its ingress | slot 19 `offer_interest_sum` +1 | VA5 |
| T1, 26 Feb | — | the same | none |
| T28, 20 Jan | its ingress | slot 17 `accrued_sum` −20,000 | VA5 |
| T28, 20 Jan | — | the same | none |
| T21, 2 Apr | — | slot 33 `accrued_sum` −3,000,000 | VA6 |
| T1, 26 Feb | — | slot 19 `end_day` +1 | VA7 |
| T1, 26 Feb | — | slot 19 `accrued_sum` +1 | VA7 |
| T29, 2 Feb | — | slot 19 `least_amount` +1 | VA7 |
| T17, 2 Aug | — | slot 29 `grace` +1 | VA7 |
| T1, 2 Mar | — | slot 7 `minimum_due` +1 | V19 |

The first four rows and the row of T9 move one cent and change no total. V2, V3 and V19 hold in all of them. Rows that report nothing show what one image cannot tell. The checker is also run on the wrong programs of `../rules/second-rate-design.md` §10 and expected to miss them (`NC-GYM-CARD-PROOF-1477`).

### 19.5 Claims

| Id | Claim | Attacks |
|---|---|---|
| R12, in part | An account with an offer owes two balances, and every payment is divided between them by `../rules/second-rate-design.md` §6.3, to the cent, in every cycle of a run; in a well-formed stream that is the order of 12 CFR 1026.53 (§14.1 there has the cases of missing TICKs in which it is not). Each balance bears the exact interest of its own days, grace is kept or lost for each by itself, and deferred interest is charged in full when one cent is left on the last day and not at all when none is. This holds also when payments come out of turn, when purchases post in parts, when TICKs are missing, and when the run was killed on any day of the offer | the offer cases of §19.3, stopped and resumed as well; the division cent by cent; `offers` and `hostile-offers`; VA1 to VA7; `T17-aimed` and, from the scale `release` on, seeded kills over `offers` |

A text may say that a run exercises the order of payments among rates only where `NC-GYM-CARD-RULES-OFFER-006` allows it: `offers` does, and a stream at version 8 does not.

Not attacked, or known to be false:

| Id | Claim | Why not |
|---|---|---|
| — | Protected balances, and an increase of a rate by notice (12 CFR 1026.55(b)(3) and (c)) | **Not exercised**. No rate changes by notice, and none may in an account's first year (`NC-GYM-CARD-RULES-OFFER-007`) |
| — | The two billing cycles of 1026.53(b)(1)(i) are met in every stream | **False** where TICKs are missing: `../rules/second-rate-design.md` §14.1 has the cases |
| — | One image shows every cent that lies on the wrong balance | **False** beyond the statement: where a surplus went is known from the ingress alone |
| — | Offers that are redrawn, extended or cancelled; a second offer | Not claimed. An account has one |
| — | An offer under storage faults, lost writes, failed calls, exhaustive kills, the engine attacks and kills from outside | **Not attacked**. `sim`, `power`, `errors`, `barriers`, `engine` and `external` run no stream of this version |
| — | A run that changes to this version or from it | Not claimed. The rules refuse it |
| — | An offer over a full-size year | **Not attacked**. `offers` is small |

### 19.6 Kills while interest accrues: `T17-aimed`

At every scale `attack kills` makes one run of explicit plans over the stream of T17 (`NC-GYM-CARD-PROOF-1470`). It has 215 barriers, the first at the start of 1 January. Interest accrues from 10 January to 1 August and is on no bill until then. Three lives are killed, in this order:

| Kill | Survivor | What the next life must do |
|---|---|---|
| when the handler returns from the TICK of 21 February 00:00 | 51 | credit and divide 20,000 again, once: `offer_balance` goes from 120,000 to 100,000 |
| right after the commit of epoch 100 | 100 | go on from `offer_balance` 80,000 and `accrued_sum` 9,420,000, which only the slot has |
| when the handler returns from the TICK of 2 August 00:00 | 214 | close the last day again, find one cent left, and charge 13,940 once |

A sum that is lost at the second kill leaves every balance and every statement right for four months more. Sinks and last barrier are compared with the oracle, and slots 12 and 38, the statement of 1 August and its offer part, with the values of the example (`NC-GYM-CARD-PROOF-1471`); the checks are shown able to fail (`NC-GYM-CARD-PROOF-1472`). Kills over streams of this version are counted on lines of their own (`NC-GYM-CARD-PROOF-1473`).

### 19.7 Mutants and allocations

The mutants of the second rate are made in `card.edge`, in `card.issuer`, in settlement and in the report (`NC-GYM-CARD-PROOF-1474`). "T" names an offer case; where several fail, the first is named:

| Mutant | Caught by |
|---|---|
| A purchase belongs by the day it is posted | T11 |
| A purchase belongs by the day of its clearing | T11 |
| The least amount is asked of the clearing | T15 |
| A purchase of exactly the least amount does not belong | T10 |
| The window ends before its last day | T15 |
| The window begins when the offer is received | T11 |
| A purchase without an approval never belongs | T11 |
| Every part of a purchase is judged anew | T15 |
| A part posted after the window is standard | T15 |
| The minimum goes to the dearer balance | T2 |
| The whole payment goes to the dearer balance | T2 |
| What is above the minimum goes to the offer first | T1 |
| Deferred interest has no turn | T21 |
| The turn is the last cycle alone | T21 |
| The turn is the last three cycles | T22 |
| A promotional rate has the turn too | T24 |
| Every payment is divided by itself | T1 |
| A payment is divided in proportion | T5 |
| What is over goes to the offer first | T9 |
| A debit of the offer is not lowered by what is over | T10 |
| The offer is charged at the standard rate | T1 |
| Both sums are divided at once | T3 |
| The offer balance bears the standard rate as well | T2 |
| Accrued interest is charged though nothing is left | T18 |
| One cent left is forgiven | T17 |
| The accrued interest is charged on what is left | T17 |
| The accrued interest is charged at the end of every cycle | T17 |
| Nothing accrues on the last day | T17 |
| Nothing accrues while grace is kept | T17 |
| The accrued interest is left out of the minimum | T17 |
| The offer's interest is left out of the minimum | T12 |
| The offer's interest is charged in grace | T1 |
| Grace on the standard balance needs the whole statement | T1 |
| Grace on the offer goes with the standard balance | T1 |
| The offer's unpaid part costs nothing for the days before | T1 |
| The offer's unpaid part counts at the standard rate | T1 |
| Grace on the offer comes back with the next statement | T8 |
| Purchases of the offer cost from the day of the step | T26 |
| Each balance has its own floor | T25 |
| The offer ends a cycle early | T1 |
| The offer ends its cycles after its first day | T1 |
| The window is one cycle longer | T1 |
| The offer is taken in on the day of the TICK | T1 |
| An offer at the standard rate runs | T31 |
| A second offer replaces the first | T31 |
| An offer waits for its account | T31 |
| Five further cycles are accepted | T32 |
| A deferred offer may name a rate | T32 |
| What the step of the end posted costs from its first day | T26 |
| The statement of the end still shows the offer | T17 |
| The first statement of an offer is that of its first day | T1 |
| The accrued sum is kept beside the table | `T17-aimed` of the suite `kills`. T17 without a stop is run on it as well and is expected to pass (`NC-GYM-CARD-PROOF-1475`) |
| The offer's grace is kept beside the table | `T17-aimed` of the suite `kills`. T17 without a stop is run on it as well and is expected to pass (`NC-GYM-CARD-PROOF-1475`) |
| The text names the whole statement as the interest-free amount | T33, by the line of the statement (`NC-GYM-CARD-PROOF-1465`). The invariant checker misses it |
| The text warns on the last statement alone | T33, by the line of the statement (`NC-GYM-CARD-PROOF-1465`). The invariant checker misses it |
| The text leaves the offer out of the year's total | T33, by the line of the statement (`NC-GYM-CARD-PROOF-1465`). The invariant checker misses it |
| Byte 73 of an offer is not checked | T32 |
| The OFFER slot of another account is accepted | T32 |
| A window of 13 cycles is accepted | T32 |

The allocation test of §11.4 also runs `offers`, in the partitions `4` and `1,1,1,1` with verification on and off (`NC-GYM-CARD-PROOF-1476`).

### 19.8 Decisions & Alternatives

| Decision | Chosen | Alternatives | Reason |
|---|---|---|---|
| **How the division is checked** | Cent by cent on a list of debits | The formula of the rules, written again | Two programs with one formula share its mistakes. A cent that is placed by itself follows the words of the regulation. |
| **The aimed run** | Over T17, with one cent left | Over a promotional offer | A lost sum of a promotional rate shows on the next statement. An accrued one shows months later or never. |
| **`offers` in `matrix`** | From the scale `release` on | At `fast` as well | No operator is added. |
| **The amount on the line `interest`** | All interest | That of the standard balance | The line says what the accounts were charged. The line `offers` says how much of it comes from offers. |
