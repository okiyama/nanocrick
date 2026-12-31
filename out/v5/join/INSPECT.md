# Inspection of the joining step of rules version 5 (`e667a48b..cad10849`)

**Verdict: MERGE.** Nothing blocking. No break of the program was found, so there is no seed to record.

31 December 2026, 17:27 to 17:50, in a clone of `/home/julian/Projects/nanocrick-v5` at `cad10849`. Two lock turns: 17:31:56 to 17:35:23 (`e2e`) and 17:36:52 to 17:47:37 (extra kills, plants). No suspend in either (18 kernel suspend lines before and after), load 6 to 13. Scripts and logs: `/tmp/claude-1000/s/932045526554/scratchpad/insp-v5/` (`e2e.py`, `extra.py`, `plants.py` and the `.log` of each); that directory does not survive a reboot.

## Blocking findings

None.

## Non-blocking findings

1. **The merge of `cc/v4` into this branch gives two entries B-106 and two B-107, and git reports no conflict in `BREAKS.md`.** I ran `git merge-tree` of `cad10849` and `feaac24e`: 13 files conflict, `BREAKS.md` is not one of them, and its merged text has the headings B-105, B-106, B-107, B-106, B-107. The mapping is under "Break numbers" below.
2. **No test has a stop behind the first 2,048 records** (`check_stream_allows`, `src/run/change.rs`). The function reads the stream in blocks of 2,048 records. A program that gives up after the first block (plant P04) refuses every change of a real year and passes `change.rs` and `proof-core change::`. The code is right: changes at records 5,511 and 6,479 of `limits` work. Smallest change: one row in `a_stop_that_is_no_barrier_of_the_run_is_refused…` or a `check_inputs` over `limits` with stops 183 (accepted) and 215 (refused).
3. **No test has a stop in a gap of the epoch ids** (`RUN-218`, `SWITCH-010`). `Options::stop_at_epoch` elsewhere means "the first committed epoch not below this one". A program that reads the stop that way (plant P05, `>=` for `==`) stays green, although the line says the stop must *be* the `sequence_id` of an accepted CHECKPOINT. The code is right. Smallest change: remove one CHECKPOINT, say 7, from the stream in that test and ask for 7.
   Related: accepting a CHECKPOINT whose epoch does not rise (P02) turns only the kill-run unit tests red, none of the tests that cite `RUN-218` or `SWITCH-010`. A CHECKPOINT with an id lower than the last accepted one belongs in `with_refused_checkpoints`. Its doc comment already claims "three more CHECKPOINTs … which the host refuses"; it inserts one.
4. **The test cited for `SWITCH-008` never begins a second part.** See "Lines to reopen".
5. **A first part's comparison of its files with what it wrote is untested and has no line.** `first_part` in `src/proof/run_cmd.rs` calls `vouch`. Without the call (P19) all 259 tests of `proof-core` stay green. `PROOF-988` and `992` speak of the digest and `export.bin`, which a part does not have; `PROOF-989` leaves out lives with `--stop-at-epoch`. Either a line and a test, or a sentence in the design that this is extra.
6. **`card-year life --raw` at a stop already reached does not do what `PROOF-1248` says.** It exits 64 (`NC-E-USAGE: --stop-at-epoch 183 is not after the restored epoch 183`) and adds to `epochs.tsv`. The design says `--raw` is `assemble` and nothing else, so the text is at fault: the line should say "without `--raw`". Internal command; no committed state changes.
7. **`run` can leave a new stream behind a refused change.** On a directory without a manifest, a stop that the stream does not allow is found only after the stream is generated (read, not run). That is not against `PROOF-1247`, which speaks of files of the run, but the comment at `check_partitions` ("so that no stream is made for it") holds for the version alone.
8. **For the proof lanes:** the kill plan `commit:E:after` does not land in a first part that stops at `E`: the life ends in order with exit 0, because no call follows the commit. Calls 0 to 10 of that commit do land, and 9 and 10 leave a run that already stands at `E`.
9. **`FOR-INSPECTOR.md` says the five tests "take 6 now".** All five had a 6 already. Three lost their row 5, and two keep a 5 with another expectation. The result is right (below).

## 1. The code

I read the whole diff of `src/`. `git diff e667a48b cad10849 -- crates conformance zoo gym/fraud-velocity Cargo.lock` is empty.

