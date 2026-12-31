# Inspection of step 0: `cc/v4-v3b` at `5b469583`

**Verdict: MERGE.** No blocking finding.

## Blocking findings

None.

## Non-blocking findings

1. **A ninth and a tenth place in `src/proof/kills.rs` that miss version 4 without a word** (by reading; both are for step 3).
   - `note_versions`: the closure `version` gives 1 to every stream that is neither `P2`, `F0` nor a fixture (`map_or(1, ..)`). `L26` is a hand-written stream, so putting 4 into `[2, 3]` alone would still print no line for its kills. It needs an arm of its own.
   - `tally`: what an aimed case owes (`KILLED_ORACLE`, `AT_REST`, `FEES`) is given by the two ids `P2-uncredited` and `F0-aimed`. A new `L26-aimed` that is put into `cases` but not here owes neither the comparison with the oracle nor the check of where its kills landed. The author's notes for step 3 name `judge_killed`, not this.
   - Smaller: `EdgeStream::with_late_fees` in `src/proof/compare/payments.rs` sets `rules_version: 3`, so a version 4 stream passed through it becomes one of version 3. Its comment says so.
2. **Some of the 147 open lines have tests that look complete.** I read the tests of RULES-INV-038 (`tests/proof-check/late_fees.rs`), ENGINE-RUN-113 (`tests/run-start.rs`) and PROOF-1205 (`oracle/tests/approval_life.rs`). The first two seem to test all that the line says. 1205 has a test too, but its wording is to be repaired first (`L4.md`, decision 3). I planted nothing against them. The marks err on the safe side, `L4.md` gives all three to later lanes, and this merge did not cause it. So 147 is the count of open marks, not of untested lines.
3. **The author's sentence that lines 269, 378 and 412 "claim version 4 too" holds by reading only as far as the lines go.** 378 names sections of `rules-design.md`, so no expiry mutant is asked for by it; that is PROOF-1231, still open.

## What was checked

**The merge** (by script, `2ff7e1d0`, `e1e45c60`, their base `80e9dedc` and the result).

| Check | Result |
|---|---|
| Requirement lines | 2,225, as on `cc/v4`; none lost, none twice, none new. Against `cc/v4` exactly 17 markers differ and no text. No line was changed by both sides |
| `BREAKS.md` | B-001 to B-107, each once, no gap. B-107 is version 4's old B-105, equal but for the number. The text is that of `cc/v3` plus this entry, so every reproduction and seed there is kept |
| Other files | The merge changes `cc/v4` by exactly the lines that `cc/v3` changed since the base |
| `crates/`, `conformance/` | No file differs from either parent |
| Test functions (by file and name) | base 2,768, `cc/v4` 2,932, `cc/v3` 2,781, result 2,945. None is new to both sides. The 7 of `cc/v4` that are gone were in the base and were renamed or replaced on `cc/v3`; the 39 of `cc/v3` that are gone were in the base and changed on `cc/v4` |
| `@spec` citations | Every id cited in either parent's card-year sources is cited in the result |
| `5b469583` | One comment, correct |

**The 17 lines.** Each has a test that fits its text. The tables in the tests for 1094 and 1189 (21 and 14 rows) match `proof-design.md` §11.2 in number, order and case. 269, 378 and 412 name no version: `cc/v4` changed no file of `sim`, `power` or `errors`, and none of the text of §2.2. The other 14 are about version 3 streams or entries of the list.

**The author's eight places.** Six confirmed by reading: `note_versions`; `unlisted` and `rows`; `killer`; the mutant test run by hand; `pipeline` (`== 3`); `write` (`Rules::V3` alone gets the case's amounts). `EdgeStream::constants` does give a term of 0. The rows on `judge_images` and on the version 3 test streams were not followed to the end.

**Open lines.** 147 by script: `proof-specs.md` 116, `rules-specs.md` 25, `approval-life-specs.md` 4, `engine-specs.md` 2. Of the ten sampled, eight are rightly open: 1191, 1196, 1207, 1216, 1219, 1225 and 1231 are cited by no test, and for 577 the test still requires that version 4 is refused. The other two are INV-038 and RUN-113, above; 1205 was read besides.

