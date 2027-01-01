# Rules version 24, an account that changes during the year: for the inspector

Branch `cc/changes-text`, base `cc/v7-text` at `8836746e`, head `495d6b45`, not pushed. **Start with *Second round* at the end: the payout after a cut is decided there, and its numbers replace all those above it.** The first round ended at `e416ff03`; what changed since is under *Fix round* at the end, and its numbers replace those above it. Worktree `/home/julian/Projects/nanocrick-changes-text`. Documents and Python only. Source: the decision draft on `cc/sk-account-changes` at `d54a2d63`.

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

1. **How far a change may run ahead: two missing numbers.** The issuer numbers its changes. If one arrives while more than two before it are missing, it is refused for good. *Rests on* no source; it is a guess. A greater number believes a wrong message sooner; a smaller one loses more good changes when messages are lost. *Case:* limit 90,000 by change 0; changes 1 to 3 lost; change 4 (80,000) is refused and stays refused. The limit stays 90,000. When the issuer repeats 1 to 3, those hold, but the 80,000 of change 4 do not: the issuer sends that value again under a new number. *To reverse:* one constant, but under a new version number, since the version says which messages are believed.
2. **Eight changes for an account in a run.** Also a guess. It is a setting; another number costs 64 bytes for each account and place. An issuer that moves both limits every quarter uses all eight in a year.
3. **A refused change stays refused** when the gap fills later. Letting it wait would apply it months later. *To reverse:* a rule of one line, and the examples N9, N11, N14, N20.
4. **A limit lowered below what is owed.** The account owes 60,000 and holds 20,000 under a limit of 100,000; the limit becomes 70,000. *Taken:* the approval stands, 80,000 are owed after clearing, nothing can be spent until the debt is below 70,000, no fee. *Else:* the cut waits until debt and holds fit (a cardholder avoids it by spending), or the approval is taken back. The merchant collects the 20,000 all the same, and the cardholder can spend another 10,000 meanwhile, so 90,000 can be owed. *Rests on* 12 CFR 1026.56(b)(2) for paying without a fee. No past-due mark depends on it: the minimum payment follows from the balance alone.
5. **A cut takes effect at the next settlement step**, up to an hour later. A purchase in between is approved under the old limit (L9). At once would need the change in the account's own slot, where two bytes are left.
6. **Payout of a credit balance after a cut.** *Open; the fork is worked out under Fix round.* Limit 100,000, 5,000 in credit, 20,000 held, cut to 10,000: by the limit in force the cardholder gets 0; *taken:* 5,000, because the holds from before the cut are measured by the old limit. *The price:* with 5,000,000 in credit, 5,000,000 held and a cut to 0, 100,000 are paid and later owed. It is written as a need of the credit-balance area. This and fork 3 are the ones I am least sure of.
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

## Fix round

**No rule and no stated value of version 24 changed.** Commits `d55b535b` and `68cf9246` on `e416ff03`. Models, examples and vectors are as they were; one script is new (`changes_values.py`).

### The findings

| Finding | What was done |
|---|---|
| 1, blocking: "no count exceeds its limit" | Taken. `mid-year-rule-specs.md` bounds the paragraph to `R` 23 or lower and gives the form for 24. The same thought stood in `mid-year-rule-design.md` §5.2, §7 and a decision row, in `ENGINE-OPS-060` and in `PROOF-1270`; each now points to version 24 |
| 2, blocking: `PROOF-1384`, last part | **Dropped, not repaired.** The generated stream has 6,376 pairs of requests or clearings that `swap_messages` can exchange. In 8 of them the exchange changes the answer, so six draws meet one with a chance of 0.7%. Example R9 holds the case at every scale. The rest of the line is one floor in a line (`PROOF-1384`, `-1421`, `-1422`) |
| 3, `LIFE-117` | Not merged. **L5, L17, R1 and R13** rest on it: in a program that never sets the start of the term L5, L17 and R13 fail, in one that sets it late L5 and R1. The other examples give the same values either way |
| 4, 5, the payout | The fork below. Design §12 and element 5 of the decision now say that the rule is open and that no line states it |
| 6, three lines of other versions | §12 has the late answer of stand-in (at or above the limit, not equal), the bound on returned payments, and a row for late charges |
| 7, an invariant for `held_before` | **Not added.** I ran it: it sees the two wrong programs in 4 and 3 of 69 streams and in none of the examples, and could judge 37 of 151 changes. The comparison with the oracle sees both in every stream where they differ. §11 no longer says that only a second program can show it, and states the check |
| 8, the place of `held_before` | Engine §12.6 has the right reason: no mask guards it, `ENGINE-OPS-064` and `-095` do |
| 9, `change_number_ahead` | World §16.5 names the changes that help: the next one or the one after it, in the same step |
| 10, `CHANGE-038` against `-041` | `CHANGE-038` lists bytes 8 to 15 "through `CHANGE-041`". The examples settle it (N1: `open_to_buy` follows in the same step) |
| 11, `SETTLE-011` | "Visible not before the next effective TICK" |
| 12, stated numbers | `changes_values.py`, below |
| Sources | 1026.52(a)(1) says "the limit in effect when it is opened"; 1026.9(g)(4) is named |

