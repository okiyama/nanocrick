# What the card-year line needs when `main` with the B-072 repair is merged into it

Notes only; nothing on the card-year line was changed. Lines are of `cc/card-year` at `0a9ee75`, read and verified on
28 December 2026. `PD` = `docs/intent/gym/card-year/proof/proof-design.md`, `PS` = `.../proof/proof-specs.md`, `G` =
`gym/card-year/`.

**How this was found.** A real merge in a clone in the scratchpad: `0a9ee75` + `main` `36f6caf` + `cc/first-commit`
`fbea62d` (the later head `5606978` adds one line of `crates/nanocrick-dst/RESULTS.md`). Built and run there. Logs:
`trial-merge/` beside this file. What was only read is said to be.

## The ruling this follows

Ruling (a): the engine relies on a later directory sync to cover a failed one. The card year keeps its stricter loss
model, in which a failed directory sync forgets the names for good, and keeps its third case. It describes that case as
the accepted limit of the engine's decision and does not call B-072 plainly fixed. **Do not loosen the model**
(`G src/proof/errors/files.rs:514-524`, `sync_dir`; test `G tests/proof-errors/files.rs:261`; `PROOF-940`): B-095 rests
on the same rule.

## 1. The merge itself

One text conflict, in `PD` *Decisions & Alternatives*: the line added nine rows on the allocation test, the lane one
row, "**The first commit after a restart**". Keep all ten. Everything else merges by itself, and builds.

## 2. The three cases, seen on both engines

`card-year attack errors --case hostile-short:unsynced-image:<way>`, release build:

| Way | Line today, old engine | Merged, nothing changed | Merged, with `losing_commits` corrected (section 4) |
|---|---|---|---|
| `failed-sync` | passes, `shows B-072` | CASE1 | `does not show B-072`: no cut loses anything |
| `kill` | passes, `shows B-072` | CASE2 | `does not show B-072`: no cut loses anything |
| `failed-directory-sync` | passes, `shows B-072` | CASE3 | **passes**, `shows B-072`: the loss after exactly two calls, the first `sync_data` and the header write of the **third** commit, none in the first |

So two ways are repaired and the third remains, smaller: the first commit after the restart no longer loses, the third
still does. Why: that commit replaces the nameless image's partner and its directory sync succeeds, but in this model a
later sync does not bring the forgotten name back; the second commit goes into the file without a name, and the third
overwrites the only named image.

## 3. What goes red

TESTS_RED

## 4. What must change

In the order of LID: design, requirement lines, tests, code, then the reports.

**Design, `PD`**

| Where | Change |
|---|---|
| §6.6, `:738` | The paragraph "A known break: an unsynced image is trusted (B-072)" says the first commit overwrites the other image in place. Rewrite from current intent: the first commit after a restart replaces its target (state LLD §5 step 2), so an image whose header is not durable no longer costs the other one. What remains is a name whose directory sync failed |
| §6.6, table `:740-744` | Keep the three rows. Add what each has to show: the first two that **nothing is lost at any cut**, the third the loss |
| §6.6, `:746` | "A case passes only while exactly this happens" holds for the third case only, and there for the third commit only ("the second run's first commit" goes, "also of its third commit" becomes "of its third commit"). The first two pass when the restart after every cut finishes with the right outputs |
| §6.6, `:748` | The two texts. Suggested: the first two print `survives, as B-072 of BREAKS.md is repaired there`, the third `shows the accepted limit of B-072 of BREAKS.md`; a third case that loses nothing says so and is red, because the engine then covers more than its decision says |
| §6.6, `:750` | "Syncing the restored image repairs the case of the kill only ... repairs all three": reword as the reason why two image writes per restart would close the third |
| §6.6, new sentence | The two models differ on purpose. The state LLD §5.1 *assumes* that a later directory sync covers a failed one and names the file systems; this suite does not grant that, so the case shows what the assumption is worth. Point to `core/state/decisions/first-commit-after-restore.md`, *Limits* |
| §6.6, `:770`, row `loses-both-images` of *The suite must be able to fail* | The defective subjects change with the cases. If the first two cases get an assertion of their own (recommended: `survives-the-cut`), it needs a row: the test `the_design_names_a_defective_subject_for_every_assertion` compares the rows with `ASSERTIONS` |
| `:323` (table of the suites); §13.1, `:1256`; §13.2, `:1328`; *Decisions*, `:1461` | `:1256` "a power cut during it can lose both images": only after a failed directory sync. `:1328`: no longer plainly **False**; true for a failed closing sync and a kill, false for a failed directory sync, by the engine's stated assumption. `:1461`: two cases require survival, one the loss |
| §16, request 4, `:1566` | Granted for the header, by the replacement; declined for the name, as the accepted limit. Remove the request or reduce it to the name |

