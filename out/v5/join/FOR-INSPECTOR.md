# For the inspector: the joining step of rules version 5

Branch `cc/v5-join` in `/home/julian/Projects/nanocrick-v5`, from `e667a48b` to `cad10849`, local only:

- `61b1de3f` the text of three requirement lines
- `3c94f941` the code and its tests
- `a84e3385` markers, README, B-107
- `cad10849` four more lines with their tests (`PROOF-004`, `582`, `585`, `1051`)

No change under `crates/` or `conformance/`.

## The merged head before any change

**Not green: 5 tests fail at `e667a48b`.** 44 targets, 3,154 passed, 5 failed, 17 ignored; release settle 208 passed. 30 December, 17:14:50 to 17:53:58, no suspend, load 34 to 38 (`leg0.log`, `leg0-settle.log`). It ran in a clone of that commit, not in the worktree, so that the worktree was free.

The five use 5 as the version that is not known. Since the world lane brought `Rules::V5`, it is known. The pipeline lane's page names all five in advance. The program is right; the tests take 6 now:

- `run::inputs::tests::a_manifest_of_another_rules_version_is_refused`
- `run-start`: `a_manifest_of_another_rules_version_or_with_a_wrong_derived_line_is_refused`
- `proof-core`: `versions::a_command_removes_nothing_before_it_refuses_a_manifest_that_gives_no_run_constants`
- `proof-core`: `versions::every_command_names_the_unknown_version_of_a_run_directory_whose_manifest_has_the_lines_of_version_2`
- `proof-core`: `pipeline::a_manifest_that_is_refused_is_refused_for_itself_whatever_partition_the_run_or_a_plan_has`

This leg came late: the lock queue was long, and the code of the join was written before its result was there.

## What was run

PENDING-RUNS

The machine was suspended on 30 December from 14:14:53 to 15:12:46. No test and no `card-year` run of mine was running then: all were waiting for the lock. So none had to be repeated for it.

## Claims to check

1. **A version 5 year runs end to end** (`e2e.sh`, `e2e.log`, release binary). `limits`: generated, well formed, run, and equal to the oracle at all 367 barriers and over both sinks; digest `a06ff7ac…`, the one the world lane recorded. `fees` (366 barriers) and `expiry` (71) likewise.
2. **A year that changes from 4 to 5** at epoch 1, 183 (July) and 214 (the last offered barrier): `compare --epochs all` finds no difference, and `export.bin`, `egress.bin` and `dlq.bin` are equal to those of the run without a change. Epoch 215 is refused with `CARD-E-VERSION`, exit 64. On a smaller stream `tests/change.rs` does the same at every offered barrier.
3. **Kill runs at version 5** (`--kill-seed 3` and `4`) end with the same digest.
4. **Versions 1 to 4 did not move.** `zz_same.rs` prints digests of streams, manifests, egress, dead letters and tables over 5 sets, 4 versions, 5 seeds and 3 mutations each, in two partitions: 500 lines, equal to `c73a4fde`. The head side is the program of `b1b9a122`, an unsquashed commit of mine; the only later change to program code moved `Settlement::constants()` to a block of its own.
5. **`?` is gone** from `run`, `report summary` and `report decisions` for response 5 and state 4.
6. **The four world gaps** (`WORLD-415`, `417`, `118`, `119`) have tests, and plants W1 to W4 for them. I45 and I46 are caught by tests that were already on the merged head.
7. **The oracle gaps** of `TODO.md` have tests: request numbers across 32,768, two bad parameters at version 5, `last_statement` at version 5, an epoch repeated after a `LIMIT_SET`. `vectors.json` still has no number above 32,768.

## Requirement lines whose text changed

- **`NC-GYM-CARD-PROOF-530`**
  - Before: If `Options::validate` refuses the options that the flags of `card-year run` give, then `card-year run` shall exit 64 before it creates a directory, generates a stream or takes a lock.
  - After: If `Options::validate` refuses the options that the flags of `card-year run` give, or their partition does not split the operators of the rules version that the run is to apply to the stream to be made, or to the stream in the directory where `check_inputs` finds nothing to refuse before the partition, then `card-year run` shall exit 64 before it creates a directory, generates a stream or takes a lock.
- **`NC-GYM-CARD-PROOF-711`**
  - Before: If `Options::validate` of the engine leaf refuses the topology of a `--kill-at` plan, then `card-year run` shall exit 64 before it creates a directory or starts a life.
  - After: If `Options::validate` of the engine leaf refuses the topology of a `--kill-at` plan, or its partition does not split the operators of the rules version of the stream to be made, or of the stream in the directory where `check_inputs` accepts that stream, then `card-year run` shall exit 64 before it creates a directory, takes a lock or starts a life.
