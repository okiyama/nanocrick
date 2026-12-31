# Rules version 19, acquirers: for the inspector

Branch `cc/acq-text`, base `cc/v9-text` at `c9e66137`, head `1b5f84ab`, not pushed. Worktree `/home/julian/Projects/nanocrick-acq-text`. Documents and Python only: `docs/intent/gym/card-year/` and `gym/card-year/third-model/acquirers/`. Source: `decisions/acquirers.md` on `cc/sk-entry-limits` at `05fed9db`.

## First: who may write what

Settled from the code of the base, not from the drafts.

| Byte | Who writes it | Basis |
|---|---|---|
| APPROVAL `40..42`, the acquirer | Settlement, in the step that first posts something to the approval | `src/settle/settlement.rs`: a handler over the table while the chain is drained. No mask binds it |
| APPROVAL `42`, the mark of a charge that names another merchant | **Nobody can.** `card.issuer` may read both merchants and may write `0..32`, where nothing is free on APPROVAL. `card.limit` owns `40..48`, may not read the merchant at `12..16`, and stands before the issuer. Settlement never sees the charge | the masks in `src/ops/*.rs` and the engine text of version 5 |

So there is **no mark**: such a charge is posted, and only the input tells it apart. **Byte 42 goes back.** A mark is possible without an engine change if `46..48` passes to `card.issuer`; that range is allotted to kinds of authorization (fork 1).

**For the allocation page**

- Mark of a refund from the wrong bank: **REFUND byte 2, bit 0** (`wrong_bank`), written by `card.issuer` at the first `REFUND`. Bits 1 to 7 are zero and checked.
- The acquirer in the payload: **bytes `36..38` on all five kinds** (`AUTH_DECIDE`, `AUTH_RECORD`, `CLEARING`, `REVERSAL`, `REFUND`), record bytes 100 and 101. On the base they have to be zero on all five, and a record with another value there is dead-lettered (`WIRE-082`, `LIFE-044` and `REFUND-015` for the later kinds).
- Invariants **VQ1 to VQ8**, house rules **HR-Q1 to HR-Q8**, facet `ACQUIRER`, examples `RQ`.

## What to read

`rules/acquirers-design.md`, `rules/acquirers-examples.md` (RQ2, RQ4, RQ6 to RQ10, RQ13, RQ16, RQ18, RQ22, RQ25 to RQ28), `rules/acquirers-specs.md`, `decisions/acquirers.md`; then engine design §13, world design §17, proof design §19, each with its lines at the end of the specs file.

## What was run

On 30 December 2026, Python 3, on a machine with a load of 35 to 60, so times mean nothing. All in `gym/card-year/third-model/acquirers/` of the worktree.

| Command | Result |
|---|---|
| `acquirers_check.py examples` | both models equal the hand-worked values on 38 of 38 examples, 948 values each; no invariant violated on any. RQ38 is a table of refusals by the command, which no model can show: its rows are counted, not checked |
| `acquirers_check.py raised` | 592 numbers of the results raised by one, one at a time: 0 not noticed |
| `acquirers_check.py dropped` | 308 rows of records and results left out, one at a time: 0 not noticed |
| `acquirers_check.py misreadings 10`, in two shares | 49 of 49 planted misreadings show on a stream and break an example. **Not one run:** "a late fee moves the issuer's position" was planted wrongly at first (it read bytes that are always 0), showed nowhere, and was repaired and run alone. Only 10 streams each (40 was the plan), because of the load; six show on a single stream, four of these beyond the first ten |
| `acquirers_check.py compare 120 0` and `120 120`, each with 30 regular streams | 300 streams (276 at version 19), 103,190 records, 19,458 barriers: 0 differences between the models, 0 violated invariants, 3,312 restarts equal. 533 approvals owed to the unassigned bank, 314 charges that name another merchant. An earlier start of this command crashed in the checker (a division by `Q` = 0 on a stream below version 19); repaired before these |
| `acquirers_check.py beside 200` | 200 streams in which every record comes from the right bank, 64,536 records: version 19 and version 9 give the same table, egress and dead letters but for the allowed bytes, 0 differ. 184 of them have a position other than 0. Run before VQ6 was extended; the models have not changed since |
| `acquirers_check.py planted` | 11 of 11 planted images report the invariant of their row and no other; 2 wrong tables pass every invariant, as the design says |
| `acquirers_check.py write 100`, `vectors` | 100 vectors, 0 differences, 8.7 MB |
| `acquirers_world.py` | the set `acquirers` is the set `refunds` but for the bank and the CRC: 8,966 records. All five situations of the floor occur, the scarcest 88 times. W25 holds, no dead letter, positions sum to 0, the unassigned bank at 0 |
| `acquirers_world.py judged` | on that set, version 19 equals version 9 at every barrier but for the allowed bytes; no invariant violated |
| `acquirers_world.py attacks` | the kinds 80 to 89, three targets each, act as world design §17.4 says. Kind 83 now asks for two TICKs after the clearing: with one, the copy would never be posted. That was found by reading, after the run |
| `acquirers_prose.py` | the equations, the numbers in the sentences, the 49 mutants, the planted images and the names agree with the models; 154 numbers raised by one: 0 not noticed |