- **The change** is made as the text says. Version 4 is admitted on a manifest of version 5 and in no other pair. The stop must be a CHECKPOINT that the host accepts; a record with status `0x01` and kind 6 before it refuses the change; `unchecked_change` lifts two refusals and nothing else. `RUN_TAG` and all other constants stay. A stop that lies behind is refused by the restore check, at the stop itself nothing is done, and a life told nothing applies the manifest's version.
- **Order of the refusals** agrees with the table in `engine-design.md` §5.4.
- **Partitions:** judged by the version applied, before a lock where a manifest exists or a stream is to be made. What `check_inputs` refuses other than the partition is left to the call under the lock.
- **Attestation:** the `applied` line comes from the constants that the settlement was built with, not from the request.
- **Versions 1 to 4:** the released behaviour is the same except for what lines 004, 582, 1194 and 1195 ask: the default directory name of versions 3 and 4, the line `rules`, and the names `EXPIRED` and `AFTER_END`. Measured: `slice`, `payments`, `fees` and `expiry`, run by a binary of `e667a48b` and by one of `cad10849`, give equal `export.bin`, `egress.bin`, `dlq.bin` and digest.

## 2. The end-to-end run at `cad10849` (release binary)

| Set | Version | Records, barriers | Digest | Oracle (`compare --epochs all`) |
|---|---|---|---|---|
| slice | 1 | 81,955, 32 | `fd486ba3…` | equal at 32 and over both sinks |
| payments | 2 | 5,216, 67 | `9d2750f6…` | equal at 67 and over both sinks |
| fees | 3 | 7,301, 366 | `07d6462a…` | equal at 366 and over both sinks |
| expiry | 4 | 6,924, 71 | `1ee4b27c…` | equal at 71 and over both sinks |
| limits | 5 | 11,034, 367 | `a06ff7accc787fac5dc5588ce4ff7da3c2bd6a3d74e33bcce27133aecae73142` | equal at 367 and over both sinks |

`limits` changed from 4 to 5 at epochs 1, 183 and 214 (the last offered barrier; the first limit is record 6,479): each time the digest `a06ff7ac…`, equal `export.bin`, `egress.bin` and `dlq.bin`, and equal to the oracle at all 367 barriers. Epoch 215: exit 64, `CARD-E-VERSION`, naming record 6,479. `--kill-seed 3` and `4`: the same digest.

## 3. Killed and resumed parts across the change

All equal to the uninterrupted run, in table, egress, dead letters and digest:

- 27 pairs of kills, 9 for each change at 1, 183 and 214, in drawn partitions and batch sizes (`random.Random(20261231)`): the first part at a commit, a pull, a TICK or a restore; the second in its restore, right behind the change, in its first commit, and after the limits began. Three of the 27 first kills did not land (finding 8). 15 of the 27 were also compared with the oracle at all 367 barriers.
- The commit of epoch 183, killed after each of its calls 0 to 10.
- 13 kills of the second part between epochs 220 and 364; in each the image resumed from holds `cycle_requests` above 0 for 3 to 5 accounts.
- A first part killed at epoch 150 and resumed at once under version 5.
- 20 other worlds (`--seed` 1 to 20, 71 barriers, 12 accounts; every fourth with `clearing_after_expiry:2`), a drawn offered barrier each, up to 8 SIGKILLs at drawn moments: 2 to 8 landed. Each compared with the oracle at all 71 barriers, changed and not.

After a kill in or right behind the restore of the second part, `sp.a` and `sp.b` were byte for byte as the first part left them (9 cases). This is what `SWITCH-008` says, and no test in the repository shows it. These runs support `SWITCH-007` too; the line stays `[ ]` until a test does the same.

## 4. Plants

Each changes a place or a condition that none of the author's 33 changes; the nearest are P01 (J04 lets every refused CHECKPOINT pass, P01 only those behind the end), P09 and P16 (the reverse of J07). 14 of the 24 lie in `change.rs`, `start.rs` and `check_partitions`, P24 is a fifteenth. `card-year` was rebuilt and put in place for each. **Red with the plant: 21 of 24. Survivors: P04, P05, P19.** The control without a plant is green over all these tests (873 passed, with the whole of `proof-core`, `proof-schedule` and `lib proof::`).

