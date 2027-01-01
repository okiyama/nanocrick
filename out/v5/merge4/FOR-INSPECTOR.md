# For the inspector: version 4's proof work merged into version 5

Branch `cc/v5-m4`, one merge commit `262e81e3` (parents `cc6ee683` of `cc/v5` and `a58113c7` of `cc/v4`), not pushed. Nothing under `crates/` or `conformance/`. Version 4's side changed nothing in the rules code, the settlement step, the wire or world modules or the oracle's source, so the merge has no reason to move a table.

Plan: `../P5.md` §2. Scripts here: `settle.py` (code), `docs.py` (prose, breaks, tests), `specs_merge.py` with `decisions.py` (requirement lines, by id), `specs_report.py`, `names.sh`. After the scripts, small edits were made by hand; the commit is what counts.

## The 13 conflicts

| File | Settled |
|---|---|
| `cli.rs` | version 5's side, with `PROOF-1051` and "or higher" for the fee and hold settings |
| `digest.rs` | version 5's `responses_of`; version 4's `>= 2` and `>= 3` for payments and fees stand |
| `report_cmd.rs`, `run_cmd.rs` | imports; version 4's `>= 2` stands in `report_cmd.rs` |
| `tests/proof-core.rs` | union of the module list |
| `tests/proof-core/versions.rs` | version 5's side |
| `tests/proof-matrix.rs` | both pinned rows, four in all, one test name |
| `engine-design.md` §5.4 | version 5's three rows with version 4's clause on `run_constants` |
| `proof-design.md` (5 places) | §8: version 5's list, version 4's paragraph on a version the checker does not follow, and a sentence that this is so at version 5. `--check-invariants`, `new`: union. §11.4: 48 cases below version 5 and 4 of `limits` |
| `README.md` | version 4's text and its section on the late fee; version 5's part speaks of version 5 alone |
| `engine-specs.md`, `proof-specs.md`, `rules-specs.md` | by id, marker and text apart. One conflict of prose: the allocation test has 52 cases, 48 of them below version 5 |

## Breaks

B-105 to B-107 are version 4's. Version 5's B-105 was the same entry as B-107 and is gone. B-106 is **B-108**, B-107 is **B-109**. Next free: B-110. README names B-109.

- B-109 is narrowed to version 5 after runs at the merged code (`check-3-to-5.log`): `check` is clean over `fees` (366 barriers) and `expiry` (71); over `limits` it prints `evaluated  none` and exits 2, and so does `run --check-invariants`. `compare --epochs all` finds no difference in any of the three.
- The guard of **B-107 does not show its fix**, at any version. With `applied_constants` taken out of `check_inputs` the test stays green (`guard-b107.log`): at version 6 `check_lines` refuses an unknown version by itself. The entry says so.

## Requirement lines

3,104 ids in all specs files, none twice. No id was new on both sides, none was reworded on both, none is lost.

| | Lines |
|---|---|
| Open before, on `cc/v5` | 290 |
| Arrive marked from version 4 | 121 |
| Reopened | 28 |
| **Open now** | **197** |

The plan expected 152 and version 4's 13, so 165, and 181 with the 16 reopened. The difference of 16:

- **15 of the 16 checker lines are reopened:** PROOF-175, 183, 184, 185, 186, 187, 189, 190, 191, 192, 193, 545, 559, 702, 1013. **PROOF-197 stays `[x]`** (−1): it names the fixtures `golden` and `hostile`, both of version 1, where the checker evaluates as before.
- **13 lines on how a table must look "in any stream" are reopened as well** (+13): INV-001, 005 to 010, 012, 014 to 017, 029. The plan left these to the merge. Only the checker evaluates them, so nothing does at version 5. Of the plan's 22, INV-011 and 018 claim version 3 or lower; LIFE-027 to 033 stay marked because the settle suite holds every version 4 step against version 5 (`Run::tick_at_4_and_5`).
- **4 more that version 4 marked stay open** (+4): PROOF-1067, 1068, 1177, 1234. They say "version 3 (or 4) or higher", their tests stop at version 4, and `limits` has the default fee amounts and term, so it would hide a lost value. Three want a stream of version 5 in P5b; 1067 wants the test in `oracle/tests/late_fee.rs` at version 5.

Together with the plan's 47 that makes 51 lines marked on version 4's side and open here.

## Tests

- The unknown version is 6 in what version 4 brought: `proof-core/fees.rs`, `compare/payments/tests/expiry.rs` (X2; the page already said 6). The loops of `proof-core/expiry.rs` go to 5. Four tests also follow version 5's wording in messages and usage text.
- **Turns when `FOLLOWED` is raised to 5:** `proof::check::tests::the_checker_follows_versions_1_to_4_and_says_why_it_judges_nothing_at_the_next`. With it the constant `NOT_FOLLOWED`, B-109, the README and the sentence in `proof-design.md` §8.
- No test runs `check` over a directory of version 5. What it does there was seen by hand only (above).

## The leg

- First turn, 20:27 to 20:48, on the merge before its last edits: 3,499 passed, **5 failed**, 18 ignored. All five asserted version 4's wording or 5 as the unknown version; the program was right. They were corrected and the unpushed commit amended (`leg-first.log`).
- **At `262e81e3`**, 20:51:52 to 21:11:35, 18 suspends before and after: **3,504 passed, 0 failed, 18 ignored**; release settle 208 passed (`leg.log`, `leg-settle.log`).
- Names (`names.txt`, `names-why.txt`): none newly ignored. 53 names of a parent are not there. One side had renamed or replaced 48 of them before the merge; 5 are conflicts settled here, with two new names and two of version 5's in their place.
- Pinned digests are unchanged: `slice`, `payments`, `fees` `07d6462a…`, `limits` `a06ff7ac…`.

## Not verified

- No plants were made, but for the one on B-107. The 121 arriving markers rest on version 4's inspections; I read their texts for the versions they claim.
- The 48 renamed names were traced by name to the merge base, not by comparing each test's body with its successor.
- The gate's other legs, the ignored tests and the suites at `release` were not run. Whether the 13 report lines hold at version 5 is open, as the plan says.
- `proof/measure/section.rs` prints the rules version for version 2 only (`== 2`), on both sides before the merge; not changed.

## Merged (21:40, 31 December, by the coordinator)

The zero-context inspection (`INSPECT.md` beside this page) says MERGE at `262e81e3`: nothing lost or doubled, all 53 absent test names accounted for, the digests of `expiry`, `hostile-expiry` and the changed `limits` by its own runs, nothing seen running version 5 as version 4; 15 of its plants red, 11 green in paths it names as untested. `cc/v5` is fast-forwarded to `262e81e3` and pushed.

Its six findings that do not block go to the next lanes: 1 (the wrong reason on the first part of a changed year, to be recorded as B-110), 2 (no end-to-end test of `check` at version 5), 4 (`PROOF-1060`, `INV-022`, `INV-023` to reopen) and 5 (B-109 and the README say "every invariant"; VL1 to VL5 are not named) to the checker lane P5a; 3 (the counts `payments`, `minimums`, `fees` of a version 5 run untested) and 6 (`EdgeStream::write` passes version 5 through) to the comparison lane P5b.
