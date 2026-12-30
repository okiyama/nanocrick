# Inspection of the text of rules version 5 and the mid-year rule

Branch `cc/v5-text`, commits `7c39fd22..4db0a73f`, worktree `/home/julian/Projects/nanocrick-v5-text`. 29 December 2026.

## Verdict: MERGE

Code lanes may be started from this text as it is. My own model, written from the documents before I read the author's models, gives the same result as both of them on every record I tried. No finding changes what a rule does.

There is one condition of order. Findings 1 and 2 leave the suite `attack change` without a usable instruction. They should be closed before that suite is built. The lanes for the rules, the oracle, the engine and the generator do not touch them.

## Blocking findings

None.

## Findings that do not block

Findings 1 to 5 are worth closing before the lanes start, since each is one sentence. Paths are below `docs/intent/gym/card-year/`.

**1. `SWITCH-029` forbids what `PROOF-1299` needs.** (`rules/mid-year-rule-specs.md` line 133, `proof/proof-specs.md` line 1276.) `SWITCH-029` fails a comparison when a life has other arguments "but for the version, the epochs at which it resumes and stops and the kill planned for it". `PROOF-1299` also lets "the directory and files of its run" differ, and the life record holds the whole argument list. A judge built from the rules line reports *failed* for every correct comparison, because each run has a directory of its own. Known by reading both lines. The author's judge does not show it, because its lives carry no directory. Smallest change: add "and the directory and files of its run" to `SWITCH-029` and to the matching sentence in `rules/mid-year-rule-design.md` §10.5.

**2. Nothing says how the suite treats the exit code of a run that must differ.** (`proof/proof-design.md` §9.7.) A life without `--stop-at-epoch` is held to the egress and dead-letter counts of the whole stream at the manifest's version (`gym/card-year/src/proof/run_cmd.rs`, `expected` and `run_stream`). N1 to N5 must give other bytes, and N1, which never applies version 5, dead-letters every `LIMIT_SET`. By that code such a life ends with exit code 1 although it did what was wanted. The life record stores the exit code, and no line says what the judge does with it. Known by reading the code and the text; not run. Smallest change: one sentence in §9.7, either that lives of this suite get no expected values, or that exit code 1 of a run N1 to N5 is not a fault.

**3. The version 4 example X2 refuses version 5.** (`rules/approval-life-examples.md` line 590.) The row "`R` 5, `HOLD_DAYS` 7: refused" contradicts `LIMIT-001` and `WIRE-124`. My model differs from this row and from no other value of the version 4 examples (1 of 1,271). The oracle test `gym/card-year/oracle/tests/approval_life.rs` line 1584 rests on X2 and uses 5 as an unknown version. Smallest change: 5 becomes 6.

**4. `WIRE-020` is still marked `[x]` and is untrue for the new record.** (`rules/rules-specs.md` line 52.) It says that the `primary_value` of every accepted data record is stored and summed as US cents. In a `LIMIT_SET` it is a number of requests (`LIMIT-004`), and a second one is not stored at all (`LIMIT-018`). Smallest change: "of every accepted data record but a `LIMIT_SET`".

**5. `ENGINE-RUN-136` should be `[ ]`.** (`engine/engine-specs.md` line 299.) Its wording gained "and what §5.7 refuses there", and none of that is built. `ENGINE-RUN-045` and `-134` went to `[ ]` for the same reason. See fork 5.

**6. Existing tests use 5 as the unknown version.** Examples are `tests/run-start.rs` lines 1022, 1040 and 1354, `tests/proof-core/versions.rs` line 298, `tests/wire.rs` lines 348 to 385 and `oracle/src/state_tests.rs` line 855, all below `gym/card-year/`. They pass today and must move to 6 when version 5 is accepted. Several `[x]` lines now read "none of 1, 2, 3, 4 and 5". The builders should know this beforehand; the text needs no change.

**7. Three plants of mine pass every example, every vector and the author's random streams.** They are: a `LIMIT_SET` stamped in the day before the year starts is refused; a `LIMIT_SET` after END_OF_STREAM still counts; `limit_next` is kept in 8 bits. The text is clear on all three. The generated year has 256 request numbers for an account and its busiest account makes 241 requests, so it does not reach the third either. 80 random streams with these situations added show each of the three. Smallest change: three vectors, or three short examples.