Refused: nothing as wrong. Not taken: the invariant (reason above), and the five further examples that the inspector suggested as optional (more than 8 places, the two ends of the range, a contradiction of a refused change).

### Requirement lines read alone

A second 30, drawn with seed 2412 from lines outside the inspector's sample. **One contradiction:** `PROOF-1409` named the CHANGE slot for a wrong limit where `CHANGE-060` names the account; both now name the account for VG6 and for the part of VG3 that concerns the limit. **Four could be read in two ways:** `CHANGE-033`, `ENGINE-OPS-095`, `PROOF-1402`, `PROOF-1408`. All are closed.

**Eight lines held more than one behaviour and are split:** `CHANGE-027`, `-036`, `-037`, `-046`, `-056`, `WORLD-560`, `-562`, `PROOF-1419`. I did not search all 196 lines for more such cases by script; I read them.

Left whole, on purpose: `CHANGE-042` and `-043`, which have the form of `LIMIT-021` and `-024` beside them; `CHANGE-048` and `-053`, each one chain of comparisons; tables and formulas (`CHANGE-020`, `WORLD-549`, `-564`, `-565`, `-572`, `-605`, `PROOF-1379`); and `PROOF-1396`, `-1401`, `-1414`, each one run with one judgement.

New numbers: `CHANGE-061` to `-067`, `WORLD-615`, `-616`, `PROOF-1421` to `-1423`. Nothing was renumbered.

### Planted errors in documents

`changes_values.py` reads bounds, formulas, offsets, codes, both known CRCs, the house rules, the set `changes`, the engine's constants and the table of mutants, and tries them on model A and the examples. It also holds figures of the regulation, section numbers, ids and markers.

- **Of the 18 that nothing noticed, 17 are noticed now**, so 22 of 23. `replay_plants.py` in this folder plants them again on a copy. It counts 20 for the new script alone; e01 is seen by `examples` and d07 by `changes_prose.py`.
- **e02 is not noticed**: a clearing at 10:40 instead of 10:30 in the same window. No value that L3 states depends on it.
- I knew the 23 when I wrote the script, so that count flatters it. A fairer one: each of the 409 numbers in the `CHANGE` lines raised by one is noticed. Some of these are caught only because the sentence no longer has the expected form.
- Not covered: numbers in the engine, world and proof *lines* other than offsets, and words, apart from the few that the script reads.

### Older lines

1,785 `[x]` lines have no upper bound on the version by my count (the inspector counts 1,756; I did not trace the difference).

- **Judged by script: 259.** `old_lines_v24.py` holds each against the right tables of 63 examples and of generated streams, 8.4 million tests, and none is broken. It can see faults: `SETTLE-011` in its old words breaks in O1 to O3, `WIRE-073` without its bound in L12, L13, L20 and L22. R7 and X2 are not judged, since they do not run at 24.
- **Read by me: all 1,785, whole**, the 826 of the proof leaf quickly.
- **Loose: two**, both `[x]` and both reworded: `SETTLE-011`, and `WORLD-304`, which gave `Unknown` for every number above 7 and so for 24. Among open lines `ENGINE-OPS-060`, `PROOF-1270` and my own `WORLD-566`, which did not say that a change has a message number of its own.

Bounded lines are now 139, of which 71 are `[x]`. New beside the list above: `SETTLE-011`, `WORLD-304`, `PROOF-1270`, and a second change in `ENGINE-OPS-060`. In designs: `mid-year-rule-design.md` §5.2, §7 and a decision row, `rules-design.md` §6.1.

### Fork, to settle before versions 14 and 24 are joined: a payout after the limit was cut

