## 9. What O6 and E6 read first, and what they do not build yet

### O6

1. `NOTES/out/v6/P6.md` §1.2, §1.3, §1.5 and the brief of O6; `NOTES/out/v6/RULINGS-V6.md`; sections 4 to 6 of this page.
2. `rules/stand-in-design.md`, whole. §2 (terms, the four parameters and their ranges), §3 (records: kind 7, `answer_ms`), §4 (slots and codes), §5 (intake), §6 (settlement), §7 (what stand-in means for versions 3, 4 and 5), §9 (invariants and the new forms of V8, V10, V11, V13, V16, V17, V28), §11, §12.
3. `rules/stand-in-specs.md`: "Who is bound", `STANDIN-001` to `091`, and both tables of counterparts at its end (the 23 lines that end at 5).
4. `rules/stand-in-examples.md`, S01 to S72.
5. `rules/rules-specs.md`: the paragraphs "Who is bound", "Words", "Notation", "Rules version 6". `rules/rules-design.md` where it names version 6: §1, §2.1, §3.2, §3.4, §4.1 to §4.4, §4.6, §5.2, §5.3, §6.3, §7, §9, §11.
6. `rules/approval-life-specs.md` and the LIMIT part of `rules/mid-year-rule-specs.md`, with their "Who is bound".
7. `proof/proof-design.md` §9.1, and the lines `PROOF-206`, `207`, `597`, `1065`, `1067`, `1205`, `1353` to `1355`, `1377`.
8. In the oracle: `oracle/src/plan.rs:47` (`1..=5`, the place that refuses 6) and lines 69 to 105 (the version thresholds); `oracle/src/settle.rs:561` to `567`; `oracle/tests/invariants.rs`, `approval_life_streams.rs` and `request_limit_streams.rs` for the invariant rows of section 4.

### E6, and W6 in it

1. `NOTES/out/v6/P6.md` §1.2, §1.3, §1.5 and the brief of E6; `RULINGS-V6.md`; sections 3 to 6 of this page.
2. `engine/engine-design.md`: §2, §3.1 to §3.5, §4.1 to §4.3, §5.1, §5.4, §5.7. Version 6 has no section of its own there; it is written into these (searched: §2, §3.2, §3.3, §4.1, §4.2, §4.3, §5.1 and §5.7 name it).
3. `engine/engine-specs.md`: `OPS-079` to `099`, `TICK-039` to `045`, `SETTLE-089` to `092`, `RUN-228` to `234`, and the 75 old lines of section 3.
4. `rules/stand-in-design.md` and `rules/stand-in-specs.md` as for O6; `rules/rules-design.md` §3.2, §3.4, §4.3, §4.6, §5.2, §5.3, §6.3.
5. **Silent at 6 in `src/wire`** (the plan names the second and the fourth):
   - `record.rs:60`: `5 if matches!(rules_version, 2..=5)`. At 6 a `PAYMENT` would be an unknown kind.
   - `record.rs:61`: `6 if rules_version == 5`.
   - `layout.rs:668` to `669`: `3..=5 => 2`, `_ => 0`. At 6 LEDGER and STATEMENT would get the layout of version 1.
   - `layout.rs:673`: `AUTH[(rules_version == 5) as usize]`.
6. **In `src/settle/settlement.rs:432`** the arm `_ => approval.set_state(state::DECLINED)` catches every response code it does not name. Code 6 must not fall into it.
7. **What E6 cannot do alone:** `src/run/inputs.rs:60` takes a version only when `Rules::of` knows it, `src/run/constants.rs:36` to `46` reads the parameters through `Rules`, and the tests of settlement build a `Manifest` from `WorldParams { rules, .. }`. All of that is `src/world/params.rs` and `manifest.rs`, which are G6's (section 10, item 1).

### Not to be built yet

The merged text holds versions 7 to 18, 20 and 21 and the year change. Version 6 builds none of it. Where an old or a new line of version 6 names it, the clause is an exception for later and cannot be proved now:

- **The list of versions.** Lines say "1, 2, … 18, 20 or 21". `RULES_VERSIONS` ends at 6; 7 and up are refused until each is built (`P6.md` §2.2).
- **The year change** (`rules/year-change-design.md`, engine §5.8, `SWITCH-054` and higher, `first.manifest`, the image `PROOF-1405` names). The clauses "of a changed year" in `STANDIN-051`, `070`, `072`, `073`, `078`, `ENGINE-TICK-041` to `043`, `045`, `PROOF-1341`, `1344`, `1345`. At version 6 `ENGINE-RUN-233` and `234` say all there is: a change into 6 or out of it is refused.
- **Version 7:** bits 3 to 5 of `APPROVAL.legs`, the kind `REVERSAL`, the state `REVERSED` (`PROOF-1194`), APPROVAL bytes 24 to 31 (`RULES-INV-013`), the forms of V8 and V11 for 7.
- **Version 8:** AUTH bytes 6 to 7 (`STANDIN-026`), `INTEREST-039` (`STANDIN-072`), the form of V13 for 8.
- **Version 9:** refund slots and the new `slot_count` (`WORLD-007`, `WORLD-100`, `RULES-WIRE-017`), `REFUND-054`.
- **Version 10:** bytes and a scratch byte for `card.edge` (`ENGINE-OPS-003`, `008`, `028` end at 9), forged requests (`PROOF-050`).
- **Version 12:** the wider masks (`ENGINE-OPS-004`, `005`, `025`, `026` end at 11).
- **Version 13:** which approvals a step visits (`ENGINE-SETTLE-070`, `076`, `087`, `ENGINE-TICK-033` end at 12), `LIFE-163` (`STANDIN-067`), `ENGINE-SETTLE-194`.
- **Version 15:** a `PAYMENT` addressed elsewhere (every "lower than 15"), `PAY-077` (`RULES-LIFE-020`).
- **Version 17:** an `ADVICE` that does not set bit 2 (`ENGINE-SETTLE-091`), AUTH bytes 46 to 47 (`ENGINE-TICK-037`), the limits over a block of days. `STANDIN-092` and higher are its lines; there is no free STANDIN number.
- **Version 18:** openings after the first TICK (`WORLD-028`, `029`, `120` end at 17).
- **Versions 20 and 21:** a network that does not always pass (`ENGINE-OPS-013` ends at 19), and what stands in front of the engine (`ENGINE-RUN-069`, `121`, `129`, `ENGINE-SETTLE-078`, `PROOF-050`, `083`, `088`, `435` end at 20).

