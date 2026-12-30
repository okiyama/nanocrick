# Inspection of the text of rules version 9: merchant refunds

Branch `cc/v9-text`, commits `8836746e..c9e66137`, base `cc/v7-text`, read on 30 December 2026 by an inspector who had not seen the work before. "Page" means the author's `FOR-INSPECTOR.md`.

## Verdict: DO NOT MERGE

Three places in the engine and world leaves still say that no rules version above 7 exists (findings 1 to 3). One of them is a requirement line that contradicts a new one. All three are edits of a few words.

The refund rules themselves are sound. The author's two models and mine give the same tables on everything that was run, and every worked example is right. Once the three places are corrected, no second inspection of the rules is needed: `lines_check.py` and a look at the changed lines will do. The lanes for `rules/` and for the oracle, which read `refunds-*.md` alone, meet none of the three.

One defect of the base also applies here: finding 1 of the inspection of version 7 (no requirement line says any more when the term of an approval starts). `cc/v7-text` still stands at `8836746e`, so it is open at version 9 as well. It has to be closed on `cc/v7-text` and brought over, not repaired twice.

## Blocking

**1. Two requirement lines contradict each other about `Rules::of(9)`.**

- Place: `world/world-specs.md`, `WORLD-304` (marked `[x]`) and `WORLD-558` (new).
- What is wrong: `WORLD-304` says that `Rules::of` returns an `Unknown` "for 0, 6 and any number above 7". `WORLD-558` says that it returns a `V9` for 9. `WORLD-304` is not among the 132 changed lines.
- How known: I searched all four specs files for lines that enumerate the accepted versions and read each. This is the only one left behind.
- Smallest change: "for 0, 6, 8 and any number above 9".

**2. The introductions of two specs files leave version 9 out of the scope of their lines.**

- Place: `engine/engine-specs.md`, third paragraph; `world/world-specs.md`, third and following paragraphs.
- What is wrong: the engine file says that `R` is "1, 2, 3, 4, 5 or 7" and that "a line that names no value of `R` holds for all six". It defines `REVERSAL` for a run with `R` 7 only. The world file says that a line that names no version holds for 1, 2, 3, 4, 5 and 7, and it defines payment, limit, reversal and the settings as things of versions up to 7. More than half of its 616 lines name no version. Read as written, none of these lines is required of a version 9 program, and there is no record kind `REVERSAL` in one.
- What softens it: world design §16 says "Everything above holds for it as it does for version 7", and the proof file has such a sentence in its §11. The engine leaf has none.
- Smallest change: put 9 into the lists ("holds for all seven"; "7 or 9" for `REVERSAL`), and give the engine file the sentence that the proof file has.

**3. The list of refusals would refuse every version 9 manifest.**

- Place: `world/world-design.md` line 575, in §6.1.
- What is wrong: the reader refuses "a line of the version 5 additions when `rules_version` is neither 5 nor 7". A version 9 manifest has these lines (§6.1, *Version 5 additions*; `WORLD-425`, `WORLD-426`). The bullets for versions 2, 3, 4 and 7 around it were changed, this one was not.
- Smallest change: "is none of 5, 7 and 9, and the lack of one when it is".

## Not blocking

**4. A wrong program passes every example and every invariant.** I planted this in the author's model A: refunds without a link also use up what a purchase has left, so a later refund that names the purchase gets too small a new part. No example shows it and no invariant sees it. It showed on 5 of 30 of the author's streams@VEC1@. The text is clear (`T` counts the refunds that name the approval). A new part that is too small asks for less than is due, so a fee is lost. Change: one more example (a new purchase, an unnamed refund, then a refund that names the purchase), and a row in design §9.

**5. The table of wrong programs in design §9 is not complete.** Besides the one of finding 4, "refunds are credited after the closed days of the step" and "the new part is taken before the old one is looked at" pass every invariant. The first is caught by RF12, RF15, RF26 and RF27, the second by RF17 to RF19, RF21, RF44 and RF48. Change: add the rows, or begin with "among them".

**6. What RX1 does not try.** Each of these errors passes all 62 examples:

