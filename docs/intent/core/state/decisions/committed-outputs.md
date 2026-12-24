---
node: state
---

# Decision: What a committed savepoint promises about the outputs it counts

## Context

A savepoint header names two outputs it does not contain: `egress_record_offset` and `dlq_record_offset` say how many records of the egress and the dead letters belong to the committed epoch. Restore cuts both sinks to those counts and appends from there. The slots are protected by a Merkle tree and the header by a CRC. For the outputs the header holds a count and nothing else.

Three questions follow, and the answers belong together:

1. **Durability of the bytes.** The counted records must be on the device before the header that counts them. The commit protocol orders this (`NC-CORE-STATE-022`), and `FileSink::sync` calls `fdatasync`. A process that is killed loses nothing the kernel holds, so no `kill -9` test, no probe at the `Sink` seam and no in-memory sink notices a `FileSink` whose `sync` calls nothing.
2. **Durability of the name.** `fdatasync` of a file does not promise that the directory entry of a file just created survives a loss of power. A file sink that never syncs its directory can lose its name while a savepoint that counts its records survives. Restore then fails with `NC-E-SINK-SHORT`: a refusal, never a wrong output, but one that no restart gets past.
3. **Integrity of the bytes.** A bit flipped in the committed part of an output, or a committed part overwritten with zeros, leaves the length as it was. Restore succeeds and the damage stays in the final file.

The evidence is in `gym/card-year/BREAKS.md`: B-063 (question 1), B-010 (question 2) and B-003 (question 3).

## Decision Elements

**Gates**

- **G1, no silent change of a byte of the ABI.** The savepoint header is 128 bytes, of which `112..123` are reserved and verified zero. A field there is a change of `NCSVPT.cpy`, the C header, the `Pod` struct and the layout cross-check, and an image that carries it is refused by every reader that does not know it, those of the two downstream repositories included.
- **G2, sinks are not always files.** `Sink` is a trait. The simulator, tests, benchmarks and embedding programs keep records in memory or only count them. A rule about files belongs to `FileSink`, not to the trait or the committer.

**Weighted criteria**

- **C1, a broken promise is noticed**: major. A test of the engine fails when a sync is left out, moved or sent to the wrong file.
- **C2, cost that does not grow with the run**: major. Per record nothing, per commit a constant.
- **C3, cheap to take back**: major. No format, no trait method and no option that a caller comes to rely on.
- **C4, holds without the caller's help**: moderate. `nc-rust` and an embedding program get the promise without a preparation step.

## Options for durability (questions 1 and 2)

### A. The engine stays as it is; the host prepares the sinks

The design states that `FileSink` makes bytes durable and not names, and that a host which must survive a loss of power creates both files and syncs their directory before `run`, as `gym/card-year` does.

- **C1**: weak. The sync calls stay unwatched in the engine; each host writes its own test.
- **C2**: strong. **C3**: strong. Nothing changes.
- **C4**: weak. The CLI is a host of its own and would need the step. `gym/fraud-velocity`, `zoo/ants`, `zoo/petri` and the quickstart run without it and keep the hole. A host that forgets sees no sign of it.

### B. `FileSink` syncs its directory with its first `sync`; a test of the engine watches the system calls

The sink opens the directory that holds its file when it opens the file. Its first `sync` is `fdatasync` of the file and then `fsync` of that directory; later ones are `fdatasync` alone. A sink whose `sync` failed refuses every later `push`, `sync` and `truncate`, since a retry can report success for records that are lost. A test binary of `nanocrick-core` defines `fsync` and `fdatasync` itself, notes call and file, can refuse a chosen call and makes the others, so it sees what `FileSink` and `FsStorage` ask of the kernel on Linux without a tracer.

- **C1**: strong. **C2**: strong; one directory sync per sink and run, none per record or commit.
- **C3**: strong. Private fields and two branches; no signature changes.
- **C4**: strong. Every caller of `FileSink` has it, one that runs its own loop over the sinks and the `Store` included.
- **What is covered.** The entry of the sink's file in its own directory. Not covered: a directory above it that was just created (`mkdir out`), and a symbolic link to the file that was just created. Both are entries of other directories, and a host that creates them syncs them.
- **What stops working.** A sink's directory must allow opening for reading and `fsync`, as the savepoint's directory already must. A run whose egress or dead letters lie in a directory of mode `0300`, or on a file system that refuses `fsync` of a directory, succeeds without this option and fails with `NC-E-IO` under it, naming the directory: in the first case when the sink opens its file, before any record is processed, in the second at the first CHECKPOINT or the end of input.

### C. `FileSink` writes through the `Storage` seam

`FileSink<S: Storage>` would let the simulator run the shipped sink over `SimStorage` and find sink syncs in its operation log.

- **C1**: moderate. The simulator would see what the sink asks of the seam, and still not what `FsStorage` asks of the kernel, so the test of option B is needed all the same.
- **C2**: strong. **C4**: strong, once the directory sync of option B is added.
- **C3**: weak. A public type gains a parameter. How often a sink is pushed to varies between identical runs of several stages, while the simulator addresses faults by operation index and compares whole logs (sim LLD §4.2), so both would have to change.

## Options for integrity (question 3)

