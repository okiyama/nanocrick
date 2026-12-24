---
parent: card-year
prefix: NC-GYM-CARD-PROOF
---

# proof — Commands, Digest and Attack Suite (`NC-GYM-CARD-PROOF`)

Parent: `docs/intent/gym/card-year/card-year-design.md`
Depends on: `NC-GYM-CARD-RULES` (byte layouts, payment rules, invariants V1 to V18), `NC-GYM-CARD-ENGINE` (assembly, binding, start, end and exit codes of a run), `NC-GYM-CARD-WORLD` (generator, manifest, mutations), `NC-CORE-STATE` (storage seam, commit, restore, export), `NC-CORE-RT` (sources, sinks, partitions, ticks), `NC-DST-SIM` (`SimWorld` and its faults), `NC-DST-CONF` (process helpers of `nc_conformance::cell`)
Specs: `proof-specs.md`
Targets: `gym/card-year/src/main.rs`, `gym/card-year/src/proof/`, `gym/card-year/tests/`, `gym/card-year/oracle/` (interface), `gym/card-year/fixtures/`, `gym/card-year/mutants/`, `gym/card-year/rerun.sh`, `gym/card-year/BREAKS.md`, `gym/card-year/RESULTS.md`

## 1. Context and design philosophy

This leaf turns the card year into evidence. It owns the `card-year` command line, the digest a run is identified by, the interface of the oracle, the attacks that try to break the pipeline, and the two files that record what happened: `BREAKS.md` and `RESULTS.md`.

Principles:

1. **A claim holds only as far as an attack reached.** §13 lists the claims, the attacks on each, and the claims no attack reaches.
2. **An attack must be seen to land, and its check to run.** Every suite counts what it planned, what landed and how often each assertion was evaluated (§1.3). A fault that did not land is not evidence.
3. **Every failure reduces to a command.** A fixture and a plan reproduce it on another machine. The one attack without that property (§5.7) says so in its output.
4. **Equal is not the same as right.** Comparing the engine with itself shows independence from kills and topology. Correctness comes from the independent oracle (§9) and the invariants (§8).
5. **The engine is unmodified.** Attacks enter through the public `Source`, `Sink`, `Storage` and `TickHandler` seams, and every pipeline is built by `assemble` (`../engine/engine-design.md` §5.1), so what is attacked is what runs.

### 1.1 Words

- **Barrier list**: the CHECKPOINT records that pass host validation, in ingress order. In a well-formed stream that is every CHECKPOINT. For any other stream the oracle supplies the list, since it predicts the fate of every record, control records included.
- **Epoch `g`**: the state committed at the `g`-th entry of the barrier list, counting from 1. `E` is the length of the list and `B(g)` the ingress index of its `g`-th record, with `B(0) = -1`. A savepoint header stores the CHECKPOINT's `sequence_id`, which equals `g` in a well-formed stream only; the list converts one into the other.
- **Interval `g`**: ingress positions `B(g-1)+1 ..= B(g)`. Interval `E+1` is what follows the last barrier, the END_OF_STREAM record.
- **Life**: one process that runs the pipeline over a run directory.
- **Survivor** of a kill: the epoch of the newest valid image left on disk, 0 when there is none.
- **Stream identity**: the SHA-256 of the manifest file (`../world/world-design.md`).

### 1.2 Modules

| Module (`src/proof/`) | Holds |
|---|---|
| `probe` | Wrappers over the four seams that record commits, copy images and carry out one planned kill (§5.2) |
| `digest` | The digest and the run summary (§4) |
| `schedule` | Kill schedule derivation, and the parent that launches and checks lives (§5) |
| `external` | Kills from outside the process (§5.7) |
| `sim` | Pipeline runner over `SimWorld`; storage fault, bit flip and stall sweeps (§6) |
| `power` | In-memory file system that forgets unsynced writes (§6.4) |
| `matrix` | Topology matrix (§7) |
| `check` | Evaluation of the invariants over images (§8) |
| `compare` | Comparison with the oracle, disagreement report (§9) |
| `engine_attacks` | Attacks that need no payment rule (§10) |
| `mutants` | Mutation runner (§11.2) |
| `measure` | Measurements P1 to P6 (§12.3) |

Each suite is a library function that takes a scale (`fast`, `release`, `long`; §15). The tests and `card-year attack` call the same functions.

### 1.3 What every suite reports

- **Planned and landed**, per kind of fault. A fault that did not land, for example a kill that came after the process had finished, is counted apart and never as passed.
- **Evaluated**, per assertion: the number of cases in which the assertion was really compared. An assertion with a condition, such as "the first epoch the next life commits, if it commits any", counts only the cases in which the condition held.
- **A floor for each assertion**, in the table of scale constants (§15) and never below 1. An assertion without a condition has the number of cases as its floor. A suite with an assertion below its floor fails, whatever else passed.
- Lives that resumed above record 0 are counted apart from those that started at record 0.

The rule meets two ways in which a suite can fool itself: many kills that never land, and a check that is made only when some other condition holds and so is never made.

## 2. Commands

Arguments are parsed by hand. An unknown flag, a missing value or a contradictory combination is a usage error, reported before any file is touched.

| Command | Does |
|---|---|
| `card-year generate [WORLD] [--dir DIR]` | Writes the stream and its manifest. It never overwrites a finished stream (`../world/world-design.md` §5.4) |
| `card-year mutate --from DIR --dir DIR --mutation KIND:COUNT … --mutation-seed S` | Writes a mutated stream and its manifest (world leaf) |
| `card-year check-stream DIR` | Lists the well-formed properties the stream breaks (world leaf) |
| `card-year run [WORLD] [--dir DIR] [TOPOLOGY] [--check-invariants] [--keep-images all\|LIST]` | Runs or resumes the stream of the directory, exports, prints the summary and the digest |
| `card-year run --fresh …` | The same, after removing the results of earlier runs of the directory (§2.3) |
| `card-year run … --kill-seed K [--kills M]` | Runs the stream once uninterrupted and once under the seeded kill schedule; prints the kill list, the same summary and the same digest |
| `card-year run … --kill-at PLAN …` | The same with explicit plans, one per life in order, to replay a break |
| `card-year export DIR [--out FILE]` | `savepoint export` of the newest valid image |
| `card-year report statements\|decisions\|summary (DIR\|IMAGE --manifest FILE) [--account A]` | Renders statements, authorization decisions or the summary counts of an image as text |
| `card-year check (DIR\|IMAGE --manifest FILE) [--previous IMAGE]` | Evaluates the invariants (§8) |
| `card-year compare DIR [--epochs last\|all\|LIST]` | Compares a run with the oracle (§9) |
| `card-year attack SUITE… [--scale fast\|release\|long] [--record]` | Runs attack suites: `kills`, `barriers`, `sim`, `power`, `matrix`, `invariants`, `oracle`, `determinism`, `engine`, `external`, `mutants`, or `all` (every suite but `external` and `mutants`). The default scale is `release` |
| `card-year measure --results FILE [--lock FILE] [--max-load L] [--runs R]` | Measures P1 to P6 (§12.3) |

- `WORLD` is a named parameter set of the world leaf (`--world slice|year`, default `slice`), any of its parameters as flags, or `--fixture NAME` (§3).
- `TOPOLOGY` is `--partition a,b,…`, `--batch N`, `--ring N`, `--verify-ownership`, with the defaults of the engine leaf.
- `DIR` defaults to `target/card-year/<name>-<16 hex>` under the current directory. `<name>` is the world or fixture name; the digits are the first 16 of the SHA-256 of the canonical parameter lines of the manifest and the generator version (for a mutated fixture, the mutation lines as well). The name is known before the stream exists, so a second `run` finds and resumes the first.
- `PLAN` is defined in §5.4.
- `card-year life`, which the parent of §5 and the attacks of §10 use to start one process, is internal and absent from the usage text.

**Exit codes** are those of `../engine/engine-design.md` §5.6. Every check of this leaf that fails after the engine returned success gives `1`, and so does a kill that did not land. One code is added: `2` when nothing failed but something could not be done, for example `cargo` missing for the `mutants` suite, or invariants asked for on images that no longer exist. Unavailable is never reported as passed. The last line of stderr carries the code name and message of an engine error.

### 2.1 The run directory

The engine leaf defines `ingress.bin`, `ingress.manifest`, `sp.a`, `sp.b`, `egress.bin`, `dlq.bin` and `lock` (`../engine/engine-design.md` §5.3). This leaf adds:

| File | Content |
|---|---|
| `epochs.tsv` | First line `format 1`. One line `life <n> <epoch id> <offset>` at the end of every restore, with the resume point. One line per epoch installed: life, epoch id, ingress, egress and DLQ record offsets, `state_root` |
| `images/epoch-<epoch id>.img` | Copies of committed images, with `--keep-images` |
| `export.bin`, `digest.txt` | The export of the last epoch, and the printed result |
| `command.lock` | Empty; locked while a command works on the directory |
| `kill-<K>/`, `kill-at/` | A kill run: `reference/` and `killed/`, each a run directory whose ingress is a hard link and whose manifest is a copy; `kills.txt`, the kill list; `life-<j>.tsv`, what life `j` observed |

