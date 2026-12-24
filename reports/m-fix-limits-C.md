# Inspection C of lane `fix-limits` (`cc/m-fix-limits` at `841c341`)

**Counts.** 22 lines (PROOF-1025 to 1033, ENGINE-RUN-177 to 186, and the reworded PROOF-016, PROOF-429, RUN-045):
all as written by reading, 0 differ, 0 not found. BLOCKING 0. NON-BLOCKING 5 (4 shown, 1 by reading). FORK 0.
`--test limits` on an unchanged copy: 15 passed.

## BLOCKING
None.

## NON-BLOCKING

**N1 (shown). The memory check makes some runs abort that completed before it (`limits.rs:46-60`; design §5.4).**
World `--accounts 16 --approvals-per-account 4095 --end-date 2028-01-01`, `run --partition 1,1,1`, debug builds, 3 runs each:

| `ulimit -v` KiB | `cc/card-year` | this lane |
|---|---|---|
| 52,000 | 134 | 134 |
| 53,000 to 56,000 | **0** (12 of 12) | **134** (12 of 12) |
| 57,000 | 0 | 0 |

`src` and `crates` of the `cc/card-year` binary are unchanged since the merge base, so the lane is the only difference in source.
It ends with `memory allocation of 8388608 bytes failed`, after savepoints were written. With one stage, 50,000 KiB gives 0
before and 134 now.
Likely cause: glibc raises its mmap threshold when a mapped block of up to 32 MiB is freed. The freed reservation does that,
and later large vectors then come from the heap. Evidence: with `MALLOC_MMAP_THRESHOLD_=131072`, which switches the adjustment
off, both binaries complete from 49,000 on. This is not a refusal and breaks no line (the memory is given back), and §13.2
admits aborts. But §5.4 and the B-082 entry reason that no completing run is harmed.
Smallest fix: say so in §5.4 and §13.2. Or ask for the sum in a way that does not go through `free` of one block below 32 MiB.

**N2 (shown). `start` may skip the check on a resume, and no test notices (RUN-185).** Plant: `check_limits` only when `sp.a` does
not exist. All 15 tests pass. Every refusal by `start` in `tests/limits.rs` is on a first start.
Fix: a test that refuses `run --dir d` with the big batch on a directory that holds images.

**N3 (shown). Two more wrong implementations pass `--test limits`** (same build as N2; I did not run the other suites):
- the check made before the images and the sinks, against RUN-045 ("..., `dlq.bin`, memory, threads"). No test in `limits.rs`
  cites RUN-045. Fix: a missing `dlq.bin` beside a valid image, with the big batch and little memory, must give the sink's code;
- the last plan with the most stages instead of the first (PROOF-1030). Fix: two plans of equal stage count, different batches.

**N4 (shown). The thread check can itself abort.** `run --fresh --batch 1048576` on `short`: 74 with `CARD-E-THREADS` up to 801,400
KiB; at 801,424 and 801,430 exit 134 from inside the check's thread (`failed to allocate an alternative stack`; `failed to
register TLS destructor`); the results are kept. The window is some 30 KiB wide. §13.2 names only an abort beyond the check.
From 801,435 to at least 804,431 the check passes, `--fresh` removes the results and the run aborts: the accepted gap between
bound and need, but §2.3 still says without reserve "A stream that could not run again keeps its old results".
Fix: one clause in each place.

**N5 (by reading). `check_before_generating` is `pub(super)` in `cli.rs` and called from `run_cmd.rs`**, so the command module depends on
the argument parser. It belongs in `run_cmd.rs`. No behaviour depends on it.

## The six blocking findings of inspection A
- B1 closed: `start_over` checks before `remove_results_with`; a test compares the whole tree.
- B2 closed: `check_request` runs before the look at standard output; PROOF-1027 and 8 cases.
- B3 closed for this lane by moving it: the breaks entry gives the export half to lane `fix-export`. I did not look at that lane.
- B4 closed: PROOF-016 and the exit-code table name `check_limits`.
- B5 closed: PROOF-1029 covers a closed output, with a test.
- B6 closed: stack size in RUN-180; tests use `RUST_MIN_STACK`.

## Tried and held
- **Refusals that are too strict: none found.** Least `ulimit -v` with exit 0, lane against `cc/card-year`, on `short`: equal at default
  (21,943 KiB), `1,1,1` (27,773), batch 2^20 (878,964), and `1,1,1` with batch and ring 2^20 (2,344,257); search step 3,000.
- **Standard output.** `/dev/full` 74; read-only and a directory 74; `/dev/null`, a pipe, a terminal, a regular file and a stream
  socket 0, with no extra bytes in the file. A packet or datagram socket receives one empty message from the zero-byte write (shown);
  the design claims "no trace" for files and pipes only.
- **Refusal after a removal or a write.** Both `run` call sites stand before the first write other than `command.lock`; the one in
  `start` stands before the wrappers and sinks. `--fresh` is excluded in kill runs, so the plan's topology cannot be missed there.
- **Exit codes.** Changed only where standard output, memory or threads are refused. With a broken output, 74 now comes before 65 and 66.

## Not checked
The world `slice` under a limit (runs timed out on the loaded machine: undecided); the world `year`; release builds; `ulimit -u`;
native Linux; plants for the other lines. The sweeps used the lane's own debug binary, built at 11:04, before the last commit
(11:10), whose title concerns only the wording of the thread message.
Scratch copy: `~/projects/card-year-run/scratch/code-fix-limits` (plants still in `start.rs` and `cli.rs`; `target/` deleted).
