# Built lines whose meaning the merge may have widened

Texts read at `e09a6038` (v5) and `cebabd99` (merged), pinned by commit id. Rust read in the clone's working tree.

**The clone moved while I read.** Its HEAD is now `2af7f04b` ("the test of X2 takes 25 as the version no program knows"), one commit above `cebabd99`. It changes one file, `gym/card-year/src/proof/compare/payments/tests/expiry.rs`. So "no Rust file differs" holds for `e09a6038..cebabd99`, not for the working tree. I changed nothing.

## Summary

- **No line of parts A or B is plainly OPEN.** Every addition I read is bound to a version of 6 or higher, or to a successor manifest, or leaves the cited part as it was.
- **9 lines are DOUBTFUL** (5 in part A, 4 in part C). Eight turn on the year change, which is bound to no `R`: engine §5.8 offers "the pair of versions is 4 and 5 or 5 and 6", so a successor manifest can name version 5. One (`ENGINE-OPS-020`) now names `R` 10 in its own words.
- **The four lines the author doubted are settled:** `ENGINE-RUN-098` and `-038` STILL TRUE, `ENGINE-RUN-002` and `-050` VERSION-LESS.
- **Part C's four:** `PROOF-994` and `PROOF-1252` ("every command that reads it" now covers `card-year succeed`), and `WORLD-131` and `WORLD-108` (what "the manifest reader accepts").
- **Decision for you:** does "bound to a successor manifest" count like "bound to `R` of 6 or higher"? If yes, the successor lines are VERSION-LESS. If no, they need the words the author already gave `ENGINE-RUN-071` and `PROOF-427` ("its manifest is an ordinary one"), or must be opened.

What the built program does, seen by grep:
- `gym/card-year/src/wire/consts.rs:6`: `RULES_VERSIONS: RangeInclusive<u32> = 1..=5`.
- `gym/card-year/src/world/manifest.rs:179`: `lines.read("format", |v| (v == "1").then_some(()))`. A successor manifest (`format = 2`) is refused by the reader, exit 65.
- `gym/card-year/src/wire/plan.rs:179-183`: `slot_count_of` is `1 + accounts × (2 + statements + approvals)`; line 257: `statements = months_touched(start_day, days)`.
- `gym/card-year/src/run/constants.rs:34-50`: `run_constants` refuses with `CARD-E-MANIFEST` whatever `RunConstants::new` refuses, every `R` outside 1 to 5 among it.
- `gym/card-year/src/proof/export_cmd.rs:18-24`: the names an export may not replace are a fixed list. It has neither `first.manifest` nor `numbers.bin`.

Verdicts: TRUE = still true of the built program. V-LESS = the line names no version, and each addition is bound to `R` of 6 or higher. DOUBT = doubtful.

## A. Lines that defer to a changed section (79)

