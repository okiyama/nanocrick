# Rules version 7 (reversal, and clearing in parts): what is settled

Sources of the rulings: `out/rulings/RULINGS-LIST.md` items 2.1 (L1 to L5), 2.6 and 5, accepted by Julian on 28 December 2026; the selection in `docs/intent/gym/card-year/decisions/approval-life.md`; and Julian's six answers of 30 December 2026, given after the manual's own text was read. "Working" marks a reading by the coordinator that Julian has not seen.

## The source, read as text on 30 December 2026

Transaction Processing Rules, edition of 9 June 2026, the PDF Julian saved (sha256 `bba82793625e3e41747beca388ff5e7260c55571000c685f98ea9faa15e910fa`); text copy at `/home/julian/Projects/mc-tpr-2026-06-09.txt` (outside every repository; not to be committed). Read by the coordinator: rules 2.5, 2.5.1, 2.7, 2.8, 2.9, 2.10.1.1, 2.11 to 2.11.4 (printed pages 50 to 62), and the additions for the United States at the end of chapter 2. What the words say:

- **2.8.** A period of 30 calendar days for a preauthorization and of seven for a final authorization (five for a refund), each "from the authorization approval date". The issuer must release a hold after the period has ended "at the latest". The approved amount of an authorization whose period has ended "is deemed to be zero".
- **2.7.** A final authorization is presented for clearing within seven calendar days of the approval date, and the presented amount must equal the authorized amount.
- **2.9.** To extend the period of an approved preauthorization, a merchant may submit an additional preauthorization for the same transaction: for a zero amount it extends the period only; for a higher amount it also raises the total authorized amount by that amount. If the period has already ended, the new request must be for the full amount. No other way to extend a period is named anywhere in 2.5 to 2.12.
- **2.10.1.1.** An acquirer may link several presentments with partial amounts to one approved authorization (a preauthorization or a final authorization). Each is marked 1403 (partial amount, more may follow) or 1404 (partial amount, final: the authorization is closed, "no subsequent clearing messages may be submitted"). On 1403 the issuer is advised to release the hold by the amount cleared; on 1404 to release what is unused. If the last presentment sent is a 1403 and the total is not fully cleared, the acquirer or merchant must send a reversal so that the issuer may release the rest. All such messages "must be presented within the applicable clearing time frame", with a reference to rule 2.8. Nothing says that a part restarts or extends the period.
- **2.11.** A reversal reduces the originally approved amount. A full reversal cancels the authorization; a partial reversal carries the replacement amount (what remains), which is less than the approved amount. Each of several partial reversals before clearing refers to the original authorization. A merchant sends the reversal within 24 hours of a cancellation or of finalizing at a lower amount (not needed when the presentment follows within 24 hours). **2.11.2:** the issuer releases the hold in the amount named within 60 minutes of matching the reversal. Nothing says that a reversal restarts or extends the period. Reversals are spoken of before clearing only; a refund is a transaction of its own.
- The additions for the United States change none of this for credit cards (they concern Debit Mastercard, Maestro and a micropayment scheme).

So the inference of the provisional text ("a part does not restart the period") is now supported by the words of 2.10.1.1 and 2.9 taken together, though no single sentence states it.

## Corrections to the reading above (30 December, later)

The text author read the manual independently (`text/NOTES.md`) and differs from the summary above in these places. The coordinator read the passages again; the author is right in each. None changes one of the six answers below.