- **`NC-GYM-CARD-PROOF-540`**
  - Before: … `card-year run` shall obtain the manifest by calling `check_inputs` with the options its flags give, before it reads …
  - After: … `card-year run` shall obtain the manifest, and with it the rules version by which it judges a partition before it takes a lock, by calling `check_inputs` with the options its flags give, before it reads …

The wording of 530 goes one step beyond the pipeline lane's proposal: it says the version the run "is to apply", because `--apply-rules 4` over a stream of version 5 needs a partition of three.

## Lines set to `[x]`

`mark.py` holds the list. 73 lines: `ENGINE-RUN-037`, `045`, `136`, `210` to `227`; `RULES-SWITCH-001` to `006`, `008` to `011`, `037` to `039`, `043`, `053`; `RULES-LIFE-003`; `RULES-WIRE-143`; `PROOF-004`, `206`, `575`, `577`, `582`, `585`, `597`, `646`, `666`, `1050`, `1051`, `1065`, `1191` to `1195`, `1205`, `1206`, `1237` to `1241`, `1243`, `1245` to `1253`, `1314`. `ENGINE-RUN-144` was `[x]` already and is true now. `PROOF-530`, `540` and `711` stay `[x]`.

## Lines left `[ ]`, and what is missing

- `PROOF-1196`, `1242`: the lines about statements are printed at version 2 only. The repair is on the unmerged branch `cc/v4-v3`.
- `RULES-WIRE-013`: the life record that `SWITCH-018` describes does not exist.
- `SWITCH-007`: needs a first part that is killed and resumed (kill lane).
- `PROOF-1274` to `1279`, `LIMIT-048` to `051`: the checker does not follow versions 3 to 5, see B-107.
- Open lines below `1190` that name version 2 or 3 or higher (`579`, `580`, `583`, `584`, `586` to `591`, `1052` to `1099`, `1170` to `1189` and others): reports, checker and attack suites of version 3. I read the list for lines this step made true and found the four of `cad10849`; I did not judge the others one by one, and some may hold already.
- `PROOF-1254` to `1273`, `1281` to `1313`, `1315` to `1317`, and the rest of `SWITCH-012` to `052`: the proof lanes. For `1303` a thread count with `apply_version` 4 is missing.

## Breaks entered

- **B-107**, open: `card-year check` reports violations over correct runs of versions 3, 4 and 5. It is a defect of the checker, not of the claim, and older than version 5: the checker asks whether the version *is* 2 where it means 2 or higher. The repair is not small, and one exists on `cc/v4-v3`, so I did not write a second. On 30 December at 15:30 no other local branch had a B-107.
- **B-106 is taken twice, not by me:** `cc/v3-attacks` ("Under another name `attack errors` could still build its pipeline without `assemble`") and `cc/v5-pipe`, now in `cc/v5` ("`card-year run` blames the partition for a manifest of a rules version it does not know"). Whoever merges the two has to renumber one.

## Plants

PENDING-PLANTS

## Decisions, for `DECISIONS-FOR-REVIEW.md`

1. A first part (`--apply-rules 4 --stop-at-epoch E`) is attested by an `applied` line in `epochs.tsv`, written together with the `life` line.
2. A whole run with `--apply-rules 4 --unchecked-change` prints the usual summary, with the manifest's version in its `rules` line, and is not held to the manifest's expected numbers. The other reading is to print the applied version.
3. `--unchecked-change` in a kill run is accepted and not passed on to the lives.
4. A partition of four over a manifest of an unknown version exits 65; at the base it was 64. `RUN-045` puts the manifest first.
5. The kill schedule's partitions at version 5 (`PROOF-1253`) and the default topology of the finishing and reference lives are done here, although kills belong to the proof lanes: without them `run --kill-seed` and `--kill-at` do not work at version 5.

## Not done, and not verified

- The engine part of the code was written minutes before its tests, against the order of the workflow. The only red run was a compile failure, since `apply_version` did not exist. The plants stand in for it.
- Items 181 and 191 of the backlog are not worked on here. `OPS-061` and `OPS-064` have tests in `tests/ops/limit.rs`; what the notes of the pipeline lane leave out I did not add. The provisional-text inspections were not traced point by point.
- PENDING-REST