| Line | Section | Verdict | Reason |
|---|---|---|---|
| ENGINE-RUN-071 | engine §5.3 | V-LESS | Two new rows, both bound: "at `R >= 21`" and "only beside a successor manifest". More named files make "whatever files … beside those" smaller. The line's own new words shut out the successor. |
| ENGINE-RUN-222 | engine §5.4 | **DOUBT** | "no check of the steps 1 to 8 … fails" is now met by directories the built `start` refuses. Step 4 reads "its rules version is 1, 2, 3, 4, 5, 6, 7, … 20 or 21" (bound to 6 and higher). But also: "Beside a successor manifest `first.manifest` is there, is a manifest and is the one the successor names (§5.8)". A version-5 successor passes merged step 4; the built reader refuses it at `format`. |
| ENGINE-RUN-137 | engine §5.4 | **DOUBT** | The same, for "no check of steps 2 to 6 … fails". Merged text promises the parsed manifest; the built `check_inputs` returns `CARD-E-MANIFEST`. |
| ENGINE-RUN-223 | engine §5.4 | TRUE | It compares two built functions: "return the error of `start`". Holds whatever the steps are. |
| ENGINE-RUN-136 | engine §5.4, §5.7 | TRUE | The same kind: the error "that `start` would return". §5.7's new row is bound: "a version other than 6 under a manifest of version 6". Note: the line's bracket lists what steps 2 to 6 check and does not name the successor checks now in them. |
| ENGINE-RUN-164 | engine §5.4 | V-LESS | Step 9 gained only "At `R >= 21` the steps 7, 8 and 9 look at `numbers.bin` as well (§25.4)". |
| ENGINE-RUN-177, -179, -184 | engine §5.4 | TRUE | The paragraph *Memory and threads* is the same at both commits. |
| ENGINE-RUN-149, -037 | rules §2 | TRUE | Both ask for a refusal. Every value §2 newly refuses belongs to a later version ("in version 7 `1 ..= 2,047`", `D`, `PLACES`, `OFFERS`) or to "a year that changes its version". The built `run_constants` refuses every such manifest with `CARD-E-MANIFEST` anyway. |
| ENGINE-RUN-098 | rules §2.1 | TRUE | The sentence on `C` is word for word the same: "the number of calendar months that contain at least one day of the range". Built: `months_touched`. |
| ENGINE-RUN-038 | rules §2.1, §2.4 | TRUE | `C` unchanged. `slot_count` gained terms only "in versions 9 and 10", "in versions 11 to 13", "in version 14", "from version 15 on", "with `OFFERS = 1`". The line asks for a refusal with `CARD-E-MANIFEST`, and the built `start` gives that to every manifest above version 5. |
| ENGINE-RUN-002 | rules §2.4 | V-LESS | The same additions, each bound to version 9 or higher. At `R` 1 to 8 the formula is `1 + A × (2 + C + N)` as before, and `slot_count_of` computes it. At version 9 the built `assemble` refuses; it does not derive. |
| ENGINE-RUN-050 | rules §2.4 | V-LESS | The same. `check_images` compares with `constants.slot_count()` (`images.rs:48`, `:135`). |
| ENGINE-OPS-010 | rules §2.4 | TRUE | The line is now bound: "Where `R` is 5 or lower". "Account `a` is held by issuer `1 + (a mod I)`" is unchanged. |
| ENGINE-OPS-011 | rules §2.4 | TRUE for §2.4; V-LESS as a line | The cited sentence is unchanged. The line names no version and now excepts `ENGINE-OPS-430` ("Where `R` is 20 or higher"). |
| ENGINE-RUN-035 | world §6 | TRUE | It ties `start` to the built reader: whatever the reader refuses, `start` refuses with `CARD-E-MANIFEST`. |
| ENGINE-RUN-147 | world §6.1 | V-LESS | "the lines that only one of the two versions has" gained lines of versions 6 to 21, each named by version. For a given manifest of version 1 to 5 the built check refuses by the tag as before. |
| ENGINE-OPS-059 | rules §3.4 | V-LESS | Every addition is bound ("in version 6, 7", "in version 8", "In version 12", "In version 21", "in a run with `OFFERS = 1`"). None speaks of a `LIMIT_SET`. |
| ENGINE-OPS-017 | rules §5.2, §5.3 | TRUE | Bound to `R` 4 or lower. Additions: "In version 6 …", "In version 10 …", "In version 12 …", "In version 20 …", "In version 13 …". Row 1 of §5.2 was reworded ("its window has closed") with the same condition `n < window_base`. |
| ENGINE-OPS-023 | rules §5.2 | V-LESS | The row now reads "emitted when `APPROVED` or, in version 6, `STANDIN_APPROVED`, else dropped". The line was reworded to match row 1 ("below `window_base`"). |
| ENGINE-OPS-069 | rules §5.2 | TRUE | Now bound to `R` = 5 (was "5 or higher"). |
| ENGINE-OPS-018 | rules §5.3 | TRUE | Now bound: "Where `R` is 5 or lower". Test 1 of the table is unchanged. |
| ENGINE-OPS-020 | rules §5.4 | **DOUBT** | The line's own new words reach past 5: "byte 1 excepted where `R` is 10 or higher". So it speaks of every `R`, and §5.4 now adds "in version 13 also bits 6 and 7 of `legs` and `first_number`" and "in version 13 `first_number` while it is 0". The built `card.issuer` writes neither. At `R` 1 to 5 it asks what it asked. Either bind it ("Where `R` is 9 or lower") or open it. |
| ENGINE-TICK-031 | rules §6 | TRUE | Now bound to `R` 4 or 5. I read §6.1 to §6.6: every addition names its version (6, 7, 8, 9, 11, 12, 13, 14, 15, 17, 18, 20, `OFFERS = 1`) or says "Up to version N". `approval-life-design.md` §5 and `mid-year-rule-design.md` §6 are unchanged. |
| ENGINE-TICK-001 | rules §6.1 to §6.6 | TRUE | Now bound to `R` 3 or lower. §6.2 is unchanged; the additions in §6.1, §6.3, §6.4, §6.5, §6.6 are bound as above. |
| ENGINE-TICK-002 | rules §6.1 | TRUE | What §6.1 says of slot 0 at an ignored TICK is unchanged. The added bracket speaks of `AUTH.network_next`, not of slot 0. |
| ENGINE-TICK-003 | rules §6.1 | TRUE | The line's own new words except the addition: "but for what `NC-GYM-CARD-ENGINE-TICK-051` states for a run whose constant `levels` is true". No built run has `levels`. |
| ENGINE-TICK-005 | rules §6.3 | V-LESS | "In version 6 code 6 is an approval by the network: it opens a hold when it is advised and else stays `PENDING`"; "In version 7 … three rules of `approval-parts-design.md` §7 stand in place of the post rule". |
| PROOF-573 | engine §5.3, proof §2.1 | **DOUBT** | "each name that … gives a file or directory of a run directory" gained two names. `numbers.bin` is bound ("at `R >= 21`"). `first.manifest` is bound to the successor only: "only beside a successor manifest … Beside any other manifest a file of this name means nothing". Proof §2.1 also says a name counts "whether or not anything has that name yet". Built: neither name is in `own_files()`, so `--out DIR/first.manifest` is not refused. |
| PROOF-025 | proof §2.1 | TRUE | The form of the `epoch` line is unchanged. |
| PROOF-640, -1094, -1189, -1231 | proof §11.2 | TRUE | Each names its own table. The merge added two new tables (stand-in, changed year) and no row to the four. The test of `-1231` reads its table from the page; the table is the same. |
| PROOF-957 | proof §11.4 | TRUE | Names "D1 to D34". The one new row is D37. |
| PROOF-962 | proof §11.4 | V-LESS | The stream row gained "`standin`, `parts`, `interest`, `refunds`, `presented`, `credentialed`". The paragraph above binds each: "`standin` at rules version 6", "`parts` runs at rules version 7", and so on. The row itself carries no version word. |
| PROOF-485 | proof §2 | TRUE | The refusal table (7 rows) is the same at both commits. |
| PROOF-378 | proof §2.2 | TRUE | No check was added. Step 2 only names `succeed` as a way on "for the second directory of a changed year". |
| PROOF-427 | proof §4 | V-LESS | New lines are bound: "from rules version 6 on", "from rules version 8 on", "from rules version 9 on", "from rules version 10 on"; `REVERSED` "from version 7 on"; `IN_OFFER` "in an offer stream" (defined later in the page as a stream whose manifest "gives this version", 16, "and `offers_per_account = 1`"). One addition is bound to the successor: "Under a successor manifest `E` stands there for the number of barriers from `change_epoch` on". The line begins "When `card-year run` completes", and no built run completes under a successor manifest. |
| PROOF-434, -782 | proof §5.3 | TRUE | The commit table is unchanged. The one change is in *Topology*: "from version 5 on". |
| PROOF-658, -1015, -1233 | proof §8 | TRUE | The line for a changed reserved byte, the form of `judged` and the table of unnoticed expiries are unchanged. (The test of `-1233` reads that table from the page; it is the same.) |
| PROOF-659, -934 | proof §9.2 | TRUE | The lines for a reserved byte and the table of defects are unchanged. |
| RULES-STMT-106, -107, -108 | proof §2 | TRUE | Bound to `R = 3`. The text on the statement line gained only "Nor does version 6 …", "Version 8 adds …", "Version 9 adds …". |
| RULES-STMT-031 | rules §6.4 | TRUE | The line states its own formula and cites §6.4 as the statutory basis only. No addition touches the due day. |
| WORLD-309 | proof §15 | TRUE | §15 is identical. The "+7" of the list is in the table *Decisions & Alternatives* behind it, which has no number. |
| WORLD-075 | rules §3.2 (and §3.1) | V-LESS | §3.1 is unchanged. §3.2: "zero; in version 8 bytes 2 and 3 are `rate`"; "zero; in version 6, on `AUTH_DECIDE` and `AUTH_RECORD`, a `u32` `answer_ms` at 16 …"; new kinds each marked "(version N)". |
| WORLD-113 | rules §3.2 | TRUE | Now bound to versions "none of 5, 6, 7, … 20 and 21". |
| WORLD-123 | rules §3.2 | V-LESS | "LEDGER; at version 15 PAYMENT"; new rows each "(version N)". |
| WORLD-432 | rules §3.2 | TRUE | Bound to version 5. |
| WORLD-001, -002 | world §2.1, §2.4 | TRUE | The values of `slice` and `year` are unchanged. §2.1 gained named sets ("Twenty named parameter sets exist"); §2.4 one cell: "the balance; in a version 8 world sometimes less". |
| WORLD-004 | world §2.1, §2.2, §2.4 | TRUE | No accepted value changed in these sections. |
| WORLD-235 | world §2.1, §2.2 | TRUE | The rows that join two parameters are unchanged. |
| WORLD-238, -240, -341, -408 | world §2.4 (to §2.6) | TRUE | Each names its set or its version. §2.5 and §2.6 changed only in lists of versions for which `set_rules_version` keeps a setting. |
| WORLD-340 | world §2.5 | TRUE | The values of `fees` are unchanged. |
| WORLD-369 | world §2.6 | TRUE | The values of `expiry` are unchanged. |
| WORLD-405, -413 | world §2.7 | TRUE | The values of `limits` and the defaults are unchanged. |
| WORLD-017 | world §3.1 | V-LESS | Three new rows (`OUTAGE` 14, `ANSWER` 15, `ADVICE_DELAY` 16) carry no version word; the paragraph binds them: "14 to 16 in version 6 worlds only". |
| WORLD-335 | world §5.4 | **DOUBT** | The table is unchanged, but which row a manifest falls in is not. "A successor manifest (§6.4) is never the requested one", and §6.4: "`generate` and `mutate` refuse it with 64". The built reader refuses it first, exit 65. The same holds for a manifest of version 6 to 21 (bound, so that part is version-less). |
| WORLD-213 | world §6.1 | TRUE | The example manifest of `slice` is unchanged; `format` stays 1 for an ordinary manifest. |
| WORLD-227, -329 | world §8.1 | V-LESS | Step 2 now reads "a rules version other than 1, 2, 3, 4, 5, 6, 7, … 20 and 21 (65)". A base of version 6 passes merged step 2 and is refused by the built program. |
| WORLD-137, -140 | world §8.3 | V-LESS | Rows 54 to 64 are bound by "Version 6 adds the kinds 54 to 64". Row 20 was reworded ("payload bytes `0..16` and zero after them"); the note says why that is the same below version 6. |
| WORLD-288, -443, -444 | world §8.3 | TRUE | Each names its own kinds and versions. Rows 1 to 53 keep their targets and what they touch. |

