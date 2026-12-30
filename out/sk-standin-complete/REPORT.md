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

# Revision

30 December 2026, after `REVIEW.md`. Commit `28d74d6b` on `cc/sk-standin-complete`, on top of `e5780c61`; not pushed. The tables above this heading describe the first version. **There are now two documents:**

- `docs/intent/gym/card-year/decisions/year-change.md`, the change of version in a running year; 7 questions, all for the project.
- `docs/intent/gym/card-year/decisions/stand-in-complete.md`; 18 questions, 16 of them for a specialist.

Documents only. No build and no repository test was run. A scratch script of mine computed the limit cases, four bounds and 20,000 random streams for the block invariants; it is not committed and is no second author's model. No engine change is needed.

## For the coordinator to decide or note

1. **I changed an accepted recommendation.** The review called A2 sound and named a middle option. I now recommend that option (A5): an answer in time ends the count at the next midnight. It repairs L4 and the reviewer's slow Monday (L9), and fits the same three bits. Price: an issuer that answers something each day gets daily limits, as in version 6.
2. **Item 126 is only half true.** Inside a block a missing midnight step gives nobody a second day's limits. At the end of a block it does: up to $1,250 less a cent on one day (M2). The draft says so.
3. **Item 142 is closed only for years changed with a successor manifest.** It stays open for version 5's own form, for `unchecked_change`, and for a bare `assemble`.
4. **Code 13 is not needed under E4.** It stays unused until question 9 is answered.
5. **Room beyond the allotment, asked for and not taken** (choice F, items 116, 129, 130): two bytes of LEDGER (`28..30` or `60..62`), four of WORLD, one bit of APPROVAL `flags`. Without them choice F becomes a stated omission; nothing else depends on it.
6. **E4 rests on two facts, not one:** the issuer is told that it was late, *and* what the network answered. If only the first is true, E1 fits and the late-answer record drops out. They are questions 9 and 10.

## Each finding

| Finding | What I did |
|---|---|
| 1, no full rule for the hold | Taken. Every pairing of the two answers, and a table of later events with state, flags, hold and money. E4 removes the hold on a refused purchase. The finding does not vanish wholly with E4: VP2 names only code 1, and needs code 6 as soon as versions 6 and 7 meet, and code 12 here |
| 2, premise not asked, option missing | Taken. E4 added and recommended; questions 9 and 10 |
| 3, contents of the late answer | Taken. Each contradiction has an outcome. With another amount, that amount is reserved, the recorded one is held, and `recon_breaks` rises by 1. Under E4 the reviewer's $1 case does nothing |
| 4a, overtaken request approved | Confirmed (N5). The pair 5 to 6 is offered only where `window_base = window_next` for every account, which every generated savepoint meets |
| 4b, ignored TICK | Confirmed in `settlement.rs`: the `else` branch writes the tag. The levelling hangs on the first accepted TICK, in both branches (N6) |
| 4c, VS1 and VS6 | VS6 needs a bound, stated. **VS1 needs none**, against the review: finding 5's rule puts an accepted TICK before the first barrier after `E`, and the table at `E` is judged as version 5's |
| 4d, the mask | Taken. Up to `E` compare with the old version, nothing masked; after it with the new one, only the tag masked |
| 5a, 5b, manifest | Taken. A copy of the first manifest lies beside it, common parameters are repeated and compared, and a wrongly named version is found by the start |
| 5c, image exception | Confirmed and constructed. Exactly one image, that of `E` with the named root; a stream without a TICK before the next CHECKPOINT is refused |
| 6, the witness | Taken. 5 to 6: in every year with a request before `E`. 4 to 5: impossible in a generated year (`world-design.md` §4.5). Demanded of the comparison as a whole. Claims per forgery and pair: closed, narrowed or open |
| 7a, block invariant | Confirmed ($701 case). Restated from egress and ingress, exempting an account with a late request beyond the log. No difference in 20,000 random streams outside that exemption |
| 7b, 7c, limits | Taken. Falling limits are refused; the number is at most 31 |
| 8, place in the scheme | Taken. The first part's version and `E` are run parameters, the levelling belongs to the pair, and the texts to edit are named. Lands after versions 6 and 7 are merged |
| Other 1, 3 to 11, 13 | Taken. On 11, the card check is left to the front of the path, whose text settles it |
| Other 2, no kill can hit a late answer in a generated year | Taken, with a floor |
| Other 12, fifth condition | Taken, as condition 4 |