**The author's run.** `leg.log` adds up to 3,079 passed, 0 failed, 18 ignored. `turn.txt` shows a clean tree at `5b469583` and no suspend during the run.

## The inspector's plants

27 plants, all red with the plant and green without it. One hold of the machine lock on 31 December, 13:50:44 to 13:57:03; 18 suspend lines before and after. The load was 13.3 at the start and 3.3 at the end; every red has a green run of the same test directly after it. At least one plant for each of the 17 lines.

| Line | Plant, and how it differs from the author's | Test program | Red | Green |
|---|---|---|---|---|
| 269 | `power.rs` imports `nc_dst::scenario::pipeline` renamed (his were in `errors.rs`, on `Pipeline`) | proof-sim | 1 | yes |
| 269 | A helper outside the three suites calls the builder | proof-sim | 1 | yes |
| 269 | The runner of `sim` no longer calls `assemble` | proof-sim | 1 | yes |
| 378 | No entry covers rules §5.6 (his: one check of `run`) | proof-evidence | 5 | yes |
| 378 | No entry covers the barrier count of `run` (same kind as his, another check) | proof-evidence | 2 | yes |
| 412 | The test of `kills` runs at `release` (his: tests ignored) | proof-evidence | 1 | yes |
| 1086 | The scale `long` has no `F0-aimed` (his: kills left out or misaimed) | lib | 3 | yes |
| 1086 | The fourth kill comes after commit 56 and not at its TICK | lib | 1 | yes |
| 1087 | The kept run of F0 is never judged (his: not kept, or not owed) | proof-kill | 1 | yes |
| 1088 | Only values that are too low fail (his: a field not looked at) | lib | 1 | yes |
| 1088 | Only values that are too high fail | lib | 1 | yes |
| 1089 | A difference in the egress alone is dropped (his: every difference) | lib | 1 | yes |
| 1090 | `matrix` has `fees` at `long` alone (his: at no scale) | proof-matrix | 2 | yes |
| 1091 | A cell whose sinks are right passes, whatever its export | lib | 1 | yes |
| 1092 | `determinism` has `fees` at `long` alone | proof-matrix | 1 | yes |
| 1093 | Only the lengths of the digests are compared (his: nothing) | proof-matrix | 1 | yes |
| 1094 | `M-FEE-NO-CAP` plants another change (his: missing, or another case) | proof-evidence | 1 | yes |
| 1094 | An `M-FEE-` entry that no row of the table has | proof-evidence | 1 | yes |
| 1095 | The mutant with a memory has no `static CHARGED` | proof-evidence | 1 | yes |
| 1096 | The runner passes a mutant whose silent test failed (his: the entry has none) | proof-evidence | 2 | yes |
| 1096 | The silent test is that of F2 | proof-evidence | 1 | yes |
| 1099 | F0 counts as version 1 (his: as version 2) | lib | 1 | yes |
| 1189 | `M-OWED-REPORT-REPEAT` names F0 (his: an entry missing) | proof-evidence | 1 | yes |
| 1190 | The silent test is T8 with its stop (his: none) | proof-evidence | 1 | yes |
| 1087, 1088 | `tally` owes nothing for `F0-aimed` (his: the comparison alone) | lib | 1 | yes |
| the list | `M-FEE-NO-CAP` applied to version 4's settlement step | proof-compare | 1 | yes |
| the list | `M-OWED-CLEARED-BY-STEP` applied to it | proof-compare | 1 | yes |

"Red" is the number of tests that failed. For 1096, the two tests that caught the runner plant do not cite 1096.

## Not verified

- The whole leg and the release settlement test were not repeated; their counts are read from the author's logs.
- `attack mutants` as a command, and every attack suite above the scale `fast` but for the single cases in the tests above. Of the 90 mutants I applied two and the author six.
- The 18 ignored tests, and the other legs of the gate.
- The author's own plants were not run again.
- Two of his eight places (`judge_images`, the version 3 test streams), and the effect of the ninth and tenth, which no stream reaches today.
- Of the 147 open lines, those outside the sample.
- `cc/v3-close` and its merge.