Count: 79 lines. TRUE 56, V-LESS 18 (counting `ENGINE-OPS-011`), DOUBT 5 (`ENGINE-RUN-222`, `-137`, `ENGINE-OPS-020`, `PROOF-573`, `WORLD-335`).

## B. Lines that defer to a reworded line (18)

| Line | Defers to | Verdict | Reason |
|---|---|---|---|
| ENGINE-OPS-017 | OPS-018 | TRUE | OPS-018 gained "Where `R` is 5 or lower"; OPS-017 is `R` 4 or lower. |
| ENGINE-OPS-069 | OPS-018 | TRUE | `R` = 5 lies inside. Note: it also defers to `ENGINE-OPS-070`, now open because it says "5 or higher". |
| ENGINE-RUN-134 | RUN-045 (open) | TRUE | It names its own four checks. Their order in RUN-045 is unchanged; the inserted successor checks stand elsewhere. |
| ENGINE-TICK-014 | SETTLE-076 (open) | V-LESS | SETTLE-076 gained "Where `R` is 12 or lower". The line gained a second exception, `ENGINE-SETTLE-194` ("Where `R` is 13 or higher"). |
| PROOF-1154 | PROOF-537, -994 | TRUE | It uses them for the place of a refusal in an order. PROOF-537 gained an exception for the image of `PROOF-1405`; PROOF-994 the words "under an ordinary manifest". |
| PROOF-1156 | PROOF-537 | TRUE | The same. |
| PROOF-429 | PROOF-983 | TRUE | Both gained the same limit ("the manifest is an ordinary one"; "the directory holds no successor manifest"). |
| PROOF-998, -733, -997 | PROOF-983 | TRUE | They use the list of names PROOF-983 allows in `compare.tmp/`. The list is unchanged. |
| RULES-INV-006 | INV-003 (open) | V-LESS | INV-003 gained only "Where the run parameter `R` is 7 or lower". |
| RULES-LIMIT-049 | INV-013 (open) | TRUE | Bound to `R` 4 or lower. INV-013's additions speak of `R` 6 and 7. |
| RULES-INV-035 | INV-013, INV-030 (open) | TRUE | Bound to `R` = 1. INV-030 now reads "2 to 7". |
| RULES-INV-038 | INV-013, -036, -037 (open) | TRUE | Bound to `R` 1 or 2. INV-036 and -037 now read "3 to 8". |
| RULES-LIFE-034 | INV-021 (open), LIFE-027 | TRUE | Bound to `R` 4 or 5. What INV-021 names "for `R = 3`" is unchanged ("3 or higher and lower than 15"). LIFE-027 now "4 or 5". |
| RULES-LIMIT-048 | LIFE-034 | TRUE | Bound to `R` = 5; LIFE-034 now "4 or 5". |
| WORLD-434 | WORLD-128 | TRUE | Bound to version 5. The order WORLD-128 gives is unchanged. |
| WORLD-431 | WORLD-425 | TRUE | WORLD-425 names fewer faults now ("none of 5, 6, 7, …"), so the line asks less. |

