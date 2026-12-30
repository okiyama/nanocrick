# Statement completeness, fee waiver and reversal: report on the decision draft

30 December 2026. Branch `cc/sk-statement`, one commit `4b8c8551`, base `c73a4fde`, not pushed. One new file, `docs/intent/gym/card-year/decisions/statement-completeness.md`. Documents only: no Rust, no requirement line, no model.

**No engine change** (`crates/**`, `conformance/**`), judged from `engine-design.md`, not from code.

## What it recommends

- A page per statement, printed only from this version on. The line of versions 1 to 5 and its golden texts do not move. The page is made from the exported table and needs no STATEMENT byte.
- Each payment gets a slot of its own, so the statement can list it with its day. A payment overtaken by any number is then credited.
- The repayment warning and estimates are computed when the page is written. Two are worked in the draft.
- One new record from the issuer gives back a late fee: as a waiver, or as a correction where late crediting caused it. Stream position stays the moment of receipt; a payment's stamp never moves money.
- Default fees stay $30 and $41, without a claim that they are today's limits.

## Questions

Cases and options are in the draft; the letters name its choices.

| # | Question | Recommended | Reversing later |
|---|---|---|---|
| 1 | Page of its own, only from this version (A)? | Yes | cheap |
| 2 | Sellers by number, no name or place, for good (B)? | Yes, a departure | cheap for invented names, expensive for real ones |
| 3 | A numbered slot per payment, none credited beyond the last (C)? | Yes | expensive |
| 4 | Warning and repayment estimates (D)? | Yes | cheap |
| 5 | Billing-error address left out for good? | Yes, a departure | cheap |
| 6 | Counselling telephone number left out for good? | Yes, a departure | cheap |
| 7 | Oracle writes the pages too (M)? | Yes | cheap to drop |
| 8 | Position stays receipt, whatever the stamp says (E)? | Yes | expensive |
| 9 | Late-crediting fee goes back only on the issuer's correction (E)? | Yes | moderate |
| 10 | Correction may give back stated, bounded interest (E)? | Yes | moderate |
| 11 | Issuer can waive a fee (F)? | Yes | cheap |
| 12 | Always the whole fee (H)? | Yes | moderate |
| 13 | A fee credit that comes before its fee waits (G)? | Yes | moderate |
| 14 | The fee also leaves the minimum that billed it (I)? | Yes | cheap in bytes, changes fees |
| 15 | A waived fee still makes the next a repeat (J)? | Yes, against the cardholder | cheap in bytes, changes fees |
| 16 | A corrected fee does not (J)? | Yes | cheap in bytes, changes fees |
| 17 | The past-due mark stays after a correction (K)? | Yes, against the cardholder | expensive |
| 18 | The year's fee total keeps a returned fee (K)? | Yes | cheap |
| 19 | Defaults stay $30 and $41 (L)? | Yes | cheap |

**Look hardest at 14 and 17.** Nothing I read speaks to 14, and it decides fees. In 17 the recommendation leaves a mark that comment 5(b)(2)(ii)-2 would not want; the reason is that a cut statement never changes.

**This overturns two earlier answers.** D-006 and D-017 said no reversal and no waiver. The objection behind D-006, that money must not rest on a stamp, is kept: the issuer's record carries the reversal.

## Numbers and bytes

| | Needed | Found free |
|---|---|---|
| Record kinds | 1 | 7 and up on the tree; about 12 or 13 and up after version 12, and versions 13 to 19 want some too |
| Slot kinds | 2: payments, fee credits | — |
| Run parameters | 1: payment places per account, default 2 x C + 8 | — |
| Response codes, `legs` bits, `flags` bits | 0 | codes 11 to 14, STATEMENT `flags` 3 to 7 |
| STATEMENT, LEDGER, AUTH, APPROVAL bytes | 0 | LEDGER `28..32`, `60..64` after interest; STATEMENT none |
| Given back | LEDGER `32..40`, from this version on | |

