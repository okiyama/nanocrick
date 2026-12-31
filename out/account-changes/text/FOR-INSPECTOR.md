# Rules version 24, an account that changes during the year: for the inspector

Branch `cc/changes-text`, base `cc/v7-text` at `8836746e`, head `e416ff03`, not pushed. Worktree `/home/julian/Projects/nanocrick-changes-text`. Documents and Python only. Source: the decision draft on `cc/sk-account-changes` at `d54a2d63`.

Read in this order: `rules/account-changes-design.md`, `rules/account-changes-examples.md` (N2, N9, N10, N13, N15, N20 to N22, L3, L9, L21, L22, R1, R3, R7 to R11), `rules/account-changes-specs.md`, `decisions/account-changes.md`; then engine §12, world §16, proof §18.

## Where my reading differs from the rulings page or the draft

1. **Comment 52(a)(1)-3.ii is in neither.** When a limit is lowered in the first year of an account, fees above 25% of the lower limit are waived or credited. Nothing follows here, because the late fee is the only fee and is exempt (1026.52(a)(2)(i)). A later area that adds a fee has to look at a cut. Design §12 and §13.1 say so.
2. **Comment 11(a)-2 is in neither, and bears on question 9.** A refund of a credit balance is measured when it is due, and debits that have arrived by then count. The allowance after a cut (design §12) therefore speaks of open holds only, which are not yet debits.
3. **1026.55(b)(7)** (an index that is replaced) is one more case in which an issuer may raise a rate. The omission of rate changes stands as ruled.
4. **The draft's test for a used-up request limit is not enough.** Version 5's text compares the count with the limit for equality. After a limit is lowered below the count that test lets every request through. The new lines say `<` and `>=` (`CHANGE-042`, `-043`; engine design §12.1). The oracle's code has `>=` already (`oracle/src/legs.rs:220`); `card.limit` is not built yet on this branch.
5. **The set of the generator had to change.** With the values I first wrote, four of the eight floors were 0. `changes_world.py` found it; the values in world §16.1 are measured.
6. **"Overtaken" exists only inside one window.** A request number below `window_base` is a repeat whatever the limit. My first counter for the floor "overtaken requests after a removal" looked at `limit_next` and stayed 0.

## What was run

Python 3, `nice -n 15`, load above 50, no run spans a suspend (the last ended at 15:12 on 30 December). In `gym/card-year/third-model/account-changes/`:

| Command | Result |
|---|---|
| `changes_check.py examples` | 64 of 64 examples equal on both models, 2,012 values. 61 were worked by hand and committed before any model; N21, N22 and one row of R14 came later, for misreadings that no example caught, and were also written before they were played |
| `changes_check.py compare 400`, then `compare 400 400` | 1,000 streams with 348,404 records, 61,436 barriers and 7,360 restarts: 0 differences between the models, 0 violated invariants. Every counter of the situations wanted is above 0 in both halves; the rarest is a request declined with the count above the limit (36 and 34). Versions 7 and 24 give one table on all 124 pairs that meet the premise of `CHANGE-044`; of those that do not, 784 differ and 12 are equal |
| `changes_check.py misreadings 200` | 55 of 55 misreadings show on a stream and break an example (each run stops after 8 streams that show it; the rarest showed on 5 and 7 of 250). Two pass every invariant, and design §11 names both: the holds stored are those before the step, and the holds are stored for a cut only. 10 others are seen only by VG7, which needs the ingress |
| `changes_check.py planted` | 11 of 11 planted images: silent before, and exactly the wanted invariant after |
| `changes_check.py order 150` | the changes of a stream dealt out again: 614 orders compared, 370 of them with an overtaken change, 0 with other limits; 416 orders left out because a change was refused |
| `changes_check.py raised` | 1,356 numbers in the results of the examples raised by one, all noticed |
| `changes_prose.py` | nine groups of numbers in the design, the decision and the proof text are right; 124 numbers raised by one, all noticed |
| `changes_check.py write 160`, `vectors` | 160 vectors with 77,402 records, 9.2 MB; both models give each of them |
| `changes_world.py` | the set `changes`: 10,808 records, 176 changes, no dead letter, no break of W23. The eight floors: 522, 163, 59, 36, 7, 7, 19, 6. With both shares at 0 the bytes are those of `parts` at version 7 |
| `changes_world.py attacks` | kinds 69 to 79, twelve targets each: 69 to 73, 77 and 78 break W23, 74 to 77 and 79 give a dead letter each. Two changes exchanged (71) left the same limits in all twelve |

