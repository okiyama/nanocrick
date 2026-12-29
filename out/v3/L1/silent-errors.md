# Silent errors: text that merged without a conflict and was then wrong

13 found while resolving merge 1 and corrected in it, 41 replacements after it (`0d7ec770`; three of them only turn a marker to `[ ]`).

## Corrected after the merges (`0d7ec770`)

| # | File | Was | Is | Why |
|---|---|---|---|---|
| 1 | `world/world-specs.md` | and its rules version 1 or 2, then the manifest reader | and its rules version 1, 2 or 3, then the manifest reader | WORLD-325 named versions 1 and 2 only |
| 2 | `world/world-specs.md` | - [x] **NC-GYM-CARD-WORLD-325** | - [ ] **NC-GYM-CARD-WORLD-325** | names version 3 now, whose manifests cannot be written yet |
| 3 | `world/world-specs.md` | `214` to `218`, `278`, `279` or `313` names | `214` to `218`, `278`, `279`, `313` or `359` to `361` names | WORLD-339 lists the faults judged after the identity; those of the fee lines were missing |
| 4 | `world/world-specs.md` | - [x] **NC-GYM-CARD-WORLD-339** | - [ ] **NC-GYM-CARD-WORLD-339** | covers the fee lines now, which the reader does not know yet |
| 5 | `world/world-specs.md` | - [x] **NC-GYM-CARD-WORLD-321** | - [ ] **NC-GYM-CARD-WORLD-321** | speaks of every rules version; a manifest of version 3 cannot be written yet |
| 6 | `world/world-specs.md` | the late fee lines of the latter, and in the line `identity`, where the manifest has one. | the late fee lines of the latter and in the line `identity`. | WORLD-362 left open whether a manifest has the line `identity`; every one has |
| 7 | `world/world-design.md` | `format = 2`; the lines at both versions, with zeros at version | `format = 2`; the lines at every version, with zeros at version | "both versions" of three |
| 8 | `engine/engine-design.md` | printed output of the fixture `golden` with a committed file (`NC-GYM-CARD-PROOF-638`). | printed output of the fixture `golden` at `R = 1`, and of the fixture `payments` at `R = 2`, with committed files (`NC-GYM-CARD-PROOF-638`). | the texts of version 2 hold `R = 2` in the same way |
| 9 | `engine/engine-design.md` | since `RUN_TAG` is a hash of that text. Two manifests of one stream under the two versions therefore differ in the line `rules_version` and in the lines that only one of the two has, never in the first | since `RUN_TAG` is taken from a hash of that text before its last line. Two manifests of one stream under two versions therefore differ in the line `rules_version`, in the lines that only one of the two has and in the line `identity`, never in the first | written before the line `identity`; "the two versions" of three |
| 10 | `proof/proof-design.md` | Every mutated fixture of either version is a single | Every mutated fixture of any version is a single | "either version" of three |
| 11 | `proof/proof-design.md` | text made by a program that knows both versions would prove only | text made by a program that also knows a later version would prove only | "both versions" of three |
| 12 | `proof/proof-design.md` | what a version 2 run prints. The rules above | what a version 2 run prints. That program prints the line `judged`, so the output of `check` equals its text as well. The rules above | the text on `golden` says that the committed text of `check` lacks the line `judged`; that of `payments` has it |
| 13 | `proof/proof-design.md` | `golden` and P0 at both rules versions \| | `golden` and P0 at the rules versions 1 and 2 \| | "both rules versions" of three |
| 14 | `proof/proof-design.md` | **Both rules versions.** A stream without payments | **Versions 1 and 2.** A stream without payments | "both rules versions" of three |
| 15 | `proof/proof-design.md` | and the run tag from the manifest's hash, so there | and the run tag from the stream identity, so there | the run tag comes from the stream identity |
| 16 | `proof/proof-design.md` | gives the right output, at both rules versions \| | gives the right output, at the rules versions 1 and 2 \| | R2 claimed more than the suite `errors` runs, once there are three versions |
| 17 | `proof/proof-design.md` | over seven streams of both rules versions, ignored | over seven streams of the rules versions 1 and 2, ignored | "both rules versions" of three |
| 18 | `proof/proof-design.md` | it is the same attack at both versions. The report | it is the same attack at every version. The report | "both versions" of three |
| 19 | `proof/proof-design.md` | fee under storage faults, lost writes, exhaustive kills, the engine | fee under storage faults, lost writes, failed calls, exhaustive kills, the engine | the suite `errors` is younger than this row |
| 20 | `proof/proof-design.md` | `sim`, `power`, `barriers`, `engine` and `external` | `sim`, `power`, `errors`, `barriers`, `engine` and `external` | the suite `errors` runs versions 1 and 2 only |
| 21 | `proof/proof-design.md` | show it for the fee fields \| | show it for the fee fields \| \| — \| `Settlement` allocates no heap memory while it charges a late fee \| **Not attacked**. The streams of §11.4 have rules version 1 or 2 \| | the allocation test runs no stream of version 3, and nothing said so |
| 22 | `proof/proof-design.md` | new form of the text for both versions \| | new form of the text for every version \| | "both versions" of three |
| 23 | `proof/proof-design.md` | a line at both versions \| | a line at every version \| | "both versions" of three |
| 24 | `rules/rules-design.md` | with the version 2 fields read by V13 alone \| All invariants at both versions \| | with the fields of later versions read by V13 alone \| All invariants at every version \| | "both versions" of three; the fee fields are reserved at version 1 too |
| 25 | `card-year-design.md` | What belongs to rules version 2 (`rules/rules-design.md` §1) is marked; | What belongs to rules version 2 or 3 (`rules/rules-design.md` §1) is marked; | the table below marks version 3 too |
| 26 | `card-year-design.md` | amounts of the late fee, which comes with area 6. | amounts of the late fee, which is rules version 3 and the first part of area 6, and `rules/rules-design.md` §13 sets out what is printed, what is established and what is not. | the fee has a version and the rules a text on its sources |
| 27 | `decisions/regulation-z-gaps.md` | Rules versions 1 and 2 exist. The late fee is to come with rules version 3, which is not built. Gaps 3, 5 and 6 concern that fee, and gap 1 is to be repaired together with it. They are decided here because the design of version 3 depends on them. | Rules versions 1 and 2 are built. Version 3, which adds the late fee, is specified in `../rules/rules-design.md` and not built. Gaps 3, 5 and 6 concern that fee, and gap 1 is to be repaired together with it. The rules of version 3 do not hold the repairs of gaps 1 and 3 yet. | version 3 has its text now |
| 28 | `decisions/regulation-z-gaps.md` | names the possible late fee \| nothing until a late fee exists \| none \| | names the possible late fee \| every version 3 statement \| none \| | a late fee exists in the rules |
| 29 | `decisions/regulation-z-gaps.md` | charge caused by late crediting \| nothing until a late fee exists, then hostile streams only \| none \| | charge caused by late crediting \| hostile streams of version 3 only \| none \| | same |
| 30 | `decisions/regulation-z-gaps.md` | amounts of a late fee \| nothing until a late fee exists \| none \| | amounts of a late fee \| every version 3 run by default \| none \| | same |
| 31 | `decisions/regulation-z-gaps.md` | version 3 the two amounts are to be run parameters, which no | version 3 the two amounts are run parameters, which no | the rules of version 3 say so |
| 32 | `gym/card-year/README.md` | stand-in, reversals, partial clearing, expiry, interest, fees, disputes, tokens. | stand-in, reversals, partial clearing, expiry, interest, fees other than a late fee, disputes, tokens. The late fee has its rules, as version 3, and its oracle; the pipeline, the generator and the commands do not follow it yet. | fees no longer lack every rule |
| 33 | `gym/card-year/src/world/params.rs` | version with what belongs to it. Version 2 always carries its payment settings, and no other /// version can (§11; WORLD-303). | version with what belongs to it. Versions 2 and 3 always carry their payment settings and version 3 its /// late fee amounts, and no other version can (§11; WORLD-303). | the enumeration has the variant V3 |
| 34 | `gym/card-year/src/wire/layout.rs` | whose layouts are the same at both rules versions. | whose layouts are the same at every rules version. | "both versions" of three |
| 35 | `gym/card-year/src/proof/compare/payments.rs` | of `golden` or of P0 at both rules versions. | of `golden` or of P0 at the rules versions 1 and 2. | "both versions" of three |
| 36 | `gym/card-year/src/proof/compare/payments/tests.rs` | // ---- both rules versions ---- | // ---- rules versions 1 and 2 ---- | "both versions" of three |
| 37 | `gym/card-year/src/proof/scale.rs` | over the streams of both rules versions, in | over the streams of the rules versions 1 and 2, in | "both versions" of three |
| 38 | `gym/card-year/src/world/gen_expected.rs` | for a world of either version whose | for a world of version 1 or 2 whose | "either version" of three |
| 39 | `gym/card-year/tests/ops/payments.rs` | // ---- both versions, all three operators ---- | // ---- versions 1 and 2, all three operators ---- | "both versions" of three |
| 40 | `proof/proof-design.md` | for each kind that exists only for version 2, such as | for each kind that version 1 does not have, such as | version 3 has these kinds too |
| 41 | `proof/proof-design.md` | it is the same attack at both versions. Floors | it is the same attack at every version. Floors | "both versions" of three |

