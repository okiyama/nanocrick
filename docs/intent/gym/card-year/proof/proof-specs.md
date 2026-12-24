# proof — EARS Specs (`NC-GYM-CARD-PROOF`)

Design: `proof-design.md`. Markers: `[x]` implemented, `[ ]` active gap, `[D]` deferred.

Words used below are those of `proof-design.md` §1.1: *barrier list*, *epoch*, *interval*, *life*, *survivor*. "The probe" is the wrapper around the four seams of the pipeline. `start` and `assemble` are the functions of the engine leaf. A refusal "with every file unchanged" may leave an empty lock file. "The kill-run parent" is the process of `card-year run --kill-seed` or `--kill-at` that starts the lives.

## 1. Commands, run directory, digest and the checks of `run`

### Commands

- [ ] **NC-GYM-CARD-PROOF-001** — If a `card-year` command line has an unknown flag, a missing value or a contradictory combination of flags, then `card-year` shall exit 64 without creating or changing any file.
- [ ] **NC-GYM-CARD-PROOF-002** — Where neither `--world`, a world parameter nor `--fixture` is given, `card-year generate` and `card-year run` shall use the world parameter set `slice`.
- [ ] **NC-GYM-CARD-PROOF-003** — Where `--fixture NAME` is given, `card-year generate` shall write the ingress and manifest of the fixture of that name.
- [ ] **NC-GYM-CARD-PROOF-004** — Where `--dir` is not given, `card-year generate` and `card-year run` shall use the directory `target/card-year/<name>-<h>` under the current directory, with `<name>` the world or fixture name and `<h>` the first 16 lowercase hexadecimal digits of a SHA-256 over the manifest's parameter lines and the generator version.
- [ ] **NC-GYM-CARD-PROOF-005** — Where the stream is a mutated fixture and `--dir` is not given, `card-year run` shall include the manifest's mutation lines in the hash that names the default directory.
- [ ] **NC-GYM-CARD-PROOF-006** — When `card-year mutate` completes, the target directory shall hold the mutated ingress and a manifest of kind `mutated`.
- [ ] **NC-GYM-CARD-PROOF-007** — When `card-year check-stream` finds a stream that breaks a well-formed property of the world leaf, it shall print the id of each broken property.
- [ ] **NC-GYM-CARD-PROOF-008** — When `card-year check-stream` finds a broken well-formed property, it shall exit 1.
- [ ] **NC-GYM-CARD-PROOF-009** — When `card-year export DIR` is run, it shall write the `savepoint export` of the newest valid image in `DIR`.
- [ ] **NC-GYM-CARD-PROOF-010** — When `card-year report statements --account A` is run on an image, it shall print one entry for each cut statement of account `A` in that image.
- [ ] **NC-GYM-CARD-PROOF-011** — When `card-year report decisions --account A` is run on an image, it shall print the response code and the state of each request of account `A` that the image records.
- [ ] **NC-GYM-CARD-PROOF-012** — When `card-year report summary` is run on an image, it shall print the same summary counts that `card-year run` prints for that image.
- [ ] **NC-GYM-CARD-PROOF-013** — The usage text of `card-year` shall not mention the internal `life` command.
- [ ] **NC-GYM-CARD-PROOF-014** — If a `card-year` check fails after the engine returned success, then `card-year` shall exit 1.
- [ ] **NC-GYM-CARD-PROOF-015** — If a `card-year` command has no failed check but could not carry out something it was asked to do, then it shall exit 2.
- [ ] **NC-GYM-CARD-PROOF-016** — When `card-year run` ends with an engine error, the last line of stderr shall contain the engine's error code name.

### Run directory

- [ ] **NC-GYM-CARD-PROOF-017** — While `card-year generate`, `card-year mutate`, `card-year run` or `card-year compare` works on a run directory, it shall hold an exclusive lock on the file `command.lock` in that directory.
- [ ] **NC-GYM-CARD-PROOF-018** — A life started by the kill-run parent shall not take a lock on `command.lock`.
- [ ] **NC-GYM-CARD-PROOF-019** — While `card-year run` calls `start`, no handle of the calling process outside `start` shall hold a lock on the file `lock` of the run directory.
- [ ] **NC-GYM-CARD-PROOF-020** — If the `command.lock` file of a run directory is locked by another process, then `card-year generate`, `card-year mutate`, `card-year run` and `card-year compare` on that directory shall exit 75 without waiting.
- [ ] **NC-GYM-CARD-PROOF-021** — When a process that held `command.lock` was killed with `SIGKILL`, the next command on that directory shall obtain the lock.
- [ ] **NC-GYM-CARD-PROOF-022** — When `card-year run` creates `epochs.tsv`, its first line shall be `format 1`.
- [ ] **NC-GYM-CARD-PROOF-023** — If `epochs.tsv` starts with a `format` line other than `format 1`, then `card-year run` shall exit 65 with every file unchanged.
- [ ] **NC-GYM-CARD-PROOF-024** — When a restore ends, `card-year run` shall append to `epochs.tsv` one `life` line with the life number, the epoch id and the ingress record offset of the resume point.
- [ ] **NC-GYM-CARD-PROOF-025** — When a commit closes, `card-year run` shall append to `epochs.tsv` one line with the life number, the epoch id, the ingress, egress and DLQ record offsets, and the `state_root` of the committed header.
- [ ] **NC-GYM-CARD-PROOF-026** — When a restore ends and `epochs.tsv` has no line for the epoch of the restored header, `card-year run` shall append that epoch's line from the restored header.
- [ ] **NC-GYM-CARD-PROOF-027** — If the last line of `epochs.tsv` has no newline when `card-year run` starts, then `card-year run` shall remove that partial line before it appends.
- [ ] **NC-GYM-CARD-PROOF-028** — Where `card-year run` works on a directory outside a kill run, the life number shall be the number of `life` lines already in `epochs.tsv`.
- [ ] **NC-GYM-CARD-PROOF-029** — If a line cannot be appended to `epochs.tsv`, then `card-year run` shall exit 74.
- [ ] **NC-GYM-CARD-PROOF-030** — Where `--keep-images all` is given, `card-year run` shall copy the image of every epoch it installs to `images/epoch-<epoch id>.img`.
- [ ] **NC-GYM-CARD-PROOF-031** — Where `--keep-images LIST` is given, `card-year run` shall copy only the images of the listed epochs.
- [ ] **NC-GYM-CARD-PROOF-032** — Where `--keep-images` is given, when a restore ends at an epoch that is selected and has no copy in `images/`, `card-year run` shall copy the restored image.
- [ ] **NC-GYM-CARD-PROOF-033** — If the copy of a selected image fails, then `card-year run` shall exit 74.
- [ ] **NC-GYM-CARD-PROOF-034** — When `card-year run` completes, `export.bin` in the run directory shall hold the `savepoint export` of the last epoch.
- [ ] **NC-GYM-CARD-PROOF-035** — When `card-year run` completes, `digest.txt` in the run directory shall hold the text that `run` printed to stdout.

### Digest

- [ ] **NC-GYM-CARD-PROOF-036** — The digest shall be the SHA-256 of the 29 ASCII bytes `nanocrick card-year digest 1` plus newline, followed by egress, DLQ and export in that order, each preceded by its length in bytes as a little-endian `u64`.
- [ ] **NC-GYM-CARD-PROOF-037** — When `card-year run` completes, the last line it prints to stdout shall be `digest` followed by the digest as 64 lowercase hexadecimal digits.
- [ ] **NC-GYM-CARD-PROOF-038** — When `card-year run` completes, it shall print the stream identity, which is the SHA-256 of the manifest file.
- [ ] **NC-GYM-CARD-PROOF-039** — When `card-year run` completes a run that began without a savepoint, it shall print `start` with the word `fresh`.
- [ ] **NC-GYM-CARD-PROOF-040** — When `card-year run` completes a run that began from a savepoint, it shall print on the `start` line the epoch and the ingress record offset it resumed from.
- [ ] **NC-GYM-CARD-PROOF-041** — When `card-year run` completes, it shall print the record count and SHA-256 of egress, of the DLQ and of the export's bytes, with the DLQ count broken down by reason.
- [ ] **NC-GYM-CARD-PROOF-042** — When `card-year run` completes, it shall print the counts of approvals by response code, by state and by flag, the number of statements cut, the sums of posted balances and of confirmed holds, `recon_breaks` and `ticks_ignored`.
- [ ] **NC-GYM-CARD-PROOF-043** — `card-year run` shall compute its printed summary counts from the export and not from counters kept during the run.
- [ ] **NC-GYM-CARD-PROOF-044** — If the CRC field of a dead letter does not match its bytes, then no `card-year` command shall report that as a failure.
- [ ] **NC-GYM-CARD-PROOF-045** — When a resumed run and an uninterrupted run of one stream complete, their stdout shall differ in no line but `start`.

### What `run` checks

