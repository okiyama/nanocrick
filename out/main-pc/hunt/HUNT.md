# Break hunt, night of 2027-01-01

Revision hunted: `main` at `791b015f`, in a clone of its own (`~/projects/cy-scratch/hunt.nYWK/repo`, detached). Nothing was fixed, committed or pushed. Every command below was run by the hunter on the main PC; `clock.log` said `back 0` at every look. H-9 to H-14 were found by the hunter's two subagents and run again by the hunter from the scripts kept here; the other nine are the hunter's own.

Reproduction scripts are beside this page (`h1/` to `h10/`, `check/`, `race/`, `fz/`). Each takes the path of a clone in which the named packages are built with `cargo build --release`, makes its own directory with `mktemp -d`, and prints what it saw.

## 1. Confirmed breaks, by weight

| Id | Weight | What | Where | Seed or input | How often | Violates |
|---|---|---|---|---|---|---|
| H-1 | high | One JSONL line with 20,000 nested `[` (40 KB) aborts `nc-ingest transcode` with a stack overflow (SIGABRT, 134): no stop line, `.tmp` files left, the unit neither accepted nor rejected. Read by `JsonlSource` inside a `Pipeline`, 5,000 nested `[` (10 kB) abort the process | `crates/nanocrick-ingress/src/json.rs`, `parse_unit` and `from_raw` | `h1/repro.sh REPO 20000`, `h1/hunt_deep.rs`; no seed, the input is three lines | command: 7 of 7 at depth 20,000, 0 of 3 at 1,000, 5,000 and 9,000; pipeline: 3 of 3 at 5,000 with partitions `3` and `1,1,1`, 0 of 3 at 3,000 | `NC-INGRESS-SRC-003`, `NC-INGRESS-CLI-004`, `NC-INGRESS-CLI-005` |
| H-4 | high | `nc-rust savepoint export` writes through a link at `OUT.tmp` into a savepoint image, exit 0; the next `run` refuses the savepoint (`.a and .b both hold epoch 4`, exit 70) | `crates/nanocrick-core/src/savepoint.rs`, `export_with` and `write_synced` | `h4/repro.sh REPO` (symbolic link), `h4/repro.sh REPO hard` (hard link); fixture `g1` | 3 of 3, and 1 of 1 with a hard link | `NC-CORE-STATE-045` |
| H-3 | medium | `nc-rust run --in` a pipe or a FIFO reads no record and exits 0 with `NC-OK`, `records_in` 0; 10,001 records were offered | `crates/nanocrick-core/src/pipeline/io.rs`, `FileSource::open` | `h3/repro.sh REPO`; fixture `g1` | 3 of 3, both forms | `NC-CORE-RT-025` (EOF is reported where none was reached); the order of `NC-CORE-RT-043` refuses nothing but a missing input |
| H-2 | medium | `nc-ingest transcode` that fails at the moment it publishes has already replaced `--out`, and leaves `.tmp` files, with exit 74 | `crates/nanocrick-ingress/src/cli.rs`, `Outputs::publish` | `h2/repro.sh REPO`, four cases | 3 of 3, every case | `NC-INGRESS-CLI-004` |
| H-6 | medium | `nc-rust` aborts (SIGABRT, 134, no stop line) when memory is refused: for the table of `--slots 4294967296`, the largest value it accepts, and for a file of 1 TiB (sparse) at `B.a`, in `run` and in `savepoint export`, also when `B.b` is valid and newer | `crates/nanocrick-core/src/savepoint.rs`, `read_through`; the table's allocation in `state.rs` | `h6/repro.sh REPO`; fixture `g1`; every command under `prlimit --as=8000000000` | 3 of 3, every case | `NC-CORE-RT-041` (a stop line on every exit), `NC-CORE-STATE-074` (a failure to read an image is `NC-E-IO`). B-020 and B-082 are this cause in `card-year` |
| H-9 | medium | `card-year compare DIR --epochs LIST` exits 0 over a run directory that has lost its final state (`sp.a` and `sp.b` gone) when `images/epoch-<last>.img` is an image of another run, with the same or another slot count: neither the `final state is lost` line and exit 1, nor `CARD-E-IMAGE-FOREIGN`. A new way to B-030 (b), which is marked fixed | `gym/card-year/src/proof/compare_cmd.rs:159`, `RunDir::lost` | `h9/repro.sh REPO`; fixtures `short`, `hostile-short` | 3 of 3 by the hunter (`h9/repro.sh`), and 3 of 3 by the subagent for each of four commands | `NC-GYM-CARD-PROOF-732`, `-537`, `-536` |
| H-8 | medium | One flipped bit in the footer of a Parquet file (the row group's row count, 100 to 101) makes `nc-ingest transcode` panic (`index out of bounds`), exit 70 `NC-E-INVARIANT`, with a stop line that counts 0 units. The silent form: another bit of the same byte (100 to 96) and the run exits 0 with `NC-OK` and 96 records; four rows are dropped unreported | `crates/nanocrick-ingress/src/parquet.rs`, `load` and `leaf` (line 298) | `h8/repro.sh` and `h8/drop.sh REPO rows100.parquet` (the file is written by `h8/hunt_pq.rs`); no seed | 3 of 3 each; the panic also with 120 and 8,191 rows, the drop also with 99 | `ingress-design.md` §8, order 10 (a read failure is `NC-E-IO`, 74); `NC-INGRESS-CLI-005` (`units_in` is the units read) |
| H-7 | low | After a power cut the ingress sidecars (`slab.bin`, `interner.bin`, rejects) can be gone while a savepoint survives that names their bytes, when they lie in another directory than the savepoint; every restart then refuses with `NC-E-INPUT-MISMATCH`. Shown on a model of lost directory entries, not by a real power cut | `crates/nanocrick-ingress/src/engine.rs`, `restore_sidecar` and `sync` | `h7/hunt_slabdir.rs` (a test to copy into a clone); no seed | 3 of 3 on the model; the control with the sidecars beside the savepoint passes | `ingress-design.md` §5 *Durability* (“a savepoint names only durable slab bytes”). B-010 is this shape for the sinks |
| H-5 | low | `nc-rust run` accepts one path for two of its files and destroys one of them: egress and dead letters in one file (exit 0, and cut to the dead letters' length by a resume), the input as egress (input emptied, exit 74), a savepoint image as egress or dead letters (exit 0, the sink's records gone) | `crates/nanocrick-cli/src/cli.rs`, `run_timed`; `crates/nanocrick-core/src/pipeline/io.rs` | `h5/repro.sh REPO`; fixture `g1` | 3 of 3, every case | no requirement forbids it: the order of `NC-CORE-RT-043` has no such check. `BREAKS.md` B-021 is the same cause one level up, in `card-year` |
| H-15 | low | `nc-rust savepoint export` beside a run that commits says `NC-E-SAVEPOINT-INVALID (exit 65): sp: no valid savepoint in .a or .b`, although one of the two files holds a committed image at every moment: 527 of 2,624 exports beside a run of 12,000 commits (one every 24 ms, 131,072 slots); the export after the run exits 0. A false failure of a reader; no wrong bytes were seen | `crates/nanocrick-core/src/savepoint.rs`, `scan` and `select` (read `.a`, then `.b`, once each) | `race/race.py NC_RUST WORKDIR 12000 131072`; stream from `random.Random(1)` | 3 of 3 runs: 527 of 2,624, 781 of 2,016 and 472 of 2,246 exports | `NC-CORE-STATE-038` ("selecting the latest valid savepoint file"); AGENTS.md invariant 2 ("a committed image is a plain file any reader may `mmap` read-only"). No line speaks of a reader beside a writer in place |
| H-10 | low | `card-year compare --epochs all` or `--epochs 3`, and `run --kill-seed`, fail with `NC-E-INPUT-MISSING` (exit 66; the kill run exit 1) over a run directory whose `ingress.bin` is a relative symbolic link; `run`, `check-stream` and `compare --epochs last` accept it. A false failure, not a false pass | `gym/card-year/src/proof/rundir.rs:224`, `link_stream` | `h10/repro.sh REPO`; fixture `short` | 3 of 3 by the hunter (`h10/repro.sh`: `all`, `3` and the kill run each time); by the subagent 6 of 6, 4 of 4, 1 of 1 | `NC-GYM-CARD-ENGINE-RUN-159`, `NC-GYM-CARD-PROOF-222` |
| H-11 | low | `card-year check DIR` passes in silence (`violations 0`, exit 0) when `images/epoch-8.img` and `sp.b` are two valid images of epoch 8 of this run that differ (the kept one changed in a cut statement and sealed again): V18 is judged against `sp.b` alone; with `sp.b` moved away the same directory fails V18 | `gym/card-year/src/proof/check_cmd.rs:51` (`max_by_key` takes the last of equal epochs) and `:199-216` | `check/r4_two_images.sh`; fixture `short` | 3 of 3 by the hunter, 3 of 3 by the subagent | no line says what holds for two images of one epoch (`NC-GYM-CARD-PROOF-185` says "the latest of them"); for `sp.a` and `sp.b` of one epoch `NC-GYM-CARD-PROOF-1016` refuses |
| H-12 | low | A link that leads nowhere at the latest kept image (`images/epoch-8.img`) ends `card-year check DIR` with `NC-E-INPUT-MISSING`, exit 66, and no judgement; an empty file at that name gives the judgement, a failed check and exit 1 | `check_cmd.rs:207-208` (only exit 65 becomes the failed check) | `check/r1_kept_link.sh`; fixture `short` | 3 of 3 by the hunter, 3 of 3 by the subagent | `NC-GYM-CARD-PROOF-1157` |
| H-13 | low | A stray name in `images/` that parses as a number (`epoch-07.img`, `epoch-+7.img`) ends `card-year check DIR` with exit 66 about `images/epoch-7.img`, a file that never existed | `gym/card-year/src/proof/check.rs:1085`, `kept_epochs` (`parse::<u64>()` takes leading zeros and `+`) | `check/r2_kept_name.sh`; fixture `short` | 3 of 3 by the hunter, 3 of 3 by the subagent | `NC-GYM-CARD-PROOF-030` (the names `run` writes), `-1157` |
| H-14 | low | A FIFO given as `--previous`, as the IMAGE operand or as `--manifest` holds `card-year check` for ever (124 from `timeout 5`): three new ways to the open part of B-103 | `gym/card-year/src/proof/image.rs:99` (`read_file`), `report_cmd.rs:21` (`manifest_file`) | `check/r3_fifo.sh`; fixture `short` | 3 of 3 by the hunter, 3 of 3 by the subagent | as B-103: a refusal that names the file (`NC-GYM-CARD-PROOF-985` is what `run` does) |

Weights: *high* is a crash or the loss of a savepoint from input or a directory a user can plausibly have; *medium* is a wrong exit status or a broken promise on a failure path; *low* needs an operator's mistake on the command line.

None of these is in `gym/card-year/BREAKS.md` (B-001 to B-107 at `791b015f`, B-108 to B-111 on `cc/v5`). B-076 (`card-year export` writes through a link into a run's file) and B-021 (`card-year` accepts one path twice) are the nearest; H-4 and H-5 are the same shapes in the engine's own command, which the card year's guards do not cover. H-9 is a new way to B-030 (b), which is marked fixed, and H-14 gives three ways to the open part of B-103 that its entry does not list.

## 2. Proposed entries

The entries use the form of `proof-design.md` §12.1. For the entries of class engine `Claim` is `none`: the card year's claims R1 to R11 rest on `card-year`, not on `nc-ingest` or on `nc-rust` called by hand. H-9 to H-14 are of class harness; H-9 touches the sentence that B-030 names.

```
## H-1 One JSONL line of deeply nested brackets aborts `nc-ingest` with a stack overflow
- Class: engine (ingress)
- Status: open
- Claim: none of R1 to R11; `NC-INGRESS-SRC-003`, `NC-INGRESS-CLI-004`, `NC-INGRESS-CLI-005`
- Found by: the break hunt of 2027-01-01, by reading `json.rs`, at 791b015f
- Reproduce: `cargo build --release -p nanocrick-ingress`, then
  `printf 'layout: 1\nfields:\n  category_code: { from: c }\n' > map.yaml`,
  `python3 -c "n=20000; print('{\"c\":7}'); print('{\"c\":8,\"x\":'+'['*n+']'*n+'}'); print('{\"c\":9}')" > deep.jsonl`,
  `prlimit --core=1:1 target/release/nc-ingest transcode --mapping map.yaml --in deep.jsonl --format jsonl --out out.bin --rejects rej.jsonl`
  (`h1/repro.sh REPO 20000` does the same; `prlimit` keeps WSL from writing a 400 MB dump to `C:`)
- What happened: expected exit 0 with three units read, two or three records and at most one reject `invalid_json`, and one JSON stop line. Observed `thread 'main' has overflowed its stack`, `fatal runtime error: stack overflow`, SIGABRT (exit 134), no stop line, and `out.bin.tmp` and `rej.jsonl.tmp` left beside the outputs. The mapping does not read the nested member. Depth 1,000, 5,000 and 9,000 pass (exit 0, three records); the resident memory grows with the square of the depth (5 MB at 1,000, 31 MB at 5,000, 388 MB at 20,000). A nested object `{"a":{"a":…}}` of the same depth does the same. Seven runs of seven at depth 20,000.
- Root cause: `parse_unit` reads a unit as a `serde_json` `RawValue`, which has no depth limit, and `from_raw` then converts it by calling itself once for each level, parsing the rest of the text again at each level (`from_str::<Vec<Box<RawValue>>>`). The depth of the recursion is the depth of the input, and the work is quadratic in it.
- Fix: none yet. One sentence: convert without recursion, or count the depth in `from_raw` and reject a unit beyond a stated depth as `invalid_json`, and state that depth in `ingress-design.md`.
- Inside a pipeline (`h1/hunt_deep.rs`, copied to `crates/nanocrick-ingress/tests/`; `HUNT_DEPTH=5000 HUNT_PART=3 prlimit --core=1:1 target/release/deps/hunt_deep-* --nocapture`): the same line read by `JsonlSource` as the source of a `Pipeline` aborts the process from 5,000 nested brackets on, a line of 10 kB: `thread '<unknown>' has overflowed its stack`, exit 134, with partition `3` and with `1,1,1`; depths 100 to 3,000 end well (`records_in 7 epochs 3`). Three runs: 3 of 3 aborts at 5,000 with each partition, and in the first run also at 9,000 and 20,000. The thread that pulls has a smaller stack than the main thread of `nc-ingest`, and a restart reads the same line again, so the pipeline cannot get past it
- Guard: none
```

```
## H-4 `nc-rust savepoint export` overwrites a savepoint image through a link at `OUT.tmp`
- Class: engine
- Status: open
- Claim: none of R1 to R11; `NC-CORE-STATE-045`. B-076 is this shape in `card-year export`, whose guard does not reach the engine's command
- Found by: the break hunt of 2027-01-01, by reading `savepoint.rs`, at 791b015f
- Reproduce: `cargo build --release -p nc-cli -p nanocrick-datagen`, then in an empty directory
  `nc-datagen emit g1 --out g1.bin`,
  `nc-rust run --in g1.bin --out o.bin --dlq d.bin --savepoint sp --profile account --layout fraud_auth --slots 3000 --operators fraud.spend,fraud.velocity,fraud.geo --partition 3`,
  `ln -s sp.a export.bin.tmp` (or `ln sp.a export.bin.tmp`),
  `nc-rust savepoint export sp --out export.bin`, and the `run` command again (`h4/repro.sh REPO [hard]`)
- What happened: expected the export to refuse, or to write a file of its own; `NC-CORE-STATE-045` says the command never writes `B.a` or `B.b`. Observed exit 0. Before: `sp.a` holds epoch 3 (SHA-256 `fff3523a…`), `sp.b` epoch 4 (`5ccee3ef…`). After: `sp.a` has the bytes of `sp.b`, and `export.bin` is the link to `sp.a` (or, with a hard link, the same file as `sp.a`). The next `run` ends with `NC-E-INVARIANT (exit 70): sp: .a and .b both hold epoch 4`: the savepoint cannot be restored until a file is removed by hand. Had `sp.a` been the newer image and the export been of an older run, the newest commit would be gone without a word. Three runs of three, and one with a hard link. `nc-ingest` writes its outputs in the same way: with `ln -s victim out.bin.tmp`, `nc-ingest transcode … --out out.bin` exits 0, `victim` holds the records and `out.bin` is the link (once, by hand). A run's own creation commit does not do it: with `sp.a.tmp` and `sp.b.tmp` links to `victim`, `nc-rust run` exits 0, both images are plain files and `victim` is untouched (once, by hand).
- Root cause: `export_with` compares the resolved path of `--out` with the four names of `NC-CORE-STATE-046`, and then `write_synced` opens `F.tmp` with create and truncate, which follows a symbolic link and writes into a hard-linked file. The name `F.tmp` is never compared with anything, and the file is not created exclusively.
- Fix: none yet. One sentence: create the temporary file exclusively under a name of its own (`O_EXCL`, refusing one that exists), as `card-year export` does since B-076, and say so in `NC-CORE-STATE-046`.
- Guard: none
```

```
## H-3 `nc-rust run` reads nothing from a pipe or a FIFO and reports success
- Class: engine
- Status: open
- Claim: none of R1 to R11; `NC-CORE-RT-025` (an end of input is reported that was never reached)
- Found by: the break hunt of 2027-01-01, by reading `pipeline/io.rs`, at 791b015f
- Reproduce: `nc-datagen emit g1 --out g1.bin`, then
  `cat g1.bin | nc-rust run --in /dev/stdin --out o.bin --dlq d.bin --savepoint sp --profile account --layout fraud_auth --slots 3000 --operators fraud.spend,fraud.velocity,fraud.geo --partition 3`;
  the same with `mkfifo ff; cat g1.bin > ff &` and `--in ff` (`h3/repro.sh REPO`)
- What happened: expected the 10,001 records to be read (54 out, 10 dead letters, 4 epochs, as from the regular file), or a refusal. Observed exit 0, `{"code":"NC-OK","records_in":0,…,"stop":"end_of_input"}`, empty egress and dead letters, no savepoint. A script that feeds the engine through a pipe sees a clean run that did nothing. Three runs of three for each form.
- Root cause: `FileSource::open` takes the length of the input from `metadata().len()` at open, which is 0 for a pipe, a FIFO or a character device, and refuses only a directory. The source then reports end of input at record 0 without reading.
- Fix: none yet. One sentence: refuse an input that is not a regular file with `NC-E-USAGE`, or read such an input to its end instead of trusting its length; either way the order of `NC-CORE-RT-043` and `runtime-design.md` §7 should name the case.
- Guard: none
```

```
## H-2 `nc-ingest transcode` that fails while it publishes has already replaced `--out`
- Class: engine (ingress)
- Status: open
- Claim: none of R1 to R11; `NC-INGRESS-CLI-004`
- Found by: the break hunt of 2027-01-01, by reading `ingress/cli.rs`, at 791b015f
- Reproduce: `h2/repro.sh REPO`. Its first case: a mapping with `coat_check: true`, `mkdir -p t1/sdir; printf OLD > t1/out.bin`,
  `nc-ingest transcode --mapping mapc.yaml --in small.jsonl --format jsonl --out t1/out.bin --rejects t1/rej.jsonl --slab t1/sdir`
- What happened: expected exit 74 with `t1/out.bin` still holding `OLD` and no `.tmp` file. Observed exit 74 (`t1/sdir: Is a directory`), `t1/out.bin` replaced by the 384 bytes of the new records, and `t1/sdir.tmp` and `t1/rej.jsonl.tmp` left. The other cases give two flags one path: `--out X --rejects X` and `--out X --slab X` exit 74 (`No such file or directory`) with `X` published as the record file; `--slab S --rejects S` exits 74 with `o.bin` published and `S` holding the rejects. Three runs of three, each case.
- Root cause: `Outputs::publish` takes the list of temporary files out of `self` and renames them one after another. When a rename fails, the earlier ones are already in place and `discard()` finds an empty list, so nothing is removed. Nothing compares the output paths with each other, so two outputs share one `.tmp` and the second rename finds it gone.
- Fix: none yet. One sentence: check before writing that the output paths are distinct and that none names a directory, and on a failed rename remove the temporary files that remain; a publish of several files cannot be atomic, and `NC-INGRESS-CLI-004` should say which file is renamed last.
- Guard: none
```

```
## H-6 `nc-rust` aborts without a stop line when the memory for the table or for an image file is refused
- Class: engine
- Status: open
- Claim: none of R1 to R11; `NC-CORE-RT-041`, `NC-CORE-STATE-074`. B-020 and B-082 are this cause in `card-year`, which since then asks for its memory in a way that can be refused; the engine's own command does not
- Found by: the break hunt of 2027-01-01, at 791b015f
- Reproduce: `h6/repro.sh REPO`. Its cases, each under `prlimit --as=8000000000` so that nothing can be filled or written:
  `nc-rust run … --slots 4294967296`; and, after a run that left `sp.a` (epoch 3) and `sp.b` (epoch 4),
  `rm sp.a; truncate -s 1T sp.a`, then `nc-rust savepoint export sp --out x.bin` and the `run` command again
- What happened: expected a named refusal with the JSON stop line (`NC-CORE-RT-041`: on every process exit), `NC-E-IO` for an image that cannot be read (`NC-CORE-STATE-074`), and a run that resumes from the valid `sp.b`. Observed `memory allocation of 274877906944 bytes failed` for the table and `memory allocation of 1099511627776 bytes failed` for the image, SIGABRT (exit 134), no stop line, in `run` and in `savepoint export`. No file was created or changed. `savepoint verify sp.a` on the same file refuses as asked: `NC-E-IO (exit 74): sp.a: out of memory`. With the file removed the run resumes from `sp.b`. Three runs of three. Not run without the limit: the machine has 26 GB, and a kernel that granted the memory would let the run start to write a 256 GiB image.
- Root cause: `read_through` reads an image with `vec![0u8; len]`, `len` being the length of the file, before any look at its header, and `StateTable::new` collects the table into one allocation that cannot be refused either; Rust aborts the process when such an allocation fails. `verify` and `inspect` read with `std::fs::read`, which asks in a way that can be refused.
- Fix: none yet. One sentence: read the header page first and refuse a file whose length differs from the one its header gives, then ask for the image and for the table with `try_reserve_exact` and report a refusal as `NC-E-IO`.
- Guard: none
```

```
## H-7 After a power cut the ingress sidecars can be gone while the savepoint that names their bytes survives
- Class: engine (ingress)
- Status: open
- Claim: none of R1 to R11; the sentence of `ingress-design.md` §5 that a savepoint names only durable slab bytes. B-010 is this shape for the sinks' directory entries
- Found by: the break hunt of 2027-01-01, by reading `engine.rs`, shown on a model of lost directory entries at 791b015f: not a real power cut
- Reproduce: copy `h7/hunt_slabdir.rs` to `crates/nanocrick-ingress/tests/`, then
  `cargo test -p nanocrick-ingress --test hunt_slabdir -- --nocapture --test-threads 1`.
  The test runs the fraud chain over a `JsonlSource` with coat check, interner and rejects file to epoch 3 through a `Storage` that notes every name created and every directory synced; the cut removes each file whose directory was not synced after its creation; then the run is started again
- What happened: expected nothing lost and a restart that goes on from epoch 3. With the sidecars in another directory than the savepoint: `lost ["interner.bin", "rejects.jsonl", "slab.bin"]`, restart `NC-E-INPUT-MISMATCH` (the slab holds 0 bytes, the position needs more). The savepoint is valid and cannot be resumed; the blobs its alerts point at are gone. The control, with the sidecars beside the savepoint, loses nothing and restarts (`Ok(6)`): there the directory sync of the savepoint's own creation commit covers the names by accident of place. The sinks were created and their directory synced beforehand, so that B-010 plays no part.
- Root cause: `restore_sidecar` creates each missing sidecar (`OpenMode::CreateTruncate`) and the adapter `fdatasync`s the files before every CHECKPOINT (`NC-INGRESS-BAR-006`), but nothing ever calls `Storage::sync_dir` on their directory, and no requirement asks for it.
- Fix: none yet. One sentence: in `restore_sidecar`, after creating a sidecar, sync its parent directory through the `Storage`, and add the requirement beside `NC-INGRESS-RST-007`.
- Guard: none. `nanocrick-dst` runs no coat-check source under a storage that loses writes (its one slab test flips a bit).
```

```
## H-8 One flipped bit in a Parquet footer makes `nc-ingest` panic, or drop rows with exit 0, instead of reporting a damaged file
- Class: engine (ingress)
- Status: open
- Claim: none of R1 to R11; `ingress-design.md` §8 (any read failure is `NC-E-IO`, exit 74), `NC-INGRESS-CLI-005`
- Found by: the break hunt of 2027-01-01, by reading `parquet.rs`, at 791b015f
- Reproduce: write the file with `h8/hunt_pq.rs` (`HUNT_PQ_OUT=DIR cargo test -p nanocrick-ingress --test hunt_pq`: 100 rows, four required columns, one of them `INTEGER(32,false)`), then `h8/repro.sh REPO DIR/rows100.parquet`. The script flips bit 1 of footer byte 231, the row count of the row group (zigzag 100, `C8 01`, becomes 101, `CA 01`), and runs
  `nc-ingest transcode --mapping m.yaml --in flip.parquet --format parquet --out flip.bin --rejects flip.rej`
- What happened: expected a named error for a file that cannot be decoded (`NC-E-IO`, or `NC-E-INGEST-SCHEMA`), as a damaged footer or a short column chunk gives. Observed `thread 'main' panicked at crates/nanocrick-ingress/src/parquet.rs:298:42: index out of bounds: the len is 100 but the index is 100`, then `NC-E-INVARIANT (exit 70): panic` and a stop line with `"units_in":0,"records_out":0` although 100 rows had been read. The mapping reads only the int64 column `k`; the panic is in the unsigned column `u`, which no field names. No `.tmp` file is left. Three runs of three; the same with the count changed to 120 and to 8,191; changing the other five places of the value 100 in the footer changes nothing. Not tested: the same file under `ParquetSource` in a pipeline, where the panic is on a stage thread.
- The silent form (`h8/drop.sh REPO DIR/rows100.parquet`, 3 of 3): flip bit 3 of the same byte instead (the row count becomes 96, `C0 01`) and map only the signed column `k`: exit 0, `NC-OK`, `"units_in":96,"records_out":96,"rejects":0`, an empty rejects file; the first 96 records are those of the undamaged file and rows 97 to 100 are gone without a word. The column chunks and their page headers still say 100 values. With the row count 99 (`C6 01`) it is 99 records, exit 0. No requirement names a row count that disagrees with the columns; `NC-INGRESS-SRC-005` says the source reads each row group's rows
- With one signed column and no unsigned one (`k100.parquet`, written by `h8/hunt_pq.rs`; `h8/k.sh REPO k100.parquet`, once): a row count of 101 or 120 gives exit 0, `"units_in":101` or `120`, 100 records, and 1 or 20 reject lines `{"source_index":100,"reason":"missing_field","target":"primary_value"}` and on, for rows that are not in the file; 99 gives 99 records and exit 0. Changing the file's own row count or a column's value count in the footer changes nothing in the output
- Every one-bit flip of the footer (`h8/sweep.py NC_INGEST rows100.parquet WORKDIR footer`, 2,328 flips, one run): 1,113 named errors with exit 65 and 81 with exit 74; 1,112 with the undamaged output; 18 panics with exit 70 (10 at `parquet.rs:298`, 8 inside the `parquet` crate, `file/metadata/mod.rs:1043`); and 4 with exit 0 and fewer rows: 96, 68, 36 and 0 of 100. A sweep of the whole file was cut by its time limit at byte 1,288 of 2,432: more panics, at `parquet.rs:311` and `:319` and in the crate's `column/reader/decoder.rs:374`, after flips in page headers (`w/pq-sweep-all-cut.log`)
- Root cause: `load` takes the number of rows from the row group's metadata and the values from the column chunks, and never compares them (`rows_left = rows` whatever `read_records` returned). `leaf` then indexes `v[i]` for unsigned, boolean, float and double columns; for signed, string and byte columns it uses `.get(i)`, so that a missing value becomes a null and not a panic.
- Fix: none yet. One sentence: in `load`, refuse a row group whose columns do not hold `num_rows` records with `NC-E-IO` naming the row group.
- Guard: none
```

```
## H-5 `nc-rust run` accepts one path for two of its files and destroys one of them
- Class: engine
- Status: open
- Claim: none of R1 to R11. B-021 is this cause in `card-year`, guarded there; the engine's command has no such check and no requirement asks for one
- Found by: the break hunt of 2027-01-01, at 791b015f
- Reproduce: `h5/repro.sh REPO`. Its case A: `nc-rust run --in g1.bin --out x.bin --dlq x.bin --savepoint spA …` twice
- What happened: A, `--out` and `--dlq` one file: exit 0, `NC-OK`, 54 out and 10 dead letters, and `x.bin` holds 8,192 bytes of both mixed; the same command again (a resume at the last epoch) exits 0 and leaves 1,280 bytes, the dead letters' length. B, `--out` is the input: the input is emptied, exit 74 `failed to fill whole buffer`. C, `--out` is `sp.a` of the run's own savepoint: exit 0, `records_out` 54, and the file is a savepoint image; the egress is gone. D, `--dlq` is `sp.b`: exit 0, the dead letters are gone. Three runs of three. `nc-ingest` has no such check either (each run once, by hand): `transcode --out` naming its own `--in`, and `--rejects` naming the mapping, replace that file with exit 0; `emit --out` naming the egress file or the slab replaces it with exit 0, and the slab's blobs are gone.
- Root cause: `run_timed` opens `--in`, `--out`, `--dlq` and the savepoint's files without comparing what they name. The sinks are opened for appending and truncated at restore; the savepoint's first commit replaces its file by rename.
- Fix: none yet. One sentence: compare the files by device and file number at start, as `card-year` does for B-021, and refuse with `NC-E-USAGE`.
- Guard: none
```

```
## H-9 `compare --epochs LIST` passes a run that has lost its final state when another run's image lies at the last epoch's name
- Class: harness
- Status: open
- Claim: the sentence "equal to the oracle at every barrier", as in B-030; a new way to reach B-030 (b), fixed in `0a9f919`
- Found by: the break hunt of 2027-01-01 (its subagent on `compare`), at 791b015f
- Reproduce: `~/projects/slot.sh bash h9/repro.sh REPO`. In short: `card-year run --fixture short --dir a`; `card-year run --fixture hostile-short --dir b`; `rm a/sp.a a/sp.b; mkdir a/images; cp b/sp.<the file with epoch 9> a/images/epoch-9.img`; `card-year compare a --epochs 1`
- What happened: `epochs compared: 1   (1)`, `egress and dead letters are equal over their whole length`, exit 0; the same for `--epochs 1,2,3,4,5,6,7,8` and with an image of another slot count (202, not 1,609) at that name. On the same directory `check` exits 66 (`no savepoint image`) and `compare --epochs 9` exits 65 (`CARD-E-IMAGE-FOREIGN: the image of epoch 9 is of another run: its run tag is c29e832874162bdb, the manifest gives 890f95caddda8eb3`). Controls: no kept image, or a damaged one, gives `the run directory holds no valid image of epoch 9, the last the run committed: its final state is lost`, exit 1
- Root cause: `RunDir::lost` (`compare_cmd.rs:156-162`) takes any self-consistent image whose header says the last epoch (`Image::read(..)` and `image.header.epoch_id == last`) and does not ask whether it belongs to the run; `RunDir::read` and `RunDir::in_pair` do (`run_tag_note`, `image::check_belongs`). The guard of B-030 (b) has no kept foreign image.
- Fix: none yet. One sentence: judge the kept image of the last epoch in `lost()` through `self.read(..)` or `check_belongs`, so a foreign image is refused with `CARD-E-IMAGE-FOREIGN`.
- Guard: none
```

```
## H-10 `compare --epochs all` and a kill run fail over a run directory whose `ingress.bin` is a relative symbolic link
- Class: harness
- Status: open
- Claim: none is made falsely: the commands fail where `NC-GYM-CARD-ENGINE-RUN-159` and `NC-GYM-CARD-PROOF-222` say they work
- Found by: the break hunt of 2027-01-01 (its subagent on `compare`), at 791b015f
- Reproduce: `~/projects/slot.sh bash h10/repro.sh REPO`. In short: `card-year run --fixture short --dir d`; `mv d/ingress.bin d/stream.bin; ln -s stream.bin d/ingress.bin`; `card-year compare d --epochs all`
- What happened: `card-year: NC-E-INPUT-MISSING: d/compare.tmp/ingress.bin: No such file or directory (os error 2)`, exit 66, also for `--epochs 3`; `card-year run --dir d --kill-seed 1 --kills 2` prints `failed: the reference run exited with 66: NC-E-INPUT-MISSING: d/kill-1-2/reference/ingress.bin: …`, exit 1. `run --dir d` (same digest), `check-stream d` and `compare d --epochs last` exit 0; with an absolute link `compare --epochs all` compares 9 epochs, exit 0
- Root cause: `link_stream` (`rundir.rs:221-227`) calls `std::fs::hard_link` on `ingress.bin`, which links the symbolic link itself, so a relative target is looked for in `compare.tmp/` or `kill-*/reference/`. Its other callers (`determinism.rs`, `external.rs`, `barriers.rs`, `engine_attacks/pair.rs`, `measure/native.rs`, `matrix.rs`) were not run.
- Fix: none yet. One sentence: resolve `ingress.bin` (`std::fs::canonicalize`) before linking it.
- Guard: none
```

```
## H-11 `check` judges V18 against `sp.b` alone when a kept image of the same earlier epoch differs from it
- Class: harness
- Status: open
- Claim: none is made falsely by a run of its own; the judge reads two differing valid images of one epoch and says nothing
- Found by: the break hunt of 2027-01-01 (its subagent on `check`), at 791b015f
- Reproduce: `CY=REPO/target/release/card-year ~/projects/slot.sh bash check/r4_two_images.sh EMPTY-DIR`: `run --fixture short --dir d --keep-images all`; add 1 to `STATEMENT.purchases` of slot 49 in `d/images/epoch-8.img` and seal the file again (leaves, root, header CRC; Python in the script); `card-year check d`; `mv d/sp.b away; card-year check d`
- What happened: first `violations 0`, `judged the state at epoch 9 …`, exit 0; without `sp.b`, `violations 1`, `failed: V18: epoch 9, slot 49, field purchases: expected 72901, found 72900`, exit 1. Only this direction was run; by the code a sealed wrong `sp.b` would in the same way hide what the kept image shows
- Root cause: `max_by_key` over `others` returns the last of the images with the greatest earlier epoch, and the savepoint file is pushed after the kept image.
- Fix: none yet. One sentence: when the latest kept image and the other savepoint file hold one epoch, require equal state roots or judge V18 against both.
- Guard: none
```

```
## H-12 A link that leads nowhere at the latest kept image ends `check` with 66 and no judgement
- Class: harness
- Status: open
- Claim: none; `NC-GYM-CARD-PROOF-1157` (print the judgement, name the file in a failed check, exit 1)
- Found by: the break hunt of 2027-01-01 (its subagent on `check`), at 791b015f
- Reproduce: `check/r1_kept_link.sh`: `run --fixture short --dir d --keep-images all; rm d/images/epoch-8.img; ln -s /nonexistent/nothing d/images/epoch-8.img; card-year check d`
- What happened: nothing on standard output, `card-year: NC-E-INPUT-MISSING: d/images/epoch-8.img: no such file`, exit 66. With an empty file at the name: the judgement, `failed: expected a valid image, found d/images/epoch-8.img: not a valid savepoint image: TooShort`, exit 1. A directory at the name gives `NC-E-IO`, exit 74 (once)
- Root cause: only an error with exit 65 becomes the failed check; the 66 that `named()` makes for a file it cannot open is returned as the command's error.
- Fix: none yet. One sentence: treat a name that `kept_epochs` listed and that cannot be opened as the failed check of an invalid image.
- Guard: none
```

```
## H-13 A stray name in `images/` that parses as a number makes `check` refuse over a file that never existed
- Class: harness
- Status: open
- Claim: none
- Found by: the break hunt of 2027-01-01 (its subagent on `check`), at 791b015f
- Reproduce: `check/r2_kept_name.sh`: `run --fixture short --dir d --keep-images 1,2,3; card-year check d` (exit 0); `: > d/images/epoch-07.img; card-year check d`
- What happened: nothing on standard output, `card-year: NC-E-INPUT-MISSING: d/images/epoch-7.img: no such file`, exit 66; the same with `epoch-+7.img`. Expected: the name is ignored (exit 0 as before) or is the failed check of `NC-GYM-CARD-PROOF-1157`
- Root cause: `kept_epochs` takes every name whose middle `parse::<u64>()` accepts, and the path is then built from the number.
- Fix: none yet. One sentence: take a name only when `format!("epoch-{id}.img")` equals it.
- Guard: none
```

```
## H-14 A FIFO as `--previous`, as IMAGE or as `--manifest` holds `check` for ever
- Class: harness
- Status: open
- Claim: none; three ways to the open part of B-103 that its entry does not list
- Found by: the break hunt of 2027-01-01 (its subagent on `check`), at 791b015f
- Reproduce: `check/r3_fifo.sh`: `run --fixture short --dir d; mkfifo f; timeout 5 card-year check d --previous f; timeout 5 card-year check f --manifest d/ingress.manifest; timeout 5 card-year check d/sp.a --manifest f`
- What happened: 124 from `timeout` each time; `check d --previous DIRECTORY` exits 74 at once
- Root cause: `read_file` opens the path without looking at its kind, and `manifest_file` reads it whole with `std::fs::read` (so `--manifest /dev/zero` reads until memory is gone: exit 74 `out of memory` under `ulimit -v 1500000`, not run without the limit).
- Fix: none yet. One sentence: look at the kind of the file before opening it, as `run/kind.rs::input` does for the inputs of a run.
- Guard: none
```

```
## H-15 `savepoint export` beside a committing run finds no valid savepoint
- Class: engine
- Status: open
- Claim: none of R1 to R11; `NC-CORE-STATE-038`, and the sentence that a committed image is a file any reader may open
- Found by: the break hunt of 2027-01-01, at 791b015f
- Reproduce: `~/projects/light.sh python3 race/race.py REPO/target/release/nc-rust WORKDIR 12000 131072`. It writes a stream of 12,000 pairs of one record and one CHECKPOINT, starts `nc-rust run … --slots 131072 --partition 3` on it and, while that runs, calls `nc-rust savepoint export sp --out x.bin`, `savepoint verify sp.a` and `savepoint verify sp.b` in turn
- What happened: the run exits 0 with `"epochs_committed":12000`. Of 2,624 exports beside it 2,086 exit 0, 11 exit 66 before the first commit, and 527 exit 65 with `nc-rust: NC-E-SAVEPOINT-INVALID (exit 65): sp: no valid savepoint in .a or .b`. `verify` of one file says `Root` in about four of ten calls, which is the commit in place at work and no finding. The export after the run exits 0. Expected: once both files exist, every export gives a committed image, because the run never writes the file that holds its latest commit
- Root cause: `scan` reads `.a` and then `.b`, each once, and `select` reports `no valid savepoint` when neither validates; when the read of `.a` falls into a commit to `.a` and the read of `.b` into the next commit, which is to `.b`, both are torn for the reader. The exported bytes are validated, so a torn image is never given out: the failure is the whole harm.
- Fix: none yet. One sentence: when both files exist and neither validates, read the pair again a bounded number of times before reporting `NC-E-SAVEPOINT-INVALID`.
- Guard: none
```

## 3. Suspicions not confirmed, and what held

Not confirmed, still open:

- **A header with `epoch_id` 0 and a valid CRC** skips the barrier check of `check_ingress` (`if h.epoch_id > 0`). No commit writes such an image; only a forged file reaches it.
- **Named kill points are tried in one partition only.** `conformance/runner/src/crash.rs` runs the seven named fault points with `--partition 3` and recovers with `3`; only the random loop changes partition, and a loop in which no kill lands after the first commit still passes. `NC-DST-CONF-023` and `-040` ask for no more, so this is a gap and not a break. `fz.py` with `FZ_FAULT_BIN` covers it (below).

Tried, and the engine held (each run by the hunter; scripts beside this page, logs under the scratch directory `w/`):

- `fz/fz.py`, differential runs of `nc-rust` over hostile streams (malformed and regressing barriers, epochs up to 2^64−1, END_OF_STREAM in the middle, every dead-letter reason, truncated tails; fraud and tally chains; native and C operators; `--verify-ownership`): a reference run, four variants, three chains of `--stop-at-epoch` restarts per case. Seeds 52000000..: 450 cases, 5,485 runs, no failure (stopped by its time limit). With kills at the seven named fault points of the `fault-inject` build, garbage appended to the sinks, and restarts under another partition, seeds 53000000..: 600 cases, 7,202 runs, no failure (complete). With tables of up to 2^20 slots (`FZ_BIG=1`), seeds 54000000..: 150 cases, 2,178 runs, no failure (complete). No difference in egress, dead letters, export or summed counters.
- `hdr/hdr.py`: 2,436 commands over savepoint headers with a valid CRC and one hostile field: no panic, signal or timeout. `w/u/len.py`: 46 images of odd length or slot count: no panic.
- `full/full.sh`: a full disk (tmpfs of 180 to 660 kB in a private mount namespace), 17 sizes, partitions `3` and `1,1,1`: `NC-E-IO` exit 74 every time it does not fit, and the next run on a grown file system gives the reference files.
- `nc-rust` under `ulimit -n` 6, 7, 8 and `card-year run|check|compare|export --fixture short` under `ulimit -n` 3 to 20: named errors below the need, right digest above, and a rerun after every failure gives the reference digest.
- `nc-ingest`: 30 RFC 3339 strings and 36 number spellings (every result as `NC-INGRESS-MAP-003` to `-009` say); hostile mapping files (depth 20,000, alias bomb, duplicate keys, tags: all `NC-E-MAPPING`); a FIFO, a process substitution and `/dev/null` as `--in` (read correctly); a top-level key `nanocrick` beside a value 128, 200 and 5,000 deep (still `reserved_key`: `tried-reserved-key/repro.sh`).
- `nc-ingest` line splitting, 13 files by hand (no final line feed, `\r\n`, a lone `\r`, a byte-order mark on the first and on a later line, two objects on a line, NUL bytes, lines of blanks, a repeated key, vertical tab, form feed, U+00A0 and U+2028, an empty file): every result as `NC-INGRESS-SRC-001` to `-004` and `NC-INGRESS-MAP-013` say.
- `ichain/hunt_ingest_chain.rs` (a test beside the ingress crate's own): a `JsonlSource` with slab, interner and rejects feeding a pipeline, stopped at random epochs and started again, against the same input run without a stop. Seeds 71000000.., 150 cases, 978 lives, 1,769 commits in the uninterrupted runs: no chain ended with other files (one run, 423 s).
- `nanocrick-dst` property suite, 3,000 cases a seed, seeds 20270101, 990001, 0xC0FFEE11, 31337, 8675309: five passes; 12,054 crashes, 6,243 torn writes, 2,347 bit flips of which 2,347 detected, 0 mismatches.
- `card-year run --kill-seed`: 9100017, 9100018 and 9100019 on `payments` (exit 0, one digest `9d2750f6…`, 26 lives for the first), 9100017 on `fees` (exit 0, digest `07d6462a…`) and 9100017 on `expiry` (exit 0, digest `1ee4b27c…`); a kill run compares itself with its reference run, so exit 0 is the equality. Seven more runs of the first plan were dropped for the queue.
- By reading, no hole found: the commit and restore of the A/B images, `DA`/`DB`, the ring's wake-ups and its one `closed` flag, fault selection, tombstone order across partitions, the order of host validation, the ingress adapter's replay on `seek` and its `restore_sidecar`.

## 4. What was read, what was not, and the seeds used

Read in full: `crates/nanocrick-core/src/{savepoint,state,restore,validate,cadence,forms}.rs`, `pipeline/{exec,io,mod}.rs`, `pipeline/ring.rs` up to its tests; `crates/nanocrick-cli/src/{cli,lib,ffi}.rs`; `crates/nanocrick-ingress/src/{engine,eval,ticket,storage,cli,jsonl,egress,json,mapping}.rs` and the value conversion and row-group loading of `parquet.rs`; `crates/nanocrick-dst/src/seeds.rs` and the judge of `case.rs`; `conformance/runner/src/crash.rs`; `state-specs.md`, `runtime-specs.md`, the ingress specs cited above; `gym/card-year/src/ops/{chain,edge,network,issuer}.rs`; `BREAKS.md` B-001 to B-107, title, class, status and root cause of each, and B-020, B-079 and B-082 in full; `proof-design.md` §12.1 and §13.

Not read: `gym/card-year/src/{proof,run,settle,world}/**` and the oracle (two subagents read the judges `check` and `compare`: §5); the rules leaf; `proof-design.md` outside §12.1 and §13; the schema part of `parquet.rs`; `nanocrick-dst` `storage.rs`, `world.rs`, `scenario.rs`; `conformance/` outside `crash.rs`; the `nanocrick` facade; `nanocrick-datagen`; `zoo/`; `gym/fraud-velocity/`. The branch `cc/v5` was not hunted: only its `ops/limit.rs` was read, and nothing of it was built or run. Of `nanocrick-dst/src/storage.rs` only the head was read: `SimStorage` loses nothing at a crash by design (`sim-design.md`, durability model; lossy durability is deferred there), which is why no simulator run can show H-7.

Seeds: `fz.py` 52000000.. (plain), 53000000.. (kills), 54000000.. (`FZ_BIG`); `nanocrick-dst` `NC_SIM_SEED` 20270101, 990001, 0xC0FFEE11, 31337, 8675309 with `NC_SIM_CASES=3000`; `card-year run --kill-seed` 9100017, 9100018, 9100019 on `payments`, 9100017 on `fees` and on `expiry`; `hunt_ingest_chain` `HUNT_SEED=71000000`; `race.py` `random.Random(1)`; the subagents' worlds `--seed 00000000000000NN` and mutation seeds 2 to 7 (§5).

How the runs were made: every test binary and every `card-year` command went through `~/projects/slot.sh`; the Python drivers through `~/projects/light.sh`; single `nc-rust`, `nc-ingest` and `nc-datagen` commands of under two seconds were run directly under `nice -n 19 timeout`, which is the hunter's own reading of the rule (they are neither tests nor the card year). From 23:38 on, after the coordinator's rule of two runs a lane, everything of the hunter and of its two subagents entered `slot.sh` through one gate with two places (`w/lane.sh`); 17 runs that were waiting then were stopped by process id before they had started, and only the ones that mattered most were submitted again. `clock.log` said `back 0` at every look. Five crash dumps of the hunter's own `nc-ingest` probes (2.8 GB, written by WSL to `C:\Users\Julian\AppData\Local\Temp\wsl-crashes`) were deleted by the hunter; every later crash probe ran under `prlimit --core=1:1`.

## 5. What the two subagents returned

**`compare` (returned 23:50).** Two findings, H-9 and H-10 above. Its evidence is `w/sub-compare/tamper2/log.txt`; the hunter read the two places in the code (they are as it says) and ran `h9/repro.sh` and `h10/repro.sh` three times each at 00:46 (`w/verify-compare.log`): the same lines every time, the controls included. What it ran that held, none of it run again by the hunter:

- 42 worlds at the edges of the parameters (one account, 1,024 and 1,025 accounts, leap days, year ends, 2099, `--approvals-per-account` 1 and 65,535, bursts of 1 and 1,000, hold 1 and 3,660 days, settlement every 60 s, fees 0 and 65,535, amounts up to 99,999,999 cents, every payer class alone; seeds `00000000000000NN`, arguments in `w/sub-compare/queue{1,2,3}.txt`, results in `w/sub-compare/worlds/summary.tsv`): `run`, `check` and `compare --epochs all` exit 0 every time. Seven more were refused by the generator, exit 64, `approvals_per_account … is too small`.
- 12 mutated streams of versions 1 and 2 (every kind, mutation seeds 2 to 7): run, check and compare exit 0. For versions 3 and 4 `mutate` refused all 18 (`no target is left`), so none was compared.
- `--epochs` spellings (30 forms), a killed run emulated after epoch 5, a missing epoch line, `compare.tmp` as a link, standard output to `/dev/full`: as specified.
- Seen and not counted as breaks: with `--keep-images all`, `compare --epochs all` never reads `sp.a`/`sp.b`, so a foreign or garbage pair passes `compare` while `check` refuses it (`NC-GYM-CARD-PROOF-475` takes `images/` first); `compare` passes a pair in which both files hold epoch 9, where `check` and `run` exit 70 (`NC-GYM-CARD-PROOF-1016` names `export`, `check` and `report`, not `compare`); a directory at `images/epoch-3.img` gives `NC-E-IO` exit 74 where `NC-GYM-CARD-PROOF-476` says exit 1 for "not a valid image" (one try each).
- Not run by it (scripts ready, `w/sub-compare/drive-rest.sh`): one-bit plants in the sinks and images, kill runs followed by `compare`, mutation sweeps of versions 3 and 4 at count 1, 20 more worlds.

**`check` (returned 00:50).** Four findings, H-11 to H-14 above; its evidence is `w/sub-check/logs/run1.log`. The hunter read the places in the code (as it says) and ran the four scripts three times each at 01:17 (`w/verify-check.log`): the same exit codes and lines every time, the contrasts included. It found no input on which `check` prints `violations 0` and exits 0 over a wrong judged state that an invariant names. What it ran that held, none of it run again by the hunter:

- Bit 0 and bit 7 of every byte of slots of every kind, sealed again, at the last epoch of `short`, `hostile-short`, `payments`, `fees`, `expiry`, `hostile-expiry`: 11,264 checks (`w/sub-check/logs/fuzz-*.tsv`). Every byte that stayed silent is one that `proof-design.md` §13.2 admits or that no invariant names (among them WORLD `windows_settled` and the low bytes of `last_settle_ns`, AUTH `status`, LEDGER `cycle_purchase_count`, and of an APPROVAL `mcc`, `merchant`, the three times and the decline codes); no reserved byte was silent.
- Changes without a new seal in header, slots, padding and leaves: none passed. 21 extreme tables on 5 bases: exit 1 or 65, except an all-zero table judged alone with `--manifest` and a sound image beside an all-zero earlier one, both admitted.
- 12 mutated streams (`expiry` 46 kinds, `payments` 45 kinds, seeds 2 to 7) and nine tiny worlds: `run --check-invariants` and `check` exit 0.
- `kill -9` at 16 moments of a `hostile-expiry` run, then `check`: 9 times exit 0 at the true last epoch, 7 times `CARD-E-NOT-LAST`; after the run went on, 16 of 16 exit 0.
- Seen and not counted: `dlq_record_offset`, `barrier_timestamp_ns` and `slab_write_offset` of a header changed and sealed again pass `check` (no requirement gives them to `check`; `compare` has `NC-GYM-CARD-PROOF-736`); `--epoch 09` is taken as 9.
- Not run by it: 17 worlds at the edges of their settings, more mutation seeds, the byte fuzz at middle epochs, kill runs with `--kills`, hand-made streams, the other direction of H-11.