- **Two locks.** `lock` belongs to `start`: it protects the savepoint pair and the sinks from a second pipeline, and is held by the process that runs one. `command.lock` protects the sequence of steps of one command, such as generating and then running, or a whole kill schedule. `generate`, `mutate`, `run` and `compare` take it on the directory they are given, exclusively and without waiting, and hold it to their end. Both refuse with exit 75, and the kernel releases both when the process dies. They must be two files, because a lock belongs to an open file: a command that held `lock` would make its own `start` refuse, and a kill-run parent every one of its lives. The lives take `lock` through `start` and never `command.lock`.
- "Every file as it was", said of a refusal, allows for one addition: an empty lock file.
- The probe opens its files when `start` applies the wrappers, so under `lock`.
- An `epochs.tsv` with another format line is refused with 65. A last line without a newline is what a kill during an append leaves; it is cut off before the next append.
- A line that cannot be appended, or an image that cannot be copied, ends the run with 74. Evidence that silently stops would read as a pass.
- In a directory without a kill run, the life number is the count of `life` lines before it.
- An existing `kill-<K>/` or `kill-at/` is removed and made again, so a parent that was itself killed leaves nothing to clean up. A completed kill run removes `reference/` and `killed/` and keeps the evidence files; a failed one keeps everything.

### 2.2 What `run` does and checks

1. **Take `command.lock` and find the stream.** Without a manifest in the directory, `run` generates the stream. With one, it uses that stream; when parameters were also given and they differ from the manifest, it refuses with 65. No command replaces a finished stream; a different one goes into another directory.
2. **Guard against lost images.** When `epochs.tsv` has a line for an installed epoch and neither `sp.a` nor `sp.b` exists, `run` refuses with 65 and leaves every file as it was. The engine would treat this as a fresh start and cut both sinks to zero. The message names the two ways on: put the images back, or `--fresh` (§2.3). Sinks that hold records without such a line are accepted, because a kill before the first commit leaves exactly that.
3. **Call `start`** of the engine leaf, with the probe of §5.2 as wrappers. `start` owns the lock, the start checks and the end checks that need no expectation (`../engine/engine-design.md` §5.4, §5.5). It is also given the values to expect:

   | Stream | Last epoch | Egress records | Dead letters |
   |---|---|---|---|
   | well formed | `records_checkpoint` of the manifest | `requests_expected_approved` of the manifest | 0 |
   | edited, from a well-formed base | `records_checkpoint` of the manifest | the oracle | the oracle |
   | any other | the oracle: epoch id of the last entry of the barrier list | the oracle | the oracle |

4. **Check what only this leaf can see**, once `start` has returned:
   - the epochs the probe saw installed are the entries of the barrier list after the resume point;
   - for a well-formed stream and one edited from it, the barrier list is as long as the manifest's `records_checkpoint`;
   - `records_in = records_out + records_dlq + records_dropped + records_control`;
   - the egress and DLQ offsets in the export header equal the record counts of the two files;
   - lines of `epochs.tsv` for one epoch agree in every field but the life, whichever lives wrote them.

`card-year run` is therefore stricter than the pipeline: it refuses streams the rules give a meaning to, such as one that does not end in CHECKPOINT and END_OF_STREAM. The suites run those through `assemble` and compare them with the oracle all the same (§10).

The guard depends on `epochs.tsv`. An epoch installed by a life that died before writing its line, and whose images are deleted before the next start, leaves no trace and starts afresh.

### 2.3 Starting a directory over

`card-year run --fresh` is the one way to begin again from the first record. It removes `sp.a`, `sp.b` and their temporary files, `egress.bin`, `dlq.bin`, `images/`, `export.bin`, `digest.txt` and, last, `epochs.tsv`; it syncs the directory and then runs as usual. It keeps `ingress.bin` and `ingress.manifest`, and the `kill-…/` directories, which are runs of their own.

- It holds `lock` as well as `command.lock` while it removes, and gives `lock` up before it calls `start`.
- `epochs.tsv` goes last, so a `--fresh` that is killed halfway leaves a directory that either resumes or is refused, and never one that silently starts over.
- No other command removes a run's results, and none takes this path by itself. Both refusals that need it name it: the guard of §2.2, and that of `start` for an image without a run tag (`../engine/engine-design.md` §5.4), to whose message `run` adds the command.
- With `--kill-seed` or `--kill-at` it is a usage error: a kill run works in directories of its own.

## 3. Streams

Every stream comes from the world leaf: from `generate`, from `mutate`, or from an edit whose manifest the world leaf writes with the kind `edited`.

| Name | Stream |
|---|---|
| `golden` | `slice` with `A = 24` and bursts on 50 account-days per 1,000. One whole month, well formed |
| `hostile` | `golden` with every mutation kind of the world leaf applied twice, under a fixed mutation seed |
| `hostile-<kind>` | `golden` with one mutation kind applied three times, so that a failure points at that kind |
| `short` | Well formed and small, for suites that run a stream hundreds of times. `A = 24`, `N = 64`, 8 days, a settlement step every 4 hours, bursts on 100 account-days per 1,000, cycle days 5 to 7. It has 9 epochs, and its first statements are in epoch 6 |
| `hostile-short` | `short` with every mutation kind applied once |
| `dense` | Well formed. `A = 200`, `N = 128`, 3 days, one settlement step per day, a burst on every account-day. Its largest window exceeds 4,096 records |
| `dense-hostile` | `dense` with 200 applications of `corrupt_record`, so that dead letters fall into large windows |
| `slice` | The world leaf's default world, which `card-year run` uses without arguments |

Tests assert what the attacks need: `golden` and `short` each have a `slot_count` above 1,024 (two Merkle chunks or more) that is not a multiple of 64 (the slot region has a zero tail); an image of `short` holds a statement at epoch 6 and none at epoch 5; and the largest window of `dense` holds more than 4,096 records. A window that size fills the largest batch and overflows the largest ring of §7.

**Coverage floor.** Digests of empty outputs compare equal. A test therefore asserts that `golden` and `short` each contain every record kind; the response codes `APPROVED`, `DECLINED_FUNDS` and `UNLOGGED`; the approval states `OPEN`, `CLEARED` and `DECLINED`; and a statement. A second test asserts that `hostile` and `hostile-short` each contain every dead-letter reason from 1 to 11, every response code, both approval flags and a `recon_breaks` above 0. When a fixture misses the floor its parameters or its seed change, never the floor.

**Goldens.** `gym/card-year/fixtures/golden/` and `fixtures/hostile/` commit `ingress.sha256`, `egress.sha256`, `dlq.sha256`, `export.sha256` and `digest`, in lowercase hexadecimal. The outputs are not committed. A separate ingress digest tells a changed generator from a changed pipeline. Goldens are rewritten only by `card-year attack matrix --write-golden`, which refuses unless the oracle agrees at every barrier of the new output (§9). The commit that changes them names the rule or generator change that caused it.

**Which suite runs over which stream.** Each scale adds to the one before it.

| Suite | `fast` | `release` adds | `long` adds |
|---|---|---|---|
| `kills` | `short`, `hostile-short` | `golden`, `hostile`; more seeds | more seeds; `slice` under 300 kills |
| `barriers` | `short`: epochs 1, 2, 3, the first with a statement, the last; headers torn at every eighth byte | every epoch of `short`; headers torn at every byte | every epoch of `golden` and `hostile`; the full product of §5.6 |
| `sim` faults | `short`; headers torn at every eighth byte | `hostile-short`; headers at every byte; crashes in restarted runs | `golden`, `hostile` |
| `sim` stalls | `dense-hostile` in the partitions `3`, `2,1`, `1,1,1` | the partition `1,2` | `hostile` |
| `power` | `short`, 3 subsets per cut | 8 subsets | `hostile-short`, 64 subsets |
| `matrix` | `golden`, `hostile`, `dense`, reduced (§7) | `golden`, `hostile` in full; `dense`, `dense-hostile` | `slice` |
| `invariants` | `golden`, `hostile`; one killed run of `hostile-short` | each `hostile-<kind>`, `dense` | `slice` |
| `oracle` | `golden`, `hostile`, `dense`, every barrier | each `hostile-<kind>`, `dense-hostile`; `slice`, last barrier | `slice`, every barrier; ten more seeds of `golden` |
| `determinism` | `short`, `hostile-short` | `golden` | `slice` |
| `engine` | `short`, `hostile-short` for the DLQ halves | — | — |
| `external` | — | — | `hostile`, `dense` |
| `mutants` | — | — | the workspace |

## 4. The digest

```
digest = SHA-256( "nanocrick card-year digest 1\n"
                  || u64le(len(egress)) || egress
                  || u64le(len(dlq))    || dlq
                  || u64le(len(export)) || export )
```

`egress` and `dlq` are the bytes of the two sink files and `export` the bytes `savepoint export` writes for epoch `E`; lengths are in bytes, `u64le` is eight little-endian bytes, and the first line is 29 bytes of ASCII including its newline. The lengths keep bytes from moving between files unnoticed.