Scripts in this folder: `lines_check.py` (2,998 lines before, 3,172 now, 174 new; ids unique, none lost, every new line cited by a design and with one "shall", every cited id exists, no marker changed, no network named in a specs file, the 163 reworded lines are exactly those of `bound.json`) and `sections_check.py` (214 references between sections, none empty).

**Rust: not run.** Two test files read a design document: `tests/proof-errors.rs:164` reads the table of proof design §6.6, which I did not touch, and `tests/proof-core/versions.rs:606` reads the lines of `world-specs.md` that name scale `release`: two before, two now. No file outside the two folders above differs from the base.

## Claims to check

1. **The masks**, table above. Everything about the missing mark rests on them.
2. **A stream in which every record comes from the right bank gives every cardholder the same money as version 9** (`ACQUIRER-006`). Shown on 200 seeded streams and on the set `acquirers`, see above. The three differences allowed: APPROVAL `40..42`, the PARTY slots, record bytes 100 and 101 with the CRC in the copies.
3. **"All positions sum to zero" is too weak.** RQ2 with two charges of 10,000 exchanged between banks 3 and 2, and RQ2 with 7,000 booked to bank 2 in place of bank 1: the sum is 0 in both. VQ2 catches the first, VQ3 the second. The judge fails a model that books one charge to the wrong bank and another back (two rows of `misreadings`: under exchanged names, and crosswise under the right names).
4. **The asymmetry in one sentence:** a refused charge costs the cardholder nothing and the bank that wants the money can send it again, while a refused refund leaves the cardholder owing for goods that went back, by a mistake in which the cardholder had no part.
5. **A request from the wrong bank counts toward the request limit.** `card.limit` runs before the route is judged, and a request with the wrong issuer already counts. RQ4: with a limit of 1 the second request, a right one, is refused for the limit; if the first did not count, it would be approved.
6. **A refused charge touches nothing:** the hold stays and ends by its term, and the right bank's copy afterwards is posted as a late charge (RQ6, RQ7). A refused part leaves its number free (RQ11).
7. **The banks' days are the last item of a step.** Chargebacks needs a day's net to be closed after that day's exchanges, so whatever a step does on behalf of a closed day has to be booked before that item. When the TICK of midnight is missing, the next step books the morning into the day before (RQ26). That is stated, not repaired.
8. **What no check sees**, design §9: money owed to a bank that did not claim it; who is owed what stands under the unassigned bank; which of its two causes a code 4 had; a request from the wrong bank that was approved (only the comparison with the oracle finds it, as for a wrong issuer today); a refused charge that was never sent again.

## Changed against the source, and why

- **No mark** on a charge that names another merchant (above). The draft had one.
- **`last_day`** on every PARTY slot. The draft had position and net. Without the day, a net of 0 cannot be told from a day that was not closed.
- **The mark of a refund** is a byte of its own and not a bit of `marks`, which settlement writes at the credit; the bank is known at intake only.
- **A refund is booked to the bank of the merchant that the refund names,** also where the purchase stands under the unassigned bank (RQ22). The draft did not say.
- **VQ6 and VQ7** are mine: the arithmetic of the last closed day (with no net left open behind a step at midnight, added after a planted program that closed the day before it posted passed everything else), and that names, marks and nets do not move between two barriers.
- **The parent's "positions sum to zero across the network"** (R5) gives way to the claim of proof design §19.5.

