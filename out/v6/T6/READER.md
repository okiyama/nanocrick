# T6 read by a fresh reader

**Verdict for `cc/v6` at `2af7f04b`: build may begin after these corrections.** No requirement line is lost, doubled or altered. No line is `[x]` that was not `[x]` at `e09a6038`. The tests that read design pages pass at `2af7f04b`. Version 6's rules text states every value I looked for. What is to correct is small: five markers, and the work lists in the lane briefs.

Read at `cebabd99`, then at `2af7f04b`, in a clone of my own (`~/projects/cy-scratch/t6reader.DS66/repo`). Nothing was changed in any repository. Scripts, outputs and logs are in `reader/`. Two side readers worked for me on bounded parts; I checked what they returned where this page says "checked".

## Corrections before the oracle and pipeline lanes start

1. **Open `RULES-AUTH-052` and `RULES-AUTH-054`** (one commit). Both say "run parameter `R` >= 2" with no end, text as on version 5, and are `[x]`. The rule of `REOPENED.md` opens such a line; 163 were opened. The author's pattern looks for "N or higher" and does not see ">=". Their neighbours `AUTH-049`, `-050`, `-053` ("and < 15") are open. Found by `reader/marks.py` and a second search for other wordings of "no end"; these two are all it found.
2. **Open `ENGINE-RUN-137`, `ENGINE-RUN-222` and `PROOF-573`, or rule that they stay** (one commit, or one sentence from the coordinator). The year change is defined for the pairs "4 and 5 or 5 and 6" (`engine-design.md` §5.8, line 880). So a successor manifest can have rules version 5, a built version, and the program does not know it: `src/world/manifest.rs:179` accepts `format` 1 only, and `own_files()` in `src/proof/export_cmd.rs` has no `first.manifest` (checked in the source).
   - `ENGINE-RUN-137`, `-222`: "when no check of steps 2 to 6 (1 to 8) of `engine-design.md` §5.4 fails". Step 4 now passes a directory with a successor manifest and its `first.manifest`. The built `check_inputs` refuses it.
   - `PROOF-573`: `--out` may not reach "each name that `proof-design.md` §2.1 or `engine-design.md` §5.3 gives a file of a run directory". §5.3 now gives `first.manifest`. The built `export` would write there.
   - The fork: does "only under a successor manifest" count like "only at a version above 5"? **Recommended: no, open the three** with the class "year change", as the author did with `ENGINE-RUN-045` and `PROOF-174`. Cheaper to reverse: opening (three markers, one commit). The other way is for the line's owner to give them the words "ordinary manifest", as 19 other lines have.
3. **Complete the work lists in the briefs of `P6.md`** (NOTES, no commit in the repository). See "The work list of version 6 against `P6.md`" below. Without it 417 old lines have no lane by name, and about 30 marked lines that name no version are in nobody's list.

Nothing else has to come before O6 and E6.

## Findings, by weight

### 1. Two open-ended lines are still `[x]`
Place: `rules/rules-specs.md`, `RULES-AUTH-052`, `-054`. See correction 1. Counted by my script, then read.

### 2. The year change reaches version 5, and three marked lines with it
See correction 2. Found by the side reader of sections (`reader/side-sections.md`, part A), checked by me in the pages and in the source. Five more lines lean the same way but cannot be false of the built program, because their condition is what the built reader accepts or what built commands do: `WORLD-108`, `WORLD-131`, `WORLD-335` ("a manifest the manifest reader accepts"), `PROOF-994`, `PROOF-1252` ("every command that reads `epochs.tsv`"; the new command `card-year succeed` reads it). They stay `[x]` and are to be proved again when the year change is built. Nobody looked for more members of this class than a section citation or the words "the manifest reader accepts" would show.

### 3. Marked lines that name no version and whose section version 6 lengthened
Not an error of a marker: at versions 1 to 5 each asks what it asked. But each is a claim at version 6 from the moment W6 lets the program take a version 6 manifest, and `classify.py` will never list them, because it finds a line by a version in its words. The author names this class for the checker only ("Not opened, but false for a time"). It is wider. Those that version 6's text reaches:

