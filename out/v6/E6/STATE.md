# Lane E6: state (2 January, 02:45)

Branch `cc/v6-pipe` in `~/projects/nanocrick-v6-pipe`, start head `a3964d8f`, head `c0b893b8`. **W6: build on `454f5b86`.**

- `5e5b4d27` of `cc/v6-world` is merged (`a40e06d8`). RUN-228 is built (`95d76c2e`, red first: `target/e6/red2.log`); RUN-232
  to 234 are held through manifests. No source line has changed since `95d76c2e`, only tests.
- Digests of versions 1 to 5 at `9d95f294`: ALL-SAME (`target/e6/digests-2.log`, 11 rows and a kill, machine alone).
- Waiting in the slot queue: the green run after RUN-228 (`green2.log`), `settle` with every run held at 6 (`set6.log`).
- Plants: `plants.py` (new lines, all red), `plants6.py` (older lines, acting at 6 alone; pieces 3 to 5 of `p6`, then `p6b`,
  `p6c`), `plants7.py` (record layer and manifest; `p8`, `p8b`). Fed by `target/e6/drive2.sh`, `drive3.sh`, `drive4.sh`.
  All under `cy-scratch/e6.V0PS`.
- Then: `marks.py WORKTREE SCRATCH > MARKS.txt`, tests for what is still open, and the whole leg at the last head
  (`target/e6/leg.sh`, in the clone `cy-scratch/e6.V0PS/leg`, machine alone; names against `target/e6/names0.txt`).
- The leg at `453f562b`: 3,973 passed, 1 failed (four places of `mutants.txt`, put back in `9ed09f5d`), 20 ignored.
- RULES-SETTLE-009, 057 and 058 end below version 6: nothing to show here.
- No break, no money question so far.
- Disk: finished plants and the targets of finished clones are removed (22 GB to 5.8 GB); their logs are in `logs/`. Kept:
  `leg/target` (2.7 GB) for the leg at the last head, and the plants still queued, each removed by its script after its run.
  `marks.py` takes `logs/` as its second argument once the last logs are copied there.
  C: had 44 GB free at 02:45, unchanged by this: the VHDX does not shrink by itself.
