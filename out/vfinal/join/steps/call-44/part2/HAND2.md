# Hand sheet, Part 2 of call 44

Written from the requirement lines before a model played the case. Amounts are cents. Short ids stand for `NC-GYM-CARD-RULES-…`.

## BQ9. A refund in another merchant's name, sent by a third bank, and taken back

The candidate is the fresh reader's H5 (`19-READER.md`, question 4). I worked it again from the lines and did not take his figures.

**Run.** `R = 19`, `F = 1`; the page's defaults otherwise: one account, `N = 20`, four issuers, three acquirers (`Q = 3`).

**Banks.** Merchant 77: `1 + (77 mod 3) = 3`. Merchant 78: `1 + (78 mod 3) = 1`. Account 0 has issuer `1 + (0 mod 4) = 1`.

**Slots** (as BQ2, which has the same run): REFUND 15, LEDGER 3, PARTY 189 issuer 1, PARTY 193 acquirer 1, PARTY 194 acquirer 2, PARTY 195 acquirer 3. Day numbers: 1 January is 21,184, so 5 January is 21,188.

| When | Record | By the lines |
|---|---|---|
| 31 Dec 23:00 | `ACCOUNT_OPEN` account 0, limit 100,000, cycle day 15 | dropped |
| 1 Jan 10:10 | request 0, 30,000, merchant 77 through bank 3 | approved: emitted |
| 1 Jan 10:20 | `CLEARING` request 0, 30,000, part 0, `more` 0 | dropped. The next step posts 30,000: `APPROVAL.acquirer` becomes 3 (`ACQUIRER-030`); issuer 1 −30,000 (`ACQUIRER-034`); acquirer 3 +30,000 (`ACQUIRER-035`) |
| 5 Jan 10:10 | `REFUND` refund 0 of request 0, 30,000, in the name of merchant 78, through bank 2 | accepted whatever its merchant (`REFUND-016`): dropped. `wrong_bank` 1, since 2 is not `1 + (78 mod 3) = 1` (`ACQUIRER-028`), whatever merchant the approval has |
| 5 Jan 11:00 | state | The step credits it. LEDGER: 30,000 − 30,000 = **0**. Issuer 1: +30,000 (`ACQUIRER-036`), `position` −30,000 + 30,000 = **0**, `day_net` **30,000** (the days 1 to 4 January are closed, so `day_net` was 0). Acquirer of `REFUND.merchant` 78, bank 1 (`ACQUIRER-037`): `position` **−30,000**, `day_net` **−30,000**. Bank 2 only sent the record: `position` **0**, `day_net` **0**. Bank 3: `position` **30,000**, `day_net` **0** |
| 6 Jan 10:10 | `REFUND_TAKE_BACK` refund 0, 30,000, reason 2 | dropped |
| 6 Jan 11:00 | state | The step closes 5 January first: in every PARTY slot `last_net` takes `day_net`, `day_net` becomes 0, `last_day` 21,188 (`ACQUIRER-040`). Then the take-back: the amount equals the refund's, the reason is 2, `(S − 1) / DAY_NS` is 21,189, which is not above `credited_day + 1 = 21,189`, nothing was paid since, and the room is 100,000 − 30,000 = 70,000, not below 0 (`PAYOUT-100` to `-104`): accepted. No dispute, so nothing stays: LEDGER **30,000**; REFUND `state` **2**, `wrong_bank` still **1** (`ACQUIRER-043`). Issuer 1: −30,000 (`ACQUIRER-061`): `position` **−30,000**, `day_net` **−30,000**, `last_net` **30,000**. Acquirer of `REFUND.merchant`, bank 1 (`ACQUIRER-062`): +30,000: `position` **0**, `day_net` **30,000**, `last_net` **−30,000**, `last_day` **21,188**. Bank 2: `position` **0**. Bank 3: `position` **30,000**, `day_net` **0**, `last_net` **0** |

**The misreading it is there for** (the reader's P7: a take-back is booked to the bank of the purchase). With it the take-back adds 30,000 to bank 3 and not to bank 1: bank 3 `position` 60,000, bank 1 `position` −30,000. The sum over the PARTY slots is 0 either way (−30,000 + 0 + 30,000 against −30,000 − 30,000 + 60,000), so VQ5 does not see it; VQ3 does (`ACQUIRER-047`: the position of a bank is what was posted for it less its credited refunds, and a refund that was taken back is not credited).

In BQ2 the refund names the purchase's merchant, so both readings book the same bank there.

## Choice 5 of step 19 (a request through the wrong bank and the points of version 20), the reader's H14

Not worked again by hand here beyond the reader's statement; see the report for what was played.
