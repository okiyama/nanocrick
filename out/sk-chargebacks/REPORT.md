# Chargebacks: report on the decision draft

**To save by hand in a browser: Mastercard, "Chargeback Guide", current edition (PDF).** Look for it on the rules page, https://www.mastercard.com/us/en/business/support/rules.html . The file is probably https://www.mastercard.com/content/dam/mccom/shared/business/support/rules-pdfs/chargeback-guide.pdf ; that address is a guess by analogy with the manual's and is not confirmed. Save it outside every repository, beside the manual, and make a text version. **Until it is read, no time frame and no reason-code condition in the draft is the network's.** Questions 4 to 7 and 12 to 17 should be asked again with it open.

**No engine change is needed.** One option (C3, the pipeline writes the chargeback itself) would need record emission. It is not recommended now, but it would be the stronger proof.

**Two things for the coordinator**
1. **APPROVAL `36..40` is asked for twice**: here (4 bytes, late amount not honoured) and by `authorization-kinds.md` (`added_amount`; read as an uncommitted file in that worktree). Those are the last bytes no area holds. Without them a weaker form of choice D works with no byte.
2. WORLD `32..64`: 8 bytes are asked for here. Acquirers, if they come with the front of the path, want the same place.

Draft: `docs/intent/gym/card-year/decisions/chargebacks.md`, branch `cc/sk-chargebacks`. Nothing pushed. No tests were run (documents only).

## Questions

| # | Question, in short | Recommended | Weakest point |
|---|---|---|---|
| 1 | One total against the network, no account per merchant's bank | yes | front of the path may bring acquirers first |
| 2 | 16 places per account; one beyond the last is rejected at the issuer's cost | yes | house number |
| 3 | The chargeback is a message in the input, not raised by the books | yes | does not prove that the issuer sends one for every credit |
| 4 | Purchases without a valid approval are still posted in full first | yes | source covers late claims only |
| 5 | Late claims are contested only if past due **and** without room | yes | our reading of 3.15.1 |
| 6 | Up to 30% above the approval is left alone (tips) | yes | the rule covers only some kinds of purchase |
| 7 | Stand-in approvals are never contested once known | yes | none; rule 2.2.2 |
| 8 | Without a complaint, the cardholder is credited only when the exchange ends for the issuer | yes | **house rule; practice unknown** |
| 9 | Meanwhile nothing is asked for the contested amount | yes | house rule; lenient in case T3 |
| 10 | Interest charged before the credit stays | yes | house rule |
| 11 | The merchant wins a dispute: the cardholder keeps the credit | yes | taking it back in time is lawful and, we believe, common |
| 12 | 60 days to send | yes, provisional | **no source** |
| 13 | 30 days to answer | yes, provisional | **no source** |
| 14 | Silence means the merchant's side loses | yes | house rule |
| 15 | One answer ends it; no arbitration | yes | the network goes on |
| 16 | Partial answers are allowed | yes | not read |
| 17 | Too large a chargeback is refused whole | yes | house rule |
| 18 | Money taken again cannot be contested a second time | yes | house rule |
| 19 | One version for both kinds | yes | can be cut at choice J |

## Needs, and what was found free

| Need | Found free |
|---|---|
| Rules version | 19 as planned |
| 2 record kinds | from about 13 up, if refunds, tokens and kinds of authorization take 11 to 13; not certain |
| Slot kind CHARGEBACK, `K` per account | changes `slot_count`: no change into it in mid-year |
| Parameters `K`, `SEND_DAYS`, `ANSWER_DAYS`, `TIP_PERCENT` | - |
| WORLD, 8 bytes | `32..64`, held for positions |
| APPROVAL, 4 bytes | `36..40`, contested |
| DISPUTE, the day of the credit | `50..52`, as the disputes text suggests |
| Response codes, `legs` or `flags` bits; AUTH, LEDGER, STATEMENT | none needed |
| Given back | DISPUTE `32..40` |

