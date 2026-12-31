# What chargebacks (rules version 23) need of the disputes text (version 11)

For the author of `cc/v11-text`, for the fix round that runs now. Written on `78a76198`, after reading `out/v11/text-inspect/INSPECT.md`. Nothing here is needed for version 11 alone. "Exchange" is a chargeback with its answer or the silence after it. Worked by hand; no program joins the two texts with refunds.

## 1. One figure, applied twice

> The card year shall take as *left* of an approval its `posted`, less its credited refunds that name it, plus the debits that came with them, less the `credited` of its ended disputes with `reason` 1 or 3, less the `credited` of its ended exchanges, and not below 0. When a claim with `reason` 1 or 3 is taken in, `disputed` is at most what is left less the `disputed` of the other open disputes of the approval. When such a dispute ends, by a verdict or by lapse, `credited` is at most what is left at that moment.

- The terms for refunds and exchanges are 0 while no version brings them. Below version 23 there is no exchange.
- **Count an exchange by its `credited`, not by its amount or its state.** An open exchange, and one that the merchant's side has won, takes nothing off. A dispute credit that was charged back is still one credit: subtracting the chargeback as well would take the same money off twice.
- `DISP-124` then has to allow states 2 and 5 with a `credited` below `disputed`.
- Case: 60,000 in dispute, 60,000 refunded meanwhile, upheld. Without the second use 120,000 come back; with it the dispute ends with 0.

## 2. What the disputes take off a statement for one purchase, as a named figure

> `D(p, i, t)`: the amount by which `T(i, t)` is lowered on behalf of the disputes about purchase `p`, late fees and interest left aside. It is what is held for those that count, and the `credited` up to level `t` of those that do not.

- My lines read this figure alone and none of the terms behind it, so a change to `DISP-071` or `DISP-084` reaches them without a change of words.
- It has to be computable from a later table at both levels, `t = i` and the present one. With your fix `held` depends on `t`; at `t = i` no later credit may be in it.
- Case against the fix of B1: 60,000 contested and open on the due day, a first claim on 20,000 of it denied, a second on 30,000 upheld after the due day. The test took 60,000 off: 20,000 for the dispute and 40,000 for this area. After the second claim the disputes take off 50,000 as the text stands, and 30,000 with the fix. This area then takes off 10,000 or 30,000, and the statement is lower by 60,000 both times.

## 3. An ending may credit more than its verdict

From version 23 on, a dispute with `reason` 1 or 3 that ends by any verdict, denied and withdrawn included, credits at least what the merchant's side has given up and nobody has been credited, up to `disputed`. That rule is mine and stands in my file. Please word `DISP-061`, `DISP-062`, `DISP-124` and `DISP-130` so that a later version can add to them, or leave them to me to bound at 22. Where such a dispute carries `AGAIN`, its credit has to meet the same fix as an upheld one.

## 4. One difference to settle: how much a later refund takes back

The inspection (hard place 4, rule 3) takes back the lesser of the refund and the credit. This area takes back **only what refunds and credits together are above the posting.** They agree in RD5. They differ where the credit was for a part:

| 60,000 posted, 30,000 credited after a dispute, then a refund of | Lesser of the two | Surplus over the posting |
|---|---|---|
| 30,000 | 30,000 back; the cardholder has 30,000 | 0 back; he has 60,000 |
| 40,000 | 30,000 back; he has 40,000 | 10,000 back; he has 60,000 |

The two amounts may be for different faults, and no record says. Comment 13(c)(2)-2 speaks of a merchant's credit for the same error. The surplus form is the one ruled for chargebacks (question 24). It is in the cardholder's favour. If your text takes the other, the two contradict each other at version 23.

## Already given, please keep

- `credited` apart from `fee_credited` and `interest_credited`; `credited_on`.
- A claim is taken in whether or not the purchase is contested.
- The network's side needs no reserved byte of DISPUTE. `turn` and `beside` in bytes 32 to 35 are welcome: its lines read them through `DISP-138` and `DISP-141` only.

## One fault in the final layout's checker, for you (31 December, `d7646ce1`)

DV11 (`DISP-152`) judges a refused claim with the AUTH and APPROVAL slots of the later table. If the account is opened, or the claimed part arrives, after the TICK that refused the claim and before the CHECKPOINT, DV11 reports a right table. Both cases, run on `disputes_a.py` and `disputes_invariants.py` alone at version 11:

| Records | `state` | Checker |
|---|---|---|
| claim on 2 January, TICK, ACCOUNT_OPEN, CHECKPOINT | 7 | `DV11 23` |
| part 0 on 1 January, claim for part 1 on the 2nd, TICK, part 1, CHECKPOINT | 8 | `DV11 23` |

`CHARGEBACK-146` has the exception: 7 is allowed where `AUTH.status` was 0 at the earlier barrier, 8 where the bit of the part was clear there.
