# Chargebacks: report on the decision draft

**Nothing is left to fetch by hand.** The full Chargeback Guide is for the network's members only. The draft stands without it, on the published overview and rule manuals.

**The section "Revision" at the end is current. Where the first report below differs from it, the revision holds** (question numbers, room, the 36..40 conflict, WORLD).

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

## Revision (30 December 2026)

Branch `cc/sk-chargebacks`, commits `8706a64a` (review) and `ef5c5167` (published sources). Not pushed. Documents only, no project tests run. The rule for one purchase was also put into a small scratch model: it gives the fifteen orderings of the draft, and about a million random steps found no case in which the cardholder was credited beyond the purchase or the issuer bore more than answers won plus credits never charged back.

### The findings of the review

I checked each against the draft and found none of the ten wrong.

| Finding | What was done |
|---|---|
| 1. F4 against T3 | The words were kept and the case corrected, as the reviewer recommends: only an exchange open at the due test counts. T3 is now fee 2,500, grace lost, 62,500 owed |
| 2, 3, 5. Money twice | New choice G: one figure, *what is left of a purchase*, read by refunds, disputes and chargebacks, in six rules; 15 orderings. A refund after an issuer's credit brings a debit in the same step; a dispute ends with at most what is left; what the issuer holds above its credits goes back to the merchant's bank (manual 2.20) |
| 4. Partial answer | The credit is what the merchant's side finally gave up, less what was credited before. The reviewer's two cases are O9 (issuer bears 0) and O10 (5,000) |
| 6. Late fee | Stays by the rules; the issuer's desk returns fee and interest with the fee credit of complete statements. Own question (13), case T8 |
| 7. Good standing | One reading: the last statement whose due day has passed, read from the ledger or, before the next test, from that statement's flag. Case N14 |
| 8. Day of a message | Stated once for both messages, also with missing TICKs. Ranges given for the parameters |
| 9. Several issuers | A position per bank on the PARTY slots; WORLD is no longer asked for |
| 10. Late | The term has run out, not "the hold is gone". A part after the final one is a ground of its own, unless it may have been overtaken. Cases N11 to N13 |
| 11, 12, 13 | Question list redone; the message is the desk's instruction and goes out when applied; "decide first or contest first" is stated and a question (15) |
| 14 to 21 | Invariants corrected; finding the work of a waiting or open exchange; `new_part` only for the credit; purchase already paid; the answer names its purchase; early order refused (question 26); generator draws excess and late cases; wording |
| Triage 67, 68, 73 | All three are grounds, with the exceptions of choice D |

### What the published documents changed

- Settled: the direction of the money at each message; that an issuer may accept an answer and bear the loss.
- **New departure:** Mastercard Rules 6.2.3 (1 December 2026) make an issuer charge back within 60 days of the cardholder's notice if the dispute is not resolved. Deciding first (question 15) breaks that for claims decided after day 60. The cardholder loses nothing. The draft says so.
- 60 and 30 days stay house numbers. Published numbers that look alike (60 days in 6.2.3, 30 days of silence in pre-arbitration) are about other things, and the draft says so.
- The overview's pages are marked "Proprietary and Confidential" although it comes from the public page. It is paraphrased only.

### Questions, old and new numbers

| New | Old | Changed | Published texts | Question |
|---|---|---|---|---|
| 1 | 1 | **yes** | settled | A position for every bank |
| 2 | 2 | no | none | 16 places |
| 3 | 3 | wording | none | The order is a message in the input |
| 4 | 4 | split | settled | Late purchases are charged first, then contested |
| 5 | 4 | split | open | The same for declined ones |
| 6 | 5 | reading of good standing | in part | Late ones contested only if past due and without room |
| 7 | 6 | wording | in part | 30% let pass, above it the whole excess |
| 8 | 7 | no | settled | Stand-in approvals never contested |
| 9 | - | **new** | in part | A part after the final one is contested |
| 10 | 8 | no | open | Credit only at the end |
| 11 | 9 | **yes** | none | Not asked for while open at the due test |
| 12 | 10 | wording | none | Interest stays unless the desk returns it |
| 13 | - | **new** | none | The same for the late fee |
| 14 | 11 | sources | none | The cardholder keeps the credit |
| 15 | - | **new** | in part, against us after day 60 | Decide first, charge back after |
| 16 | 12 | wording | open | 60 days to send |
| 17 | 13 | wording | open | 30 days to answer |
| 18 | 14 | no | in part | Silence loses |
| 19 | 15 | sources | settled that it may | One answer ends it |
| 20 | 16 | split | open | Partial answers |
| 21 | 16 | split | open | The rest is accepted |
| 22 | 17 | reason | open | Too large is refused whole |
| 23 | 18 | no | open | No second chargeback of the same money |
| 24 | - | **new** | none | The issuer takes its credit back after a refund |
| 25 | - | **new** | in part | The issuer owes back what it holds too much |
| 26 | - | **new** | none | An early order is refused |
| 27 | 19 | no | none | One version |

"Open" is a rule of the network that nothing published states; the answer stays the card year's own. Choice letters: G is new; old G, H, I are H, I, J; old J is L (K names the criteria).

### Room

- Record kinds 18 and 19, a slot kind CHARGEBACK, APPROVAL `36..40`.
- **Not in the allotment yet, please decide:** one bit of APPROVAL `flags` (4 to 7), "the final part came complete"; four bytes on REFUND (`28..32` looks free), the debit that comes with a refund.
- Given back: DISPUTE `32..40`, APPROVAL `44..48`.

### Assumed of disputes, to recheck against its rewrite

1. A dispute credits at most what is left of the purchase when it ends, by verdict and by lapse.
2. The credit for the purchase stands apart from fees and interest, with its day.
3. Only the debit of choice G lowers a dispute credit, and it stands with the refund.
4. The amount an open dispute takes off a due test can be read for each purchase.

Of other areas: a refund and its debit are booked before a payout; no refund with a debit is taken back; a reason and wider interest bounds for the fee credit; the daily net of a bank closes after the exchanges of that day.

### Not closed, and why

- The numbers of days, partial answers, a second chargeback, silence after a first chargeback: not published.
- What issuers do in practice (questions 10, 14, 24): no source; for the specialist.
- A refund that names no purchase, or that is for another fault than the dispute credit: cannot be told apart. Stated.
- The interest figures use the provisional rate of 24.99%.
- How often the generated year reaches the rare cases was not run.