Not checked: the drafts for credit balance, second rate, completed stand-in, entry limits and the statement did not exist when this was written.

## How each source was read

| Source | State |
|---|---|
| Chargeback Guide | **not opened.** The task allowed one try. I sent three requests in one go (the rules page and two guessed file addresses), with curl's own client name; all three got HTTP 403. I stopped there |
| Transaction Processing Rules, 9 June 2026 | searched in full for "chargeback"; the rules the draft cites read as text; the other places in the list below seen in their own lines only |
| 12 CFR 1026.12, 1026.13; comments 12(b), 12(c), 13 | eCFR issue 2026-12-22, read as text. SHA-256 of all three files equals the registry's (`card-year-design.md` §8.2) |
| Drafts and texts of other branches | read with `git show`; the disputes text is provisional and will be reworked |

## Rested on and not verified

- That issuers often take a provisional credit back when the merchant wins (question 11). Belief, marked as such in the draft.
- That "good standing" can be read as "last minimum not missed".
- That late presentment and the expired protection period are one right. The manual uses both names.
- All generator rates, and 60 and 30 days.
- That bytes free by the plans stay free: refunds, interest, disputes and kinds of authorization are not settled.
- The worked cases of choices D and F were checked with a short script; those of E and G by hand.

## Needs of neighbours that are not in their drafts

- Disputes: the day of the credit; the purchase credit kept apart from related fees; the debit when a merchant's refund follows the issuer's credit.
- Stand-in: `NO_APPROVAL` stays when the network's report comes later, so the flag alone gives no right to a chargeback.
- Kinds of authorization: the 30-day term. Until then a hotel's claim on day 10 counts as late, although the manual protects it.

## Where the manual has "chargeback"

Page numbers are the manual's own. The table of contents is left out.

| Rule | Page | What it is about |
|---|---|---|
| 2.8 | 54, 55 | 4808 protection period |
| 2.9 | 55 to 57 | renewing the period |
| 2.10 (title), 2.10.1.1 | 57, 58 | parts: authorization-related or late presentment chargeback |
| 2.13.1 | 65 | authorized refund: five days |
| 2.18, 2.18.2 | 68, 69 | processes; the guide has the procedure; good faith |
| 2.19 | 69 | expiration date in chargeback records |
| 2.8, regional | 80, 92, 100 | Asia/Pacific; Europe; Latin America and the Caribbean |
| 2.1, regional | 85 | fraud-related |
| 2.5.2 and 2.9, United States | 111, 113 | Maestro without the card present |
| 3.3.1 | 122 | a voice code is no remedy |
| 3.4 | 126 | mobile terminals |
| 3.15 | 141 | Credit Not Processed, 15 days |
| 3.15.1 | 141 | Expired Chargeback Protection Period |
| 3.2 and 3.3.2, regional | 144, 146 | liability shift; renewing the period, Maestro |
| 3.15.1, regional | 150 | presentment days |
| 4.1, 4.2 | 157, 158 | hybrid terminals; offline on board |
| 4.5.1, 4.5.3 | 160, 174, 181 | transit |
| 4.10.1 | 170, 194 | fuel |
| 4.4, regional | 188 | contactless Maestro |
| 5.1.2 | 202 | 4841; static AAV |
| 5.4.1, 5.4.1.1 | 208, 209 | monitoring programmes |
| 5.5, 5.5.1.1 | 211, 212 | installments |
| 5.1.4 and 5.1.1, regional | 239, 242 | Maestro online, liability |
| 7.6; 7.3.1, regional | 279, 294 | terminals |
| Appendix B, compliance zones | 306, 307 | entries for 2.8 and 2.19 |
| Appendix D, CAT terminals | 338 to 346 | the four messages; rights by terminal level |
| Appendix F, digital goods and lodging | 350, 351 | purchase controls; no-show |

The rule numbers were found by taking the nearest heading above each line. For the regional entries of chapters 3 to 7 that was not checked further.