`lines_check.py [bounds]` and `sections_check.py` in this folder compare the documents with the base:

- `lines_check.py`: 2,762 lines before, 2,958 now, 196 new, all `[ ]`. No id twice, none lost, no marker changed, one "shall" in each new line, every new line cited by a design document, every cited id exists, no card network named in a specs file.
- `sections_check.py`: 255 references to sections, none wrong.

## Claims to check

- The highest number of a kind holds, whatever the order, as long as no change is refused (`CHANGE-045`). Beyond two empty places it does not: N9 and N10 have the same three records and differ by a TICK.
- Three records pin a limit for the run with `Q = 8`, and `Q / 3` rounded up in general; `changes_prose.py` tries every smaller set for `Q` 1 to 12.
- `LIMIT_SET` stays as it is and never undoes a numbered change (R3, R5, R6, O3).
- Without a numbered change and without a `LIMIT_SET` of 65,535 the versions 7 and 24 give one table (`CHANGE-044`).
- `old_value` and `held_before` are read by no rule. They are there for the credit-balance area.

## What changed against the draft, and why

- The answer to "what does a place that was refused count as": not empty, but it does not raise the highest number taken. The draft left it open. Counted as empty, three refused changes would block an account for good.
- The stored day is that in which the window ends, the rule of payments.
- The generator's rates of the draft (repeats and exchanges in ordinary streams) became mutation kinds, as version 7 does it.
- "Remove" is stored as 65,535 also where a `LIMIT_SET` wrote that value, because the slot does not say who wrote it. So the equality with version 7 has that one exception (R7, R8).

## Numbers taken

Record kind 21; slot kind CHANGE; run setting `changes_per_account` (`Q`); `CHANGE-001` to `-060`; VG1 to VG7; HR-G1 to HR-G11; `ENGINE-OPS-090` to `-097`; `ENGINE-TICK-044` to `-048`; `ENGINE-SETTLE-095`, `-096`; `ENGINE-RUN-236` to `-243`; `WORLD-549` to `-614`; `PROOF-1374` to `-1420`; draw concern 16, stream rank 8, property W23, mutation kinds 69 to 79; engine design §12, world design §16, proof design §18. The lanes written side by side take the same next numbers in the engine, world and proof leaves (openings does); the merge has to renumber one of them. No response code and no byte of an existing slot is taken. No break was found, so `BREAKS.md` is untouched.

## Shared-file changes to revisit at a merge

- `card-year-design.md`: §4 id plan, §5 path, §6 a paragraph, §8.1 Regulation B and the dates, §8.2 five hashes, §10 a row.
- `rules/rules-design.md`: §1 (table, two paragraphs), §2.1, §2.3, §2.4, §3.2, §3.4 (test 11), §4 zones, §6.1 (new step 3.3), §7, §9 to §11, §14, §17.
- `rules/rules-specs.md`, `approval-parts-specs.md`, `mid-year-rule-specs.md`, and the engine, world and proof specs: the bounded lines below. New chapters at the end of the three designs: engine §12, world §16, proof §18.
- The set `changes` is built on `parts`. If `parts` changes, its floor has to be measured again.
- The id plan: `slot_count` grows behind the approvals. A version between 7 and 24 that adds slots moves the CHANGE slots, and with them every slot number in the examples.
- `RULES_VERSIONS`, the version lists in engine, world and proof, and `8 ..= 23` in `ENGINE-RUN-231`: each version between adds its number.
- `unknown_kind` offers 22 at version 24.
- Step order: changes come after everything a step does for its closed days and before `open_to_buy`. An area that adds work there has to say on which side it stands.
- `LIMIT-042` lists every byte that settlement writes.

## Forks taken, for Julian

