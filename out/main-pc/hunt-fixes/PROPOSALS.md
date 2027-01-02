# Proposals: what the design would have to say

None of this is in the branch. Each proposal gives the gap, the readings where there are two, the
requirement line and the design sentence as they would stand in the page (current intent, read
cold), the failing test, and the size of the fix. Ids are the next free ones at `791b015f`
(`NC-CORE-RT-085` on, `NC-CORE-STATE-143` on, `NC-INGRESS-CLI-013` on, `NC-INGRESS-SRC-014`,
`NC-INGRESS-RST-011`); the owner numbers them.

## P-1 (H-3) An input that is not a regular file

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

## P-2 (H-5) One path for two files of a run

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

## P-3 (H-6, the table) Memory refused for the state table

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

## P-4 (H-8, the silent form) A row group that declares fewer rows than its columns hold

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

## P-5 (H-15) `savepoint export` beside a run that commits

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

## P-6 (H-7) The directory entries of the ingress sidecars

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

## P-7 (H-4, the ingress half) A link at the `.tmp` name of an `nc-ingest` output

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
