# sk-stand-in: for the inspector

Commit `658499a` on `claude/sk-stand-in` (from `origin/cc/m-a6`). Files in `docs/intent/gym/card-year/`:

- `rules/stand-in-design.md`, `rules/stand-in-specs.md` (`STANDIN-001` to `087`), `rules/stand-in-examples.md` (S01 to S45; **withhold this one from model writers**)
- `decisions/stand-in.md`, the draft, copied unchanged

Model writers need `rules-specs.md`, `rules-design.md`, `stand-in-specs.md`, `stand-in-design.md`. The table at the end of the specs names the 26 lines of `rules-specs.md` that are replaced at `R = 4`.

## Provisional answers
Design §11: options 1A, 2A, 3A, 4A and "yes" to the draft's five questions.

## Forks I settled
Design §12, with reasons. The ones that change bytes:
1. Wrong issuer and late: code 4, not stand-in.
2. A late request overtaken by a higher number is declined (code 6), though never answered before.
3. An approval beyond the 16-entry log uses the limits up, and is neither logged nor emitted (the draft says so; the reason is in §12).
4. The day before the range shares its limits with the first day.
5. The advice's amount is range-checked and then ignored.
6. `answer_ms` on `AUTH_RECORD` is accepted and ignored.
7. Legs that disagree on a stand-in approval do not count in `recon_breaks`.
8. Numbers: version 4, record kind 6, `legs` bit 2, codes 5 and 6. Other drafts want some of these (design §8). `mid-year-rule` claims code 5; `rules-design.md` §12 plans interest as version 4.
9. Ids use a facet of their own, `STANDIN`, so parallel branches cannot collide.

## Known tension
`decisions/stand-in.md` §1 and §6.1 say no text on stand-in could be opened. Design §10 contradicts it. The draft was left as its author wrote it.
