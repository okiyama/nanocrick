# Acquirers, entry limits, counter, slot per number: report on the decision draft

30 December 2026. Branch `cc/sk-entry-limits`, base `c73a4fde`, one commit, not pushed. One new file, `docs/intent/gym/card-year/decisions/entry-limits.md`. Documents only; nothing was built, run or modelled.

## Engine change: one item, a decision for Julian

**A true swap of card numbers cannot be shown without changing the engine.** The slot is found from `domain_id` before any operator runs. It takes either a stage in front of the lookup that maps several numbers to one slot, or access to a second slot (request 5 in `engine-design.md` §8). The deferred key directory (`NC-CORE-STATE-041`) is not it: it gives each key a slot of its own. A slot kind per number alone does not solve it either: its verdict meets the decision only at settlement. The draft recommends not building it and saying so (question 8). Everything else fits the engine as it is, from reading its design, not its code.

## Questions

| # | Question | Recommended | Reversing later |
|---|---|---|---|
| 1 | Each merchant bound to one acquirer by formula; any other has no route? | Yes | moderate |
| 2 | A running position per bank, no money moved? | Yes | cheap in rules, changes the table |
| 3 | Charge or refund from the wrong bank refused until resent? | Yes | cheap in layout, costly in results |
| 4 | Ceiling per unproven entry method (500, 200, 1,000, 500 dollars)? | Yes | cheap |
| 5 | Limit on their number per cycle (40)? | Yes | cheap |
| 6 | Counts even when declined for credit? | Yes | expensive |
| 7 | Counter in the chip? | Yes, last, first to give up | cheap to switch off |
| 8 | Check numbers, never swap? | Yes | expensive, engine |
| 9 | Virtual card gets its limit back on reversal or lower clearing? | Yes | cheap in layout |
| 10 | Also on expiry, though a late charge can then exceed it? | Yes | cheap in layout |
| 11 | Two versions, banks first? | Yes | cheap until the first lands |

Look hardest at 3 and 10 (they decide money) and at the figures of 4 and 5 (no source).

## For the coordinator

- **Two versions, not one.** Acquirers must land before the network side of disputes. The controls need the front of the path and tokens. This adds a version to the planned line.
- **Order of least loss if something goes:** slot per number, counter, giving back, entry limits, acquirers.
- **The counter is possible,** contrary to the expectation that interest closes it: `card.limit`'s zone has two bytes. It detects only a copied chip that holds the key. Replays are caught already by the value, which covers the request number.
- **Text to correct in other areas when this lands:** tokens (`card_left` becomes signed and no longer only falls), front of the path (message covers the counter; last bit of byte `1`), engine leaf (`card.network` writes one field on APPROVAL).

## Numbers and bytes: needed and found free, none claimed

| Place | Needed for | Found free |
|---|---|---|
| Rules versions | two | next free at landing |
| Response code | entry limits, one | 11 to 14 |
| Payload | acquirer, u16, on five kinds of leg; offset not fixed | authorization legs from `32` on after tokens; `CLEARING` from `18` in version 7 |
| Payload `22..24` | counter | held for it |
| AUTH `39` | count of claimed requests | yes |
| AUTH `46..48` | counter | yes. **With `39`, AUTH is then full** |
| APPROVAL `36..38` | acquirer | yes |
| APPROVAL byte `1`, last bit | made with the virtual card | yes; `legs` bits 6, 7 as the alternative |
| Slots | `I + Q`, 7 by default | `slot_count` changes |
| WORLD `32..64` | not used, too small for more than four banks | stays free |
| Record kind, `legs`, STATEMENT, LEDGER | none | |

The drafts written in parallel had no commit when I looked, so claims of theirs on AUTH `39`, `46..48` or APPROVAL `36..48` are not seen here. Stand-in with the issuer's figures and the second rate are the likeliest to want them.

## How each source was read

