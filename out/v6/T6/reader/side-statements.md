# v5 (`e09a6038`) against the line (`6a00c67e`) in the merged card-year design tree (`cebabd99`)

Method: every text change of v5 since `c73a4fde` under `docs/intent/gym/card-year/` was listed by `git diff`, and for each the merged tree and the line-added lines were searched by keyword and the hits read. Scripts checked ids, section numbers and verbatim survival.

Paths below are relative to `docs/intent/gym/card-year/`. "Merged line N" is a line number in the file at `cebabd99`.

## 1. Every v5 statement examined

| # | File | Section or id | Gist of the v5 statement | Verdict |
|---|---|---|---|---|
| 1 | `card-year-design.md` | §6, new paragraph | No area brings a message format; each later area adds its tables to the mapping; a converter may follow areas 9 and 10 | stale (D3) and disagree on acquirers (D5) |
| 2 | `card-year-design.md` | §8, three new grades | *Read in part, as text*, *Names from a generated copy*, *Secondary* | agree (paragraph merged by hand, both sides present) |
| 3 | `card-year-design.md` | §8.1 rows and retrieval-date sentence | ATICA, moov-io/iso8583, function codes, the Mastercard manual | agree (merged by hand; the two SHA-256 values are named as PDF and text) |
| 4 | `decisions/regulation-z-gaps.md` | opening | "Rules versions 1 to 4 are built, and version 5 in part"; versions 4 and 5 touch no gap | agree (README says the same) |
| 5 | `decisions/regulation-z-gaps.md` | rows 1, 3, 6; "every version has to be kept for good" | Repaired "in version 3" | agree |
| 6 | `decisions/regulation-z-gaps.md` | row 7 (unchanged by v5, cited by v5's new sentence #11) | Lists (b)(2), (3), (9), (12) | too narrow (D8) |
| 7 | `engine/engine-design.md` | §4.1, cost of the look | "the look adds less than the day costs already; `RESULTS.md` has the measurement over a year" | agree |
| 8 | `engine/engine-design.md` | §5.4 step 4 | `run_constants` accepts the parameters before anything is written | agree (merged by hand) |
| 9 | `rules/approval-life-design.md` | **Models** paragraph | `third-model/approval-life/`, `check.py`, 240 streams | agree (no line statement on it) |
| 10 | `rules/rules-design.md` | §3.2 | "`wire-edge-mapping.md` sets every field beside its place" | too wide (D3) |
| 11 | `rules/rules-design.md` | §6.4 | "(b)(6)(iii) … is left out too" | too narrow pair (D8) |
| 12 | `rules/rules-design.md` | §10.4, T13, T14 | Two more examples of overtaken payments | agree in content; the ids collide (N1) |
| 13 | `rules/rules-design.md` | §13, grade "names from a generated copy" | Grade of the ATICA names | agree |
| 14 | `rules/rules-design.md` | §13 | "No rule uses an element path, a field length or a code value of ISO 20022 or ISO 8583" | agree (by grep over the line's rule pages) |
| 15 | `rules/rules-design.md` | §17 | Reference line to the mapping | agree |
| 16 | `rules/wire-edge-mapping.md` | header | "It covers rules versions 1 to 5" | agree (it scopes the page) |
| 17 | `rules/wire-edge-mapping.md` | §1 | "sets every field of every record beside its place in both" | too wide (D3) |
| 18 | `rules/wire-edge-mapping.md` | §2, what was read | 0120 and the advice were read in the manual | disagree (D4) |
| 19 | `rules/wire-edge-mapping.md` | §3 | `secondary_value` zero in versions 1 to 5 | agree (scoped). Card number and entry mode: known, not repeated |
| 20 | `rules/wire-edge-mapping.md` | §4.1 | Rows of the two authorization legs | stale: no row for `answer_ms` (D3) |
| 21 | `rules/wire-edge-mapping.md` | §4.3 | "Codes 6 to 14 are reserved and occur in no stream" | stale (D2) |
| 22 | `rules/wire-edge-mapping.md` | §8, row Acquirer | Lands in area "10, or the first that needs a second party" | disagree (D5) |
| 23 | `rules/wire-edge-mapping.md` | §9 | "W1 to W20" | stale (D6) |
| 24 | `rules/wire-edge-mapping.md` | §9.1 | List of run parameters in the companion file | stale: four `STANDIN_*` missing (D3) |
| 25 | `rules/wire-edge-mapping.md` | §10, stand-in (area 4) | Four questions the area has to answer | disagree (D4) and unanswered (D3) |
| 26 | `rules/wire-edge-mapping.md` | §10, other areas; HR-W1 to HR-W9 | What areas 5, 6, 8, 9, 10 owe | not judged beyond D5 and one line under D4 (by instruction) |
| 27 | `decisions/wire-edge.md` | "W1 to W20" | Only a well-formed stream has a form as messages | stale (D6) |
| 28 | `decisions/wire-edge.md` | "Areas 9 and 10 bring them"; "A converter follows areas 9 and 10" | Card number, acquirer, entry mode | disagree on the acquirer (D5) |
| 29 | `decisions/wire-edge.md` | "What each later area owes" | A table when the area lands | stale (D3) |
| 30 | `proof/proof-design.md` | §2, bullet with `PROOF-677` | `run --apply-rules --stop-at-epoch` compares as §2.2 step 5 | agree |
| 31 | `proof/proof-design.md` | §2, exit code 2 | "invariants asked for at a rules version the checker does not follow" | agree |
| 32 | `proof/proof-design.md` | §2, "One epoch by name", `--epoch ID` | Judged by the manifest's version | known pair with `PROOF-1405`, not repeated |
| 33 | `proof/proof-design.md` | §2, "with `--epoch` they refuse nothing for what the file holds" | `check`, `report`, `export` | agree |
| 34 | `proof/proof-design.md` | §3, `hostile-fees` under mutation seed 3 | Seed of one fixture | agree (no line statement on it) |
| 35 | `proof/proof-design.md` | §3, pinned digests | The README "shows all four" | stale against v5's own `PROOF-757` (D7) |
| 36 | `proof/proof-design.md` | §5.5, kills at versions 3 and 4 | Which fixtures the seeded kills take | agree |
| 37 | `proof/proof-design.md` | §8, which version judges an image | The manifest's | known pair, not repeated |
| 38 | `proof/proof-design.md` | §8, skipped invariants | Named as skipped, never counted as passed | agree |
| 39 | `proof/proof-design.md` | §8, "A rules version the checker does not follow" | Evaluates none, prints `none`, exit 2 | agree, but one sentence: disagree (D9) |
| 40 | `proof/proof-design.md` | §8, `checked` line, `PROOF-676` | 0 of `E` epochs, exit 2 | agree |
| 41 | `proof/proof-design.md` | §9.1 | Order of the model's refusals | agree |
| 42 | `proof/proof-design.md` | §9.4 | "T1 to T14 … **17 streams**" | agree (code has 17 ids); ids collide (N1) |
| 43 | `proof/proof-design.md` | §9.5 | `clearing_lag_weights` (`WORLD-385`) | agree |
| 44 | `proof/proof-design.md` | §9.6 | Limit cases, `PROOF-686` | agree |
| 45 | `proof/proof-design.md` | §11.2 | Entry words, two mutant rows | agree (no line statement found) |
| 46 | `proof/proof-design.md` | §11.4 | 48 cases below version 5; five streams of version 3 | agree; the merged total is wrong (D1) |
| 47 | `proof/proof-design.md` | §12.2 | "`measure` runs … no stream of a higher version" | disagree (D10) |
| 48 | `proof/proof-design.md` | §13.1 rows | R7, R8 parts at versions 3 to 5; allocation row | agree; allocation row lacks version 18 (D1) |
| 49 | `proof/proof-design.md` | §13.2 rows | Not attacked: full-size year of expiries, version-4 streams, allocation | agree; "twenty-six streams" (D1) |
| 50 | `proof/proof-specs.md` | `PROOF-466, -530, -540, -711, -956, -958, -1065, -1085, -1180, -1205, -1248` | Text changed by v5 | agree. All stand verbatim in merged |
| 51 | `proof/proof-specs.md` | `PROOF-642` | Rules version written "only where that version is 2 or higher" | cannot tell (D10) |
| 52 | `proof/proof-specs.md` | `PROOF-757` | Five digests, README holds "all five literals" | agree with the code; the design sentence is stale (D7) |
| 53 | `proof/proof-specs.md` | `PROOF-676, -677, -678, -679, -684, -686` | New in v5 | agree. Ids not reused by the line |
| 54 | `proof/proof-specs.md` | `PROOF-685, -687` | New in v5 | known pair, not repeated; see N2 |
| 55 | `proof/proof-specs.md` | definition of the allocation test | v5: "the 52 … of which 48" | merged says 104, requirement lines give 108 (D1) |
| 56 | `proof/proof-specs.md` | definition of the cases of overtaken payments | T1 … T13, T14 | agree; ids collide (N1) |
| 57 | five other specs files | 24 lines that v5 marked `[x]` and the line reworded | `ENGINE-OPS-062, -063, -064, -069, -071, -077`, `ENGINE-TICK-036, -038`, `ENGINE-RUN-211, -213, -214, -224`, `WORLD-425, -439`, `RULES-LIFE-034`, `RULES-LIMIT-006, -012, -013, -014, -032, -036, -037, -042, -048` | agree: the line narrowed each to "`R` is 5", "4 or 5" or "an ordinary `Manifest`", or added a clause for `R` of 13 or higher. Each still holds at version 5 |

Structure, checked by script: no requirement id is used twice. No requirement line was changed by both sides. No section that v5's new text cites was renumbered; the line only added sections. The cited `PROOF-188, -015, -992, -993, -1277` and `RULES-LIMIT-050` have the same text in v5 and merged.

## 2. Disagreements and stale statements

### D1. Number of allocation cases: 104 in two places, 108 by the requirement lines

- `proof/proof-design.md` §11.4 (merged line 1943, written at the merge from both sides): "`limited` at rules version 20: another 4 (§30.6), and `resolved` at rules version 21: another 4 (§31.8). That makes 104."
- `proof/proof-specs.md`, definition (merged line 639): "its *cases* are the 104 of `proof-design.md` §11.4, of which 48 run below rules version 5."
- Against: `proof/proof-design.md` §28.7 (line): "The allocation test of §11.4 also runs `openings`, in the partitions `4` and `1,1,1,1` with verification on and off (`NC-GYM-CARD-PROOF-2294`)."
- Why: §11.4 lists 14 streams above version 4 and leaves out `openings` (version 18). Fifteen requirement lines ask for 4 cases each (`PROOF-1314, -1374, -1506, -1583, -1656, -1736, -1794, -1855, -1930, -2016, -2092, -2170, -2294, -2435, -2522`). 48 + 60 = 108.
- Same gap in §13.1: "one of each version from 5 to 16, of version 20 and of version 21", and in §13.2: "§11.4 counts over twenty-six streams".
- The line was already inconsistent before the merge: its design said "That makes 84." and its definition "the 72".
- Outside every count: `PROOF-1432`, "it shall also run the second part of `changed-standin` from the table at `E` in the partitions `4` and `1,1,1,1`".
- v5's own numbers (48, 52, twelve streams, five of version 3) are not in question. Code at v5: `tests/alloc.rs` was grepped for names only, the cases were not counted.

### D2. Response codes 6 and 7

- `rules/wire-edge-mapping.md` §4.3 (v5): "Codes 6 to 14 are reserved and occur in no stream."
- `rules/stand-in-design.md` §4 (line): "**Response codes**: 6 is `STANDIN_APPROVED`, 7 is `STANDIN_DECLINED`, in the decision log and in `response`. Codes 8 to 14 are reserved."
- Why: the mapping's sentence carries no version. Its header says the page covers versions 1 to 5, so it is true there and false from version 6 on. The mapping gives no DE 39 value for 6 or 7; its §10 lists that as owed.
- Code: not looked at. Version 6 is not built.

### D3. "Every field of every record", and the tables each area was to add

- `rules/rules-design.md` §3.2 (v5): "`wire-edge-mapping.md` sets every field beside its place in ISO 8583 and ISO 20022."
- `rules/wire-edge-mapping.md` §10 (v5): "When an area lands it adds its tables to this document."
- `card-year-design.md` §6 (v5): "The records are set beside two of them in `rules/wire-edge-mapping.md`, where each later area adds its own".
- Against, `rules/stand-in-design.md` §3 (line): "Payload `16..20` of `AUTH_DECIDE` and `AUTH_RECORD` (record bytes 80 to 83) holds `answer_ms`, a `u32`". And the table of `rules-design.md` §3.2, a few lines below v5's sentence, now has the kinds 7 to 20.
- Why: no text of the line names the mapping (0 hits for `wire-edge` in the 31,027 lines the line added). So the texts of versions 6 to 21 add no table. For version 6 the mapping lacks: `answer_ms` on both authorization legs (§4.1), record kind 7 `ADVICE`, the codes 6 and 7 (D2), and in §9.1 the four parameters `STANDIN_TIMER_MS`, `STANDIN_MAX_AMOUNT`, `STANDIN_DAY_SUM`, `STANDIN_DAY_COUNT`. §9.1 says: "Run parameters: rules version, accounts, dates, approvals per account, issuers, the two late fee amounts, the term of a hold".
- A builder of version 6 who reads `rules-design.md` §3.2 is told the mapping is complete. A builder who reads the mapping §10 is told version 6 owes four answers. Nothing in `stand-in-design.md` or its specs asks for them.
- Code: the mapping "owns no requirement lines" and "No program reads or writes the messages named here", so no code decides it.

### D4. Was a published message read for the advice

- `rules/wire-edge-mapping.md` §10 (v5): "The message that tells the issuer what was answered for it: 0120 (M, P), or cain.001 with the function `ADVC`, whose text asks for a response (L)."
- `rules/rules-design.md` §3.2, row 7 (line): "the network's message about an approval it gave for the issuer; no published message was read for it".
- `rules/stand-in-design.md` §14 (line): "Neither rule 2.2.2, nor rule 2.3, nor the definition says how the issuer learns of an approval, or what follows when it does not. The advice, its fields and its failures are house rules."
- Why: v5 names two published messages for the advice and grades them as read (M: the manual, L: the ATICA definition). The line says none was read. Both stand in the rules leaf.
- Same pattern, not for version 6: rows 8 and 11 of that table say "no ATICA message is claimed for it" of `REVERSAL` and `REFUND`; the mapping §10 names "cain.005 `ReversalInitiation` (G)" for the reversal.
- Code: not applicable.

### D5. When acquirers arrive

- `rules/wire-edge-mapping.md` §10 (v5): "**Front of the path, acquirers and clearing positions (area 10).**" and §8, row Acquirer, last column: "10, or the first that needs a second party".
- `decisions/wire-edge.md` (v5): "The fields an engineer looks at first have no value in the card year: card number, acquirer, how the card was read. Areas 9 and 10 bring them."
- Against, `card-year-design.md` §6 (line), two paragraphs above v5's new paragraph: "Acquirers are no part of area 10. They land with clearing and settlement positions, in an area of their own, whose attack is that positions sum to zero at every barrier."
- And `card-year-design.md` §10 (line), row "When acquirers arrive": chosen "With clearing and settlement positions, in an area of their own", rejected "With stand-in; with the front of the path".
- Why: v5 wrote from the base table, whose row 10 read "How the card was read, checkout, acquirers". The line took acquirers out of area 10. So v5's "**A converter follows areas 9 and 10**" rests on a field that those areas, as the line wrote them, do not bring.
- For version 6 this changes nothing: neither side gives stand-in an acquirer.
- Code: not looked at.

### D6. W1 to W20

- `rules/wire-edge-mapping.md` §9 (v5): "*Well-formed* means here and in the decision a stream with the properties W1 to W20 of `../world/world-design.md` §7."
- `decisions/wire-edge.md` (v5): "only a well-formed stream, W1 to W20 of `../world/world-design.md` §7, has a form as messages."
- Against, `world/world-design.md` §7 (line): "| W21 | In a version 6 stream each `ADVICE` names a late request that stands before it, with that request's amount, and is the only one for it |". The same table now also has W22, W28, W31, W32, W37, W40; later sections have W23 to W38.
- Why: the list ends at the last property of version 5. From version 6 on "well-formed" has one property more.
- Code: not looked at.

### D7. How many digests the README must hold (v5 against itself; the line says nothing on it)

- `proof/proof-design.md` §3 (v5): "A test also holds as literals the digests that `card-year run` prints for the sets `slice`, `payments`, `fees` and `limits`, and requires `gym/card-year/README.md`, which shows all four, to hold them. The digests of `expiry` and its two mutated fixtures and of `hostile-limits` are held by tests without the README."
- `proof/proof-specs.md` `PROOF-757` (v5, `[x]`): "…for the world parameter set `slice`, `payments`, `fees`, `expiry` or `limits` differs from the value a test of the card year holds as a literal, or `gym/card-year/README.md` does not hold all five literals, that test shall fail."
- Code at v5 supports `PROOF-757`: `gym/card-year/tests/proof-matrix.rs` has `README_DIGESTS: [(&str, &[&str], &str); 5]` with `slice`, `payments`, `fees`, `expiry`, `limits`. The design sentence is the stale one.

### D8. What a statement leaves out of 1026.7(b)

- `rules/rules-design.md` §6.4 (base sentence, then v5): "Four things that 12 CFR 1026.7(b) asks for are left out on purpose (`../decisions/regulation-z-gaps.md`)" … "From version 3 on the form that (b)(6)(iii) asks for is left out too."
- `rules/interest-design.md` §7 (line): after naming (b)(5), (b)(12), (b)(6)(ii), (b)(9) and (b)(13): "`../decisions/regulation-z-gaps.md` has the whole list."
- `decisions/regulation-z-gaps.md`, gap 7 (both sides left it): "1026.7(b)(2), (3), (9), (12), contents of a statement".
- Why: the decision does not have the whole list. It has neither v5's (b)(6)(iii) nor the line's (b)(5), (b)(6)(ii) and (b)(13). The two sides give two different lists and each points to a third that has neither addition.
- Code: not looked at.

### D9. Who refuses a rules version that the program has no rules for

- `proof/proof-design.md` §8 (merged line 1088; v5's sentence, reworded at the merge): "A version that the rules do not have never comes that far: the reader of the manifest refuses it (65), before an image is read." v5 had: "The checker follows the versions 1 to 5, which are all that a manifest can name: the reader of the manifest refuses any other (65), before an image is read."
- `engine/engine-design.md` (merged line 523, base text, kept by both sides): "The rules version is the exception: the reader accepts any number there, and `run_constants` refuses one this program has no rules for."
- Why: same exit code, different actor. Code at v5 supports the engine text: `gym/card-year/src/world/params.rs` `Rules::of` maps any other number to `Rules::Unknown`, and `gym/card-year/src/wire/plan.rs:245` judges `("R", p.rules_version, RULES_VERSIONS)`.
- A second effect of the rewording: the merged tree no longer says which versions the checker follows. v5 said 1 to 5. The merged sentence says "A version that the rules do not have", and the rules as text now have 6 to 21. For a builder of version 6 the paragraph leaves open whether `check` at a version-6 manifest today exits 2 (the checker does not follow it) or 65 (the reader refuses it). `PROOF-666` (`[ ]` in merged) lists 1 to 21 without 19 as accepted.

### D10. What `measure` runs

- `proof/proof-design.md` §12.2 (v5): "(`measure` runs `slice`, of version 1, or `year`, of version 2, and no stream of a higher version)".
- `proof/proof-design.md` §2, command table (line): "Measures P1 to P5 over `slice`, the default, or over `year`, and P6 over `standin` (§12.3)". §12.3 (line): "P1 to P5 run over the parameter set of `--world`, and P6 over `standin` whatever it names, since neither `slice` nor `year` has a late request."
- `PROOF-397` (line, `[ ]`): "it shall report as P6, whatever `--world` names, the latency of the decisions on the late requests of the parameter set `standin` at rules version 6".
- Why: by the line `measure` runs a stream of version 6 on every call. v5's parenthesis says it runs none above version 2.
- `PROOF-642` (v5, `[ ]` in merged): "it shall write the rules version of the measured stream into `FILE` only where that version is 2 or higher." With two streams measured in one call, "the measured stream" is no longer one stream. Cannot tell which is meant.
- v5's list of what `RESULTS.md` holds (§12.2) also does not name the part that the line's `PROOF-1731` writes: "a part `### P7: the evidence value`".
- Code at v5 supports v5's sentence: `gym/card-year/src/proof/measure/section.rs:299` writes "P6, stand-in latency, is not measured: the rules define no stand-in." The sentence becomes false when version 6 is built.

## 3. Notes that are no disagreement

- **N1. Case ids.** v5 adds T13 and T14 to `rules-design.md` §10.4, and its §11.4 names the streams `T5` and `F17`. The line has other examples with the same ids that are also cases of `attack oracle`: `rules/versions-together-examples.md` ("| T1 to T14 | reversals beside an issuer that answers late or never | 17 |", run by `PROOF-1511`), `rules/second-rate-examples.md` (T1 to T19), `rules/tokens-examples.md` (T10 to T19), `rules/front-of-path-examples.md` (F17). `PROOF-524`: "Where `--case ID` is given, `card-year attack` shall run only the case with that id". T1 to T12 collided before v5. Code at v5 names the cases by the bare id (`OVERTAKEN_IDS: [&str; 17]` in `src/proof/compare/payments/tests/worked.rs`).
- **N2. Missing `epochs.tsv`.** v5 `PROOF-685`: `check --epoch` at a version-5 manifest without the file judges by the manifest's version and says so. Line §2.4 and `PROOF-1445`: `succeed` treats a missing file as a line `applied` and refuses. Different commands, opposite presumption. Same family as the known pair.
- **N3. Lines built at base, reworded by the line, still `[x]`.** 81 such lines (proof 17, engine 16, rules 23, world 22, approval-life 3). v5 did not touch them, so they are outside this comparison. Some now state behaviour of version 6 or higher under a mark that says built: `RULES-WIRE-020` (adds "an `ADVICE` (`category_code` 7, which exists where `R` is 6 or higher)"), `RULES-WIRE-073`, `RULES-AUTH-029`, `RULES-INV-023`, `ENGINE-OPS-023`, `ENGINE-TICK-014`, `WORLD-214` (successor manifest), `WORLD-278`. Eight were read; the rest were not judged one by one.
- **N4.** `RULES-LIMIT-014` and `-042` now read "Where the run parameter `R` is 5, … and, where `R` is 13 or higher, …". The second clause can never apply. Line-internal.

## 4. Not examined

- The 31,027 lines that the line added were searched by keyword for each v5 statement. They were not read whole.
- The examples pages (`*-examples.md`): headers and headings only.
- `world/world-design.md` and `world/world-specs.md` on the line side: by grep, and §3.4 and the W table read.
- `proof/proof-design.md` §17 to §31: by grep only, except §28.7.
- `rules/wire-edge-mapping.md` against the record kinds and fields of versions 7 to 21: not analysed, by instruction. Only D4's one line and D5 touch them.
- `third-model/`: only that the directory and its files exist.
- 73 of the 81 lines of N3.
- The clone's `HEAD` is `2af7f04b`, one commit after `cebabd99`. I did not move it (its reflog shows a checkout from `cebabd99` to `2af7f04b`). The two differ in one file, `gym/card-year/src/proof/compare/payments/tests/expiry.rs`, and in no file of the design tree. No finding cites that file. Every code file cited here is identical at `e09a6038` (checked with `git diff --quiet`).
- Code: looked at only for D1 (names in `tests/alloc.rs`), D7, D9, D10, N1 and the README's statement of what is built. No cargo, no test was run. Nothing was changed outside `sub1/`.