1. **How far a change may run ahead: two missing numbers.** The issuer numbers its changes. If one arrives while more than two before it are missing, it is refused for good. *Rests on* no source; it is a guess. A greater number believes a wrong message sooner; a smaller one loses more good changes when messages are lost. *Case:* limit 90,000 by change 0; changes 1 to 3 lost; change 4 (80,000) is refused and the limit stays 90,000 until the issuer repeats one of 1 to 3. *To reverse:* one constant, but under a new version number, since the version says which messages are believed.
2. **Eight changes for an account in a run.** Also a guess. It is a setting; another number costs 64 bytes for each account and place.
3. **A refused change stays refused** when the gap fills later. Letting it wait would apply it months later. *To reverse:* a rule of one line, and the examples N9, N11, N14, N20.
4. **A limit lowered below what is owed.** The account owes 60,000 and holds 20,000 under a limit of 100,000; the limit becomes 70,000. *Taken:* the approval stands, 80,000 are owed after clearing, nothing can be spent until the debt is below 70,000, no fee. *Else:* the cut waits until debt and holds fit (a cardholder avoids it by spending), or the approval is taken back. The merchant collects the 20,000 all the same, and the cardholder can spend another 10,000 meanwhile, so 90,000 can be owed. *Rests on* 12 CFR 1026.56(b)(2) for paying without a fee. No past-due mark depends on it: the minimum payment follows from the balance alone.
5. **A cut takes effect at the next settlement step**, up to an hour later. A purchase in between is approved under the old limit (L9). At once would need the change in the account's own slot, where two bytes are left.
6. **Payout of a credit balance after a cut.** Limit 100,000, 5,000 in credit, 20,000 held, cut to 10,000: by the limit in force the cardholder gets 0; *taken:* 5,000, because the holds from before the cut are measured by the old limit. *The price:* with 5,000,000 in credit, 5,000,000 held and a cut to 0, 100,000 are paid and later owed. It is written as a need of the credit-balance area. This and fork 3 are the ones I am least sure of.
7. **A removed request limit** means that no request is declined for its number any more, also one that a later request overtook. That holds for the stored value 65,535 whoever wrote it, so an account whose old record set 65,535 behaves otherwise at 24 than at 7 (R7, R8).
8. **No letter after a cut.** Regulation B asks for a notice within 30 days (12 CFR 1002.9(a)). The card year records none and says so.

## Not verified

- No Rust was run or built. Nothing of version 24 exists in code.
- The world text was checked by a Python generator that writes records only: no manifest, no digest of a manifest, and none of the kinds 1 to 68 over `changes`. The floor of `hostile-changes` (`PROOF-1384`) was not measured.
- The mutant table (proof §18.7) names what the Python misreadings break. The Rust mutants are for the code lane.
- Not guarded by any script: sentences without a number, the figures taken from a source, and most numbers in the engine, world and proof lines.
- The 48,468 cents of the appendix are recomputed under one reading: 47,500 for a cycle of 31 days at 24% / 365.
- The needs of other areas (design §12) were written from their texts as they stand on their branches; none of them was played together with this version.

## Rust tests that read changed files, and places for the builders

- `tests/proof-errors.rs:164` reads proof design from "The suite must be able to fail" to the next chapter; that part is unchanged. `tests/proof-core/versions.rs:606` reads world lines that name scale `release`; none was added or changed. Both are for the inspector to run. No other test reads a document I changed (search for `docs/intent` in `tests/`, `src/`, `oracle/`).
- **The program on this branch follows versions 1 to 4.** The request limit of version 5 and the parts of version 7 are not built in the engine; only the oracle has version 5. The code of version 24 therefore comes after both.
- `src/wire/consts.rs:6`: `RULES_VERSIONS` is a range, `1..=4`. A range cannot hold 1 to 5, 7 and 24, so it has to become a list. Its readers: `src/wire/plan.rs:245`, `src/run/inputs.rs:49`, `:55` (the message "follows 1 to 4") and `:72`.
- Kinds, slots, id plan and run parameters: `src/wire/`, `src/run/`; tests `tests/wire.rs`, `tests/run-start.rs`, `tests/run-assemble.rs`, `tests/ops/declarations.rs`.
- The test for a used-up request limit: `card.limit` is not built yet and has to compare with `<`. The oracle does (`oracle/src/legs.rs:220`).
- Step order and write set: `src/settle/settlement.rs`, `tests/settle.rs`.
- Generator: `src/world/request.rs:9` (`MUTATION_KINDS` has 46 names, `mutation_kinds` slices it by version, and version 24 skips no kind of version 7), `src/world/params.rs:539` (`set_rules_version`), `src/world/manifest.rs`, `src/world/edited.rs`; tests `tests/world-params.rs`, `tests/world-mutate.rs`, `src/world/mutate/tests.rs`, `src/world/edited/tests.rs`.
- Proof: `src/proof/check.rs` (VL2, VL4, VL5 in another form), `src/proof/compare.rs` (names of slots), the suite counts in `tests/proof-core/`.

## Bounded lines, before and after

