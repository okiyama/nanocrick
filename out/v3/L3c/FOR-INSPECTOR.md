# For the inspector: lane L3c, the world at rules version 3

Worktree `/home/julian/Projects/nanocrick-v3-world`, branch `cc/v3-world`, base `17de83e3`, head `76515547`.
Commits, oldest first:

| commit | content |
|---|---|
| `191bf486` | failing tests of B-104, entry B-104 as open |
| `18786f6e` | failing tests of the world at version 3 |
| `56785b9d` | parameters and manifest know version 3; this repairs B-104 |
| `8c31d2b1` | entry B-104 set to fixed |
| `404dd4c1` | merge of `cc/v3` at `01bd6217` (documents only) |
| `38db6fe9` | generator, checker, mutate, edited manifests, the set `fees` and its pin; four test corrections, see below |
| `76515547` | 98 markers of `world-specs.md` set to `[x]`; none is left at `[ ]` |

## Where the claims are

- Code: `gym/card-year/src/world/` (`params.rs`, `manifest.rs`, `generate.rs`, `model.rs`, `check.rs`, `edited.rs`,
  `mutate/targets.rs`, `request.rs`). `Rules::version_of_kinds()` is the one new idea: 2 where the rules have payments,
  else 1. It is what the world hands to `wire::classify` and `RecordKind::from_code`, which know payments at 2 only.
- New tests: `tests/world-params/fees.rs`, `tests/world-gen/fees.rs`, the end of `tests/world-mutate.rs`,
  `src/world/model_tests.rs`. Pin of `fees`: `FEES_STREAM` in `tests/world-gen/fees.rs`.
- Older version 2 tests are run at version 3 too by three harnesses: `hear` (`src/world/pay_tests.rs`), `check_bytes`
  (`tests/world-check.rs`), `mutated` (`src/world/mutate/tests.rs`). Many markers rest on these.
- Logs here: `red-A-b104.log`, `red-B-version-3.log`, `b104-at-b5b6ad75.log`, `plants.log`, `leg-comparison.txt`.
  In the worktree: `target/l3c-green1.log`, `target/l3c-green2.log`, `target/l3c-leg.log`.

## Facts that a reader should have before trusting the logs

- The first run with the code (`l3c-green1.log`) had 4 red tests. One was the missing pin. Three were wrong
  expectations of mine, corrected in the tests, not in the code:
  - `model_tests.rs`: a first fee of 0 leaves the second missed due test with a first fee again, by rules-design 6.6;
  - `world-gen/fees.rs`: for the same reason the amounts (0, 2,900) give the stream of (0, 0);
  - `mutate/tests.rs`: the expected code of `unknown_kind` was still 5, not 6, at version 3.
  The failing-tests commit `18786f6e` already holds the corrected expectations; `red-B-version-3.log` was made with the
  uncorrected ones. `red-C-corrected-tests.log` shows the three corrected tests at `18786f6e`.
- The pin was taken from the generator's own output. What supports it is the second telling of the same test: the file is
  compared with an independently written expected stream under the oracle's answers.
- In `plants.log`, `every_command_over_a_directory_...` started the binary of plant 10 for every plant. It counts for none
  of plants 1 to 9 there. The end of the log has that test again for plants 2 and 10, each with its own binary.
- While preparing that rerun my script wrote two plants into the worktree by mistake. They were removed with
  `git checkout` before the whole leg started. `target/l3c-leg.log` begins with the head; the `git status` run right
  after it printed nothing.

## What to attack

1. Each `[x]` whose only support at version 3 is one of the three harnesses: can the harness pass without the clause holding?
2. `version_of_kinds()` once lane L3b makes `wire` know payments at version 3: still right, or a second truth?
3. The fee floor: the offsets of the statement slot in `cut_statements` are written by hand from rules-design 4.5.
4. Whether a complete version 3 manifest should run at all before the engine follows version 3 (next section).
5. Refusals: any text with `rules_version = 3` that is accepted and does not come back byte for byte.

## Known state between the lanes

A complete version 3 manifest is now read, so `card-year run` accepts it while the engine still settles without version 3.
On the set `fees`: `run` exits 1 (460 dead letters where 0 are required), `compare` exits 1, but `check` exits 0 with
0 violations and `report summary` exits 0. Seen in `target/l3c-green1.log`, section "fees through the commands".

## Commands

```
export PATH="$HOME/.cargo/bin:$PATH" CARGO_BUILD_JOBS=6
cargo test -p nc-gym-card -p nc-gym-card-oracle --no-run
flock /home/julian/Projects/machine.lock cargo test -p nc-gym-card --test world-gen fees -- --show-output
flock /home/julian/Projects/machine.lock cargo test -p nc-gym-card --lib world::
flock /home/julian/Projects/machine.lock cargo test -p nc-gym-card --test world-params --test world-gen --test world-check --test world-mutate
flock /home/julian/Projects/machine.lock ./b104.sh <card-year binary> <new directory>
python3 compare.py ../L1/card-year-leg.log /home/julian/Projects/nanocrick-v3-world/target/l3c-leg.log
git diff 17de83e3 HEAD -- gym/card-year/fixtures     # empty
```

`plants.py N` writes plant N into the worktree named at its top. Change that path to a copy first.