### What reading the outside sources changed

| Source, read as text | Result |
|---|---|
| Transaction Processing Rules, 9 June 2026: 1.2, 2.1, 2.11.2, 2.13 to 2.13.2, 2.18.1, 2.20, 3.15, 3.15.1 | The acquirer's duties. 2.18.1 has rejected clearing corrected and sent again: the nearest basis for a dead letter. 2.11.2 matches a reversal without naming the bank: the nearest for a reversal that counts |
| Mastercard Rules, 1 December 2026: 5.4.1, 5.8.1, 5.13, 8.1 to 8.5 | Net settlement and daily reconciliation; two customers may settle with each other instead. 5.4.1 has the merchant paid by the acquirer that acquired the sale |
| Search of every text in `mc-docs` for a wrong, other or different acquirer | Nothing says what becomes of a claim by a bank that is not the merchant's. **HR-Q2 to HR-Q7 are house rules** |

Not opened: the Settlement Manual, the clearing specifications, the Chargeback Guide. 12 CFR 1026.12(e)(2) is taken as version 9 cites it.

## Numbers taken

Rules version 19. `ACQUIRER-001` to `057`; `ENGINE-OPS-095` to `100`, `ENGINE-TICK-048` to `052`, `ENGINE-SETTLE-101`, `ENGINE-RUN-244` to `250`; `WORLD-624` to `672`; `PROOF-1430` to `1478`. Mutation kinds 80 to 89, property W25. No draw concern, no stream rank, no record kind, no response code. All counted on this base: versions 6, 8 and 10 to 18 will want the same numbers, and the merge has to renumber.

## Forks taken, for Julian

Written for a specialist who has not seen the project. Each has the reading I took, which is also my recommendation.

1. **A charge names another shop than the approved one. Does the approval say so?** Taken: no; only the incoming file shows it. *Case:* 100.00 approved at shop 77, charged by shop 78 through shop 78's own bank. The cardholder pays 100.00, the bank of shop 77 is owed it, and the table looks as if shop 77 had charged. *Options:* (a) no mark; (b) give the operator that sees both shops two bytes that a later area holds, and move that area's field, which settlement writes, to `42..44`; (c) compare only the banks, in the operator that owns the byte, which would need the approval's bank there before anything is posted. *Basis:* the write permissions in the code. *Reversing:* (b) is a change of two masks and one later page, cheap before that area's text is final and dear after it.
2. **Who is owed that charge?** Taken: the bank of the approved shop. *Cases* (100.00): shop 78 charges, then shop 77's true charge comes: the true one is a repeat of the same part and is dropped. Sender owed: shop 78's bank keeps 100.00 it had no approval for. Approved shop's bank owed: the right bank has the money. If only shop 78 charges, shop 77's bank is owed 100.00 it never asked for. *Basis:* the approval is the one record of who was meant; no source. *Reversing:* one line of settlement, no byte; positions around such charges move.
3. **A charge from the wrong bank.** Taken: refused into the dead letters until the right bank sends it. *Cases* (100.00 approved): never sent again: the cardholder pays 0 and the shop is not paid. Sent again in time: 100.00 to the right bank. The alternative posts it at once and owes the sender or the right bank. *Basis:* rejected clearing is corrected and sent again (2.18.1); no source on a wrong bank. *Reversing:* one check. **Put this one and the next to a specialist first.**
4. **A refund from the wrong bank.** Taken: credited and marked. *Case:* 600.00 on the statement, all returned, refund from the wrong bank: credited, nothing is due; refused and never sent again, the cardholder owes 600.00 for returned goods and a late fee of 25.00. *Basis:* the regulation has the issuer credit a refund and names no such exception. *Reversing:* one check and one bit.
5. **A request through the wrong bank counts toward the limit of requests a month.** Taken: yes. *Case* (limit 1): the first request goes through the wrong bank and gets "no route"; the second, a right one, is refused for the limit. Not counting lets it through. *Basis:* the order of the existing operators, and that a request to the wrong issuer already counts. *Reversing:* the limit's operator would have to know the shop's bank; its bytes stay.
6. **A charge whose request was never recorded.** Taken: owed to nobody by name, for good, also when the record arrives later (RQ13). *Alternative:* move the money when the record comes, which changes the net of a day that may be closed. *Reversing:* a second booking in settlement; chargebacks would have to follow it.
7. **The day of a net is the day of the step that booked it** and not the day stamped on the charge (RQ27). *Case:* a charge stamped 23:50 that is read after midnight's step belongs to the next day. The alternative opens closed days again. *Reversing:* more than one day per slot.
8. **Three banks by default,** and equal shares of the shops. Invented. A setting.