- [ ] **NC-GYM-CARD-PROOF-046** — When `card-year run` finds no manifest in the run directory, it shall generate the stream there before it runs.
- [ ] **NC-GYM-CARD-PROOF-047** — When `card-year run` is given no world parameters and finds a manifest in the run directory, it shall run the stream of that manifest.
- [ ] **NC-GYM-CARD-PROOF-048** — If the world parameters given to `card-year run` differ from the manifest in the run directory, then `card-year run` shall exit 65 with the ingress and the manifest unchanged.
- [ ] **NC-GYM-CARD-PROOF-049** — `card-year run` shall run a run directory only through `start`.
- [ ] **NC-GYM-CARD-PROOF-050** — When `card-year run` calls `start` for a well-formed stream, it shall pass as expected values the manifest's `records_checkpoint` as last epoch, its `requests_expected_approved` as egress records, and 0 dead letters.
- [ ] **NC-GYM-CARD-PROOF-051** — When `card-year run` calls `start` for a stream edited from a well-formed base, it shall pass the manifest's `records_checkpoint` as the expected last epoch.
- [ ] **NC-GYM-CARD-PROOF-052** — When `card-year run` calls `start` for a stream that is mutated, or edited from a mutated base, it shall pass as the expected last epoch the epoch id of the last CHECKPOINT the oracle accepts.
- [ ] **NC-GYM-CARD-PROOF-053** — When `card-year run` calls `start` for a stream that is not well formed, it shall pass the numbers of egress records and dead letters that the oracle predicts.
- [ ] **NC-GYM-CARD-PROOF-054** — If the verdict that `start` returns is not a pass, then `card-year run` shall print each failed check with its required and found value.
- [ ] **NC-GYM-CARD-PROOF-055** — If `epochs.tsv` has a line for an installed epoch and neither `sp.a` nor `sp.b` exists, then `card-year run` shall exit 65 with every file unchanged.
- [ ] **NC-GYM-CARD-PROOF-056** — If `card-year run` refuses because both savepoint images are missing, then its message shall name restoring the images and `card-year run --fresh` as the two ways to go on.
- [ ] **NC-GYM-CARD-PROOF-057** — If `start` refuses an image without a run tag, then the message of `card-year run` shall name `card-year run --fresh`.
- [ ] **NC-GYM-CARD-PROOF-058** — Where `--fresh` is given, `card-year run` shall remove `sp.a`, `sp.b`, their temporary files, `egress.bin`, `dlq.bin`, `images/`, `export.bin`, `digest.txt` and `epochs.tsv` before it runs.
- [ ] **NC-GYM-CARD-PROOF-059** — Where `--fresh` is given, `card-year run` shall leave `ingress.bin`, `ingress.manifest` and every `kill-…/` directory unchanged.
- [ ] **NC-GYM-CARD-PROOF-060** — Where `--fresh` is given, `card-year run` shall remove `epochs.tsv` after every other file it removes.
- [ ] **NC-GYM-CARD-PROOF-061** — Where `--fresh` is given, `card-year run` shall start from record 0.
- [ ] **NC-GYM-CARD-PROOF-062** — Where `--fresh` is given, if the file `lock` of the run directory is locked by another process, then `card-year run` shall exit 75 without removing any file.
- [ ] **NC-GYM-CARD-PROOF-063** — Where `--fresh` is not given, no `card-year` command shall remove a savepoint image, a sink file or `epochs.tsv` of the run directory it was given.
- [ ] **NC-GYM-CARD-PROOF-064** — If `--fresh` is given together with `--kill-seed` or `--kill-at`, then `card-year run` shall exit 64.
- [ ] **NC-GYM-CARD-PROOF-065** — When egress or the DLQ holds records, no savepoint image exists and `epochs.tsv` has no line for an installed epoch, `card-year run` shall start from record 0.
- [ ] **NC-GYM-CARD-PROOF-066** — When `card-year run` completes, it shall exit 1 unless the epochs its probe saw installed are the entries of the barrier list after the resume point.
- [ ] **NC-GYM-CARD-PROOF-067** — When `card-year run` completes over a stream that is well formed or edited from a well-formed base, it shall exit 1 unless the barrier list is as long as the manifest's `records_checkpoint`.
- [ ] **NC-GYM-CARD-PROOF-068** — When `card-year run` completes, it shall exit 1 unless `records_in` equals the sum of `records_out`, `records_dlq`, `records_dropped` and `records_control`.
- [ ] **NC-GYM-CARD-PROOF-069** — When `card-year run` completes, it shall exit 1 unless the export header's egress and DLQ record offsets equal the record counts of the two sink files.
- [ ] **NC-GYM-CARD-PROOF-070** — If two lines of `epochs.tsv` for one epoch differ in any field but the life number, then `card-year run` shall exit 1.

## 2. Kill schedule

### Probe

- [ ] **NC-GYM-CARD-PROOF-071** — The probe shall forward every `Source`, `Sink`, `Storage` and `TickHandler` call to the wrapped object with its arguments and result unchanged.
- [ ] **NC-GYM-CARD-PROOF-072** — When a life reaches its planned kill, the probe shall send `SIGKILL` to its own process.
- [ ] **NC-GYM-CARD-PROOF-073** — When a life reaches its planned kill, the probe shall write what it did to `life-<j>.tsv` before it sends the signal.
- [ ] **NC-GYM-CARD-PROOF-074** — When a life has reached its planned kill, the probe shall let no later seam call of any thread complete.
- [ ] **NC-GYM-CARD-PROOF-075** — When a life reaches a planned pause, the probe shall let no seam call complete until the parent has created the file that ends the pause.
- [ ] **NC-GYM-CARD-PROOF-076** — When the planned kill is a torn `write_at`, the probe shall write exactly the planned number of leading bytes of that call to the file before the kill.
- [ ] **NC-GYM-CARD-PROOF-077** — When the planned kill is inside a sink record, the probe shall append exactly the planned number of leading bytes of that record to the sink file before the kill.
- [ ] **NC-GYM-CARD-PROOF-078** — The probe shall take the source's `restore_sidecar` call as the end of the restore.
- [ ] **NC-GYM-CARD-PROOF-079** — The probe shall take an egress `sync` as the opening of a commit only when a DLQ `sync` and then a storage call follow it.
- [ ] **NC-GYM-CARD-PROOF-080** — When the pipeline makes its final sink syncs at END_OF_STREAM, the probe shall record no commit.
- [ ] **NC-GYM-CARD-PROOF-081** — The probe shall record a commit as closed at the `sync_dir` after a creation rename, and at the `sync_data` after the header write of an in-place commit.

### From seed to plan

- [ ] **NC-GYM-CARD-PROOF-082** — When `card-year run --kill-seed K` derives the plan of life `j`, it shall draw eleven values from `SplitMix64::new(splitmix64_once(splitmix64_once(K) ^ j))`, in the order class, epoch, index, cut, partition, batch, ring, verification, egress tail, DLQ tail, fill seed.
- [ ] **NC-GYM-CARD-PROOF-083** — The kill schedule shall map `d0 mod 16` to the kill class as 0 to 5 `commit`, 6 to 8 `restore`, 9 and 10 `source`, 11 and 12 `egress`, 13 `dlq`, 14 and 15 `tick`.
- [ ] **NC-GYM-CARD-PROOF-084** — When a life after the first is planned with survivor `s`, `R = E - s` greater than 0 and `k` kills left, the target epoch shall be `s + 1 + (d1 mod w)` with `w = clamp(2R / (k + 1), min(2, R), R)`.
- [ ] **NC-GYM-CARD-PROOF-085** — When life 0 of a kill schedule is planned, its target epoch shall be `2 + (d1 mod min(w, E - 1))`.
- [ ] **NC-GYM-CARD-PROOF-086** — When life 0 of a kill schedule draws the class `restore`, its class shall become `commit`.
- [ ] **NC-GYM-CARD-PROOF-087** — When a `commit` kill is planned, its instant shall be call `d2 mod 16` of the target epoch's commit, counting seam calls from the egress `sync` as 0.
- [ ] **NC-GYM-CARD-PROOF-088** — When a `restore` kill is planned, its instant shall be call `d2 mod 20` of the life, counting seam calls from the first call of the restore as 0.
- [ ] **NC-GYM-CARD-PROOF-089** — If a planned `commit` or `restore` call index is past the last call of that commit or restore, then the kill shall land on the next seam call after it.
- [ ] **NC-GYM-CARD-PROOF-090** — When a `source` kill is planned at ingress position `p`, which is the `(d2 mod length)`-th position of the target interval counted from 0, the probe shall cut short at `p` the pull that would cross `p`, and kill at the next pull.
- [ ] **NC-GYM-CARD-PROOF-091** — When an `egress` or `dlq` kill is planned, at the `(d2 mod count)`-th record of that sink in the target interval counted from 0, the probe shall kill after all earlier records of that sink and `d3 mod 128` bytes of that record are written.
- [ ] **NC-GYM-CARD-PROOF-092** — When a `tick` kill is planned, at the `(d2 mod count)`-th accepted TICK of the target interval counted from 0, the probe shall kill on entry to the settlement handler for that TICK when `d3` is even and after the handler returns when `d3` is odd.
- [ ] **NC-GYM-CARD-PROOF-093** — When an interval has no egress record, no DLQ record or no TICK that passes host validation, a kill of the class `egress`, `dlq` or `tick` respectively that targets that interval shall become a `source` kill in the same interval.
- [ ] **NC-GYM-CARD-PROOF-094** — The kill schedule shall count as targets of the class `tick` only TICK records that pass host validation.
- [ ] **NC-GYM-CARD-PROOF-095** — When a life is planned with no epoch left to commit, its plan shall be `restore` when `d0` is even and `source` at the END_OF_STREAM record when `d0` is odd.
- [ ] **NC-GYM-CARD-PROOF-096** — When a `commit` kill falls on a `write_at` of `length` bytes that is not a header write and `d3` is odd, the write shall be torn after `(d3 >> 1) mod length` bytes.
- [ ] **NC-GYM-CARD-PROOF-097** — When a `commit` kill falls on a header write and `d3` is odd, the write shall be torn after `(d3 >> 1) mod 129` bytes.
- [ ] **NC-GYM-CARD-PROOF-098** — When a header write is torn, the kill schedule shall count its epoch as installed only when the first 128 bytes of the file equal the first 128 bytes of the new header.
- [ ] **NC-GYM-CARD-PROOF-099** — When a life of a kill schedule is planned, its partition shall be entry `d4 mod 4` of `3`, `2,1`, `1,2`, `1,1,1`.
- [ ] **NC-GYM-CARD-PROOF-100** — When a life of a kill schedule is planned, its batch size shall come from {1, 2, 3, 7, 64, 333, 4096} by `d5`, its ring capacity from {1, 2, 4, 16, 1024} by `d6`, and its ownership verification from `d7`, each by remainder.
- [ ] **NC-GYM-CARD-PROOF-101** — When the kill-run parent starts a life, it shall first append `d8 mod 512` bytes to egress and then `d9 mod 512` bytes to the DLQ, taken in that order from `SplitMix64::new(d10)` of the life about to start.

