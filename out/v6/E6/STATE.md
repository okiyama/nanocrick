# Lane E6: state (2 January, 11:25): at its end

Branch `cc/v6-pipe`, head `5c5e3846` (start `a3964d8f`, W6 `454f5b86`). No source line has changed since `95d76c2e`, only tests.

- Whole leg at the head, machine alone, clock back 0: 3,787 passed and 20 ignored, then `settle` in release 214 passed; none
  failed (`logs/leg-final.log`). All 3,293 test names that `names0.txt` lists for the package `nc-gym-card` are still there;
  it does not list the oracle's.
- Digests of versions 1 to 5 at the head: ALL-SAME (`logs/digests-final.log`). Their one change of output is the text of two
  refusals: FOR-INSPECTOR, item 13.
- The three literals: `6c6cdf6f`, alone; seen red for the stated reason (`logs/three.log`), then green (`logs/three-2.log`).
- `MARKS.txt`: 285 rows proved, 3 open: RULES-SETTLE-009, 057 and 058 end below version 6.
- The scratch clones and builds are removed; the logs cited here are in `logs/`.
- No break, no money question, no unclear line.

Plants: `plants.py` (new lines), `plants6.py` (older lines, acting at 6 alone), `plants7.py` (record layer, manifest, chain);
logs under `logs/`; `marks.py WORKTREE logs` prints `MARKS.txt`.
For C6 and G6: `src/proof/check.rs` and `src/world/check.rs` have to move to `LegPayload::reserved_is_zero_at(kind, version)`.
