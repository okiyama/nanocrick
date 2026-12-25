# Citation audit: everything that is not Regulation Z, the source registry, and the five decision drafts

Lane `cite-other`. Heads read: card-year `71529fc`, m-a6 `cea9fd6`, sk-stand-in `dd6f89d`, sk-approval-life `2720869`, sk-interest `1e54d33`, sk-disputes `30001c7`, sk-mid-year-rule `48ce52e`. Nothing in the repository was changed.

**How sources were read.** Regulation Z, Supplement I and the court order were read as text. The Mastercard manual, ISO and EMVCo pages refuse direct download here (403), so they were read through WebFetch, whose answers are a small model's summary of the page. Rule numbers and figures below for Mastercard therefore need one look at the PDF itself before a requirement quotes them. The 60-minute, 7-day and 30-day figures match the paraphrase the handoff folder made of the same edition (`sources/mastercard-rules.md`), which was also made through a summarising reader. The first download attempts sent a browser User-Agent; the refusals were not worked around beyond using WebFetch.

**Scope decision.** Regulation Z citations inside the five drafts were checked too, because rules are being written from them tonight. In rules versions 1 to 3 they were left to the other auditors, except the late-fee amounts, which depend on the vacatur.

## Verdicts

| Location | Cited clause | Verdict | Reasoning |
|---|---|---|---|
| registry 8.1, ATICA | ISO 20022 catalogue page | SAYS IT | cain.001 to 006 are V05 and the rest V03 to V05, as stated. Read through WebFetch; direct curl gets 403 |
| registry 8.1, MCC | ISO 18245 | SAYS LESS | Exists; the current edition is 2 (2023-02), replacing 2003. The registry says "edition not checked" and links only the iso.org home page. Entry: https://www.iso.org/standard/79450.html. The codes' meanings were not checked |
| registry 8.1, tokenisation | EMVCo Technical Framework 2.4 | SAYS IT | Current version 2.4, 9 July 2026 (https://www.emvco.com/?p=10888). Specification itself not read |
| registry 8.1, chip | EMV Books 1 to 4, 4.4 | SAYS IT | All four listed as 4.4, 27 October 2022 (EMVCo listing page 17 on the day read). Specification not read |
| registry 8.1, 3-D Secure | EMVCo 2.3.1.1 | SAYS IT | https://www.emvco.com/?p=90401, article of 19 May 2023. Specification not read |
| registry 8.1, EMVCo link | https://www.emvco.com/specifications/ | NOT FOUND | Redirects to a document search that returned no entry for any of the three titles. Use the item pages above |
| registry 8.1, Payment Request | W3C TR page | SAYS LESS | Opens without difficulty: Candidate Recommendation Draft of 17 November 2026. The registry gives no date and the link is to a moving "latest"; use https://www.w3.org/TR/2026/CRD-payment-request-20261117/ |
| registry 8.1, Mastercard TPR | edition 9 June 2026 | SAYS IT | Title and edition right. The grade "reported, not opened" is now out of date: the text is readable at the registered link through WebFetch |
| registry 8.1, Regulation Z | eCFR issue 2026-12-22 | SAYS IT | Issue exists and is the latest |
| registry 8.2, 14 SHA-256 values | eCFR XML | SAYS IT | All 14 re-downloaded and equal. "Opened and verified" is believable |
| registry 8.1, vacatur order | 4:24-cv-00213-P, doc. 150 | SAYS IT | Order and Final Judgment, 15 April 2025, vacates 89 FR 19128. Read in the copy hosted by Orrick |
| registry 8.1, order's SHA-256 | fb568908... | COULD NOT OPEN | The registry gives no URL. Run notes name CourtListener, which answers 403 here. Orrick's copy hashes to 049c561b..., so the value is unconfirmed |
| registry note under 8.2 | 1026.52(b)(1)(ii) | SAYS IT | The current text still prints $8, and $32 and $43 for other penalty fees |
| rules v1-v3, 3.x record kinds 2 and 4 | cain.001, cain.003 names | SAYS IT | AuthorisationInitiationV05 and FinancialInitiationV05 are the names. That cain.003 can carry a clearing notice rests on a secondary site only |
| rules v1-v3, WIRE-034/042/094 | CRC-32/ISO-HDLC | SAYS IT | Check value CBF43926 recomputed with zlib |
| world, SplitMix64 | first output for seed 0 | SAYS IT | E220A8397B1DCDAF recomputed |
| intake-and-settlement, closing section | Mastercard 2.11.2 | SAYS IT | 60 minutes, counted from matching the reversal to the authorization |
| rules v3, 13, the late fee amounts | 89 FR 19128; eCFR 2024-05-01; comment 52(b)(1)(ii)-2.i.J | SAYS IT | $30 and $41, through 13 May 2024. SHA-256 of the 2024 XML reproduced |
| rules v3, 13, "no text states the amounts in force" | CFPB notices 90 FR 57890 and 91 FR 80837 | SAYS IT | Both annual threshold notices were searched: neither mentions 1026.52 or penalty fees |
| stand-in 1, "No text that could be opened governs stand-in" | Mastercard 2.2.2, 2.3 | SAYS OTHERWISE | Both rules are in the public manual: late answer goes to Stand-In, the issuer is liable, limits have floors |
| stand-in 1, network rules graded not opened | registry 8.1 | SAYS IT | Quotes the registry correctly; the registry is what is out of date |
| stand-in 6.1, "remain unopened" | Mastercard 2.2.2, 2.3 | SAYS OTHERWISE | The question to Julian rests on the same false premise |
| approval-life 1, hotel | comment 55(b)(3)-4.iii | SAYS IT | $1,000 held, $1,100 charged |
| approval-life 1, fuel | comment 56(b)(2)-1.ii | SAYS IT | $1 hold, $50 purchase, heading as quoted |
| approval-life 1, "network rules could not be opened" | Mastercard 2.5 to 2.11 | SAYS OTHERWISE | Lifetimes, extension, parts and reversals are all in the public manual |
| approval-life 3.1 B, 60 days | 1026.13(b)(1) | SAYS IT | From sending of the first statement that reflects the error |
| approval-life 3.4 A | 1026.7(b)(2) | SAYS IT | Each transaction is identified |
| approval-life 4, V+1, "a posted part renews the term" | Mastercard 2.8, 2.9, 2.10.1.1 | SAYS OTHERWISE | The period runs from approval. Only an additional preauthorization extends it; a partial presentment does not |
| approval-life 6.5, refunds | 1026.12(e)(2) | SAYS IT | 3 business days from receipt of the credit statement |
| interest, context: grace | 1026.5(b)(2)(ii)(B)(1); comment 54(a)(1)-1 | SAYS IT | Optional, conditions allowed, 21 days |
| interest, context: loss of grace | 1026.54(a)(1)(i), (ii) | SAYS IT | - |
| interest, context: two-cycle method | comment 54(a)(1)-4 | SAYS IT | - |
| interest, context: day of receipt | 1026.10(a) | SAYS IT | - |
| interest, context: allocation | 1026.53(a) | SAYS IT | - |
| interest, context: rate rises | 1026.55(a), (b)(3)(iii) | SAYS IT | - |
| interest, context: statement contents | 1026.7(b)(4), (5), (6)(ii), (8) | SAYS IT | - |
| interest, context: interest on interest | comment 14(a)-4 | SAYS IT | - |
| interest Q1, posting day | comment 7(b)(5)-5 | SAYS IT | Mentions the practice as an example |
| interest Q1, sum of daily balances | comment 7(b)(5)-4.i.C | SAYS IT | - |
| interest Q1, name of the method | comment 7(b)(5)-7 | SAYS IT | - |
| interest Q1, "would owe a sentence of explanation" | 1026.60(g) | SAYS OTHERWISE | 60(g), which the draft had not opened, says variations in payment allocation and grace period do not make a separate method. The name probably suffices |
| interest Q2, worked example | comment 54(a)(1)-6.i | SAYS IT | $100 for 30 days, $150 for 21; 615,000 cent-days recomputed |
| interest Q2, new purchases in a charged cycle | comment 54(a)(1)-2.ii.A | SAYS IT | - |
| interest Q3, leap year | comment 14(a)-6 | SAYS IT | - |
| interest Q4, year to date | comment 7(b)(6)-3.i | SAYS IT | - |
| interest Q4, equal rates as one balance | comment 53-4 | SAYS IT | - |
| interest Q4, fee bears the purchase rate | comment 7(b)(4)-4 | SAYS IT | - |
| interest, minimum payment warning | 1026.7(b)(12)(ii) | SAYS IT | $39.45 recomputed |
| interest, given up | 1026.54(b) | SAYS IT | - |
| disputes, 13(a) | 1026.13(a) | SAYS IT | Seven kinds; (1) and (3) as described |
| disputes, 13(b)(1) | 1026.13(b)(1) | SAYS IT | - |
| disputes, 13(c)(1) | 1026.13(c)(1) | SAYS IT | - |
| disputes, 13(c)(2) | 1026.13(c)(2); comment 13(c)(2)-1 | SAYS IT | All six dates of the Q2 table, and "seven months, one day", recomputed |
| disputes, finality | comment 13(c)(2)-2 | SAYS LESS | The credit owed includes related finance or other charges; the draft leaves those for later although version 3 already has a late fee |
| disputes, 13(d)(1), (2) | 1026.13(d)(1), (2) | SAYS IT | - |
| disputes, 13(d)(3), (4) | 1026.13(d)(3), (4) | SAYS IT | - |
| disputes, 13(e), (f), (g) | 1026.13(e) to (g) | SAYS IT | - |
| disputes, 13(h) | 1026.13(h) | SAYS IT | - |
| disputes, liability | 1026.12(b)(1)(ii); comments 12(b)(2)-1, 12(b)(3)-3 | SAYS LESS | The limit is the lesser of $50 and what was obtained before notice. No effect while the house imposes none |
| disputes, 12(c) | 1026.12(c)(3) | SAYS LESS | Also needs a good-faith attempt with the merchant, and the $50 and place limits have exceptions. Not modelled |
| disputes, provisional credit; no investigation | comments 13(c)-1, 13(c)-2 | SAYS IT | - |
| disputes, follow-ups | comments 13(d)(1)-3, 13(g)(2)-1, 53-3 | SAYS IT | - |
| disputes, "No document of a card network could be opened" | Mastercard TPR 2.7, 2.8 | SAYS OTHERWISE | The rules manual opens. For chargebacks proper only a 2018 edition of the Chargeback Guide opened, so the decision to leave the network out still stands |
| mid-year-rule | none | - | Cites no outside source |

## MISSING

1. **Disputes and the late fee (needed tonight).** The disputes draft calls itself version 3 and leaves charges to "whichever area lands second". Version 3 on `cc/m-a6` is already the late fee. So these bear on the first disputes slice:
   - an upheld or lapsed dispute must also credit the related late fee: 1026.13(e)(1), comment 13(c)(2)-2;
   - no late fee may follow from withholding a disputed amount, even if the dispute is later denied: comments 13(d)(1)-3, 13(g)(1)-1;
   - the fee's cap (1026.52(b)(2)(i)) needs a stated minimum: the reduced one of Q3 A, or the one printed on the statement.
2. **Lifetime by kind of authorization.** Mastercard 2.5.1, 2.7, 2.8: 30 calendar days from approval for an estimate (preauthorization), 7 for a final amount. The draft has one term, 7 days, for all. Its default equals the published figure for final authorizations and can cite it.
3. **Release deadline.** 2.8: the hold must be released at the latest when the period ends, counted from the approval date. The draft counts from the settlement step that confirms and expires at a day's close. If days are counted as calendar days, ordinary cases just meet it; an `AUTH_RECORD` that arrives after the next midnight does not. If counted as 168 hours, most cases exceed it, by up to a day.
4. **Extension.** 2.9: a further preauthorization extends the period, with or without a higher amount. The draft lists its absence as given up, without the source.
5. **Reversal timing.** 2.11.1: the merchant reverses within 24 hours of a cancellation or a lower final amount, with exceptions (automated fuel, contactless transit). Useful to the generator for `V + 1`.
6. **Release after a reversal.** 2.11.2: 60 minutes from matching. The default settlement period of 3,600 s meets it; the permitted range goes up to 86,400 s, which does not.
7. **Final amount.** 2.7: for a final authorization the presented amount equals the authorized amount. The approval drafts have no such distinction.
8. **Stand-in.** 2.2.2: the issuer is liable for every stand-in approval (this supports the draft's outcome for a lost advice); an issuer's limits may not go below the network's defaults; card verification checks still run. None is mentioned.
9. **Interest.** 1026.5(b)(2)(ii)(B)(1)(ii): grace is not lost if a qualifying payment arrives within 21 days after delivery. The due-day rule satisfies it for on-time cuts; a late cut should be a stated case.

## Mislabelled

**Called a house rule, though a public source addresses it.** The card year's network is fictional, so it may still choose otherwise, but not on the ground that no source exists.

| Item | Source |
|---|---|
| approval-life: seven-day life of a hold | Mastercard 2.7, 2.8 (final authorization) |
| approval-life: explicit last part of a split clearing | 2.10.1.1 (codes 1403 and 1404) |
| HR-11, one final presentment per approval | 2.10.1.1 allows several |
| HR-10, a clearing above the approval is posted and flagged | 2.7 requires equality for final authorizations; what the issuer does otherwise was not found |
| stand-in: a late answer sends the request to stand-in; the issuer bears the result | 2.3, 2.2.2 |

**Rightly a house rule.** The stand-in timer: rule 2.3 points to a table in Appendix E, but Appendix E of the public edition holds cardholder-verification and transit limits, and no timer table was found. The $200, $500 and five-approval limits: the public floors found for the United States are for Debit Mastercard, and none are given for credit. The late-fee defaults.

**Sourced but really a house rule.** None found. The merchant category table is correctly called the card year's own in `world-design.md`; the registry's "Used by" cell suggests more than that.

## Registry changes to make

1. Mastercard: regrade to a wording that fits, such as "opened through a summarising reader", for rules 2.2.2, 2.3, 2.5 to 2.11.
2. W3C: give the dated version; it can be opened and verified by whoever uses it.
3. ISO 18245: edition 2, 2023, with its own link. EMVCo: item links instead of the search page.
4. Court order: add a URL and check the hash against it.
5. Add 1026.14 and 1026.60, which the interest draft needs, and 1026.52 as of 2024-05-01, which version 3 uses. SHA-256 for the issue of 2026-12-22:
   - 1026.14: `616d2daa460f6ac9a9a10e3740d5dd210b432f744d3dc08f4e6bb68c6f0869da`
   - 1026.60: `acfddaef19631cfe6ac3e7caad91ec5bb285111f1cca106e8290556920fc953c`

## Could not open

- The registered copy of the court order (CourtListener, 403).
- A current Mastercard Chargeback Guide: the mastercard.us link served the edition of 13 December 2018, the mastercard.com path failed.
- The Visa Core Rules: the public page opened, but no document link was found on it.
- The texts of ISO 18245, the ISO 20022 message definition report and the EMVCo specifications: only their listings were read.
- Not read in the Mastercard manual: chapter 3 (late presentment, 3.15) and U.S. changes to 2.7, 2.8 and 2.12.

## Reproduce

`curl --compressed "https://www.ecfr.gov/api/versioner/v1/full/2026-12-22/title-12.xml?part=1026&section=1026.13"` piped to `sha256sum`; appendices with `appendix=Supplement%20I%20to%20Part%201026`. Mastercard rules lie at characters 100000 to 400000 of the WebFetch text of the registered link. Downloads are in `/home/claude/nc/scratch/cite-other/`.