Count: 18. TRUE 16, V-LESS 2, none open, none doubtful.

## C. Generic deferrals (`generic.out`, 122 lines)

DOUBTFUL:

- **PROOF-994** and **PROOF-1252**: "every command that reads it" / "each command that reads the file". Proof §2.4 adds a command that reads `epochs.tsv`: "It reads `epochs.tsv` there: … a line `changed` or a malformed one is refused as by every command (`NC-GYM-CARD-PROOF-1442`)". That command is `card-year succeed`, of the year change, bound to no `R`. No `succeed` is in `gym/card-year/src` (grep for `successor` and `predecessor` finds nothing of it). The open line `PROOF-1442` owns what `succeed` does, so naming the built commands in the two lines would settle it.
- **WORLD-335**: see A.
- **WORLD-131** (found by grep, not in the list): "a manifest that the manifest reader accepts and that is not the requested one … exit code 64". By §6.4 the reader accepts a successor manifest; the built one refuses it with 65.
- **WORLD-108** (found by grep): "any manifest the manifest reader accepts". The same widening; the built `world::check` cannot be given such a manifest.

VERSION-LESS (a word now covers things of a later version; at versions 1 to 5 the line asks what it asked):

- PROOF-188 "an invariant that the rules leaf defines for the rules version of the manifest". Proof §8 lost "The checker follows the versions 1 to 5, which are all that a manifest can name" and now says "A version that the rules do not have never comes that far". For a version-6 manifest the rules leaf defines VS1 to VS6; the built commands end with `CARD-E-MANIFEST` instead.
- PROOF-207 "a parameter the rules leaf does not accept" (now also "in version 7 `1 ..= 2,047`").
- PROOF-468 "the `slot_count` the rules leaf derives" (as `ENGINE-RUN-002`).
- PROOF-569 "each world parameter as a flag" (proof §2: "only version 6 and higher the ten of stand-in").
- PROOF-007 "a well-formed property of the world leaf" (W21 "In a version 6 stream", W23 and up by version; W22 "Under a successor manifest").
- PROOF-702, PROOF-196, PROOF-274 "an invariant" (VS, VP, VI, … each bound to its version in proof §8).
- WORLD-232 "every kind of the base's rules version".
- WORLD-101, WORLD-111, WORLD-149 "each kind" of record (`records_advice` and later lines, by version).
- WORLD-217 "one that `world::mutation_kinds` does not give for the manifest's rules version".
- WORLD-124 (its own exception names `WORLD-1073`, versions 13 and higher).

