# Rules version 14, payout of a credit balance and take-back of a refund: for the inspector

Branch `cc/v14-text`, base `cc/v9-text` at `c9e66137`, head `8e963b2b`, not pushed. Worktree `/home/julian/Projects/nanocrick-v14-text`. Documents and Python only: `docs/intent/gym/card-year/` and `gym/card-year/third-model/credit-balance/`. Source: `decisions/credit-balance.md` on `cc/sk-credit-balance` at `09e3536f`, with its review and revision. Amounts in cents.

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

| Command (in `gym/card-year/third-model/credit-balance/`) | Result |
|---|---|
| `credit_check.py examples` | both models equal the hand-worked values on 74 of 74 sections, 1,946 values each; no invariant is violated on any example |
| `credit_check.py raised` | 855 numbers of the results raised by one, one at a time: 0 not noticed |
| `credit_check.py dropped` | 448 rows left out, one at a time: 0 not noticed. Five more rows change nothing, because they are repeats and their examples say so (CB30, CB34 twice, CB42, CB54) |
| `credit_check.py compare 120 0` and `120 1000`, each with 30 regular streams | 300 streams, 134,039 records, 23,799 barriers: 0 differences between the models, 0 violated invariants, 2,208 restarts equal, 23 streams of version 9 equal at version 14. 1,903 asked and 71 aged payouts, 172 of them with a part kept back, 812 refunds taken back, 2,479 refund slots with a refused take-back. Three payouts are larger than four bytes hold |
| `credit_check.py misreadings`, in shares | 47 planted misreadings: each shows on a stream and breaks an example. 44 ran on 36 streams. Three showed on none of them (an amount cut to four bytes, a mark by the day of the refund, a due test that forgets a refund taken back); I added the situations to the generator and ran the three again on 54 streams: 2, 28 and 1. Two more had been silent on an earlier generator and were treated the same way. One passes every invariant on the streams: a refund that was taken back still uses up its purchase |
| `credit_check.py planted` | 18 of 18 planted images report the invariant of their row and no other |
| `credit_check.py cash` | every row of design §9 that a stream can play gives the stated sums on both models, the open ones too. Rows 15 to 18 are the payer's, a run's tag and a version that does not exist yet |
| `credit_check.py payer 60` | 54 streams, each run twice under two tags, one of the two with kills: the payer that keeps both rules sends exactly what the last images hold. One that reads the live table is wrong on 22, one that forgets on 33, one that knows a payout by its slot alone on 39. One that knows it by account and day is right on all, as the design says |
| `credit_check.py write 120`, `vectors` | 120 vectors, 141,252 records, from the examples and seeded streams; 0 differences on both models. 14.2 MB; version 9 has 11.6 MB |
| `credit_world.py` | the set `refunds` made at version 14 without requests and duplicates has the bytes of version 9 (8,966 records). The set `credits`: 15,652 records, all ten situations of the floor, W24 to W26 hold, no invariant violated, both models equal. SHA-256 `f7201e9a…c37b` of the Python stream |
| `credit_world.py attacks` | the kinds 80 to 92, three targets each on 12 accounts, and one each on two or four accounts with the invariants at every barrier: they act as world design §17.5 says, and every invariant holds. It judges W24 to W26 only; what the table says of W3 to W12 is read off their definitions. It found two faults, both in the script and not in the text (the amount of a request was not judged; kind 87 stood before its CHECKPOINT; kinds 83 and 87 were tried again) |
| `credit_prose.py` | the equations, the numbers in the sentences, the wrong programs, the mutants, the planted images and the names agree with the models; 286 numbers raised by one: 0 not noticed |
| examples of versions 4, 5, 7 and 9 with their own scripts | 34 of 34, 49 of 49, 47 of 47, 62 of 62, unchanged |

Scripts in this folder: `lines_check.py` (2,998 lines before, 3,247 now, 249 new; ids unique, none lost, every new line cited by a design, every cited id exists, all new lines `[ ]`, no marker changed, no network named, the 146 reworded lines are exactly those of `bound.json`) and `sections_check.py` (284 references between sections, none empty).

**Scarce rows of the floor.** "Paid more than the credit of the day of the request" (`WORLD-650`) holds by 1 payout, "used before the pay day" (`WORLD-649`) and "paid without a request" (`WORLD-647`) by 3 each. A change of the generator can move them to 0; then the set needs another seed or more accounts.

**Rust: not run.** Two test files read a design document. `tests/proof-errors.rs:164` reads the table of proof design §6.6, which I did not touch. `tests/proof-core/versions.rs:606` reads the lines of `world-specs.md` with "scale `release`": two before, two now. No `.rs`, `.toml`, `README.md` or `BREAKS.md` differs from the base.

## Claims to check

