# sk-disputes: findings folded back

Branch `claude/sk-disputes`, on `07c2ef0`; head in the last line. Documents, two Python models, a generator and vectors. No Rust, no cargo, nothing pushed. `INSPECT-A.md`, `blind-reader-a.md`, `model-a/` and `model-b/` are left as their writers handed them in.

## The law, as opened

eCFR versioner API, issue 2026-12-22. SHA-256 of 1026.13 is `9f1b70e9…`, equal to `card-year-design.md` §8.2.

- **1026.13(e)(1)**: credit "any disputed amount and related finance or other charges, as applicable". Comment 13(e)-1 explains only "as applicable". Comment 13(c)(2)-2 repeats the duty for a creditor out of time. Comment 13(d)(1)-3 leaves alone charges "that would have been incurred even if the consumer had paid the disputed amount".
- **Comment 52(b)(1)(ii)-1.i**, which no finding named: a fee counts as imposed "even if the card issuer waives or rebates all or part of the fee". So 1026.52 permits a credited fee to make the next one a repeat. The text takes the reading for the cardholder and lists it as provisional.

## Blocking findings

| Finding | Closed by |
|---|---|
| Fee on a fee, repeat amount (B1, U3, E1) | `DISP-051` to `-055`, `-061` to `-063`, `-082`: a kept fee `K(i, t)`, computed in ascending statement order. G37 (6,025 credited, 0 owed), G38 (3,600) |
| Several endings in one step (B3, reader F4) | `DISP-081`: each ending is complete before the next. G39 (0 and 500) |
| `WIRE-017` (B2, F1) | Rows for `WIRE-016`, `WIRE-017`, `SETTLE-009` and "Who is bound". E4 |

## Other findings

- **`P(i)` and late payments** (F2, F3, U2, U6, E2, E3, S1): every payment up to the next cut counts, and `DISP-083` raises the credit when the payment comes after the verdict. No later, unrelated dispute collects it. G40, G41, G50.
- **Fee subtracted twice** (S2, U4, E4): `DISP-054` takes off only what is still owed. G42.
- **Found while folding.** (a) A repeat fee charged while the item is in dispute hangs on it in part, so that part is withheld (`DISP-054`, G49). (b) A credited fee no longer raises the next `minimum_due` (`DISP-059`, G48). (c) A late payment no longer lifts a fee whose minimum the credit left unchanged (G47).
- **DV8 is now an equality**, so a program that never credits a fee fails it. DV7 says what each state holds.
- **N1 to N14, reader F1 and F5 to F10, cases 1 to 4**: closed in the text. N1: 1026.7(b)(3) does not ask for the date here; a `closed_day` waits for interest. A verdict overtaken by a late TICK stays as it was, with its price stated.
- **Inputs the models named**: G43 (`DISP-055`), G44 (`X`), G45 (the subtraction), G46 (`>=`).
- **Source claims in `decisions/disputes.md`**: related charges in comment 13(c)(2)-2, the lesser of $50 and what was obtained, the conditions of 12(c), and the sentence that no network document can be opened. The last was corrected from the report of `cite-other`; I did not open the Mastercard document.

## Forks

F1 (how much of an earlier fee is withheld): the whole of what is still owed. F2: the cycle's payments. F3: the step that credits the payment. F4: the past-due mark stays.

## What was run (`gym/card-year/third-model/disputes/`)

| Check | Result |
|---|---|
| `score_a.py`, `score_b.py` on `disputes-examples.md` | A: 54 of 54. B: 53 of 53 (it does not run E4). The 39 old examples kept every value |
| `compare.py 0 1250`, `compare.py 1250 1250` | 2,500 streams, 0 differences; tables compared about every ninth TICK and at the end, both checkers silent |
| `world_without.py 0 1500` | The streams run again without the credited amounts: no kept fee above the fee of that world (1,330 accounts), equal where they must be (68), none left after full credit (70) |
| `misreadings.py 1000` | 20 planted, 20 exposed. By the examples alone: 18, and G50 was then added for one of the other two; I did not rerun that count. The six-statement window rests on the random streams |
| `evidence/v3.py` | 150 streams without dispute legs: `R = 3` equals `R = 4` but for `posted_cycle` |
| `vectors.py check vectors.json` | 240 vectors, 0 wrong |

**One model bug.** B computed the new `minimum_due` after clearing the LEDGER fields; the old examples showed it. No text fork came out of the comparison.

**Limit.** I wrote the new lines and changed both models, so for `DISP-054`, `-055`, `-063`, `-082` and `-083` their agreement is not that of two readers. `world_without.py` is the check that does not use those formulas for its reference. A zero-context reader should see these lines.

## Provisional answers

Eight of the draft, and five new (design §8): late payments count; a fee credited in full makes no repeat; an earlier fee is withheld whole; a later repeat fee is withheld above the first amount; the past-due mark stays. The last does not favour the cardholder. It moves no money, and it has to be settled before anything reports from the mark.

## For the builder

- Compute `K` in ascending statement order. `K(j, i)`, as of the cut of `i`, never changes after that cut; only `K(i, v)` moves.
- `DISP-083` stands between payments and claims. It has work only when a dispute was credited in the current cycle.
- Compute `minimum_due` before `cycle_late_fee` and `cycle_payments` are cleared.
- `INV-036` and `INV-037` allow two amounts where a credit fell in the cycle of the due test.
- No blind reader B exists. `rules-design.md` §12 still calls bit 1 of `flags` and byte 51 free; that changes at landing.

## Breaks

None in built code; nothing here is built.

Head: e54ee8ec0776856a8e39869223993aa1580e411c