*Reading 4 is taken, in a wider form: see* Second round. *This section stays as the case for it.*

A cardholder in credit can ask for the money (12 CFR 1026.11(a)(2): within seven business days). The issuer pays as long as it lends nothing by it: purchases that are approved but not yet charged ("open holds") may use the unused limit, and only what goes beyond that is kept back. When the issuer has lowered the limit in the meantime, those holds no longer fit, although they were fine when they were approved.

**What the text does today:** it also pays an *allowance*, the least of three amounts: the holds now, the holds at the cut, and the old limit less the new one.

**The smallest case where that goes wrong.** Limit 100,000.

1. A purchase of 60,000 is approved. The limit is cut to 10,000. The change stores: held 60,000, old limit 100,000.
2. The merchant takes the purchase back. Held 0, owed 0.
3. A payment of 50,000 more than is owed arrives. Credit 50,000. Left to spend: 10,000 + 50,000 = 60,000.
4. A new purchase of 60,000 is approved. Left: 0.
5. The cardholder asks for the 50,000. The allowance is the least of 60,000, 60,000 and 90,000, so 60,000. Paid: the lesser of 50,000 and 0 + 60,000, so **50,000**.
6. The purchase is charged: **60,000 owed under a limit of 10,000.** The new hold passed for the old one, because a sum does not say whose holds it counted.

And the case the allowance is for (L21): limit 100,000, 20,000 held, 5,000 in credit, cut to 10,000. Left: 10,000 + 5,000 − 20,000 = −5,000.

| Reading | L21 pays | The case above pays | then owed, limit 10,000 |
|---|---|---|---|
| **1. As today** | 5,000 | 50,000 | 60,000 |
| **2. Nothing while the account is over its new limit** | 0 | 50,000 | 60,000 |
| **3. Only what leaves it at or under the limit** | 0 | 0 | 10,000 |
| **4. As today, but only holds approved before the cut count** | 5,000 | 0 | 10,000 |

Reading 2 does not close the case: before the payout the account is exactly at its limit, not over it. Read more strictly, as "nothing while the holds alone exceed the limit", it closes the case and is row 2b below. Reading 4 is not one of the three asked for; the inspector named it.

**What each costs.** At every settlement step of 1,000 generated streams, each account in credit, with open holds and a cut no older than the life of a hold in that stream was asked what a request for the whole credit would get: 1,454 questions, 863.7 million cents. The streams are hostile and the amounts are not typical. Each question stands alone; nothing is really paid (`payout_fork.py`).

| Reading | Paid | Questions in which it leaves the account over the limit in force | Most lent that way | Questions in which it pays less than another reading |
|---|---|---|---|---|
| 1 | 831,980,830 | 448 | 114,744 | 0 |
| 2 | 828,484,289 | 320 | 49,999 | 128 |
| 2b | 486,730,941 | 0 | 0 | 681 |
| 3 | 824,314,694 | 0 | 0 | 448 |
| 4 | 831,838,969 | 440 | 114,744 | 21 |

- Reading 1 against 4: 141,861 cents in 21 questions. That is the whole size of the fault in these streams.
- Reading 1 against 3: 7,666,136 cents that cardholders would wait for.
- The 440 questions in which reading 4 goes over the limit are its price, not a fault: they are holds from before the cut. The largest known case is L22: 5,000,000 in credit, 5,000,000 held, cut to 0. Readings 1, 2 and 4 pay 100,000, which is owed later; readings 2b and 3 pay nothing.
- Under reading 1 the debt never goes above the old limit, and only while a hold from before the cut could still have been alive.

**I would put reading 4 first.** The issuer's own cut then never keeps back money that was free before it, and no new purchase uses an old limit. It needs to know which holds are older than the cut. The step knows it: the number of the account's next request at that moment, two bytes, for which the change's slot has room. That is a change of the slot, so it is not designed here. **If nothing is to be stored, reading 1**, with the case above written into the rule as its price. Reading 3 is the simplest and lends nothing, but in L21 it keeps 5,000 of the cardholder's own money because the issuer lowered a limit.

**A question for a specialist first:** may an open hold delay a refund at all? Comment 11(a)-2 speaks of debits, and a hold is not one yet. Version 14 already answers yes. If the answer is no, all readings fall, and the credit is paid in full.

**Two checks of `cc/v14-text` have to change at the join, whatever is chosen:** `PAYOUT-089` (VC9) is broken by any cut below debt and holds, without a payout (L3: 80,000 under 70,000). `PAYOUT-085` (VC5) is broken by the 5,000 of L21 under readings 1 and 4. `PAYOUT-037` measures the room by the limit in force, which is reading 3.