- `slot_count` changes and payments change their address, so **no run can switch into this version in mid-year**.
- The page, the payment slots and the fee credits can land separately.
- Any later version that writes LEDGER `32..40`, or addresses a payment, has to know choice C.
- The credit-balance draft was only skimmed, uncommitted. I saw no conflict; compare its claims at allotment.

## Proposed addition to `out/vfinal/NEVER.md`

- Sellers' names and places. A statement gives the merchant's number and category.
- An address or telephone number for billing errors, and the statement of billing rights.
- A credit-counselling telephone number and the approved organizations behind it.
- Paper form: front page, type size, likeness to the regulation's samples.
- Statement contents for things that do not exist here: change in terms, penalty rate, deferred interest.
- A cardholder who asks for a waiver, and the ground for one.
- Finding late crediting that the issuer does not admit.

Waivers in part, and of interest alone, are left out of this version. They could be added later, so they are not on the list.

## How each source was read

| Source | How |
|---|---|
| 12 CFR 1026.7(b), 1026.8, 1026.10, 1026.52(b) with comments; 1026.5(b)(2) with the comments used; appendices M1, M2 | eCFR, issue 2026-12-22 (1026.52 also as of 2024-05-01), read as text. Hashes equal the tree's registry, which has none for M2 |
| 12 CFR 1026.9(a), 1026.13 | the passages needed, in part |
| Appendix G | text searched. Samples G-18(A) to (D) are pictures and were **not read** |
| Mastercard rules, 9 June 2026 | rule 3.13.1 and the hits for merchant name and data element 43; the rest not |
| Three Federal Register notices | **not opened**; titles, dates and abstracts only |
| Issuer practice on waivers | **not searched for**; none of the above speaks of it |

## To fetch by hand

federalregister.gov answered scripted requests with an access page, and I stopped there. Question 19 and D-217 wait on these:

- https://www.federalregister.gov/documents/full_text/text/2024/12/02/2024-27553.txt (89 FR 95080)
- https://www.federalregister.gov/documents/full_text/text/2025/12/15/2025-22773.txt (90 FR 57890)
- https://www.federalregister.gov/documents/full_text/text/2026/12/10/2026-25165.txt (91 FR 80837)

What to look for: the amounts under 1026.52(b)(1)(ii)(A) and (B). The samples G-18(A) to (D) in appendix G, under https://www.ecfr.gov/current/title-12/chapter-X/part-1026, are worth a look for the page's layout.

## Rested on and not verified

- That issuers waive late fees on request, usually whole. General knowledge, no source.
- All generator rates (200 of 1,000 fees waived, 10 of 1,000 payments held up) are invented.
- What versions 6 to 12 leave free, and how interest and disputes behave, comes from their drafts and provisional texts.
- The estimates and the interest of case L6 were computed by one author with a short script, alongside the hand steps shown. The estimate's method is my reading of M1, which leaves freedom. The 36-month payment was compared with M2's closed formula and differs by at most one cent in eleven tries.
- The money cases of choices C, F, G, H, J, K and L were worked by reasoning only; those of I with the script too.
- Nothing was built or run. Nobody but the author has read the draft.

# Revision

30 December 2026, after `REVIEW.md` and the coordinator's calls. Commit `6a73193a` on `cc/sk-statement`, on top of `4b8c8551`; not pushed. Documents only; nothing was built. The sections above describe the first version; where they differ, this one holds.

## Numbers now

Record kind 22, one slot kind (a place for each statement, no parameter for its number), two run settings for the ceiling. No response code, flag bit or byte of an existing slot kind. No engine change expected, no change into it in mid-year. The claim on LEDGER `32..40` is gone from this draft.

## The nine findings

Each was checked before it was taken.