1. **No row of design §9 is missing.** The list was written before any model. The judge plays every row that a stream can show; it cannot find a row that nobody thought of.
2. **A payout causes no late fee** (design §7.7). The argument is four sentences long.
3. **Take-backs are judged before the closed days of a step** and refused by a mark, never by comparing days (CB24, CB47).
4. **The payer's two rules** (design §8). The run plays a payer against every committed image of streams with kills, and three that break a rule.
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

146 lines are bounded or reworded, none lost, no marker changed, no id renumbered; 58 of them are `[x]` and keep it by the marker rule. They are at the end of this page, with the full text before and after in `bound.json`. Most are lists of versions that now end with 14. The others are lines "9 or higher" that stop at 13 where version 14 has its own line, and lines "9" that now say "9 or 14".

## Shared-file changes to revisit

After the merges of versions 6, 8 and 10 to 13 these sentences have to be read again, because each lists versions, kinds, slots or free bytes. A bare change of a version list from 9 to 14 is left out.

- **`card-year-design.md`**
  - after "": added "| next 'A × Y' | PAYOUT | payout of a credit balance: one place for the request that waits, the others for payouts (rules version 14) | the first at i ..."
  - after "|": added "Payout of a credit balance | simplified (version 14) | on the cardholder's request after five days, or after six statements in credit; decided and boo ..."
  - after "no authorization of the refund": added "| | Take-back of a refund by a merchant | simplified (version 14) | the whole amount, until the day after the credit, for one of three stated reasons,"
  - "no way to take one back" -> "not after a payout; the issuer is not asked"
  - after "It lands before area 8.": added "The payout of the credit balance that a refund can leave, and the take-back of a refund sent by mistake, are rules version 14 ('rules/credit-balance-d ..."
  - after "| areas 4 and 5,": added "merchant refunds"
  - "merchant refunds;" -> "their take-back;"
- **`decisions/refunds.md`**
  - "months" -> "months. It is version 14 ('credit-balance.md')"
  - "No" -> "No; from version 14 on until the day after the credit ('credit-balance.md')"
  - "duplicate." -> "duplicate and a payout of credit balances, which version 14 has ('credit-balance.md')."
  - "A payout of credit balances." -> ""
  - "- The sixth: interest is on the tree, and credit balances are common in the set 'year'." -> ""
- **`decisions/regulation-z-gaps.md`**
  - "limit" -> "limit; version 14 pays it out"
  - "A" -> "Up to version 13 a"
  - "**A, for now.** It" -> "**A below version 14**: it"
  - "so" -> "so. **B and C from version 14 on** ('credit-balance.md')"
  - "is" -> "is; version 14, specified, not built"
  - "A payout of credit balances is asked for. Merchant refunds ('../rules/refunds-design.md') make a credit balance more common, since a purchase that was ..." -> ""
  - "The refund of gap 2 is then weighed again, with the bytes that are left." -> ""
- **`engine/engine-design.md`**
  - "(§12.4)." -> "(§12.4), and version 14 'PAYOUT_DAYS' and 'PAYOUT_CYCLES', which travel as 'payout_days' and 'payout_cycles' (§13.4)."
  - "§12.4." -> "§12.4, what version 14 adds in §13.4."
  - "(§11) and" -> "(§11),"
  - after "(§11), of version 9 (§12)": added "and of version 14 (§13)"
  - "9" -> "9,"
  - "other" -> "lower one"
  - "other" -> "lower"
  - new section: ## 13. Rules Version 14
- **`proof/proof-design.md`**
  - "1|2|3|4|5|7|9'" -> "1|2|3|4|5|7|9|14'"
  - "and, for" -> "from"
  - "9," -> "9 on"
  - after "on VR1 to VR8 (§18.4)": added "and from version 14 on VC1 to VC12 (§19.4),"
  - new section: ## 19. Rules Version 14: Payouts and Take-Backs
- **`rules/refunds-design.md`**
  - after "": added "Extended by: 'credit-balance-design.md' (rules version 14, payout of a credit balance and take-back of a refund)"
  - after "until purchases use it up.": added "From version 14 on it is paid out, on request or after six statements ('credit-balance-design.md')."
  - "finds the free" -> "are version 14 ('credit-balance-design.md'). They take"
  - "(§5.1). A payout is" -> "that are free here (§5.1),"
  - "money flow" -> "slot kind"
  - "its own:" -> "their own, and a term in"
  - "V4 need a term for it." -> "V4."
  - "larger" -> "larger; version 14 closes it"
  - "message." -> "message before version 14 ('credit-balance-design.md' §7.2)."
- **`rules/refunds-specs.md`**
  - after "at version 9 as well.": added "A line here that says "'R' is 9" or "9 to 13" has a counterpart in 'credit-balance-specs.md' for 14 and higher."
  - "else." -> "else, which version 14 calls a payout."
  - after "cycle close of that day.": added "From version 14 on a refund that was taken back counts in what is left like a credited one ('PAYOUT-044')."