`run` prints to stdout, with the digest as the last line:

```
identity   <64 hex>
stream     <records> records, <E> epochs, <ticks> ticks
start      fresh | resumed from epoch <g> at record <offset>
<one line per summary count>
egress     <records> records  <sha256>
dlq        <records> records  <sha256>  <reason>:<count> …
export     epoch <E>, <bytes> bytes  <sha256>
digest     <64 hex>
```

The summary counts are read from the export, not from counters of the run: approvals by response code and by state, approvals by flag, statements cut, the sums of posted balances and confirmed holds in cents, `recon_breaks` and `ticks_ignored`. Two runs of one stream print the same text except for the `start` line.

**What an equal digest shows:** the two runs wrote the same egress and dead letters, and ended with the same bytes in every slot and the same cursors. The WORLD slot carries the run tag, so runs of two manifests have different digests even when nothing else differs.

**Dead letters and CRCs.** A dead letter keeps the CRC of the record as it arrived, while its reason and operator index are rewritten. So it never passes its own CRC check, by design, and no command or test here checks one. Egress records do carry a valid CRC.

**What it does not show:** that the output is right (§8, §9); that a restarted run used its savepoint, since a replay from record 0 gives the same digest (§5.5); or that anything happened (the coverage floor, §3).

## 5. The kill schedule

### 5.1 Parent and lives

`card-year run --kill-seed K --kills M` (default `M = 25`, at least 1; the stream needs `E >= 2`, else it is a usage error):

1. runs `reference/` uninterrupted, in a child process with the default topology, and keeps its digest and `epochs.tsv`;
2. runs `killed/`: for life `j = 0 … M-1` it derives a plan (§5.3), prepares the directory, starts a child that carries the plan out, and checks the kill (§5.5); then it starts life `M`, whose plan is to finish, and which must reach END_OF_STREAM;
3. compares the digest with the reference's, and requires the same `E` distinct epochs with the same offsets and `state_root` in both `epochs.tsv` files. This compares the state at every barrier, not only at the end;
4. prints the kill list, the summary and the digest.

The parent holds the barrier list. It hands a child its instant already resolved, as a count of commits, records or TICKs within that life. Children are started by `nc_conformance::cell::run_limited`, each in its own process group and killed at a time limit: `nc_conformance::cell::time_limit()` for the command, 60 s at `fast` scale. A timeout is a failure.

### 5.2 The probe

The probe wraps the engine's `FsStorage`, `FileSource`, two `FileSink`s and the settlement handler. All wrappers share one state and forward every call unchanged. In every run the probe keeps `epochs.tsv`, and on request copies images and checks invariants. A life with a kill planned also carries it out:

1. at the planned call it performs the call (for a torn write, only the first bytes of it);
2. it writes what it did to `life-<j>.tsv`;
3. it sets a shared flag that blocks every later call on any seam forever, so no other stage thread can act;
4. it sends itself `SIGKILL`.

`SIGKILL` keeps the page cache, so the evidence file survives without a sync. The signal is sent through one `unsafe` foreign call to `kill`; `unsafe` code is allowed in the module `probe` and in no other. A `Sink` takes whole records only, so the probe writes the leading bytes of a torn sink record through an append handle of its own on the same file.

For the overlap of §10 the probe can also **pause**: at a planned call it writes its evidence, then waits until the parent creates a file.

The probe recognises phases from the calls alone:

- **Restore** ends at the source's `restore_sidecar` call, which the engine makes once, after truncating the sinks. The position of the last `seek` before it is the resume offset the engine used.
- A **commit** opens at the egress `sync` that is followed by a DLQ `sync` and a storage call. The final sync at END_OF_STREAM has no storage call after it and opens none.
- The **installing call** is the rename of a creation commit, or the header write of a commit in place: a 4,096-byte `write_at` at offset 0 of an existing image.
- A commit **closes** at the `sync_dir` after the rename, or at the `sync_data` after the header write.

**When evidence is written.** The epoch's line goes into `epochs.tsv`, its image is copied and its invariants are checked when the commit closes. A kill between the installing call and the close leaves an epoch that is installed and has no line. So at the end of every restore the probe reads the restored header, and when `epochs.tsv` has no line for that epoch it writes the line and does the copy and the check then.

### 5.3 From seed to instant

Each life draws eleven values from a generator of its own:

```
G(K, j) = SplitMix64::new(splitmix64_once(splitmix64_once(K) ^ j))
d0 class, d1 epoch, d2 index, d3 cut, d4 partition, d5 batch, d6 ring, d7 verify,
d8 egress tail, d9 DLQ tail, d10 fill seed
```

All eleven are drawn every time, so no choice shifts another. Life `M` uses `d4` to `d10` only. With survivor `s` before the life, `R = E - s` epochs left and `k = M - j` kills left, the target epoch is `g = s + 1 + (d1 mod w)`, where `w = clamp(2R / (k+1), min(2, R), R)`. This spreads the kills over the whole stream whatever `M` is, and always leaves the second epoch after a restart within reach.

| Class | `d0 mod 16` | Instant | Survivor |
|---|---|---|---|
| `commit` | 0..5 | Call `d2 mod 16` of the commit of `g`, counting every seam call from the egress `sync` (0), through the DLQ `sync` (1) and the storage calls | `g` if the installing call took full effect, else `g-1` |
| `restore` | 6..8 | Call `d2 mod 20` of the life, counting every seam call from the start of the restore: stale temporary files, both images, the ingress check, both sink truncations | `s` |
| `source` | 9..10 | Ingress position `p`, the `(d2 mod length)`-th of interval `g`: the pull that would cross `p` is cut short at `p`, and the next pull kills | `g-1` |
| `egress` | 11..12 | The `(d2 mod count)`-th egress record of interval `g`: the records before it are written, then the first `d3 mod 128` bytes of it | `g-1` |
| `dlq` | 13 | The same for the DLQ | `g-1` |
| `tick` | 14..15 | The `(d2 mod count)`-th accepted TICK of interval `g`, on entry to the settlement handler when `d3` is even, after its return when odd | `g-1` |

Rules that make every plan land:

- **Past the end.** When the commit or restore has fewer calls than the drawn index, the kill lands on the next call of any seam after it closes. Which call that is depends on thread timing and changes nothing, so the list says only `after`.
- **Nothing to hit.** `egress`, `dlq` and `tick` become `source` when the interval holds none. The parent takes the counts from the reference's `epochs.tsv` and from the accepted TICKs of the ingress: a TICK that host validation rejects never reaches the handler.
- **First life.** `restore` becomes `commit`, and `g = 2 + (d1 mod min(w, E-1))`. So epoch 1 always survives life 0, and every later life has a savepoint to resume from.
- **All epochs committed** (`R = 0`). The plan is `restore` when `d0` is even, else `source` at the END_OF_STREAM record, in interval `E+1`.

A `write_at` planned in `commit` is torn when `d3` is odd: the first `(d3 >> 1) mod length` bytes reach the file. For a header write the modulus is 129, so the cut falls in or just after the 128 meaningful bytes. A torn header counts as installed only when the first 128 bytes on disk equal the new header; the probe reads them back to decide.

**Topology.** `d4 mod 4` selects a partition from `3`, `2,1`, `1,2`, `1,1,1`; `d5` a batch size from {1, 2, 3, 7, 64, 333, 4096}; `d6` a ring capacity from {1, 2, 4, 16, 1024}; `d7` ownership verification.

**Garbage tail.** Before a life starts, the parent appends `d8 mod 512` bytes to egress and `d9 mod 512` to the DLQ, taken from `SplitMix64::new(d10)`, egress first. The tail belongs to the life about to start and is part of its plan. Most lengths end inside a record. Life 0 has tails too: a fresh start must cut them.

### 5.4 Plans and the kill list

A plan holds resolved values, not draws:

```
PLAN     = (KILL | "finish") "@" TOPOLOGY "+" TAIL
KILL     = class ":" epoch ":" index ":" cut
TOPOLOGY = partition "/b" batch "/r" ring "/v" (0 | 1)
TAIL     = egress bytes "," DLQ bytes "," fill seed
```

| Class | `epoch` | `index` | `cut` |
|---|---|---|---|
| `commit` | `g` | call number, or `after` | bytes written of a torn `write_at`, else `-` |
| `restore` | `s`, the epoch being restored | call number, or `after` | `-` |
| `source` | `g` | ingress position | `-` |
| `egress`, `dlq` | `g` | record index in the file | bytes written of that record |
| `tick` | `g` | ingress position of the TICK | `0` on entry, `1` after return |

The kill list has one line per life, the finishing one included. Each is an argument of the command that replays it, followed by a comment:

```
--kill-at commit:17:9:57@2,1/b7/r2/v1+311,45,0x9f3c61d2a7b80e14  # life 3: drew commit, in place after restart, write_at, survivor 16
--kill-at source:17:81240:-@3/b4096/r16/v0+12,500,0x51f00c9b7d2e6a83  # life 4: drew dlq, survivor 16
```

