# Hunks of the merge `8a3ec1bd` that were settled by hand

Base `c73a4fde`, ours `e09a6038` (`cc/v5`), theirs `6a00c67e` (`cc/line`). Git's default style gives **47 hunks in 11 files**, as the plan says; `merge.conflictStyle=diff3`, which I merged with, splits them into 61. In the default style 32 of the 47 are in the four specs files and the two smaller ones and were settled by script, id by id (`specs_merge.py`); the other 15 are in five design pages, plus one paragraph of prose in `proof-specs.md`. `design_merge.py` holds every text chosen and stops when a place is not there exactly once.

All paths under `docs/intent/gym/card-year/`. "v5" and "line" are the two sides.

| # | Place | Chosen | Why |
|---|---|---|---|
| 1 | `card-year-design.md` §8.1, grades of sources | line's text, then v5's three further grades | each side added some; none replaces another |
| 2 | same, source table | line's rows. The Transaction Processing Rules row has the line's grade "read as text" and v5's "in part" for message types and data elements, with its use | v5's "summary" is older: the line has read the document since |
| 3 | same, retrieval dates | line's text, v5's three packages of the wire mapping, both SHA-256 | both digests recomputed in `~/card-year-docs`: they match |
| 4 | `decisions/regulation-z-gaps.md` | gaps 1 and 3 from v5 (built in version 3), gap 2 from the line (version 14) | each side knows the later state of its own gap |
| 5 | `engine/engine-design.md` §5.4 step 4 | line's version list, v5's clause on `run_constants`, line's extra row | additions at one place |
| 6 | `rules/rules-design.md` §17 | line's list, then `wire-edge-mapping.md` | additions |
| 7 | `proof/proof-design.md` §8, which version judges | line's paragraph "From rules version 6 on", v5's paragraph, **one new sentence** | see below |
| 8 | §8, skipped invariants | line's version list, v5's sentence on the exit code, v5's paragraph on a version the checker does not follow, **reworded**; `run_constants` refuses an unknown version, not the reader (`a3964d8f`) | v5's text said the checker follows 1 to 5, which the line's table contradicts |
| 9 | `run --check-invariants` | line's, with v5's "or at a rules version the checker does not follow" | additions |
| 10 | `new` of the oracle | line's, with v5's tail on the order of refusals | additions |
| 11 | §11.4, number of cases | **108**, of which 48 below version 5 | 12 streams at versions 1 to 3, 4 runs each, are 48; 15 streams, one of each version 5 to 16, 18, 20 and 21, are 60. The merge had 104: the paragraph did not name `openings` (`PROOF-2294`), and now does (`a3964d8f`). v5 had 52, line 84 |
| 12 | §11.4, stream table | both sides' rows | additions |
| 13 | coverage table, allocations | twelve streams of versions 1 to 3, one each of 5 to 16, 18, 20 and 21 | the line's row stopped at 12 and was stale; 18 added in `a3964d8f` |
| 14 | "allocate nothing in every situation" | twenty-seven streams (the merge had twenty-six) | follows from 11; the line said fourteen |
| 15 | coverage table, late fees | row kept, "above rules version 3" | v5 deleted it because its test attacks 3; above 3 it is still missing |
| 16 | coverage table, end of a hold | row kept, "from rules version 5 on"; v5's row on expiries over a full-size year in place of "cost of looking" | as 15: `tests/alloc.rs` does it at 4 |
| 17 | `proof/proof-specs.md`, prose on the allocation test | 108, of which 48 below version 5 (the merge had 104) | as 11; the line's own 72 disagreed with its 84 |

**Two places where I wrote meaning, not a union:**

- **7.** v5: an image is judged by the version of the manifest. Line (`PROOF-1405`): in a changed year the image of `change_epoch` was written under the older version and is judged by it. Both hold only with the new sentence, which gives the line's rule precedence under a successor manifest. `PROOF-685` and `-687` still say v5's rule without that bound; I did not reword them (fork 4 in `STATE.md`).
- **8.** "Follows the versions 1 to 5" became: a version the rules do not have never comes that far, because `run_constants` refuses it (65) before an image is read. The merge named the manifest's reader, as v5 had; the reader accepts any number (`engine-design.md` §5.1, `WORLD-280`).

Forced outside the pages: `gym/card-year/third-model/stand-in/standin_docs.py` line 464 counted the allocation cases from the line's streams (72 and 28) and now counts as §11.4 does (108 and 48; 104 at the merge). It is a Python check of the documents. In Rust one literal of a test changed, in a commit of its own (`2af7f04b`): `src/proof/compare/payments/tests/expiry.rs` line 466 repeats the rows of example X2, whose unknown version is 25 on the line and was 6.

Git joined everything else without a conflict. I checked that every line of prose that either side added is there, except in the paragraphs above.