### What moved under this text: for the join

- **Openings (18), `10ed4274`:** `AUTH 46..48` holds `stated_day`. Version 24 writes neither byte (`CHANGE-038`, `-042`). The AUTH layout and V13 at version 24 have to leave them out of the reserved bytes. `CHANGE.day` is never before the opening day.
- **Card numbers and tokens, `cc/line` `f0302cba`:** `card.network` owns `48..56` and `card.issuer` `56..64` there, so every byte of a CHANGE slot lies in some operator's mask. `ENGINE-OPS-095` guards them, by a test that calls each operator directly. A limit belongs to the account, whatever number or token asks.
- **Older lines on `cc/line`:** `SETTLE-011`, `ENGINE-OPS-060`, `PROOF-1270`, `LIMIT-023`, `-024`, `-044` and the paragraph of finding 1 stand there without the bounds of this branch. `WORLD-304` lists the versions, so it conflicts with every branch that adds one.
- **Statement (22), `eeabad44`:** record kind 22 is taken, and `unknown_kind` offers 22 here. The number moves, and with it `WORLD-598`, `-614` and `LIFE-051`. `PAGE-048` takes the limit in force, which is right.
- **Kinds of authorization (13), `e26ff640`:** `LIFE-140` names the ways to be within the request limit; `CHANGE-042` is one more. A card check of amount 0 is still approved with a negative `open_to_buy`.
- **Disputes (11), `d7646ce1`:** no line of its specs file names the credit limit or the request limit.
- **Stand-in (17), payments (15), chargebacks (23):** `STANDIN-129` has to compare with "at or above"; `PAY-078` needs the greatest limit the account had; `CHARGEBACK-044` needs a word on an account that is over its limit because of a cut.
- **Numbers taken twice:** all of these branches use the next numbers of the engine, world and proof leaves. `CHANGE`, VG and HR-G are free.
- **A version list written as a range**, beside the places above: `src/world/params.rs:547`, `:613`; `oracle/src/plan.rs:47`; tests `world-check.rs:216`, `world-params/pay.rs:522`, `:525`, `:762`, `world-check/payments.rs:121`. Comparisons with `== 2` in `src/proof/check.rs`, `digest.rs`, `report_cmd.rs`, `rundir.rs`. These are the inspector's; I did not open them.

### Regulation and house choices; section 9 of `card-year-design.md`

Where the rules design makes a house choice it now carries its `HR-G` number, and the sentence that a cut needs no notice carries its clauses (1026.9(c)(2)(v) and (vi), comment 9(c)(2)(v)-1.i).

**Section 9 changed in one row.** Version 24 adds to the second tension, slots allocated in advance: one for every change that an account may have, all read at every settlement step. That is 8 slots beside 1,038 by default. The other two rows: no change. The whole table is committed as before, and the attacks of version 24 stand in the tiers that exist.

### Runs at the head

| Command | Result |
|---|---|
| `changes_check.py examples`, `vectors` | 64 of 64 on both models, 2,012 values; 160 vectors, 0 differences |
| `changes_prose.py` | right; 124 raised numbers all noticed |
| `changes_values.py raise` | right in nine groups; 409 raised, all noticed |
| `lines_check.py` | 2,762 lines before, 2,970 now, 208 new, all `[ ]`; no id twice or lost; no marker changed; each new line one "shall" and cited |
| `sections_check.py` | 267 references, none to check |
| `old_lines_v24.py` | no line broken; both controls broken as they should be |

Streams, misreadings, planted images and orders were not run again, since no model changed. No Rust was run. The passage of the proof design that `tests/proof-errors.rs` reads is unchanged. No run spans the suspend of 30 December. No break was found, and no command was refused.

## Second round

One commit, `495d6b45`, on `68cf9246`. The checks below were run on its files, and none of them asked for a change, so there is no second commit.

### What is decided

**Reading 4 is taken: only holds approved before the cut count beside the new limit.** It is the coordinator's call, a working reading, and open for Julian to change. House choice HR-G12; design §12.1; `CHANGE-068` to `-072`.

**The two bytes: 60 and 61 of the CHANGE slot**, `CHANGE.next_request`, `u16`. Bytes 60 to 63 were reserved; 62 and 63 still are. The step that applies a change of the credit limit, a cut or a raise, writes there the account's `AUTH.window_next`: every request with a lower number was made before the change.

