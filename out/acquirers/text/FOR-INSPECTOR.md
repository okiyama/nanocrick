# Rules version 19, acquirers: for the inspector

Branch `cc/acq-text`, base `cc/v9-text` at `c9e66137`, head `aabfb6c0` after the last short round (section "Leftovers" at the end; `00c684b7` closed the fix round, the first inspected head was `1b5f84ab`), not pushed. Worktree `/home/julian/Projects/nanocrick-acq-text`. Documents and Python only: `docs/intent/gym/card-year/` and `gym/card-year/third-model/acquirers/`. Source: `decisions/acquirers.md` on `cc/sk-entry-limits` at `05fed9db`.

## First: who may write what

Settled from the code of the base, not from the drafts.

| Byte | Who writes it | Basis |
|---|---|---|
| APPROVAL `40..42`, the acquirer | Settlement, in the step that first posts something to the approval | `src/settle/settlement.rs`: a handler over the table while the chain is drained. No mask binds it |
| APPROVAL `42`, the mark of a charge that names another merchant | **Nobody can write byte 42.** `card.issuer` may read both merchants and may write `0..32`. There one byte was free, byte 1, and it is taken: bits 0 to 6 by version 10, bit 7 by version 20. `card.limit` owns `40..48`, may not read the merchant at `12..16`, and stands before the issuer. Settlement never sees the charge | the masks in `src/ops/*.rs` and the engine text of version 5 |

So there is **no mark**, for want of room and not because it is impossible: such a charge is posted, and only the input tells it apart. **Byte 42 goes back.** Fork 1 has the price of a mark.

**For the allocation page**

- Mark of a refund from the wrong bank: **REFUND byte 2, bit 0** (`wrong_bank`), written by `card.issuer` at the first `REFUND`. Bits 1 to 7 are zero and checked.
- The acquirer in the payload: **bytes `36..38` on all five kinds** (`AUTH_DECIDE`, `AUTH_RECORD`, `CLEARING`, `REVERSAL`, `REFUND`), record bytes 100 and 101. On the base they have to be zero on all five, and a record with another value there is dead-lettered (`WIRE-082`, `LIFE-044` and `REFUND-015` for the later kinds).
- Invariants **VQ1 to VQ9**, house rules **HR-Q1 to HR-Q8**, facet `ACQUIRER`, examples `RQ`.

## What to read

`rules/acquirers-design.md`, `rules/acquirers-examples.md` (RQ2, RQ4, RQ6 to RQ10, RQ13, RQ16, RQ18, RQ22, RQ25 to RQ28), `rules/acquirers-specs.md`, `decisions/acquirers.md`; then engine design §13, world design §17, proof design §19, each with its lines at the end of the specs file.

## What was run before the inspection

At `1b5f84ab`. The counts at the present head are in "Fix round".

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
8. **What no check sees**, design §9: money owed to a bank that did not claim it; who is owed what stands under the unassigned bank; which of its two causes a code 4 had; a request from the wrong bank that was refused under another code (one that was approved is found by VQ9, with the input at hand); a refused charge that was never sent again.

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

Rules version 19. `ACQUIRER-001` to `060`; `ENGINE-OPS-095` to `100`, `ENGINE-TICK-048` to `052`, `ENGINE-SETTLE-101`, `ENGINE-RUN-244` to `250`; `WORLD-624` to `673`; `PROOF-1430` to `1479`. Mutation kinds 80 to 89, property W25. No draw concern, no stream rank, no record kind, no response code. All counted on this base: versions 6, 8 and 10 to 18 will want the same numbers, and the merge has to renumber.

## Forks taken, for Julian

Written for a specialist who has not seen the project. Each has the reading I took, which is also my recommendation, and the inspector's view beside it.