- **`rules/rules-design.md`**
  - "refunds)" -> "refunds), 'credit-balance-design.md' (rules version 14, payout of a credit balance and take-back of a refund)"
  - "back." -> "back, and from version 14 on the payout of a credit balance and the take-back of a refund."
  - "fee, no refund of a credit balance" -> "fee"
  - after "": added "| 14 | version 9 and 'credit-balance-design.md': a credit balance paid out on request or after six statements, and a refund that a merchant takes back ..."
  - "9'." -> "9', and "version 14" every run with 'R >= 14'."
  - "interest" -> "interest, or one of 10 to 13, which are held for other areas"
  - after "the refunds per account ('refunds-design.md'": added "§3), and version 14 two, 'PAYOUT_DAYS' and 'PAYOUT_CYCLES' ('credit-balance-design.md'"
  - after "F' REFUND slots follow ('refunds-design.md'": added "§3), and in version 14 'A × Y' PAYOUT slots after them ('credit-balance-design.md'"
  - after "C + N + F)',": added "in version 14 '1 + A × (2 + C + N + F + Y)',"
  - after "(version 9) is in 'refunds-design.md'": added "§4, those of a 'PAYOUT_REQUEST' and a 'REFUND_TAKE_BACK' (version 14) are in 'credit-balance-design.md'"
  - "11." -> "11, or, in version 14, 14 or 15."
  - after "to satisfy is in 'refunds-design.md'": added "§4, and what the two kinds of version 14 have to is in 'credit-balance-design.md'"
  - after "9 is in 'refunds-design.md' §5.1.": added "What version 14 adds to it, and the PAYOUT slot, are in 'credit-balance-design.md' §5."
  - after "(version 9) is in 'refunds-design.md'": added "§6, those of version 14 are in 'credit-balance-design.md'"
  - "7 and" -> "7,"
  - "9." -> "9 and 'credit-balance-design.md' §7 in version 14."
  - "9." -> "9, and those that 'credit-balance-design.md' §6 names in version 14."
  - "do not exist:" -> "exist from version 14 on, where they are called payouts ('credit-balance-design.md'). Below it"
  - after "": added "- **VC1 to VC12** belong to version 14 and are stated in 'credit-balance-design.md' §10, with ten invariants of lower versions in the form of that ver ..."
  - after "": added "- **Requests for a payout and take-backs.** Only a version 14 stream has them; their properties are in 'credit-balance-design.md' §13."
  - "'refunds-examples.md'." -> "'refunds-examples.md', those of version 14 in 'credit-balance-examples.md'."
  - "65,535" -> "65,535; in version 14 'PAYOUT_DAYS' 0 to 6 and 'PAYOUT_CYCLES' 0 or 2 to 255"
  - "'REFUND'" -> "'REFUND', 14 'PAYOUT_REQUEST', 15 'REFUND_TAKE_BACK'"
  - "refunds" -> "refunds; 14, with these, the payout of a credit balance and the take-back of a refund"
  - "refunded." -> "refunded below version 14."
  - after "refunded below version 14. Departs": added "there"
  - "refunds." -> "refunds; version 14 pays the balance out ('credit-balance-design.md' §12)."
  - "fees, refund of a credit balance)" -> "fees)"
  - after "(a)(2) and (a)(3) are modelled": added "from version 14 on"
  - after "": added "| 'PAYOUT' | 'credit-balance-design.md': all of version 14, with V2, V3, V4, V13, V20, V24, V25, VR1, VR7 and VR8 in the form of that version and VC1  ..."
  - after "3. Whether": added "interest, once it has landed, changes when"
  - "that has stood for more than six months should be refunded, as 12 CFR 1026.11(a)(3) asks, once interest has landed ('../decisions/regulation-z-gaps.md ..." -> "is paid out ('credit-balance-design.md' §14.2)."
  - after "": added "- 'credit-balance-design.md': payout of a credit balance and take-back of a refund"
- **`rules/rules-specs.md`**
  - after "": added "**Rules version 14.** The lines of what version 14 adds, payouts of a credit balance and take-backs of a refund, are in 'credit-balance-specs.md'. A l ..."