| Plant | Line | What | Test that is red | With plant | Without |
|---|---|---|---|---|---|
| P01 | RUN-218 | a stop behind END_OF_STREAM is a barrier | `change: a_stop_that_is_no_barrier_…` | red | green |
| P02 | RUN-218 | a CHECKPOINT whose epoch does not rise is accepted | `lib: proof::parent::tests::…` (4), none in `change` | red | green |
| P03 | RUN-219 | a poison record of kind 6 counts as a limit | `change: a_stop_behind_a_record_of_kind_6_…` | red | green |
| P04 | RUN-218 | only the first 2,048 records are searched | none | **green** | green |
| P05 | RUN-218, SWITCH-010 | a stop in a gap of the epoch ids passes | none | **green** | green |
| P06 | RUN-223 | `stands_at_stop` takes no lock | `change: stands_at_stop_gives_the_error_…` and one more | red | green |
| P07 | RUN-223, 045 | kinds of the written files not judged | `change: stands_at_stop_gives_the_error_…`, `of_several_faults_…` | red | green |
| P08 | RUN-222 | `stands_at_stop` reads the older image | `change: stands_at_stop_answers_yes_…` and two of `proof-core` | red | green |
| P09 | RUN-223 | `stands_at_stop` skips the refusals of an unchecked change | `change: stands_at_stop_gives_the_error_…` | red | green |
| P10 | RUN-223 | a missing sink is not found | the same | red | green |
| P11 | PROOF-530 | partition judged by the world's own version | `proof-core: a_version_or_a_stop_that_the_engine_refuses_…` | red | green |
| P12 | PROOF-711 | plans judged by version 4 | `proof-core: a_partition_is_judged_by_the_version_…` | red | green |
| P13 | PROOF-530 | a misfit found only behind the lock | the same | red | green |
| P14 | `check_partitions` | a version alone not judged before the stream is made | `proof-core: a_version_or_a_stop_that_the_engine_refuses_…` | red | green |
| P15 | RUN-211 | a first part takes `HOLD_DAYS` 7 | `change: a_process_told_to_apply_version_4_…` and others | red | green |
| P16 | RUN-212, 214 | four operators beside a settlement of version 4 | `change: the_assembled_chain_…` and two more | red | green |
| P17 | PROOF-1251 | the applied line stands before its life | `proof-core: an_applied_line_…` and others | red | green |
| P18 | PROOF-1249 | the line `rules` gives the version applied | `proof-core: a_year_that_changes_its_rules_…` | red | green |
| P19 | none | a first part does not compare its files | none (259 of `proof-core`) | **green** | green |
| P20 | PROOF-1250 | `--unchecked-change` dropped without a stop | `proof-core: the_flags_of_a_change_…`, `unchecked_change_lets_…` | red | green |
| P21 | RUN-045 | what the stream allows is judged before its hash | `change: of_several_faults_…` | red | green |
| P22 | PROOF-1253 | two partitions of four change places | `proof-schedule: from_version_5_on_the_fifth_draw_…` | red | green |
| P23 | PROOF-1249 | a first part leaves `export.bin` | `proof-core: a_year_that_changes_its_rules_…` | red | green |
| P24 | RUN-211 | a run of version 5 with a stop applies 4 when told nothing | `change: a_process_told_to_apply_version_4_…` | red | green |

## 5. Lines marked `[x]`

By script: 73 lines went from `[ ]` to `[x]`; three more (`PROOF-530`, `540`, `711`) changed their text and stay `[x]`. I read the tests of 19:

- **Pinned** (the test fails without the behaviour, and I found no second faithful reading that passes): `SWITCH-001`, `002`, `005`, `037`, `038`; `RUN-037`, `213`, `222`, `225`; `PROOF-004`, `597`, `646`, `1239`, `1241`, `1248` (but see finding 6), `1253`, `1314`.
- **Pinned in part:** `SWITCH-010` (with `RUN-218`): unknown ids, a damaged CHECKPOINT and those behind the end are tested; the reading "first epoch not below" passes (finding 3).
- **Not shown:** `SWITCH-008`.

## Lines to reopen

- **`NC-GYM-CARD-RULES-SWITCH-008`.** The cited test, `a_first_part_tags_its_image_…` in `tests/change.rs`, calls `start` with a stop at the barrier the run already stands at. That call is refused at step 9, before a pipeline is assembled, so no second part begins and nothing such a part does could turn the test red. The behaviour itself holds (section 3). Smallest change: kill a second part at `restore:E:after` and compare both image files; or set the line to `[ ]` until the kill lane does it.