136 lines, of which 69 are `[x]` and stay so, by the practice of versions 5 and 7: a longer list of versions leaves the marker. No line lost its marker and none is new as `[x]`. Only the changed words are shown, with their neighbours; `lines_check.py bounds` prints this list.

- ENGINE-OPS-060 [ ]: "stream brings about, treated" -> "stream brings about where `R` is 23 or lower, treated"
- ENGINE-TICK-037 [ ]: "AUTH slots, at every" -> "AUTH slots, where `R`"; "slots, at every `R`." -> "slots, where `R` is"; "at every `R`." -> "where `R` is 23 or lower, and for any content of bytes `42..48` where it is 24 or higher."
- ENGINE-RUN-144 [x]: "3, 4, 5 or" -> "3, 4, 5, 7 or"; "5 or 7, `Options::apply_version`" -> "7 or 24, `Options::apply_version`"
- ENGINE-RUN-145 [x]: "3, 4, 5 and" -> "3, 4, 5, 7 and"; "5 and 7, then" -> "7 and 24, then"
- ENGINE-RUN-146 [x]: "3, 4, 5 and" -> "3, 4, 5, 7 and"; "5 and 7, then" -> "7 and 24, then"
- ENGINE-RUN-148 [x]: "3, 4, 5 and" -> "3, 4, 5, 7 and"; "5 and 7, then" -> "7 and 24, then"
- ENGINE-RUN-036 [x]: "3, 4, 5 and" -> "3, 4, 5, 7 and"; "5 and 7, then" -> "7 and 24, then"
- ENGINE-TICK-040 [ ]: "`R` is 7, `Settlement`" -> "`R` is 7 or higher, `Settlement`"
- ENGINE-RUN-228 [ ]: "`R` 7 and" -> "`R` 7 or 24 and"
- ENGINE-RUN-229 [ ]: "`R` 7 and" -> "`R` 7 or 24 and"
- ENGINE-RUN-231 [ ]: "version is 6, then" -> "version is 6 or lies in `8 ..= 23`, then"
- ENGINE-RUN-234 [ ]: "at rules version 7" -> "at rules versions 7"; "version 7 and" -> "versions 7 and 24 and"; "at every version from 1 to 7." -> "at every version."
- ENGINE-RUN-235 [ ]: "at rules version 7" -> "at rules versions 7"; "version 7 for" -> "versions 7 and 24 for"; "ranges, and for" -> "ranges, and at rules version 7 for"
- PROOF-575 [ ]: "3, 4, 5 or" -> "3, 4, 5, 7 or"; "5 or 7." -> "7 or 24."
- PROOF-577 [ ]: "3, 4, 5 and" -> "3, 4, 5, 7 and"; "5 and 7, then" -> "7 and 24, then"
- PROOF-646 [ ]: "3, 4, 5 or" -> "3, 4, 5, 7 or"; "5 or 7 and" -> "7 or 24 and"
- PROOF-666 [ ]: "3, 4, 5 and" -> "3, 4, 5, 7 and"; "5 and 7, also" -> "7 and 24, also"
- PROOF-597 [ ]: "3, 4, 5 and" -> "3, 4, 5, 7 and"; "5 and 7, then" -> "7 and 24, then"
- PROOF-1319 [ ]: "version than 7, whatever" -> "version than 7 and 24, whatever"
- PROOF-1321 [ ]: "`--rules-version 7` is" -> "`--rules-version 7` or `--rules-version 24` is"
- PROOF-1351 [ ]: "= 7` and" -> "= 7` or `R = 24` and"
- RULES-LIFE-048 [ ]: "C ..= slot_count −" -> "C ..= A ×"; "..= slot_count − 1`)" -> "..= A × (2"; "slot_count − 1`) or" -> "A × (2 + C + N)`) or"
- RULES-LIFE-051 [ ]: "`R` is 7, if" -> "`R` is 7 or higher, if"; "6 and 8, then" -> "6 and 8 and, where `R` is 24 or higher, 21, then"
- RULES-LIFE-056 [ ]: "`R` is 7, the" -> "`R` is 7 or higher, the"
- RULES-LIFE-070 [ ]: "`R` is 7, when" -> "`R` is 7 or higher, when"; "to 31; and" -> "to 31; where `R` is 24 or higher, for an `ACCOUNT_CHANGE`, bytes 0, 1, 4 to 7 and 12 to 15; and"; "AUTH, a LIMIT or" -> "AUTH, a LIMIT, a LIFE or"; "or a LIFE line" -> "or a CHANGE line"
- RULES-LIMIT-003 [ ]: "of AUTH slots." -> "of AUTH slots and, where `R` is 24 or higher, `CHANGE.old_value` (`u32` at byte 56) of CHANGE slots."
- RULES-LIMIT-022 [ ]: "not 0 and" -> "not 0 and, where `R` is 24 or higher, not 65,535 and"
- RULES-LIMIT-023 [ ]: "40) not 0, `n" -> "40) not 0 and, where `R` is 24 or higher, not 65,535, `n"
- RULES-LIMIT-024 [ ]: "40) not 0, `n" -> "40) not 0 and, where `R` is 24 or higher, not 65,535, `n"
- RULES-LIMIT-027 [ ]: "or `LIMIT-024` to" -> "or `LIMIT-024` or, where `R` is 24 or higher, `CHANGE-042` or `CHANGE-043` to"; "order is counted." -> "order is counted where a limit counts at all."
- RULES-LIMIT-040 [ ]: "of `auth(a)` unchanged." -> "of `auth(a)` unchanged by the close."
- RULES-LIMIT-042 [ ]: "of AUTH slots," -> "of AUTH slots and, where `R` is 24 or higher, bytes 24 to 27 and 40 to 41 of AUTH slots and 40 to 48 and 52 to 59 of CHANGE slots,"; "SETTLE, STMT, LIFE or" -> "SETTLE, STMT, LIFE, LIMIT or"; "LIFE or LIMIT line" -> "LIMIT or CHANGE line"
- RULES-LIMIT-044 [ ]: "`R` is 5 or" -> "`R` is in `5"; "is 5 or higher," -> "is in `5 ..="; "5 or higher, when" -> "in `5 ..= 23`, when"
- RULES-LIMIT-046 [ ]: "`R` is 5 or" -> "`R` is in `5"; "is 5 or higher," -> "is in `5 ..="; "5 or higher, when" -> "in `5 ..= 23`, when"
- RULES-LIMIT-047 [ ]: "`R` is 5 or" -> "`R` is in `5"; "is 5 or higher," -> "is in `5 ..="; "5 or higher, when" -> "in `5 ..= 23`, when"
- RULES-LIMIT-048 [ ]: "gives them, and" -> "gives them, VL2 in version 24 in that of `CHANGE-053`, and"
- RULES-WIRE-007 [x]: "If `1" -> "Where the run parameter `R` is 23 or lower, if `1"
- RULES-WIRE-124 [x]: "3, 4, 5 and" -> "3, 4, 5, 7 and"; "5 and 7, then" -> "7 and 24, then"
- RULES-WIRE-013 [ ]: "3, 4, 5 or" -> "3, 4, 5, 7 or"; "5 or 7), in" -> "7 or 24), in"
- RULES-WIRE-016 [x]: "`clearing_s` and `settled_s`) from" -> "`clearing_s` and `settled_s`, and `CHANGE.change_s` where the run parameter `R` is 24 or higher) from"
- RULES-WIRE-017 [x]: "byte 20) of" -> "byte 20) or, where the run parameter `R` is 24 or higher, `CHANGE.change_s` (`u32` at byte 12) of"
- RULES-WIRE-020 [x]: "or higher) as" -> "or higher) and an `ACCOUNT_CHANGE` with `kind` 2 (`CHANGE-010`) as"
- RULES-WIRE-030 [x]: "The card" -> "Where the run parameter `R` is 23 or lower, the card"
- RULES-WIRE-072 [x]: "C ..= slot_count −" -> "C ..= A ×"; "..= slot_count − 1`)," -> "..= A × (2"; "slot_count − 1`), then" -> "A × (2 + C + N)`), then"
- RULES-WIRE-073 [x]: "every host check and" -> "every host check, is no `ACCOUNT_CHANGE` (`category_code` 21 where the run parameter `R` is 24 or higher) and"
- RULES-WIRE-078 [x]: "C ..= slot_count −" -> "C ..= A ×"; "..= slot_count − 1`)," -> "..= A × (2"; "slot_count − 1`), then" -> "A × (2 + C + N)`), then"
- RULES-WIRE-114 [x]: "APPROVAL slots only" -> "APPROVAL slots and, where `R` is 24 or higher, of bytes 16 to 63 of CHANGE slots only"
- RULES-SETTLE-022 [x]: "byte 4) and `AUTH.credit_limit`" -> "byte 4) and, where the run parameter `R` is 23 or lower, `AUTH.credit_limit`"
- RULES-INV-013 [ ]: "higher; where the" -> "higher; where `R` is 24 or higher, 2 to 3, 8 to 11, 16 to 39, 49 to 51 and 60 to 63 of every CHANGE slot; where the"
- WORLD-005 [x]: "§2.5, §2.6, §2.7 or" -> "§2.5, §2.6, §2.7, §15.1 or"; "§2.7 or §15.1 the" -> "§15.1 or §16.1 the"
- WORLD-007 [x]: "If the" -> "Where the rules version is 7 or lower, if the"
- WORLD-243 [x]: "3, 4, 5 and" -> "3, 4, 5, 7 and"; "5 and 7, then" -> "7 and 24, then"
- WORLD-244 [x]: "3, 4, 5 and" -> "3, 4, 5, 7 and"; "5 and 7, an" -> "7 and 24, an"
- WORLD-303 [x]: "3, 4, 5 or" -> "3, 4, 5, 7 or"; "5 or 7, and" -> "7 or 24, and"; "3, 4, 5 or" -> "3, 4, 5, 7 or"; "5 or 7, and" -> "7 or 24, and"; "is 4, 5 or" -> "is 4, 5, 7 or"; "5 or 7, and" -> "7 or 24, and"
- WORLD-305 [x]: "3, 4, 5 and" -> "3, 4, 5, 7 and"; "5 and 7, then" -> "7 and 24, then"
- WORLD-344 [x]: "3, 4, 5 and" -> "3, 4, 5, 7 and"; "5 and 7, an" -> "7 and 24, an"
- WORLD-345 [x]: "3, 4, 5 or" -> "3, 4, 5, 7 or"; "5 or 7 parameters" -> "7 or 24 parameters"
- WORLD-346 [x]: "3, 4, 5 or" -> "3, 4, 5, 7 or"; "5 or 7 parameters" -> "7 or 24 parameters"
- WORLD-374 [x]: "than 4, 5 and" -> "than 4, 5, 7 and"; "5 and 7, an" -> "7 and 24, an"
- WORLD-375 [x]: "version 4, 5 or" -> "version 4, 5, 7 or"; "5 or 7 parameters" -> "7 or 24 parameters"
- WORLD-376 [x]: "version 4, 5 or" -> "version 4, 5, 7 or"; "5 or 7 parameters" -> "7 or 24 parameters"
- WORLD-377 [x]: "version 4, 5 or" -> "version 4, 5, 7 or"; "5 or 7 parameters" -> "7 or 24 parameters"
- WORLD-409 [ ]: "version than 5 and" -> "version than 5, 7 and"; "5 and 7, an" -> "7 and 24, an"
- WORLD-410 [ ]: "rules version 5 or" -> "rules version 5, 7 or"; "5 or 7 have" -> "7 or 24 have"
- WORLD-411 [ ]: "rules version 5 or" -> "rules version 5, 7 or"; "5 or 7 have" -> "7 or 24 have"
- WORLD-412 [ ]: "rules version 5 or" -> "rules version 5, 7 or"; "5 or 7 whose" -> "7 or 24 whose"
- WORLD-085 [x]: "3, 4, 5 or" -> "3, 4, 5, 7 or"; "5 or 7), or" -> "7 or 24), or"
- WORLD-088 [x]: "3, 4, 5 or" -> "3, 4, 5, 7 or"; "5 or 7, and" -> "7 or 24, and"
- WORLD-091 [x]: "2 to 5 and" -> "2 to 5, 7 and"; "5 and 7 with" -> "7 and 24 with"
- WORLD-100 [x]: "The card" -> "Where the rules version is 7 or lower, the card"
- WORLD-216 [x]: "§2.5, §2.6, §2.7 or" -> "§2.5, §2.6, §2.7, §15.1 or"; "§2.7 or §15.1, or" -> "§15.1 or §16.1, or"
- WORLD-273 [x]: "3, 4, 5 or" -> "3, 4, 5, 7 or"; "5 or 7, the" -> "7 or 24, the"
- WORLD-276 [x]: "3, 4, 5 or" -> "3, 4, 5, 7 or"; "5 or 7, the" -> "7 or 24, the"
- WORLD-278 [x]: "3, 4, 5 and" -> "3, 4, 5, 7 and"; "5 and 7 has" -> "7 and 24 has"
- WORLD-279 [x]: "3, 4, 5 or" -> "3, 4, 5, 7 or"; "5 or 7 lacks" -> "7 or 24 lacks"
- WORLD-358 [x]: "3, 4, 5 or" -> "3, 4, 5, 7 or"; "5 or 7, the" -> "7 or 24, the"
- WORLD-359 [x]: "3, 4, 5 and" -> "3, 4, 5, 7 and"; "5 and 7 has" -> "7 and 24 has"
- WORLD-360 [x]: "3, 4, 5 or" -> "3, 4, 5, 7 or"; "5 or 7 lacks" -> "7 or 24 lacks"
- WORLD-361 [x]: "3, 4, 5 or" -> "3, 4, 5, 7 or"; "5 or 7 manifest" -> "7 or 24 manifest"
- WORLD-381 [x]: "is 4, 5 or" -> "is 4, 5, 7 or"; "5 or 7, the" -> "7 or 24, the"
- WORLD-382 [x]: "is 4, 5 or" -> "is 4, 5, 7 or"; "5 or 7, the" -> "7 or 24, the"
- WORLD-383 [x]: "of 4, 5 and" -> "of 4, 5, 7 and"; "5 and 7 has" -> "7 and 24 has"
- WORLD-384 [x]: "is 4, 5 or" -> "is 4, 5, 7 or"; "5 or 7 lacks" -> "7 or 24 lacks"
- WORLD-385 [x]: "version 4, 5 or" -> "version 4, 5, 7 or"; "5 or 7 manifest" -> "7 or 24 manifest"
- WORLD-423 [ ]: "version is 5 or" -> "version is 5, 7 or"; "5 or 7, the" -> "7 or 24, the"
- WORLD-424 [ ]: "version is 5 or" -> "version is 5, 7 or"; "5 or 7, the" -> "7 or 24, the"
- WORLD-426 [ ]: "`rules_version` is 5 or" -> "`rules_version` is 5, 7 or"; "5 or 7 lacks" -> "7 or 24 lacks"
- WORLD-427 [ ]: "rules version 5 or" -> "rules version 5, 7 or"; "5 or 7 has" -> "7 or 24 has"
- WORLD-429 [ ]: "version is 5 or" -> "version is 5, 7 or"; "5 or 7, and" -> "7 or 24, and"
- WORLD-280 [x]: "3, 4, 5 and" -> "3, 4, 5, 7 and"; "5 and 7 and" -> "7 and 24 and"
- WORLD-313 [x]: "3, 4, 5 and" -> "3, 4, 5, 7 and"; "5 and 7." -> "7 and 24."
- WORLD-325 [x]: "3, 4, 5 or" -> "3, 4, 5, 7 or"; "5 or 7, then" -> "7 or 24, then"
- WORLD-109 [x]: "version is 5 or" -> "version is 5, 7 or"; "5 or 7, and," -> "7 or 24, and,"; "it is 7, that" -> "it is 7 or 24, and W23 where it is 24, that"
- WORLD-124 [x]: "If a" -> "If the `primary_value` of a"; "a data record's `primary_value`" -> "a data record that"; "data record's `primary_value` lies" -> "data record that is no change lies"
- WORLD-127 [x]: "version is not 7," -> "version is neither 7"; "is not 7, if" -> "is neither 7 nor 24, if"
- WORLD-281 [x]: "3, 4, 5 or" -> "3, 4, 5, 7 or"; "5 or 7 is" -> "7 or 24 is"
- WORLD-282 [x]: "3, 4, 5 or" -> "3, 4, 5, 7 or"; "5 or 7, the" -> "7 or 24, the"
- WORLD-283 [x]: "3, 4, 5 or" -> "3, 4, 5, 7 or"; "5 or 7, the" -> "7 or 24, the"
- WORLD-284 [x]: "3, 4, 5 or" -> "3, 4, 5, 7 or"; "5 or 7, a" -> "7 or 24, a"
- WORLD-285 [x]: "3, 4, 5 or" -> "3, 4, 5, 7 or"; "5 or 7, a" -> "7 or 24, a"
- WORLD-286 [x]: "3, 4, 5 and" -> "3, 4, 5, 7 and"; "5 and 7, `world::check`" -> "7 and 24, `world::check`"
- WORLD-388 [x]: "version 4, 5 or" -> "version 4, 5, 7 or"; "5 or 7, a" -> "7 or 24, a"
- WORLD-389 [x]: "of 4, 5 and" -> "of 4, 5, 7 and"; "5 and 7, where" -> "7 and 24, where"
- WORLD-437 [ ]: "version is 5 or" -> "version is 5, 7 or"; "5 or 7, if" -> "7 or 24, if"
- WORLD-438 [ ]: "version is 5 or" -> "version is 5, 7 or"; "5 or 7, if" -> "7 or 24, if"
- WORLD-439 [ ]: "version is neither 5" -> "version is none of"; "is neither 5 nor" -> "is none of 5,"; "neither 5 nor 7," -> "none of 5, 7"; "5 nor 7, `world::check`" -> "of 5, 7 and 24, `world::check`"
- WORLD-312 [x]: "3, 4, 5 and" -> "3, 4, 5, 7 and"; "5 and 7, `world::check`" -> "7 and 24, `world::check`"
- WORLD-132 [x]: "3, 4, 5 and" -> "3, 4, 5, 7 and"; "5 and 7, or" -> "7 and 24, or"
- WORLD-150 [x]: "3, 4, 5 or" -> "3, 4, 5, 7 or"; "5 or 7, `payments`" -> "7 or 24, `payments`"
- WORLD-289 [x]: "3, 4, 5 or" -> "3, 4, 5, 7 or"; "5 or 7, `world::mutate`" -> "7 or 24, `world::mutate`"
- WORLD-445 [ ]: "rules version 5 or" -> "rules version 5, 7 or"; "5 or 7, `world::mutate`" -> "7 or 24, `world::mutate`"
- WORLD-364 [x]: "3, 4, 5 or" -> "3, 4, 5, 7 or"; "5 or 7 base" -> "7 or 24 base"
- WORLD-394 [x]: "version 4, 5 or" -> "version 4, 5, 7 or"; "5 or 7 base" -> "7 or 24 base"
- WORLD-447 [ ]: "rules version 5 or" -> "rules version 5, 7 or"; "5 or 7 base" -> "7 or 24 base"
- WORLD-164 [x]: "at version 7) and" -> "at version 7, 22 at version 24) and"
- WORLD-194 [x]: "3, 4, 5 or" -> "3, 4, 5, 7 or"; "5 or 7, `payments`" -> "7 or 24, `payments`"
- WORLD-468 [ ]: "rules version 7, it" -> "rules version 7 or 24, it"; "number, remove the" -> "number, remove the change settings, the"
- WORLD-469 [ ]: "version than 7, an" -> "version than 7 and 24, an"
- WORLD-470 [ ]: "version 7 have" -> "version 7 or 24 have"
- WORLD-471 [ ]: "version 7 have" -> "version 7 or 24 have"
- WORLD-472 [ ]: "version 7 whose" -> "version 7 or 24 whose"
- WORLD-503 [ ]: "version is 7, the" -> "version is 7 or 24, the"
- WORLD-504 [ ]: "version is 7, the" -> "version is 7 or 24, the"
- WORLD-506 [ ]: "`rules_version` is not 7" -> "`rules_version` is neither 7"; "not 7 has" -> "neither 7 nor 24 has"
- WORLD-507 [ ]: "is 7 lacks" -> "is 7 or 24 lacks"
- WORLD-508 [ ]: "version 7 has" -> "version 7 or 24 has"
- WORLD-510 [ ]: "version is 7, and" -> "version is 7 or 24, and"
- WORLD-516 [ ]: "version is 7, `world::check`" -> "version is 7 or 24, `world::check`"
- WORLD-517 [ ]: "version is 7, `world::check`" -> "version is 7 or 24, `world::check`"
- WORLD-518 [ ]: "version is 7, `world::check`" -> "version is 7 or 24, `world::check`"
- WORLD-519 [ ]: "version is 7, if" -> "version is 7 or 24, if"
- WORLD-520 [ ]: "version is 7, if" -> "version is 7 or 24, if"
- WORLD-521 [ ]: "version is not 7," -> "version is neither 7"; "is not 7, `world::check`" -> "is neither 7 nor 24, `world::check`"
- WORLD-524 [ ]: "rules version 7, `world::mutate`" -> "rules version 7 or 24, `world::mutate`"
- WORLD-526 [ ]: "version 7 base" -> "version 7 or 24 base"
- WORLD-527 [ ]: "rules version 7, `world::mutate`" -> "rules version 7 or 24, `world::mutate`"
