MERGE

Inspected: `claude/fix-life` at `f778f98` against `origin/cc/card-year`, 25 December 2026. Nothing blocking on the branch. Two conditions for the
coordinator: the merge note M1 (a conflict whose obvious resolution breaks kill runs), and the three `proof-sim` tests that had not ended by the hand-back.
The branch changes nothing under `crates/` or `conformance/`. Logs and plant patches: `inspect-logs/`.

## The two targets

The ordered cargo command waited 9 minutes for a slot and never got one, so it was withdrawn and the binaries already built were run directly
(built 12:09 UTC; the only tracked files newer than them are `src/proof/parent/tests.rs` and `tests/proof-kill.rs`, which neither binary contains).

| Target | Result |
|---|---|
| `proof-matrix` | **86 passed, 0 failed**, one process, start to end, 3,211 s (`proof_matrix-*.log`) |
| `proof-sim` | **Not finished.** Of 122: 117 passed, 0 failed, 2 ignored (scales release and long), **3 still running at 14:46 UTC** |

The `proof-sim` count is a union of three processes over the same binary, since a single one would not have ended in time: `proof_sim-*.log`,
`sim-tail.log`, `sim-light.log`. A second process over the end of `proof-matrix` was stopped once the first caught up; no result rests on it.

## Merge note

**M1. Merging after `fix-files` (`5e53c8f`) conflicts in `parent.rs` (`drive`) and `proof-design.md` §2.1.** Shown: `git merge-tree --write-tree claude/fix-life claude/fix-files`.
`oracle-year`, `fix-export` and the card-year line merge clean. Both sides are needed: take the locks (`remove_held`'s `lock_below`), then
`refuse_foreign_kill_run`, then remove while the locks are held. `fix-files` says itself that its check is called "when the caller holds whatever locks it takes there".
Beyond the conflict, `run_cmd/entries.rs:118` of `fix-files` lists what a run directory may hold and does not know `life.lock`, which this lane
leaves in every `reference/` and `killed/`. By reading (no merged tree was built), a repeated kill run over a kept directory would then be refused with
`CARD-E-FOREIGN-FILE`. Add `LIFE_LOCK` to that list and to the text of §2.1/§2.3, and run `proof-kill` on the merged tree.

## `attack power --case` losing its new scratch: acceptable for this merge

Shown by a plant (an error at the second stream, after the wanted case had run), `power --scale fast --case short:cut:3:nothing`:
exit 1 with the error printed, older evidence back, new scratch gone. Without the plant: exit 0, one case.
- It cannot give a false pass, and the older evidence, which B-087 is about, survives.
- What goes is the generated streams, which the same command makes again; `power` runs its cases in memory. No requirement line promises more, and §13.2 states it as **False**.
- The row omits one thing: the verdict of the case that ran is not printed either, so a case that failed shows only the later error.
- Follow-up, not a condition: the guard `sim` has (stop once the one case has run) closes it in one line in `power.rs`.

## Findings, none BLOCKING

Test gaps: each defect was planted (`plants1.diff`) and every test that could notice passed (`p-*.log`). The code is right in each case, by reading.

| # | Line | Planted defect that survives |
|---|---|---|
| N1 | 965, 973, 975 | The default wait is 1 second instead of 60. Every test sets `CARD_YEAR_WAIT_S` |
| N2 | 972 | `attack --record` takes the lock only after it has worked out the revision |
| N3 | 116 | The quiet limit at `release` and `long` is 300 s. The test reads `fast` and the command alone |
| N4 | 117 | `barriers` gives its lives 7 s instead of 300. Unit tests only; `tests/proof-barriers.rs` was not run with it |
| N5 | 976 | The guard in `sim` that stops after the one case is removed |

N6, by reading: in `one_suite`, an error while the old scratch is tidied away (`settle(..)?`) discards the report of a replay that ended. The command still exits non-zero.

## Requirement lines whose tests do fail

Seven defects planted together (`plants2.diff`, `k-*.log`), each hitting tests of its own area: 11 tests failed.

| Defect | Lines | Fails |
|---|---|---|
| Older evidence always discarded | 976, 977 | `a_mistyped_case…`, `whatever_moment…`, `a_replay_stopped…` |
| A lock on a removed file counts | 106, 965, 966 | `a_lock_file_that_was_made_again…`, `a_life_gets_the_lock…` |
| The life does not watch its input | 967 | `a_life_that_was_asked…` |
| Suite processes do not inherit the lock | 975, 979 | `a_process_that_outlives…` |
| The life does not inherit `life.lock` | 966 | `a_life_whose_parent_lets_go…` |
| No lock on the results directory | 972 to 974 | `rows_and_sections…`, `a_suite_that_cannot…` |
| A kill run removes the directory without locks | 106, 965, 969 | `a_kill_run_whose_parent_was_killed…` |

Since they were planted together, a failure in the last row could also come from the third or fifth defect.
For 115, 970, 971, 978 and 968 I rely on the lane's own `mutants.log`; I read those tests and did not plant against them. 665 has a test of the value
and one that a demanded limit is used; not planted.

## The earlier inspections

A: B1 to B6 closed. C: C1 and C2 closed; both fixes read, C1 planted again here. C's test gaps closed, its fork settled in 976.
Not strictly zero-context: I opened inspection A after reading the change but before my findings were written, and C and the lane's `REPORT.md` before this file was. N1 to N5 were chosen before I opened C.

## Not checked

- Three tests of `proof-sim`, all over the suite `power`: `attack_power_finds_nothing_at_scale_fast…`, `short_survives_a_power_cut_after_every_call…`,
  `the_report_of_attack_power_passes…`. They were using processor time, not failing. The lane does not change `power.rs`, which is why this does not turn the
  verdict; it is a judgement and not a result. The runs go on while the machine lets them: read `/home/claude/nc/scratch/fix-life-inspect/proof_sim-*.log`
  and `sim-tail.log`, or run the three alone, before the merge is recorded as green.
- Any merged tree; the whole package suite; the workspace gate; `nc-gym-card-oracle`.
- Scales `release` and `long`, the year, tests marked ignored. The lane's other targets are the finisher's runs, not mine.
- `measure` as a process against a held results directory; file systems other than this one.