**Requirement lines, `PS`** (all four are `[ ]` today)

| Line | Change |
|---|---|
| `PROOF-954` (`:849`), `PROOF-1111` (`:850`) | The runs stay as they are. "the table of B-072" may stay as the name of the table |
| `PROOF-1118` (`:851`) | Split: the cases `failed-sync` and `kill` pass only if the second run resumes from the epoch of the table and the restart after **every** cut finishes with the outputs of a run without errors. The case `failed-directory-sync` passes only if the loss follows exactly the first `sync_data` and the header write of the second run's **third** commit. Give the second half a new number, since the line would otherwise state two outcomes |
| `PROOF-1119` (`:852`) | The printed texts, as in `PD` `:748` |
| `PROOF-407` (`:958`) | Stays: the entry "an unsynced image trusted at a restore" of class `engine` still exists |

**Code**

| Where | Change |
|---|---|
| `G src/proof/errors/unsynced.rs:47-53`, `losing_commits` | `FailedSync`, `Kill`: `&[]`; `FailedDirectorySync`: `&[2]`. Tried in the scratch clone: the third case then passes and the first two are judged `Repaired` |
| same file, `:84-101`, `run_unsynced` | The verdict that passes: `Repaired` where `losing_commits` is empty, `KnownBreak` for the third. The texts. The module comment `:2` and the comments `:82`, `:106` |
| `G src/proof/errors/judge.rs:33-37` | With a new assertion: its constant, and `ASSERTIONS: [&str; 16]` |
| `G src/proof/scale.rs:144` | The floor of `loses-both-images` is `[3, 3, 3]`. With a new assertion it becomes `[1, 1, 1]`, and the new one gets `[2, 2, 2]`; otherwise the suite is red for its floor |
| `G src/proof/scale.rs:128` | The comment names 2,582 and 10,056 cases. A replacement makes nine storage calls where the rewrite made eleven, so the plan is smaller. NEWCOUNTS |
| `G src/proof/errors.rs:5`, `:207` | Comments: "the two ways into B-072", "the cases of B-072" |

**Tests** are in section 3, last column.

**`G BREAKS.md`, entry B-072 (`:1489-1512`)**

- *Status*: `open (two of its three ways are repaired in the engine; the third, a failed directory sync, is an accepted
  limit of the decision first-commit-after-restore.md)`. The format allows `fixed`, `mitigated`, `open` and
  `not reproduced`, each with a remark. By `PD` §12.1 `mitigated` means that the card year guards against an engine
  break, which it does not do here. Keeping `open` also keeps `G tests/proof-errors.rs:174` green.
- *Reproduce*: the third command stays, with its new text. The first two no longer reproduce the break at this
  revision: say at which revision they did (`0a9ee75`).
- *What happened*, *Root cause*: past tense for the two ways; for the third, the second and third commit as in section 2.
- *Fix*: the engine, `27c2523`, merged by the merge commit on `main`; state LLD §5 step 2, §5.1.
- *Guard*: `crates/nanocrick-core/tests/power_cut.rs` and `commit_form.rs`, by test name, and the two survival cases.
- The Status text today names a branch `cc/m-prop-first-commit` that is not the one merged.

**`G README.md`**

- `:3`: "one break in the engine, B-072, can lose every savepoint when the power fails": now only after a directory sync
  that failed, and only if a later one does not cover it.
- `:41`: "not a loss of power (B-072, B-095)" stays true. B-095 is untouched by this repair.
- `:107`, `:108`: `:108` "Three further cases pass only while the engine loses its savepoints": one does; two require
  survival. `:107`'s reason is still right.
- `:142`: the open break in words. `:173`: "in that model B-072 and B-095 are losses": in that model the rest of B-072.
- New for a user: a resumed run needs room for a third image; its first commit fails with `NC-E-IO` without it. An image
  of the year's table is what `ls -l` of `sp.a` shows.

**`G RESULTS.md`**: the recorded attack runs are of `e95ce48`, on the old engine. The rows stay as history. `errors`,
`kills`, `barriers`, `sim` and `power` plan other cases after the merge, so rows for the new revision are due before
anything quotes them.

## 5. Order that keeps the gate honest

1. Merge, resolve the one conflict, commit the merge **knowing it is red**, or do steps 2 to 4 inside the merge commit.
2. Design and lines of section 4, inspected.
3. Tests, seen to fail; then code.
4. `BREAKS.md`, `README.md`.
5. The gate, and `attack errors` at `fast` and `release` for the floors.