**8. `WORLD-242` contradicts `WORLD-408`.** (`world/world-specs.md` lines 32 and 58.) `WORLD-242` says that `set_rules_version(1)` removes the payment, fee and hold settings and changes "no other parameter". `WORLD-408` says that it also removes the limit settings. Smallest change: bound `WORLD-242` to parameters of version 4 or lower.

**9. The documents above still say three.** `card-year-design.md` line 51 describes "a chain of three operators". `docs/high-level-design.md` line 20 and `docs/intent/core/core-design.md` line 14 say that a chain runs in one to three stages, while version 5 runs `1,1,1,1`. This is a matter of wording only. The core already tests four operators in four stages, also when a savepoint of three operators is restored (`crates/nanocrick-core/tests/topology.rs` lines 174 and 235, `conformance/runner/tests/chain_index.rs` line 72). Smallest change: correct line 51, and leave a note for the lane that owns the other two, as AGENTS.md asks.

**10. Smaller points.**
- `rules/approval-life-design.md` line 130 says that bytes 40 to 47 stay free. On AUTH, version 5 uses 40 to 45.
- `WORLD-109` lists the properties W1 to W19 and omits W20. `WORLD-438` covers it.
- `PROOF-1252` does not call `applied 4` malformed under a manifest of version 1 to 3.
- `PROOF-1248` covers `card-year run` at a stop already reached, but not `card-year life`.
- No line says what `applied_constants` returns for a version that is refused.
- The test at `gym/card-year/tests/proof-matrix.rs` line 130 fixes four streams for the fast matrix. `PROOF-1268` adds a fifth.

## What I ran, and my numbers

**A. My own model** (`model/`, see its `README`).

| Check | Result |
|---|---|
| Values stated in the version 5 examples (K1 to K31, Y1 to Y16) | 1,579 values, 0 differ |
| Author's `vectors.json` | 120 of 120 agree, 31,705 records, no invariant violated |
| Values stated in the older rules documents | 2,956 of 2,956 agree |
| Values of the version 4 examples | 1,271 values, 1 differs (finding 3) |
| My random streams against both author models | 3,000 streams, 694,428 records, 104,368 barriers, 0 differences; 7,628 changes of version at early barriers |
| The same with a change at every early barrier | 300 streams, 4,632 changes, 0 differences |
| Streams with the situations of finding 7 added | 800 streams, 211,882 records, 0 differences |
| The generated year `limits` | 11,034 records, equal to the author's first model; a change at epochs 1, 185, 200 and 214 gives equal bytes, at 215 other bytes |
| Mutants of proof design §11.2 made in my model | 35 of 35 shown by the example the table names; 4 further rows cannot be expressed in a model |
| Planted images of proof design §9.6 | 7 tried, each reports only the invariant wanted |

Of the changes made after the first record of kind 6 in the 3,000 streams, 2,377 of 2,708 gave other bytes. The rest gave equal bytes, which the text allows for (fork 11).

**B. Requirement lines.** 285 new lines, all `[ ]`; 108 changed lines; none lost; no id twice among 3,099 lines. Two markers changed. The bounds "Where `R` is 4 or lower" are right, and I found a counterpart at version 5 for each bounded line. The contradictions I found are findings 1, 3, 4 and 8.

**C. The nine claims.** Claims 1 to 6 hold in my model or by reading. Claim 7 (`card.limit` writes AUTH only) is stated by lines and needs code to be shown. Claim 8 (masks, 132 and 25 cells, epochs of the survivors) agrees with my count. Claim 9 agrees across the three leaves.

**D. The author's commands.** I reran every command of the page's table in a copy. All numbers equal the page. One item the page leaves open is closed: with the draw of world design §8.2 and mutation seed 1, all three repeated requests of the fixture in `PROOF-1263` are counted. This is a Python calculation, not the Rust draw.

**D. My plants.**

| Where | Planted | Not noticed by any check of the author |
|---|---|---|
| The author's models | 25 | 4: the three of finding 7, and a restart that forgets the last epoch number. My added streams did not show the fourth either |
| The examples | 20 | 8: six facts in prose (K4, Y3, two in Y9, Y10, Y14), an epoch number in Y16, and one leg number in Y6 that has the same effect |