1. **A charge names another shop than the approved one. Does the approval say so?** Taken: no. *Case:* 100.00 approved at shop 77, charged by shop 78 through shop 78's own bank. The cardholder pays 100.00, the bank of shop 77 is owed it, and the table looks as if shop 77 had charged. Only the incoming file shows it, and no invariant notices it. *The reason is room:* the operator that sees both shops may write bytes 0 to 31 of an approval, and the last free one, byte 1, is taken by versions 10 and 20; of byte 0, `legs`, bit 2 is held for stand-in and bits 6 and 7 for kinds of authorization (version 13). *The other branch:* a mark. It needs a byte that this operator cannot write today (bytes 46 and 47, which kinds of authorization hold), or a change of the layout of version 10 or 20. *Reversing:* cheap before those texts are final, dear after. **Inspector:** acceptable on that ground. Objection to expect: a real issuer sees the shop's name, the cardholder disputes the charge, and a later area for disputes cannot tell this case from the table.
2. **Who is owed that charge?** Taken: the bank of the approved shop. *Cases* (100.00 approved for 77):

   | Charges | Cardholder pays | Shop 77's bank is owed | If the sender were owed |
   |---|---|---|---|
   | 78 alone, 100.00 | 100.00 | 100.00, never asked for | 78's bank 100.00 |
   | 78, then 77's true one with the same part number | 100.00 | 100.00 | 78's bank 100.00, 77's bank nothing |
   | **78 for 0.01, final, then 77's true 100.00 with the same part number** | **0.01** | **0.01; its claim is gone, and no dead letter says so** | 78's bank 0.01, 77's bank nothing |
   | 78, then 77 with the next part number | 200.00 | 200.00 | 100.00 each |

   *Basis:* the approval is the one record of who was meant; no source. *Reversing:* one line of settlement, no byte. **Inspector:** right for a model in which only the approval says who was meant. Objection to expect: in practice the bank that presents is paid, and errors are put right between the banks afterwards (Transaction Processing Rules 2.20). A specialist should see the third row.
3. **A charge from the wrong bank. For a specialist.** Taken: refused into the dead letters until the right bank sends it. *Cases* (100.00 approved): never sent again: the cardholder pays 0 and the shop is not paid. Sent again in time: 100.00 to the right bank. The alternative posts it at once and owes the sender or the right bank. *What the published rules say:* a customer corrects and sends again what was rejected "as appropriate" (2.18.1), a duty of the sender and no promise that the charge comes; nothing on a wrong bank. *Reversing:* one check. **Inspector:** agrees; the cheaper one to reverse. Objection to expect: the network would reject such a message before the issuer sees it.
4. **A refund from the wrong bank. For a specialist.** Taken: credited and marked. *Case:* 600.00 on the statement, all returned, refund from the wrong bank: credited, nothing is due; refused and never sent again, the cardholder owes 600.00 for returned goods and a late fee of 25.00. *What the published rules say:* the issuer posts a refund within a day of its clearing (2.13.2, the strongest basis), and the regulation has it credited within 3 business days (12 CFR 1026.12(e)(2)); neither names an exception for a wrong bank. *Reversing:* one check and one bit. **Inspector:** agrees. Objection to expect: an issuer credits what the network delivers and has no list of which bank serves which shop.
5. **A request through the wrong bank counts toward the limit of requests a month.** Taken: yes. *Case* (limit 1): the first request goes through the wrong bank and gets "no route"; the second, a right one, is refused for the limit. *Basis:* the order of the existing operators, and that a request to the wrong issuer already counts. *Reversing:* the limit's operator would have to know the shop's bank; its bytes stay. **Inspector:** consistent. Objection to expect: a cardholder loses a request by another's mistake.
6. **A charge whose request was never recorded.** Taken: owed to nobody by name, for good, also when the record arrives later (RQ13). *Alternative:* move the money when the record comes, which changes the net of a day that may be closed. *Reversing:* a second booking in settlement; chargebacks would have to follow it. **Inspector:** acceptable. Objection to expect: the charge itself names the shop, so in reality the creditor is known.
7. **The day of a net is the day of the step that booked it** and not the day stamped on the charge (RQ27). *Case:* a charge stamped 23:50 that is read after midnight's step belongs to the next day. The alternative opens closed days again. *Reversing:* more than one day per slot. **Inspector:** no objection expected.
8. **Three banks by default,** and equal shares of the shops. Invented. A setting. **Inspector:** the same.

**Not a fork of mine:** that interchange and transfers between banks stay out for good is a proposed line of `NEVER.md` that Julian has not confirmed. Design §12.1 says "none is planned".