The comment gives the class that was drawn, the kind of commit, the call for a numbered index, and the survivor. When explicit plans end without `finish`, a finishing life with the default topology and no tail follows. A plan that cannot land, for example one for an epoch already committed, is a kill that did not land.

**Why a schedule replays on another machine.** The parent needs only `K`, `M`, the ingress and the reference's record offsets, all of which are functions of the stream. Each instant is a position in a sequence that does not depend on timing:

- Restore runs before any stage thread starts. During a commit, stage 0 waits for the acknowledgement and the terminal stage makes every call, in an order that depends only on the state and the files present (`NC-CORE-STATE-066`).
- Stage 0 pulls again only when every record of the previous pull has been handed on and every barrier among them acknowledged. With the pull cut at `p`, all barriers before `p` are committed at the kill and none after it, for any batch size and partition.
- Sink kills count records, not `push` calls, whose number varies between identical multi-stage runs. The terminal stage writes records and commits barriers in ingress order.

How far other stages had advanced at the kill does vary. Nothing they did is committed, so it changes neither the survivor nor the next plan. Two runs with one `K` and `M` print the same list.

### 5.5 What is checked

After every kill:

1. The child died of signal 9, and its evidence file names the planned instant. Any other ending is a kill that **did not land**, and the run fails.
2. The survivor, read from both images, is the one §5.3 predicts.
3. The surviving header's ingress offset is `B(survivor) + 1`, and its sink offsets and `state_root` equal the reference's line for that epoch. For survivor 0, neither image exists.
4. The next life that gets past its restore sought exactly that offset, or 0 for survivor 0.
5. The first epoch the next life commits, if it commits any, is `survivor + 1`.

At the end of the run: the kills landed number `M`; the finishing life's verdict from `start` is a pass, which includes that its first record plus `records_in` is the length of the ingress; and when any survivor was at least 1, at least one life resumed above record 0. A run that recovered by replaying from the start fails checks 4 and 5 although its digest is right.

**Counted by the suite.** One run cannot promise that every class occurs. `attack kills` therefore sums, over all its runs, the kills that landed per actual class, per commit kind (creation, rewrite after a restart, in place from the cache), and as `after` for commit and restore. It prints drawn and actual counts side by side and fails when one of these sums is zero, or when no `dlq` kill landed with a non-zero committed DLQ offset. The seeds are constants, so whether the sums are reached is settled when the seeds are chosen.

### 5.6 Exhaustive kills (`attack barriers`)

For each target epoch `g`, the suite kills at **every** call of the commit of `g`, counting up until the kill lists as `after`. Each `write_at` is also torn at 1 byte, half its length and one byte short, and each header write at a series of bytes from 0 to 128 (§3).

- **Commit kinds.** The first commit after a restart rewrites its target in full, because the store has no leaf cache for it; from the second on, a commit writes in place from the cache. Each `g > 2` is therefore attacked twice, in a life started from epoch `g-1` and in one started from `g-2`. Epochs 1 and 2 are the creation commits.
- **Second kill.** Each recovery is itself killed once during its restore, at a call that rotates through all restore calls, and the third life must finish. The `long` scale runs the full product of commit calls and restore calls for one epoch committed in place.

The lives start from copies of run directories prepared by a run stopped with `stop_at_epoch`. The five checks of §5.5 apply to each kill, and the comparison with the reference to each finished run.

### 5.7 Kills from outside (`attack external`)

The probe can only kill at a seam. This suite kills the process group from outside after a seeded delay within the measured duration of an uninterrupted run, so kills also land inside operators, settlement and hashing. The delays are seeded; where they land is not. The output labels the suite **not replayable**.

- A kill that arrives after the process exited is drawn again, up to ten times the planned count. The suite fails unless the planned number landed.
- There is no planned instant and no predicted survivor. The parent reads the survivor from the images after each kill and applies checks 3, 4 and 5 of §5.5 to it.
- At least one kill per run must land after the first commit, or the run fails.
- On a failure the run directory is kept, and the break is worked down to a plan that replays, or recorded as not reduced.

## 6. Simulator sweeps (`attack sim`, `attack power`)

The sweeps run the pipeline that `assemble` builds over `SimSource`, `SimSink` and `SimStorage` of `nanocrick-dst`, with `/sim` as the run directory, because `scenario::export` and `case::flip_bit` look for the images at `/sim/sp`. `scenario::run_once` is tied to the reference chain's layout, profile and partitions, so `proof::sim` has its own runner on the public parts: `SimWorld::begin_run`, `stream::predicted_epochs`, `scenario::{export, outputs, order_violations}`, `case::{flip_bit, append_garbage}` and `io::stall`. Every run has a time limit after which it counts as a hang.

Each sweep starts with a baseline run over a fresh world. After each fault the sweep restarts under another topology, and requires: the resume offset (`last_seek`) of the expected survivor; egress, DLQ and export equal to the baseline's; no commit-order violation in the operation log; and the invariants of §8 on the final image.

### 6.1 Crashes and torn writes

- **Crash at every storage operation** of the baseline's log, and at every operation of the restore and first commit of a restarted run.
- **Torn `write_at`** at 1 byte, half and one byte short, for every write in the log.
- **Torn header** at a series of bytes from 0 to 128 (§3) and at 4,095, for a creation commit and for two consecutive in-place commits, so that both files are the target once. The expected survivor of an in-place tear is the new epoch when the first 128 bytes on disk equal the new header, else the previous one. A torn creation header is in a temporary file, which restore deletes.

### 6.2 Bit flips

One bit is flipped between two runs, in each of the six regions of an image (header, header-page tail, slots, slot tail, Merkle leaves, trailer tail), at seeded positions.

| Images valid before | Flipped | Required outcome |
|---|---|---|
| `g-1` and `g` | the older | Restores `g`, finishes with the baseline's outputs |
| `g-1` and `g` | the newer | Restores `g-1`, commits `g` again, finishes with the baseline's outputs |
| `g-1` and `g` | both | Refuses with `NC-E-SAVEPOINT-INVALID`; sinks unchanged |
| only `g` (first epoch, or the other image torn) | the only one | Refuses with `NC-E-SAVEPOINT-INVALID`; sinks unchanged |

Finishing with other bytes, or restoring the flipped image, is silent corruption and fails the sweep. Refusal is the correct outcome when no valid image is left. Kills and bit flips are therefore never mixed in the command that promises the same digest. One flip per table row also runs through `card-year run` on real files and must give exit 65 or the same digest.

### 6.3 Stalled sinks

A stall holds a sink inside `push` while the source goes on, until the source has handed out a given number of records, is exhausted, or stops moving because the pipeline is full. The runner's own sink wrapper starts it, with `nc_dst::io::stall`, at the push that carries a chosen **record** of that sink: the first, the middle or the last record the baseline wrote there. Every topology writes that record, whereas the number of `push` calls varies, and a push can be empty.

The lengths are 1, 64 and 100,000 ingress records, on the egress and on the DLQ sink. A TICK bounds how far the source can run ahead, so the longest stall ends by saturation or at the end of the input. The sweep prints how each stall ended, and requires that in a multi-stage partition at least one stall per sink ended because the source handed out all 64 records. Every run must finish with the baseline's outputs.

### 6.4 Lost unsynced writes

`SIGKILL` and `SimStorage` both keep every completed write. A power cut does not. `proof::power` is an in-memory file system behind the `Storage` and `Sink` seams that remembers what was synced:

- Each file has durable content and a list of pending effects: length changes, and writes split at 4 KiB page boundaries. `sync_data`, or a sink's `sync`, makes that file's pending effects durable.
- The directory has durable names and a list of pending creations, renames and removals. `sync_dir` makes them durable. Syncing a file does not make its name durable. `start_writeback` promises nothing.
- A **power cut** after call `k` keeps the durable content, a seeded subset of each file's pending effects (each kept or lost on its own, applied in issue order), and a seeded subset of the pending directory changes, chosen in the same way. A rename that is kept gives the file its new name even when the creation of the old one is lost. It forgets the rest.

The sweep cuts after every storage and sink-sync call, with several subsets each, always including "all lost" and "all kept". A cut after a commit closed must leave that epoch as the survivor; a cut inside the commit of `g` leaves `g-1` or `g`; the restarted run must finish with the baseline's outputs.

`start` creates the sinks and syncs their directory before the first record, and the sweep does the same before it calls `assemble`. Two controls show that the model can fail a run:

- **Sinks without that step.** The engine never syncs the directory entry of a sink. A cut between the rename of the first savepoint and the `sync_dir` after it can keep the savepoint and lose a sink's name. The sweep requires at least one such case, and that each ends in the refusal `NC-E-SINK-SHORT`, never in success with other outputs. This is a finding about the model only: whether a real file system behaves so is not tested.
- **Syncs that do nothing.** With every `sync_data` ignored, at least one restart must fail.

This supports the statement "survives the loss of unsynced writes as modelled". The model keeps or loses a page whole, so it never combines a torn page with lost writes. It is not evidence about a drive that acknowledges a sync it did not perform, or about a particular file system. The claim made for real processes is "survives `kill -9`", never "survives power loss".

### 6.5 Counting