No other. `SWITCH-010` and `RUN-218` may stay `[x]` if the rows of findings 2 and 3 are added soon.

## 6. The five repaired tests

All five are right, and none tests nothing now.

- `run::inputs::tests::a_manifest_of_another_rules_version_is_refused`: 0, 6 and `u32::MAX`, message "1 to 5".
- `run-start`, `a_manifest_of_another_rules_version_or_with_a_wrong_derived_line_is_refused`: row 5 gone, 0 and 6 stay.
- `versions::a_command_removes_nothing_…`: 4, 5 and 6; 5 is now refused by the reader for its missing lines, 6 passes the reader and is refused for its version, which is the case the test is for.
- `versions::every_command_names_the_unknown_version_…`: 0, 6 and `u32::MAX`.
- `pipeline::a_manifest_that_is_refused_…`: row 5 expects `CARD-E-MANIFEST` alone. Still a real row: it shows that a bad manifest, not the partition, is blamed. 0 and 6 keep the version in the message.

## 7. Break numbers

| Number | Here (`cad10849`) | On `cc/v4` (`feaac24e`) |
|---|---|---|
| B-105 | `run --fresh` and `compare` removed files and then refused a manifest of rules version 4 | Five suites could be left out of `cargo test` and the test that looks for this would pass |
| B-106 | `card-year run` blames the partition for a manifest of a rules version it does not know | Under another name `attack errors` could still build its pipeline without `assemble` |
| B-107 | `card-year check` reports violations over a correct run of rules versions 3, 4 and 5 | `run --fresh` and `compare` removed files and then refused a manifest of rules version 4 |

B-100 to B-104 have the same headings on both. This branch's B-105 and `cc/v4`'s B-107 are one break; `cc/v4`'s entry has one sentence more in its Guard and should be kept. With `cc/v4`'s numbers kept, this branch's B-106 becomes **B-108**, its B-107 becomes **B-109**, and **the next free number is B-110**. To change with them: `README.md` lines 159 and 181, both naming B-107. I found no other reference in the tree of either branch outside `BREAKS.md`. The commit message of `a84e3385` keeps the old number.

**This branch's B-107 is rightly recorded.** It reproduces at `cad10849` with the named sets and their default seed: `check` reports 542 violations over `fees` (476 V3, 48 V2, 18 V4), 80 over `expiry` and 286 over `limits` (253 V3, 24 V2, 7 V4, 2 V18), exit 1 each, over runs that the oracle accepts at every barrier. **It is open at this head.** The `check` of `cc/v4` finds nothing over the same `fees` and `expiry` directories (366 and 71 epochs, exit 0) and refuses the manifest of version 5. So after the merge the entry should narrow to version 5, unless the checker is taught VL1 to VL5 in the same step.

## 8. The gate

- Both summaries name `cad1084995f333040804a66f9d96189bc93b437f` and 0 changed files.
- Legs 1 to 4 ended 30 December 21:43:32, four seconds before the suspend of 21:43:36. They count.
- Leg 5 of `gate/` spans that suspend (to 31 December 11:15:08). Legs 5 to 9 of `gate-rerun5/` ran 31 December 13:30:36 to 13:48:12; no suspend since 11:15:08. They count.
- The base leg (30 December 17:14:50 to 17:53:58) spans none.
- **Test names, by script.** The card-year leg has 3,226 results: 3,209 ok, 17 ignored. Every `#[test]` function in the source at `cad10849` (3,047 found) is in the log. Against the base leg 5 names are gone, all renamed, and 55 are new. No test is newly ignored. The first gate's leg has the same names.

## Not verified

- I ran no leg of the gate again; for the full suites I rely on the summaries, whose names and times I checked. My own control ran 873 tests of `nc-gym-card`.
- The author's 33 plants were not run again; I read their code, their log and the results.
- The author's 500 lines for versions 1 to 4 were not repeated; I compared four whole sets with the base binary instead.
- `attack mutants` and every other attack suite; a changed year under them.
- 54 of the 73 newly marked lines, and the open lines below `PROOF-1190`.
- The runs N1 to N5 and T3 of the design's comparison; no changed run at a barrier that is not clean, beyond reading its test.
- That the format test of `BREAKS.md` catches the doubled numbers of finding 1.
- Finding 7 and the behaviour of the unplanted code at a gap in the epoch ids are from reading alone.
- Memory, time and the cost of the second look at the manifest.