## Existing lines changed

186 lines, all in `bound.json` with id, before and after (81 of them `[x]`; no marker moved). Four sorts; the 15 of the fix round are lists of versions and bounds, named there:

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

## Fix round

After `../text-inspect/INSPECT.md`. **No rule changed:** no outcome of any record or step is another one. New are one invariant (VQ9), seven examples and texts that say more exactly what was already so. Commits `ca2070f9` (B1, B2) and `00c684b7` (the rest).

### Each finding

| Finding | What was done |
|---|---|
| **B1** | Taken, all four places (`WORLD-506`, `WORLD-521`, world design §6, `PROOF-1417`). The cause was mine: my script compared only the lines I had listed as changed. `versions_check.py` in this folder now lists every requirement line, and every sentence of a design, that speaks of versions and does not name 19; what I have read stands in `versions_read.json`. I read all that exclude versions (215), list them (48) or say "or higher" (368), and 275 design sentences. **It found two more false lines:** `WORLD-287` ("none for any other value but 5", false at 7, 9 and 19) and `ENGINE-TICK-031` ("4 or higher" for a step that version 7 changes, now 4 to 6); and sentences in proof design §17.1 and §18.1 and world design (`WORLD-383`, `521`, `599`). Of the 1,975 or so lines that name no version I read 234, those on slots, payload, merchants and kinds; the others were not read one by one then; "Leftovers" has the reading since. Decisions and examples are outside the script |
| **B2** | Taken in the form of version 9's final text, with 19 added, at the same places. `WORLD-007`, `WORLD-100`, `PROOF-1196`, `PROOF-1242` are bounded for 19 here |
| **N1** | Taken. Rules design §9 and §13, engine design §13.1 and decision choice 7 now give room as the reason and state the price of a mark. Fork 1 above |
| **N2** | Taken as VQ9 (`ACQUIRER-058`): of each approved request the first accepted `AUTH_DECIDE` named the right issuer and came from the right bank. It needs the ingress, like VQ8. It names "answered as any other" on 13 of the 20 streams judged and "leaves its number free" on 11. It misses a wrong-bank request that would have been declined anyway |
| **N3** | Taken: RQ39 (one cent) and RQ40 (both charges), a table in design §6.2, two rows in the decision |
| **N4** | Taken: RQ41, a rule sentence in §7.1, an entry in §9 |
| **N5** | Taken. 34 planted images and 3 changed requests in place of 11 images. `acquirers_check.py clauses` takes 41 clauses out of the checker one at a time: each is noticed |
| **N6** | Taken with B2: `WORLD-625` names its sections. New `WORLD-673` is the sister of version 9's line on unknown kinds |
| **N7** | Taken: 2.20 in the table of sources, in §12.1 and in the decision; 2.1 and 2.18.1 are stated more narrowly, 2.13.2 as the strongest basis for the refund |
| **N8** | Taken with B2 |
| **N9** | Taken: rows with bank 259 in RQ31, and RQ42 with 700 banks and merchant 1,000,000. The issuer in blocks stays hidden to the examples, which have two accounts; it is as old as version 1 |
| **N10** | Taken: `acquirers_prose.py` also checks the signs of §7.2, the bound of `Q`, the slot formulas, code 4, the closed day and the three CRCs, and says in its head what only a person reads |
| **N11** | Taken: the plain sentence stands in design §9 and in the decision |
| Two untested misreadings | A refund booked only up to its purchase (RQ43) and a wrong-bank request approved once the account has a balance (RQ44) are examples and planted misreadings. RQ45 is the refund after a full reversal |
| A dead letter by the issuer's operator (place 3) | The decision names it. That another operator than `card.edge` can reject is **not tested** |
| Mid-year (place 9) | Taken: a change into 19 is *not possible*, since the table is longer, and not merely not offered; a later change from 19 to a version with the same slots is not ruled out |

Refused: none. All findings held when I checked them.

### Counts at the head

Run once, on 31 December 2026 between 15:31 and 16:08, after the suspension of the machine, on the files of this head.