Each sweep prints planned and landed counts for crashes, torn writes, torn headers, flips per region and image, detected flips, stalls per sink, and power cuts. It fails when a planned fault did not land, when a kind has a count of zero, or when flips detected differ from flips applied.

## 7. Topology matrix (`attack matrix`)

The axes, in process with in-memory source, sinks and storage:

| Axis | Values |
|---|---|
| Partition | `3`, `2,1`, `1,2`, `1,1,1`: every composition of the three operators |
| Batch size | 1, 7, 4096 |
| Ring capacity | 1, 2, 1024 (one value for the partition `3`, which has no ring) |
| Ownership verification | on, off |

The full matrix has 60 cells per stream. The `fast` scale runs, per stream, every partition at the default batch size and ring capacity, and every combination of batch size 1 or 4,096, ring capacity 1 or 1,024 and verification on or off for the partitions `2,1` and `1,1,1`. The number of cells run must equal the number computed from the axes.

- **Equality.** Every cell over `golden` or `hostile` must equal the committed goldens. Every cell over another stream must equal that stream's cell with the partition `3` and default settings.
- **Windows.** An ordinary stream has a few dozen records between two TICKs, and a TICK ends a batch. Only `dense` and `dense-hostile` fill a batch of 4,096 or a ring of 1,024, which is why they are in the matrix.
- **Debug and release.** Under `cargo test` the matrix runs in a debug build, where a slot access outside an operator's mask panics and integer overflow panics. `card-year attack matrix` runs it in the build of the binary, normally release. Both compare with the same goldens.
- **Through the binary.** The partitions `3`, `2,1` and `1,1,1` also run as processes over real files.

## 8. Invariants at every barrier (`attack invariants`)

The rules leaf defines the invariants V1 to V18 and the points at which each holds (`../rules/rules-design.md` §7). `proof::check` evaluates them over the bytes of committed images, using the rules leaf's layouts and the parameters of the manifest, and returns violations as (invariant, epoch, slot, field, expected, found).

| Invariants | Need | Evaluated |
|---|---|---|
| V1 to V13 | one image | at every barrier of any stream |
| V14 to V16 | one image, and the ingress | at a clean barrier (below) |
| V17 | an image and the egress file | at every barrier of any stream, for a run directory |
| V18 | two consecutive images | when the previous image is at hand |
| `recon_breaks = 0`, `ticks_ignored = 0`, no approval flag | one image | for a well-formed stream |

**Clean barriers.** The table does not record whether a barrier is clean, so the checker decides it from the ingress. It does so by structure and without the oracle: the checker is a second line of evidence, and must not borrow the first one's reading of the rules. Among the records before the CHECKPOINT, take the last TICK that passes the host checks, is stamped within `START_NS ..= END_NS`, and is stamped later than every earlier such TICK. The barrier is clean when every record between that TICK and the CHECKPOINT is a control record; when there is no such TICK, when every record before the CHECKPOINT is one. A data record that is itself rejected makes a barrier count as not clean, so the rule errs only towards skipping.

The checker reports how many barriers it took as clean and how many it skipped. In a well-formed stream every barrier must be clean, and one that is not is a failure.

An invariant that could not be evaluated is named as skipped in the output, never counted as passed. For an image outside a run directory `card-year check` evaluates V1 to V13, and V18 when `--previous` gives it a second image.

**What the invariants cannot see.** No invariant ties a decline code to its cause. A stored response changed from `DECLINED_FUNDS` to `DECLINED_NOT_OPEN` passes V1 to V18, and only the comparison with the oracle finds it. A test makes that change and requires both: silence from the checker and a report from `compare`.

- `card-year run --check-invariants` checks each image when its commit closes, reading it back from disk, so what is checked is what was committed and not the live table. A violation is recorded, the run continues, and `run` exits 1 at its end with the first violating epoch. It prints how many of the `E` epochs were checked, and exits 2 when that is fewer than `E`, as it is over a directory whose run was resumed or already finished. In a kill run the epochs checked by all lives count together.
- `card-year check` does the same for a run directory, or for an exported or kept image.
- The suite checks every barrier of its streams, and of one killed run.

**The checker is attacked too.** For each invariant a test takes images on which it holds, changes one field it reads, and requires that invariant to be reported.

## 9. The oracle and the comparison (`compare`, `attack oracle`)

### 9.1 Interface of the oracle

Package `nc-gym-card-oracle`, path `gym/card-year/oracle/`. It implements the rules leaf from that leaf's text, and its tests cite that leaf's requirements. It depends on no nanocrick crate and on no module of `nc-gym-card`. This leaf fixes only its interface:

```rust
pub struct Params {
    pub accounts: u32,      // A
    pub start_day: u32,     // START_DAY
    pub days: u32,          // DAYS
    pub approvals: u32,     // N, approvals per account
    pub issuers: u32,       // I
    pub run_tag: u64,       // RUN_TAG
}

pub struct DeadLetter { pub reason: u16, pub op_index: u8 }

pub struct Outcome {
    pub egress: bool,                    // the record is written to egress
    pub dead_letter: Option<DeadLetter>, // the record is dead-lettered
    pub checkpoint: bool,                // an accepted CHECKPOINT: a barrier
}

impl Model {
    pub fn new(params: &Params) -> Result<Model, String>;
    pub fn push(&mut self, record: &[u8; 128]) -> Outcome;
    pub fn slot_count(&self) -> u64;
    pub fn slots(&self) -> Vec<u8>;      // slot_count × 64 bytes, as of the last push
}

pub fn record_crc(record: &[u8; 128]) -> u32;
```

- `new` refuses parameters that `rules-design.md` §2 does not accept, with a message that names the parameter.
- `push` takes every record of the stream in order, control records included. `egress` and `dead_letter` never both apply. An accepted control record, or a dropped leg, has neither.
- After an accepted END_OF_STREAM, `push` changes nothing and returns an outcome with nothing set.
- `slots` may be costly. It is called at barriers, never per record. How a `Model` stores its state is its own affair; a slot no record has reached reads as zeros.
- `Params` and `Outcome` hold plain integers and flags, so neither side's types cross the boundary.

`RUN_TAG` influences no outcome and one field of the WORLD slot. The generator, which asks a model which purchases to clear, builds it with `RUN_TAG` 1, because the real tag exists only once the manifest is written. The comparison uses the real one.

### 9.2 Comparison

`compare` reads the parameters from the manifest and pushes the ingress of the finished run through a model of its own. It builds the two sink files it expects from the outcomes and the ingress bytes, in the output forms of `rules-design.md` §3.5 and with the oracle's CRC function, not the engine's. At each barrier it asks the model for the slot region.

It walks the requested epochs in ascending order over the kept images, then compares both sink files. When an image is missing, `compare` runs the pipeline again in a scratch directory with `--keep-images`; an image made that way is used only when its `state_root` equals the line of the compared run's `epochs.tsv`, and a difference is itself reported as a failure. Slots are compared byte for byte, reserved bytes included. The first difference ends the walk and is reported, with exit 1:

```
epoch 9 (record 1387), slot 1399, APPROVAL, account 5, request 46
field      hold   bytes 52..56
engine     4500
oracle     0
slots differing at this epoch: 3   (6, 30, 1399)
records addressed to slot 1399:
  1290  AUTH_RECORD   4500 cents …
  1371  CLEARING      4500 cents …
last effective TICK before the barrier: record 1386
```

Field names and offsets come from the rules leaf's slot layouts. At most eight addressed records are listed, the latest ones. For a sink the report gives the first differing record index, both records decoded, and the ingress index the oracle derived it from.

A disagreement is a finding in the engine side, the oracle or the rules text. The report does not say which. Neither side is changed until the rules text has been read again and, when it allows both readings, corrected first.

The generator asks the oracle which purchases to clear, so a well-formed stream is shaped by the oracle's reading of the rules. The mutated streams are what take both sides outside it.

**The comparison is attacked too.** A test changes one byte in each of a slot, an egress record and a DLQ record of a finished run, and requires `compare` to report exactly that place.

## 10. Engine attacks that need no payment rule (`attack engine`)

Each attack runs twice. **Raw** calls `assemble` alone, without the engine leaf's start checks and without this leaf's guard, and records what the engine does. **Guarded** is `card-year run`, which goes through `start`. The raw expectation is asserted too, so a later engine fix turns the test red and the entry in `BREAKS.md` is revisited.

An altered stream here is an edit whose manifest the world leaf writes with the kind `edited` and the base's counts (`../world/world-design.md` §8.4). The manifest then still promises what the base held.