- **`world/world-design.md`**
  - after "": added "**Version 14 adds two kinds of record,** the request for a payout and the take-back of a refund, and the slots of payouts. All that this leaf has of t ..."
  - "(§16.5);" -> "(§16.5), and version 14 thirteen more (§17.5);"
  - after "version 7 stream, version 9": added "stream, version 14"
  - "9; 7" -> "14; 7, 9"
  - "9; 9." -> "14; 9 or 14; 14."
  - after "": added "- 'credits': a small version 14 world in which credit balances are paid out and refunds are taken back (§17.1)."
  - "§15.1" -> "§15.1, §16.1"
  - "§16.1" -> "§17.1"
  - "(§16.2)." -> "(§16.2); - the set 'credits', and the set with every mutation kind of rules version 14 applied once (§17.2)."
  - after "": added "| 9 | Request for a payout (§17.2) | PAYOUT slot id | | 10 | Take-back of a refund (§17.2) | REFUND slot id |"
  - "(§16.3)." -> "(§16.3), and a version 14 manifest eleven more (§17.3)."
  - "§15.1" -> "§15.1, §16.1"
  - "§16.1" -> "§17.1"
  - "not 9," -> "neither 9 nor 14,"
  - after "and a 'refunds_most_per_account' above 'refunds_per_account';": added "- a line of the version 14 additions (§17.3) when 'rules_version' is not 14, and the lack of one when it is;"
  - "(§16.3)," -> "(§16.3) and at 14 on to 'refund_take_back_permille' (§17.3),"
  - "11" -> "11, with 14 also 14 and 15"
  - "(§16.6)." -> "(§16.6), version 14 the requests, the take-backs and the PAYOUT slots (§17.6)."
  - "and at" -> "from"
  - after "and reversals (§15.6) from 9": added "on"
  - "(§16.6)," -> "(§16.6) and at 14 those of payouts (§17.6),"
  - "§15.1" -> "§15.1, §16.1"
  - "§16.1" -> "§17.1"
  - after "14 without those of §16.1,": added "one of version 14 without those of §17.1,"
  - "9, and" -> "14,"
  - "9." -> "9 or 14, and the version 14 additions exactly when it is 14."
  - new section: ## 17. Rules Version 14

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

## The bounded lines