### Kill runs

- [ ] **NC-GYM-CARD-PROOF-102** — When `card-year run --kill-seed` is given without `--kills`, it shall plan 25 kills.
- [ ] **NC-GYM-CARD-PROOF-103** — If `--kills 0` is given, then `card-year run` shall exit 64.
- [ ] **NC-GYM-CARD-PROOF-104** — If a kill run is asked for on a stream whose barrier list has fewer than 2 entries, then `card-year run` shall exit 64.
- [ ] **NC-GYM-CARD-PROOF-105** — When a kill run starts, it shall run the stream once uninterrupted, in a child process and in the directory `reference/`, before the first kill.
- [ ] **NC-GYM-CARD-PROOF-106** — When a kill run finds an existing directory of its own name, it shall remove that directory before it starts.
- [ ] **NC-GYM-CARD-PROOF-107** — When a kill run prepares `reference/` and `killed/`, each shall hold the stream's ingress as a hard link and a copy of its manifest.
- [ ] **NC-GYM-CARD-PROOF-108** — When all planned kills have landed, the kill-run parent shall start one further life with no kill planned.
- [ ] **NC-GYM-CARD-PROOF-109** — If the last life of a kill run does not reach END_OF_STREAM, then `card-year run` shall exit 1.
- [ ] **NC-GYM-CARD-PROOF-110** — When a kill run completes, `card-year run` shall exit 1 unless the digest of `killed/` equals the digest of `reference/`.
- [ ] **NC-GYM-CARD-PROOF-111** — When a kill run completes, `card-year run` shall exit 1 unless `killed/` and `reference/` have epoch lines for the same `E` distinct epochs with equal offsets and equal `state_root`.
- [ ] **NC-GYM-CARD-PROOF-112** — When a kill run completes, `card-year run` shall print the kill list, then the summary, with the digest as the last line.
- [ ] **NC-GYM-CARD-PROOF-113** — When a kill run succeeds, it shall keep `kills.txt` and every `life-<j>.tsv` and remove `reference/` and `killed/`.
- [ ] **NC-GYM-CARD-PROOF-114** — When a kill run fails, it shall keep `reference/` and `killed/`.
- [ ] **NC-GYM-CARD-PROOF-115** — If a life of a kill run exceeds its time limit, then the kill-run parent shall kill the life's process group and report a failure.
- [ ] **NC-GYM-CARD-PROOF-116** — The time limit of a life started by `card-year run` shall be that of `nc_conformance::cell::time_limit()`.
- [ ] **NC-GYM-CARD-PROOF-117** — Where a suite runs at scale `fast`, the time limit of each life shall be 60 seconds.

### Plans and replay

- [ ] **NC-GYM-CARD-PROOF-118** — When a kill run prints its kill list, each line shall start with a `--kill-at` argument that `card-year run` accepts unchanged.
- [ ] **NC-GYM-CARD-PROOF-119** — Each `--kill-at` plan in a kill list shall hold the resolved class, epoch, index and cut, the partition, batch size, ring capacity and verification of the life, and its two tail lengths with their fill seed.
- [ ] **NC-GYM-CARD-PROOF-120** — When a kill list line is printed, its comment shall give the class drawn and the survivor.
- [ ] **NC-GYM-CARD-PROOF-121** — When a kill list line describes a `commit` kill, its comment shall give the kind of commit.
- [ ] **NC-GYM-CARD-PROOF-122** — When a `commit` or `restore` kill lands past the last call of its phase, the kill list shall show its index as `after` and name no call.
- [ ] **NC-GYM-CARD-PROOF-123** — When all plans of a kill list are given back to `card-year run --kill-at` in order over the same stream, the kills shall land at the same instants with the same survivors.
- [ ] **NC-GYM-CARD-PROOF-124** — When explicit `--kill-at` plans end without a `finish` plan, `card-year run` shall add a finishing life with the default topology and no tail.
- [ ] **NC-GYM-CARD-PROOF-125** — If a `--kill-at` plan cannot land, then `card-year run` shall exit 1 and report a kill that did not land.
- [ ] **NC-GYM-CARD-PROOF-126** — When one kill schedule is run twice over one stream with the same `K` and number of kills, the two kill lists shall be byte-identical.

### Checks after a kill

- [ ] **NC-GYM-CARD-PROOF-127** — If a life with a planned kill ends in any way but death by signal 9, then the kill-run parent shall count the kill as not landed.
- [ ] **NC-GYM-CARD-PROOF-128** — If the evidence file of a killed life does not name the planned instant, then the kill-run parent shall count the kill as not landed.
- [ ] **NC-GYM-CARD-PROOF-129** — If a kill of a kill run did not land, then `card-year run` shall exit 1.
- [ ] **NC-GYM-CARD-PROOF-130** — When a life was killed, the kill-run parent shall fail the run unless the newest valid image on disk holds the epoch the plan predicts as survivor.
- [ ] **NC-GYM-CARD-PROOF-131** — When a life was killed and the survivor is at least 1, the kill-run parent shall fail the run unless the surviving header's ingress offset is one more than the index of that epoch's CHECKPOINT.
- [ ] **NC-GYM-CARD-PROOF-132** — When a life was killed and the survivor is at least 1, the kill-run parent shall fail the run unless the surviving header's sink offsets and `state_root` equal the reference run's line for that epoch.
- [ ] **NC-GYM-CARD-PROOF-133** — When a life was killed and the survivor is 0, the kill-run parent shall fail the run unless neither `sp.a` nor `sp.b` exists.
- [ ] **NC-GYM-CARD-PROOF-134** — When a life completes its restore after a kill, the kill-run parent shall fail the run unless the source was positioned at the survivor's ingress offset, or at 0 for survivor 0.
- [ ] **NC-GYM-CARD-PROOF-135** — When a life commits an epoch after a kill, the kill-run parent shall fail the run unless the first epoch it commits is the one after the survivor.
- [ ] **NC-GYM-CARD-PROOF-136** — When the finishing life of a kill run ends, the kill-run parent shall fail the run unless the verdict of `start` for that life is a pass.
- [ ] **NC-GYM-CARD-PROOF-137** — When a kill run in which some survivor was at least 1 ends, the kill-run parent shall fail the run unless at least one life resumed above record 0.

### What every suite reports

- [ ] **NC-GYM-CARD-PROOF-138** — When a suite of `card-year attack` ends, it shall print for each kind of fault the number planned and the number landed.
- [ ] **NC-GYM-CARD-PROOF-139** — If a planned fault did not land, then a suite of `card-year attack` shall count it apart from the passed cases.
- [ ] **NC-GYM-CARD-PROOF-140** — When a suite of `card-year attack` ends, it shall print for each of its assertions the number of cases in which the assertion was evaluated.
- [ ] **NC-GYM-CARD-PROOF-141** — If the condition of a conditional assertion did not hold in a case, then a suite of `card-year attack` shall not count that case as evaluated for that assertion.
- [ ] **NC-GYM-CARD-PROOF-142** — If an assertion of a suite of `card-year attack` was evaluated in fewer cases than its floor in the table of scale constants, then the suite shall fail.
- [ ] **NC-GYM-CARD-PROOF-143** — The table of scale constants shall give every assertion of every suite a floor of at least 1.
- [ ] **NC-GYM-CARD-PROOF-144** — When a suite of `card-year attack` that restarts runs ends, it shall print the number of lives that resumed above record 0 apart from the number that started at record 0.

### Suite `kills`

- [ ] **NC-GYM-CARD-PROOF-145** — When `card-year attack kills` ends, it shall print, per kill class, the number of kills drawn and the number landed as that class.
- [ ] **NC-GYM-CARD-PROOF-146** — If no kill landed for one of the classes `commit`, `restore`, `source`, `egress`, `dlq` and `tick` over all runs of `card-year attack kills`, then the suite shall fail.
- [ ] **NC-GYM-CARD-PROOF-147** — If no kill landed inside one of the commit kinds creation, rewrite after a restart, and in place from the cache over all runs of `card-year attack kills`, then the suite shall fail.
- [ ] **NC-GYM-CARD-PROOF-148** — If no `commit` kill or no `restore` kill landed as `after` over all runs of `card-year attack kills`, then the suite shall fail.
- [ ] **NC-GYM-CARD-PROOF-149** — If no `dlq` kill landed while the committed DLQ offset was above 0 over all runs of `card-year attack kills`, then the suite shall fail.
- [ ] **NC-GYM-CARD-PROOF-150** — Where the scale is `fast`, `card-year attack kills` shall run seeded schedules over `short` and `hostile-short`.
- [ ] **NC-GYM-CARD-PROOF-151** — Where the scale is `release` or `long`, `card-year attack kills` shall also run seeded schedules over `golden` and `hostile`.
- [ ] **NC-GYM-CARD-PROOF-152** — Where the scale is `long`, `card-year attack kills` shall run one schedule of 300 kills over the world parameter set `slice`.

### Exhaustive barrier kills

