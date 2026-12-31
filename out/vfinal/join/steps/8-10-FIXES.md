# What was done with the seven findings on steps 8 to 10

The findings are in `8-10-READER.md`. All seven were checked against the text and all seven were right. They are put right in one commit on `cc/line`: `82d410ed`, on `861e6f14`. Not pushed. No file under `crates/`, `conformance/`, `gym/card-year/src` or `gym/card-year/tests` is in it.

| # | Finding | What was done |
|---|---|---|
| 1 | `RULES-WIRE-017` false from version 9 | The exceptions now also name `REFUND.refund_s` (`u32` at byte 12) where `R` is 9 or higher. The line keeps its `[x]`: nothing changed for the versions that are built |
| 2 | `RULES-STANDIN-019` counted refund slots | The upper end is `A × (2 + C + N)`, as in `WIRE-072` |
| 3 | Engine §12.3, the rate bytes at version 7 | The function takes the rules version. `card.edge` and `world::check` both pass it, so `WIRE-076` still holds at version 7. Said in engine §5 and §12.3 |
| 4 | `PROOF-1649`, the gap | New line `PROOF-1657`: with the ingress, VI5 must be reported for the wrong refund programs that RF2, RF17, RF19, RF44, RF47 and RF57 show. Proof §19.4 names them and the row in §19.5 says that it speaks of a checker without the ingress |
| 5 | The floors | World §17.1 and §18.2 say which model counted them (without interest; with version 6's rules below version 10's) and that the oracle decides |
| 6 | `hostile-presented` | Kept as it is. Proof §20.5 has a row that names the nine kinds (65 to 68, 70, 71, 80 to 82) and says why: 80 and 81 close an account for the whole stream, and the floor was found without them |
| 7 | Small points | Proof §11.4 counts thirteen streams, and three of its rows are put right. `FRONT-004` stays. The "—" cells in `front-of-path-design.md` wait for case c |

**How `PROOF-1657` was chosen.** I ran the right and the wrong sums over the examples and compared them at every checkpoint (`checks/vi5_wrong_refunds.py`).

| Example | Checkpoints where the sums differ |
|---|---|
| RF2 | 51 of 61 |
| RF17 | 51 of 61 |
| RF19 | 20 of 61 |
| RF44 | 20 of 92 |
| RF47 | 56 of 61 |
| RF57 | 51 of 61 |
| RF1, RF48 | none, so they are not named |

RF11, RF54 and RF55 were not run. By reading, their wrong programs change no interest sum.

## Waiting for the model task

The reader's hand cases are not examples yet. They stand in `8-10-READER.md` and wait for the joined model:

- a1, a2: interest on a purchase that the network approved;
- b1, b2: interest on refunded money, before and after the close that charges it;
- b3: one late step that posts a purchase, credits its refund and crosses a cycle close. Page 9 names this example as missing;
- c: reversal, refund and clearing that name a refused request.

Items 1 and 2 of the reader of step 7 wait for the same task.

## Checks

All document checks of refunds, parts, interest, stand-in, year change and front of the path passed after the commit, and the front examples (35 of 35, 1,105 values). `joined_check.py` has no errors. No Rust run was made on this commit alone.
