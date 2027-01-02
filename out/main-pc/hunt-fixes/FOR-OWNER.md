# The nine engine findings of the break hunt: what was repaired, what is proposed

Branch `cc/m-hunt-fixes` (worktree `~/projects/nanocrick-m-hunt-fixes`), made from `main` at
`791b015f`; head `d3f593c1`. Nothing is merged or pushed. The findings are those of
`out/main-pc/hunt/HUNT.md`; each was run again here on programs built at `791b015f` before anything
was changed (2 January, 04:31 to 04:58, with the machine alone; H-15 from 03:14 to 03:44 in the light queue).

**No contract changes.** No byte layout, code space, copybook, `nanocrick_abi.h` or signature of a
public item is touched. Five fixes change what published crates do on failure paths; each has a
line under `### Fixed` in `CHANGELOG.md`. Two of the proposals would change a contract if adopted:
P-3 adds a public item (`StateTable::try_new`), and P-6 adds a `sync_dir` to the sequence of
`Storage` operations an own `Storage` sees.

**Requirement lines that were marked `[x]` and did not hold:** `NC-CORE-STATE-045` (H-4),
`NC-INGRESS-CLI-004` (H-1, H-2), `NC-INGRESS-CLI-005` (H-1), `NC-CORE-RT-041` (H-6). The markers
are untouched. After the fixes `NC-CORE-STATE-045` and the two ingress lines hold for the cases
found; `NC-CORE-RT-041` still does not hold for a state table whose memory is refused (P-3), and
`NC-INGRESS-CLI-004` cannot hold to the letter when a rename fails after an earlier one succeeded.

## By finding