For O6 the same list holds for the rules lines. `Model::from_table` (`PROOF-1377`) is for tests of version 6; it is not the start of a changed year.

## 10. What the plan must change

1. **E6 waits for a part of G6, and G6 waits for O6.** The run module takes the rules version and every version parameter from the world's `Rules` and `Manifest` (section 9, E6, item 7). With W6 alone `RunConstants::new` takes `R` = 6, but no `Manifest` can state the parameters of version 6, and `start` refuses the version. So `ENGINE-RUN-228` to `234`, every old `RUN` line, the resumed runs of `TICK` and `SETTLE` and the tests of settlement that build a manifest cannot be shown at 6 before `Rules::of(6)` and the manifest of version 6 exist. Proposed: the groups "Parameters and refusals" and "Manifest" of G6 (with `WORLD-465` to `476` and `497` to `506`) become its first commits, started beside W6 and handed over like W6. They need no oracle.
2. **Files of `src/proof` without an owner in §1.3:** `generate_cmd.rs`, `rundir.rs` (their lines are with J6a here), `check_cmd.rs` (C6), `schedule.rs`, `probe.rs`, `parent.rs`, `measure.rs` (S6), `export_cmd.rs`, `sim.rs`, `power.rs` (no line of version 6).
3. **J6a needs `src/proof/predict.rs`, which §1.3 gives to X6.** `oracle_params` must hand the four stand-in parameters to the model before a `compare` over `standin` can end with 0 differences (`PROOF-216`, section 6).
4. **`PROOF-427`:** open it now, or move `PROOF-1321` and `PROOF-1323` from C6 to J6a (section 6).
5. **The brief of T6 calls the list "work for J6a, C6 and X6".** By the lane that must write something: G6 106, E6 69 and evidence for 140 more, O6 5 and evidence for 170, W6 7 and evidence for 22, C6 41 and evidence for 23, J6a 9, S6 6, X6 4. The briefs of O6, E6 and G6 should name sections 3 and 4 of this page.
6. **`MARKS.txt` needs two more columns:** the program the row is about (oracle or pipeline), because two lanes hand over the same id, and whether the row is a version-less line proved again.
7. **The brief of W6 names two silent places; there are four, and one in settlement** (section 9).
8. **An edge line is proved by two lanes.** W6 shows that 99 is refused; that 6 is taken can be shown only after G6. J6a sets the marker with both.
9. **Version 7 starts with a reopening.** By D-1006 about 390 of these lines and the "6 or higher" lines among the 264 new ones are open again when its text is joined. The lane that does it needs `classify.py` and this page.

## 11. How this was made, and what was not verified

- `T6/reader/lbl/build.sh` (shell and `awk`) gives each of the 420 its lane by the rules of section 2 and writes this page from the files beside it: `info.tsv` is every line of the specs files at `a3964d8f` with its section and marker; `cites.tsv` is a `grep` of every `NC-GYM-CARD-…` id in `gym/card-year` at `2af7f04b` (the two commits after it changed no Rust file), by source area; `lines-by-lane.tsv` is the result, one row a line.
- `lines_by_lane_check.sh` (shell, `grep` and `awk`; a quarter of a second) shares no code and no table with `build.sh`. It reads this page, `T6/reopened.txt` and the specs files of `cc/v6` and of `e09a6038`, the commit version 5 was built at. It passes on this page and fails on each of ten copies broken in one place (an id dropped, an id in two lanes, a line of the year change placed, another marker lane, a row dropped, an open line given as "stays", "(to 6)" dropped, an id missing in section 8, a lane that is none, a two-program row without the oracle).
- I read every one of the 420 lines in a shortened form and the 47 of section 6 in full. The notes of sections 3, 5 and 6 are mine, not a script's.
- **"test" is an estimate.** I did not open the tests. Where I wrote "code" I saw the place in the source or the line names a list that must change; where I wrote "test" there may still be code to change.
- **The pipeline lane of a two-program line** (W6 or E6) follows where the line is cited today. A line cited in `src/wire` and in `src/ops` went to E6, but for `RULES-LIMIT-004` and `RULES-LIMIT-005`, which I gave to W6 by hand (the kind table).
- **Not checked:** that every old line is still true of the rules at version 6 as the text says ("every other line that holds at version 5 holds at version 6 as well"). A lane that finds one that is not reports it; `stand-in-specs.md` has the counterparts only for lines that end at 5.
- **Not searched:** further version-less lines of the kind of `PROOF-216`.