**Not a fork of mine:** that interchange and transfers between banks stay out for good is a proposed line of `NEVER.md` that Julian has not confirmed. Design §12.1 says "none is planned".

## Existing lines changed

163 lines, all in `bound.json` with id, before and after (65 of them `[x]`; no marker moved). Four sorts:

- **Lists of versions,** "7 or 9" to "7, 9 or 19" and the like: 1 of the rules leaf, most of the 109 of the world leaf, those of `ENGINE-RUN`. No meaning changes for an older version.
- **Ended at 18** because version 19 has another rule, each with a counterpart: `AUTH-026`, `LIMIT-028` to `031`, `REFUND-008`, `028`, `054`, `055`, `065`, `078`, `OPS-010`, `OPS-090` to `092`, `TICK-044`, `TICK-045`, `WORLD-541`, `WORLD-614`.
- **An exception for bytes 100 and 101, APPROVAL `40..42` or REFUND byte 2:** `WIRE-040`, `082`, `083`, `106`, `LIFE-042`, `044`, `046`, `047`, `050`, `REFUND-011`, `015`, `016`, `020`, `075`, `OPS-094`, `WORLD-483`, `WORLD-562`.
- **Reworded without another meaning:** `REFUND-012` (the range of REFUND slots no longer ends at `slot_count`).

## Shared-file changes to revisit

- `card-year-design.md`: the slot plan, the areas, one row of decisions, one of sources; "Later decision 3" is gone, since this is it.
- `rules/rules-design.md`: about 27 places. Those that a merge will collide on: the version table, the payload table, the table of what each version adds to a slot, the free room of §12 (WORLD `32..64` free again, APPROVAL `42..48`, payload `38..64`).
- `rules/refunds-design.md` §11 and `rules/approval-parts-design.md`: one sentence each, no change of version to or from 19.
- `engine/engine-design.md` §3 (route) and the lists of kinds; `world/world-design.md` §2, §3.4, §5, §6, §7, §8 and §11 (lists of versions, sets and manifest lines); `proof/proof-design.md` §2 and §11, and the row R5.
- Versions 10 to 18 are treated as unknown everywhere. Each merge below 19 has to add its version to the lists, and lines that say "9 to 18" hold for it unless it says otherwise.

## For the builders

- `src/world/request.rs:9` has the list of kinds by length, and `:62` to `:64` the kinds of each version.
- Version lists in tests that name unknown versions (`tests/wire.rs:343`, `tests/world-params/pay.rs:223` and `:596`, `src/world/mutate/tests/payments.rs:201`, `oracle/tests/payments.rs:154`, `late_fee.rs:1165`, `approval_life.rs:1599`) use 0, 5, 6 and numbers from 257 on. None uses 19.
- `op_scratch[1]` stays 1 or 2; `card.issuer` needs no change for the route. It needs one for `wrong_bank`.
- `LegFields.acquirer` is 0 below version 19, so every recorded stream keeps its bytes.
- The handler writes PARTY slots outside every account's range: the index of what a step has to look at does not cover them, and a closed day writes all of them.

## Not verified

- No Rust was built or run, and no pipeline or oracle exists for version 19. All agreement is between two Python models by one author, on examples written by that author. A misreading shared by both is not excluded; the examples were worked by hand before the models ran on them.
- The pairs with versions 6, 8 and 10 to 18, none of which is on this tree.
- The cost of the PARTY slots and of the added checks. No number is claimed.
- The world leaf's column "Breaks": the script judges W25 only; the others are read off the definitions of W4 to W23.
- The merchants' shares and `Q = 3` against any real figure.
