# sk-disputes: for the inspector

Branch `claude/sk-disputes`, commit `07c2ef0`, on `origin/cc/m-a6` with `origin/cc/m-sk-disputes` merged in.
Files, all under `docs/intent/gym/card-year/rules/`: `disputes-design.md`, `disputes-specs.md` (DISP-001 to DISP-080 and the table of version 3 lines that change), `disputes-examples.md` (E1 to E3, G1 to G36; model writers must not see it).
The version 3 files are unchanged.

## Provisional answers
Design §8, all eight on the recommended option. Question 2 is half overtaken: the late fee is already version 3.

## Forks settled while writing
1. Number: rules version 4. The interest draft claims 4 too, and other areas also take record kinds from 6; renumber at landing.
2. 1026.13(e)(1) read at the eCFR: "credit the consumer's account with any disputed amount and related finance or other charges". So the related late fee is credited (DISP-061 to 064). The draft left this for later.
3. By the same words in 13(d)(1), such a fee is also left out of the required minimum while the dispute is open (DISP-054, 055).
4. "Related" is what the due test would not have charged without the credited amount, not the whole fee. Payments made after the due day but before the next close count, because the table has no time for them.
5. A later ending can credit fee money that an earlier one opened up (design §6, second bullet).
6. A late fee charged during a dispute is capped by the reduced minimum, not by `minimum_due`.
7. A credited fee still makes the next fee a repeat; the past-due mark stays.
8. The verdict names no approval. The draft's sentence can be read as saying that both legs do.
9. An upheld verdict of reason 1 below the disputed amount credits only its amount.
10. A refused claim keeps only its state; a verdict may precede its claim.
11. A verdict kept from an earlier window is judged by the last day of the step that takes the claim in.
12. Specs stand in files of their own with a facet DISP, not in `rules-specs.md`.
13. `D` may be 0; default 8.
14. The date of a credit by verdict is in no slot, although 1026.7(b)(3) asks for the date of crediting (design §7).

## Look hardest at
DISP-051 to 056 (which disputes and fees leave the minimum), DISP-063 and 064, and whether the table of changed version 3 lines is complete.