- [ ] **NC-GYM-CARD-PROOF-153** — When `card-year attack barriers` attacks an epoch, it shall kill once at every seam call of that epoch's commit.
- [ ] **NC-GYM-CARD-PROOF-154** — When `card-year attack barriers` attacks an epoch, it shall tear every `write_at` of that commit at 1 byte, at half its length and at one byte short of its length.
- [ ] **NC-GYM-CARD-PROOF-155** — Where the scale is `release` or `long`, `card-year attack barriers` shall tear every header write at each length from 0 to 128 bytes.
- [ ] **NC-GYM-CARD-PROOF-156** — Where the scale is `fast`, `card-year attack barriers` shall tear every header write at every eighth length from 0 to 128 bytes.
- [ ] **NC-GYM-CARD-PROOF-157** — When `card-year attack barriers` attacks an epoch above 2, it shall attack it once in a life started from the epoch before and once in a life started from two epochs before.
- [ ] **NC-GYM-CARD-PROOF-158** — When a kill of `card-year attack barriers` has landed, the suite shall kill the next life once during its restore, before a third life finishes the run.
- [ ] **NC-GYM-CARD-PROOF-159** — When `card-year attack barriers` ends, the kills during restore shall have covered every seam call of a restore that finds two images.
- [ ] **NC-GYM-CARD-PROOF-160** — Where the scale is `fast`, `card-year attack barriers` shall attack epochs 1, 2 and 3, the first epoch with a statement and the last epoch of `short`.
- [ ] **NC-GYM-CARD-PROOF-161** — Where the scale is `release`, `card-year attack barriers` shall attack every epoch of `short`.
- [ ] **NC-GYM-CARD-PROOF-162** — Where the scale is `long`, `card-year attack barriers` shall attack every epoch of `golden` and `hostile`.
- [ ] **NC-GYM-CARD-PROOF-163** — Where the scale is `long`, `card-year attack barriers` shall run every pair of a commit call and a restore call for one epoch committed in place.
- [ ] **NC-GYM-CARD-PROOF-164** — When a run of `card-year attack barriers` finishes, the suite shall fail unless its digest and epoch lines equal those of an uninterrupted run.

## 3. Topology, invariants, oracle, determinism

### Matrix

- [ ] **NC-GYM-CARD-PROOF-165** — The full topology matrix shall run every combination of partition `3`, `2,1`, `1,2`, `1,1,1`, batch size 1, 7, 4096, ring capacity 1, 2, 1024 and ownership verification on and off, with one ring capacity for the partition `3`: 60 cells per stream.
- [ ] **NC-GYM-CARD-PROOF-166** — Where the scale is `fast`, `card-year attack matrix` shall run per stream the four partitions at the default batch size and ring capacity, and batch size 1 and 4096, ring capacity 1 and 1024 and verification on and off for the partitions `2,1` and `1,1,1`.
- [ ] **NC-GYM-CARD-PROOF-167** — If the number of cells `card-year attack matrix` ran differs from the number computed from its axes, then the suite shall fail.
- [ ] **NC-GYM-CARD-PROOF-168** — When a matrix cell over `golden` or `hostile` completes, `card-year attack matrix` shall fail unless its egress, DLQ, export and digest equal the committed goldens.
- [ ] **NC-GYM-CARD-PROOF-169** — When a matrix cell over a stream without committed goldens completes, `card-year attack matrix` shall fail unless its outputs equal those of the partition `3` with default settings.
- [ ] **NC-GYM-CARD-PROOF-170** — `card-year attack matrix` shall run over `golden`, `hostile` and `dense` at every scale.
- [ ] **NC-GYM-CARD-PROOF-171** — Where the scale is `release` or `long`, `card-year attack matrix` shall run the full matrix over `golden`, `hostile`, `dense` and `dense-hostile`.
- [ ] **NC-GYM-CARD-PROOF-172** — Where the scale is `long`, `card-year attack matrix` shall also run over the world parameter set `slice`.
- [ ] **NC-GYM-CARD-PROOF-173** — When `card-year attack matrix` runs, it shall also run the partitions `3`, `2,1` and `1,1,1` as `card-year run` processes over real files and compare them with the same expected outputs.

### Invariants

- [ ] **NC-GYM-CARD-PROOF-174** — When the invariant checker evaluates an image, it shall evaluate each of the invariants V1 to V13 of the rules leaf, whether or not the stream is well formed.
- [ ] **NC-GYM-CARD-PROOF-175** — When the invariant checker evaluates an image at a clean barrier, it shall evaluate the invariants V14, V15 and V16 of the rules leaf.
- [ ] **NC-GYM-CARD-PROOF-176** — When the invariant checker evaluates an image at a barrier that is not clean, it shall report V14, V15 and V16 as skipped.
- [ ] **NC-GYM-CARD-PROOF-177** — The invariant checker shall take a barrier as clean when every record between its CHECKPOINT and the last TICK before it that passes host validation, is stamped within `START_NS ..= END_NS` and is stamped later than every earlier such TICK is a control record.
- [ ] **NC-GYM-CARD-PROOF-178** — When no TICK before a CHECKPOINT passes host validation with a timestamp within `START_NS ..= END_NS`, the invariant checker shall take that barrier as clean only when every record before the CHECKPOINT is a control record.
- [ ] **NC-GYM-CARD-PROOF-179** — The invariant checker shall call no function of `nc-gym-card-oracle`.
- [ ] **NC-GYM-CARD-PROOF-180** — When the invariant checker has evaluated a run, it shall print the number of barriers it took as clean and the number it did not.
- [ ] **NC-GYM-CARD-PROOF-181** — If a barrier of a well-formed stream is not clean, then the invariant checker shall report a failure.
- [ ] **NC-GYM-CARD-PROOF-182** — When `card-year check` is given an image outside a run directory, it shall report V14, V15, V16 and V17 as skipped.
- [ ] **NC-GYM-CARD-PROOF-183** — Where `--previous IMAGE` is given, `card-year check` shall evaluate V18 between that image and the checked one.
- [ ] **NC-GYM-CARD-PROOF-184** — When the invariant checker evaluates an image of a run directory, it shall evaluate V17 against the egress file up to the image's egress offset, whether or not the stream is well formed.
- [ ] **NC-GYM-CARD-PROOF-185** — Where the image of the previous epoch is available, the invariant checker shall evaluate V18 between the two images.
- [ ] **NC-GYM-CARD-PROOF-186** — Where the stream is well formed, the invariant checker shall report a violation when `recon_breaks` is not 0, when `ticks_ignored` is not 0, or when an approval has a flag set.
- [ ] **NC-GYM-CARD-PROOF-187** — When the invariant checker reports a violation, the report shall name the invariant, the epoch, the slot, the field, the expected value and the found value.
- [ ] **NC-GYM-CARD-PROOF-188** — If the invariant checker could not evaluate an invariant, then its output shall name that invariant as skipped.
- [ ] **NC-GYM-CARD-PROOF-189** — When `card-year check` finds a violated invariant, it shall exit 1.
- [ ] **NC-GYM-CARD-PROOF-190** — Where `--check-invariants` is given, when a commit closes, `card-year run` shall evaluate the invariants on the image read back from disk.
- [ ] **NC-GYM-CARD-PROOF-191** — Where `--check-invariants` is given, when a restore ends at an epoch that has no line in `epochs.tsv`, `card-year run` shall evaluate the invariants on the restored image.
- [ ] **NC-GYM-CARD-PROOF-192** — Where `--check-invariants` is given, if an invariant is violated, then `card-year run` shall continue to the end of the stream.
- [ ] **NC-GYM-CARD-PROOF-193** — Where `--check-invariants` is given, if an invariant was violated, then `card-year run` shall exit 1 and name the first violating epoch.
- [ ] **NC-GYM-CARD-PROOF-194** — Where `--check-invariants` is given, `card-year run` shall print the number of epochs whose image was checked and the length `E` of the barrier list.
- [ ] **NC-GYM-CARD-PROOF-195** — Where `--check-invariants` is given, if no check failed and fewer than `E` epochs were checked, then `card-year run` shall exit 2.
- [ ] **NC-GYM-CARD-PROOF-196** — Where `--check-invariants` is given to a kill run, `card-year run` shall count as checked every epoch that any of its lives checked.
- [ ] **NC-GYM-CARD-PROOF-197** — When `card-year attack invariants` runs, it shall evaluate the invariants at every barrier of `golden` and `hostile`.
- [ ] **NC-GYM-CARD-PROOF-198** — Where the scale is `release` or `long`, `card-year attack invariants` shall evaluate the invariants at every barrier of `dense` and of every fixture `hostile-<kind>`.
- [ ] **NC-GYM-CARD-PROOF-199** — Where the scale is `long`, `card-year attack invariants` shall evaluate the invariants at every barrier of the world parameter set `slice`.
- [ ] **NC-GYM-CARD-PROOF-200** — When `card-year attack invariants` runs, it shall evaluate the invariants at every barrier of one run that was killed and resumed.
- [ ] **NC-GYM-CARD-PROOF-201** — For each of the invariants V1 to V18, a test shall change one field the invariant reads in images on which it holds, and require the invariant checker to report that invariant.
- [ ] **NC-GYM-CARD-PROOF-202** — When the stored response of a declined approval is changed from `DECLINED_FUNDS` to `DECLINED_NOT_OPEN` in an image, a test shall require that the invariant checker reports no violation.
- [ ] **NC-GYM-CARD-PROOF-203** — When the stored response of a declined approval is changed from `DECLINED_FUNDS` to `DECLINED_NOT_OPEN` in an image, a test shall require that `card-year compare` reports that approval's slot.

### Interface of the oracle