| Check | Result |
|---|---|
| `examples` | 45 of 45 in both models, 1,094 values each; no invariant violated |
| `raised`, `dropped` | 677 numbers and 359 rows, one at a time: 0 not noticed |
| `planted`, `clauses` | 34 images and 3 changed requests report what the table says and nothing else; 2 wrong tables pass, as the design says; 41 clauses taken out, 0 not noticed |
| `misreadings 40`, in two shares | 54 of 54 (49 and 5 new) show on a stream of 40 and break an example. 3 pass every invariant |
| `compare 150 0` and `150 150` | 374 streams (344 at version 19), 128,050 records, 24,087 barriers, 4,128 restarts: 0 differences, 0 violations |
| `beside 200` | 200 streams, 64,536 records: 0 differ from version 9 but in the allowed bytes |
| `write 100`, `vectors` | 100 vectors, 0 differences, 9.6 MB. One stream in ten now has 700 banks |
| `acquirers_world.py`, `judged`, `attacks` | the floor holds; version 19 equals version 9 but for the allowed bytes, no invariant violated; the ten kinds act as before |
| `acquirers_prose.py` | right; 312 numbers and 57 signs and numbers of rules changed one at a time, 0 not noticed |
| `lines_check.py` | 2,998 lines before, 3,175 now, 177 new, 178 of the base reworded (73 of them `[x]`), all in `bound.json`; no id twice or lost, no marker changed |
| `sections_check.py`, `versions_check.py` | 263 references, 0 empty; 0 to read in the classes `exclude`, `list`, `higher`, `design` |

**Rust: not run in this lane.** No file outside `docs/intent/gym/card-year/` and `gym/card-year/third-model/acquirers/` differs from the base. Neither passage that a Rust test reads was changed (proof design §6.6; the lines of `world-specs.md` that name scale `release`). The lines of proof §19.3 and §19.4 now say 43 streams and more images, for the builders.

### For the joining step

Read at version 9's final head `0a0e6de1` and on `cc/line` at `19c16cfe`.

| Line | At `0a0e6de1` | On `cc/line` |
|---|---|---|
| `WORLD-007`, `WORLD-100` (the length of the table without refund slots) | not bounded | **not bounded** |
| `ENGINE-TICK-031` ("4 or higher" for the step of `approval-life-design.md` §5) | false from 7 on | **unchanged** |
| `PROOF-1196`, `PROOF-1242` | not bounded | bounded to 7 |
| `WORLD-287` | false at 7 and 9 | repaired |

- **Take 19 into every list.** `WORLD-506`, `WORLD-521` and `PROOF-1417` stand on `cc/line` under other numbers, since its lines were renumbered. `python3 -B versions_check.py exclude|list|higher|design` finds what a merge leaves out, once its path points to the merged tree.
- **`RULES-WIRE-017`** omits `REFUND.refund_s`. Version 19 has no field that depends on the time of a record, so it adds nothing to that repair.
- **`RULES-STANDIN-019`:** the range on `cc/line` ends at the last APPROVAL slot, so refund slots and PARTY slots are both outside it, and an advice addressed to a PARTY slot is a dead letter, as `ACQUIRER-014` wants. Nothing to add.
- **`ACQUIRER-015`** lists the kinds that version 19 knows on this base: 7 and 10 to 18's kinds have to join it.
- **Ids taken twice:** `ENGINE-TICK-048` and `049` and `WORLD-624` are also version 9's; all of `WORLD-624` to `673`, 45 of `PROOF-1430` to `1479`, `ENGINE-OPS-095` to `099`, `ENGINE-TICK-051`, `052` and `ENGINE-RUN-244` to `250` are also in use on `cc/line`. Nothing was renumbered here. World design §16.4 leaves out version 9's sentence that cites its `WORLD-624`.

### Still not verified

No pipeline or oracle for version 19. Both models, the examples and the checker have one author; the inspector's third model agrees with them on the 38 first examples, and has not seen RQ39 to RQ45, VQ9 or the new images. Three misreadings pass every invariant; the examples and the comparison of the outputs catch them: a wrong-bank charge that vanishes without a dead letter, the bytes behind the bank's number (1 stream of 40), and a bank's number read as one byte (1 of 40).