| Source | How |
|---|---|
| Transaction Processing Rules, 9 June 2026 | text copy; the rules named in the draft read in their own words, the rest searched for "transaction counter", "ATC", "entry mode", "DE 22". No mention of a chip's transaction counter |
| 12 CFR 1026.12 | whole section fetched from eCFR, issue 2026-12-22; (b) read. SHA-256 `c4b8895e2e492f97884b0ae344be89e437715fc16f521b5ef6f56e5264d38f67`, equal to the registry's |
| Supplement I, comments to 12(b)(2)(iii) | fetched, same issue; those three comments read. SHA-256 `77948e53bd3a024f2290a1b852e3f8c249f29e0ca4d742f8835970f8ce7e0038`, equal to the registry's |
| Texts of versions 6 to 12 | read on their branches; several are drafts or provisional |

## To fetch by hand

- EMV Books 1 to 4, for the counter: https://www.emvco.com/document-search/
- EMVCo payment tokenisation framework: https://www.emvco.com/?p=10888
- The network's Chargeback Guide (who bears a loss by entry method), its authorization and clearing message specifications, and Form 041f (stand-in limits)

## Rested on and not verified

- How a chip counter works, and that issuers limit by entry method in practice: general knowledge.
- What a clearing from the wrong acquirer leads to in reality: nothing read covers it. The draft reasons from rule 2.18.1 on rejected messages.
- That real virtual cards give their limit back: no source was read.
- All default values are invented. Whether a count of 40 is reached often enough depends on shares of entry methods that are not fixed yet.
- The worked cases were done by hand by one author. No model exists, and nobody else has read the draft.

# Revision

30 December 2026, after `REVIEW.md`, `ALLOCATION.md` and section 4 of `TRIAGE-DESIGN.md`. One further commit on `cc/sk-entry-limits`, not pushed. The tables above this heading describe the first version. Documents only; nothing was built or run. The draft is now three: `acquirers.md`, `entry-limits.md`, `card-numbers.md`.

**The first report's top line was wrong.** Finding the account from a card number needs no engine change. I checked the reviewer's point in the code: stage 0 calls `Source::pull`, then `validate`, and marks the slot only afterwards (`exec.rs`, `Ingress::next`, `validate_buffered`, `Core::process`). `Source` is public. The card year already wraps it (`run/assemble/addressed.rs`). `sidecar_offset` is read once per CHECKPOINT and goes into the header, and `restore_sidecar` hands it back before the first pull. The ingress adapter does the same with its interner and syncs inside `pull`. No resolver was tried.

## The findings

| Finding | Done |
|---|---|
| 1. Engine change is false | Taken. `card-numbers.md` has the three options and recommends the resolver in the card year's source, as its own area after tokens, with list, side file, restart, oracle and attack. This departs from the reviewer, who would keep check-only: he counts it as the kind of failure tokens bring; I count state beside the slot table as new, because the card year always commits a side-file length of 0 today |
| 1, unknown number | Put differently: `domain_id` 0, not one outside the table. `card.edge` rejects it, and the dead letter is the record as it came |
| 2. Money diverted by a clearing with another merchant's name and bank | Taken. Settlement writes the owed bank at the first posting, from the approval's own merchant. Five cases by hand. The true claim is still dropped as a repeat, but the right bank is owed |
| 3. Three messages under one question | Taken: three questions, sources cited, cases for each |
| 4. Order and bytes | Taken: a convenience. `Q` is not bounded to 255, since two bytes are allotted |
| 5a to 5d. Giving back | Taken: four rules, four computed cases. Contradicting legs stay wrong and are stated with 15,000 and 18,900. 5d is repaired: an approved decision that meets an ended approval gives its amount back |
| 6. Stand-in | Rule reported correctly, own question. Recommended: the limits do not bind the network |
| 7. Counter | Dropped, stated with two reasons |
| Lock-out, and 40,000 dollars | The rule changed: points (1 per request and 1 per full 100 dollars, 100 a cycle) in the same byte. The bound is below 10,000 dollars, computed. The lock-out needs 100 requests and is in the question |
| 520,000 cents at expiry | Owned, in the question |
| `network_next`, third cause of code 11, two causes of code 4 | Stated |
| Parent's sentence on positions; the phrase on what is built | First: said in the draft, the parent page is not edited. Second: gone |
| Comparators from the manual | Added, those I read myself: 2.2.2 for debit, Appendix D |