- **The duty to reverse after a last non-final part** (2.10.1.1, item 1) is written for a *preauthorized* transaction only. The summary above left the condition out.
- **"Reversals are spoken of before clearing only" is too strong.** That same duty is a reversal sent after parts were cleared, to release what is left of the hold. What holds: a reversal releases a hold and returns no posted money; money back is a refund transaction.
- **The time frame for parts** refers to rule 3.15.1 as well as to 2.8. Rule 3.15.1: a purchase is presented no later than 30 calendar days after the *latest* authorization approval date for a preauthorization, seven after the approval date for any other authorization; and an issuer must accept a transaction submitted beyond the time frame if the account is in good standing or the transaction can otherwise be honoured and posted. The last sentence is direct support for answer 5 and for L4 (a late clearing is posted, flagged).
- **A further exception to "nothing else extends a period":** a footnote to 2.8 says the period of a preauthorization for an installment arrangement financed by the acquirer or merchant is not limited in time. The card year has no installments.
- Rule 2.7 (the presented amount of a final authorization equals the authorized amount) stands beside 2.10.1.1 (parts also of a final authorization); the manual states no rule for the sum of the parts.
- The release of a hold on a part is "advised" in 2.10.1.1, while 2.8 and 2.11.2 say "must".
- Code 1403 reads "partial amount, multi-clearing"; "more may follow" is a gloss of this page.

## Ruled by Julian, 30 December 2026 (each on the coordinator's recommendation)

1. **No renewal.** Neither a posted part nor a partial reversal renews the term of what is still held. The term runs once.
2. **One term.** Version 7 keeps the single term `HOLD_DAYS` (default 7) for every approval. No mark "estimate or final" on a request, no second term of 30 days. The manual has two; this is a stated departure. (Possible later area.)
3. **No extension.** The additional preauthorization of rule 2.9 is left out and named as given up. (Possible later area: it is the only thing in the manual that renews a term.)
4. **A reversal record carries the total reversed so far**, not the amount that remains as in the manual. A repeated or reordered reversal then does no harm, and zero is never ambiguous. Stated departure.
5. **A part after the final part is posted in full and flagged `AFTER_END`**, not refused, as a clearing after the expiry is (L4). The manual says none may be submitted; a claim is never lost.
6. **The start of the term stays as version 4 built it**: from the settlement step that confirms the approval, ending at the first step that closes a day at or after its end. The manual counts calendar days from the approval date. Stated house rule; changing it would move version 4's recorded digests.

Also ruled earlier and binding here: L1 a run never forgets an approval (so `N` is bounded: 2,047 approvals per account at most, the set `year` takes 1,024); L4 a clearing after the expiry is posted in full and flagged; L5 merchant refunds are an area of their own, before disputes; a step that posts several parts of one approval counts one purchase; an approval has at most 32 parts. Numbers (5): rules version 7; record kind 8 is `REVERSAL` (6 is `LIMIT_SET`, 7 is `ADVICE`); APPROVAL `legs` bits 3, 4 and 5 (2 is stand-in's). The conditions of 2.1: the manual is read in its own text (done, above); the version takes a record kind and `legs` bits of its own; its worked examples are worked by hand from the text of its rules.

## Julian, 30 December (spoken)

"I agree with each of your recommendations on those 6 questions." "I think we're good to keep going off of your recommendations. Just make sure they are all noted so that once we have VFinal completed, I can go through with someone that knows more about the mechanics of all this than I do." The register is `out/DECISIONS-FOR-REVIEW.md`.

## Working (coordinator's readings)

- The text is written in two steps. **Step A, now:** on `cc/v5` at `c73a4fde`, as if version 7 followed version 5 directly: the area's own design, specs, examples, decision page and models, complete. **Step B, when version 6's text is accepted:** the branch is brought onto it, the pair "stand-in and parts" is written (an approval the network gave and the issuer never heard of, cleared in parts or reversed), and the lines that version 6 bounded are bounded again. Step A therefore keeps its changes to the shared leaf files (rules, engine, world, proof specs and designs) as few and as listed as it can.
- The generated world has merchants of both kinds: those who end a split clearing properly (a final part, or a reversal of the rest) and those who leave the rest to expire.
- The 60 minutes of rule 2.11.2 are met where the settlement period is at most 3,600 seconds, and the text says so and no more.
- The mid-year change of version stays 4 to 5. Version 7 is a version for a whole run.
- Break numbers follow `BREAKS.md` on the branch; the coordinator renumbers at merges.
