# Rules version 14, payout of a credit balance and take-back of a refund: for the inspector

Branch `cc/v14-text`, base `cc/v9-text` at `c9e66137`, head `@HEAD@`, not pushed. Worktree `/home/julian/Projects/nanocrick-v14-text`. Documents and Python only: `docs/intent/gym/card-year/` and `gym/card-year/third-model/credit-balance/`. Source: `decisions/credit-balance.md` on `cc/sk-credit-balance` at `09e3536f`, with its review and revision. Amounts in cents.

## First: where my reading differs from the rulings or from the source

1. **The rulings page says that a credit made of a payment that can still return is not paid out. The payments draft does not do that.** At `6384f698` it takes held money off the *room*, so up to one credit limit of such money is paid. Case: 99,999,999 are paid in to an account with a limit of 50,000 that owes nothing; a payout is asked for; 50,000 go out; the payment returns; 50,000 are owed. The design (§14.2) states this and says what the other choice takes. Two sentences of version 14 hold only until that version lands: "a payout causes no late fee" and VC12.
2. **The one open hole is wider than the rulings page says.** It names a purchase charged *after its hold has ended*. A hold that the merchant reverses, a charge above its approval and a charge without one do the same, and with a reversal nobody has to wait (design §9, rows 9 to 11; CB16, CB17). VC9 states the one sentence that covers them: what an account owes beyond its limit was charged without a hold that covered it, or is a late fee.
3. **The payout adds nothing to what one account can draw in a year.** 229,600,000 on one account when holds run out, with and without a payout; 5,217,400,000 when a merchant reverses each hold and `N` is 1,024. Both are there in version 7 already.
4. **A credit that arises between the payout and the seventh business day is not paid** (CB44). The draft read the regulation's comment as "the amount of the payout day". The comment says the day on which the refund *has to be made*, which is the seventh business day. Fork 1.
5. **The manual lets a merchant take back the amount of the *purchase*, or less.** The draft and the rulings say the whole amount of the refund. They are the same only when a purchase was refunded in full. Its day zero is the day of the clearing, ours the day of the credit. Kept as ruled, listed as departures (design §12.1). Fork 2.
6. **A fault in the draft.** With `PAYOUT_DAYS` 0, which its range allows, a request made on the evening before the first day has a pay day that no step closes. It waits for ever and blocks the account's only place. Repaired: the request ends on the first closed day *at or after* its pay day (CB56).
7. Six statements are 151 to 184 days, not 152 to 184: the draft looked at 2028 alone. Still never more than six calendar months, over all start days of 2028 to 2031.

## What to read

`rules/credit-balance-design.md` (§7.2, §7.5, §8 and §9 first), `rules/credit-balance-examples.md` (CB1, CB10, CB16, CB17, CB22 to CB26, CB36 to CB44, CB47, CB56, CB62), `rules/credit-balance-specs.md`, `decisions/credit-balance.md`; then engine design §13, world design §17, proof design §19, each with its lines at the end of the specs file.

## What was run

On 30 December 2026, Python 3, no lock, on a machine with a load of 40 to 60, so times mean nothing. All in the worktree.

@RUNS@

**Rust: not run.** Two test files read a design document. `tests/proof-errors.rs:164` reads the table of proof design §6.6, which I did not touch. `tests/proof-core/versions.rs:606` reads the lines of `world-specs.md` with "scale `release`": two before, two now. No `.rs`, `.toml`, `README.md` or `BREAKS.md` differs from the base.

## Claims to check

1. **No row of design §9 is missing.** The list was written before any model. The judge plays each row; it cannot find a row that nobody thought of.
2. **A payout causes no late fee** (design §7.7). The argument is four sentences long.
3. **Take-backs are judged before the closed days of a step** and refused by a mark, never by comparing days (CB24, CB47).
4. **The payer's two rules** (design §8). The run plays a payer against every committed image of streams with kills, and four payers that break a rule.
5. **The required amount goes on counting a refund that was taken back** (design §7.4). Interest needs two sums of it, one for the minimum and one for the full balance.
6. **Places.** `Y` is worked out from `PAYOUT_DAYS` and `PAYOUT_CYCLES`, so no two payouts can want one place and they never run out (design §3; VC2). Check the bound.
7. **No run changes into version 14.** `slot_count` grows; `--apply-rules` refuses it (engine design §13).
8. **Dead-letter reason.** A slot number behind version 9's table gets reason 8 there and 11 here, because it is now a PAYOUT slot (CX2, against RX2 and RX5). "Version 14 without its records equals version 9" is therefore about well-formed records and that one reason.
9. **What no check sees** (design §11), with the table of wrong programs that satisfy every invariant.

## Changed against the source, and why

- Items 4 to 7 above.
- The refund rule is that of the text of version 9, *oldest charge first*. The draft's cases with a split refund follow it (CB38, CB39).
- An accepted take-back leaves the split of the refunds credited before it alone, in the cardholder's favour (CB39). The draft did not say.
- A request with nothing to pay leaves a count, `ended`, and no slot.

### What reading the outside sources changed

| Source | Result |
|---|---|
| 12 CFR 1026.11(a), 1026.2(a)(6) and comments 11(a)-1, -2, 11(a)(2)-1, 11(a)(3)-1, -2, 25(a)-1, issue of 22 December 2026 | read as text. Item 4. No sentence about approved purchases |
| Transaction Processing Rules, 9 June 2026: 2.11.1, 2.13, 2.13.2 | read as text. Item 5. That the merchant bears a refused take-back is an inference |
| One bank's help page on refund checks | the amount can change before the check is sent; three statements without a request. Not an agreement |

## Numbers taken