## Items from the triage

| Item | Outcome |
|---|---|
| 112 | Stated: a late no leaves no trace, and neither does a late yes to a refused request |
| 116, 129, 130 | Taken in as one comparison **when the block ends**, not every day: during an outage no report can have come, and the network's figures are totals of the block. A break is counted, unreported approvals are marked |
| 117 | Taken in: a report with another amount has no effect. It costs no byte. Gap: one that arrives before the record leg cannot be compared |
| 119 | Taken in as a matter of the generator. The rules need no new message. The network's limit is not given back |
| 126, 142 | Half closed, see above |
| 136 | Works, case N7. For 4 to 5 a change after a rejected limit record is now defined too |

## Final questions: `year-change.md`

| New | Was | Question, short | Recommended |
|---|---|---|---|
| 1 | 13, narrowed | Change from 5 to 6 allowed? | yes |
| 2 | new | Only where no window is open? | yes |
| 3 | new | An old late repeat may use up limit in the first hour? | yes, stated |
| 4 | 14, split | Two manifests? | yes |
| 5 | 14, split | Exactly one foreign savepoint accepted? | yes |
| 6 | new | A witness somewhere in the comparison is enough? | yes, stated |
| 7 | 15, changed | Lands alone, after 6 and 7 are merged? | yes |

## Final questions: `stand-in-complete.md`

| New | Was | Question, short | Recommended |
|---|---|---|---|
| 1 | 1, corrected | Limits add up over a silence of up to four days? | yes; the manual says "daily" for credit |
| 2 | 2, split | Day 1 is that of the first approval? | yes |
| 3 | 2, **reversed** | An answer in time ends the count at the next midnight? | yes |
| 4 | 3 | Fresh count after day 4? | yes |
| 5 | 4, split | $500, $750, $750, $750? | yes, settings |
| 6 | 4, split | 5, 8, 8, 8? | yes, settings |
| 7 | 5, source corrected | "Never" against "too late" is enough? | yes |
| 8 | 6 | Network's answer always stands? | yes |
| 9 | new | Is the issuer told at once that it was late? | assumed yes, **a fact to find out** |
| 10 | new | Is it told what the network answered? | assumed yes, **a fact to find out** |
| 11 | 7, **changed** | Reserve on a late yes only where the network approved? | yes |
| 12 | new | A report with a wrong amount is disregarded? | yes |
| 13 | new | Compare at the end of the block and mark? | yes |
| 14 | new | Mark only, no reservation? | yes for now |
| 15 | new | Reversal when the answer never reached the shop? | yes |
| 16 | new | It still counts against the network's limit? | yes, stated |
| 17 | 11 | Late answer as a message, without a race? | yes |
| 18 | 12, basis corrected | No effect after the next settlement step? | yes, stated |

Dropped: old 8 and 9 (a stranded hold and reports of refusals exist only under E3) and old 10 (card checks, settled by the front of the path).

## Not closed, and why

- **Questions 9 and 10.** No text I read answers them, and the message guides look members-only. A specialist can.
- **The year-change document can bring no witness into a generated 4 to 5 year.** It says so.
- **Case N2** stays. Only a conversion of the savepoint would avoid it.
- **Changes 1 to 2, 2 to 3, 3 to 4, 7 to 8 and 15 to 16** are not worked through.
- **Whether a generator can reach each floor** is not tried.
- Cases R, H, F, G, N and the two event tables are worked by hand by me alone. Nobody has read the revision.
- Of the engine side I read the tick handler and the search results for the tag check myself. That the engine needs no change rests otherwise on the design and on the reviewer's reading.