**The rule** (`CHANGE-070`). The *payout limit* is the least of

- the greatest limit the account has had, and,
- for each applied change of the credit limit: the greatest limit since that change, plus what is still held of the requests from before it, at most `held_before`.

A payout is the lesser of the credit and `payout limit − balance − holds`, never below 0. With one cut this is reading 4 to the cent.

The payout itself rests on 12 CFR 1026.11(a)(2) (on written request, seven business days) and (a)(3) (good faith effort after more than six months). That an open hold keeps back anything is version 14's house choice HR-C2.

### What nobody had seen

1. **Two cuts: reading 4 as I had written it, and the old rule too, keep back money that was free before the second cut.** L27: limit 100,000, 80,000 held, cut to 50,000; credit 60,000 and a purchase of 30,000; then cut to 10,000. Before the second cut 50,000 could be paid. "The greatest over the cuts, each by itself" pays 40,000 after it. The rule above pays 50,000. So it is a little wider than reading 4 and can pay **more** than the old rule. It needs no other bytes. The holds never go beyond the limits they were approved under.
2. **An extension passes for an old hold.** In version 13 (`LIFE-152` to `-156`) a later request can extend an approval; its amount joins the hold of the first request, whose number is old. Limit 100,000; requests 0 and 1 hold 20,000 and 60,000; cut to 10,000; request 1 is reversed, 100,000 are paid in, request 0 is extended by 60,000. Paid: 100,000. With the extension taken as new: 50,000. `held_before` bounds the error, and it is no worse than under the old rule. Two bytes cannot repair it. Worked by hand in §12.1; version 13 is not on this branch, so no stream plays it.
3. **A request decided before the cut whose record arrives in a later window** does not count as old (L29), because it held nothing at the cut. Only in irregular streams, and the same under the old rule.

**On the condition to stop.** L24 pays 0 of a credit of 50,000 where the old rule paid all of it. An open hold is not a debit in the words of comment 11(a)-2, so a strict reader can say that the money is due within seven business days. I did not stop, because version 14 does the same to an account whose limit always was 10,000 (its CB10, and its own open question 1). The answer to that question decides both. If an open hold may not delay a refund, HR-C2 falls, and with it every reading here.

### What each reading costs

The question is the one of the table above: what a request for the whole credit would get at each step, in 1,000 generated streams (1,454 questions, 863,721,405 cents asked for). "Over" counts the questions in which the payout leaves the account above the limit in force.

| Reading | Paid | Over | Most lent that way | Pays less than another reading |
|---|---|---|---|---|
| As before | 831,980,830 | 448 | 114,744 | 30 |
| Nothing while over the limit | 828,484,289 | 320 | 49,999 | 158 |
| Nothing while the holds alone exceed it | 486,730,941 | 0 | 0 | 683 |
| Only up to the limit | 824,314,694 | 0 | 0 | 478 |
| Reading 4, each cut by itself | 831,838,969 | 440 | 114,744 | 51 |
| **Taken** | **832,157,675** | **470** | **114,744** | **21** |

The last column differs from the older table because one more reading is compared.

| Taken, against the rule before | Pays less | Pays more | The same |
|---|---|---|---|
| 1,000 streams as above | 21 questions, 141,861 cents | 30 questions, 318,706 cents | 1,403 |
| 250 streams made for cuts in credit (41,391 questions, 39,916,018,522 asked for) | 8,533 questions, 386,167,308 cents | 391 questions, 8,918,390 cents | 32,467 |
| The set `changes` (155 questions, 10,817,447 asked for) | 2 questions, 14,870 cents | none | 153 |

"Less" is new purchases that no longer use an ended limit. "More" is several changes judged together. The second row is built to be hard: two to six changes for an account in a month. No row is a forecast of real accounts.

What stays the price: a cut does not stop a payout that the old limit covered. L22 pays 100,000 after a cut to 0, and they are owed later.

### Lines of `cc/v14-text` (`14b43681`) that version 24 gives a new form, for the join

| Line | At version 24 |
|---|---|
| `PAYOUT-049` | the asked payout is the lesser of the credit and the room by the **payout limit** |
| `PAYOUT-054` | "its room less its credit is not below 0": by the payout limit |
| `PAYOUT-085` (VC5), `PAYOUT-124` (VC5, `HELD_BACK`) | by the payout limit, and only for a day on which no change of the credit limit was applied; the table does not say which came first |
| `PAYOUT-086` (VC6) | "unless the holds exceed the payout limit" |
| `PAYOUT-089` (VC9) | the greatest of `credit_limit` and all applied `old_value`s; a cut below debt and holds breaks it without any payout (L3) |

