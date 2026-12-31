# Where two card-year texts can take the same number

Read from the heads that `id-plan.json` names (30 December 2026, 18:46). "Own" means added by a branch against the commit it was written on. `renumber.py` changes digits and nothing else; what it cannot judge it leaves and prints with file and line.

## A. Moved by the script

| Namespace | Defined in | Written as | How the script knows it |
|---|---|---|---|
| **Requirement ids of the shared facets**: `ENGINE-OPS`, `ENGINE-TICK`, `ENGINE-SETTLE`, `ENGINE-RUN`, `WORLD`, `PROOF` | `engine-specs.md`, `world-specs.md`, `proof-specs.md`: `- [ ] **NC-GYM-CARD-WORLD-549**` | `NC-GYM-CARD-WORLD-549`; `WORLD-549`; `RUN-236` for `ENGINE-RUN-236`; `-550` after one of them ("`WORLD-549`, `-550` and `-553`"); ranges with "to", "bis", "–"; `'WORLD': (602, 644)` in a script; bare `236 to 239` in a table that says "numbers stand for `NC-GYM-CARD-…-…`" | Defined on the branch, not at its fork. All citations in `docs/`, `gym/` and the scripts, not in JSON without an id |
| **Requirement ids of a rules facet that two texts extend**: only `RULES-LIFE` (version 7: 38 to 116, version 13: 117 on) and `RULES-STANDIN` (6: 1 to 91, 17: 92 on) | `approval-parts-specs.md`, `approval-kinds-specs.md`, `stand-in-*-specs.md` | the same | the same. Version 13 moves by 14, because version 7's fix round takes `LIFE-117` |
| **Mutation kinds** | `world-design.md`, the tables under "Mutation kinds"; `MUTATION_KINDS: [&str; N]` | table rows `\| 69 \| name \|`, "kinds 69 to 72", "(54, 55, 61, 62)", `as 54`; in `*_world.py` plain integers, `range(69, 73)`, `OFFERS[84]` | Table and listed forms by pattern; Python by its syntax tree. Loose numbers near the word "kind" are printed, not changed |
| **Draw concerns** | `world-design.md`, the table of concerns | `\| REVERSAL \| 15 \|`, "concern 15"; second argument of `D(...)` and constants in `*_world.py` | the same way |
| **World properties** W21 on | `world-design.md` §7 and each version's section | `W23`, `w23_…` in a script | W1 to W20 never. An example called W23 (version 13 has W1 to W31) is recognised by the example files and printed |
| **Rank in the total order of a stream** | `world-design.md` §5.1 | `\| 8 \| …`, "rank 8" | table and word |
| **Defective subjects D37 on, rows X19 on, P7** | `proof-design.md` | `D38`, `X20`, `P7` | taken once each today, so nothing moves; kept in the plan so that a second one is seen |
| **Top sections of the shared documents** | `## 15. Rules Version 9` in `world-design.md`, `engine-design.md`, `proof-design.md`, `proof-specs.md` | `§15.3`, "section 15", `world-design.md 15.3`, `'### 15\.2'` in a script | The document named in the sentence (or the file's own), and the heading must exist there. What fits two documents or none is printed |

`ENGINE-SETTLE-089` and `RULES-SETTLE-089` share the short name `SETTLE-089`. The folder decides (`engine/` or `rules/`); elsewhere the script prints it.

## B. Not moved by the script: a rule or a reader decides

| Namespace | State today | Who acts |
|---|---|---|
| **House rules** HR-… | **HR-Y1 to HR-Y5 are defined twice**: in the year change (`cc/year-change-text`) and in payments completed (HR-Y1 to HR-Y10). The allocation page says that the year change takes no series. **HR-M10 to HR-M23** are statement completeness', to become HR-W1 to HR-W14 (ruled at 18:00, not yet done) | The coordinator rules on HR-Y; both are a rename in one lane's fix round, before its merge |
| **Invariants** V, VS, VP, VI, VR, VF, DV, VT, VK, VC, VY, VA, VO, VQ, VE, VN, VM | Each series has one owner. But several texts give *another form of the same* invariant: V2 (8, 9, 11, 14, 15, 16, 22), V13 (8, 9, 11, 14, 15, 16), V20 (8, 9, 14, 15, 22), VI2, VI5, VI6 (11, 16, 22), VS5 (17) | No number moves. Each later form has to be written on the form before it: MERGE-ORDER, class 3 |
| **Names used for a version number** | `RV` (rate, 16), `PV` (payments, 15), `R_STATEMENT` (22), in the documents and as constants in the models. Every list "5, 7, 8 or `RV`" then conflicts as words, not as a list | The lane's fix round writes the number in the documents, before `renumber.py`. The constants in Python can stay |
| **Numbers planned but not written** | `entry_docs.py` of version 20 cites `PROOF-1516`, a line of its proof leaf that is not committed yet. (Version 21 did the same with `ENGINE-OPS-140` half an hour earlier; the line has come since.) | The lane writes it; then the script moves both. `joined_check.py` shows it as undefined until then |
| **Slot order and `slot_count`** | Versions 9 (`A × F`), 11 (`A × D`), 14 (`A × Y`), 15 (`A × (PLACES + 25)`), 16 (`A × (1 + C)` with one offer), 19 (`I + Q + 1`) and 22 (`2C` for `C`) each add to the formula of *their base* and put their slots behind it. Every address after the first added kind changes | By hand at each merge: the formula, `INV`/`WIRE` lines with it, the hand-worked slot numbers in examples, the models' `slot_count` |
| **One-letter names** | `Y` is a count in version 14 and a start address in 15; `Q` a parameter in 19; `Q0`, `Y0`, `H0`, `Z0` are start addresses in the models | By hand where 14 and 15, or 15 and 19, meet in one formula |
| **Bytes, flag bits, record kinds, response codes, run parameters** | Given out once in `ALLOCATION.md`; I found no second use by search of the names, and did not check byte ranges again | `ALLOCATION.md` |
| **Example ids** | Not unique: P (7, 15, 18), E (8, 11, 13, 20), S (6 to S72, 17 from S73 on), T (12, 16), J (year change, 22), F (10, 18), R (13, 18, 24), N (13, 21, 24), W (13, 20), X (7, 13, 18, 24), D (13) | They stay. An id means the examples file of its own text. A sentence that comes to cite two files has to name the file. Shared documents (`proof-design.md` "Caught by") already do so by section |
| **Names of test sets, targets and scripts** (`parts`, `presented`, `P21-aimed`, …) | All different; `joined_check.py` checks script names | nothing |
| **Counts in words** | "the 53 kinds of version 5 and fifteen more", `[&str; 68]`, "Seven rules versions", `[u32; 8]`, "the 22 lines of versions 2 to 5 and eight more" | By hand; the script prints the counts of kinds |
| **Lists and bounds of versions** | "5, 7 or 9", "neither 5 nor 7", "7 or lower", "No rules have the number 6" | `merge_help.py` joins lists and prints each; `joined_check.py --landed` lists those that skip a version that is there |
| **Checked numbers inside the lanes' checkers** | Record counts, floors and digests of the world sets, and patterns such as `(\d{3})` for short ids in `front_docs.py`, `tokens_docs.py`, `standin_docs.py`, `complete_docs.py`, `change_docs.py` | World ids reach four digits at version 12's second half (`WORLD-1000`). There these patterns silently see nothing; make them `\d{3,4}` before that step. Counts and digests: MERGE-ORDER, "What renumbering breaks on purpose" |
| **Local numbering** in decision pages (C, G, K), claim labels (R8, F1, T1), `BREAKS.md` B-numbers | local, or not touched by a text | nothing |

## C. Checked and free of collisions

New subsections in old sections: world §2.8, §4.8 (6), §4.10, §6.4 (year change); proof §9.8 (6), §2.4, §9.9 (year change); engine §5.8 (year change). New files: all names differ. New directories under `gym/card-year/third-model/`: all differ; the only file name that occurs in several is `vectors.json`, one in each directory.
