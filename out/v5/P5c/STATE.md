# Lane P5c (attack suites of rules version 5): state

Branch `cc/v5-suites`, worktree `/home/julian/projects/nanocrick-v5-suites`, from `0076ca87`, head `f316ee4d`. **Done, waiting for an inspector: `FOR-INSPECTOR.md` has the evidence.** All 16 lines are `[x]`, the 39 mutants are killed, the whole leg is green at the head (3,670 passed, 0 failed, 20 ignored). No break; B-112 and PROOF-688 to 691 are not used.

Left for the joining:

1. `docs.py ROOT readme` writes the paragraph of `README.md`, once the closing merge of version 4 (`cc/v5-m3`) is in.
2. `BREAKS.md`, *Surviving mutants*, still counts 90 entries; the list has 153. The whole list runs in C5.
3. The entry `M-LIMIT-CHAIN-OF-THE-MANIFEST`, see *A decision to look at* below.

Settled by measurement: `limits` stays in `matrix` at every scale (28 more cases at `fast`, seconds and not two minutes).

## What the code does not say by itself

- **Stages.** `card.edge, card.network, card.limit, card.issuer` are four at version 5, three below. Everything that named `[3]`, `[2,1]`, `[1,1,1]` outright had to learn the version: `matrix::cells`, `process_partitions`, `separate_topology`, `wrong_cell_count`, `kills::survivor_0_plans`, `kills::one_at_a_time`, and the harness of `tests/alloc.rs` (names and logs; its 48 cases stay at three). A partition of three over a stream of version 5 is refused by the engine. `wrong_cell_count` has its numbers written down on purpose: it guards `cells`.
- **Version of a stream in `kills`.** `rules_version(stream)` is the one place. P2, F0, L26 and Y1 are worked examples and no fixtures, so they are named there.
- **The first kill of `Y1-aimed`** is at a TICK in the middle of a day, 8 February 11:00, under the barrier of epoch 40. `plans_around` takes "the record before the CHECKPOINT" and cannot name it, so `limit_plans` looks for the two TICKs by their time in the records of the example. Survivors: 39, 40, 41, 42.
- **`wrong_at_the_end`** read its fields at version 4. With that, `wire::field` finds no `cycle_requests`, and `?` inside `filter_map` skips the value silently: the check would pass blindly. It takes the version of the stream now.
- **Batches.** The engine runs each operator of a stage over the whole batch before the next one. So `card.limit` does not see what `card.issuer` wrote for an earlier record of its batch. Three mutants need it (taken log entry, requests of the window, count in own memory) and so keep a `static` of their own, keyed by the hour. Everything settlement wrote at a TICK is safe to read, because a batch ends there.
- **Reading foreign bytes** in a mutant of `card.limit`: `slot.with_owned(u64::MAX)`. The LEDGER mutant writes through `slot.as_ptr()`, as many slots on as there are accounts, and is meant for the single-step test of §9.6, which calls the operator over a real table.
- **A limit of 0** is refused twice in `card.edge`, by the amount check and by the limit check; its mutant must span both.
- **Mutant words.** `REQUIRED` has two more, `card.limit` and `applied-version`. The second must not begin with `run-`: a test holds those words to an exact set.
- **A decision to look at.** Design §11.2 gives the last mutant (the chain is built for the manifest's version) to "the test on the assembled chain in §9.7", PROOF-1303 of lane P5d. That test was not there, so the entry names `change the_assembled_chain_has_three_operators_for_version_4_and_four_for_version_5` of `tests/change.rs`. When P5d is merged, point the entry, `ASSEMBLED_CHAIN` in `tests/proof-evidence/mutants.rs` and `limit_mutants.py` at theirs if theirs is better.
- The comment "The rows of the three tables" stood over `HOLD_MUTANTS` by mistake; it stands over `rows()` now.

## Scripts in this directory

`limit_mutants.py` (the one source of the 39: `entries` prints `mutants.txt`, `rows` the table of the test), `code.py ROOT` (the code over the commit of the tests; applied already), `docs.py`, `plants.py CLONE apply|run [NAME..]` (a clone with the code; its runner is `out/v4/L4b/plants4.py`), `turn-plants.sh 1|2`, `pre.py CLONE TARGET build|run [IDS]`, `red.sh`, `green1.sh`, `held.sh NAME LIMIT COMMAND` (lock, log, line in `logs/turn.txt` with head and suspends), `commit.sh` (message on stdin, `FILES=`).

**On the main PC** the paths in the scripts are those of this machine. `turn-main.sh mutants|plants|memory|leg` runs a turn under the machine lock (do not edit it while it runs: bash reads on in the changed file, which ended one turn with exit 2 after its work was done). `scratch-dir.txt` names the scratch directory with the clones `w` (code) and `p` (code and plants); their builds are deleted. `git clone` of the head, `plants.py CLONE apply` and `pre.py CLONE TARGET build` make them again. `held.sh`, `green1.sh`, `green2.sh`, `red.sh` and `turn-plants.sh` were used on the laptop and not run here. The logs of the laptop are in `logs/`, those of the main PC in `logs/main-pc/`.

Build before every run: `CARGO_BUILD_JOBS=4 cargo test --no-run -p nc-gym-card`.