| Finding | Held? | What the draft says now |
|---|---|---|
| 1. A late correction leaves a second fee | Yes: 4,100 lost | Choice G. The later fees are judged again without the wrong one, as disputes does it. The reviewer's case (N2) and five more (N1, N3 to N6), with minimum, test and fee at each step, and one with interest (L7). A script compared 200,000 random accounts at a rate of 0 with a world in which the payment came in time: no difference |
| 2. Two caps for the next fee | Yes | Choice I: the required (reduced) amount, once |
| 3. Interest without a fee | Yes, 1,538 | Choice D has one place for it. A correction never waits for a fee. A *waiver* still does, because a returned payment can bring the fee later |
| 4. The bound used twice | Yes, 5,030 of 3,736 | Closed, but **not with the reviewer's rule**. "Less all interest already given back" refuses a rightful 1,294 when 2,442 of an older statement went back before (case B2). The draft's bound asks it for every statement: what the places from `k` on give back is at most what was billed after `k`. 100,000 random tries: never too much, never a cent too strict |
| 5. Interest stays in the minimum; two answers for I3 | Yes, both | The closed formula is gone. The ordinary formula is applied to balance, fee and interest less what went back. The case 5,950 gives 2,950 |
| 6. A waiver blocks a correction | Yes | Taken. It gives back interest and later fees; the fee itself only once. With nothing left it is marked |
| 7. Estimate formula and tie | Yes; $5,000 is 231 months, 19 years, $13,724.88 | Redone by the account's formula, half a cent up, with a table of what M1 requires, what it permits and what is a house rule. $200 (all nine rows) and $5,000 (five rows) by hand, the rest by script |
| 8. The mark has an effect | Yes; chargebacks reads it | Choice K: the mark stays on the cut statement, a corrected statement counts as met for every rule. All readers found are listed. Departure from comment 5(b)(2)(ii)-2 stated |
| 9. A card year that earlier areas changed | Yes | §3 redone against the landing order. Payment slots, `P` and the LEDGER claim are out. Needs on `payments.md`, `second-rate.md` and `account-changes.md` are stated from their committed texts |

**Findings 10 to 20.** Taken: 10 (terms, assumptions, interest sentence and mark on the sample page), 11 (fee dated the day after the due day), 12 (explanation in place of a number), 13 (requirement lines that must end), 14 (refers to rules §13), 15 (a payer who knows of the credit), 16 (question 21), 17 (forged records), 19 (sentences that fall), 20 (the oracle gives figures, not wording). 18: no planned version changes the rate of a statement already cut, so nothing was added.

**The ceiling.** The reviewer would leave it out. Your call took it: two settings, called a house ceiling.

## The three notices: question 19 is settled

I read the credit-card parts of all three files in `/home/julian/Documents/` and searched the rest. They adjust one credit-card amount, the threshold for disclosing a minimum interest charge ($1.00, unchanged). None contains "penalty" or names 1026.52. So they neither confirm nor replace $30 and $41, and the defaults stay with the same wording. **Which amounts apply today is still not established.** D-217 can be closed. The change to Supplement I in the third notice corrects a mortgage comment, 43(e)(3)(ii)-1.xi.D.

| File | SHA-256 |
|---|---|
| `2024-27553.txt` | `8cd5f4b9c37a4758ccdbb5ccb29d0f05a852158242faa8627e42b41c0a3a35f9` |
| `2025-22773.txt` | `98886dd86556e18808d1c6a62762f38d458fad1bb52bd14a63be51242e6a5d1a` |
| `2026-25165.txt` | `2a9fd3c589a1901e6a4174508a3f7627872172cb09e5b2e736ab6284b688f3b9` |

## Final questions: 25, before 19