## Leftovers

After "Second look" of `../text-inspect/INSPECT.md`. One commit, `aabfb6c0`. No rule, model or marker changed.

### Lines that name no version

The 1,741 are 1,705 requirement lines and 36 paragraphs of the specs files.

| Leaf | Read whole | Not read |
|---|---|---|
| rules, engine, world | 706 of 706 | 0 |
| paragraphs | 36 of 36 | 0 |
| proof | 376 of 999 | **623** |

None is left read in part. The 376 were picked by words (parameter, approval, account, statement, refund, slot, merchant, issuer, operator, dead letter, oracle, exit 64 and the like). The 623 name none of these and are about files, kills and locks; nothing is claimed for them. `versions_check.py none` lists them.

| False or incomplete at 19 | Repair |
|---|---|
| `RULES-SETTLE-051` to `054`, **and `055`**, which the second look took for true | "every `AUTH_DECIDE` from the right bank" where `R` is 19 or higher. Run in model A: with the right bank all five hold; with bank 0 or 1 the request gets code 4 and each fails. In `055` the approval is then `DECLINED` with `response` 4 and flags 1. `STMT-033` and `034`, on the same stream, hold either way |
| `RULES-WIRE-084`: a `CLEARING` is not rejected for any value of `merchant` | excepts the comparison of `ACQUIRER-011` |
| `WORLD-005`, `WORLD-216` and three places of world design: the lists of sections with accepted values end at §16.1 | §17.1 added, where `acquirers` stands |
| `RULES-WIRE-017` | version 9's fault, already listed; 19 adds nothing |

**The miss was mine:** I had marked `WIRE-084`, `WORLD-005` and `WORLD-216` as read in the fix round.

**Design sentences that name no version were not read:** 5,823 lines. I searched them for "merchant" and "no route" only, and found four false places, now repaired: "carried, not interpreted" for `merchant` in rules design §3.2; the first test of the credit decision in rules design §5.3 and in `mid-year-rule-design.md` §5.3; and HR-24, whose list of versions lacked 19.

### The other points

- **Bits 6 and 7 of `legs`** are held for kinds of authorization, bit 2 for stand-in. Said in rules design §9, engine design §13.1, decision choice 7 and fork 1.
- **`ACQUIRER-051` is three behaviours, not two:** the bank stays (`051`), the mark of a refund stays (`059`), the nets explain the positions (`060`). All are VQ7.
- **Two small notes taken:** `ACQUIRER-057` says which slot is named for VQ7 and VQ8; `ACQUIRER-058` says that an approval without an accepted `AUTH_DECIDE` violates VQ9, as both checkers already report.

### Version 19 under 20 and 21, for the joining agent

Read against `cc/line` at `30b58cd5`, where each version contains the lower ones. By reading only; no stream was run at 20 or 21. My count is 43 lines, since I also list the ones that belong to version 19 by name.

**Changed here to "19 or higher"** (or "lower than 19"): they hold at 20 and at 21 as they now stand.

| Line | At 20 and 21 |
|---|---|
| `ENGINE-RUN-244`, `245`, `247` | hold; PARTY slots stand after the REFUND slots at every later version |
| `WORLD-627`, `628`, `629`, `643`, `644`, `653` | hold; in the world leaf `cc/line` writes such bounds as lists, "19, 20 or 21" |
| `WORLD-633` | holds, as long as no draw of 20 or 21 looks at `acquirers`; the evidence value does not cover bytes 100 and 101 |
| `WORLD-647`, `648` | hold; **W25 is taken on `cc/line`** and needs another number |
| `PROOF-1431`, `1448` | hold |

**Left at 19, not true or not enough at 20 and 21**

