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
