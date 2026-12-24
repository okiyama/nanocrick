Lines (15 new: 890-899, 1105-1109; 5 reworded: 156, 157, 781, 830 and 155): 20 as written / 0 differ / 0 not found. BLOCKING 1, NON-BLOCKING 3, FORK 1. Shown 1, suspected 0.

# Inspection C (code): `cc/m-barriers-v2` at `7151a55`

Ids are `NC-GYM-CARD-PROOF-n`. Scratch copy: `~/projects/card-year-run/scratch/code-barriers-v2`.

## BLOCKING

**C1. A life that always runs in the partition `3` and names the one it was told still passes the suite and the lane's tests (shown). 1108, 1109; T2 of inspection B is half closed.**
- Where: `proof/life.rs`, `CardYear::run_directory`. `options()` prints the line; the next statement passes `&options` on. Nothing compares the two. All numbered lives of the suite take this path (`life_args` sets neither `raw` nor `stop_at_epoch`).
- Plant (copy in `mut/`): between the two statements, `let options = Options { topology: Default::default(), ..options };`.
- Result: 23 `--lib` tests and 5 tests of `proof-barriers` selected by the filters `topology one_stage recovery_that life:: names_the` all pass, among them every 1108 and 1109 test selected (log `my/mut-default.log`). I did not run the other tests against the plant. The case `P2-epoch25-from24-call5-whole-restore3-partition2,1` passes too, with "each life ran in the partition of its case: failed in 0".
- Why the tests miss it: `the_topology_line_of_the_options_is_the_topology_that_start_gives_the_engine` calls `start` itself and never `CardYear`. The stand-in binary changes the arguments, so its line changes with them.
- **The shipped code is right.** Most threads seen in a numbered finishing life over P2 (`my/one/threads.sh`), for `3` / `2,1` / `1,2` / `1,1,1`: shipped 2 / 3 / 3 / 4, plant 2 / 2 / 2 / 2.
- Smallest fix: a test that `CardYear::run_directory` runs in what it names. `run_cmd::run_directory` already returns `Finished.outcome.topology`, the witnessed one, and `life.rs` drops it with `.end`. Compare it there with the printed options and fail the life when they differ; every finishing life of the suite is then held to it.

## NON-BLOCKING

- **C2. The floors are a weak backstop.** See below.
- **C3. The number of restore calls is learned on `short` and assumed for the other streams** (`parts.rs`, `demands`, `restores`). If a restore of P2 made more calls, 1105 would pass without the extra ones. It holds today: I measured 17 calls over the attacked image of `short`, P2, P21, `calendar`, `payments` and `hostile-payments`. Fix: take `calls` from a kill past the end of P2's and P21's own restore.
- **C4.** `topology_of` is held to the partition only; a life with another batch size or ring capacity than the plan passes. 1108 asks for no more, and §5.6 says the defaults are used everywhere.

## FORK

- **C5. 898, "whole kills at a commit call".** (a) Kills at a call of the commit; (b) also the one kill per attack past its last call. The code takes (b): `groups` counts every chain without a cut as a whole kill, so each attack prints one more than the commit has calls. The kill did land, in the phase `after`, and `check_landed` demands that.

## The floors: can they still fail?

Yes, but only for a loss of more than half of a group. A partition has a floor of 81 at `fast`, and the lane's 162 cases come from four epochs, so losing one epoch leaves the floor silent. The exact checks catch smaller losses: `attacks_missed` (epoch, start, partition, stream), `commit_calls_missed` (call, cut), `demands` (restore call, recovery from the image). They are computed apart from the plan. The model test proves that one case below the floor fails for each group. What neither sees: a shorter `write_at` series in a commit from the cache, since `misshapen` folds repeated writes.
The floors came from the run they judge, so they show no more than that a later run did not shrink by half.

## The two blocking findings of inspection B

- **T1: closed.** `left` falls only for cases of the group, and `assert_eq!` replaced the `if`. All 67 tests of `--lib proof::barriers` pass in my copy.
- **T2: link 2 closed** (missing, wrong and doubled lines; stand-in binaries). **Link 1 open:** C1.

## The four places named in the dispatch

- *Life in another topology:* C1. Not so in the shipped code.
- *Kill at a step not reached:* none found. `check_landed` holds phase, epoch and ordinal to the plan; a restore kill in the phase `after` fails the case (I ran six with `restore99`: all failed by that name). A torn write that lands past the commit would count as landed, but its cut is then missing and `commit_calls_missed` fails.
- *Version-2 commit without a payment field:* none found by reading. Situations are read from the slots of the images, the epochs are pinned by a test, and 893 asks for a recovery from the image itself.
- *Expected state from the attacked run:* no. The reference is a separate uninterrupted run in its own directory; only the ingress is hard-linked, and no life writes it. It is the same binary, as §5.6 says.

## Not checked

The `fast` claim I reproduced (`my/fast.log`): passed, 1,337 cases, 700 of version 2, 162 in each other partition; 544 commit kills, 790 torn writes and 1,337 restore kills planned and landed.

Not run: the case counts at `release` and their landing; `long`; the plant against the whole suite; whether a merge that loses a stage's dirty pages fails P21.
