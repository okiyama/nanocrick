# For the inspector: life of an approval

Commit `2495dcfbfd995610bc0dc3ffa55202bcea6d9b3c` on `claude/sk-approval-life` (base `origin/cc/m-a6` plus a merge of `origin/cc/m-sk-approval-life`). Nothing pushed.

Files, all under `docs/intent/gym/card-year/rules/`: `approval-life-design.md`, `approval-life-specs.md` (LIFE-001 to LIFE-118), `approval-life-examples.md` (52 examples). Model writers get the specs files and not the examples.

## Provisional answers (table in design §9)

1. A run never forgets an approval. 2. Expiry is version 4; reversal and parts are version 5. 3. Seven days for every approval, a run parameter. 4. A clearing after the expiry is posted in full and flagged. 5. Refunds are an area of their own. 6. No engine timers.

## One departure from the draft

Draft §4 says a posted part renews the term. The text does not: the term runs from the step that confirms. Transaction Processing Rules 2.8, 2.9 and 2.10.1.1 count the period from the approval, and only a further preauthorization extends it. Cost: while an approval is open, `settled_s` does not show its last posting. This is not one of the draft's six questions.

## Forks settled here

1. Version numbers 4 and 5, and record kind 6, are provisional; other areas may claim them, and `rules-design.md` §12 names interest as version 4.
2. A facet `LIFE` and separate files instead of edits to the base specs. A table in the specs says which base lines are replaced: the place where an omission would hurt most.
3. A reversal carries the total reversed, as the draft says. The manual's message carries the amount that remains.
4. Nothing left to hold: `CLEARED` if anything was posted, else `REVERSED`. The draft gives both states for that case.
5. A partial reversal does not renew the term.
6. A part posted to a `PENDING` approval ends it, final or not.
7. `AFTER_END` also marks a posting after `CLEARED` or `REVERSED`, so also an ordinary part that the final one overtook.
8. A second final part is marked by bit 3 of `legs`, not by a flag.
9. One step counts one posting, however many parts it posts.
10. `N` at most 2,047 in version 5, so that the 16-bit count cannot wrap.
11. `HOLD_DAYS` 1 to 3,660; a manifest of version 4 or 5 without it is refused.
12. A part in the last window is posted, and the rest of the hold expires in the same step.
13. A repeat under a used part number is dropped even if it says "final" and the first did not.

## Look hardest at

- The replacement table at the top of the specs: any base line it misses that contradicts a LIFE line.
- LIFE-099 (order independence) and LIFE-118 (no flags in a regular stream).
- LIFE-100: it measures to the midnight that ended the last closed day, because the table does not hold the time of the step that closed it.
