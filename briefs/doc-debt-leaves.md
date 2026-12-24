# Bring the engine, rules and world leaves' text in line with tonight's rulings

You edit six files and nothing else, in the worktree `~/projects/nanocrick-cy-docs` (branch `cc/cy-docs`), all
under `docs/intent/gym/card-year/`: `engine/engine-design.md`, `engine/engine-specs.md`, `rules/rules-design.md`,
`rules/rules-specs.md`, `world/world-design.md`, `world/world-specs.md`.
Another agent edits the proof leaf in the same worktree at the same time: do not touch its files, do not run
`git add`, `git commit` or any other git command that writes. Do not build or test anything.

## What this is

The card year (a gym leaf of the repository `nanocrick`) is built under Linked-Intent Development: design
documents and one-line requirements (`*-specs.md`) come first, tests and code follow them. During the test-first
phase, requirement lines were found that admit two readings, or that disagree with their design section. The
coordinator ruled on each. Tests and code on the integration branch already follow the rulings. Your job is to
make the text say what was ruled, so that a reader who knows nothing of tonight reads one meaning.

## Rules of the edit

- Read `AGENTS.md` (section "Linked-Intent Development") first. Documents carry current intent, written as if
  authored fresh today: no "changed", "now", "previously", "ruling", "fork", "tonight", no mention of lanes,
  agents, inspectors or tests that found something. State what is required, plainly.
- Requirement lines live only in the `*-specs.md` files, one line each, in the form each file already uses. Ids
  are stable: reword a line in place, keep its id. A requirement that no existing line can carry gets a new line
  with the next free id of its facet or leaf (the highest id plus one, counting up), placed in the group it
  belongs to. Never reuse or renumber an id. Never write a compound "shall X and Y" where two lines are clearer.
- Change only what an item below names. If the text already says what an item rules, change nothing for it and
  say so in your report. If an item seems to contradict another line you are not asked to change, do not resolve
  it: report it.
- Where a cold reader would ask "why this and not the obvious other thing", add one row to that design's
  "Decisions & Alternatives" table (decision, the alternative turned down, the reason), in the table's own form.
  Items marked (D) want such a row; the alternative is given in square brackets.
- Keep the house style of the files: plain words, inclusive ranges written `..=` in code and "a to b" in prose,
  no performance numbers. The rules leaf binds two independent implementations (an engine side and an oracle):
  word its lines so that both read the same thing.

## Items: engine leaf

1. §4.3 and ENGINE-TICK-012: the settlement handler checks `cycles_closed <= C` for every account before it
   writes anything, not only for accounts that close a cycle in that step. Bring the design section in line with
   the line.
2. §5.4, ENGINE-RUN-052 and ENGINE-RUN-111: when the source's `seek` or `pull` answers `NC-E-INPUT-TRUNCATED`
   while `check_images` reads an image's barrier record, the record does not exist and the image is foreign
   (`CARD-E-IMAGE-FOREIGN`); it is not an I/O error. `sp.a` is judged completely before `sp.b`: when `sp.a` fails
   a check and the source would fail while `sp.b`'s record is read, `sp.a`'s error is returned.
3. ENGINE-RUN-058: every byte of an existing image file is read once, through one `open`; `exists` and `len` do
   not count as reads.
4. ENGINE-RUN-112 and §5.4 step 8: a sink exists when a file is found after following symbolic links; a dangling
   link is a missing sink (`CARD-E-SINK-MISSING`). (D) [ask the storage's `exists`, which does not follow links:
   `start` would go on and the sink would be created empty behind the link]
5. ENGINE-RUN-044 and ENGINE-RUN-106: an input path that is a directory counts as a failure to open: `NC-E-IO`,
   before the manifest is judged.
6. ENGINE-RUN-132: the end checks read only the files that a requested check needs.
7. ENGINE-RUN-026: the lock is also released when a panic unwinds through `start`.

## Items: rules leaf

8. RULES-AUTH-029: the credit comparison `open_to_buy − holds_window` against the amount is computed exactly, in
   a width that cannot overflow; remove the words "as signed 64-bit integers" or whatever else lets the
   subtraction wrap. It must read as one rule with RULES-WIRE-117.
9. §6.2, RULES-SETTLE-017 and RULES-SETTLE-018: the break sum runs over all 16 entries of the decision log, not
   only over the requests below `window_next`; an entry whose request number is at or beyond `N` is skipped, and
   the slot it would name is neither read nor written. Bring the design section in line with the lines.
10. RULES-SETTLE-026 and its design sentence: every response code from 2 to 15 is treated alike (the line names
    2, 3, 4 and 15; the codes 5 to 14, which no stream produces, are treated like them).
11. RULES-STMT-005 and RULES-STMT-010: when an account's `cycles_closed` already equals `C` and a cycle day
    closes, the step skips the close and writes no statement. Scope STMT-005 so that the two lines cannot be read
    against each other.
12. RULES-INV-017: a decision-log entry whose request number `window_base + i` is at or beyond `N` and which is
    `APPROVED` violates the invariant at the AUTH slot; the entry never stands for another account's approval.
13. RULES-INV-003: `cycles_closed > C` violates the invariant at the LEDGER slot.

## Items: world leaf

14. §7, row W6, and WORLD-118: the `sequence_id`s of the control records run 1, 2, 3, … without a gap; the
    property does not compare their number with the manifest's days.
15. WORLD-122 (W10): a request number at or beyond `N` breaks the property.
16. WORLD-123 (W11): `account_slot` must be `auth(a)` of the account `a` that `approval_slot` names.
17. §7.1 (W15) and WORLD-128: records with equal keys at one timestamp are in order; a data record whose
    `category_code` is outside 1 to 4 is passed over as if it were absent, so its neighbours are compared with
    each other; an `ACCOUNT_OPEN` is ordered by its `domain_id` as a number, whatever slot that names.
    (D) [judge neither pair that the unknown record is part of: one unknown record would then hide a disorder
    around it]
18. WORLD-120 (W8): in a file without a TICK, all records are "the records before the first TICK".
19. WORLD-127 (W14): a `CLEARING` leg that stands in the same message as the request it names counts that request
    as earlier (the message breaks W9 in any case).
20. WORLD-005 and §2: every parameter's own range is checked first, in the order of the parameter lines; the
    rules that join two parameters follow in the design's order; a refusal names the parameter in whose row the
    design states the broken bound.
21. WORLD-208 and WORLD-234: `manifest_for_edited` follows the same write discipline as `generate` and `mutate`:
    when the last directory sync fails, it removes the manifest it wrote.
22. WORLD-086: the error message carries the directory's path exactly as it was passed in.
23. WORLD-055: after a dead letter of the reference model, `generate` also removes a directory that the call
    itself created.
24. WORLD-207 and §5.4: when the oracle refuses the parameters, `generate` exits 70 before the target directory
    is judged.
25. WORLD-131 and WORLD-084: when the target directory's manifest does not parse, `mutate` exits 65.
26. WORLD-212, check only: the manifest reader judges neither the count lines nor the slot plan. If any sentence
    of the design asks the reader to refuse a count that does not add up, remove it.

## Report

Write `~/projects/card-year-run/reports/doc-debt-leaves.md`: for every item, the ids changed, the ids added and
the section edited, or "already so"; then anything you found that contradicts an item and did not resolve. Reply
with ten lines at most: counts per leaf (lines reworded, lines added, decision rows added), new highest ids, and
the open points.