- [ ] **NC-GYM-CARD-PROOF-204** — The package `nc-gym-card-oracle` shall depend on no crate of the nanocrick workspace.
- [ ] **NC-GYM-CARD-PROOF-205** — The package `nc-gym-card-oracle` shall include no source file of `nc-gym-card`.
- [ ] **NC-GYM-CARD-PROOF-206** — When `Model::new` of `nc-gym-card-oracle` is given accepted values of `A`, `START_DAY`, `DAYS`, `N`, `I` and `RUN_TAG`, it shall return a model of the state before the first record.
- [ ] **NC-GYM-CARD-PROOF-207** — If `Model::new` of `nc-gym-card-oracle` is given a parameter the rules leaf does not accept, then it shall return an error that names the parameter.
- [ ] **NC-GYM-CARD-PROOF-208** — When `Model::push` of `nc-gym-card-oracle` is given a 128-byte record, it shall return whether the record is written to egress.
- [ ] **NC-GYM-CARD-PROOF-209** — When `Model::push` of `nc-gym-card-oracle` is given a record that is dead-lettered, it shall return the dead-letter reason and the operator index.
- [ ] **NC-GYM-CARD-PROOF-210** — When `Model::push` of `nc-gym-card-oracle` is given a CHECKPOINT record, it shall return whether the CHECKPOINT was accepted.
- [ ] **NC-GYM-CARD-PROOF-211** — When `Model::push` of `nc-gym-card-oracle` is given an accepted TICK, an accepted END_OF_STREAM or a dropped leg, it shall return an outcome with no egress, no dead letter and no accepted CHECKPOINT.
- [ ] **NC-GYM-CARD-PROOF-212** — When `Model::push` of `nc-gym-card-oracle` is called after an accepted END_OF_STREAM, it shall leave the bytes of `Model::slots` unchanged.
- [ ] **NC-GYM-CARD-PROOF-213** — When `Model::slots` of `nc-gym-card-oracle` is called, it shall return `slot_count × 64` bytes that hold the slot region as of the last record pushed.
- [ ] **NC-GYM-CARD-PROOF-214** — The function `record_crc` of `nc-gym-card-oracle` shall return the CRC the rules leaf defines for a 128-byte record.
- [ ] **NC-GYM-CARD-PROOF-215** — When two models of `nc-gym-card-oracle` that differ only in `RUN_TAG` are given the same records, they shall return the same outcomes.

### Comparison with the oracle

- [ ] **NC-GYM-CARD-PROOF-216** — When `card-year compare` runs, it shall take the model's parameters from the manifest and the run tag from the manifest's SHA-256.
- [ ] **NC-GYM-CARD-PROOF-217** — When `card-year compare` runs, it shall build the expected egress and DLQ files from the ingress and the oracle's outcomes, using the oracle's CRC function.
- [ ] **NC-GYM-CARD-PROOF-218** — When `card-year compare` checks an epoch, it shall compare all `slot_count × 64` bytes of the image's slot region with `Model::slots`, reserved bytes included.
- [ ] **NC-GYM-CARD-PROOF-219** — When `card-year compare` has checked the requested epochs without a difference, it shall compare both sink files with the expected ones byte for byte.
- [ ] **NC-GYM-CARD-PROOF-220** — Where `--epochs` is not given, `card-year compare` shall check the last epoch.
- [ ] **NC-GYM-CARD-PROOF-221** — Where `--epochs all` is given, `card-year compare` shall check every entry of the barrier list in ascending order.
- [ ] **NC-GYM-CARD-PROOF-222** — When `card-year compare` needs an image that was not kept, it shall run the pipeline again over the same stream in a scratch directory to make the image.
- [ ] **NC-GYM-CARD-PROOF-223** — If the `state_root` of an image that `card-year compare` made again differs from the compared run's line in `epochs.tsv`, then `card-year compare` shall exit 1.
- [ ] **NC-GYM-CARD-PROOF-224** — When `card-year compare` finds a difference, it shall exit 1.
- [ ] **NC-GYM-CARD-PROOF-225** — When `card-year compare` has found a difference, it shall check no later epoch.
- [ ] **NC-GYM-CARD-PROOF-226** — When `card-year compare` finds a difference in a slot, it shall print the epoch, the slot id and kind, the first differing field with its byte range, and both values.
- [ ] **NC-GYM-CARD-PROOF-227** — When `card-year compare` finds a difference in a slot, it shall print the number of slots that differ at that epoch.
- [ ] **NC-GYM-CARD-PROOF-228** — When `card-year compare` finds a difference in a slot, it shall print the latest ingress records addressed to that slot, at most eight.
- [ ] **NC-GYM-CARD-PROOF-229** — When `card-year compare` finds a difference in a sink, it shall print the index of the first differing record, both records decoded, and the ingress index the oracle derived the record from.
- [ ] **NC-GYM-CARD-PROOF-230** — When one byte of a slot, of an egress record or of a DLQ record of a finished run is changed, `card-year compare` shall report that slot or record as the first difference.
- [ ] **NC-GYM-CARD-PROOF-231** — When `card-year attack oracle` runs, it shall compare every barrier of `golden`, `hostile` and `dense`.
- [ ] **NC-GYM-CARD-PROOF-232** — Where the scale is `release` or `long`, `card-year attack oracle` shall compare every fixture `hostile-<kind>`.
- [ ] **NC-GYM-CARD-PROOF-233** — Where the scale is `release` or `long`, `card-year attack oracle` shall compare every barrier of `dense-hostile`.
- [ ] **NC-GYM-CARD-PROOF-234** — Where the scale is `release`, `card-year attack oracle` shall compare the last barrier of the world parameter set `slice`.
- [ ] **NC-GYM-CARD-PROOF-235** — Where the scale is `long`, `card-year attack oracle` shall compare every barrier of the world parameter set `slice`.
- [ ] **NC-GYM-CARD-PROOF-236** — Where the scale is `long`, `card-year attack oracle` shall compare every barrier of ten further streams made with the parameters of `golden` and other seeds.

### Determinism

- [ ] **NC-GYM-CARD-PROOF-237** — When the generator runs twice with the same parameters, `card-year attack determinism` shall require byte-identical ingress and manifest files.
- [ ] **NC-GYM-CARD-PROOF-238** — When the generator runs with two different seeds, `card-year attack determinism` shall require different ingress files.
- [ ] **NC-GYM-CARD-PROOF-239** — When one stream is run in two processes and two directories, `card-year attack determinism` shall require equal digests and equal epoch lines apart from the life number, for `short` and `hostile-short`.
- [ ] **NC-GYM-CARD-PROOF-240** — Where the scale is `release` or `long`, `card-year attack determinism` shall require equal digests and equal epoch lines, apart from the life number, from two processes that run `golden`.
- [ ] **NC-GYM-CARD-PROOF-241** — Where the scale is `long`, `card-year attack determinism` shall require equal digests and equal epoch lines, apart from the life number, from two processes that run the world parameter set `slice`.
- [ ] **NC-GYM-CARD-PROOF-242** — If a `.rs` file of `nc-gym-card` or `nc-gym-card-oracle` that is not exempt contains, outside line comments, one of the identifiers `SystemTime`, `Instant`, `UNIX_EPOCH`, `HashMap`, `HashSet`, `RandomState`, `f32` or `f64`, or a floating-point literal, then the source scan test shall fail.
- [ ] **NC-GYM-CARD-PROOF-243** — The source scan test shall exempt the file of the module `measure` from the clock identifiers only.
- [ ] **NC-GYM-CARD-PROOF-244** — The source scan test shall exempt no file from all identifiers but the one that holds the scanner.
- [ ] **NC-GYM-CARD-PROOF-245** — If a `.rs` file of `nc-gym-card` outside the module `probe` contains `unsafe` code, then the source scan test shall fail.
- [ ] **NC-GYM-CARD-PROOF-246** — When the source scan test runs, it shall first require that every forbidden identifier is found in a planted sample.

## 4. Fixtures and coverage floor

- [ ] **NC-GYM-CARD-PROOF-247** — The fixture `golden` shall be the world parameter set `slice` with 24 accounts and `burst_permille` 50.
- [ ] **NC-GYM-CARD-PROOF-248** — The fixture `short` shall be the world parameter set `slice` with 24 accounts, `approvals_per_account` 64, 8 days, `settlement_period_s` 14,400, `burst_permille` 100 and cycle days 5 to 7.
- [ ] **NC-GYM-CARD-PROOF-249** — The fixture `dense` shall be the world parameter set `slice` with 200 accounts, `approvals_per_account` 128, 3 days, `settlement_period_s` 86,400 and `burst_permille` 1,000.
- [ ] **NC-GYM-CARD-PROOF-250** — The fixture `hostile` shall be `golden` with every mutation kind of the world leaf applied twice under a constant mutation seed.
- [ ] **NC-GYM-CARD-PROOF-251** — The fixture `hostile-short` shall be `short` with every mutation kind of the world leaf applied once under a constant mutation seed.
- [ ] **NC-GYM-CARD-PROOF-252** — For each mutation kind of the world leaf, the fixture `hostile-<kind>` shall be `golden` with that kind alone applied three times.
- [ ] **NC-GYM-CARD-PROOF-253** — The fixture `dense-hostile` shall be `dense` with 200 applications of the mutation kind `corrupt_record`.
- [ ] **NC-GYM-CARD-PROOF-254** — The fixtures `golden` and `short` shall each have a `slot_count` above 1,024 that is not a multiple of 64.
- [ ] **NC-GYM-CARD-PROOF-255** — The fixture `dense` shall have at least one window between two TICKs that holds more than 4,096 records.
- [ ] **NC-GYM-CARD-PROOF-256** — When `short` has been run, the image of epoch 5 shall hold no cut statement and the image of epoch 6 at least one.
- [ ] **NC-GYM-CARD-PROOF-257** — The fixtures `golden` and `short` shall each contain a record of every record kind the rules leaf defines.
- [ ] **NC-GYM-CARD-PROOF-258** — When `golden` or `short` has been run, its export shall hold approvals with each of the response codes `APPROVED`, `DECLINED_FUNDS` and `UNLOGGED`.
- [ ] **NC-GYM-CARD-PROOF-259** — When `golden` or `short` has been run, its export shall hold approvals in each of the states `OPEN`, `CLEARED` and `DECLINED`.
- [ ] **NC-GYM-CARD-PROOF-260** — When `golden` or `short` has been run, its export shall hold at least one cut statement.
- [ ] **NC-GYM-CARD-PROOF-261** — When `hostile` or `hostile-short` has been run, its DLQ shall hold records with each of the reasons 1 to 11.
- [ ] **NC-GYM-CARD-PROOF-262** — When `hostile` or `hostile-short` has been run, its export shall hold approvals with each of the response codes `APPROVED`, `DECLINED_FUNDS`, `DECLINED_NOT_OPEN`, `DECLINED_NO_ROUTE` and `UNLOGGED`.
- [ ] **NC-GYM-CARD-PROOF-263** — When `hostile` or `hostile-short` has been run, its export shall hold an approval flagged `NO_APPROVAL` and an approval flagged `OVER_CLEARED`.
- [ ] **NC-GYM-CARD-PROOF-264** — When `hostile` or `hostile-short` has been run, its export shall hold a `recon_breaks` above 0.
- [ ] **NC-GYM-CARD-PROOF-265** — The repository shall hold, for each of `golden` and `hostile`, the SHA-256 of ingress, egress, DLQ and export, and the digest, in lowercase hexadecimal.
- [ ] **NC-GYM-CARD-PROOF-266** — When the generated ingress of `golden` or `hostile` differs from its committed SHA-256, the golden test shall report the ingress and not the pipeline as changed.
- [ ] **NC-GYM-CARD-PROOF-267** — When `card-year attack matrix --write-golden` runs, it shall write the goldens only if the oracle agrees with the new outputs at every barrier.
- [ ] **NC-GYM-CARD-PROOF-268** — No command but `card-year attack matrix --write-golden` shall write the committed goldens.

