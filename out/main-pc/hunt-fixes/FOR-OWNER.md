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

  ```
  head d3f593c1, git status --short empty; alone from 2027-01-02T07:16:46 until 07:56:01; clock back 0 at both ends
  slice fd486ba3d5e1e12f6c7e3750eb740aa0ccbf00f7e0b1a9a6d5596273088d193c  SAME
  payments 9d2750f6d6bf6d5bd4eb553ee6f964e3e76d6c4eca96d6ed379278951681f962  SAME
  fees 07d6462a06c58519558a2e6290513d20b6efc29278e55dd01dcb08cc42aa9041  SAME
  expiry 1ee4b27c60f50b1c0811bed04e5e153e68eca1b9886ed23a32be16599219aa6f  SAME
  hostile-expiry a83e48a471598377e3c40d68a0b2abbcee05a77274aa7d0c09f254ce0dafd774  SAME
  hostile-expiry-clearing_after_expiry 4f4c0a5d87d378e924f5cdc5b5b8d775b4f9375eb6184a0c595feb5657adc8a4  SAME
  rules3 110d6ff54f686d66921d06c84b6638b2b74c3ad98d8e7d02a921985d74adf46d  SAME
  rules4 677b638fb89717151533aa0cb660abf033e405ec077725ab2c86e9c7ff6a53ad  SAME
  year 4f32e07e6f866edc9e0ec0c2e7a9d6a91f726f7eab20d75e895f5bb7fe63335c  SAME
  year-rules3 2e485bd64917798b17961cf16ca4285b49763b5c00de301c88cf94235f01e191  SAME
  year-rules4 56155d4ac4f5a1b6741c44096edff9d16dcebbdf1557cc2af1d7f445eb0dd43a  SAME
  DIGESTS ALL-SAME
  ```
  Each of the eleven is the digest the table holds, and each run killed and resumed (`-kill7`) gives the
  same digest again; every check reports 0 violations and every comparison with the oracle exit 0
  (`digests.txt` beside this page has all 33 lines). The release programs were those built after
  `cargo clean` at `7cada228`; `d3f593c1` changes one test file only.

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

The same text is in `PROPOSALS.md` beside this page.

None of this is in the branch. Each proposal gives the gap, the readings where there are two, the
requirement line and the design sentence as they would stand in the page (current intent, read
cold), the failing test, and the size of the fix. Ids are the next free ones at `791b015f`
(`NC-CORE-RT-085` on, `NC-CORE-STATE-143` on, `NC-INGRESS-CLI-013` on, `NC-INGRESS-SRC-014`,
`NC-INGRESS-RST-011`); the owner numbers them.

### P-1 (H-3) An input that is not a regular file

**Gap.** `runtime-design.md` §5 (*File source*) and §7 step (2) name an `--in` that is missing (66),
a directory, or unreadable (74). A pipe, a FIFO, a socket and a character device are not named.
`FileSource::open` takes the input's length from the file's metadata at open, which is 0 for all of
them, so the run reports `end_of_input` at record 0 and exits 0. `NC-CORE-RT-025` says what happens
when end of file is reached; no line says what a `FileSource` does with a file that has no length.

**Two readings.**
- (a) *Refuse.* A `FileSource` reads regular files only. Restore needs `seek` and the re-read of
  the barrier record (state LLD §6 step 8), which a pipe cannot give; a stream is written to a file
  first, or passed through `nc-ingest transcode --in -`.
- (b) *Read to the end.* The source reads until a read returns 0 and supports position 0 only, as
  `JsonlSource` over standard input does (`NC-E-INPUT-MISMATCH` for any other seek). This is a
  second mode of the source with its own restore rules.

Recommended: (a). It is the smaller statement and the cheaper to take back.

**Line (runtime-specs.md, beside `NC-CORE-RT-026`).**
> If the path given to `FileSource::open` exists and is not a regular file (a directory, a FIFO, a
> socket or a device), then the open shall fail with `NC-E-IO` (exit code 74) without reading from
> it and without waiting for a writer.

**Design (runtime-design.md §5, *File source*, a first bullet).**
> - opens regular files only: the file's length at open is the input, so a directory, a FIFO, a
>   socket or a device is refused with `NC-E-IO` before anything is read (a stream is written to a
>   file first, or transcoded from standard input by `nc-ingest`);

and in §7 step (2): "an `--in` path that exists but is not a regular file (a directory, a FIFO, a
device) or cannot be opened for reading → 74 `NC-E-IO`". `NC-CORE-RT-043` needs no change (the step
is the one of a directory).