Fine: 103 of the 122. (`PROOF-962` and `WORLD-140` are in the list too and are V-LESS by part A.) The fine ones name their version, set, fixture, rows or kinds ("every kind of rules version 1", "`hostile-<kind>`", "D1 to D34", "V1 to V25"), or they cite a section that is the same at both commits (proof §5.4, §6.6, §9.4, §9.5, §9.6; `mid-year-rule-design.md` §7).

## D. Ranges

Grep of the `[x]` lines of the six files for "§a to §b", "§a and §b", "§a, §b": nine lines, all in part A (`ENGINE-OPS-017`, `ENGINE-TICK-001`, `ENGINE-RUN-038`, `PROOF-378`, `WORLD-001`, `-004`, `-235`, `-408`, `WORLD-075`). For `ENGINE-TICK-001` I read §6.2 to §6.5 as well; for `WORLD-408` §2.5.

A second scan resolved every `§N` in every `[x]` line, bare ones by the nearest page named before them. It finds the same pairs as `defers.out` and no more.

## Other things seen

1. **Example X2.** The merge changed one row of `approval-life-examples.md`: `| 6 | 7 | refused |` became `| 25 | 7 | refused |`. At `cebabd99` the test of `PROOF-1212` still asserted `(6, 7, false)` against the page it reads, so it would fail there. `2af7f04b` in the clone changes the test to `(25, 7, false)`. The built program refuses 25 as it refuses 6.
2. **Tests that read design pages.** I compared every table and sentence that built tests read from the pages (`worked.rs`: nine tables and §10.3 of `rules-design.md`, one table and one sentence of `proof-design.md`; `unnoticed.rs`; `wrong_programs.rs`; `mutants.rs:634`; `proof-errors.rs:164`; `versions.rs:623`, which counts lines of `world-specs.md` with "scale `release`": 2 at both commits). All are the same but X2.
3. **105 `[x]` lines were reworded and stayed `[x]`.** I read the word difference of each. Every one binds the line ("Where `R` is 5 or lower", "5" for "5 or higher", "an ordinary manifest"), adds an exception, or says the same at versions 1 to 5 (`RULES-STMT-025`, `RULES-WIRE-072`, `-078`, `RULES-AUTH-029`).
4. **Lines that stayed version-less and now name a later version or the year change in an exception.** At versions 1 to 5 each asks what it asked; by the wording of the last commit ("lines that claim a rules version above 5 are open") you may want to look at them as a class: `ENGINE-OPS-011`, `-020`, `-062`, `-063`, `-064`, `ENGINE-RUN-054`, `ENGINE-TICK-003`, `-004`, `-014`, `PROOF-537`, `-754`, `RULES-AUTH-010`, `-033`, `-039`, `RULES-WIRE-020`, `-073`, `RULES-SETTLE-005`, `-042`, `-044`, `RULES-INV-023`, `WORLD-053`, `-054`, `-055`, `-237`, `WORLD-124`, `WORLD-214`. Of these only `ENGINE-OPS-020` also defers to a section that grew for that version.
5. **Two dead clauses.** `RULES-LIMIT-014` and `RULES-LIMIT-042` begin "Where the run parameter `R` is 5" and then say "where `R` is 13 or higher". True at 5, but the clause can never apply.

## Not examined

- The new sections of the four pages (engine §11 to §25, proof §17 to §31, world §15 to §29, rules leaves of versions 6 to 21). I read them only where a binding had to be confirmed (engine §5.8, world §6.4, proof §2.4, the definition of "offer stream" in `proof-design.md`).
- Changed sections that no `[x]` line cites by number: rules §3.5, §4.1 to §4.6, §5.5, §7, §9 (and §5.6, which `PROOF-378` cites only to ask for a mutant); engine §2, §3.1 to §3.5, §4.1 to §4.3, §5.1, §5.2, §5.6; world §1.1, §2.3, §3.2, §3.4, §4.x, §5.1, §5.2, §7.1, §7.2, §8.4, §9, §11; proof §1, §2.3, §12.3, §13, §14. A line that leans on one of them by a name and not by a number (a field, an invariant, a property) is not covered, except world §7, which I read.
- Whether the year-change class has more members than the eight found. I looked for it only in part A and by one grep over lines that speak of what the manifest reader accepts.
- `PROOF-814` ("all fixtures"): I did not check whether a fixture of version 7 or higher has goldens. Proof §3 says of version 6: "No version-6 stream has goldens or texts."
- `card-year-design.md` (changed, 90 lines) and the decision pages.
- No test was run.
