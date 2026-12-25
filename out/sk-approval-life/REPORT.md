# sk-approval-life: findings folded back

Branch `claude/sk-approval-life`, head `2d4b60e3cee248150b85fd2b0e552a1c4d962009`. The report on the first text is kept as `REPORT-STOP-A.md`. Logs and edit scripts: `evidence/fold/`.
Requirement lines: 128 (LIFE-001 to LIFE-128, ten new). Examples: 65 (13 new).

## Blocking findings

- **B1, STMT-027 (also model A F1, model B F1).** Replaced at R 5, with STMT-025, by LIFE-120 (`purchases` is what the cycle's steps posted) and LIFE-121 (`purchase_count` counts an approval once for each step that posts to it). Example P14 shows both statements: 12,000, then 18,000. P15 shows two parts in one step counted once.
- **B2, the departure.** Design §9, question 7: options A (taken) and B (the draft's), with the lines, examples and rows that change. The lists of examples were computed by running the draft's rule. Line 1 of all three files names the departure. New invariant LIFE-119: an approval open at two barriers has one `settled_s`. New example P19 separates the two rules (EXPIRED with flags 4, or CLEARED with flags 0).
- **Source of the departure.** LIFE-066, LIFE-091, design §9 and §11 say that rules 2.8 to 2.10 were read only through a summarising reader, and that "a part does not restart the period" is inferred. Every other line that cites the manual says how it was read.

## Other findings

| Finding | Closed by |
|---|---|
| Inspector 1, F2; model B F4 (LIFE-073 cites SETTLE-048) | LIFE-073 now ends at SETTLE-047 |
| Inspector 2; model A F5 | table row and LIFE-122: nothing is posted again in any state at R 4 |
| Inspector 3 | LIFE-056 speaks of the move from state 0 to 1 or 3 |
| Inspector 4, F3 | LIFE-100 on exact integers, a negative difference satisfies it |
| Inspector 5 | LIFE-119 |
| Inspector 6; model A F3, F4 | LIFE-123 to LIFE-128: unclean barriers, a table alone, which predicates come from one table, which need an earlier one, which are not named |
| Inspector 7 | design §10, rows World, Engine and Proof |
| Inspector 8 | `stands` and *clean* defined with the words; conditions written out in LIFE-094, 095, 118 |
| Inspector 9, 13 | design §5, `flags` and `settled_s` |
| Inspector 10 | wording of LIFE-066, LIFE-091 and design §11, §12 |
| Inspector 12; model B F2 | LIFE-093: "because of that REVERSAL"; payments are credited as without it |
| Model B F3 | LIFE-065 speaks of the expiry rule only |
| Model A F6, F7, F9, F15, F16 | examples L22, L23, P16, R16, R17 |
| Model A F13, F14 | LIFE-053, 054, 055 |
| Model A F17 | LIFE-118 compares `clearing_amount` |
| Inspector F4; model A F8, F10 to F12 | text already leaves one reading: L13; P10, R7, P6 |
| Cases the inspector found without an example | L24, P17, P18, R18, R19 |

Left as they were: inspector 11 (LIFE-052 states its own condition on TICK spacing) and 14 (the manual's publisher is named as a source, as in `card-year-design.md`).

## The two models

No logic of either model changed; both already read the corrected text. A's copy of the invariants gained LIFE-119.

- `check.py compare 2400`: 3,000 streams (2,400 hostile, 600 regular), 607,199 records, 155,583 barriers. Differences 0, violated invariants 0. 1,799 streams at R 5, 894 at R 4, 307 at R 3.
- `check.py examples`: 65 of 65 on each model, 2,316 values.
- `check.py misreadings 120`: 28 planted in model B, 28 exposed on 150 streams.
- `check.py renewal 200`: with the draft's rule planted, of 149 streams at R 5 LIFE-119 fails in 81 and no other invariant fails in any. If a partial reversal renews as well, 96.
- `check.py vectors`: 240 vectors, 0 differences on either model.

Six misreadings fool every invariant on the streams judged, so only a second program or the vectors catch them: expiry at a step that closes no day; a repeat that says final ends the approval; no mark for a second final part; reversals that add up; expiry before the posting; each part counted as a purchase.

## Provisional answers

Questions 1 to 6 of the draft, each with its recommended option, and question 7 above. Decided here without a question: `purchase_count` keeps counting steps and not parts (LIFE-077 over STMT-025).

## For the builder

- Models, generator, checker and vectors: `gym/card-year/third-model/approval-life/`. Commands are in the head of `check.py`.
- Post before expiry, release before over-clearing, expiry last, and expiry only in a step that closes a day.
- The term is counted on truncated stored seconds (L22).
- The parameter set `year` has N 2,048, which version 5 refuses.

## Limits

- The expected values of the 13 new examples were generated with model A; model B, written separately, reproduces them. They were read through, not worked out by hand.
- The manual was not opened. Nobody has compared any line with its wording.
- No blind readers' files existed for this area. The corrected text has not been read by a new inspector or a new model writer.
- No cargo command ran: the branch changes no Rust file.
- The renewal run overlapped the comparison for about 90 seconds, by mistake: two processes instead of one. Every other stream run was alone at `nice -n 15`; the results are deterministic and not affected.

## Breaks

None in built code: nothing built was run.
