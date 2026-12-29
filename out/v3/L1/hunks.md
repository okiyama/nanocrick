# The conflict hunks and how each was resolved

Merge 1 (`4cf2009f`, `origin/claude/a6-oracle` `237f4ec6` into `ef62be98`): 27 hunks. Merge 2 (`6eacd91d`, `origin/cc/m-a6-pipe` `075b00bb`): none.
Numbers are those of `CONFLICTS.md`. "Both" means a word-level three-way merge: every word one side added or removed is added or removed, nothing else.
A script then compared every requirement line (text and marker) with the three-way result: only RUN-147, RUN-201, PROOF-666 and PROOF-638 differ from it, all by hand.

| # | File | Place | Resolution |
|---|---|---|---|
| 1 | engine-design | "At `R = 1` a run is therefore" | both |
| 2 | engine-design | §5.2 item 2 | both: the line's rule for the tag, version 3's amounts |
| 3 | engine-design | start checks 3 and 4 | both |
| 4 | engine-specs | RUN-144 to 149, 200 to 204 | version 3's lines; RUN-147 by hand: differs "only in the line `rules_version`, in the lines that only one of the two versions has and in the line `identity`"; RUN-201: "where the manifest has one" dropped, since every manifest has the line |
| 5 | engine-specs | RUN-004 to 006 | version 3's 004, the line's 005 and 006 |
| 6 | engine-specs | RUN-187, 036, 037 | both; markers 187 `[x]`, 036 and 037 `[ ]` |
| 7 | proof-design | §2, manifest of another version | both; "also knows a later one" for "also knows version 2" |
| 8 | proof-design | §11.2 mutants | both; the late-fee table stands before "Each mutant is built from nothing" |
| 9 | proof-design | §13.2 rows | both |
| 9a | proof-design | §2 and §3, the line `judged` in the text of `check` | both, and that the text over `payments` has the line, which `golden`'s lacks |
| 10 | proof-specs | PROOF-666 | by hand: the identity condition of the line, "1, 2 and 3" |
| 10a | proof-specs | PROOF-638 | by hand: `golden`'s `check.txt` plus the line `judged`; the text of `payments` as it is |
| 11 | world-design | "A version 1 stream is the same" | both |
| 12 | world-design | before "Exit codes" | both |
| 13 | world-design | §6.1 lines | both; version 3's lines stand before `identity` |
| 14 | world-design | §6.1 `format` | both |
| 15 | world-design | §8.1 refusals of a base | both |
| 16 | world-specs | manifest section | both |

The nine of `rules-design.md` (`CONFLICTS.md` left them open). Model: `1fcc25b0` on `rules-cite-fixes`. None of the provisional version 4 is taken; `git merge-base --is-ancestor` and a search for its lines are in `NOTES.md`.

| # | Place | Resolution |
|---|---|---|
| R1 | §6.4 "Content", "What it leaves out" | the line's list; the dates of credits split by `R = 2` and `R = 3`; repayment warnings "at every version"; one bullet more: the late fee that may be imposed is on no statement yet |
| R2 | §11 house rules | the line's rows and version 3's HR-33 to HR-36 with the model's readings of the source |
| R3 | §12 slack bytes | version 3's row; the five highest bits of `payments_window` are held |
| R4 | §13 introduction | the line's: issue of 2026-12-22, a row says what the source says |
| R5 | §13 comment 53-1, amounts of the late fee | the line's sentence, then the model's section on the amounts, without its two notices (below) |
| R6 | §13 rows | the line's correction and version 3's rule in each |
| R7, R8 | §15 rows | the same |
| R9 | §16 | the line's item 3 (refund of a credit balance), version 3's as item 4 |

## Departures from `CONFLICTS.md` and from the model

1. The two notices 90 FR 57890 and 91 FR 80837 are left out: the source registry of `card-year-design.md` §8 does not list them, and I did not open them.
2. "No official text published since says" became "none of the sources read says": the first is a claim about all publications.
3. Interest is "a later rules version", not "version 4": the accepted order of areas gives 4 to expiry.
4. `glue.patch` passes 3,000 and 4,100 cents in `src/world/model.rs`; I pass 0. Its worlds have version 1 or 2, where the oracle reads neither. With constants there, a version 3 world with other amounts would get a wrong answer that looks right; with 0 its first late fee differs.
