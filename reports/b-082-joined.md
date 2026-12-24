## B-082 Too little memory ended a command with an abort and no named code

- Class: card year
- Status: mitigated (fixed for an image of the wrong length; a run that has more memory than the lower bound asked for
  and less than it needs still aborts, `proof-design.md` §13.2)
- Claim: a command that cannot go on ends with a code name and a documented exit code
- Found by: red team rt05, break 2, rt09, break 1 (R24) and rt02-rundir, break 1 (R9), by hand; a variant of B-020
- Reproduce: `(ulimit -v 400000; card-year run --fixture short --dir D --batch 1048576); echo $?`, and with a finished
  run `d`: `truncate -s 2T d/sp.a; card-year export d`
- What happened: expected, a named refusal. Observed, `memory allocation of ... bytes failed`, exit 134, both times.
  Nothing was lost: the next run without the limit gave the reference digest.
- Root cause: Rust aborts the process when an allocation fails, and nothing asked for the memory in a way that can be
  refused. The engine allocates the length that a savepoint file states before it looks at the header.
- Fix: before a stream is generated, before `--fresh` removes anything and before a pipeline is built, `check_limits`
  reserves a lower bound of what the run allocates, gives it back, and refuses with `CARD-E-MEMORY` (74) and the number
  of bytes. The bound is never above what a completing run allocates, so no run is refused that would have completed.
  `export`, `check`, `report` and `compare` check the header page first; it gives the length the file must have, any
  other length is no valid image, and the memory for the rest is asked for in a way that can be refused
  (NC-GYM-CARD-PROOF-1018 and 1019). `run` still reads the pair through the engine.
- Guard: `gym/card-year/tests/limits.rs`:
  `a_run_whose_memory_cannot_be_had_is_refused_with_the_bytes_it_needs_and_runs_once_the_limit_is_gone`,
  `the_sum_is_never_above_what_a_completed_run_has_allocated`; `gym/card-year/tests/proof-core/files.rs`:
  `a_file_of_any_other_length_than_its_header_gives_is_no_image_and_is_not_read`,
  `a_table_that_does_not_fit_in_memory_is_a_named_refusal_and_a_foreign_one_is_foreign_before_that`