| Id | Attack | Raw engine | Guarded: required outcome |
|---|---|---|---|
| N1 | **Wrong stream.** Resume over a different stream with CHECKPOINTs of the same epochs at the same positions: the base with amounts changed and CRCs resealed, before and after the cursor | Success. The output is that of the first stream up to the cursor and of the second after it | Exit 65, start checks |
| N2 | **Altered sinks.** In the committed part of egress, and of the DLQ, between lives: (a) flip a bit; (b) replace all of it by zeros | Success; the damage stays | **Exit 0: not protected at resume.** The digest differs from the reference, and `compare` names the record |
| N3 | **Forged epoch.** Raise the `sequence_id` of a CHECKPOINT to 2^63, once in the middle of the stream and once at its last CHECKPOINT: (a) CRC left stale; (b) CRC resealed; (c) CRC flag cleared | (a) dead-letters it with reason 4 and commits the later ones; (b), (c) commit it, then dead-letter every later CHECKPOINT with reason 9, and a restart commits nothing more either. All return success with the right outputs | Exit 1. (a) In the middle, only the barrier list, shorter than the manifest's count, shows it; at the end, the newest image's offset does too. (b), (c) The expected last epoch in both places, and the newest image's offset in the middle only |
| N4 | **Lost images.** Delete both images after a commit: (a) with the whole ingress; (b) with the ingress before the cursor removed as well | (a) starts afresh, cuts both sinks to zero, and replays to the right output; (b) returns success with the committed records gone and wrong state | Exit 65, the guard of §2.2; sinks unchanged |
| N5 | Delete one image, the older or the newer | Restores the other | The same digest |
| N6 | Resume a savepoint under a manifest with another `N` | `NC-E-SAVEPOINT-CONFIG`, exit 78 | Exit 65, start checks |
| N7 | Cut the committed part of egress, and of the DLQ, short | `NC-E-SINK-SHORT`, exit 65, both sinks unchanged | The same |
| N8 | **Uncovered end.** (a) Remove the final CHECKPOINT; (b) cut the ingress inside its last record | (a) returns success with egress ahead of the export; (b) `NC-E-INPUT-TRUNCATED` | Exit 65, start checks |
| N9 | **Cleared CRC.** Clear `CRC_PRESENT` and the CRC, and change (a) the amount of an authorization leg, (b) the timestamp of a TICK to before the previous one | (a) passes the host and is refused by `card.edge` with reason 11; (b) accepted, and ignored by settlement | The same, with the oracle agreeing on every byte |
| N10 | **END_OF_STREAM in the middle**, inserted after a CHECKPOINT | Success; the rest is never read, on a restart either | Exit 1, end checks: the records read do not reach the end of the file |
| N11 | **Two processes on one directory.** (a) An overlap built from pause points; (b) both started at once. Each with two `card-year run`, which meet at `command.lock`, and with two bare lives, which meet at `lock` | (a) every process that ends exits 0, and egress keeps its length with some records twice and others missing, also after a third run; (b) counted, not asserted | (a) the second exits 75 and changes no file, the first finishes with the reference digest; (b) one exits 0 and one 75, and the output is right in every round |
| N12 | **Untagged image.** Resume after a kill that follows a CHECKPOINT placed before the first TICK | Resumes from it | Exit 65, start checks, with the message naming `--fresh`; `run --fresh` then finishes with the outputs the oracle predicts |

- **N9 and control records.** `card.edge` sees data records only. For control records the protection is the match of ingress and manifest: damage after the manifest was written is refused at the start. A stream that was made with such a record is run as the rules say. A TICK that goes back is ignored and counted in `ticks_ignored`, and a CHECKPOINT is N3(c).
- **N8(a), N8(b) and N10** are streams the rules define and `run` refuses or fails. Their raw runs are compared with the oracle as well: slots at every barrier, egress and dead letters. N8(a) needs records that reach egress after the last remaining CHECKPOINT, so its base has an approval in the last window.
- **N11(a)** replays. Process 1 pauses at a planned ingress position after epoch `a` is durable. Process 2 resumes from epoch `a` and is killed after a later epoch is durable. Process 1 goes on to its end, and a third process runs after it. **N11(b)** depends on timing, and its output says `not replayable`. A round in which one process had ended before the other started counts as not landed.

`SIGKILL` of a pipeline with a tick handler on an application profile is what every kill of §5 is, with the `tick` class aimed at the handler itself. The directory entries of the sinks are attacked in the model of §6.4.

