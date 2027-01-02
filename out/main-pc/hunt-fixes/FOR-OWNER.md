# The nine engine findings of the break hunt: what was repaired, what is proposed

Branch `cc/m-hunt-fixes` (worktree `~/projects/nanocrick-m-hunt-fixes`), made from `main` at
`791b015f`; head HEAD_SHA. Nothing is merged or pushed. The findings are those of
`out/main-pc/hunt/HUNT.md`; each was run again here on programs built at `791b015f` before anything
was changed (REPRO_WHEN).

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
| H-4 | REPRO_H4 | `NC-CORE-STATE-045` | fixed; `nc-ingest` half proposed (P-7) | `18eab176`, FIX_H4 |
| H-1 | REPRO_H1 | `NC-INGRESS-CLI-005`, `-CLI-004`, `-SRC-003` | fixed | `e06472bb`, FIX_H1 |
| H-3 | REPRO_H3 | none | proposed (P-1) | |
| H-2 | REPRO_H2 | `NC-INGRESS-CLI-004` | fixed; the usage error proposed (P-2) | `99e4b6d3`, FIX_H2 |
| H-8 | REPRO_H8 | `NC-INGRESS-CLI-007` (ingress LLD §8, order 10) for a row group that declares more rows than it holds; none for fewer | the first fixed, the second proposed (P-4) | `62ee6149`, FIX_H8 |
| H-5 | REPRO_H5 | none | proposed (P-2) | |
| H-6 | REPRO_H6 | `NC-CORE-RT-041`, `NC-CORE-STATE-074` | the image fixed; the table proposed (P-3) | `bcb5b6f6`, FIX_H6 |
| H-15 | 3 of 3 runs: 83 of 4,000, 417 of 2,941 and 353 of 3,015 exports beside the run exit 65 | none | proposed (P-5) | |
| H-7 | REPRO_H7 (the hunter's model, not a loss of power) | none | proposed (P-6) | |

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

GREEN_SECTION

## Further breaks

FURTHER_SECTION

## Not verified

NOTVERIFIED_SECTION

## The proposals in full

See `PROPOSALS.md` beside this page (P-1 to P-7); its text follows.