**Test.** In `crates/nanocrick-cli/tests/cli.rs`, beside
`an_input_that_is_a_directory_or_unreadable_is_an_io_error_before_build_checks`: `--in` a FIFO with
a writer that offers the 10,001 records of `g1`, a FIFO with no writer, and `/dev/stdin` fed from a
pipe; each under `timeout`; expected `(74, "NC-E-IO")`, no sink file, no savepoint file.

**Fix.** About six lines in `FileSource::open`: `std::fs::metadata(path)` before `File::open`
(opening a FIFO blocks until a writer comes), and `NC-E-IO` "is not a regular file" unless
`is_file()`. No signature changes. A consumer that passes a FIFO or `/dev/stdin` to
`FileSource::open` gets an error where it got an empty source.

### P-2 (H-5) One path for two files of a run

**Gap.** `runtime-design.md` §7 (*Error precedence*) and `NC-CORE-RT-043` compare none of the files
of `nc-rust run` with each other. With one file as `--out` and `--dlq`, as input and `--out`, or as
a sink and a savepoint image, a run exits 0 or 74 and one of them is destroyed. `ingress-design.md`
§8 has no such check for `nc-ingest` either (`--out` naming `--in`, `--rejects` naming the mapping,
`emit --out` naming the egress or the slab).