| Planted error | Author's streams that show it |
|---|---|
| A refund stamped exactly `END_NS` is accepted | 0 of 40 |
| The timestamp has no lower bound | 0 of 40 |
| A refund stamped before `START_NS`, on the day before the range, is refused | 2 of 40 |
| `secondary_value` is not looked at | 9 of 40 |
| Bit 0 of `record_flags` is not looked at | 9 of 40 |
| The greatest amount, 99,999,999, is refused | 8 of 40 |
| A refund whose `issuer` is not that of the account is refused | 0 of 30 |
| Crediting ends at the first unused refund number | 10 of 30 |
| `OVER_REFUNDED` counts only the refunds of the same cycle | 7 of 30 |
| `OVER_REFUNDED` is also set on the earlier refunds of the purchase | 12 of 30 |

The lines require the right behaviour in each case. @VEC2@ Change: a few rows in RX1, two of them accepted records with the bounds of amount and time and a foreign issuer, and one example that leaves a number out.

**7. What interest needs of this area does not say how it meets version 8's late steps.** Version 8 takes the purchases that a late step posts out of the days before that step (its `u`). Need 2 of design §11 takes the new parts of refunds off the same sum. If a purchase and its refund stand in one step that closes several days, both are subtracted: with 30,000 owed, a purchase of 20,000 and its refund of 20,000, each closed day counts 10,000 instead of 30,000. None of the ten pair examples has this case. Change: say in need 1 or 2 that new parts are first taken off `u`, and add the case as an eleventh pair example. This belongs to the merge with version 8.

**8. What the next areas are told is not enough for two of them.**

- *Chargebacks:* the allotment asks for one figure for what is left of a purchase. Design §11 does not have the area at all. The figure can be derived (`posted` less the sum of `refund_amount` over the refunds that name the approval, never below 0), but whether waiting refunds count, and that unnamed refunds are not in it, is not said. The table in `rules-design.md` §12 gives REFUND `28..32` to disputes; the allotment gives it to chargebacks.
- *A second rate:* the text does not say which of two balances an old part, an excess or an unnamed refund gives back.
- *Disputes:* "the refund goes first" is precise enough to build on.
- *Payout and take-back:* "V2 to V4 need a term" is right. For a take-back it is not said whether `new_part` of the later refunds is worked out again after one of them is withdrawn.
- *Acquirers:* the 48 zero payload bytes are named; enough.

**9. Sentences of the world design that contradict changed lines.** Line 33, "Six rules versions" and its list, lacks version 9 and the set `refunds`. Line 1345, "They are drawn from in version 7 worlds only", and line 1362, "The reader refuses the eight at another version" and "`to_bytes` writes them at version 7 alone", contradict `WORLD-506` and `WORLD-510`, which now say 7 or 9. §16.5 says that every other kind makes the same bytes at versions 7 and 9; `WORLD-604` also excepts `wrong_slot_kind` and `slot_out_of_plan`, rightly.

**10. Sentences in other places.**

- `rules-design.md` line 671: VP1 to VP8 are not evaluated "in a run with `R <= 5`". True, but the line before it says 8 for VR1 to VR8; the two were not brought together.
- `ENGINE-TICK-022` was narrowed to versions 2 to 8. No line says for version 9 that the due test of a day comes before its cycle close when both fall on one day in a hand-made table. `REFUND-046` covers it, `ENGINE-TICK-026` stays unbounded beside it.
- `ENGINE-RUN-004` lists the run parameters that no option may carry. `F` is not in it.
- Design §12 says of rule 3.14.1 "by chip, or by magnetic stripe". The table there lets only a magnetic stripe purchase of the dual message kind go without an authorization.
- Two silences of the first review are still open: whether a payment can be returned after a refund, and that a fee or interest given back by the issuer is no refund here. The second follows from the word "merchant" in design §2; the first is nowhere.
- `WIRE-084`, `WIRE-085` and `WIRE-115` name the kinds of record without `REVERSAL` and `REFUND`; `REFUND-016` says what holds for refunds.
- The page says that draw concern 16 collides with version 8. Version 8 uses 17 and 18. Number 16 collides with version 6.

**11. No script reads the requirement lines, the world leaf or the engine leaf.** Of 28 errors that I planted in the text, 3 were noticed (see below). The author's prose check is good for what it covers: the tables of the examples, the numbers in the examples' sentences, the equations, and three tables. It does not read outcomes stated in words, the head of the examples file, the option table of the decision, proof design §18.1, §18.3 and §18.6, or any number in a requirement line. These rest on reading. I read them and found them right, except where this page says otherwise.

@REST@