Tables in the examples are well guarded. Sentences beside the tables are checked by nothing, so a builder should trust the table. Two of the 12 noticed example plants, both in Y15, are noticed only by `judge.py`.

**E. Rust.** Two test targets read the documents: `proof-core` (`world-specs.md`) and `proof-errors` (`proof-design.md`). I found no repository-wide id check. In a `git archive` copy of the head, under the machine lock, from 20:44:15 to 20:48:14 with no suspend:

| Target | Passed | Failed | Ignored |
|---|---|---|---|
| `proof-core` | 234 | 0 | 0 |
| `proof-errors` | 74 | 0 | 2 |

I did not run the whole leg. The branch changes no Rust file and no manifest, and no other test reads these documents.

## Where the text was silent or double

- Double: the arguments of a life (finding 1), version 5 in X2 (3), the unit of `primary_value` (4), `set_rules_version(1)` (8).
- Silent: the exit code of the runs N1 to N5 (2), `applied_constants` for a refused version, `card-year life` at a stop already reached.
- For the outcome of a record I found no silent place. I never had to guess to build the model.

## The eleven forks

1. **A floor for an owed payment (`SWITCH-052`).** It goes beyond ruling 2.2 and fits M8 and the state that version 3 carries. Keep it; dropping it later costs one line and its proof line. Only the hand-made stream `Z` meets it.
2. **The July change needs a hold that expires later.** It follows from M9 together with the hold floor of ruling 2.2. Keep it.
3. **The generated year alone is *incomplete*.** Right, and honest: it has no open window and no owed payment at a barrier. A builder will go wrong by judging each stream alone. All floors but `SWITCH-048` are met by the streams together, and the report must not say that the year showed the two that only `Z` shows.
4. **Widened `[x]` lines stay for 4 or lower and get a `[ ]` counterpart.** It follows the marker rule of the specs files. Finding 4 is the one line I found that was missed.
5. **`RUN-045` and `RUN-134` go to `[ ]`.** This is right, and splitting would be worse. The order of the checks depends on the options and not on the rules version, so an "old" half would state an order that no longer exists. `RUN-136` belongs with them.
6. **`apply_version`, `unchecked_change`, `stands_at_stop`.** Follows the ruling of one manifest, and is cheap to rename before code exists. A builder must take the recorded version from the assembled constants and never from the flag; the text says so.
7. **Only the value 1 is consent.** The safe choice: a chain without `card.limit` declines everything and is noticed at once. Keep it.
8. **The line `applied` in `epochs.tsv`.** Fine. Files of ordinary runs do not change. Add the small gap of `PROOF-1252`.
9. **World settings, `limits`, seven mutation kinds.** Consistent with M9, and cheap to change until digests are pinned.
10. **The suite `attack change`, and 25 more matrix cells.** The suite is right. The time is open: by my count `fast` starts about 240 processes for `Y1` and `Z`, beside the 25 cells over 11,034 records, in a debug build with a five-minute limit for the whole tier. Proof design §15 allows work to move to the next tier, but `PROOF-1268` and `PROOF-1300` say "at every scale". A builder who runs over the limit has to change those lines first, so measure early.
11. **Any record of kind 6 blocks a later change, even one that fails a check.** M7 allows it. It refuses some harmless changes and is simple to test. Relaxing it later breaks nobody. Keep it.

## Not verified

- **No version 5 code exists**, so no new line was tested against a program. That covers the engine text of §5.7, the thread counts seen from outside, and `card.limit` writing AUTH only.
- **Finding 2** was read from the code and not run. A version 4 life over a version 5 manifest will confirm it once the flag exists.
- **Run time of the fast tier** (fork 10). I tried to time the year-long fixture `fees` in a debug build. The first try had wrong parameters, and I withdrew the second after it had waited 17 minutes for the machine lock. A timed run of `attack change` at `fast` will settle it.
- **`PROOF-1263`** with the Rust draw. My calculation says it will hold. The first build of the mutation kind will show it.
- **The digests of `limits`.** Only the author's Python generator has made that stream. I ran my model over it and did not write a second generator.
- **The mutant "`card.issuer` reads the scratch byte at version 4" (K29)** may change nothing, depending on how it is written. The mutant run will show it.
- **The oracle in Rust** was not compared with any of the three models at version 5.