Triage items: 69 (refused; the mark is question 7 of the first table), 221, 232, 234, 243 (net per day at each midnight barrier, only the last day kept in the table), 244. All settled in the texts.

## The questions, final

**`acquirers.md`**

| # | Was | Question | Recommended |
|---|---|---|---|
| 1 | 1 | Merchant bound to one acquirer; another has no route? | Yes |
| 2 | 2 | Position and daily net per bank, no money moved? | Yes |
| 3 | 3, split | Charge from the wrong bank refused? | Yes |
| 4 | 3, **changed** | Refund from the wrong bank credited and marked? | Yes |
| 5 | 3, **changed** | Reversal from the wrong bank takes effect? | Yes |
| 6 | new | Charge naming another merchant: charged, approved merchant's bank owed? | Yes |
| 7 | new | Such a charge marked? | Yes, if room is made |

**`entry-limits.md`**

| # | Was | Question | Recommended |
|---|---|---|---|
| 1 | 4 | Ceilings for unproven purchases? | Yes |
| 2 | 5, **changed** | Points per cycle, with the lock-out named? | Yes, 100 |
| 3 | 6 | Points used also when declined for credit? | Yes |
| 4 | new | Late requests outside these limits? | Yes |
| 5 | 9 | Virtual card: back on reversal or lower charge? | Yes |
| 6 | 10, **figure added** | Back when the hold ends, up to 5,200 dollars a year on a 100-dollar card? | Yes |
| 7 | 7, **reversed** | Enough to say a copied chip is not detected? | Yes |

**`card-numbers.md`**

| # | Was | Question | Recommended |
|---|---|---|---|
| 1 | 8, **reversed** | Find the account from the number, by a list? | Yes, own area after tokens |
| 2 | new | Number without readable account? | Yes |
| 3 | new | List kept in a side file? | Yes |
| 4 | new | Unknown number a dead letter? | Yes |

Old question 11 (two versions) is gone; the documents say it. 18 questions in all.

## For the coordinator

- **One request against the allotment.** The mark of acquirers question 7 needs a byte on APPROVAL that `card.issuer` may write. Proposal: chargebacks' amount moves from `44..48` to `40..44`, the acquirer from `40..42` to `44..46`, the mark takes `46`; `card.limit`'s mask becomes `40..46` and the issuer gets `46..48`. Both fields are settlement's, so neither area loses anything. If refused: no mark, `40..42` as allotted.
- **The open point on APPROVAL `40..42` is settled:** settlement writes it, so no operator needs leave and no mask moves for it.
- **Given back:** AUTH `46..48`, payload `22..24`. Payload `36..38` is used as allotted.
- **Side file:** `card-numbers.md` uses the savepoint header's `slab_write_offset`, 0 in the card year today, and a file `numbers.bin` in the run directory. `ACCOUNT_OPEN` carries the card's number in `secondary_value`.
- **Three version numbers** instead of one.

## Not closed, and why

- Contradicting legs can raise a virtual card's amount left: no byte can hold what the decision took.
- A charge under another merchant's name can carry a wrong amount, and the true claim is then dropped: the operator that may refuse sees no slot.
- A clearing before its record leg cannot be marked.
- The lock-out remains in every form of the limit.
- The network's default stand-in figures, the Chargeback Guide and the EMV books are still to be fetched by hand.
- Rules 2.8, 2.11.2, 2.13.2 and the US addition to 2.2.2 I read as text for this revision. The Appendix E spreadsheet and the reviewer's figures from 3.3.1 I did not check and did not use.
- All cases are worked by hand by one author; one figure (999,990 cents as the most that 100 points allow) was computed by a few lines of Python. There is no model.