Each behaviour of the engine that this table shows to be unsafe on its own (N1 to N4, N9 to N12, and the sinks' names of §6.4) has an entry in `BREAKS.md` with the class `engine`, its command and its seed, and a request in §16 or in `../engine/engine-design.md` §8. This leaf does not change `crates/`.

## 11. Attacks on the suite itself

### 11.1 Determinism (`attack determinism`)

- The generator run twice with one seed gives the same ingress and manifest; two seeds give different ingress.
- Two runs of one stream in separate processes and directories give the same digest and the same epoch lines apart from the life.
- One kill schedule run twice gives the same kill list.
- **Source scan.** A test reads every `.rs` file of `nc-gym-card` and `nc-gym-card-oracle`, removes line comments and rejects the identifiers `SystemTime`, `Instant`, `UNIX_EPOCH`, `HashMap`, `HashSet`, `RandomState`, `f32` and `f64`, and floating-point literals. A list in the test exempts whole files, each with a reason: `measure`, which writes the date into `RESULTS.md`, from the clock identifiers only; and the scanner's own source file, which has to spell the identifiers, from all. The test first scans a planted sample and requires each identifier to be found. A second scan rejects `unsafe` outside the module `probe`, which holds the two foreign calls this leaf needs: `kill` (§5.2) and `clock_gettime` (§12.3).

### 11.2 Mutants (`attack mutants`)

`gym/card-year/mutants/mutants.txt` lists mutants, each with an id, a file, an exact source fragment that occurs once in it, its replacement, and the test expected to fail. The runner copies the workspace sources to a scratch directory under `target/tmp`, requires the unmutated copy to pass, then applies one mutant at a time and runs the named test, and the whole fast tier when that test stays green.

- **Killed**: the named test fails, or exceeds its time limit; a hang is listed as such. **Killed elsewhere**: another test fails; the entry's expectation is corrected. **Survived**: nothing fails. **Broken**: the fragment is missing, occurs more than once, or the copy does not compile. Survived and broken both make the suite exit 1.
- Each operator, each rule of settlement and each guard of §2.2 has at least one mutant: a comparison turned around, a step left out, a constant changed by one, a missing bound.
- The harness has mutants as well: a probe that never kills, a parent that skips the resume check, a comparison that always reports equality, a restart that deletes the savepoint first, a sweep that plans no fault.
- Two mutants aim at a known blind spot. **Settlement with a memory**: the handler keeps `windows_settled` in its own memory and writes it to the slot. The engine does not notice, an uninterrupted run is right, and the kill schedule must catch it. **Swapped decline codes**: `card.issuer` writes `DECLINED_FUNDS` for `DECLINED_NOT_OPEN` and the reverse. The comparison with the oracle must catch it. The invariant checker is run on it as well and is expected to miss it (§8); the entry says so, and a checker that starts to report it makes the entry wrong and the suite fail.

A survivor is a gap in the suite. It is listed in `BREAKS.md` under *Surviving mutants* until a test kills it.

## 12. Evidence files and measurements

### 12.1 `BREAKS.md`

One entry per break, newest last, never deleted:

```
## B-007 <what went wrong, in one line>
- Class: card year | engine | rules text | oracle | harness
- Status: fixed | mitigated | open | not reproduced
- Claim: R1
- Found by: <suite, revision>
- Reproduce: <one command, with its plan or seed>
- What happened: <expected and observed>
- Root cause:
- Fix: <commit, or the document section that changed>
- Guard: <the test that fails without the fix>
```

- An entry is written when a break is confirmed, before the fix. `fixed` needs a guard that was seen to fail without the fix.
- **A flaky failure is a break.** A failing test is not run again until it passes without an entry. A failure that cannot be reproduced stays in the file as `not reproduced`, with its kept run directory described.
- `mitigated` is a break in the engine that the card year guards against; `open` is one it does not, such as N2.
- A break in the harness or the oracle counts, and its class says so.
- The file ends with *Surviving mutants* (§11.2).

### 12.2 `RESULTS.md`

- **Measurements**, rewritten as a whole by `card-year measure --results`: the platform (WSL2 or native Linux with the kernel release, CPU, memory, file system of the run directory, source revision, build profile), the clock, the lock and load bound with the highest load seen, then one table per measurement, with the command that produced it above each.
- **Attack runs**, one line per suite appended by `card-year attack … --record`: date, revision, build profile, command, planned, landed, evaluated, passed, failed. `measure` keeps this section as it finds it.

`gym/card-year/rerun.sh` builds in release mode and regenerates the measurements with one command.

### 12.3 Measurements

| Id | Measures | How |
|---|---|---|
| P1 | Authorizations per second, files included | Wall time from starting the process to its exit, over `slice`, and over a skewed world once the world leaf offers one. Records per second beside it, since one authorization takes several records |
| P2 | Decision latency: p50, p99, p99.9, maximum | (a) Without files, partition `3`, batch size 1: from the return of the pull that delivers an `AUTH_DECIDE` leg to the next pull, by when the leg has passed validation, the three operators and the terminal stage. (b) With files: from the return of the pull that delivered an approved leg to the return of the `push` that wrote it, at batch size 1 and at the default. The cost of reading the clock is measured and printed |
| P3 | Commit pause and settlement pause | From the egress `sync` that opens a commit to its close, and the duration of each settlement call; days with statements listed apart |
| P4 | Recovery time | From starting the process to the first pull after the restore, over the directories a kill schedule leaves; and to the record at which the kill had landed |
| P5 | Compute per 1,000 authorizations | User and system CPU time of a whole run. Any conversion to money names its price per core-hour and that price's source |
| P6 | Stand-in decision latency beside the issuer path | As P2(a), once the rules define stand-in |

All instants are read at the seams the probe wraps. An untimed run establishes the digest first; a timed run whose digest differs is a failure and its time is discarded. Each number is the median of at least three runs, with minimum and maximum. Durations are read from `CLOCK_MONOTONIC_RAW`, through the module `probe`. A timed run starts only while it holds the lock and the load average is below the bound, on a machine with no build running. Percentiles come from integer nanosecond samples; no floating point is used.

## 13. Claims

### 13.1 Attacked by this suite

| Id | Claim | Attacks |
|---|---|---|
| R1 | A run killed with `kill -9` at any point and resumed gives byte-identical egress, dead letters and export, which holds every statement and decision | §5 (seeded, exhaustive, external), §6.1 |
| R1, in part | Two processes cannot run one directory at once | N11 |
| R2 | Under faults in the savepoint pair, a run resumes from the newest valid image, refuses when none is valid, and never continues from a damaged one | §6.1, §6.2, §6.4, N4, N5 |
| R3 | Output does not depend on stage partition, batch size or ring capacity, up to windows larger than the largest batch and ring of §7 | §7, §6.3, and a new topology for every life in §5 |
| R5 | Money is conserved, per account, at every barrier | §8, §9 |
| R7 | Every approval ends in at most one final state and never leaves it, for the message kinds the rules define | V18 in §8, §9 over `hostile` |
| R9 | One seed gives one output | §11.1 |
| R10 | A malformed record of the kinds the mutations produce reaches the dead letters with the right reason, in order, without a crash | §9 over `hostile`, N3, N9 |

### 13.2 Not attacked, or known to be false

| Id | Claim | State |
|---|---|---|
| — | Damage to committed egress or dead letters is noticed at resume | **False**, shown by N2. The engine compares lengths only, and nothing here guards the resume. The digest and `compare` show the damage; `run` alone exits 0 |
| — | The invariants notice a wrong reason for a decline | **False**, shown by the test of §8. Only the comparison with the oracle does, so an error shared by both programs' reading would pass |
| — | A commit that writes only the pages that changed is correct | Every interval contains a handled TICK, after which the engine marks the whole table dirty, so every commit here writes every page. The engine's own tests cover partial commits |
| R3, in part | Parties run as several pipelines give the same output as one | The design is one pipeline; there is no second form to compare |
| R4 | A savepoint survives an operator added mid-year on slack bytes | The rules define no such operator yet |
| R5, in part | Settlement positions across the network sum to zero | The rules define no network settlement yet |
| R6 | Stand-in is correct around the issuer's timer | The rules define no stand-in yet |
| R7, in part | Reversal, expiry and partial clearing | The rules define one final presentment only |
| R8 | The account obeys Regulation Z beyond the statement dates of V6 | No payments, interest, minimum payment or fees yet |
| R9, in part | The same output on native Linux and under another allocator | The reference machine is one WSL2 machine, and the suites use the default allocator |
| R10, in part | Arbitrary bytes at the ingress | The mutations are a fixed list of kinds; there is no fuzzer |
| R11 | 29 February, year rollover, and more than one statement per account | Every stream of §3 lies in January 2028; no suite runs the `year` set |
| R12 | Interest arithmetic is exact; balances near the 64-bit limit | No interest yet; amounts are bounded at intake |
| R13 | Tokens and virtual card numbers keep their mappings | The rules define none yet |
| R14 | It holds as accounts and transactions grow until memory or time runs out | No scale run is defined |
| — | Survives a real power loss | Only the model of §6.4 is attacked. It says nothing about a drive that acknowledges a sync it did not make, about a real file system's order of directory changes, or about a torn page together with lost writes |
| — | A sink that reports a full disk, a short write or a failed sync | No suite injects errors that a sink returns while the process lives on |
| — | More than two processes on one directory, or two that run different streams | N11 starts two on one stream |
| — | Metamorphic relations: reordering unrelated accounts, scaling every amount | The generator keeps existing accounts' purchases when accounts are added, but no suite uses the relation |

A row leaves this table in the change that adds its attack. No other document or summary states one of these claims as holding.

## 14. How a pass could mean nothing, and what prevents it

| Id | The empty pass | Prevention |
|---|---|---|
| X1 | Recovery ignored the savepoint and replayed from record 0; the digests agree | Resume offset and first epoch checked after every kill (§5.5), also for kills from outside (§5.7); `last_seek` in the sweeps (§6); a mutant that deletes the savepoint (§11.2) |
| X2 | A planned kill never happened, or a class always turned into another | Planned and landed counts must be equal; signal 9 and the evidence file are required for each; landed kills are summed per actual class (§5.5) |
| X3 | "Survives a crash" is read as "survives power loss" | Claims say `kill -9`; lost unsynced writes are attacked in a model and named as such (§6.4, §13.2) |
| X4 | Only a first run is ever killed, never a recovery | Up to `M` kills per run, a `restore` class, and a second kill in every exhaustive case (§5.3, §5.6) |
| X5 | Kills land only inside a commit, at a few epochs, in one topology | Six classes over every seam, every commit call, a drawn topology per life (§5.3, §5.6) |
| X6 | Outputs are empty, or lack the interesting cases | The coverage floor and `hostile` streams in every suite that touches the DLQ; `dense` where size matters (§3) |
| X7 | The engine is compared only with itself | Committed goldens, an oracle without shared code, invariants (§7 to §9) |
| X8 | Records after the last CHECKPOINT are in egress but not in the export | `start` refuses such a stream, and `run` checks the export's cursors (§2.2) |
| X9 | Planned faults did not land | Landed counts per kind are compared with the plan and must not be zero (§6.5) |
| X10 | The garbage tail always has one shape | Seeded lengths and content, partial records included (§5.3) |
| X11 | A check is made only under a condition that never holds, and reports no failure | Evaluated counts per assertion with a floor (§1.3) |
| X12 | Most planned kills come after the process has finished | Not landed is counted apart; in §5 it fails the run, in §5.7 the kill is drawn again up to a bound |

## 15. Tiers

| Tier | Runs | Build | Time limit on the reference machine |
|---|---|---|---|
| Fast | `cargo test -p nc-gym-card -p nc-gym-card-oracle`, the gate line of `AGENTS.md`: every suite but `external` and `mutants` at scale `fast`, and the self-tests of §8, §9 and §11.1 | debug | 5 minutes |
| Release | `cargo run --release -p nc-gym-card -- attack all` | release | 15 minutes |
| Long | `cargo run --release -p nc-gym-card -- attack all external --scale long`, then `attack mutants` | release | 2 hours |

- **Each suite runs its cases on a pool of threads**, one per available core, because Cargo runs test binaries one after another. A case has its own directory or its own in-memory world, so cases share nothing. Kills from outside run one at a time, since their landing depends on load.
- The limits are budgets for the suite's size, not measurements. A tier that exceeds its limit is reduced in scale or work moves to the next tier; no suite is dropped, and the coverage counts of §5.5 and §6.5 still have to be met.
- The fast tier is the merge gate. The release and long tiers run before a line is recorded in `RESULTS.md`.
- Tests are in `gym/card-year/tests/`, one file per suite, and start the binary through `CARGO_BIN_EXE_card-year`. Scratch is under `CARGO_TARGET_TMPDIR`.
- No verdict depends on speed. Clocks bound hangs, and time kills only in the `external` suite.
- The scale constants (seeds, kills per run, epochs, flips per region, subsets, floors) are in one table in `src/proof/`, so what a tier covers can be read in one place.

## Decisions & Alternatives

| Decision | Chosen | Rejected | Why |
|---|---|---|---|
| **How a seeded kill is delivered** | The process kills itself with `SIGKILL` at a planned call of a public seam | Kills from outside after a seeded delay; the `fault-inject` points of `nanocrick-core` | A delay is seeded but its landing depends on the machine, so nobody can replay it. The named points need a special build and cover only the savepoint commit. A wrapper reaches every storage, source, sink and tick call in the normal binary. |
| **Kill coordinates** | Class, epoch and index within that epoch | One global operation index | A restarted life has a different operation sequence from the first, so a global index could fall past its end. Epoch coordinates always exist and spread the kills over the stream. |
| **Index past the end of a commit or restore** | Lands on the next seam call | Knowing the engine's exact call counts; redrawing | Hard-coded counts would break with any engine change, and a redraw would make the schedule depend on them. |
| **What a plan holds** | Resolved values, with the topology and the tails of the life; the kill list prints plans | The raw draws, with class, epoch, index and tear only | A resolved plan replays one break without the schedule around it, and still means the same when the drawing rules change. Topology and tail can be the cause of a break. |
| **Whose garbage tail** | The tail before a start is drawn by, and listed with, the life about to start | The life just killed | It is an input of the life that must survive it, so that life's plan is complete. |
| **Epoch installed but not closed at a kill** | The next life writes its line, copies its image and checks its invariants at the end of its restore, from the restored header | No line; a line written before the installing call | Without it, the barrier most worth checking would be skipped, or a correct run would fail the comparison of epochs. A line written before would claim a commit that may not happen. |
| **Epoch numbers** | The ordinal in the list of CHECKPOINTs that pass host validation; the oracle gives the list for a stream that is not well formed | The `sequence_id`; the manifest's count less the mutations known to spoil a CHECKPOINT | In a mutated stream the ids have gaps, and what a mutation does to a record is a matter of the rules, not of the manifest. |
| **Barriers an edited stream must deliver** | As many as its manifest's `records_checkpoint`, when its base is well formed | Taking the oracle's list for every stream that is not well formed | The oracle predicts correctly that a forged CHECKPOINT silences all later ones. Agreement with it would let N3 pass. In a stream derived from a mutated one the loss of a barrier is intended, so its count promises nothing. |
| **Values `start` is told to expect** | From the manifest for a well-formed stream, from the oracle otherwise; the last epoch of a stream edited from a well-formed one from the manifest | The oracle for every stream | A plain run then needs no second model. The generator took the manifest's number of approvals from the oracle, so the evidence is the same. |
| **TICKs a kill can aim at** | Those that pass host validation | Every TICK record | A rejected TICK never reaches the handler, so a kill aimed at it would not land. |
| **Stream that disagrees with its manifest or with the parameters given** | `run` refuses with 65 | `run` generates the stream again | A run in progress must not lose its input, and no command replaces a finished stream. |
| **Locks** | `lock` for the process that runs a pipeline, `command.lock` for the command the user started | One file for both; `command.lock` alone | One file would make a command refuse its own `start`. `command.lock` alone would leave a run started by other code unprotected. |
| **Starting over** | An explicit `--fresh`, which removes results and evidence and keeps the stream and past kill runs | Telling the user which files to delete; starting over when the guard fires | A list of files is easy to get half right, and half right is what the guard refuses. Doing it unasked would delete complete outputs. |
| **Counts in the manifest of an altered stream** | The base's; only length, hash and kind are new | Those of the altered file | The old counts are what shows that a barrier is missing. |
| **Small stream for suites with many runs** | `short`, generated with its own parameters, and mutated like `golden` | A cut of `golden` and of `hostile` after an early CHECKPOINT | A cut holds a statement only as early as the drawn cycle days allow, keeps the full table size, and has a manifest of kind `edited`. Eight days with early cycle days give a small well-formed stream that ends as every other does. |
| **What R2 covers** | The savepoint pair, and "resumes from the newest valid image" | All storage, and "never loses a committed epoch" | Damage to a committed sink passes unnoticed at resume, so the wider claim is false. An epoch whose image was damaged is recomputed, not kept. |
| **What a kill run compares with** | A reference run made by the same command, plus every epoch line | A digest stored by an earlier run | The stored digest might come from another build. The reference also supplies the record offsets the plan needs. The cost is a second run. |
| **Bit flips in a kill run** | None; bit flips are attacked separately | Mixing flips into the kill schedule | With one valid image left, a flip must make the engine refuse. That is correct behavior and would end the run without a digest. |
| **Digest contents** | Egress, DLQ and export, each preceded by its length, under a version line | Hashing the three hashes; adding the ingress; hashing the image files | One pass over bytes is easy to reproduce with other tools. The input has its own hash, and the run tag ties the export to it. Which of the two files holds which epoch depends on restart history, so the pair is not comparable. |
| **Name of the default directory** | World or fixture name and a hash of the parameters | The stream identity | The identity is known only after generation, so a second `run` could not find the first. |
| **Where invariants are evaluated** | On the committed image, read back after the commit closes | In the settlement handler on the live table; in the operators | It checks what a restart would load, and it works on any exported file without the engine. |
| **What happens at a violation** | The run goes on and exits 1 at its end | Stopping at once | The first violating epoch is recorded either way, and a complete run can still be compared with the oracle. |
| **Large windows** | A fixture of their own, `dense` | Larger default worlds; a claim limited to small windows | Three days with one step a day fill the largest batch and ring at a small fraction of the records a default world would need. |
| **Where a stall starts** | At the push that carries a chosen record | At the n-th push | The number of pushes varies between topologies, and a push may be empty. |
| **Lost unsynced writes** | A small model in this leaf, over the public seams | Leaving it out; a lossy mode in `nanocrick-dst` | It is the one class of crash that neither `SIGKILL` nor `SimStorage` can show. `nanocrick-dst` belongs to another segment; the model can move there later. |
| **Simulator runner** | A runner of this leaf on the public parts of `nanocrick-dst` | Generalising `scenario::run_once` | That function belongs to a published crate of another segment. The runner is short. |
| **`nanocrick-dst` as a normal dependency** | Yes, although it brings `proptest` into the binary | A separate attack binary; tests only | `card-year attack` runs the same suites in a release build with one command. The package is not published. |
| **Hash maps** | Forbidden in both packages; ordered maps instead | Forbidding only iteration over them | A text scan cannot tell a lookup from an iteration. Ordered maps cost little here. |
| **Oracle interface** | One record in, one outcome out, slots as bytes on request | A function over a whole stream; typed slots | The generator needs the outcome of each record as it goes. Bytes keep the two sides from sharing a layout. |
| **Mutants** | A list of source replacements applied to a scratch copy | Hooks in the operators switched by a variable; an external mutation tool | Hooks would put test code in the decision path. A tool is a dependency the repository does not otherwise need, and cannot aim at a named guard. |
| **Altered committed sinks (N2)** | Detected by the digest and by `compare`, not at resume | A running hash of both sinks, checked at each resume | The hash would be a second record of truth outside the savepoint, with its own crash windows. The place for it is the savepoint header, which the engine owns. |
| **Deleted images (N4)** | Refuse when `epochs.tsv` shows a commit | Starting afresh as the engine does; refusing whenever a sink holds records | Silently cutting complete outputs to zero is the worst outcome. Records in a sink prove no commit: a kill before the first commit leaves them, and that run must be able to start again without `--fresh`. |
| **Clean barriers** | Decided by the checker from the ingress, by a rule that can only skip too much | The oracle's outcomes; a flag on the command line | The checker must stay independent of the oracle. A flag would let a user claim what the stream does not show. |
| **Foreign calls** | `kill` and `clock_gettime`, both in `probe` | Starting the program `kill`; a library crate; `Instant` for durations | A child process is not a kill at a chosen call. `CLOCK_MONOTONIC`, which `Instant` reads, follows clock adjustments. Two declarations need no crate. |
| **Overlap of two processes** | Built from pause points, plus simultaneous starts labelled as not replayable | Simultaneous starts only | The first replays from its plan. The second shows the ordinary case, a supervisor that starts a second copy. |
| **Pending directory changes in the lost-write model** | Each kept or lost on its own | A prefix in issue order | Losing a sink's name while keeping a later rename is what the engine is exposed to, and a prefix can never show it. |
| **Latency instants** | Read at the source and sink seams | The operator wrapper of `assemble` | A wrapper adds a call and a clock read around every operator. With one stage and a batch of one, the next pull marks the end of the record's work. |

## 16. Open questions and requests to other segments

Requests that arise from the attack suite. Those of the pipeline itself are in `../engine/engine-design.md` §8, among them a digest of the committed sinks (N2), a bound on or report of an epoch that jumps (N3), and a lock (N11).

1. **`NC-CORE-STATE`**: distinguish "no savepoint yet" from "savepoint files missing while the sinks hold records" (N4).
2. **`NC-DST-CONF`**: check the resume offset after each recovery in `nc-conformance crash` (X1), and fail its random loop when fewer kills land before exit than planned (X2). Its named fault points already fail when they do not kill.
3. **`NC-CORE-STATE`**: sync the directory entry of a file sink before the first commit counts its records (§6.4).
4. **`NC-DST-SIM`**: accept layout, profile and arbitrary partitions in `scenario::run_once`; offer the model of §6.4 as a mode of `SimStorage`.

Open:

1. Whether the full product of commit and restore kills (§5.6) fits the long tier for more than one epoch.
2. Whether kept images at every barrier are affordable for a full year, or `compare` should stream the oracle and the engine side by side.

## References

- `docs/intent/gym/card-year/card-year-design.md`: architecture, landing order, vocabulary
- `../rules/rules-design.md` §2 to §4, §7, §9; `../engine/engine-design.md` §5; `../world/world-design.md` §6 to §8
- `docs/intent/core/state/state-design.md` §4 to §7, §9: image format, commit, restore, export, storage seam
- `docs/intent/core/runtime/runtime-design.md` §2 to §5: stages, determinism, barriers and ticks, sources and sinks
- `docs/intent/dst/sim/sim-design.md` §4 to §6: `SimWorld`, operation log, faults
- `docs/intent/dst/conformance/conformance-design.md` §6: matrix runner and crash harness of the reference chain
