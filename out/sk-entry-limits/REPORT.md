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