## 5. Simulator sweeps and engine attacks

### Runner

- [ ] **NC-GYM-CARD-PROOF-269** — The simulator sweeps shall build every pipeline with `assemble`.
- [ ] **NC-GYM-CARD-PROOF-270** — When a simulator sweep restarts a run after a fault, it shall use another topology than the run before the fault.
- [ ] **NC-GYM-CARD-PROOF-271** — When a simulator run finishes after a fault, the sweep shall fail unless egress, DLQ and export equal those of a run without faults.
- [ ] **NC-GYM-CARD-PROOF-272** — When a simulator run restarts after a fault, the sweep shall fail unless the source was positioned at the ingress offset of the expected survivor.
- [ ] **NC-GYM-CARD-PROOF-273** — If the operation log of a simulator run shows a violation of the commit order, then the sweep shall fail.
- [ ] **NC-GYM-CARD-PROOF-274** — When a simulator run finishes after a fault, the sweep shall fail if an invariant of the rules leaf is violated on the final image.
- [ ] **NC-GYM-CARD-PROOF-275** — If a simulator run exceeds its time limit, then the sweep shall report it as a hang and fail.

### Crashes, tears, flips and stalls

- [ ] **NC-GYM-CARD-PROOF-276** — `card-year attack sim` shall apply crashes, torn writes and bit flips to `short` at every scale.
- [ ] **NC-GYM-CARD-PROOF-277** — Where the scale is `release` or `long`, `card-year attack sim` shall also apply crashes, torn writes and bit flips to `hostile-short`.
- [ ] **NC-GYM-CARD-PROOF-278** — `card-year attack sim` shall stall the sinks of runs over `dense-hostile` in the partitions `3`, `2,1` and `1,1,1` at every scale.
- [ ] **NC-GYM-CARD-PROOF-279** — Where the scale is `release` or `long`, `card-year attack sim` shall stall the sinks of runs over `dense-hostile` in the partition `1,2` as well.
- [ ] **NC-GYM-CARD-PROOF-280** — Where the scale is `long`, `card-year attack sim` shall apply crashes, torn writes, bit flips and stalls to `hostile`.
- [ ] **NC-GYM-CARD-PROOF-281** — Where the scale is `long`, `card-year attack sim` shall apply crashes, torn writes and bit flips to `golden`.
- [ ] **NC-GYM-CARD-PROOF-282** — When `card-year attack sim` runs, it shall crash once at every storage operation of an uninterrupted run.
- [ ] **NC-GYM-CARD-PROOF-283** — Where the scale is `release` or `long`, `card-year attack sim` shall crash once at every storage operation of the restore and first commit of a restarted run.
- [ ] **NC-GYM-CARD-PROOF-284** — When `card-year attack sim` runs, it shall tear every `write_at` of an uninterrupted run at 1 byte, at half its length and at one byte short of its length.
- [ ] **NC-GYM-CARD-PROOF-285** — When `card-year attack sim` runs, it shall tear the header write of a creation commit and of two consecutive in-place commits.
- [ ] **NC-GYM-CARD-PROOF-286** — Where the scale is `release` or `long`, `card-year attack sim` shall tear each attacked header write at every length from 0 to 128 bytes and at 4,095 bytes.
- [ ] **NC-GYM-CARD-PROOF-287** — Where the scale is `fast`, `card-year attack sim` shall tear each attacked header write at every eighth length from 0 to 128 bytes and at 4,095 bytes.
- [ ] **NC-GYM-CARD-PROOF-288** — When a bit is flipped in the older of two valid images, `card-year attack sim` shall require the restart to restore the newer image.
- [ ] **NC-GYM-CARD-PROOF-289** — When a bit is flipped in the newer of two valid images, `card-year attack sim` shall require the restart to restore the older image and to finish with the outputs of a run without faults.
- [ ] **NC-GYM-CARD-PROOF-290** — When a bit is flipped in every image that was valid, `card-year attack sim` shall require the restart to fail with `NC-E-SAVEPOINT-INVALID`.
- [ ] **NC-GYM-CARD-PROOF-291** — When a restart fails because no image is valid, `card-year attack sim` shall require both sinks to be unchanged.
- [ ] **NC-GYM-CARD-PROOF-292** — When `card-year attack sim` runs, it shall flip bits in each of the six image regions header, header-page tail, slots, slot tail, Merkle leaves and trailer tail.
- [ ] **NC-GYM-CARD-PROOF-293** — When a bit is flipped in the savepoint files of a real run directory, `card-year run` shall either exit 65 or finish with the digest of a run without faults.
- [ ] **NC-GYM-CARD-PROOF-294** — When `card-year attack sim` stalls a sink, the stall shall begin at the `push` that carries a chosen record of that sink: the first, the middle or the last.
- [ ] **NC-GYM-CARD-PROOF-295** — When `card-year attack sim` runs, it shall stall the egress sink and the DLQ sink, each for 1, 64 and 100,000 ingress records.
- [ ] **NC-GYM-CARD-PROOF-296** — When a stalled run finishes, `card-year attack sim` shall fail unless its outputs equal those of a run without faults.
- [ ] **NC-GYM-CARD-PROOF-297** — When `card-year attack sim` ends, it shall print for each stall whether it ended by its length, by the end of the input or because the pipeline was full.
- [ ] **NC-GYM-CARD-PROOF-298** — If, for the egress sink or for the DLQ sink, no stall in a multi-stage partition ended because the source had handed out all 64 records, then `card-year attack sim` shall fail.
- [ ] **NC-GYM-CARD-PROOF-299** — If the landed count of a kind of fault in `card-year attack sim` is 0 or differs from the planned count, then the suite shall fail.
- [ ] **NC-GYM-CARD-PROOF-300** — If the number of bit flips detected at a restore that reads the flipped image differs from the number applied, then `card-year attack sim` shall fail.

### Engine attacks

