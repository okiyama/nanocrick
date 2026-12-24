# Lane fix-limits: entries for BREAKS.md

(Commit hashes are those of branch `cc/m-fix-limits`.)

## B-080 A command whose standard output could not be written exited 0 and told nobody
- Class: card year
- Status: mitigated (fixed for a standard output that is open and refuses writes; open for one that was closed)
- Claim: exit code 0 means that the command did what it was asked
- Found by: red team rt04, break 2 (R22)
- Reproduce: `card-year run --fixture short --dir D 1</dev/null; echo $?` and `card-year run --fixture short --dir D >&-; echo $?`
- What happened: expected 74, as with `/dev/full`; observed 0 with nothing on stdout or stderr. The same for every command.
- Root cause: Rust's standard output reports success when the descriptor refuses a write as not open for writing (EBADF). For a closed descriptor, Rust's runtime opens `/dev/null` for reading and writing in its place before `main`.
- Fix: before it works, every command writes zero bytes through a duplicate of standard output and ends with 74 when that is refused (`src/limits.rs`; proof design §2, *Standard output that cannot be written*). A closed standard output cannot be told from a `/dev/null` that the caller passed, as Python's `subprocess.DEVNULL` does, without code that runs before the runtime. It counts as discarded output, exit 0, and is listed as False in §13.2.
- Guard: `every_command_whose_standard_output_cannot_be_written_ends_with_74_and_touches_no_file` (`tests/limits.rs`). `a_command_whose_output_is_discarded_or_was_closed_ends_as_if_it_were_read` holds what stays.

## B-081 A run that could get no thread panicked with exit code 101
- Class: engine
- Status: mitigated
- Claim: a run that cannot go on ends with a code name and a documented exit code
- Found by: red team rt04, break 3, and rt05, break 1 (R23)
- Reproduce: `(ulimit -u 1; card-year run --fixture short --dir D); echo $?`; without other processes of the user taking part: `(export RUST_MIN_STACK=1000000000; ulimit -v 2500000; card-year run --fixture short --dir D --partition 1,1,1); echo $?`
- What happened: expected a named refusal; observed `thread 'main' panicked at .../std/src/thread/scoped.rs: failed to spawn thread`, exit 101. The next run without the limit gave the reference digest.
- Root cause: `crates/nanocrick-core/src/pipeline/exec.rs` starts its stage threads with `Scope::spawn`, which panics when the system refuses a thread (engine finding below).
- Fix: before a stream is generated, before `--fresh` removes anything and before a pipeline is built, `check_limits` starts as many threads as the run has stages, all alive at once and with the engine's stack size, and refuses with `CARD-E-THREADS`, exit 74 (engine design §5.4). A thread refused between that check and the engine's own start still panics (§13.2).
- Guard: `a_run_that_cannot_have_all_its_threads_at_once_is_refused_and_one_that_can_runs`, `a_fresh_start_whose_memory_or_threads_cannot_be_had_removes_nothing` (`tests/limits.rs`)

### Engine finding for B-081
`run_pipeline` calls `s.spawn` for each stage inside `std::thread::scope`. A refusal (EAGAIN) panics in the calling thread instead of returning an `NcError`. Any program that embeds the engine is affected. Shortest reproduction: the second command above. A remedy in the engine: `std::thread::Builder::spawn_scoped`, as `savepoint.rs` already does for its hashing threads, and an `NcError` once the stages already started have been halted.

## B-082 A run without enough memory aborted with SIGABRT
- Class: card year
- Status: mitigated
- Claim: a run that cannot go on ends with a code name and a documented exit code
- Found by: red team rt05, break 2, and rt09, break 1 (R24)
- Reproduce: `(ulimit -v 400000; card-year run --fixture short --dir D --batch 1048576); echo $?`
- What happened: expected a named refusal; observed `memory allocation of ... bytes failed`, exit 134. Nothing was lost: the next run without the limit gave the reference digest.
- Root cause: Rust aborts the process when an allocation fails, and nothing asked for the memory in a way that can be refused.
- Fix: at the same three places `check_limits` reserves a lower bound of what the run allocates with `Vec::try_reserve_exact`, gives it back, and refuses with `CARD-E-MEMORY`, exit 74, and the number of bytes. The bound is never above what a completing run allocates (held by a test over four settings). A run with more than the bound and less than its need still aborts (§13.2), also after `--fresh` has removed the old results. The first form of the check made some runs abort that had completed without it: it freed one block below 32 MiB, after which glibc keeps later large blocks on the heap (16 accounts, 4,095 approvals, one stage, `ulimit -v` 49000 and 50000: 134 instead of 0). The check reserves small blocks there, and in that world the exit codes equal those of the program without the check at every limit tried from 48000 to 53000 KiB, with one stage and with three.
- Guard: `a_run_whose_memory_cannot_be_had_is_refused_with_the_bytes_it_needs_and_runs_once_the_limit_is_gone`, `the_sum_is_never_above_what_a_completed_run_has_allocated`, `the_check_does_not_change_how_the_allocator_gives_back_later_blocks`, `a_resume_is_checked_like_a_first_start_and_only_after_its_images_and_sinks` (`tests/limits.rs`)
- The second half (an image larger than memory under `export`, `check`, `report`) is the lane fix-export's.