- ENGINE-RUN-144 [x]: "4, 5, 7 or" -> "4, 5, 7, 9 or"; "7 or 9, `Options::apply_version`" -> "9 or 14, `Options::apply_version`"
- ENGINE-RUN-145 [x]: "4, 5, 7 and" -> "4, 5, 7, 9 and"; "7 and 9, then" -> "9 and 14, then"
- ENGINE-RUN-146 [x]: "4, 5, 7 and" -> "4, 5, 7, 9 and"; "7 and 9, then" -> "9 and 14, then"
- ENGINE-RUN-148 [x]: "4, 5, 7 and" -> "4, 5, 7, 9 and"; "7 and 9, then" -> "9 and 14, then"
- ENGINE-RUN-036 [x]: "4, 5, 7 and" -> "4, 5, 7, 9 and"; "7 and 9, then" -> "9 and 14, then"
- ENGINE-RUN-228 [ ]: "with `R` 7 or" -> "with `R` 7, 9 or"; "7 or 9 and" -> "9 or 14 and"
- ENGINE-RUN-229 [ ]: "with `R` 7 or" -> "with `R` 7, 9 or"; "7 or 9 and" -> "9 or 14 and"
- ENGINE-OPS-091 [ ]: "is 9 or higher," -> "is 9 to 13,"; "9 or higher, the" -> "9 to 13, the"
- ENGINE-OPS-094 [ ]: "is 9 or higher," -> "is 9 to 13,"; "9 or higher, when" -> "9 to 13, when"
- ENGINE-TICK-044 [ ]: "is 9 or higher," -> "is 9 to 13,"; "9 or higher, when" -> "9 to 13, when"
- ENGINE-TICK-045 [ ]: "is 9 or higher," -> "is 9 to 13,"; "9 or higher, `Settlement`" -> "9 to 13, `Settlement`"
- ENGINE-RUN-236 [ ]: "`R` 9 and" -> "`R` 9 or 14 and"
- ENGINE-RUN-238 [ ]: "is 9 and" -> "is 9 or 14 and"
- PROOF-575 [ ]: "4, 5, 7 or" -> "4, 5, 7, 9 or"; "7 or 9." -> "9 or 14."
- PROOF-577 [ ]: "4, 5, 7 and" -> "4, 5, 7, 9 and"; "7 and 9, then" -> "9 and 14, then"
- PROOF-646 [ ]: "4, 5, 7 or" -> "4, 5, 7, 9 or"; "7 or 9 and" -> "9 or 14 and"
- PROOF-666 [ ]: "4, 5, 7 and" -> "4, 5, 7, 9 and"; "7 and 9, also" -> "9 and 14, also"
- PROOF-597 [ ]: "4, 5, 7 and" -> "4, 5, 7, 9 and"; "7 and 9, then" -> "9 and 14, then"
- PROOF-1319 [ ]: "version than 7 and" -> "version than 7, 9 and"; "7 and 9, whatever" -> "9 and 14, whatever"
- PROOF-1375 [ ]: "version than 9, whatever" -> "version than 9 and 14, whatever"
- PROOF-1377 [ ]: "version 9 whose" -> "version 9 or 14 whose"
- PROOF-1378 [ ]: "version 9 whose" -> "version 9 or 14 whose"
- PROOF-1380 [ ]: "is 9 or higher," -> "is 9 to 13,"; "9 or higher, `card-year" -> "9 to 13, `card-year"
- PROOF-1381 [ ]: "is 9 or higher," -> "is 9 to 13,"; "9 or higher, `card-year" -> "9 to 13, `card-year"
- PROOF-1417 [ ]: "is 9 or higher," -> "is 9 to 13,"; "9 or higher, the" -> "9 to 13, the"
- RULES-REFUND-008 [ ]: "is 9 or higher," -> "is 9 to 13,"; "9 or higher, the" -> "9 to 13, the"
- RULES-REFUND-012 [ ]: "is 9 or higher," -> "is 9 to 13,"; "9 or higher, if" -> "9 to 13, if"
- RULES-REFUND-020 [ ]: "is 9 or higher," -> "is 9 to 13,"; "9 or higher, the" -> "9 to 13, the"
- RULES-REFUND-021 [ ]: "is 9 or higher," -> "is 9 to 13,"; "9 or higher, the" -> "9 to 13, the"
- RULES-REFUND-028 [ ]: "is 9 or higher," -> "is 9 to 13,"; "9 or higher, when" -> "9 to 13, when"
- RULES-REFUND-034 [ ]: "is 9 or higher," -> "is 9 to 13,"; "9 or higher, when" -> "9 to 13, when"
- RULES-REFUND-045 [ ]: "is 9 or higher," -> "is 9 to 13,"; "9 or higher, the" -> "9 to 13, the"
- RULES-REFUND-054 [ ]: "is 9 or higher," -> "is 9 to 13,"; "9 or higher, when" -> "9 to 13, when"
- RULES-REFUND-055 [ ]: "is 9 or higher," -> "is 9 to 13,"; "9 or higher, when" -> "9 to 13, when"
- RULES-REFUND-056 [ ]: "is 9 or higher," -> "is 9 to 13,"; "9 or higher, when" -> "9 to 13, when"
- RULES-REFUND-059 [ ]: "is 9 or higher," -> "is 9 to 13,"; "9 or higher, when" -> "9 to 13, when"
- RULES-REFUND-062 [ ]: "is 9 or higher," -> "is 9 to 13,"; "9 or higher, when" -> "9 to 13, when"
- RULES-REFUND-063 [ ]: "is 9 or higher," -> "is 9 to 13,"; "9 or higher, when" -> "9 to 13, when"
- RULES-REFUND-064 [ ]: "is 9 or higher," -> "is 9 to 13,"; "9 or higher, when" -> "9 to 13, when"
- RULES-REFUND-065 [ ]: "is 9 or higher," -> "is 9 to 13,"; "9 or higher, when" -> "9 to 13, when"
- RULES-REFUND-066 [ ]: "is 9 or higher," -> "is 9 to 13,"; "9 or higher, when" -> "9 to 13, when"
- RULES-REFUND-067 [ ]: "is 9 or higher," -> "is 9 to 13,"; "9 or higher, when" -> "9 to 13, when"
- RULES-REFUND-068 [ ]: "is 9 or higher," -> "is 9 to 13,"; "9 or higher, when" -> "9 to 13, when"
- RULES-REFUND-074 [ ]: "is 9 or higher," -> "is 9 to 13,"; "9 or higher, when" -> "9 to 13, when"
- RULES-REFUND-075 [ ]: "is 9 or higher," -> "is 9 to 13,"; "9 or higher, when" -> "9 to 13, when"
- RULES-REFUND-078 [ ]: "is 9 or higher," -> "is 9 to 13,"; "9 or higher, when" -> "9 to 13, when"
- RULES-WIRE-124 [x]: "4, 5, 7 and" -> "4, 5, 7, 9 and"; "7 and 9, then" -> "9 and 14, then"
- RULES-WIRE-013 [ ]: "4, 5, 7 or" -> "4, 5, 7, 9 or"; "7 or 9), in" -> "9 or 14), in"
- WORLD-243 [x]: "4, 5, 7 and" -> "4, 5, 7, 9 and"; "7 and 9, then" -> "9 and 14, then"
- WORLD-244 [x]: "4, 5, 7 and" -> "4, 5, 7, 9 and"; "7 and 9, an" -> "9 and 14, an"
- WORLD-303 [x]: "4, 5, 7 or" -> "4, 5, 7, 9 or"; "7 or 9, and" -> "9 or 14, and"; "4, 5, 7 or" -> "4, 5, 7, 9 or"; "7 or 9, and" -> "9 or 14, and"; "4, 5, 7 or" -> "4, 5, 7, 9 or"; "7 or 9, and" -> "9 or 14, and"
- WORLD-305 [x]: "4, 5, 7 and" -> "4, 5, 7, 9 and"; "7 and 9, then" -> "9 and 14, then"
- WORLD-344 [x]: "4, 5, 7 and" -> "4, 5, 7, 9 and"; "7 and 9, an" -> "9 and 14, an"
- WORLD-345 [x]: "4, 5, 7 or" -> "4, 5, 7, 9 or"; "7 or 9 parameters" -> "9 or 14 parameters"
- WORLD-346 [x]: "4, 5, 7 or" -> "4, 5, 7, 9 or"; "7 or 9 parameters" -> "9 or 14 parameters"
- WORLD-374 [x]: "4, 5, 7 and" -> "4, 5, 7, 9 and"; "7 and 9, an" -> "9 and 14, an"
- WORLD-375 [x]: "4, 5, 7 or" -> "4, 5, 7, 9 or"; "7 or 9 parameters" -> "9 or 14 parameters"
- WORLD-376 [x]: "4, 5, 7 or" -> "4, 5, 7, 9 or"; "7 or 9 parameters" -> "9 or 14 parameters"
- WORLD-377 [x]: "4, 5, 7 or" -> "4, 5, 7, 9 or"; "7 or 9 parameters" -> "9 or 14 parameters"
- WORLD-409 [ ]: "than 5, 7 and" -> "than 5, 7, 9 and"; "7 and 9, an" -> "9 and 14, an"
- WORLD-410 [ ]: "version 5, 7 or" -> "version 5, 7, 9 or"; "7 or 9 have" -> "9 or 14 have"
- WORLD-411 [ ]: "version 5, 7 or" -> "version 5, 7, 9 or"; "7 or 9 have" -> "9 or 14 have"
- WORLD-412 [ ]: "version 5, 7 or" -> "version 5, 7, 9 or"; "7 or 9 whose" -> "9 or 14 whose"
- WORLD-085 [x]: "4, 5, 7 or" -> "4, 5, 7, 9 or"; "7 or 9), or" -> "9 or 14), or"
- WORLD-088 [x]: "4, 5, 7 or" -> "4, 5, 7, 9 or"; "7 or 9, and" -> "9 or 14, and"
- WORLD-091 [x]: "to 5, 7 and" -> "to 5, 7, 9 and"; "7 and 9 with" -> "9 and 14 with"
- WORLD-273 [x]: "4, 5, 7 or" -> "4, 5, 7, 9 or"; "7 or 9, the" -> "9 or 14, the"
- WORLD-276 [x]: "4, 5, 7 or" -> "4, 5, 7, 9 or"; "7 or 9, the" -> "9 or 14, the"
- WORLD-278 [x]: "4, 5, 7 and" -> "4, 5, 7, 9 and"; "7 and 9 has" -> "9 and 14 has"
- WORLD-279 [x]: "4, 5, 7 or" -> "4, 5, 7, 9 or"; "7 or 9 lacks" -> "9 or 14 lacks"
- WORLD-358 [x]: "4, 5, 7 or" -> "4, 5, 7, 9 or"; "7 or 9, the" -> "9 or 14, the"
- WORLD-359 [x]: "4, 5, 7 and" -> "4, 5, 7, 9 and"; "7 and 9 has" -> "9 and 14 has"
- WORLD-360 [x]: "4, 5, 7 or" -> "4, 5, 7, 9 or"; "7 or 9 lacks" -> "9 or 14 lacks"
- WORLD-361 [x]: "4, 5, 7 or" -> "4, 5, 7, 9 or"; "7 or 9 manifest" -> "9 or 14 manifest"
- WORLD-381 [x]: "4, 5, 7 or" -> "4, 5, 7, 9 or"; "7 or 9, the" -> "9 or 14, the"
- WORLD-382 [x]: "4, 5, 7 or" -> "4, 5, 7, 9 or"; "7 or 9, the" -> "9 or 14, the"
- WORLD-383 [x]: "4, 5, 7 and" -> "4, 5, 7, 9 and"; "7 and 9 has" -> "9 and 14 has"
- WORLD-384 [x]: "4, 5, 7 or" -> "4, 5, 7, 9 or"; "7 or 9 lacks" -> "9 or 14 lacks"
- WORLD-385 [x]: "4, 5, 7 or" -> "4, 5, 7, 9 or"; "7 or 9 manifest" -> "9 or 14 manifest"
- WORLD-423 [ ]: "is 5, 7 or" -> "is 5, 7, 9 or"; "7 or 9, the" -> "9 or 14, the"
- WORLD-424 [ ]: "is 5, 7 or" -> "is 5, 7, 9 or"; "7 or 9, the" -> "9 or 14, the"
- WORLD-425 [ ]: "of 5, 7 and" -> "of 5, 7, 9 and"; "7 and 9 has" -> "9 and 14 has"
- WORLD-426 [ ]: "is 5, 7 or" -> "is 5, 7, 9 or"; "7 or 9 lacks" -> "9 or 14 lacks"
- WORLD-427 [ ]: "version 5, 7 or" -> "version 5, 7, 9 or"; "7 or 9 has" -> "9 or 14 has"
- WORLD-429 [ ]: "is 5, 7 or" -> "is 5, 7, 9 or"; "7 or 9, and" -> "9 or 14, and"
- WORLD-280 [x]: "4, 5, 7 and" -> "4, 5, 7, 9 and"; "7 and 9 and" -> "9 and 14 and"
- WORLD-313 [x]: "4, 5, 7 and" -> "4, 5, 7, 9 and"; "7 and 9." -> "9 and 14."
- WORLD-325 [x]: "4, 5, 7 or" -> "4, 5, 7, 9 or"; "7 or 9, then" -> "9 or 14, then"
- WORLD-109 [x]: "is 5, 7 or" -> "is 5, 7, 9 or"; "7 or 9, W21" -> "9 or 14, W21"; "it is 7 or" -> "it is 7, 9 or"; "7 or 9, and" -> "9 or 14, and"; "it is 9, that" -> "it is 9 or 14, and W25 and W26 where it is 14, that"
- WORLD-113 [x]: "of 5, 7 and" -> "of 5, 7, 9 and"; "7 and 9, if" -> "9 and 14, if"
- WORLD-121 [x]: "of 5, 7 and" -> "of 5, 7, 9 and"; "7 and 9, if" -> "9 and 14, if"
- WORLD-128 [x]: "of 5, 7 and" -> "of 5, 7, 9 and"; "7 and 9, if," -> "9 and 14, if,"
- WORLD-223 [x]: "of 5, 7 and" -> "of 5, 7, 9 and"; "7 and 9, `world::check`" -> "9 and 14, `world::check`"
- WORLD-225 [x]: "of 5, 7 and" -> "of 5, 7, 9 and"; "7 and 9, when" -> "9 and 14, when"
- WORLD-281 [x]: "4, 5, 7 or" -> "4, 5, 7, 9 or"; "7 or 9 is" -> "9 or 14 is"
- WORLD-282 [x]: "4, 5, 7 or" -> "4, 5, 7, 9 or"; "7 or 9, the" -> "9 or 14, the"
- WORLD-283 [x]: "4, 5, 7 or" -> "4, 5, 7, 9 or"; "7 or 9, the" -> "9 or 14, the"
- WORLD-284 [x]: "4, 5, 7 or" -> "4, 5, 7, 9 or"; "7 or 9, a" -> "9 or 14, a"
- WORLD-285 [x]: "4, 5, 7 or" -> "4, 5, 7, 9 or"; "7 or 9, a" -> "9 or 14, a"
- WORLD-286 [x]: "4, 5, 7 and" -> "4, 5, 7, 9 and"; "7 and 9, `world::check`" -> "9 and 14, `world::check`"
- WORLD-388 [x]: "4, 5, 7 or" -> "4, 5, 7, 9 or"; "7 or 9, a" -> "9 or 14, a"
- WORLD-389 [x]: "4, 5, 7 and" -> "4, 5, 7, 9 and"; "7 and 9, where" -> "9 and 14, where"
- WORLD-437 [ ]: "is 5, 7 or" -> "is 5, 7, 9 or"; "7 or 9, if" -> "9 or 14, if"
- WORLD-438 [ ]: "is 5, 7 or" -> "is 5, 7, 9 or"; "7 or 9, if" -> "9 or 14, if"
- WORLD-439 [ ]: "of 5, 7 and" -> "of 5, 7, 9 and"; "7 and 9, `world::check`" -> "9 and 14, `world::check`"
- WORLD-312 [x]: "4, 5, 7 and" -> "4, 5, 7, 9 and"; "7 and 9, `world::check`" -> "9 and 14, `world::check`"
- WORLD-132 [x]: "4, 5, 7 and" -> "4, 5, 7, 9 and"; "7 and 9, or" -> "9 and 14, or"
- WORLD-150 [x]: "4, 5, 7 or" -> "4, 5, 7, 9 or"; "7 or 9, `payments`" -> "9 or 14, `payments`"
- WORLD-289 [x]: "4, 5, 7 or" -> "4, 5, 7, 9 or"; "7 or 9, `world::mutate`" -> "9 or 14, `world::mutate`"
- WORLD-445 [ ]: "version 5, 7 or" -> "version 5, 7, 9 or"; "7 or 9, `world::mutate`" -> "9 or 14, `world::mutate`"
- WORLD-364 [x]: "4, 5, 7 or" -> "4, 5, 7, 9 or"; "7 or 9 base" -> "9 or 14 base"
- WORLD-394 [x]: "4, 5, 7 or" -> "4, 5, 7, 9 or"; "7 or 9 base" -> "9 or 14 base"
- WORLD-447 [ ]: "version 5, 7 or" -> "version 5, 7, 9 or"; "7 or 9 base" -> "9 or 14 base"
- WORLD-191 [x]: "of 5, 7 and" -> "of 5, 7, 9 and"; "7 and 9 and" -> "9 and 14 and"
- WORLD-194 [x]: "4, 5, 7 or" -> "4, 5, 7, 9 or"; "7 or 9, `payments`" -> "9 or 14, `payments`"
- WORLD-469 [ ]: "version than 7 and" -> "version than 7, 9 and"; "7 and 9, an" -> "9 and 14, an"
- WORLD-470 [ ]: "rules version 7 or" -> "rules version 7, 9 or"; "7 or 9 have" -> "9 or 14 have"
- WORLD-471 [ ]: "rules version 7 or" -> "rules version 7, 9 or"; "7 or 9 have" -> "9 or 14 have"
- WORLD-472 [ ]: "rules version 7 or" -> "rules version 7, 9 or"; "7 or 9 whose" -> "9 or 14 whose"
- WORLD-503 [ ]: "version is 7 or" -> "version is 7, 9 or"; "7 or 9, the" -> "9 or 14, the"
- WORLD-504 [ ]: "version is 7 or" -> "version is 7, 9 or"; "7 or 9, the" -> "9 or 14, the"
- WORLD-507 [ ]: "`rules_version` is 7 or" -> "`rules_version` is 7, 9 or"; "7 or 9 lacks" -> "9 or 14 lacks"
- WORLD-508 [ ]: "rules version 7 or" -> "rules version 7, 9 or"; "7 or 9 has" -> "9 or 14 has"
- WORLD-510 [ ]: "version is 7 or" -> "version is 7, 9 or"; "7 or 9, and" -> "9 or 14, and"
- WORLD-517 [ ]: "version is 7 or" -> "version is 7, 9 or"; "7 or 9, `world::check`" -> "9 or 14, `world::check`"
- WORLD-518 [ ]: "version is 7 or" -> "version is 7, 9 or"; "7 or 9, `world::check`" -> "9 or 14, `world::check`"
- WORLD-519 [ ]: "version is 7 or" -> "version is 7, 9 or"; "7 or 9, if" -> "9 or 14, if"
- WORLD-520 [ ]: "version is 7 or" -> "version is 7, 9 or"; "7 or 9, if" -> "9 or 14, if"
- WORLD-524 [ ]: "rules version 7 or" -> "rules version 7, 9 or"; "7 or 9, `world::mutate`" -> "9 or 14, `world::mutate`"
- WORLD-526 [ ]: "rules version 7 or" -> "rules version 7, 9 or"; "7 or 9 base" -> "9 or 14 base"
- WORLD-527 [ ]: "rules version 7 or" -> "rules version 7, 9 or"; "7 or 9, `world::mutate`" -> "9 or 14, `world::mutate`"
- WORLD-554 [ ]: "version than 9, an" -> "version than 9 and 14, an"
- WORLD-555 [ ]: "version 9 have" -> "version 9 or 14 have"
- WORLD-556 [ ]: "version 9 in" -> "version 9 or 14 in"
- WORLD-557 [ ]: "If for" -> "Where the rules version is 9, if for"
- WORLD-567 [ ]: "is 9 or higher," -> "is 9 to 13,"; "9 or higher, the" -> "9 to 13, the"
- WORLD-585 [ ]: "version is 9, the" -> "version is 9 or 14, the"
- WORLD-587 [ ]: "version 9 has" -> "version 9 or 14 has"
- WORLD-588 [ ]: "`rules_version` is not 9" -> "`rules_version` is neither 9"; "not 9 has" -> "neither 9 nor 14 has"
- WORLD-589 [ ]: "is 9 lacks" -> "is 9 or 14 lacks"
- WORLD-590 [ ]: "version 9 has" -> "version 9 or 14 has"
- WORLD-591 [ ]: "version is 9, and" -> "version is 9 or 14, and"
- WORLD-597 [ ]: "version is 9, if" -> "version is 9 or 14, if"
- WORLD-599 [ ]: "version is not 9," -> "version is neither 9"; "is not 9, `world::check`" -> "is neither 9 nor 14, `world::check`"
- WORLD-602 [ ]: "rules version 9, `world::mutate`" -> "rules version 9 or 14, `world::mutate`"
- WORLD-605 [ ]: "version 9 base" -> "version 9 or 14 base"