- [ ] **NC-GYM-CARD-PROOF-301** — `card-year attack engine` shall make its raw runs with `assemble` alone, without `start`, `check_images` or the guard of `card-year run`.
- [ ] **NC-GYM-CARD-PROOF-302** — `card-year attack engine` shall make its guarded runs with `card-year run`.
- [ ] **NC-GYM-CARD-PROOF-303** — `card-year attack engine` shall take `short` as the base of its attacks, and `hostile-short` for those that damage the DLQ.
- [ ] **NC-GYM-CARD-PROOF-304** — When a savepoint is resumed over an edited stream that has the same CHECKPOINT epochs at the same positions and other amounts, `card-year attack engine` shall require `card-year run` to exit 65 with every file unchanged.
- [ ] **NC-GYM-CARD-PROOF-305** — When a savepoint is resumed in a raw run over an edited stream that has the same CHECKPOINT epochs at the same positions and other amounts, `card-year attack engine` shall require success with the outputs of the first stream before the cursor and of the second after it.
- [ ] **NC-GYM-CARD-PROOF-306** — When one bit of the committed part of egress or of the DLQ is flipped between two lives, `card-year attack engine` shall require `card-year run` to exit 0 with a digest that differs from the undamaged run's.
- [ ] **NC-GYM-CARD-PROOF-307** — When the committed part of egress or of the DLQ is replaced by zeros of the same length between two lives, `card-year attack engine` shall require `card-year run` to exit 0 with a digest that differs from the undamaged run's.
- [ ] **NC-GYM-CARD-PROOF-308** — When the committed part of egress or of the DLQ was damaged at the same length between two lives, `card-year attack engine` shall require `card-year compare` to name the first damaged record.
- [ ] **NC-GYM-CARD-PROOF-309** — When the `sequence_id` of a CHECKPOINT in the middle of a stream is raised to 2^63 and its CRC left stale, `card-year attack engine` shall require the raw run to dead-letter that CHECKPOINT with reason 4 and to commit the later ones.
- [ ] **NC-GYM-CARD-PROOF-310** — When the `sequence_id` of a CHECKPOINT in the middle of a stream is raised to 2^63 and its CRC resealed or its CRC flag cleared, `card-year attack engine` shall require the raw run to return success with every later CHECKPOINT dead-lettered with reason 9.
- [ ] **NC-GYM-CARD-PROOF-311** — When a raw run over a stream with an accepted CHECKPOINT of epoch 2^63 is started again, `card-year attack engine` shall require it to commit no further epoch.
- [ ] **NC-GYM-CARD-PROOF-312** — When the `sequence_id` of a CHECKPOINT in the middle of a stream is raised to 2^63, with its CRC stale, resealed or its flag cleared, `card-year attack engine` shall require `card-year run` to exit 1.
- [ ] **NC-GYM-CARD-PROOF-313** — When the `sequence_id` of the last CHECKPOINT of a stream is raised to 2^63, with its CRC stale, resealed or its flag cleared, `card-year attack engine` shall require `card-year run` to exit 1.
- [ ] **NC-GYM-CARD-PROOF-314** — When both savepoint images are deleted after a commit, `card-year attack engine` shall require `card-year run` to exit 65 with both sinks unchanged.
- [ ] **NC-GYM-CARD-PROOF-315** — When both savepoint images are deleted after a commit, `card-year attack engine` shall require the raw run to start from record 0 and to finish with the outputs of an undisturbed run.
- [ ] **NC-GYM-CARD-PROOF-316** — When both savepoint images are deleted and the ingress before the cursor is removed, `card-year attack engine` shall require `card-year run` to exit 65 with both sinks unchanged.
- [ ] **NC-GYM-CARD-PROOF-317** — When both savepoint images are deleted and the ingress before the cursor is removed, `card-year attack engine` shall require the raw run to return success without the egress records committed before.
- [ ] **NC-GYM-CARD-PROOF-318** — When the older or the newer of two savepoint images is deleted between two lives, `card-year attack engine` shall require `card-year run` to finish with the digest of an undisturbed run.
- [ ] **NC-GYM-CARD-PROOF-319** — When a savepoint is resumed under a manifest with another `approvals_per_account`, `card-year attack engine` shall require `card-year run` to exit 65 with every file unchanged.
- [ ] **NC-GYM-CARD-PROOF-320** — When a savepoint is resumed under a manifest with another `approvals_per_account`, `card-year attack engine` shall require the raw run to fail with `NC-E-SAVEPOINT-CONFIG`.
- [ ] **NC-GYM-CARD-PROOF-321** — When egress or the DLQ is cut shorter than its committed length between two lives, `card-year attack engine` shall require `card-year run` to fail with `NC-E-SINK-SHORT` and to leave both sinks unchanged.
- [ ] **NC-GYM-CARD-PROOF-322** — When the final CHECKPOINT is removed from a stream, `card-year attack engine` shall require `card-year run` to exit 65.
- [ ] **NC-GYM-CARD-PROOF-323** — When the final CHECKPOINT is removed from a stream whose last window has an approval, `card-year attack engine` shall require the raw run to return success with more egress records than the export's egress offset.
- [ ] **NC-GYM-CARD-PROOF-324** — When the ingress is cut inside its last record, `card-year attack engine` shall require `card-year run` to exit 65.
- [ ] **NC-GYM-CARD-PROOF-325** — When the ingress is cut inside its last record, `card-year attack engine` shall require the raw run to fail with `NC-E-INPUT-TRUNCATED`.
- [ ] **NC-GYM-CARD-PROOF-326** — When `CRC_PRESENT` and the CRC of an authorization leg are cleared and its amount changed, `card-year attack engine` shall require the leg in the DLQ with reason 11.
- [ ] **NC-GYM-CARD-PROOF-327** — When `CRC_PRESENT` and the CRC of a TICK are cleared and its timestamp moved before the previous TICK's, `card-year attack engine` shall require `ticks_ignored` to be 1 in the export.
- [ ] **NC-GYM-CARD-PROOF-328** — When an END_OF_STREAM is inserted in the middle of a stream, `card-year attack engine` shall require the raw run to return success without reading any later record.
- [ ] **NC-GYM-CARD-PROOF-329** — When an END_OF_STREAM is inserted in the middle of a stream, `card-year attack engine` shall require `card-year run` to exit 1.
- [ ] **NC-GYM-CARD-PROOF-330** — When a raw run is made over a stream with a cleared CRC flag, without its final CHECKPOINT, cut inside its last record or with an END_OF_STREAM in the middle, `card-year attack engine` shall require the oracle to agree on every slot at every barrier and on every byte of egress and DLQ.
- [ ] **NC-GYM-CARD-PROOF-331** — When a raw process is paused after a commit, a second raw process resumes from that commit and is killed after a later commit, and the first then runs to its end, `card-year attack engine` shall require the final egress of a third raw run to have the reference's length and other content.
- [ ] **NC-GYM-CARD-PROOF-332** — When a `card-year run` process is paused after a commit and a second one is started on its directory, `card-year attack engine` shall require the second to exit 75 with every file unchanged.
- [ ] **NC-GYM-CARD-PROOF-333** — When a paused `card-year run` process goes on after a second one was refused, `card-year attack engine` shall require the first to finish with the reference digest.
- [ ] **NC-GYM-CARD-PROOF-334** — When a life is paused after a commit and a second life is started on its directory, `card-year attack engine` shall require the second to exit 75 from the lock of `start`, with every file unchanged.
- [ ] **NC-GYM-CARD-PROOF-335** — When two `card-year run` processes are started at once on one directory and overlap, `card-year attack engine` shall require one to exit 0 and the other to exit 75.
- [ ] **NC-GYM-CARD-PROOF-336** — When a round of two `card-year run` processes started at once on one directory ends, `card-year attack engine` shall require the reference digest.
- [ ] **NC-GYM-CARD-PROOF-337** — When one of two processes started at once ended before the other started, `card-year attack engine` shall count the round as not landed.
- [ ] **NC-GYM-CARD-PROOF-338** — When `card-year attack engine` prints the result of two processes started at once, it shall contain the words `not replayable`.
- [ ] **NC-GYM-CARD-PROOF-339** — When a stream that commits before its first TICK is resumed from the image of that commit, `card-year attack engine` shall require the raw run to resume from it.
- [ ] **NC-GYM-CARD-PROOF-340** — When a stream that commits before its first TICK is resumed from the image of that commit, `card-year attack engine` shall require `card-year run` to exit 65 with every file unchanged.
- [ ] **NC-GYM-CARD-PROOF-341** — When `card-year run --fresh` follows the refusal of an image without a run tag, `card-year attack engine` shall require it to finish with the slots, egress and DLQ the oracle predicts.

## 6. Lost writes, external kills, mutants, measurements, evidence, tiers

### Lost unsynced writes

- [ ] **NC-GYM-CARD-PROOF-342** — `card-year attack power` shall run over `short` at every scale.
- [ ] **NC-GYM-CARD-PROOF-343** — Where the scale is `long`, `card-year attack power` shall also run over `hostile-short`.
- [ ] **NC-GYM-CARD-PROOF-344** — When the lost-write model cuts the power, it shall keep every effect on a file that a completed `sync_data` or sink `sync` of that file covered.
- [ ] **NC-GYM-CARD-PROOF-345** — When the lost-write model cuts the power, it shall keep or lose each unsynced length change and each unsynced 4 KiB page of a write on its own, by seeded choice.
- [ ] **NC-GYM-CARD-PROOF-346** — When the lost-write model cuts the power, it shall keep or lose each creation, rename and removal issued since the last `sync_dir` on its own, by seeded choice.
- [ ] **NC-GYM-CARD-PROOF-347** — If a file was synced and its creation or rename was not covered by a `sync_dir`, then the lost-write model shall be able to lose the file's name at a power cut.
- [ ] **NC-GYM-CARD-PROOF-348** — The lost-write model shall treat `start_writeback` as making nothing durable.
- [ ] **NC-GYM-CARD-PROOF-349** — When `card-year attack power` runs, it shall cut the power after every storage call and every sink sync of a run.
- [ ] **NC-GYM-CARD-PROOF-350** — When `card-year attack power` cuts the power after a call, it shall include the case in which every unsynced effect is lost and the case in which every one is kept.
- [ ] **NC-GYM-CARD-PROOF-351** — When the power is cut after a commit closed and before the next commit opens, `card-year attack power` shall require the restart to resume from the closed epoch.
- [ ] **NC-GYM-CARD-PROOF-352** — When the power is cut inside the commit of epoch `g`, `card-year attack power` shall require the restart to resume from epoch `g - 1` or `g`, where epoch 0 is a start at record 0.
- [ ] **NC-GYM-CARD-PROOF-353** — When a run restarted after a power cut finishes, `card-year attack power` shall require the outputs of a run without faults.
- [ ] **NC-GYM-CARD-PROOF-354** — When `card-year attack power` prepares a run, it shall create both sinks and sync their directory in the model before the first record, as `start` does.
- [ ] **NC-GYM-CARD-PROOF-355** — When `card-year attack power` runs without creating the sinks and syncing their directory first, it shall require at least one power cut after which the restart fails with `NC-E-SINK-SHORT`.
- [ ] **NC-GYM-CARD-PROOF-356** — When `card-year attack power` runs without creating the sinks and syncing their directory first, it shall require that no restart returns success with other outputs than a run without faults.
- [ ] **NC-GYM-CARD-PROOF-357** — When `card-year attack power` runs with a model whose `sync_data` makes nothing durable, it shall require at least one restart to fail.
- [ ] **NC-GYM-CARD-PROOF-358** — If the number of power cuts that landed in `card-year attack power` differs from the number planned, then the suite shall fail.

### Kills from outside

