# Rules version 4 (expiry): what is settled

Source of the rulings: `out/rulings/RULINGS-LIST.md` items 2.1, 2.6 and 5, all accepted by Julian on 28 December 2026 ("Go ahead with your recommendations"). "Working" marks a reading by the coordinator that Julian has not seen; each is to be listed for him.

## Ruled

- Approval life is split. **Expiry alone is rules version 4.** Reversal and clearing in parts come later as version 7, after Julian has read Mastercard 2.8 to 2.10.1.1; nothing of them is built or specified now.
- One rules version per area; numbers by landing order (3 late fee, 4 expiry, 5 request limit, 6 stand-in, 7 reversal and parts, 8 interest, 9 disputes).
- L1: a run never forgets an approval (no slot reuse). L3: the term is seven days for every merchant, as a run parameter. L4: a clearing after expiry is posted in full, even over the limit, flagged `AFTER_END`. L6: no timer library in the engine first; the rules say when an approval expires, not how a program finds it.
- Expiry is taken "as written apart from version bounds": wherever the provisional text says "version 4" for what must hold at every later version, it says "4 or higher"; where it says "differs from version 3" it names the version before.
- Expiry claims no record kind, no response code, no `legs` bit of another area and no STATEMENT flag. Its facet keeps the name `LIFE` (`NC-GYM-CARD-RULES-LIFE-…`).
- The recorded digests and texts of versions 1, 2 and (once pinned) 3 do not move.
- Every corrected text gets one fresh inspection before code.

## Working (coordinator's readings)

- The tree holds the text of version 4 only. Of reversal and parts, the decision document `decisions/approval-life.md` records what was ruled and under which conditions; no design section, requirement line, example, model code or vector for them enters the tree until their version is built. Their provisional text stays on `origin/claude/sk-approval-life`.
- Version 4 stands on version 3 as `cc/v3` has it (late fee, overtaken payments credited, `payments_owed`), not on the older text the provisional branch was written against.
- Requirement numbers outside the facet `LIFE` are the next free ones on the base: PROOF from 1191, WORLD from 369, ENGINE-OPS from 055, ENGINE-RUN from 205, ENGINE-TICK from 031. Version 3's remaining lanes add no new numbers; if one does, it takes numbers after version 4's.
