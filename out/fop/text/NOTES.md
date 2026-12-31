# Notes while writing the front of the path (rules version 10)

Branch `cc/fop-text` on `cc/v6-text` at `11759274`. Not for the repository.

## Decided, with the reason

- **A refused leg is a dead letter at `card.edge`** (fix round). `REJECT`, whatever `answer_ms`, issuer and slot; reason 11, operator index 0. `op_scratch[0]` is 1 proven or 2 claimed on what passes. The first round answered with code 8 and counted, and the inspector showed what that gives a stranger: sixteen wrong values silence the account until the next settlement step, one with the run's last number kills it.
  - Not `DROP`: nothing would show the try, and nothing could tell a dropped good request from a dropped bad one.
  - Not a mark for the later operators: four of them would have to agree on doing nothing.
  - Given up: the table does not show the try, nothing bounds guessing, reason 11 is shared with malformed legs.
  - Still open: a typed or swiped request above the credit does the same three things (F20, F34, F35). A later limit helps only if it stops the request before log, window and count.
- **40-byte message**, label, mode, evidence byte, two counter bytes, account slot, approval slot, merchant, `primary_value`, `secondary_value`. 4 compressions, 2 with the two key blocks kept.
- **`entry_mode` 0 is malformed.** So a stream of an earlier version has no accepted authorization leg at 10. Fork.
- **APPROVAL byte 1**: bits 0 to 2 mode, 3 and 4 authentication, 5 and 6 result (1 or 2), bit 7 free for tokens.
- **Ids that fell away are gaps** and are named in the two specs files. No number was taken in the fix round: later texts have used the ones above mine.

## Sources read as text

- RFC 2104 §5, RFC 4231 cases 1 to 7 (opened today, hashes in the scratch folder), SPC draft §9.1 (opened today).
- Card-network manual (Transaction Processing Rules, 9 June 2026): 2.2.2, 2.2 fallback, 5.1.2, DE 22 values, 7.3 to 7.6, Appendix C and D passages. No list of DE 22 values, no cryptogram layout, no answer that follows from a wrong one.

## Later decisions

- **`card.edge` declares scratch byte 0 only from version 10 on**, so chains of lower versions are unchanged. A missing note stores the result 3, which VF1 reports.
- **Exceptions in the world leaf by a table**, not by bounding: a line that says "where the rules version is 6" holds at 10 too, except the six in the table. Negations ("is not 6") were edited, because the convention cannot cover them.
- **`crowded` streams** (every sixteenth seed) were added because one misreading, "beyond the log a refused late request counts for the network", showed on 0 of 300 streams. The kinds `last bit` and `zero` were added for the same reason.
- **P7** is a command of its own (`measure --evidence`) with three programs, because the comparison needs a `card.edge` that computes nothing, which must not be reachable elsewhere.
- **`standin_docs.py`** took every id above version 6's range for an error. That rule is gone; two sentences of the world leaf are worded so that its other checks still hold.
- `shared_edits.py` with `parts/` made every shared-file edit from the base commit. The committed text is its output.

## State of the neighbours (30 December, afternoon)

- `cc/v6-text` has moved on to `792f11d5`, two commits above my base. It takes WORLD-536 to -538 and PROOF-1376, -1377, and bounds WORLD-059, -127 and -171 itself.
- `cc/v7-text` `8836746e`, `cc/v8-text` `d7e02cf1` stand on `c73a4fde`, not on version 6, and use WORLD, PROOF and ENGINE numbers and section numbers that version 6 and I use too. `cc/sk-refunds` `c2b994eb` has no numbers yet.

## A judge that was wrong

The `crowded` streams gave 10 violations in 250. The cause was `misrouted` in `front_check.py`: it rerouted only requests answered with code 8, and a late forged one beyond the log is `unlogged`. Rules and models were right. Seed 649 overflowed in the generator. Both are mended in the last commit, and `compare` was run again in full.

The end-of-stream comparison that replaced it was still too weak: a settlement step clears the counters. `silenced` (fix round) compares after every record.

## The generator

`standin_world.py` asserts that a well-formed stream has no dead letters. `front_world.py` gives it a model that hides those of refused legs (`Taker`), so version 6's file stays as it is.