| New | Old | Question | Recommended | Changed? |
|---|---|---|---|---|
| 1 | 1 | A page of its own from this version on? | Yes | no |
| 2 | 2 | Sellers by number, for good in generated streams? | Yes, departure | no |
| 3 | 4 | Warning and estimates, account's own formula, half a cent up? | Yes | **yes** |
| 4 | 5 | Billing-error address left out for good? | Yes, departure | no |
| 5 | 6 | Counselling number left out for good? | Yes, departure | no |
| 6 | 7 | Second program checks figures, not wording? | Yes | **yes** |
| 7 | 8 | Position stays the moment of receipt? | Yes | no |
| 8 | 9, 11 | Do "no waiver" and "no reversal" fall, for a record the issuer sends? | Yes | **merged** |
| 9 | — | A correction undoes the later fees too? | Yes | **new** |
| 10 | 10 | It may return stated, bounded interest? | Yes | **yes**, new bound |
| 11 | — | Also where no fee was charged? | Yes | **new** |
| 12 | — | A correction is taken after a waiver? | Yes | **new** |
| 13 | 12 | A waiver is always the whole fee? | Yes | **yes**, waivers only |
| 14 | 13 | A record before the due test waits? | Yes | **yes** |
| 15 | 14 | A returned fee leaves the minimum that billed it? | Yes | grounds only |
| 16 | — | Returned interest leaves it too? | Yes | **new** |
| 17 | — | Next fee capped by the required amount? | Yes | **new** |
| 18 | 15 | A waived fee still makes a repeat? | Yes, against the cardholder | no |
| 19 | 16 | A corrected fee does not? | Yes | now an obligation |
| 20 | 17 | Mark stays, corrected statement counts as met? | Yes, departure | **yes** |
| 21 | — | Interest on a waived fee stays? | Yes, against the cardholder | **new** |
| 22 | 18 | Year's total keeps the fee? | Yes | no |
| 23 | — | A corrected statement stays met when its payment comes back? | Yes | **new** |
| 24 | 19 | Defaults stay $30 and $41? | Yes | settled, see above |
| 25 | — | A start above a house ceiling is refused? | Yes | **new** |
| — | 3 | A place for each payment | — | moved to `payments.md` |

**For the owner: 8.** It overturns D-006, which he accepted himself, and D-017. The draft gives the reasons for and against. The stamp objection is answered; the issuer's word on whether there was a mistake, and on the interest, stays unchecked. D-020 (the fee stands for an overtaken payment) stays: only a correction gives that fee back.

**For the specialist first:** 20, then 15 to 17, then 10.

## For the neighbours

- **Payments** (`cc/sk-payments`, `92a9e482`): its slot holds all this area needs. One need is not in it: a corrected statement is not tested again when its payment comes back.
- **Chargebacks** (`cc/sk-chargebacks`, `ef5c5167`): "good standing" has to ask whether the statement counts as missed, not the mark.
- **Disputes:** one judgement of later fees for both areas, and for its interest the statement that first billed it.
- **Second rate** (`cc/sk-second-rate`, `11405646`): (b)(14) is met on the page from the facts it lists. Two estimates with an offer have to be worked once that area is accepted.

## `NEVER.md`, corrected proposal

Sellers' names and places in generated streams, (b)(2). The address for billing errors, (b)(9). The counselling number, (b)(12)(i)(E), (iv). The bold heading, (b)(12)(i)(A). Front page, type and likeness to the samples, (b)(6), (12)(iii), (13). The billing rights statement, 1026.9(a). A cardholder who asks for a waiver, and its ground. Late crediting the issuer does not admit, 1026.10(c). Taken off the first list: change in terms, penalty rate, deferred interest, a telephone number for billing errors.

## Not closed, and why

- After a correction the running cycle's interest stays (L6: 733; L7: 110 too much). Giving it back means replaying a cycle or recomputing grace. Stated as given up.
- Whether 1026.5(e) covers a mistake found later is for the specialist.
- No source was sought for how issuers treat a printed minimum after a fee went back, or for how often they waive.
- Samples G-18(A) to (D) are pictures and stay unread.

## Not verified

- The scripts are mine, by the author of the rules. The one for fees knows no interest, disputes, refunds, returns, waivers or missing TICKs. How these meet was reasoned, not run.
- Interest, disputes, refunds, chargebacks and account changes were read in the passages that meet this area. Several neighbour drafts are still under revision.
- Nobody but the author has read this revision.