| Id | Ran again at `791b015f` | Line | Outcome | Commits (test, fix) |
|---|---|---|---|---|
| H-4 | 4 of 4 (3 with a symbolic link, 1 with a hard link): export exit 0, the next `run` exit 70 | `NC-CORE-STATE-045` | fixed; `nc-ingest` half proposed (P-7) | `18eab176`, `352d5a41` |
| H-1 | 3 of 3 at 20,000 levels (exit 134, `.tmp` files left); in a pipeline once, by the new test (SIGABRT) | `NC-INGRESS-CLI-005`, `-CLI-004`, `-SRC-003` | fixed | `e06472bb`, `3b38622c` |
| H-3 | 3 of 3, pipe and FIFO (`records_in` 0, exit 0) | none | proposed (P-1) | |
| H-2 | 3 of 3, each of the four cases | `NC-INGRESS-CLI-004` | fixed; the usage error proposed (P-2) | `99e4b6d3`, `0a62e054` |
| H-8 | the panic 3 of 3 (exit 70); rows dropped 3 of 3 (96 units, exit 0); rejects for rows that are not in the file once (row counts 101 and 120) | `NC-INGRESS-CLI-007` (ingress LLD §8, order 10) for a row group that declares more rows than it holds; none for fewer | the first fixed, the second proposed (P-4) | `62ee6149`, `d4d790ac` |
| H-5 | 3 of 3, each of the four cases | none | proposed (P-2) | |
| H-6 | 3 of 3, each of the three commands (exit 134) | `NC-CORE-RT-041`, `NC-CORE-STATE-074` | the image fixed; the table proposed (P-3) | `bcb5b6f6`, `7cada228` |
| H-15 | 3 of 3 runs: 83 of 4,000, 417 of 2,941 and 353 of 3,015 exports beside the run exit 65 | none | proposed (P-5) | |
| H-7 | 3 of 3 (the hunter's model, not a loss of power) | none | proposed (P-6) | |

**H-4, `savepoint export` writes through a link at `OUT.tmp`.** With a symbolic or hard link at
the export's temporary name that leads to `sp.a`, `nc-rust savepoint export sp --out OUT` copies
the newer image over the older one and exits 0; the next `run` refuses the pair (`.a and .b both
hold epoch 4`, exit 70) until someone removes a file by hand, and had the link led to the newer
image, the last commit would be gone. `NC-CORE-STATE-045` says the command never writes `B.a` or
`B.b`. Fixed: the export removes whatever the name `F.tmp` holds and creates the file exclusively
(`write_synced` in `savepoint.rs`, 6 lines), which is still "overwriting any stale `F.tmp`" in the
words of `NC-CORE-STATE-038`. For a consumer: nothing to change. `nc-ingest` writes its outputs in
the same way and no line forbids it there: P-7.

**H-1, one deeply nested JSONL line ends the process.** A line of 40 kB with 20,000 nested `[`
ends `nc-ingest transcode` with a stack overflow (SIGABRT, no stop line, `.tmp` files left), and
10 kB of them end a pipeline that reads through `JsonlSource`; a restart meets the same line, so
one such line in a feed stops ingestion until it is cut out by hand. The unit is valid JSON
(`ingress-design.md` §3.2 rejects only what is not), so the lines ask for an ordinary unit and a
stop line. Fixed by converting a unit in one pass with the open arrays and objects on the heap,
and by dropping a value without recursion (`json.rs`); the memory no longer grows with the square
of the depth. No depth limit is introduced: a limit with a reject reason would be a statement of
the design, and the owner may prefer it. For a consumer: nothing to change; output bytes are the
same for input that was read before.

**H-3, `--in` a pipe or FIFO reads nothing and exits 0.** `cat g1.bin | nc-rust run --in
/dev/stdin …` reports `NC-OK` with `records_in` 0: a script that feeds the engine through a pipe
sees a clean run that did nothing. The source takes the input's length from the file's metadata,
which is 0 for a pipe. No line and no design sentence names an input that is not a regular file,
and there are two defensible answers (refuse, or read to the end), so nothing was changed: P-1
proposes the refusal (`NC-E-IO`, exit 74, as for a directory).

**H-2, `transcode` that fails while publishing has already replaced `--out`.** With `--slab`
naming a directory, or two output flags naming one file, the command exits 74 after it has renamed
some outputs into place, and leaves `.tmp` files; an existing `--out` of an earlier good run is
replaced by the output of the failed one. `NC-INGRESS-CLI-004` says a failed command leaves every
existing output unchanged. Fixed: both conditions are found before the first rename, and a rename
that still fails leaves its `.tmp` files to be removed (`Outputs::publish`, 15 lines). The exit
code stays 74. What cannot be repaired without a journal: when a rename fails after an earlier one
succeeded, the earlier output stays published. For a consumer: nothing to change. Refusing one
path for two flags as a usage error before any work is the better answer and is part of P-2.

**H-8, one flipped bit in a Parquet footer.** With the row group's row count changed from 100 to
101 the command panics (exit 70, `NC-E-INVARIANT`, a stop line that counts 0 units) or, with a
mapping that reads only signed columns, writes `missing_field` rejects for rows the file does not
hold and exits 0. Fixed for this direction: a column chunk that ends before the row group's rows
do is a failed read, `NC-E-IO` naming the row group and the column (ingress LLD §8, order 10;
4 lines in `parquet.rs`). With the count changed to 96 the command exits 0 with 96 records and
four rows are never read: no line says whether the footer's count or the columns are the row
group's rows, so that direction is P-4. For a consumer of `ParquetSource`: `pull` returns
`Err(NC-E-IO)` where it panicked.

**H-5, one path for two files of `nc-rust run`.** `--out X --dlq X` exits 0 with both streams
mixed in one file; the input given as `--out` is emptied; a savepoint image given as a sink is
replaced or the sink's records are gone. It takes an operator's mistake, and no requirement
forbids it. Nothing changed; P-2 proposes a usage error for `nc-rust` and for `nc-ingest`.

**H-6, memory refused ends `nc-rust` without a stop line.** Two cases under a memory limit: a
file of 1 TiB at `B.a` (sparse; any file much larger than memory does it), and the table of
`--slots 4294967296`. Both end in SIGABRT with no stop line, against `NC-CORE-RT-041`; a wrapper
that parses the stop line gets nothing, and a library caller's process dies inside
`Pipeline::run`. The image case is fixed: the read buffer is asked for in a way that can be
refused, and the refusal is `NC-E-IO` (exit 74), as `NC-CORE-STATE-074` has it for any failed read
of an image and as `savepoint verify` already answered (`read_through`, 4 lines; the storage
operations of a restore are unchanged). A run with a valid, newer `B.b` beside such a file fails
with 74 rather than resuming from `B.b`; that is what `NC-CORE-STATE-074` asks ("rather than treat
the file as invalid or absent"). The table case needs a constructor that can fail, which is a new
public item, and a decision about the code: P-3.

**H-15, `savepoint export` beside a committing run.** In three runs of 12,000 commits, 2 % to
14 % of the exports made beside the run answered `no valid savepoint in .a or .b` (exit 65),
although one of the two files holds a committed image at every moment; no wrong bytes are given
out. A monitoring script that exports a live savepoint sees false alarms. No line speaks of a
reader beside a writer, so nothing changed: P-5.

**H-7, the sidecars' directory is never synced.** On the hunter's model of lost directory entries
(not a loss of power), a run whose slab, interner and rejects file lie in another directory than
the savepoint can lose those files while the savepoint survives, and then never restarts
(`NC-E-INPUT-MISMATCH`). The design sentence that a savepoint names only durable slab bytes does
not hold for the file's name; no requirement asks for the directory sync. Nothing changed: P-6.

## What ran after the fixes

- **Red first.** The six new tests failed at `bcb5b6f6`, each for its reason (a savepoint file changed; SIGABRT
  with `.tmp` files left; SIGABRT in the pipeline; `.tmp` files left and `--out` replaced; the panic at
  `parquet.rs:298`; SIGABRT on `memory allocation of 1099511627776 bytes failed`). Machine alone, 04:32.
- **Green.** With the fixes, `cargo test -p nanocrick-core -p nanocrick-ingress -p nc-cli`: 307 passed and one
  failed, the new H-2 test, whose list of expected names was unsorted (the test's mistake, corrected in
  `a97612ff`); the ingress CLI tests again: 21 passed. Machine alone, 04:57 and 05:00.
- **The hunter's scripts on the fixed programs** (once each): H-4, export exit 0 with `export.bin` a plain
  file and the next `run` exit 0, for a symbolic and a hard link; H-1, exit 0 with three units at 20,000 and at
  1,000,000 levels; H-2, exit 74 in the four cases with `out.bin` still `OLD` and no `.tmp` file; H-8, exit 74
  `row group 0: column 0 holds 100 of the 101 rows the row group declares` (and still exit 0 with 96 units for
  the other direction, P-4); H-6, `NC-E-IO (exit 74): sp.a: no memory for a file of 1099511627776 bytes` with
  the stop line from `savepoint export` and from `run` (and still exit 134 for `--slots 4294967296`, P-3).
- **The gate** (`tools-27-dec/gate.sh`, nine legs, machine alone, everything built beforehand after
  `cargo clean`):

  ```
  head d3f593c1, git status --short empty before and after; cobc and strace present
  alone from 2027-01-02T05:30:14; clock: 2027-01-02T05:30:01 back 0 worst 0.000 s forward>1s 0 mon
  1-workspace            exit 0    1025 s  passed 3862 failed 0 ignored 24 (158 targets)
  2-cli-fault            exit 0      32 s  passed 43 failed 0 ignored 1 (8 targets)
  3-quickstart           exit 0       0 s
  4-dst                  exit 0      23 s  passed 45 failed 0 ignored 0 (4 targets)
  5-conformance          exit 0      89 s  passed 49 failed 0 ignored 1 (13 targets)
  6-gym-fraud            exit 0      18 s  passed 25 failed 0 ignored 0 (6 targets)
  7-card-year            exit 0     822 s  passed 3221 failed 0 ignored 20 (40 targets)
  7-card-settle-rel      exit 0       3 s  passed 203 failed 0 ignored 0 (1 targets)
  8-zoo-ants             exit 0      26 s  passed 63 failed 0 ignored 0 (14 targets)
  9-zoo-petri            exit 0      13 s  passed 103 failed 0 ignored 0 (17 targets)
  GATE legs 1-9 GREEN
  alone until 2027-01-02T06:04:25; clock: 2027-01-02T06:04:02 back 0 worst 0.000 s forward>1s 0 mo
  ```
  At `791b015f` the legs gave 3855, 42, 45, 49, 25, 3221, 203, 63 passed (first-hour run of 1 January). The
  workspace leg has six tests more and one more line of results: the pipeline test of H-1 starts its own
  test program again as a child, whose `1 passed` line lands in the log and is counted (3855 + 6 + 1 = 3862,
  158 targets for 157). The fault-inject leg has the one new `nc-cli` test. No failure, so no rerun.
  No dump was written (the folder held none of this lane after the gate).

- **The digests of the card year**, rules versions 1 to 4 (`tools-main-pc/digests.sh` with
  `digests-v4.table`, machine alone):

DIGESTS_BLOCK

## Further breaks

```
## H-16 A core limit of 0 does not keep a crash from being captured on the main PC
- Class: environment (the rule for this machine, not the engine)
- Status: open
- Claim: `RULES-main-pc.md`, "Run every reproduction that aborts or overflows its stack on purpose under `ulimit -c 0`"
- Found by: the red run of this lane, 2 January 04:32
- Reproduce: `cat /proc/sys/kernel/core_pattern` gives `|/wsl-capture-crash %t %E %p %s`; then
  `sh -c 'ulimit -c 0; exec nc-ingest transcode …'` on the line of H-1 (any process that aborts), and
  `ls C:\Users\Julian\AppData\Local\Temp\wsl-crashes`
- What happened: expected no dump. Observed four dumps of this lane's four aborting children (61 MB, 68 MB,
  0.5 MB, 0.7 MB), each started under `ulimit -c 0`; their exit status said `core dumped`. The thirteen aborts of
  04:57, started under `prlimit --core=1:1`, left none. Dumps of another lane (`…_cy-scratch_c5.zBDt_…`,
  05:00) lie in the same folder.
- Root cause: when `core_pattern` is a pipe the kernel does not apply the core limit, except that a limit of
  exactly one byte stops the dump. `ulimit -c` counts in blocks and cannot set one byte.
- Fix: `RULES-main-pc.md` now says `prlimit --core=1:1 CMD` (the coordinator corrected it on 2 January after
  trying it at 05:16)
- Guard: the three tests of this branch that start a child which can abort set the limit to one byte
```

The four dumps of this lane were removed by the coordinator; when this lane looked, after the coordinator's message and before the gate began at 05:30, the folder held no file of this lane.

**Tests of this branch that start a child which can abort.** No test of the branch aborts a child on
purpose once the fixes are in: with them every child ends with an exit status. Three tests start a child
that aborts when its defect is present, which is how they were seen red, and would again if the defect came
back: `a_deeply_nested_unit_is_a_unit_like_any_other` (`crates/nanocrick-ingress/tests/cli.rs`, `nc-ingest`
on a stack of 512 KiB), `a_deeply_nested_unit_passes_through_a_pipeline` (`tests/jsonl.rs`, the test program
started again as a child) and `an_image_that_cannot_be_read_into_memory_is_an_io_error_with_a_stop_line`
(`crates/nanocrick-cli/tests/cli.rs`, `nc-rust` under an address-space limit). Each sets the child's core
limit to one byte itself (`prlimit --pid $$ --core=1:1` in the `sh` that starts the child), so a run of them
on this machine writes no dump even when they fail. Where `prlimit` is not installed they fall back to
`ulimit -c 0`, which does not stop the capture here: on such a machine a failing run of one of these tests
would write a dump. At `e06472bb` to `bcb5b6f6` the three tests still said `ulimit -c 0` and their children abort: a run of those
commits (a bisection) writes dumps unless it is started as `prlimit --core=1:1 cargo test …`.

Seen by reading, not run, and not counted as breaks: `nc-rust run --in FIFO` with no writer would wait in
`open` for ever (part of P-1); a JSONL line longer than the memory the process may have would end
`nc-ingest` as H-6 ends `nc-rust`, because a unit is read whole.

## Not verified

- H-7 rests on a model of lost directory entries; no power was cut.
- P-7 (a link at the `.tmp` name of an `nc-ingest` output) was run by the hunter once and not again here.
- In a pipeline, H-1 was seen once before the fix (the test, debug build, stage threads of 1 MiB) and not
  three times with the hunter's script.
- The fix of H-6 was run under an address-space limit only. Without a limit the refusal depends on the
  kernel's overcommit setting; on a machine that grants 1 TiB the read would go on as before.
- The image read now clears its buffer before reading into it (one pass over the image's length at restore
  and at export); its cost was not measured, and no number in a `RESULTS.md` was measured again.
- No packaging check (`cargo publish --dry-run`): no manifest and no public item changed.
- The gate ran on programs built beforehand outside the machine lock, after `cargo clean`; the clock log said
  `back 0` at every look.

## The proposals in full

See `PROPOSALS.md` beside this page (P-1 to P-7); its text follows.