**Unchanged:** `PAYOUT-037` keeps the limit in force, because `PAYOUT-104`, the merchant's take-back, uses it and raises the debt. `PAYOUT-052`, `-062` and `-063` too. A payout stands in the part of a step before the changes, so it finds the limits of the step before. Where version 13 joins, the case of an extension has to be decided or accepted.

### What was added

- **Lines, 8 new:** `CHANGE-068` to `-072`, `ENGINE-SETTLE-097`, `PROOF-1424`, `-1425`. Changed: `CHANGE-020`, `-038`, `-052`, `LIMIT-042`, `INV-013`, `ENGINE-RUN-240`, `PROOF-1391` (69 streams), `-1409`. Next free: `CHANGE-073`, `ENGINE-SETTLE-098`, `PROOF-1426`, HR-G13.
- **Examples:** L24 (the case of 50,000 and 60,000), L25 (a purchase after the cut), L26 (an old hold charged in part), L27 (two cuts), L28 (a cut and a raise), L29 (a late record); L21 and L22 state their payouts. Worked by hand before a model knew the field. Of the stated table and payout values none was changed afterwards. One was missing: L29 counts a break in the reconciliation, which I had not seen.
- **Models:** each has the field and its own payout limit, A by the terms of the line, B by one walk back over the changes.
- **Invariants:** VG1 (0 or at most `window_next`), VG3 (never falls), VG7 (replayed). A wrong payout limit stands in no table and passes all of them. Only the examples and the comparison of the two models see it.
- **Streams of cuts:** `changes_streams.cuts`. In the older streams the misreading "each change by itself" showed in none of 250. `changes_check.py payouts` really makes payouts and holds them to the rule's promises.

### The count of exchanges

`swap_messages` exchanges requests and clearings only: **6,376**, counted again with my own script. 6,986 was every message of any kind. 8 of them give the approval in question, as before; two requests have to stand in one window (1,543 pairs), without a request limit (46). Corrected in `proof-design.md` and above.

### Planted errors in documents

- **Your five of the second look: all noticed** by `changes_values.py`. The sentence of n5 is gone; its successor, the row of L24 in §12.1, was planted with 50,000 paid.
- **Your 23 again:** 20 by the same script, as before. e01 is seen by `examples`, d07 by `changes_prose.py`, and e02 still by nothing. The sentence of d06 is gone too; its successor is the row of L21.
- **Five of my own** in the new text: all noticed. I wrote the script knowing all of these, so the counts flatter it.
- Every number of the `CHANGE` lines raised by one: 442, all noticed.

`changes_values.py` has two new groups. `leaves` reads lines of the engine, world, proof and mid-year leaves; `payout` reads the figures of §12.1 and of element 5 of the decision.

**Not read:** the draws of the generator (`WORLD-560` to `-565`), the refusals and exit codes of the command line, and the kill schedule of `PROOF-1413`. The script has no counterpart to try them on. A wrong number there is found by reading, or by the test of the built line.

### Runs

| Command | Result |
|---|---|
| `changes_check.py examples`, `raised` | 70 of 70 on both models, 2,330 values; 1,622 numbers raised, all noticed |
| `vectors` | 170, 0 differences; each now states what a payout would find |
| `payouts 300` | 509 streams, 2,112 cuts, 9,820 payouts made, 2,180 of them beyond the limit in force; 0 faults |
| `compare 1000` | 1,500 streams, 507,765 records, 83,888 barriers, 11,200 restarts: 0 differences, 0 violations |
| `misreadings 200` | 65 of 65 shown by a stream and by an example; 9 pass every invariant, 7 of them about the payout |
| `planted` | 14 of 14 |
| `order 300` | 1,212 orders, none changes the limits |
| `changes_prose.py`, `changes_values.py raise` | right in every group |
| `lines_check.py`, `sections_check.py` | 2,978 lines, 216 new, no marker changed; 273 references, none to check |
| `old_lines_v24.py` | no line broken. L29 is left out for `INV-023`, whose premise it does not meet |

No Rust was run. The two passages that Rust tests read are as at the base. No run spans a suspend, no command was refused, no break was found.