## Corrected inside merge 1 (`4cf2009f`)

| Place | Text | What was wrong |
|---|---|---|
| engine/engine-specs.md RUN-201 | "in the line `identity`, where the manifest has one" | every manifest has the line |
| engine/engine-specs.md RUN-187, RUN-036 | markers `[ ]` and `[x]` | the word-level merge put them on the wrong lines; restored to 187 `[x]`, 036 `[ ]` |
| proof/proof-design.md §2 | "whether or not it also knows version 2" | a later version |
| proof/proof-design.md §2 | "Four texts over `payments` hold version 2 in the same way." | says now that the text of `check` has its last line |
| proof/proof-design.md §11.2 | order of the mutant table and the paragraph on the build | the table of late-fee mutants stood after a paragraph on something else |
| rules/rules-design.md §1 | "limits a late fee to $8" | the printed amounts belong to a vacated rule |
| rules/rules-design.md §6.5 | overtaken payment: "can be marked past due" | in version 3 it can also cost a late fee |
| rules/rules-design.md §6.6 | "There is no waiver and no reversal." | 12 CFR 1026.10(c) and what is left unmet |
| rules/rules-design.md §9 | "In a version 2 stream" | from version 2 on |
| rules/rules-design.md §11 | HR-33 to HR-36 | the corrected readings of the source |
| rules/rules-design.md §12, §16 | interest as "rules version 4" (three places) | a later version; the number is not settled by the rules |
| rules/rules-design.md §13 | row on 1026.10(c): "Nothing is ever charged here" | false in version 3 |
| rules/rules-design.md §13, §15 | five rows on amounts, look-back and naming of the fee | the corrected readings of the source |

## Seen and left

- `gym/card-year/src/world/params.rs`: the comments and messages "neither 1 nor 2" describe what the program does today (`Rules::of(3)` still gives an unknown version). They change with the code of version 3.
- `gym/card-year/BREAKS.md` B-048, B-050: `rules_version` 3 as an unknown version is history, true at the revisions named there.
- Wherever a document says "version 2" and means 2 and higher, it says so once: engine and rules by `R >= 2`, `world-design.md` §1.1 in its table of terms, `proof-design.md` §1.1. I did not rewrite those uses.
- PROOF-1113 and PROOF-935 name versions 1 and 2 only and stay true; `proof-design.md` §13.2 now names both gaps.
- PROOF-642 and the findings B1 and N1 to N11 of `INSPECT-TEXT.md` are lane L2.