- E6: `ENGINE-OPS-023` (§5.2: emitted "or, in version 6, `STANDIN_APPROVED`"), `ENGINE-OPS-059` (§3.4: checks "in version 6, 7"), `ENGINE-TICK-005` (§6.3: "In version 6 code 6 is an approval by the network"), `ENGINE-RUN-137`, `-222`, `-147` (step 4 and the manifest's lines of version 6).
- G6: `WORLD-017` (concerns 14 to 16), `WORLD-075`, `-123` (rules §3.2: `answer_ms`, kind 7), `WORLD-137`, `-140` (kinds 54 to 64), `WORLD-227`, `-329` (step 2 of §8.1), `WORLD-101`, `-111`, `-149` ("each kind" of record: `records_advice`), `WORLD-217`, `-232`.
- J6a, C6, X6, S6: `PROOF-007` (W21), `PROOF-188`, `-196`, `-274`, `-702` ("an invariant": VS1 to VS6), `PROOF-207`, `PROOF-427` (output lines "from rules version 6 on"), `PROOF-569` (the ten flags of stand-in), `PROOF-962` (the stream row now has `standin`).

The same holds, with later versions, for each later landing (`ENGINE-RUN-002`, `-050`, `PROOF-468` at version 9, where `slot_count` changes). `reader/defers.out` and `reader/side-sections.md` are the lists; they should be made again at each version.

The four lines the author doubted: `ENGINE-RUN-098` and `-038` are still true (the sentence on `C` is unchanged; `-038` asks for a refusal). `ENGINE-RUN-002` and `-050` are of this class: §2.4 changes `slot_count` from version 9 on only. None is to be opened now.

### 4. The counts of rows 11, 13, 14 and 17 of `HUNKS.md` leave out one stream
Place: `proof/proof-design.md` §11.4 (line 1943, "That makes 104"), §13.1 ("one of each version from 5 to 16, of version 20 and of version 21"), §13.2 ("twenty-six streams"), `proof/proof-specs.md` line 639 ("the 104"). `proof-design.md` line 4980 and `PROOF-2294` add `openings` at version 18 in the same four shapes. Fifteen lines ask for 4 cases each above version 4 (`PROOF-1314`, `-1374`, `-1506`, `-1583`, `-1656`, `-1736`, `-1794`, `-1855`, `-1930`, `-2016`, `-2092`, `-2170`, `-2294`, `-2435`, `-2522`): 48 + 60 = **108** cases, 27 streams. `PROOF-1432` (second part of `changed-standin`) is outside every count. The author counted the streams that §11.4 names and got 104 from them rightly; the paragraph itself lacks `openings`, on the line already. The 48 below version 5 are right: counted in `tests/alloc.rs` (12 streams, `assert_eq!(cases.len(), 48)`). Not a stop for version 6. One commit for the line's owner, with the seven streams that have no row in the stream table (the author's note).

### 5. Sentences of version 5 that the line's text makes stale (git joined them without a conflict)
Found by the side reader of statements (`reader/side-statements.md`, 57 statements of version 5 examined); I checked each place quoted here.