**Forks for the owner.** What makes two names one file: the resolved path as `NC-CORE-STATE-046`
resolves it (lexically normalized, parent canonicalized, last component not followed), which also
works for files that do not exist yet; and, for files that exist, device and file number, which
also catches hard links and symbolic links. Where: in the command only, or also in
`PipelineBuilder::build` for `FileSource` and `FileSink` (a library caller can make the same
mistake; the builder does not know the paths of a caller's own `Source` or `Sink`). Recommended:
both tests of identity, in the commands only, as a usage error at step (1).

**Line (runtime-specs.md, beside `NC-CORE-RT-043`).**
> If two of the files of `nc-rust run` (`--in`, `--out`, `--dlq`, and the savepoint's `BASE.a`,
> `BASE.b`, `BASE.a.tmp` and `BASE.b.tmp`) name one file, by their resolved paths (resolved as
> `NC-CORE-STATE-046` resolves a path) or, where both exist, by device and file number, then the
> CLI shall fail with `NC-E-USAGE` (exit code 64) before it opens or creates any file.

**Line (ingress-specs.md, CLI).**
> If two of the files of an `nc-ingest` command (`transcode`: `--mapping`, `--in`, `--out`,
> `--slab`, `--interner`, `--rejects`; `emit`: `--egress`, `--slab`, `--out`, `--unclaimed`, and
> the savepoint's `B.a` and `B.b`), or an output's `.tmp` name and any of them, name one file, then
> the command shall exit 64 with `NC-E-USAGE` before reading any input unit.

**Design.** `runtime-design.md` §7, step (1) of *Error precedence*: "…; two of the run's files
(`--in`, `--out`, `--dlq`, the four savepoint files) that are one file, by resolved path or by
device and file number". `ingress-design.md` §8: a row in the exit table after row 5 (the inputs
must exist before they can be compared by file number), "Two of the command's files are one file |
64 | `NC-E-USAGE`", and the same clause in `NC-INGRESS-CLI-007`.

**Test.** `crates/nanocrick-cli/tests/cli.rs`: the four cases of `h5/repro.sh` (egress and dead
letters one file; the input as egress; `sp.a` as egress; `sp.b` as dead letters), each also through
a hard link and through `./`; expected `(64, "NC-E-USAGE")` and every file present before the run
byte for byte as it was. `crates/nanocrick-ingress/tests/cli.rs`: the five pairs named above.

**Fix.** About 30 lines in `crates/nanocrick-cli/src/cli.rs` (`run_timed`) and about 25 in
`crates/nanocrick-ingress/src/cli.rs`; `savepoint::resolve` would be shared or copied (it is
private to `nanocrick-core`). No public item changes if it is copied. With the ingress line in
force, the two duplicate cases of H-2 become usage errors (64) instead of 74.

### P-3 (H-6, the table) Memory refused for the state table

**Gap.** `--slots` accepts up to 2^32 (a table of 256 GiB). `StateTable::new` allocates in a way
that ends the process when the memory is refused (SIGABRT, no stop line), against
`NC-CORE-RT-041` ("on every process exit"). No exit code is given to a refusal of memory, and
`StateTable::new(slot_count) -> StateTable` cannot report one.

**Forks.** The code: `NC-E-IO` (74), which is what `savepoint verify` already answers when an image
does not fit in memory and what the fixed image read answers now; or a code of its own
(`NC-E-MEMORY`, sysexits 71 `EX_OSERR`), which is a new member of the code space. Recommended:
`NC-E-IO`, no new code. The place in the order: with the build-time checks of step (3), before any
sink or savepoint file is created.

**Line (state-specs.md, beside `NC-CORE-STATE-049`).**
> `StateTable::try_new(slot_count)` shall return the table that `StateTable::new` returns, or
> `NC-E-IO` when the memory for it cannot be allocated, without ending the process.

**Line (runtime-specs.md).**
> If the memory for the state table of a pipeline cannot be allocated, then `PipelineBuilder::build`
> shall fail with `NC-E-IO` (exit code 74) before any egress, DLQ or savepoint file is created.

**Design.** `state-design.md`, where the slot table is described: "The table is one allocation of `slot_count × 64`
bytes (plus the zero tail), asked for in a way that can be refused: a pipeline whose table does not
fit in memory fails at build with `NC-E-IO`." `runtime-design.md` §7 step (3): "…, and a state
table whose memory is refused → 74 `NC-E-IO`".

**Test.** `crates/nanocrick-cli/tests/cli.rs`: `run --slots 4294967296` under
`ulimit -v 8000000` and `ulimit -c 0`; expected `(74, "NC-E-IO")`, the stop line, and no file
created in the directory.

**Fix.** About 25 lines: `StateTable::try_new` (`try_reserve_exact`), its use in the builder.
**It adds a public item to `nanocrick-core`** (`StateTable::try_new`); `new` keeps its signature
and behaviour. A consumer changes nothing.

### P-4 (H-8, the silent form) A row group that declares fewer rows than its columns hold

**Gap.** `NC-INGRESS-SRC-005` says the source reads "each row group's rows in order". When the
row group's row count in the footer is smaller than the number of records its column chunks hold
(one flipped bit: 100 becomes 96), the source yields 96 units and exits 0; four rows are never
read. No line says which of the two counts are the row group's rows.

**Two readings.**
- (a) The row count of the footer is the statement of the file: surplus values are not rows. This
  is what happens.
- (b) The two must agree; a file in which they differ is damaged and is refused, as the file that
  declares *more* rows than it holds is refused since this branch.

Recommended: (b). A dropped row is the worst outcome of a damaged file, and the check costs one
read call a column and row group.

**Line (ingress-specs.md, beside `NC-INGRESS-SRC-005`).**
> If a column chunk of a row group holds a number of records other than the row group's row count,
> then the `ParquetSource` shall fail with `NC-E-IO` naming the row group and the column, before it
> yields a unit of that row group.

**Design (ingress-design.md §3.3, after the first paragraph).**
> A row group's row count and the records of each of its column chunks must agree. Where they
> differ the file is damaged: the source fails with `NC-E-IO` at that row group and yields none of
> its rows.

**Test.** In `crates/nanocrick-ingress/tests/parquet.rs`, the test
`a_row_group_that_holds_fewer_rows_than_it_declares_is_a_read_failure` with the byte `C0` (96) and
`C6` (99) in place of `CA` (101): every damaged file gives the sound output or `NC-E-IO` naming
row group 0, and at least one place is refused.

**Fix.** Four lines in `load` (`parquet.rs`): after the `rows` records of a column are read, one
more `read_records(1, …)` must return 0.

### P-5 (H-15) `savepoint export` beside a run that commits

**Gap.** `NC-CORE-STATE-038` has the export select "the latest valid savepoint file from `B.a` /
`B.b`". The export reads `B.a` and then `B.b`, once each. At every moment one of the two holds a
complete committed image, but a commit in place can be writing `B.a` during the first read and the
next commit `B.b` during the second, and then neither read validates: `NC-E-SAVEPOINT-INVALID`.
No line and no design sentence speaks of a reader beside a writer; `core-design.md` says only that
a reader may map a committed image.

**Two readings.**
- (a) The export is a command for a savepoint at rest. Beside a running pipeline it can answer 65
  although a committed image exists, and the caller tries again. Then the design says so.
- (b) The export tries again itself: a pair in which both files exist and neither validates is read
  again, a bounded number of times, before 65. This lowers the rate and cannot bring it to zero
  without a lock, because validating an image can take longer than a commit.

Recommended: (b) with the sentence of (a) kept for what remains. The number of tries is the owner's.

**Line (state-specs.md, beside `NC-CORE-STATE-038`).**
> When both `B.a` and `B.b` exist and neither passes validation, `savepoint export` shall read and
> validate both files again, up to three further times, and fail with `NC-E-SAVEPOINT-INVALID`
> (exit code 65) only when none of the readings gives a valid file.

**Design (state-design.md §7, after the first paragraph).**
> **Beside a running pipeline.** A commit in place writes the older of the two files while the
> other holds the last commit, so one of them is a complete image at every moment; a reader that
> takes them one after the other can still meet both in the middle of a write, when one commit
> ends and the next begins between its two reads. The export therefore reads a pair in which both
> files exist and neither validates again, up to three more times. It gives out only bytes that
> pass validation, so a caller beside a pipeline that commits faster than an image can be validated
> may still be told 65, and repeats the command. Restore never reads the pair twice: no pipeline
> writes a savepoint that another is restoring.

**Test.** In `crates/nanocrick-core` (a unit test of `export_with` over a reader passed as a
parameter, as the `F.tmp` writer already is): the first reading gives two torn files, the second a
valid `B.b`; expected the export of `B.b`. And four torn readings: 65, nothing written.

**Fix.** About 15 lines in `savepoint.rs` (`export_with`) and the seam for the test. No public
item changes.

### P-6 (H-7) The directory entries of the ingress sidecars

**Gap.** `ingress-design.md` §5 (*Durability*) concludes that "a savepoint names only durable slab
bytes", and §3.1 that the committed savepoint "never names a sidecar byte that is not durable".
The adapter `fdatasync`s the sidecar files before every CHECKPOINT (`NC-INGRESS-BAR-006`) and
creates a missing one at `restore_sidecar` (`NC-INGRESS-RST-007`); nothing syncs the directory that
holds the new names. After a loss of power the files can be absent while the savepoint that names
their bytes is valid, and every restart then fails with `NC-E-INPUT-MISMATCH`. When the sidecars
lie beside the savepoint, the directory sync of the savepoint's first commit covers their names by
accident of place. The evidence is a model of lost directory entries (`h7/hunt_slabdir.rs`), not a
loss of power.

**Two readings.**
- (a) The names are part of what the sentence promises: the adapter syncs the parent directory of
  each sidecar it created, through the `Storage`, before the first CHECKPOINT leaves it.
- (b) The names are outside the claim, as the names of the egress and DLQ files are (the changelog
  says so of those), and §5 says "bytes, not names" in words.

Recommended: (a). The savepoint is useless without the slab, and the cost is one directory sync for
each created sidecar in the life of a run.

**Line (ingress-specs.md, beside `NC-INGRESS-RST-007`).**
> When `Source::restore_sidecar` has created a sidecar file, the adapter shall sync that file's
> parent directory through its `Storage` before `Source::pull` returns a CHECKPOINT.

**Design (ingress-design.md §5, *Durability*, one sentence added).**
> A sidecar the adapter creates is a new name in its directory, so the adapter syncs that directory
> once, before the first CHECKPOINT it returns after the creation: a savepoint then never names a
> slab whose file a loss of power could take away.

**Test.** `h7/hunt_slabdir.rs` as it is, with its printed result turned into the assertion that
nothing is lost and the restart continues, in `crates/nanocrick-ingress/tests/restore.rs`.

**Fix.** About eight lines in `engine.rs` (`restore_sidecar` or `sync`). No public item changes,
but **the sequence of `Storage` operations an own `Storage` sees gains a `sync_dir` for each created
sidecar**, and in `nanocrick-dst` the indices of `Trigger::Op` shift in runs that have sidecars.

### P-7 (H-4, the ingress half) A link at the `.tmp` name of an `nc-ingest` output

**Gap.** `NC-INGRESS-CLI-003` has a command write each output `F` as `F.tmp`. With a link at
`F.tmp` the command writes into the file the link leads to and then renames the link to `F`
(the hunter's run: `ln -s victim out.bin.tmp`, exit 0, `victim` holds the records). No line forbids
it; `NC-INGRESS-CLI-004` speaks of a command that fails.

**Line (ingress-specs.md, beside `NC-INGRESS-CLI-003`).**
> An `nc-ingest` command shall create each `F.tmp` as a new regular file, removing whatever that
> name held, and shall never write through a link at `F.tmp`.

**Design (ingress-design.md §8, *Outputs*).** "Each command creates `F.tmp` as a new file, removing
whatever the name held before (a file left by an interrupted command, or a link), writes it, …".

**Test.** `crates/nanocrick-ingress/tests/cli.rs`: a symbolic and a hard link at `out.bin.tmp`,
`slab.bin.tmp` and `rejects.jsonl.tmp` that lead to a file `victim`; expected exit 0, `victim`
unchanged, every output a plain file.

**Fix.** About ten lines: `create_synced_writer` (remove, then `create_new`), and the same for the
sidecars the adapter creates at their `.tmp` names, which go through `Storage::open` with
`OpenMode::CreateTruncate`; for those the command would remove the three names before it opens the
adapter, so that the `Storage` trait does not change.