| Line | At 20 | At 21 | What to write |
|---|---|---|---|
| `ACQUIRER-003` | needs `Q` in the acceptance | as at 20 | `ENTRY-001` and the line for 21 gain `Q` and the longer table |
| `ACQUIRER-015` | false: 7, 12 and 17 are known | false | drop it; `STANDIN-105` ("17 or higher") says it. **Already false at 19 once 17 is below it** |
| `ACQUIRER-022` | false for bit 2 | false | drop it; `REFUND-023` keeps bits 6 and 7 zero. Also false at 19 on the line |
| `ENGINE-RUN-246` | by `RUN-491` as at 17 | as at 20 | at 19 "what it gives at version 17" |
| `ENGINE-RUN-248` | byte 1, AUTH and LEDGER differ | as at 20 | at 19 "as at version 17" with `acquirer` and `wrong_bank`; 20 adds to 19 |
| `WORLD-642` | the line is written, not at that place | as at 20 | the lines of version 10 already follow `refund_days_max`; give `acquirers` a place behind those of 17 |
| `WORLD-645` | the line has to be written | the same | "19, 20 or 21, and not at any other number"; "19 or higher" would write it for unknown numbers |
| `WORLD-646`, `673` | false: more kinds, more payload bytes | false, also `secondary_value` | the forms of 20 and 21 gain payload bytes 36 and 37; at 19 the form of 17 with these two bytes |
| `WORLD-630` | `Rules::acquirers` has to give a number | the same | `V20` and `V21` carry it; at 19 "its `V17` for 17" |
| `WORLD-649` | the kinds of 19 have to be in the list | the same | the chain 17, 19, 20, 21; **kinds 80 to 89 are taken on `cc/line`** |
| `PROOF-1432` | `acquirers = 3` is also needed there | the same | "19 or higher", for a set below 19 |
| `PROOF-1447` | the oracle has to take `acquirers` | the same | a line of 20 and of 21, like `ACQUIRER-003` |

**Left at 19 because they are about version 19 itself;** 20 and 21 have or need lines of their own and change nothing in these: `ACQUIRER-005`, `ENGINE-RUN-249`, `PROOF-1435` (another version is refused), `WORLD-624`, `625`, `626`, `636`, `PROOF-1430`, `1437`, `1456`, `1461`, `1475` (set, fixture, flag, streams and counts).

**Comparisons of 19 with 9:** `ACQUIRER-006`, `WORLD-632`, `WORLD-651`, `PROOF-1459`. Nothing to do for 20 and 21, but on the line 19 contains 10, 12 and 17, so the other side has to be 17. The same holds for `WORLD-625` and `626`, and for `ACQUIRER-020`, `021`, `025`, `029`, `042` and `044`, which are bounded "19 or higher" and take the rest from a line "for `R = 9`"; `ACQUIRER-009` and `054` point to lines of version 9 in the same way.

**Lines on `cc/line` that 19 makes false**

| Line | Why |
|---|---|
| `FRONT-005`, `FRONT-010` | record bytes 96 to 127 of the two authorization legs have to be zero; from 19 on 100 and 101 are the bank |
| `ENTRY-003`, `ENTRY-004`, `ENTRY-005`, `ENGINE-RUN-493` | compare 20 with 17; with 19 between them it has to be 19 |
| `WORLD-798` | the length of the table without PARTY slots, also for 20 and 21 |
| `SETTLE-051` to `055`, `WIRE-084`, `WORLD-005`, `WORLD-216` | as above; the sections have other numbers there |

This list comes from the lines I met while judging mine, not from a full reading of `cc/line`.

**The three wrong lines of `cc/line`** go to the joining agent: `WORLD-007` and `WORLD-100` have no bound for refund slots, and `ENGINE-TICK-031` has to say **"4 or 5"** there, not "4 to 6" as here, since version 6 is on the line.

### Checks at `aabfb6c0`

| Check | Result |
|---|---|
| `lines_check.py` | 2,998 lines before, 3,177 now, 179 new, 186 of the base reworded (81 of them `[x]`), all in `bound.json`; nothing else reported |
| `sections_check.py`, `versions_check.py` | 297 references, 0 empty; 0 to read in `exclude`, `list`, `higher`, `design`; 623 in `none` |
| `examples` | 45 of 45 in both models, 1,094 values each |
| `planted`, `clauses`, `acquirers_prose.py` | as at `00c684b7`; 0 not noticed |

The streams were not run again, since no model changed. No Rust was run. Of the lines of `world-specs.md` changed here none names scale `release`, and proof design §6.6 is untouched.
