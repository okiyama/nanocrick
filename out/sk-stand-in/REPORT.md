# sk-stand-in: findings folded into the text

Branch `claude/sk-stand-in`, head `73c6fcf` (from `658499a`). Documents and Python only; nothing under `crates/` or `conformance/`. The author's report on the first text is now `REPORT-FIRST-TEXT.md`.

Changed: `rules/stand-in-specs.md` (98 lines, was 87), `rules/stand-in-design.md`, `rules/stand-in-examples.md` (53 examples, was 45), `decisions/stand-in.md`. New: `gym/card-year/third-model/stand-in/` (`model_a.py`, `model_b.py`, `invariants.py`, `streams.py`, `check.py`, `vectors.json`).

## Findings closed (INSPECT-A)

| Finding | How |
|---|---|
| N1, N14, version 4 manifest refused | `STANDIN-090` to `098`: seven lines, their places, what the reader accepts and refuses, what `set_rules_version(4)` does. The table "Lines of the other leaves at `R = 4`" says how `WORLD-278`, `WORLD-359` and the others that name versions read. `WORLD-280` had the opposite fault: it accepts a version 4 manifest with version 1 lines, now refused. S53 |
| N2, "approved" has two meanings | Design §7: a clearing names a request whose leg the run writes to egress |
| N3, "errs toward fewer approvals" | Withdrawn. The rule is unchanged: limits hold between two steps that close a day ("reset", now a defined word). Design §5.4 names both ways a UTC day can hold more: a missing midnight TICK, and a request behind the TICK that closed its day. VS4 names the stream properties it needs. S46, S47 |
| N4, sources | Below |
| N5 | The path to a file absent from this branch is gone |
| N6, N7, N8, N9 | Stated: what no record says (specs preamble), unrouted late requests, exposure grows with each day of silence, a missing record leg is counted nowhere |
| N10 | Decisions rows added |
| N11 | `STANDIN-017` split (`088`). The invariants keep one predicate each |
| N12 | Narration removed |
| N13 | S48 (1,999 ms), S49 (beyond the log), S50 (entry 15), S51 (decision between advice and step), S52 (no record leg) |

**Source claims.** Both rule books are now "read as a summary", figures "reported". The draft's statements that nothing could be opened (§1, §6 question 1) are corrected. "Debit cards only" now applies to the United States; other regions have a reported single-approval floor for other cards. I opened no source myself: this rests on the inspector's and the citation audit's readings, and Visa on the author's alone.

## Forks closed

| Fork | Line | Example |
|---|---|---|
| A11, B F-1: a repeat against `network_next` | `051` wins over `042`, `043`, `045` | none possible: no stream reaches a table where they differ |
| A12: `settled_s` of a stand-in hold | `089` | S02, S36 |
| A8: when the counters return to 0 | "reset" defined; `004`, `005` use it | S13, S46, S47 |
| A13: a repeat beyond the log | already in `037` | S49 |
| B1: what VS4 needs | `076`, `077` name it | S47 |
| B2: who is bound | preamble, item 4 | |
| B3: codes 7 to 14 | `064` | |
| B4: barrier before any TICK | `086` | |
| B F-2: slot count | `006` | S44 |
| B F-3: advised, no record leg | `066` | S52 |

The inspector's four forks are choices, so they are in "Provisional answers".

## The two models

| Command (in `third-model/stand-in/`) | Result |
|---|---|
| `python3 check.py compare 2400` | 3,000 streams (2,400 hostile, 600 well-formed), 501,314 records: 0 differences, 0 violated invariants at 20,420 barriers |
| `python3 check.py misreadings 160` | 23 planted in model B, 23 exposed on 200 streams. Weakest: byte 80 of an advice, on 9 streams |
| `python3 check.py vectors` | 240 vectors, both models agree |
| scorers against the examples | S01 to S52 equal in both models. S53, the manifest, is checked by neither. The new slot-count row of S44 is checked by model A only |

No fork and no model bug turned up: neither model's logic was changed. Only docstrings, an import and (in `invariants.py`) one added check, `STANDIN-084`, changed. VS4, VS5 and `STANDIN-084` were evaluated on generated well-formed streams for the first time (300 streams with all three, 0 violations).
Seeds are the stream numbers. Logs: `evidence/fold/`.

## Provisional answers (design §11)

The nine rows of before, plus: version number 4 (interest is planned as 4); response code 5 (the mid-year rule wants it as a decline); record kind 6 and `legs` bit 2 (the life of an approval claims both); a late request overtaken by a higher number is declined though never answered (S20); limits end with a settlement step, not with the UTC day; the manifest counts advices.

## For the builder of the pipeline

- Read the last two tables of `stand-in-specs.md` first: 26 lines of `rules-specs.md` are replaced, and the other leaves' lines read differently at version 4.
- `STANDIN-051` comes before everything the network does to its counters.
- Every way of noting addressed approvals for settlement must also note kind 6.
- At midnight barriers the counters are 0 whether or not limits work. Test with a CHECKPOINT in the middle of a day.
- `vectors.json` gives records, non-zero slots, egress, dead letters and SHA-256 for each stream; 203 of 240 are version 4.

## Not verified, not done

- No zero-context inspector has read the changed text. The manifest lines are new and are covered by no model.
- The page text of either rule book.
- No Rust was built or run. Resuming from an image was not exercised by the stream comparison.
- The world leaf has no line yet for what a version 4 generator draws, the checks on advices, or mutation kinds for them (design §13).
- `card-year-design.md` §8 on this branch still grades Mastercard "reported, not opened"; the correction is on `claude/rules-cite-fixes`.
- `world-specs.md` was not edited, so a reader who opens it alone does not learn of the version 4 table.

## Breaks

None in existing code.