- [ ] **NC-GYM-CARD-PROOF-359** — `card-year attack external` shall run over `hostile` and `dense`.
- [ ] **NC-GYM-CARD-PROOF-360** — When `card-year attack external` runs, it shall send `SIGKILL` to the life's process group from another process after a seeded delay.
- [ ] **NC-GYM-CARD-PROOF-361** — If a kill of `card-year attack external` finds the life already ended, then the suite shall draw another kill in its place and not count it as landed.
- [ ] **NC-GYM-CARD-PROOF-362** — If `card-year attack external` has drawn ten times the planned number of kills without landing the planned number, then the suite shall fail.
- [ ] **NC-GYM-CARD-PROOF-363** — When a kill of `card-year attack external` has landed, the suite shall read the survivor from the images and require the next life to resume at that survivor's ingress offset, or at 0 when no image exists.
- [ ] **NC-GYM-CARD-PROOF-364** — When a kill of `card-year attack external` has landed with a survivor of at least 1, the suite shall require the surviving header's sink offsets and `state_root` to equal the reference run's line for that epoch.
- [ ] **NC-GYM-CARD-PROOF-365** — When a life after a kill of `card-year attack external` commits an epoch, the suite shall require its first committed epoch to be the one after the survivor.
- [ ] **NC-GYM-CARD-PROOF-366** — If no kill of a run of `card-year attack external` landed after the first commit, then the run shall fail.
- [ ] **NC-GYM-CARD-PROOF-367** — When `card-year attack external` finishes a run, it shall require the digest of an uninterrupted run.
- [ ] **NC-GYM-CARD-PROOF-368** — When `card-year attack external` prints its result, it shall contain the words `not replayable`.
- [ ] **NC-GYM-CARD-PROOF-369** — If a run of `card-year attack external` fails, then the suite shall keep its run directory.

### Mutants

- [ ] **NC-GYM-CARD-PROOF-370** — When `card-year attack mutants` runs, it shall apply mutants only to a scratch copy of the workspace sources and leave the sources of the workspace unchanged.
- [ ] **NC-GYM-CARD-PROOF-371** — If the unmutated copy fails its tests, then `card-year attack mutants` shall exit 1 without applying a mutant.
- [ ] **NC-GYM-CARD-PROOF-372** — When the test named for a mutant fails or exceeds its time limit, `card-year attack mutants` shall list the mutant as killed.
- [ ] **NC-GYM-CARD-PROOF-373** — When the test named for a mutant was ended by its time limit, `card-year attack mutants` shall mark the mutant as killed by a hang.
- [ ] **NC-GYM-CARD-PROOF-374** — When the test named for a mutant passes, `card-year attack mutants` shall run the fast tier on that mutant.
- [ ] **NC-GYM-CARD-PROOF-375** — If neither the named test nor the fast tier fails on a mutant, then `card-year attack mutants` shall list the mutant as survived and exit 1.
- [ ] **NC-GYM-CARD-PROOF-376** — If the source fragment of a mutant is missing, occurs more than once, or gives a copy that does not compile, then `card-year attack mutants` shall list the mutant as broken and exit 1.
- [ ] **NC-GYM-CARD-PROOF-377** — If `cargo` is not available, then `card-year attack mutants` shall exit 2.
- [ ] **NC-GYM-CARD-PROOF-378** — The list `mutants.txt` shall hold at least one mutant for each of `card.edge`, `card.network` and `card.issuer`, each settlement rule of the rules leaf, and each check that `card-year run` makes itself.
- [ ] **NC-GYM-CARD-PROOF-379** — The list `mutants.txt` shall hold a probe that never kills, a parent that skips the resume check, a comparison that always reports equality, a restart that deletes the savepoint first, and a sweep that plans no fault.
- [ ] **NC-GYM-CARD-PROOF-380** — The list `mutants.txt` shall hold a settlement handler that keeps `windows_settled` in its own memory, with a test of the kill schedule as the test expected to fail.
- [ ] **NC-GYM-CARD-PROOF-381** — The list `mutants.txt` shall hold a `card.issuer` that exchanges the codes `DECLINED_FUNDS` and `DECLINED_NOT_OPEN`, with a test of the comparison with the oracle as the test expected to fail.
- [ ] **NC-GYM-CARD-PROOF-382** — When `card-year attack mutants` runs the mutant that exchanges two decline codes, it shall fail if the invariant checker reports a violation of V1 to V18 on it.

### Measurements

- [ ] **NC-GYM-CARD-PROOF-383** — When `card-year measure` runs, it shall first run the stream untimed to establish the digest.
- [ ] **NC-GYM-CARD-PROOF-384** — If the digest of a timed run differs from that of the untimed run, then `card-year measure` shall discard the time and exit 1.
- [ ] **NC-GYM-CARD-PROOF-385** — When `card-year measure` reports a number, it shall give the median, the minimum and the maximum of at least three runs.
- [ ] **NC-GYM-CARD-PROOF-386** — While the load average is above the bound given by `--max-load`, `card-year measure` shall start no timed run.
- [ ] **NC-GYM-CARD-PROOF-387** — While another process holds the lock given by `--lock`, `card-year measure` shall start no timed run.
- [ ] **NC-GYM-CARD-PROOF-388** — `card-year measure` shall read durations from `CLOCK_MONOTONIC_RAW`.
- [ ] **NC-GYM-CARD-PROOF-389** — When `card-year measure` runs P1, it shall report authorizations per second and records per second over the wall time of whole processes that read and write files.
- [ ] **NC-GYM-CARD-PROOF-390** — When `card-year measure` runs P2, it shall report p50, p99, p99.9 and the maximum of the time from the return of the pull that delivers an `AUTH_DECIDE` leg to the next pull, without files, at partition `3` and batch size 1.
- [ ] **NC-GYM-CARD-PROOF-391** — When `card-year measure` runs P2, it shall report the same percentiles of the time from the pull that delivered an approved leg to the return of the `push` that wrote it, with files, at batch size 1 and at the default batch size.
- [ ] **NC-GYM-CARD-PROOF-392** — When `card-year measure` runs P2, it shall report the measured cost of reading the clock.
- [ ] **NC-GYM-CARD-PROOF-393** — When `card-year measure` runs P3, it shall report the time from the egress `sync` that opens a commit to the commit's close.
- [ ] **NC-GYM-CARD-PROOF-394** — When `card-year measure` runs P3, it shall report the duration of the settlement calls, with calls that cut statements listed apart.
- [ ] **NC-GYM-CARD-PROOF-395** — When `card-year measure` runs P4, it shall report the time from starting a process on a killed run directory to its first pull after the restore, and to the record at which the kill had landed.
- [ ] **NC-GYM-CARD-PROOF-396** — When `card-year measure` runs P5, it shall report user and system CPU time per 1,000 authorizations.
- [ ] **NC-GYM-CARD-PROOF-397** — Where the rules define stand-in, `card-year measure` shall report as P6 the latency of stand-in decisions beside that of issuer decisions.

### Evidence files

- [ ] **NC-GYM-CARD-PROOF-398** — When `card-year measure --results FILE` completes, it shall write the kernel release, whether the platform is WSL2 or native Linux, the CPU, the memory, the file system of the run directory, the source revision and the build profile into `FILE`.
- [ ] **NC-GYM-CARD-PROOF-399** — When `card-year measure --results FILE` completes, each table it writes into `FILE` shall stand under the command that produced it.
- [ ] **NC-GYM-CARD-PROOF-400** — When `card-year measure --results FILE` completes, the section *Attack runs* of `FILE` shall be unchanged.
- [ ] **NC-GYM-CARD-PROOF-401** — Where `--record` is given, when a suite of `card-year attack` ends, it shall append to the section *Attack runs* of `RESULTS.md` one line with date, revision, build profile, command, and the counts planned, landed, evaluated, passed and failed.
- [ ] **NC-GYM-CARD-PROOF-402** — When `gym/card-year/rerun.sh` runs, it shall build in release mode and regenerate the measurements of `RESULTS.md`.
- [ ] **NC-GYM-CARD-PROOF-403** — Each entry of `BREAKS.md` shall have the fields Class, Status, Claim, Found by, Reproduce, What happened, Root cause, Fix and Guard.
- [ ] **NC-GYM-CARD-PROOF-404** — If an entry of `BREAKS.md` has the status `fixed`, then its Guard field shall name a test that exists in the workspace.
- [ ] **NC-GYM-CARD-PROOF-405** — Each status in `BREAKS.md` shall be one of `fixed`, `mitigated`, `open` and `not reproduced`.
- [ ] **NC-GYM-CARD-PROOF-406** — Each class in `BREAKS.md` shall be one of `card year`, `engine`, `rules text`, `oracle` and `harness`.
- [ ] **NC-GYM-CARD-PROOF-407** — `BREAKS.md` shall hold an entry of class `engine` for each of: a wrong stream accepted on restore, altered committed sinks, a CHECKPOINT with a forged epoch, both images deleted, a cleared CRC flag, an END_OF_STREAM in the middle, two processes on one directory, an untagged image resumed, and a sink's name lost in the lost-write model.
- [ ] **NC-GYM-CARD-PROOF-408** — The entry of `BREAKS.md` for altered committed sinks shall have the status `open`.
- [ ] **NC-GYM-CARD-PROOF-409** — When `card-year attack mutants` has listed a mutant as survived, the section *Surviving mutants* of `BREAKS.md` shall name that mutant until a test kills it.

### Tiers

- [ ] **NC-GYM-CARD-PROOF-410** — When `card-year attack all` runs, it shall run every suite except `external` and `mutants`.
- [ ] **NC-GYM-CARD-PROOF-411** — Where `--scale` is not given, `card-year attack` shall run at scale `release`.
- [ ] **NC-GYM-CARD-PROOF-412** — When `cargo test -p nc-gym-card -p nc-gym-card-oracle` runs, it shall run the suites `kills`, `barriers`, `sim`, `power`, `matrix`, `invariants`, `oracle`, `determinism` and `engine` at scale `fast`.
- [ ] **NC-GYM-CARD-PROOF-413** — When a suite of `card-year attack` other than `external` runs on a machine with more than one available core, it shall run its cases on more than one thread.
- [ ] **NC-GYM-CARD-PROOF-414** — The suite `external` shall run one life at a time.
- [ ] **NC-GYM-CARD-PROOF-415** — If one case of a suite fails, then `card-year attack` shall exit 1.
- [ ] **NC-GYM-CARD-PROOF-416** — When a case of a suite fails, `card-year attack` shall print a command that reproduces it, except for the suite `external`.