`RULES-PAYOUT` 001 to 096 (own facet); `ENGINE-OPS` 095 to 099; `ENGINE-TICK` 048 to 052; `ENGINE-SETTLE` 101 to 106; `ENGINE-RUN` 244 to 251; `WORLD` 624 to 696; `PROOF` 1430 to 1485. **The four leaf ranges follow version 9's and will collide with the other areas' branches**, and so will engine §13, world §17, proof §19, W25 and W26, draw concerns 17 and 18, ranks 9 and 10 and mutation kinds 80 to 92. The branch that is brought onto the other moves.

As allotted: version 14, record kinds 14 and 15, slot kind PAYOUT, REFUND `1`, `20..28`, `51`, `60..64`, VC1 to VC12, HR-C1 to HR-C12. Nothing else claimed. REFUND `28..32` stays free for chargebacks.

## Forks taken, for Julian

Written for a specialist who has not seen the project. Each has the reading I took, which is also my recommendation. The first three are the ones to ask about first; the draft's own order was its questions 15 with 14 and 16 (fork 1 here), 3 (fork 2), 17 and 18 (fork 3).

1. **A merchant wants its refund back, but the money is gone. Who bears it?** Taken: the take-back is refused, and the merchant bears it. *Cases* (limit 1,000.00): 50,000.00 were refunded by mistake and paid out to the cardholder; charging it back would leave a debt of 50,000.00 that two people working together could make on purpose. An honest duplicate of 300.00, paid out: the merchant loses 300.00, although the cardholder could have owed it. The alternative "refuse only when the account would end over its limit" is kinder in the second case and as safe in the first. Rests on the manual's words that the issuer has to agree. Reversing: one condition; balances and fees change.
2. **A payout is asked for while approved purchases are not charged yet.** Taken: they are set against the unused limit, and only what goes beyond it is kept back. *Cases* (limit 1,000.00, credit 500.00): purchases of 200.00 are open: all 500.00 are paid. Purchases of 1,400.00: 100.00 are paid, and the cardholder can ask again. The regulation says "any part of the remaining credit balance", so keeping something back departs from it. Paying everything departs from nothing and lets 50,000.00 leave twice (design §7.5, first row).
3. **What must be paid by the due day after a refund was taken back?** Taken: the lower amount stays. *Cases* (statement 100.00, refund 80.00, the cardholder pays the 20.00 that are left, then the merchant takes the refund back): nothing more is due now, the 80.00 come on the next statement. The alternative charges a late fee to somebody who paid all that was asked. Price: a minimum is passed over for a month, also when it is arranged (CB40). No source was found.
4. **A credit that arises after the payout and before the seventh business day.** Taken: not paid until asked for again. *Case*: asked on Monday 3 January, paid for Saturday 8 January; 50.00 more come in on 10 January; the seventh weekday is 12 January. Paying on the seventh business day itself would cover it, needs a list of holidays, and is later for everybody.
5. **How much can a merchant take back?** Taken: exactly the refund. *Cases*: a purchase of 100.00, 40.00 refunded by mistake: 40.00 come back, though the manual speaks of the purchase or less. 110.00 refunded with shipping: 110.00, which is more than the manual allows. 400.00 refunded where 40.00 was meant: the 400.00 come back and 40.00 are refunded anew.
6. **An account that is not open is not paid,** and the request ends. No such account exists up to version 14. The area that blocks or closes accounts has to decide it again, since the regulation knows no such exception.
7. **A request with nothing to pay ends** and leaves only a count. *Case*: asked on the 3rd, the credit comes on the 20th: the cardholder has to ask again. A request that waited for a credit would be a standing order, which the comments do not ask for.
8. **Several take-backs of one refund.** Taken: the first of a day is judged, and after a refusal another may come (CB29, CB30). The alternative "the last one counts" lets a wrong second record undo a right first one.
9. **Money that can still return.** Up to one credit limit of it is paid out (item 1 at the top). *Alternative*: none of it; then somebody who overpaid by mistake waits up to 60 days. Belongs to payments completed; this text only says what follows.
10. **Late charges.** Whether a charge without a hold should be posted in full after a payout belongs to chargebacks (rows 9 to 11). Until then a credit of 50,000.00 can become a debt of 50,000.00.

The other questions of the draft were taken as it recommends: five days, six statements, one cent, one waiting request, an aged payout in full or not at all, three reasons, one day.

## Existing lines changed

@BOUNDS@

## Shared-file changes to revisit

After the merges of versions 6, 8 and 10 to 13 these sentences have to be read again, because each lists versions, kinds, slots or free bytes. A bare change of a version list from 9 to 14 is left out.

@SHARED@

- `refunds-specs.md` and the leaves: lines that end at 13 name versions that this base does not have. Where 10 to 13 change the same line, the merge needs the union, and mine begins at 14.
- `RUN-250`, `RUN-251` and the version lists of the new lines leave out 6, 8 and 10 to 13, which this base refuses.

## For the builders

Found by a search for the numbers, so perhaps not all.

- `tests/run-start.rs:1513` writes `rules_version = 9` and expects a refusal; it breaks on the day version 9 is accepted, and its replacement must not be 14.
- `SlotKind::ALL` and `SlotId` need two more entries: `PayoutRequest` and `Payout`, both named `PAYOUT` in the rules, because the two places have different owners and fields. `slot_count_of` gets a factor `Y`.
- The oracle's `Params` get `payout_days` and `payout_cycles`.
- An oracle built from the examples should be run on `vectors.json` as well.

## Not verified

- Nothing of version 14 has been run in Rust, and versions 7 and 9 under it are texts too.
- Versions 6, 8 and 10 to 13 beside it: design §14.2 states what each needs. No pair was run, because none of their models is on this base.
- The generator's rates (requests, duplicates, take-backs) are invented.
- The regulation's "good faith effort" and state law on unclaimed money are outside the world.