### D. The design says that the bytes are not checked; checking is the host's

The savepoint promises counts and durability. A host that needs more verifies its outputs itself, after the run or at restore. The `Sink` trait is enough for the second: restore calls `truncate(n)` with the committed count before any record is processed, and an error it returns ends the run. A sink that keeps running digests of what it was given, in a file of its own that it syncs before `sync` returns, can compare its first `n` records there.

- No byte, no cost and no caller changes. Damage to committed outputs stays unnoticed by a host that does nothing.

### E. A running digest per sink in the savepoint header

- **What fits.** Twelve reserved bytes hold two CRC-32 values and a 4-byte field that says whether they are present. The field is needed because an image written without digests has zeros there. `layout_version` cannot serve: it names the layout of the slots and drives slot migration (state LLD §6). Two SHA-256 digests do not fit; they would take bytes of the header page that every reader verifies to be zero.
- **What it costs.** Per commit, a CRC over the bytes appended since the last one; a CRC-32 can be continued from its stored value, so nothing else is carried. Per restore, one read of both committed outputs from the first byte, which grows with the run, while the rest of restore is bounded by the size of the state.
- **What it needs beyond the header.** A defaulted `Sink` method that returns the digest of the first `n` records, or nothing for a sink that cannot read back; a header with no digest for such a sink; an error code for the mismatch; and a choice between checking at every restore and only on request.
- **What a CRC-32 shows.** Accidental damage. It does not bind the outputs as the SHA-256 root binds the slots.
- **Callers.** `nc-rust`, `conformance/` and both downstream repositories meet a changed header: images that carry digests are invalid to an older reader. It fails with `NC-E-SAVEPOINT-INVALID` when both images carry digests; when the other image carries none, it selects that one and resumes from the older epoch without a word. Golden export digests change wherever digests are on.

### F. A digest file beside each file sink

`FileSink`, or a second sink type around it, appends one entry per `sync` (record count, running digest) to a file beside the output and checks the committed prefix in `truncate`. This is the host's sink of option D, shipped with the engine.

- No byte of the ABI and no trait method changes, and a sink that is not a file is unaffected. SHA-256 is possible, since the entry has no size limit: each entry can hash the entry before it and the bytes between the two counts.
- Checking everything costs a restore what option E costs. Since each entry covers the bytes between two counts, a restore can also check the last entries only, at a cost that does not grow with the run; that finds a damaged tail and misses older damage. There is one more file per sink to sync before each commit, to cut at restore and to move together with the output.

## Decision

**B for durability and D for integrity.**

B closes questions 1 and 2 where the file is known, costs one directory sync per sink and run, and can be taken back without touching a format or a caller. The first `sync` is the right moment because it precedes the first header that counts a record of the sink, and because `sync` is where the committer is promised durability. The directory is synced whether or not this sink created the file: a file found at open may have been created by a process that was killed before any sync, and its name is then no more durable than that of a file just created.

D leaves question 3 open and says so in the design. Options E and F, which close it in the engine, read the whole committed output at restore to find all damage, and E also spends the last reserved bytes of the header. Whether a restore should cost that is a choice of product, not a repair. If the answer is yes, F comes before E: it needs no change of the ABI, applies only to the pipelines that ask for it, and can later move into the header.

## Known gap: the sidecars of the ingress adapters

A savepoint also counts the bytes of `slab.bin` (`slab_write_offset`). The adapters of `nanocrick-ingress` create the slab, the interner file and the reject file and `fdatasync` them before every CHECKPOINT, but never sync their directory, so these files have the gap of question 2. A sidecar that is missing or short at restore is refused (`NC-E-INPUT-MISMATCH`), so the outcome is again a refusal and not a wrong output. This is read from the code; no test shows it. The files belong to `NC-INGRESS`, and this decision does not close the gap.

## Consequences

- **Output bytes are unchanged.** For every caller the egress, the dead letters, the savepoint files and the exports of a run that succeeds are byte for byte what they are without the directory sync (`NC-CORE-RT-119`).
- **`nc-rust`, `conformance/`, `gym/fraud-velocity`, `zoo/ants`, `zoo/petri`, the quickstart**: one more `fsync` per sink and run, and the requirement on the sink's directory above.
- **`gym/card-year`**: its own preparation of the sinks stays valid and becomes a second line of defence. Its test of the system calls lists the whole sequence of syncs and gains the two directory syncs of each run. Two statements of its designs that a file sink never syncs its directory have to be reworded, and `NC-GYM-CARD-PROOF-833` can then be met by the engine alone; only the exact sequence still shows the card year's own directory sync.
- **`murmuration`**: its native run does not use `Pipeline`; it syncs two `FileSink`s itself and then commits through `Store`. When it moves its pin it gains the directory syncs without a change of its code. Its `wasm32` module has no `FileSink`. **`quantum-bio`** uses no sink and changes nothing.
- **`BarrierInjector`** over a `FileSink`: the first `sync` of the ingress log also makes the log's name durable, and after a failed `sync` it accepts no more records.
- **A sink that is not a file** defines for itself what `sync` makes durable. With a sink that keeps records only in memory, a savepoint outlives the records it counts, and a restart in another process ends in `NC-E-SINK-SHORT` as soon as the count is not zero.
