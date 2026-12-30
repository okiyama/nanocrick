# Stand-in completed, and a change of version in a running year: report on the decision draft

30 December 2026. **No engine change is needed** (`crates/**`, `conformance/**`). That rests on reading the design documents, not on code or a build.

- Draft: `/home/julian/Projects/nanocrick-sk-standin-complete/docs/intent/gym/card-year/decisions/stand-in-complete.md`
- Branch `cc/sk-standin-complete`, commit `e5780c61`, base `c73a4fde`. Not pushed. One new file, documents only; no build, test or model was run.

## Findings that matter most

1. **Ruling S2 is right only for the full race.** A second log and two record kinds are needed if answer and timer compete as records. A late answer as a record beside the request's answer time needs one kind, two codes and no second log. The issuer decides when it reads the record. The price: a late answer that crosses a settlement step has no effect.
2. **That late answer creates a new harm:** the network said no, the issuer's late yes reserves credit, and a cardholder is refused for a purchase that never took place. The draft lets the network advise its refusals too, which releases the hold.
3. **The change from 5 to 6 needs one rule and the successor manifest.** The first step of the second part sets `network_next` to at least `window_next`. It knows it is the first by the old tag in WORLD. Done at every step, the rule would hide a program that loses the number at a restart.
4. **The successor manifest closes the "lying program" forgery only with a witness,** a record the two versions treat differently, in the first part. Forged evidence is narrowed, not closed.
5. **Two landings.** The change of version is no rules version and can follow version 6 directly. Only the completed stand-in is version 16.
6. **A year cannot simply change into version 7.** A purchase charged before the change has no part noted, so a repeated clearing would be charged twice. That is from version 7's text; nobody asked for this change. Areas that add a kind of slot can never be entered in mid-year.

## Questions and recommendations

| # | Question, short | Recommended | Rests on | Reversing later |
|---|---|---|---|---|
| 1 | Limits add up over up to four days? | yes | rule 2.2.2 (figures printed for US debit only) | cheap in layout |
| 2 | Block begins with the first network approval, runs on when the issuer is back? | yes | **house rule**; case L4 | moderate |
| 3 | A new count after day 4, even if still silent? | yes | **house rule**; case L8 | cheap |
| 4 | $500, $750, $750, $750 and 5, 8, 8, 8? | yes | figures invented; shape from the debit tables | cheap, settings |
| 5 | Only "never answered" against "too late", not three causes? | yes | reasoning | cheap |
| 6 | Network's answer always stands? | yes | 2.2.2 for liability; the conflict itself is not in the text | expensive |
| 7 | Issuer's late yes reserves credit at once? | yes | **house rule**; case R1 | costly in results |
| 8 | If the network had refused: blocked until its message, 7 days if lost? | yes | **house rule**; cases R3 to R5 | cheap in layout |
| 9 | Network also reports refusals? | yes | **house rule** | cheap |
| 10 | Failed card check refused in stand-in too? | yes | 2.2.2 | cheap |
| 11 | Late answer as a message, without a race of two messages? | yes | the run is a function of one file | expensive |
| 12 | Late answer after the next settlement step has no effect? | yes, stated | room | moderate, about 8 bytes |
| 13 | Change from 5 to 6 allowed, numbers levelled at the first step? | yes | cases N1 to N4 | cheap |
| 14 | Two manifests, one exception in the savepoint check? | yes | choice H | moderate |
| 15 | Two landings, the change first? | yes | independence | cheap until the first lands |

Hardest for a specialist: 7, 8, 9 together, then 2 and 3. Choice A2 has a known fault, shown in L7: over two particular days it allows up to $1,250 less a cent, where version 6 allows $1,000.

## Room: needed, and found free. Nothing is claimed

| Need | Found free |
|---|---|
| 1 record kind | from 12 on; kinds of authorization and tokens want one too |
| 2 response codes in the 4-bit log | 11 to 14; limits by entry method want one. One would then be left |
| 3 bits in AUTH | in byte `38`, if the number of approvals is held to 31. **Byte `39` is the alternative, and the draft for limits by entry method wants it** |
| 6 run parameters | — |
| APPROVAL, LEDGER, STATEMENT, WORLD, `legs`, `flags`, masks, chain, slot kinds | none needed |
| A manifest form (second part) | its form is for the text to fix |

**Needs in other areas:** the front of the path must not take the late answer for a second use of the card's proof; tokens must say what a late yes does to a virtual card; kinds of authorization must say which hold a late yes to an extending request concerns. The full list is in §4 of the draft.

## Backlog items (`out/vfinal/BACKLOG-DESIGN.md`)

Taken up: 110, 112, 113, 121 and 124 (as far as the front of the path has checks), 131, 138, and the change from 5 to 6. In part: 111, 116 (a refusal's lost advice is bounded by the term), 120, 127 (both can answer; no race in time), 136. Named as left out: 118, 119, 122, 123, 129, 135, 139. Not treated: 114, 115, 117, 125, 126, 128, 130, 132.

## How each source was read

| Source | How |
|---|---|
| Transaction Processing Rules, 9 June 2026: 2.2.2 (global, US), 2.3, 2.4.2 (global, Europe, US), 2.11, 2.11.1, 2.11.2, 2.11.4, 3.15.1, definition of stand-in | the text copy, as text |
| The rest of that manual | not read for this draft |
| Texts of versions 6 and 7, drafts of refunds and front of the path | on their branches; not final |
| Drafts of kinds of authorization and limits by entry method | their reports only |
| Drafts of tokens, disputes, interest | searched for slot kinds only |
| Text of the front of the path (`cc/fop-text`) | no committed text when I looked, so whether it already covers question 10 is open |

## To fetch by hand

- Form 041f (default stand-in limits) and the message timers in Appendix E of the network's dual message authorization guide. Both look members-only; under the project's rules they must not be brought in. A specialist can answer questions 1 to 4 from them without passing them on.

## Rested on and not verified

- How networks report stand-in answers to issuers, and what issuers do with their own late answers. No source read covers it.
- That the engine needs no change, and that a settlement handler can use the tag in WORLD as described: from the design text.
- The amounts for A1 to A4 (L1 to L8, limits of B2) were worked by hand and recomputed with a short script by the same author; both agree. The B1 column, cases R1 to R8 and N1 to N4 are by hand only.
- The bounds on two and four days under A2 are by reasoning.
- "3 to 4 looks possible" is an impression, marked so in the draft; 1 to 2, 2 to 3 and 7 to 8 are not judged.
- Nobody but its author has read the draft.
