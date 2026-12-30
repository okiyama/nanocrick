# Notes of the lane on the attack suites at rules version 3

Working notes. The page for the inspector is `FOR-INSPECTOR.md`.

- `red-run.log`: the tests at `a163ae19`, before the code. Red for the right reason: no case over F0, no `fees` in `matrix` and
  `determinism`, 35 mutants missing, `rules-6.6` not required, three checks of `run` without a word. In that commit
  `src/proof/kills.rs` has empty stand-ins, so that the tests compile and fail by themselves.
- Green in that run already, because the program was right: the allocation test over streams of version 3, the look back
  behind cycle 12, the four gaps of the closure check, and the test for PROOF-269. A plant shows that each of them can fail.
- `first-run-of-the-code.log`: the first run of the code had two red tests. The floor of the lives that resumed was that of
  before F0, and two entries of the list had a shorter fragment than their row asks for. Both were corrected.
- `plants.py`, `plants.log`, `plants-2.log`: the plants. `build` compiles them, `run` runs them under the lock.
- `muts.py`, `muts-run.log`: the 38 mutants with their named tests, ahead of the run of the suite in `mutants-8bc45d92.log`.
- `leg-*.log`, `runs-*.txt`: the final runs.

What cost time: the look back beyond cycle 12 was first tried for 14 lengths, two of them near statement 120, and every
statement with three fees; `tests/settle.rs` took 67 s instead of 7. It now tries seven lengths, near the ends of the look back
alone, and catches the same three plants.

A trap: in `tests/proof-evidence/mutants.rs` the test of the fragments looks for a named test by its text. The cases that
`tests/proof-compare.rs` makes with a macro are not found that way and are judged from the rows of the tables.
