# For the inspector, lane io-errors, branch `claude/io-errors`

Question: is the repair of B-092 (`ca94f8f`) complete? For the sinks yes, in the model. For `--fresh` a neighbouring break stays open.

## Commits after the merge `33a2b69`
- `eb186eb`: design and requirement line NC-GYM-CARD-ENGINE-RUN-194; two rows of `proof-design.md` §13.2.
- `58853de`: the first agent's draft of `tests/proof-errors/starts.rs`, untested as committed.
- `928b9a2`: that file finished. No program code changed in these three commits; `src/run/sinks.rs` is as `ca94f8f` left it.

Because the program already met the new line, no commit has these tests failing. The defective subjects below stand in for that.
No zero-context inspector has read `eb186eb` or the tests.

## Earlier finding
`m-io-errors-C.md`, non-blocking 1 (the second way to lose output): closed by `ca94f8f`; these tests extend the check.
Its findings 2 to 4 were not worked on. RUN-193 and RUN-194 are still marked `[ ]`.

## Assertions added, and what makes each fail
| Test in `starts.rs` | Defective subject |
|---|---|
| after any three starts that failed, were killed or lost power, created sinks survive a power cut | `missing_only`, with one and with three directory syncs: loses the sinks after one failed start |
| a run after a start whose directory sync failed survives a power cut after every call | `KeepsNames`, the engine over a storage that keeps the sinks' names: both sinks are gone after the last call |
| a run after a `--fresh` that synced the directory survives every cut | the same `--fresh` with a failed sync: restarts end in `NC-E-SINK-SHORT` |
| a `--fresh` whose directory sync failed lets a cut before the second commit bring back an old image | holds the open break; red once the break is repaired. No subject with a repair was built |

## Changed from the draft
The draft had the last test as an ignored one that would fail. It now runs and asserts the break: which cuts, which code, and that
another `--fresh` finishes.