- `proof/proof-design.md` §12.2 (line 2021): "`measure` runs `slice`, of version 1, or `year`, of version 2, and no stream of a higher version". The line's §2 and §12.3 and `PROOF-397` have P6 over `standin` at version 6 on every call. True of the built program today, false when S6 builds P6. `PROOF-642` ("the rules version of the measured stream") then speaks of two streams. For S6.
- `rules/wire-edge-mapping.md` (version 5's page, "covers rules versions 1 to 5"): §4.3 "Codes 6 to 14 are reserved and occur in no stream"; §9 "W1 to W20"; §9.1 lists the run parameters without the four of stand-in; no row for `answer_ms` or `ADVICE`. `rules-design.md` §3.2 says without a version that the mapping "sets every field beside its place", and the mapping §10 says "When an area lands it adds its tables to this document". No text of the line names the mapping. Nothing computes from this page. O6 and E6 should be told that it is a page of versions 1 to 5. The tables of version 6 are Z6's, or the sentence in §3.2 gets its bound.
- The same page §10 says of the advice "0120 (M, P), or cain.001 with the function `ADVC`", graded as read. `rules-design.md` §3.2, row 7, and `stand-in-design.md` §14 say that no published message was read for it. A disagreement about a source, for the line's owner.
- `proof/proof-design.md` §3: the README "shows all four" digests; `PROOF-757` (`[x]`) and `tests/proof-matrix.rs` have five. Version 5 against itself; for version 5's closing.
- `rules-design.md` §6.4 and `interest-design.md` §7 each add to what a statement leaves out of 1026.7(b), and both point to `decisions/regulation-z-gaps.md`, whose gap 7 has neither addition.
- `wire-edge-mapping.md` §8, §10 and `decisions/wire-edge.md` put acquirers in area 10; `card-year-design.md` §6 and §10 (line) take them out of it. Not version 6's.
- Case ids: version 5 added T13, T14 and the streams `T5`, `F17`; the line has other examples named T1 to T14 (`versions-together-examples.md`, version 17), T1 to T19, and F17 (version 10). `PROOF-524` runs a case by its id. Collides when those versions are built.

No other pair like `PROOF-685` against `-1405` was found. One of the same family: `PROOF-685` presumes the manifest's version when `epochs.tsv` is missing; the line's `PROOF-1445` (`succeed`) refuses then. Different commands.

### 6. Row 8 of `HUNKS.md`, the author's sentence
"A version that the rules do not have never comes that far: the reader of the manifest refuses it (65)". `engine-design.md` line 523 and `WORLD-280` (`[x]`) say that the reader accepts any number and `run_constants` refuses it. Version 5's sentence had the same actor, so the author carried it over. The exit code is right. The paragraph no longer says which versions the checker follows. That fits the build: W6 takes version 6 before C6 follows it, and the paragraph says what happens then (exit 2).

### 7. The third commit, `2af7f04b`: right
- The merged page gives X2 the row `| 25 | 7 | refused |` (`rules/approval-life-examples.md`; the line changed 6 to 25). Read.
- At `cebabd99` the test failed as the author says: 136 passed, 1 failed, `expiry.rs:466` (`reader/named-at-cebabd99.log`, shared slot). At `2af7f04b`: 137 passed (`reader/named-at-2af7f04b.log`, shared slot).
- `PROOF-1212` asks that both programs accept or refuse each row of X2 as the row states. The test reads the rows from the page and holds them as a literal beside it. Both built programs refuse 25 as they refused 6, as an unknown version. It proves what it proved.
- 25 is outside 1 to 18, 20, 21 and outside 19, 22, 23, 24 that are to be joined. P6 gives W6 the constant 99 for tests; the page has 25. Two numbers for one idea, no harm.
- Other uses of 6 as a version nobody knows. Pages: none found (search over the `[x]` lines and the example pages; the other hits are pairs of the year change and a manifest of version 6 with version 5's lines). Tests: 8 files match my pattern, P6 says about 20. They assert that the built program refuses 6, which is true today. They prove the 20 "edge" lines, now open, and the 55 lines "none of 5, 6, ..." that stay `[x]`. W6 must change them in the commit that raises `RULES_VERSIONS`, and must not take 19 or 22 to 24 in their place.

### 8. The closing rule and the numbers of `BREAKS.md`
- The author's question (a) or (b) is open. I agree with (a): a line closes at each built version. Then finding 3 is part of each version's list.
- `cc/line` has since taken B-106 to B-116 (`e2607b14`); the build branch has its own B-106 to B-111. The next merge of the line must renumber its eleven entries. P6 §1.2 does not know this yet.

## The 17 hand-settled places

| Row | Result |
|---|---|
| 1 | Right. Every grade used in the table is defined in the paragraph (read). |
| 2 | Right: the line's grade and uses, version 5's "read in part" for the mapping. |
| 3 | Right. Both SHA-256 recomputed in `~/card-year-docs`: they match. |
| 4 | Right. My three-way count finds no line off in the file: each side's changes are in once. |
| 5 | Right: both additions in the row. |
| 6 | Right: a union, no line off. |
| 7 | The new sentence agrees with `PROOF-1405`, and "of a directory" is needed for the sentence after it. `PROOF-685`, `-687`, `-1277` are not bound, as the author says (fork 4). |
| 8 | Finding 6: the actor is not the one the engine page names; carried over from version 5. |
| 9, 10 | Right: additions of both sides. |
| 11, 14, 17 | 48 right (counted in the source). 104 and twenty-six follow from the streams §11.4 names; the lines give 108 and 27 (finding 4). |
| 12 | Both sides' rows are there. Seven streams have no row, and `openings` neither (the line's). |
| 13 | As 11: lacks version 18. |
| 15, 16 | Right. "A test of `tests/alloc.rs` does it at version 4": it exists (`a_step_that_ends_holds_or_posts_a_clearing_after_the_end_allocates_nothing`). No stream of §11.4 has version 4. |

`standin_docs.py` line 464 was not read by me.

## My counts against the author's

| What | Mine (`reader/ids.py`) | Author |
|---|---|---|
| Ids of the card year at `e09a6038` / `6a00c67e` / `cebabd99` | 2,521 / 6,220 / 6,228 | the same |
| Lost, twice, in neither side | 0, 0, 0 | 0 |
| Only version 5 has | 8: `PROOF-676` to `-679`, `-684` to `-687` | the same |
| Text differs between the sides | 385: 372 the line changed (line's text taken), 13 version 5 changed (its text taken); none changed by both | the same 13 |
| Any other text altered, any id in another file, any order changed | 0 | — |
| `[x]` / open at `cebabd99` | 2,021 / 4,207 | the same |
| `[x]` that was not `[x]` at `e09a6038` | 0 | 0 |
| Opened by `cebabd99` | 430 (295 of them `[x]` on the line) | 430 |
| By file | as `COUNTS.md`, every row | |
| Lines outside the card year (593) | unchanged in text and marker | — |
| Design pages both sides changed | 12 files. 58 line-level deviations from a clean join, all in the hand-settled places; none elsewhere (`reader/pages3.py`) | 47 hunks in 11 files |
| Reopened lines that claim version 6 | 418, of which 29 end at 6 (from `reopened.txt`) | the same |
| Marked lines that defer to a changed section | 79, and 18 that defer to a reworded line (`reader/defers.py`) | 74 |

## Lines to open and to close

- **Open:** `RULES-AUTH-052`, `RULES-AUTH-054`. And, by the recommendation of correction 2, `ENGINE-RUN-137`, `ENGINE-RUN-222`, `PROOF-573`.
- **Close:** none. The 20 "edge" lines ("none of 1 to 18, 20 and 21") are true of the built program as refusals, but their tests assert that 6 is refused, and W6 changes both in one commit. Leaving them open costs one row each in the hand-over of W6, G6 and O6. The 163 open-ended lines are open by the rule. Among the 430 I found none that names no version above 5 and no later kind or section (`reader/marks.py`, 71 candidates read one by one).
- **The 105 reworded lines that stay `[x]`:** all read word by word (`reader/wdiff-x.out`). Each binds itself to 5 or lower, adds an exception for a later version or the year change, or says the same at versions 1 to 5 (`WIRE-072`, `-078`: `A × (2 + C + N)` is `slot_count − 1` up to version 8; `AUTH-029`; `STMT-025`). The author's doubtful ones (`WIRE-020`, `OPS-062` to `-064`, `INV-023`, `STMT-025`, `PROOF-186`) stay. `ENGINE-OPS-020` stays; it is the one of them that also cites a section lengthened for a later version (13).
- The 23 lines that `stand-in-specs.md` names as ending at version 5 all end there in the merged text (checked against its first table).

## Can version 6 be built from this text

Read in full: `rules/stand-in-design.md`, the 91 lines of `stand-in-specs.md` with both tables of counterparts, the 39 new lines of the engine leaf. Read in part: `rules-design.md` where it names version 6 (§1, §3.2, §4, §9, HR-19). Not read: the examples S01 to S72 beyond their count (72, as P6 says; 69 cases, as `proof-design.md` line 1562 says), the world and proof leaves of version 6 beyond the searches below.

- Every value of §5.1 (who answers), §5.3, §5.4, §6 (confirm, post, reset) and VS1 to VS6 has a line with bytes, types and the order of the tests. I found no value a builder must guess. `ENGINE-OPS-087` fixes the one wrap (`network_next` 0 after request number 65,535 on a direct call).
- No sentence that version 5 brought contradicts a rule of version 6, apart from the stale ones of finding 5.
- No new line of version 6 (264, all open, all present) needs a byte, a field or a stream of a later version. 17 name a later line, each as an exception: versions 8 to 20 (`STANDIN-026`, `-042`, `-067`, `-072`, `OPS-087`, `SETTLE-091`), or the year change (`STANDIN-051`, `-070`, `-072`, `-073`, `-078`, `TICK-041` to `-043`, `-045`, `PROOF-1341`, `-1344`, `-1345`). The exception part of those cannot be proved at version 6 and waits for the year change; P6 says so for C6 only.

### The work list of version 6 against `P6.md`

- P6 §1.1 gives lanes to the 264 new lines and `PROOF-397`. The sums are right (91 + 39 + 74 + 60).
- The 418 reopened lines have a lane by leaf only, in `REOPENED.md`, and its table counts all 430: it has 20 for `ENGINE-RUN` (19 are version 6's), 57 for `PROOF` (56), 34 for `RULES-WIRE` (29), 111 for `WORLD` (106).
- By lane, from `reopened.txt`: E6 75 engine lines; O6 and E6 181 rules lines, marked at J6a; G6 106 world lines; 56 proof lines not divided among J6a, C6, X6 and S6.
- P6's brief for T6 calls the list "work for J6a, C6 and X6". 362 of the 418 are for E6, O6 and G6. E6 has 39 + 75 lines, G6 74 + 106.
- Plus the lines of finding 3.

## Later corrections on `cc/line`

`6a00c67e` → `7d935085` → `e2607b14`: 34 files. None touches `stand-in-*`, `third-model/stand-in`, or a line of version 6 in the engine, world or proof leaf. **None has to come before O6, E6 or G6.**

- **Before version 5 closes, not version 6:** `SWITCH-032` and `mid-year-rule-design.md` (run N3: the emptied table keeps `WORLD.run_tag`). That is version 5's changed run. Whoever closes `cc/v5-change` must hold the same text, or M6 meets a conflict.
- **With a later merge:** `PROOF-1511` (version 7's list of examples where versions meet), `DISP-074` (11), credit balance (14), payments (15), `rules-design.md` §16 (bytes of 17), `OPEN-033` and `PROOF-2296` (18), `versions-together-examples.md`, the third models.
- **`BREAKS.md`:** finding 8.
- **Step 19** will add 19 to every list "1 to 18, 20 and 21": about 100 lines, the 20 edge lines among them. No version 6 lane edits a specs file, so the merge stays mechanical.

## What I ran

| What | How | Result |
|---|---|---|
| `proof-core`, `proof-errors` at `cebabd99` | machine alone, `CARGO_BUILD_JOBS=4`, fresh clone and target, 21:54:18 to 21:56:18; `clock.log` showed `back 0` before and after | 300 passed; 74 passed, 2 ignored; exit 0 (`reader/exclusive-proof-core-errors.log`) |
| The other tests that read pages, at `cebabd99` | shared slot | `proof-check`, 2 named: passed. `payments::tests::` 136 passed, X2 failed. `request-limit examples` 34 passed |
| `payments::tests::` at `2af7f04b` | shared slot | 137 passed |

The project's `check_ids` checks the numbers of `BREAKS.md`, not requirement ids; the merge does not change that file. The test over `world-specs.md` (`PROOF-667`, in `proof-core`) passed: the lines with "scale `release`" are 2 on both commits.

## Not verified

- `proof-evidence`, the whole leg, `cargo test --workspace`, the 24 document checks of `third-model`, `specs_merge.py check`, `joined_check.py`: not run by me.
- `proof-core` and `proof-errors` were not run again at `2af7f04b`; it differs from `cebabd99` in one test file of the library.
- The shared-slot passes were not repeated with the machine alone.
- The examples S01 to S72 value by value; the world leaf (§2.8, §4, §6.1, §8.3) and the proof leaf (§8, §9.8) of version 6 as text; the Python models.
- The line's own facts about versions 7 to 21.
- Changed sections that no marked line cites by number (listed at the end of `reader/side-sections.md`): a marked line that leans on one by a name is not covered.
- Whether more marked lines turn on a successor manifest at version 5 than the eight named.
- The side readers' verdicts that I did not check myself: most rows of part A of `side-sections.md` marked TRUE, and the statements of `side-statements.md` marked "agree".
- The split of the 56 reopened proof lines among J6a, C6, X6 and S6.
- No break of a program was found; I took no number in `BREAKS.md`.
