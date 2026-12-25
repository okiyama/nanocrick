# proof — EARS Specs (`NC-GYM-CARD-PROOF`)

Design: `proof-design.md`. Markers: `[x]` implemented, `[ ]` active gap, `[D]` deferred.

Words used below are those of `proof-design.md` §1.1: *barrier list*, *epoch*, *epoch id*, *interval*, *life*, *survivor*. `s`, `g` and `E` are positions in the barrier list; every epoch in a file, a plan, an option or a printed line is an epoch id. "The probe" is the wrapper around the four seams of the pipeline. `start`, `assemble`, `check_inputs`, `lock_dir`, `Options::validate`, `DirLock` and `Begun` are items of the engine leaf, and so is the term *plain file*. "The kill-run parent" is the process of `card-year run --kill-seed` or `--kill-at` that starts the lives.

A line about `card-year run` that concerns the reading of the manifest, `epochs.tsv`, `images/`, the invariants, the values passed to `start` or the exit code holds for a life started as `card-year life` as well, unless a line about `card-year life` says otherwise; for `card-year life --raw`, which does not call `start`, only those on `epochs.tsv`, `images/` and the invariants hold. Lines about `command.lock`, printing, `export.bin` and `digest.txt` do not. "`card-year run` completes" means that `start` returned an outcome and `Begun::check` of the engine leaf found the files unchanged, whether or not a check failed. A refusal "with every file unchanged" may leave an empty lock file.

## 1. Commands, run directory, digest and the checks of `run`

### Commands

- [x] **NC-GYM-CARD-PROOF-001** — If a `card-year` command line has an unknown flag, a missing value or a contradictory combination of flags, then `card-year` shall exit 64 without creating or changing any file.
- [x] **NC-GYM-CARD-PROOF-567** — If the value of `--seed` or `--mutation-seed` is not 16 lowercase hexadecimal digits without a prefix, then `card-year` shall exit 64.
- [x] **NC-GYM-CARD-PROOF-568** — `card-year run` shall read the values of `--kill-seed` and `--kills` as decimal numbers.
- [x] **NC-GYM-CARD-PROOF-569** — `card-year generate` and `card-year run` shall accept each world parameter as a flag whose name is the parameter's name in the manifest with hyphens for underscores.
- [x] **NC-GYM-CARD-PROOF-570** — If a flag that takes one value is given twice, then `card-year` shall exit 64.
- [x] **NC-GYM-CARD-PROOF-526** — If `WorldParams::validate` refuses the world parameters given to `card-year generate` or `card-year run`, then the command shall exit 64 before it creates a directory or a lock file.
- [x] **NC-GYM-CARD-PROOF-980** — If the directory given to `card-year generate` or `card-year run` does not exist or holds no `ingress.manifest`, and `world::generate` would refuse the parameters because the oracle does (exit code 70) or because `approvals_per_account` is too small for the drawn purchases (exit code 64), then the command shall exit with that code before it creates a directory or a lock file.
- [x] **NC-GYM-CARD-PROOF-981** — If the directory given to `card-year run` does not exist or holds no `ingress.manifest`, the stream to be made is well formed over `D` days, and the `LIST` of `--keep-images` holds an epoch id outside `1` to `D + 1`, then `card-year run` shall exit 64 before it creates a directory or a lock file.
- [x] **NC-GYM-CARD-PROOF-527** — If `MutationRequest::lines` refuses the mutation request given to `card-year mutate`, then `card-year mutate` shall exit 64 before it creates a directory or a lock file.
- [x] **NC-GYM-CARD-PROOF-528** — If `--from` and `--dir` of `card-year mutate` name the same path, then `card-year mutate` shall exit 64 before it looks at the file system.
- [x] **NC-GYM-CARD-PROOF-574** — If `--from` and `--dir` of `card-year mutate` are different paths that lead to the same directory once symbolic links are resolved, then `card-year mutate` shall exit 64 before it takes a lock.
- [x] **NC-GYM-CARD-PROOF-529** — If `card-year generate`, `card-year mutate` or `card-year run` refuses a validated request for a directory that did not exist before, and has written no stream, then that directory shall either not exist or hold an empty `command.lock` and nothing else.
- [x] **NC-GYM-CARD-PROOF-530** — If `Options::validate` refuses the options that the flags of `card-year run` give, then `card-year run` shall exit 64 before it creates a directory, generates a stream or takes a lock.
- [x] **NC-GYM-CARD-PROOF-002** — Where neither `--world`, a world parameter nor `--fixture` is given, `card-year generate`, and `card-year run` on a directory without a manifest, shall use the world parameter set `slice`.
- [x] **NC-GYM-CARD-PROOF-575** — `card-year generate`, and `card-year run` on a directory without a manifest, shall generate a stream of the rules version that the flag `--rules-version` gives, 1 or 2.
- [x] **NC-GYM-CARD-PROOF-576** — Where `--rules-version` is not given, `card-year generate`, and `card-year run` on a directory without a manifest, shall generate the stream with the rules version of the world parameter set or fixture the parameters start from.
- [x] **NC-GYM-CARD-PROOF-577** — If the value of `--rules-version` is neither 1 nor 2, then `card-year` shall exit 64.
- [x] **NC-GYM-CARD-PROOF-647** — If `--rules-version` is given together with `--fixture`, then `card-year` shall exit 64.
- [x] **NC-GYM-CARD-PROOF-648** — Where `--rules-version` is given, `card-year generate` and `card-year run` shall apply it before every flag that names a world parameter, wherever it stands on the command line.
- [x] **NC-GYM-CARD-PROOF-646** — If `--rules-version` is given to `card-year run` on a directory whose manifest has rules version 1 or 2 and is not that of the stream its flags name, which is the world parameter set `slice` at that version where no other flag names a set or a parameter, then `card-year run` shall exit 65 with the code name `CARD-E-STREAM-DIFFERS` and leave every file unchanged.
- [x] **NC-GYM-CARD-PROOF-654** — If a flag of `card-year generate` or `card-year run` names a payment setting of the world leaf and the parameters have rules version 1, then the command shall exit 64 before it creates a directory or a lock file.
- [x] **NC-GYM-CARD-PROOF-003** — Where `--fixture NAME` is given, `card-year generate` shall write the ingress and manifest of the fixture of that name.
- [x] **NC-GYM-CARD-PROOF-004** — Where `--dir` is not given, `card-year generate` and `card-year run` shall use the directory `target/card-year/<name>-<h>` under the current directory, with `<name>` the fixture name or else the name of the world parameter set the parameters start from, and `<h>` the first 16 lowercase hexadecimal digits of the SHA-256 of the manifest's parameter lines followed by the line `generator_version = <n>` and, at rules version 2 only, the line `rules_version = 2`, each line with its LF.
- [x] **NC-GYM-CARD-PROOF-655** — Where neither `--dir` nor a flag that names a stream is given, `card-year run` shall use the directory `target/card-year/slice-4487ca82fbc8fe73` under the current directory.
- [x] **NC-GYM-CARD-PROOF-005** — Where the stream is a mutated fixture and `--dir` is not given, `card-year generate` and `card-year run` shall append the manifest's `mutation_seed` and `mutation` lines, each with its LF, to the text whose hash names the default directory.
- [x] **NC-GYM-CARD-PROOF-006** — When `card-year mutate` completes, the target directory shall hold the mutated ingress and a manifest of kind `mutated`.
- [x] **NC-GYM-CARD-PROOF-531** — When `card-year generate` or `card-year run` generates a mutated fixture, it shall generate the fixture's base stream and manifest into the directory `base/` inside the run directory, while it holds that run directory's `command.lock`, and keep them.
- [x] **NC-GYM-CARD-PROOF-532** — When `card-year generate` or `card-year run` generates a mutated fixture, it shall lock and write no directory other than the run directory and its `base/`.
- [x] **NC-GYM-CARD-PROOF-007** — When `card-year check-stream` finds a stream that breaks a well-formed property of the world leaf, it shall print the id of each broken property.
- [x] **NC-GYM-CARD-PROOF-008** — When `card-year check-stream` finds a broken well-formed property, it shall exit 1.
- [x] **NC-GYM-CARD-PROOF-009** — When `card-year export DIR` is run, it shall write the `savepoint export` of the newest valid image in `DIR` to the file given by `--out`, or to `DIR/export.bin` without `--out`.
- [x] **NC-GYM-CARD-PROOF-573** — If the `FILE` that `--out` gives to `card-year export DIR` is a file, or lies in a directory, that `proof-design.md` §2.1 or `engine-design.md` §5.3 names for a run directory, except `export.bin`, then `card-year export` shall exit 64 without writing a file.
- [x] **NC-GYM-CARD-PROOF-417** — If neither `sp.a` nor `sp.b` exists in `DIR`, then `card-year export DIR` shall exit 66.
- [x] **NC-GYM-CARD-PROOF-418** — If `DIR` holds a savepoint image and none that is valid, then `card-year export DIR` shall exit 65.
- [x] **NC-GYM-CARD-PROOF-010** — When `card-year report statements --account A` is run on an image, it shall print one line that begins with `statement` for each cut statement of account `A` in that image.
- [x] **NC-GYM-CARD-PROOF-011** — When `card-year report decisions --account A` is run on an image, it shall print, for each approval slot of account `A` that has a non-zero byte, one line that begins with `request` and gives the request's response code and state.
- [x] **NC-GYM-CARD-PROOF-012** — When `card-year report summary` is run on an image, it shall print the same summary counts that `card-year run` prints for that image.
- [x] **NC-GYM-CARD-PROOF-578** — Where the rules version of the manifest is 1, `card-year report statements` shall print for each cut statement the account, the cycle, the closing day, the due day, the previous balance, the purchases, the number of postings and the new balance, and nothing about payments, minimum payments or past-due marks.
- [x] **NC-GYM-CARD-PROOF-579** — Where the rules version of the manifest is 2, `card-year report statements` shall append to the line of each cut statement the payments on the statement and its minimum payment, in the form given in `proof-design.md` §2.
- [x] **NC-GYM-CARD-PROOF-580** — Where the rules version of the manifest is 2, `card-year report statements` shall end the line of a statement with the word `PAST_DUE` exactly when bit 0 of its `STATEMENT.flags` is set.
- [x] **NC-GYM-CARD-PROOF-742** — If `sp.a` or `sp.b` of the run directory given to `card-year report` exists and is not a valid savepoint image, then `card-year report` shall print to stdout one line for each such file that names the file.
- [x] **NC-GYM-CARD-PROOF-743** — If the image that `card-year report DIR` reports is of an earlier epoch than the greatest epoch id in the `epoch` lines of `epochs.tsv`, then `card-year report` shall print its report, name both epoch ids and exit 1.
- [x] **NC-GYM-CARD-PROOF-744** — When `card-year report DIR` prints a report under the condition of PROOF-742 or of PROOF-743, it shall print to stdout the epoch id of the image reported.
- [x] **NC-GYM-CARD-PROOF-745** — If the condition of PROOF-742 holds for one savepoint file and that of PROOF-743 does not hold, then `card-year report DIR` shall report the other file's image and exit 0.
- [x] **NC-GYM-CARD-PROOF-746** — When neither the condition of PROOF-742 nor that of PROOF-743 holds, `card-year report DIR` shall print the same text that `card-year report IMAGE --manifest FILE` prints for the newest image of the directory and its manifest.
- [x] **NC-GYM-CARD-PROOF-533** — Where `card-year compare`, `card-year check` or `card-year report` is given a run directory, it shall call `check_inputs` with default options before it reads an image, a sink or `epochs.tsv`, and end with the error if `check_inputs` returns one.
- [x] **NC-GYM-CARD-PROOF-666** — If the manifest that `card-year run`, `card-year compare`, `card-year report` or `card-year check` reads, in a run directory or in the file given by `--manifest`, has a last line `identity` that states the SHA-256 of all bytes before it and a `rules_version` other than 1 and 2, also one that the manifest reader refuses for another reason first, then the command shall exit 65 with the code name `CARD-E-MANIFEST` and a message that names the version, before it prints anything to stdout or changes a file other than a lock file.
- [x] **NC-GYM-CARD-PROOF-534** — If the run directory given to `card-year compare`, `card-year check` or `card-year report` does not exist, then the command shall exit 66 with the code name `NC-E-INPUT-MISSING` without creating it.
- [x] **NC-GYM-CARD-PROOF-535** — If the length or the SHA-256 of an ingress file differs from the manifest it is checked against, then the function of `src/proof/` that checks an ingress file against a manifest shall return an error with the code name `CARD-E-INGRESS-MISMATCH` and the exit code 65.
- [x] **NC-GYM-CARD-PROOF-536** — If an image that `card-year report`, `card-year check` or `card-year compare` reads has a slot count or a profile other than the one derived from the manifest, then the command shall exit 65 with the code name `CARD-E-IMAGE-FOREIGN`.
- [x] **NC-GYM-CARD-PROOF-537** — If the `run_tag` in the WORLD slot of an image that `card-year report`, `card-year check` or `card-year compare` reads is neither 0 nor the `RUN_TAG` of the manifest, then the command shall exit 65 with the code name `CARD-E-IMAGE-FOREIGN`.
- [x] **NC-GYM-CARD-PROOF-538** — When the `run_tag` in the WORLD slot of an image that `card-year report`, `card-year check` or `card-year compare` reads is 0, the command shall accept the image and print that it carries no run tag.
- [x] **NC-GYM-CARD-PROOF-013** — The usage text of `card-year` shall mention neither the internal commands `life` and `timed-life` nor the internal flag `--pause-at`.
- [x] **NC-GYM-CARD-PROOF-014** — If a check of a `card-year` command fails and no error ended the command, then the command shall exit 1.
- [x] **NC-GYM-CARD-PROOF-015** — If no error ended a `card-year` command and none of its checks failed, but it could not carry out something it was asked to do, then it shall exit 2.
- [x] **NC-GYM-CARD-PROOF-016** — When `start`, `lock_dir`, `check_inputs`, `check_limits` or `Options::validate` returns an error to a `card-year` command, the command shall print the error's code name and message as the last line of stderr.
- [x] **NC-GYM-CARD-PROOF-485** — When `card-year run` refuses by a check of its own that is listed in the refusal table of `proof-design.md` §2, the last line of stderr shall contain the code name given there.
- [x] **NC-GYM-CARD-PROOF-419** — When an error of `start`, of another function of the engine leaf or of the world leaf ends a `card-year` command, the command shall exit with that error's exit code, whatever checks failed before.
- [x] **NC-GYM-CARD-PROOF-420** — When `start` returned an outcome whose verdict is a pass, no check of the command failed, no error ended it and it did everything it was asked to do, `card-year run` shall exit 0.
- [x] **NC-GYM-CARD-PROOF-421** — If the verdict that `start` returns lists a failed end check and no error ends the command, then `card-year run` shall exit 1.

- [x] **NC-GYM-CARD-PROOF-1025** — If the system refuses a write of zero bytes to the standard output of a `card-year` command, `life` and `timed-life` included, as it does when standard output is open for reading only, and the request is not refused by a usage error that needs no file, then the command shall exit 74 with a line on stderr that holds the code name `NC-E-IO` and the words `standard output`.
- [x] **NC-GYM-CARD-PROOF-1026** — If the system refuses a write of zero bytes to the standard output of a `card-year` command, then the command shall create, change and remove no file.
- [x] **NC-GYM-CARD-PROOF-1027** — If a `card-year` command line is refused when it is parsed, or `card-year generate`, `mutate` or `run` refuses the request with a usage error before it creates a directory or a lock file, then the command shall exit 64 also when its standard output cannot be written.
- [x] **NC-GYM-CARD-PROOF-1028** — If the standard output of `card-year run` is a pipe whose reader has gone, then `card-year run` shall write `digest.txt` in the run directory and exit 74.
- [x] **NC-GYM-CARD-PROOF-1029** — When the standard output of a `card-year` command is `/dev/null`, open for writing or for reading and writing, or was closed when the command was started, the command shall exit with the code it has when its output is read.
- [x] **NC-GYM-CARD-PROOF-1030** — When `card-year run` is about to generate a stream, it shall first call `check_limits` of the engine leaf with the slot count of the world parameters it generates from and the topology its flags give, with `--kill-at` that of the first of its plans with the most stages and with `--kill-seed` the engine's default, and end with the error if `check_limits` returns one.
- [x] **NC-GYM-CARD-PROOF-1031** — If `check_limits` refuses before `card-year run` generates a stream, then the run directory shall hold no file that it did not hold before, other than an empty `command.lock`.
- [x] **NC-GYM-CARD-PROOF-1032** — When `card-year run` has ended with `CARD-E-MEMORY` or `CARD-E-THREADS`, the same command without the limit that caused it shall exit 0 and print the digest of a run that was never limited.
- [x] **NC-GYM-CARD-PROOF-1033** — When `card-year run` was ended by the signal SIGXFSZ, the same command without the file-size limit shall exit 0 and print the digest of a run that was never limited.

### Run directory

- [x] **NC-GYM-CARD-PROOF-017** — While `card-year generate`, `card-year mutate`, `card-year run`, `card-year compare` or `card-year export` works on a run directory, it shall hold an exclusive lock on the file `command.lock` in that directory.
- [x] **NC-GYM-CARD-PROOF-740** — If a symbolic link in the path given to `card-year run` is turned to another directory after the command has resolved the path, which it does once and before it takes `command.lock`, then `card-year run` shall lock, read and change only files of the directory the path led to when it was resolved.
- [x] **NC-GYM-CARD-PROOF-539** — `card-year mutate` shall take no lock in the directory given by `--from`.
- [x] **NC-GYM-CARD-PROOF-018** — A process of `card-year life` shall take no lock on `command.lock`.
- [x] **NC-GYM-CARD-PROOF-019** — While `card-year run` calls `start`, no handle of the calling process outside `start` shall hold a lock on the file `lock` of the run directory.
- [x] **NC-GYM-CARD-PROOF-020** — If the `command.lock` file of a run directory is locked by another process, then `card-year generate`, `card-year mutate`, `card-year run`, `card-year compare` and `card-year export` on that directory shall exit 75 without waiting.
- [x] **NC-GYM-CARD-PROOF-021** — When a process that held `command.lock` was killed with `SIGKILL`, the next command on that directory shall obtain the lock.
- [x] **NC-GYM-CARD-PROOF-022** — When `card-year run` creates `epochs.tsv`, or finds it empty once a partial last line is removed, it shall write the line `format 1` first.
- [x] **NC-GYM-CARD-PROOF-023** — Where `--fresh` is not given, if a complete line of `epochs.tsv` is malformed, which for the first line means other than `format 1`, then `card-year run` shall exit 65 with the code name `CARD-E-EVIDENCE` and every file unchanged.
- [x] **NC-GYM-CARD-PROOF-985** — If `command.lock` or `lock`, or without `--fresh` `epochs.tsv`, `export.bin`, `export.bin.tmp`, `digest.txt`, `digest.txt.tmp`, `sp.a`, `sp.b`, `sp.a.tmp`, `sp.b.tmp`, `egress.bin` or `dlq.bin`, exists in the run directory and is neither a plain file nor a directory, then `card-year run` shall exit 65 with the code name `CARD-E-FILE-KIND` and shall have created and changed no file.
- [x] **NC-GYM-CARD-PROOF-990** — If a directory stands in the run directory at a name that `NC-GYM-CARD-PROOF-985`, `NC-GYM-CARD-PROOF-986` or `NC-GYM-CARD-PROOF-987` judges as a file under the options given, then `card-year run` shall exit 74 with the code name `NC-E-IO` and shall have created and changed no file.
- [x] **NC-GYM-CARD-PROOF-991** — If several refusals apply to a `card-year run`, then it shall make the first in this order: a usage error of the request (exit codes 64 and 70, those of `NC-GYM-CARD-PROOF-980` and `NC-GYM-CARD-PROOF-981` included), the kind of a file, a held lock, what the directory holds.
- [x] **NC-GYM-CARD-PROOF-986** — If the run directory holds no manifest and `ingress.bin.tmp` or `ingress.manifest.tmp`, there or in `base/`, exists and is neither a plain file nor a directory, or `base/ingress.bin` or `base/ingress.manifest` exists and is a symbolic link or neither a regular file nor a directory, or `base` exists and is not itself a directory, then `card-year run` shall exit 65 with the code name `CARD-E-FILE-KIND` and shall have created and changed no file.
- [x] **NC-GYM-CARD-PROOF-987** — Where `--keep-images` or `--check-invariants` is given and `--fresh` is not, if `images` exists and is not itself a directory, a file `images/epoch-<epoch id>.img` is a symbolic link or neither a regular file nor a directory, or a file `images/epoch-<epoch id>.img.tmp` neither a plain file nor a directory, then `card-year run` shall exit 65 with the code name `CARD-E-FILE-KIND` and shall have created and changed no file.
- [x] **NC-GYM-CARD-PROOF-024** — When the restore of a life ends, `card-year run` shall append to `epochs.tsv` one `life` line with the life number, the epoch id and the ingress record offset of the resume point, both 0 on a fresh start.
- [x] **NC-GYM-CARD-PROOF-025** — When a commit closes and no kill is planned at its closing call, `card-year run` shall append to `epochs.tsv` one `epoch` line marked `closed`, with the life number, the epoch id, the ingress, egress and DLQ record offsets, the `state_root` and the first 128 bytes of the committed header, in the form of `proof-design.md` §2.1.
- [x] **NC-GYM-CARD-PROOF-026** — When a restore ends and `epochs.tsv` has no `epoch` line for the epoch id of the restored header, `card-year run` shall append that line after the `life` line, marked `restored` and with the number of the life that writes it.
- [x] **NC-GYM-CARD-PROOF-027** — If the last line of `epochs.tsv` has no newline when `card-year run` starts, then `card-year run` shall remove that partial line before it appends.
- [x] **NC-GYM-CARD-PROOF-028** — Where `card-year run` works on a directory outside a kill run, the life number shall be the number of `life` lines already in `epochs.tsv`.
- [x] **NC-GYM-CARD-PROOF-029** — If the probe cannot append a line to `epochs.tsv`, then it shall print the error with the code name `NC-E-IO` to stderr and end the process with `std::process::exit(74)` from inside the seam call it is in.
- [x] **NC-GYM-CARD-PROOF-030** — Where `--keep-images all` is given, `card-year run` shall copy the image of every epoch it installs to `images/epoch-<epoch id>.img`, where the copy for an epoch whose commit closed in a life killed at the closing call is made by the next life at the end of its restore, when it writes the `epoch` line marked `restored`.
- [x] **NC-GYM-CARD-PROOF-031** — Where `--keep-images LIST` is given, `card-year run` shall copy only the images whose epoch ids are in `LIST`, a list of decimal numbers separated by commas.
- [x] **NC-GYM-CARD-PROOF-422** — If an epoch id in the `LIST` of `--keep-images` is not in the barrier list, then `card-year run` shall exit 64 before the engine runs, without having removed a file where `--fresh` is given.
- [x] **NC-GYM-CARD-PROOF-032** — Where `--keep-images` is given, when a restore ends at an epoch that is selected and has no file in `images/`, `card-year run` shall copy the restored image.
- [x] **NC-GYM-CARD-PROOF-423** — When `card-year run` copies an image, it shall write it under a temporary name and rename it to `images/epoch-<epoch id>.img`.
- [x] **NC-GYM-CARD-PROOF-424** — Where `--keep-images` is given, when `card-year run` completes, it shall print the line `kept` with the number of selected epochs that have a file in `images/` and the number selected.
- [x] **NC-GYM-CARD-PROOF-425** — Where `--keep-images` is given, if a selected epoch has no file in `images/` when `card-year run` completes and no check failed, then `card-year run` shall exit 2.
- [x] **NC-GYM-CARD-PROOF-033** — If the probe cannot copy a selected image to `images/`, then it shall print the error with the code name `NC-E-IO` to stderr and end the process with `std::process::exit(74)` from inside the seam call it is in.
- [x] **NC-GYM-CARD-PROOF-034** — When `card-year run` completes and a valid image exists, `export.bin` in the run directory shall hold the `savepoint export` of the newest valid image, also when a check failed.
- [x] **NC-GYM-CARD-PROOF-035** — When `card-year run` completes and a valid image exists, `digest.txt` in the run directory shall hold the text that `run` printed to stdout but for the line of PROOF-811, also when a check failed.
- [x] **NC-GYM-CARD-PROOF-982** — `card-year run` shall write the text of `digest.txt` to `digest.txt.tmp`, whatever regular file stands there, and then rename that file to `digest.txt`, and shall open `digest.txt` in no other way.
- [x] **NC-GYM-CARD-PROOF-811** — When `card-year run` prints its results and the engine was given a partition, a batch size, a ring capacity or ownership verification, it shall print before them to stdout one line with those four values as the engine was given them, and otherwise no such line.
- [x] **NC-GYM-CARD-PROOF-426** — If no valid image exists when `card-year run` completes, then it shall print no digest and exit 1.

### Digest

- [x] **NC-GYM-CARD-PROOF-036** — The digest shall be the SHA-256 of 29 bytes of ASCII, which are the 28 characters `nanocrick card-year digest 1` and one LF, followed by egress, DLQ and export in that order, each preceded by its length in bytes as a little-endian `u64`.
- [x] **NC-GYM-CARD-PROOF-037** — When `card-year run` completes, the last line it prints to stdout shall be `digest` followed by the digest as 64 lowercase hexadecimal digits.
- [x] **NC-GYM-CARD-PROOF-427** — When `card-year run` completes, the lines it prints to stdout shall have the labels, the order and the form given in `proof-design.md` §4, where `incomplete, exit 2` is printed, without the square brackets, only when fewer than `E` epochs were checked.
- [x] **NC-GYM-CARD-PROOF-428** — When `card-year run` completes, it shall print the number of records, of barrier list entries and of TICK records of the stream on the line `stream`.
- [x] **NC-GYM-CARD-PROOF-038** — When `card-year run` completes, it shall print the stream identity, which is the SHA-256 of all bytes of the manifest file before its last line.
- [x] **NC-GYM-CARD-PROOF-039** — When `card-year run` completes a run that began without a savepoint, it shall print `start` with the word `fresh`.
- [x] **NC-GYM-CARD-PROOF-040** — When `card-year run` completes a run that began from a savepoint, it shall print on the `start` line the epoch and the ingress record offset it resumed from.
- [x] **NC-GYM-CARD-PROOF-041** — When `card-year run` completes, it shall print the record count and SHA-256 of egress and of the DLQ, the DLQ count broken down by reason, with the reasons 1 to 11 always and any other reason found, and the epoch id, length in bytes and SHA-256 of the export.
- [x] **NC-GYM-CARD-PROOF-042** — When `card-year run` completes, it shall print the counts of the approval slots that have a non-zero byte by response code, by state and by flag, the number of statements cut, the sums of posted balances and of confirmed holds, `recon_breaks` and `ticks_ignored`.
- [x] **NC-GYM-CARD-PROOF-043** — `card-year run` shall compute its printed summary counts from the export and not from counters kept during the run.
- [x] **NC-GYM-CARD-PROOF-581** — Where the rules version of the manifest is 1, `card-year run` shall print none of the lines `rules`, `payments` and `minimums`.
- [x] **NC-GYM-CARD-PROOF-582** — Where the rules version of the manifest is 2, when `card-year run` completes, it shall print the line `rules` with the value 2 directly after the line `identity`.
- [x] **NC-GYM-CARD-PROOF-583** — Where the rules version of the manifest is 2, when `card-year run` completes, it shall print on the line `payments` the sum of `STATEMENT.payments` over the cut statements plus the sum of `LEDGER.cycle_payments`, as credited, and the sum of `LEDGER.payments_window`, as waiting.
- [x] **NC-GYM-CARD-PROOF-584** — Where the rules version of the manifest is 2, when `card-year run` completes, it shall print on the line `minimums` the sum of `STATEMENT.minimum_due` over the cut statements, as due, and the number of statements with `PAST_DUE` set plus the number of LEDGER slots with `past_due` 1, as missed.
- [x] **NC-GYM-CARD-PROOF-585** — The digest of a run of rules version 2 shall be computed as for rules version 1, with the same 29 bytes of ASCII at its start.
- [x] **NC-GYM-CARD-PROOF-044** — If the CRC field of a dead letter does not match its bytes, then no `card-year` command shall report that as a failure.
- [x] **NC-GYM-CARD-PROOF-045** — When a resumed run and an uninterrupted run of one stream with the same topology complete, their stdout shall differ in no line but `start`, `checked`, `skipped` and `kept`.

### What `run` checks

- [x] **NC-GYM-CARD-PROOF-046** — When `card-year run` finds no `ingress.manifest` in the run directory, it shall generate there the stream its flags name before it runs, also when the directory holds an `ingress.bin`, an `ingress.bin.tmp` or an `ingress.manifest.tmp`.
- [x] **NC-GYM-CARD-PROOF-484** — If the run directory holds no manifest but holds `sp.a`, `sp.b` or an `epochs.tsv` with an `epoch` line, then `card-year run` shall exit 65 with every file unchanged.
- [x] **NC-GYM-CARD-PROOF-047** — When `card-year run` is given neither world parameters nor `--rules-version` nor a fixture and finds a manifest in the run directory, it shall run the stream of that manifest.
- [x] **NC-GYM-CARD-PROOF-540** — When the run directory holds a stream, found or just generated, `card-year run` shall obtain the manifest by calling `check_inputs` with the options its flags give, before it reads `ingress.manifest` or `ingress.bin` in any other way.
- [x] **NC-GYM-CARD-PROOF-048** — If the parameters, the rules version, the kind or the mutation lines that the flags of `card-year run` ask for differ from the manifest in the run directory, then `card-year run` shall exit 65 with every file unchanged.
- [x] **NC-GYM-CARD-PROOF-049** — `card-year run` shall run a run directory only through `start`.
- [x] **NC-GYM-CARD-PROOF-050** — When `card-year run` calls `start` for a well-formed stream, it shall pass as expected values the manifest's `records_checkpoint` as last epoch, its `requests_expected_approved` as egress records, and 0 dead letters.
- [x] **NC-GYM-CARD-PROOF-051** — When `card-year run` calls `start` for a stream whose manifest has the kind `edited`, the `base_kind` `well-formed` and a `records_checkpoint` of one more than the number of days in its date range (the count of a well-formed base), it shall pass that `records_checkpoint` as the expected last epoch.
- [x] **NC-GYM-CARD-PROOF-052** — When `card-year run` calls `start` for a stream that is mutated, edited from a mutated base, or edited with a `records_checkpoint` other than one more than the number of days in its date range, it shall pass as the expected last epoch the epoch id of the last CHECKPOINT the oracle accepts.
- [x] **NC-GYM-CARD-PROOF-053** — When `card-year run` calls `start` for a stream that is not well formed, it shall pass the numbers of egress records and dead letters that the oracle predicts.
- [x] **NC-GYM-CARD-PROOF-054** — If the verdict that `start` returns is not a pass, then `card-year run` shall print each failed check with its required and found value to stderr.
- [x] **NC-GYM-CARD-PROOF-988** — If `Begun::check`, which `card-year run` calls after it has read the files for the digest and before it prints or writes the text, returns an error, then `card-year run` shall exit with that error, print nothing to stdout and leave `digest.txt` unchanged, whether or not a check failed or an image is valid.
- [x] **NC-GYM-CARD-PROOF-992** — If the epoch id or the `state_root` of `export.bin`, read after the files for the digest, differs from that of the last epoch the run committed, or of the resume point when it committed none, then `card-year run` shall exit 65 with the code name `CARD-E-CHANGED`, print nothing to stdout and leave `digest.txt` unchanged.
- [x] **NC-GYM-CARD-PROOF-993** — When `card-year run` or a life refuses by `NC-GYM-CARD-PROOF-988`, `NC-GYM-CARD-PROOF-989` or `NC-GYM-CARD-PROOF-992` with another exit code than 74, or because `start` returned `CARD-E-CHANGED`, and `Begun::check_dir` succeeds and `epochs.tsv` is a plain file or absent, it shall first append the line `changed` to `epochs.tsv`.
- [x] **NC-GYM-CARD-PROOF-994** — If `epochs.tsv` holds a complete line `changed`, then every command that reads it shall exit 65 with the code name `CARD-E-CHANGED` and a message that names `card-year run --fresh`, and shall leave every file unchanged.
- [x] **NC-GYM-CARD-PROOF-989** — When a life started as `card-year life` without `--raw` and without `--stop-at-epoch` has run its directory and read it for the last time, it shall call `Begun::check` and compare the newest valid image as `NC-GYM-CARD-PROOF-992` compares the export, and exit with the error if one is found.
- [x] **NC-GYM-CARD-PROOF-055** — Where `--fresh` is not given, if `epochs.tsv` has an `epoch` line and neither `sp.a` nor `sp.b` exists, then `card-year run` shall exit 65 with every file unchanged.
- [x] **NC-GYM-CARD-PROOF-056** — If `card-year run` refuses because both savepoint images are missing, then its message shall name restoring the images and `card-year run --fresh` as the two ways to go on.
- [x] **NC-GYM-CARD-PROOF-057** — If `start` returns the error `CARD-E-IMAGE-UNTAGGED`, then the message of `card-year run` shall name `card-year run --fresh`.
- [x] **NC-GYM-CARD-PROOF-058** — Where `--fresh` is given, `card-year run` shall remove `sp.a`, `sp.b`, `egress.bin`, `dlq.bin`, `images/`, `export.bin`, `digest.txt`, the files with the names `sp.a.tmp`, `sp.b.tmp`, `export.bin.tmp` and `digest.txt.tmp`, and `epochs.tsv` before it runs.
- [x] **NC-GYM-CARD-PROOF-747** — Where `--fresh` is given, `card-year run` shall remove the directory `compare.tmp/` of the run directory before it runs.
- [x] **NC-GYM-CARD-PROOF-983** — Where `--fresh` is given, if `images/` holds anything but regular files and symbolic links named `epoch-<epoch id>.img` or `epoch-<epoch id>.img.tmp`, the epoch id a decimal number from 1 without leading zeros, or `compare.tmp/` anything but an `images/` of that kind and regular files and symbolic links named `ingress.bin`, `ingress.manifest`, `lock`, `command.lock`, `sp.a`, `sp.b`, `sp.a.tmp`, `sp.b.tmp`, `egress.bin`, `dlq.bin`, `epochs.tsv`, `export.bin`, `export.bin.tmp`, `digest.txt` or `digest.txt.tmp`, or a directory stands at the name of a file that `--fresh` removes, or anything but a directory or a symbolic link at `images` or `compare.tmp`, then `card-year run` shall exit 65 with the code name `CARD-E-FOREIGN-FILE`, name what it found and leave every file unchanged.
- [x] **NC-GYM-CARD-PROOF-995** — When `card-year compare` was killed at any point, `card-year run --fresh` shall succeed on the same directory.
- [x] **NC-GYM-CARD-PROOF-996** — Where `--fresh` is given and a symbolic link stands at a name that `--fresh` removes, `card-year run` shall remove the link and leave what it leads to unchanged.
- [x] **NC-GYM-CARD-PROOF-984** — If the run directory holds no `ingress.manifest` and holds an entry named `sp.a.tmp`, `sp.b.tmp`, `egress.bin`, `dlq.bin`, `export.bin`, `export.bin.tmp`, `digest.txt`, `digest.txt.tmp`, `images` or `compare.tmp`, then `card-year run`, with or without `--fresh`, shall exit 65 with the code name `CARD-E-STREAM-LOST` and every file unchanged.
- [x] **NC-GYM-CARD-PROOF-429** — Where `--fresh` is given, `card-year run` shall remove no file unless `lock_dir` and `check_inputs` both succeeded for the run directory, `check_limits` succeeded for the manifest's slot count and the topology its flags give, all its flags agree with the manifest that `check_inputs` returned, every epoch id in the `LIST` of `--keep-images` is in the barrier list, and nothing stands in the way as `NC-GYM-CARD-PROOF-983` says.
- [x] **NC-GYM-CARD-PROOF-572** — Where `--fresh` is given, if the run directory holds neither a manifest nor a result of an earlier run, then `card-year run` shall generate the stream its flags name and run it.
- [x] **NC-GYM-CARD-PROOF-541** — Where `--fresh` is given, `card-year run` shall call `lock_dir` before it calls `check_inputs`.
- [x] **NC-GYM-CARD-PROOF-430** — Where `--fresh` is given, `card-year run` shall sync the run directory after the removals and before it calls `start`.
- [x] **NC-GYM-CARD-PROOF-431** — While `card-year run --fresh` removes files, it shall hold the `DirLock` that `lock_dir` returns for the run directory.
- [x] **NC-GYM-CARD-PROOF-059** — Where `--fresh` is given, `card-year run` shall leave `ingress.bin`, `ingress.manifest`, `base/` and every `kill-…/` directory unchanged.
- [x] **NC-GYM-CARD-PROOF-060** — Where `--fresh` is given, `card-year run` shall remove `epochs.tsv` after every other file it removes.
- [x] **NC-GYM-CARD-PROOF-061** — Where `--fresh` is given, `card-year run` shall start from record 0.
- [x] **NC-GYM-CARD-PROOF-062** — Where `--fresh` is given, if the file `lock` of the run directory is locked by another process, then `card-year run` shall exit 75 without removing any file.
- [x] **NC-GYM-CARD-PROOF-063** — Where `--fresh` is not given, no `card-year` command shall remove a savepoint image, a sink file or `epochs.tsv` of the run directory it was given.
- [x] **NC-GYM-CARD-PROOF-064** — If `--fresh` is given together with `--kill-seed` or `--kill-at`, then `card-year run` shall exit 64.
- [x] **NC-GYM-CARD-PROOF-065** — When egress or the DLQ holds records, no savepoint image exists and `epochs.tsv` has no `epoch` line, `card-year run` shall start from record 0.
- [x] **NC-GYM-CARD-PROOF-066** — When `card-year run` completes, it shall exit 1 unless the epochs its probe saw committed are the entries of the barrier list after the resume point, up to the epoch it stopped at where `stop_at_epoch` was given.
- [x] **NC-GYM-CARD-PROOF-067** — When `card-year run` completes over a stream that is well formed, or edited from a well-formed base with a `records_checkpoint` of one more than the number of days in its date range, it shall exit 1 unless the barrier list is as long as the manifest's `records_checkpoint`.
- [x] **NC-GYM-CARD-PROOF-068** — When `card-year run` completes, it shall exit 1 unless `records_in` equals the sum of `records_out`, `records_dlq`, `records_dropped` and `records_control`.
- [x] **NC-GYM-CARD-PROOF-069** — When `card-year run` completes, it shall exit 1 unless the export header's egress and DLQ record offsets equal the record counts of the two sink files.
- [x] **NC-GYM-CARD-PROOF-070** — If two `epoch` lines of `epochs.tsv` for one epoch id differ in any field but the life number and the mark `closed` or `restored` when `card-year run` completes, then `card-year run` shall exit 1.
- [x] **NC-GYM-CARD-PROOF-432** — When a test gives an epoch a second `epoch` line with another `state_root` and runs the directory, `card-year run` shall exit 1.

## 2. Kill schedule

### Probe

- [x] **NC-GYM-CARD-PROOF-071** — The probe shall forward every call of every method of `Source`, `Sink`, `Storage` and `TickHandler`, the methods with a default body included, to the wrapped object with its arguments and result unchanged, except where a planned kill or pause changes a call or the probe ends the process because it cannot write its evidence.
- [x] **NC-GYM-CARD-PROOF-072** — When a life reaches its planned kill, the probe shall complete the planned call, or the planned prefix of a torn write, before it sends `SIGKILL` to its own process.
- [x] **NC-GYM-CARD-PROOF-073** — When a life reaches its planned kill, the probe shall write to `life-<j>.tsv`, and sync, the evidence lines of `proof-design.md` §5.2 on the call it performed before it sends the signal.
- [x] **NC-GYM-CARD-PROOF-542** — If the probe cannot write or sync `life-<j>.tsv`, then it shall print the error with the code name `NC-E-IO` to stderr and end the process with `std::process::exit(74)` from inside the seam call it is in.
- [x] **NC-GYM-CARD-PROOF-433** — The evidence file `life-<j>.tsv` shall hold what the probe observed and no value copied from the plan.
- [x] **NC-GYM-CARD-PROOF-546** — The field `call` of the evidence file `life-<j>.tsv` shall hold the method name of the performed seam call, except that it is `header` for a header write and `sync_header` for the `sync_data` that follows the header write of a commit in place.
- [x] **NC-GYM-CARD-PROOF-549** — When a kill lands in the phase `restore`, the epoch in the evidence file `life-<j>.tsv` shall be 0.
- [x] **NC-GYM-CARD-PROOF-074** — When the planned call of a kill has been performed, the probe shall let no later seam call of any thread complete.
- [x] **NC-GYM-CARD-PROOF-075** — Where `--pause-at P` is given to `card-year run` or `card-year life`, the probe shall create the file `paused` in the run directory in the first pull that starts at ingress position `P` and let no seam call complete until a file `continue` exists there.
- [x] **NC-GYM-CARD-PROOF-543** — Where `--stop-at-epoch ID` is given to `card-year life`, it shall call `start` with the epoch id `ID` as `stop_at_epoch` and with the probe as wrappers.
- [x] **NC-GYM-CARD-PROOF-544** — Where `--stop-at-epoch ID` is given to `card-year life`, it shall pass no expected value to `start`, whatever the kind of the stream.
- [x] **NC-GYM-CARD-PROOF-076** — When the planned kill is a torn `write_at`, the probe shall write exactly the planned number of leading bytes of that call to the file before the kill.
- [x] **NC-GYM-CARD-PROOF-077** — When the planned kill is inside a sink record, the probe shall append exactly the planned number of leading bytes of that record to the sink file before the kill.
- [x] **NC-GYM-CARD-PROOF-078** — The probe shall take the source's `restore_sidecar` call as the last call of the restore.
- [x] **NC-GYM-CARD-PROOF-079** — The probe shall take the `k`-th egress `sync` of a life as call 0 of the life's `k`-th commit, without waiting for a later call.
- [x] **NC-GYM-CARD-PROOF-080** — When no storage call follows an egress `sync` and the DLQ `sync` after it, as at END_OF_STREAM, the probe shall record no commit.
- [x] **NC-GYM-CARD-PROOF-081** — The probe shall record a commit as closed at the `sync_dir` after a creation rename, and at the `sync_data` after the header write of an in-place commit.
- [x] **NC-GYM-CARD-PROOF-553** — When a kill lands at the call that closes a commit, the probe shall end the process without writing the `closed` line of that epoch to `epochs.tsv`.
- [x] **NC-GYM-CARD-PROOF-434** — When a test commits one epoch of each commit kind over a table that is dirty in full, the ordered calls the probe saw shall be those of the commit table of `proof-design.md` §5.3.
- [x] **NC-GYM-CARD-PROOF-435** — When a test restores with two images, with one and with none, the ordered calls the probe saw shall be those of the restore table of `proof-design.md` §5.3.

### From seed to plan

- [x] **NC-GYM-CARD-PROOF-082** — When `card-year run --kill-seed K` derives the plan of life `j`, it shall draw eleven values from `SplitMix64::new(splitmix64_once(splitmix64_once(K) ^ j))`, in the order class, epoch, index, cut, partition, batch, ring, verification, egress tail, DLQ tail, fill seed.
- [x] **NC-GYM-CARD-PROOF-083** — The kill schedule shall map `d0 mod 16` to the kill class as 0 to 5 `commit`, 6 to 8 `restore`, 9 and 10 `source`, 11 and 12 `egress`, 13 `dlq`, 14 and 15 `tick`.
- [x] **NC-GYM-CARD-PROOF-084** — When a life is planned with survivor `s`, `R = E - s` greater than 0 and `k` kills left, the one being planned included, the target epoch shall be `s + 1 + (d1 mod w)` with `w = clamp(2R / (k + 1), min(2, R), R)` and truncating division.
- [x] **NC-GYM-CARD-PROOF-087** — When a `commit` kill is planned, its index shall be `d2 mod 16`, counting the egress `sync` of the target epoch's commit as 0, the DLQ `sync` as 1 and the storage calls from 2.
- [x] **NC-GYM-CARD-PROOF-088** — When a `restore` kill is planned, its index shall be `d2 mod 20`, counting from 0 every `Storage`, `Source` and `Sink` call of the restore, the `len_records` calls and `restore_sidecar` included.
- [x] **NC-GYM-CARD-PROOF-089** — If a planned `commit` or `restore` index is past the last call of that commit or restore, then the kill shall land in the next call of any seam.
- [x] **NC-GYM-CARD-PROOF-090** — When a `source` kill is planned at ingress position `p`, which is the `(d2 mod length)`-th position of the target interval counted from 0, the probe shall kill in the first pull that starts at `p`, after the records are in the buffer and before the pull returns.
- [x] **NC-GYM-CARD-PROOF-436** — When a pull would cross the position `p` of a planned `source` kill or pause, the probe shall shorten it so that it ends at `p`.
- [x] **NC-GYM-CARD-PROOF-437** — The probe shall return no pull of 0 records and no error through a seam that the wrapped object did not return, also when it cannot write its evidence.
- [x] **NC-GYM-CARD-PROOF-091** — When an `egress` or `dlq` kill is planned, at the `(d2 mod count)`-th record of that sink in the target interval counted from 0, the probe shall kill after all earlier records of that sink and `d3 mod 128` bytes of that record are written.
- [x] **NC-GYM-CARD-PROOF-092** — When a `tick` kill is planned, the probe shall kill when the settlement handler has returned from the `(d2 mod count)`-th accepted TICK of the target interval counted from 0.
- [x] **NC-GYM-CARD-PROOF-093** — When an interval has no egress record, no DLQ record or no TICK that passes host validation, a kill of the class `egress`, `dlq` or `tick` respectively that targets that interval shall become a `source` kill in the same interval.
- [x] **NC-GYM-CARD-PROOF-094** — The kill schedule shall count as targets of the class `tick` only TICK records that pass host validation.
- [x] **NC-GYM-CARD-PROOF-555** — When the kill-run parent reads the stream, it shall leave every TICK that host validation rejects out of the list of TICKs it hands to the kill schedule.
- [x] **NC-GYM-CARD-PROOF-095** — When a life is planned with no epoch left to commit, its plan shall be a `restore` kill when `d0` is even and a `source` kill at the END_OF_STREAM record when `d0` is odd.
- [x] **NC-GYM-CARD-PROOF-096** — When a `commit` kill falls on a `write_at` of `length` bytes that is not a header write, the write shall be whole when `d3` is even and torn after `(d3 >> 1) mod length` bytes when `d3` is odd.
- [x] **NC-GYM-CARD-PROOF-097** — When a `commit` kill falls on a header write, the write shall be whole when `d3` is even and torn after `(d3 >> 1) mod 129` bytes when `d3` is odd.
- [x] **NC-GYM-CARD-PROOF-482** — When a seeded `commit` kill is handed to a life, its cut shall be passed as the drawn value `~<d3>`, which the probe resolves against the length of the call it meets.
- [x] **NC-GYM-CARD-PROOF-483** — When a kill list line is printed for a seeded `commit` kill, its cut shall be the resolved number of bytes of a torn write, or `-`.
- [x] **NC-GYM-CARD-PROOF-098** — When the header write of a commit in place is torn after `c` bytes, the predicted survivor shall be the epoch being committed if `c >= 128` or bytes `c .. 128` of its header equal those the file held before the write, and the epoch before it otherwise.
- [x] **NC-GYM-CARD-PROOF-438** — When a write of a creation commit is torn, the predicted survivor shall be the epoch before the one being committed.
- [x] **NC-GYM-CARD-PROOF-439** — When a `commit` kill lands on the rename of a creation commit, on the whole header write of a commit in place, or on a later call, the predicted survivor shall be the epoch being committed.
- [x] **NC-GYM-CARD-PROOF-440** — When a `commit` kill lands on a call before the rename of a creation commit or before the header write of a commit in place, the predicted survivor shall be the epoch before the one being committed.
- [x] **NC-GYM-CARD-PROOF-441** — When a `restore` kill is planned, the predicted survivor shall be the epoch of the plan, which is the epoch being restored.
- [x] **NC-GYM-CARD-PROOF-442** — When a `source`, `egress`, `dlq` or `tick` kill is planned in the interval of epoch `g`, the predicted survivor shall be epoch `g - 1`.
- [x] **NC-GYM-CARD-PROOF-443** — When a `source` kill is planned at the END_OF_STREAM record after the last barrier, the predicted survivor shall be the last epoch.
- [x] **NC-GYM-CARD-PROOF-444** — The kill-run parent shall compute the predicted survivor from the plan, the survivor before the life, the reference run's `epochs.tsv` and the name of the performed call in the evidence file, without reading a savepoint image.
- [x] **NC-GYM-CARD-PROOF-099** — When a life of a kill schedule is planned, its partition shall be entry `d4 mod 4`, counted from 0, of `3`, `2,1`, `1,2`, `1,1,1`.
- [x] **NC-GYM-CARD-PROOF-100** — When a life of a kill schedule is planned, its batch size shall be entry `d5 mod 7` of 1, 2, 3, 7, 64, 333, 4096 and its ring capacity entry `d6 mod 5` of 1, 2, 4, 16, 1024, both counted from 0.
- [x] **NC-GYM-CARD-PROOF-445** — When a life of a kill schedule is planned, ownership verification shall be on when `d7` is odd and off when it is even.
- [x] **NC-GYM-CARD-PROOF-101** — When the kill-run parent starts a life, the first included, it shall first append to egress the first `d8 mod 512` bytes, and to the DLQ the next `d9 mod 512` bytes, of the little-endian byte stream of successive draws of `SplitMix64::new(d10)`.
- [x] **NC-GYM-CARD-PROOF-446** — When the last life of a seeded kill run is started, it shall have the topology and the tails that its own draws `d4` to `d10` give.

### Kill runs

- [x] **NC-GYM-CARD-PROOF-102** — When `card-year run --kill-seed` is given without `--kills`, it shall plan 25 kills.
- [x] **NC-GYM-CARD-PROOF-103** — If `--kills 0` is given, then `card-year run` shall exit 64.
- [x] **NC-GYM-CARD-PROOF-714** — If `--kills` is above 10,000, or more than 10,000 `--kill-at` plans hold a kill, then `card-year run` shall exit 64 before it creates a directory or starts a life.
- [x] **NC-GYM-CARD-PROOF-104** — If a kill run is asked for on a stream whose barrier list is empty, then `card-year run` shall exit 64.
- [x] **NC-GYM-CARD-PROOF-447** — If a topology flag is given together with `--kill-seed` or `--kill-at`, then `card-year run` shall exit 64.
- [x] **NC-GYM-CARD-PROOF-571** — If `--keep-images` or `--pause-at` is given together with `--kill-seed` or `--kill-at`, then `card-year run` shall exit 64.
- [x] **NC-GYM-CARD-PROOF-105** — When a kill run starts, it shall run the stream once uninterrupted, in a child process, with the default topology and in the directory `reference/`, before the first kill.
- [ ] **NC-GYM-CARD-PROOF-106** — When a kill run finds an existing directory of the name it is about to use, it shall remove that directory before it starts, while it holds the lock on every file named `life.lock`, `lock` or `command.lock` at any depth in it.
- [ ] **NC-GYM-CARD-PROOF-965** — If a file named `life.lock`, `lock` or `command.lock`, at any depth in the directory that a kill run is about to remove, is still locked by another process when the kill run has waited 60 seconds in all, then the kill run shall end with exit code 75 and the code name `CARD-E-LOCKED`, name the run directory that holds the file and leave every file as it was.
- [ ] **NC-GYM-CARD-PROOF-966** — When the kill-run parent or `card-year attack barriers` starts a life, the file `life.lock` in the life's run directory shall be locked from before the life's process exists until that process has ended, also when the process that started it ends first, in whatever way.
- [ ] **NC-GYM-CARD-PROOF-967** — When the pipe on the standard input of a life of a kill run or of `card-year attack barriers` is closed, as it is when the process that started the life ends in whatever way, the life shall end itself with `SIGKILL`, within 10 seconds.
- [ ] **NC-GYM-CARD-PROOF-968** — Where the environment variable `CARD_YEAR_PARENT` is not `stdin`, `card-year life` shall run on when its standard input is closed.
- [ ] **NC-GYM-CARD-PROOF-969** — When the parent of a kill run was killed with `SIGKILL` while a life ran, the same command is started again and the life ends within the wait of 60 seconds, the command shall exit 0 and print the digest of an uninterrupted run.
- [x] **NC-GYM-CARD-PROOF-448** — The directory of a seeded kill run shall be `kill-<K>-<M>/` in the run directory, with `K` the seed and `M` the number of kills in decimal.
- [x] **NC-GYM-CARD-PROOF-449** — The directory of a kill run with explicit plans shall be `kill-at-<h>/` in the run directory, with `<h>` the first 16 lowercase hexadecimal digits of the SHA-256 of its plans, each followed by an LF.
- [x] **NC-GYM-CARD-PROOF-107** — When a kill run prepares `reference/` and `killed/`, each shall hold the stream's ingress as a hard link and a copy of its manifest.
- [x] **NC-GYM-CARD-PROOF-998** — If the directory of a kill run that is asked for exists and is no directory or link, or holds anything but regular files and links named `kills.txt`, `digest.txt` or `life-<j>.tsv`, `j` a decimal number without leading zeros, and entries `reference` and `killed` that are links or directories with nothing in them but what `NC-GYM-CARD-PROOF-983` allows in `compare.tmp/` and a regular file or link named `life.lock`, then the kill run shall exit 65 with the code name `CARD-E-FOREIGN-FILE`, name what it found and leave every file of that directory unchanged.
- [x] **NC-GYM-CARD-PROOF-108** — When all planned kills have landed, the kill-run parent shall start one further life with no kill planned.
- [x] **NC-GYM-CARD-PROOF-109** — If the last life of a kill run does not reach END_OF_STREAM, then `card-year run` shall exit 1.
- [x] **NC-GYM-CARD-PROOF-110** — When a kill run completes, `card-year run` shall exit 1 unless the digest of `killed/` equals the digest of `reference/`.
- [x] **NC-GYM-CARD-PROOF-111** — When a kill run completes, `card-year run` shall exit 1 unless `killed/` and `reference/` have epoch lines for the same `E` distinct epochs with equal offsets and equal `state_root`.
- [x] **NC-GYM-CARD-PROOF-112** — When a kill run completes, `card-year run` shall print the kill list and then the lines of the finishing life, with the digest as the last line.
- [x] **NC-GYM-CARD-PROOF-450** — When a kill run completes, the file `digest.txt` of its own directory shall hold the text it printed.
- [x] **NC-GYM-CARD-PROOF-451** — A kill run shall change no file of the run directory it was given outside its own directory, except `command.lock`.
- [x] **NC-GYM-CARD-PROOF-113** — When a kill run exits 0, it shall keep `kills.txt`, `digest.txt` and every `life-<j>.tsv` and remove `reference/` and `killed/`.
- [x] **NC-GYM-CARD-PROOF-114** — When a kill run exits with another code than 0, it shall keep `reference/` and `killed/`.
- [x] **NC-GYM-CARD-PROOF-452** — When a kill did not land or a check after a kill failed, the kill-run parent shall start no further life.
- [ ] **NC-GYM-CARD-PROOF-115** — If a life that a kill run or `card-year attack barriers` started reaches its quiet limit, which is that no file at any depth in its run directory appeared, went away or changed its size, modification time or inode for that long, then the process that started the life shall kill the life's process group, report a failure and count no kill of that life as landed.
- [ ] **NC-GYM-CARD-PROOF-970** — While files in the run directory of a life of a kill run or of `card-year attack barriers` go on changing, with no pause as long as the quiet limit, the process that started the life shall not stop it, however long it has run.
- [ ] **NC-GYM-CARD-PROOF-971** — When a life was stopped at its quiet limit, the failure reported shall name the limit in seconds and the run directory, and say that no file there changed for that long.
- [ ] **NC-GYM-CARD-PROOF-978** — The process that started a life of a kill run or of `card-year attack barriers` shall measure the quiet limit by the number of its looks at the run directory, one a second, and not by a clock.
- [ ] **NC-GYM-CARD-PROOF-116** — The quiet limit of a life started by `card-year run`, or by `card-year attack kills` or `card-year attack barriers` at scale `release` or `long`, shall be that of `nc_conformance::cell::time_limit()`, except in the schedule over `year` of `card-year attack kills`.
- [ ] **NC-GYM-CARD-PROOF-117** — Where `card-year attack kills` or `card-year attack barriers` runs at scale `fast`, the quiet limit of each life that the suite starts shall be 300 seconds.

### Plans and replay

- [x] **NC-GYM-CARD-PROOF-118** — When a kill run prints its kill list, each line shall have the form `--kill-at PLAN  # COMMENT` of `proof-design.md` §5.4.
- [x] **NC-GYM-CARD-PROOF-119** — `card-year run --kill-at` shall accept every plan of the grammar of `proof-design.md` §5.4 whose fields fit the row of its class in the table there and whose tail lengths and topology are within the limits given there, and no other.
- [x] **NC-GYM-CARD-PROOF-547** — If a `--kill-at` plan has a cut for a `restore`, `source` or `tick` kill, no cut or a cut of 128 or more for an `egress` or `dlq` kill, or a cut together with the index `after`, then `card-year run` shall exit 64.
- [x] **NC-GYM-CARD-PROOF-710** — If a tail length of a `--kill-at` plan is above 1,048,576 bytes, then `card-year run` shall exit 64 before it creates a directory or starts a life.
- [x] **NC-GYM-CARD-PROOF-711** — If `Options::validate` of the engine leaf refuses the topology of a `--kill-at` plan, then `card-year run` shall exit 64 before it creates a directory or starts a life.
- [x] **NC-GYM-CARD-PROOF-453** — The kill list shall have one line for each life in order, the finishing life included.
- [x] **NC-GYM-CARD-PROOF-454** — When a kill run completes, `kills.txt` shall hold the kill list as it was printed.
- [x] **NC-GYM-CARD-PROOF-455** — When the numeric index of a `commit` or `restore` plan, drawn or explicit, is past the last call of its phase, the kill shall land in the phase `after` as if the plan had the index `after` and no cut.
- [x] **NC-GYM-CARD-PROOF-120** — When a kill list line is printed for a life with a planned kill, its comment shall give the class drawn, or the word `given` for an explicit plan, and the survivor.
- [x] **NC-GYM-CARD-PROOF-548** — When the kill list line of the finishing life is printed, its comment shall give neither a class drawn, the word `given` nor a survivor.
- [x] **NC-GYM-CARD-PROOF-121** — When a kill list line describes a `commit` kill, its comment shall give the kind of commit.
- [x] **NC-GYM-CARD-PROOF-122** — When a `commit` or `restore` kill lands past the last call of its phase, the kill list shall show its index and cut as `after:-`.
- [x] **NC-GYM-CARD-PROOF-123** — When all plans of a kill list are given back to `card-year run --kill-at` in order over the same stream, the kills shall land at the same instants with the same survivors.
- [x] **NC-GYM-CARD-PROOF-124** — When explicit `--kill-at` plans end without a `finish` plan, `card-year run` shall add a finishing life with the default topology and no tail.
- [x] **NC-GYM-CARD-PROOF-712** — When `finish` is the only `--kill-at` plan, `card-year run` shall run the killed directory in one life with no kill planned.
- [x] **NC-GYM-CARD-PROOF-713** — If a `finish` plan is not the last of the `--kill-at` plans, then `card-year run` shall exit 64 before it creates a directory or starts a life.
- [x] **NC-GYM-CARD-PROOF-125** — If a `--kill-at` plan cannot land, then `card-year run` shall exit 1 and report a kill that did not land.
- [x] **NC-GYM-CARD-PROOF-126** — When one kill schedule is run twice over one stream with the same `K` and number of kills, the two kill lists shall be byte-identical.

### Checks after a kill

- [x] **NC-GYM-CARD-PROOF-127** — If a life with a planned kill ends in any way but death by signal 9, then the kill-run parent shall count the kill as not landed.
- [x] **NC-GYM-CARD-PROOF-128** — If the phase, epoch, ordinal or byte count in the evidence file of a killed life is not what `proof-design.md` §5.5 requires for the plan, then the kill-run parent shall count the kill as not landed, whatever call the evidence names.
- [x] **NC-GYM-CARD-PROOF-550** — If the epoch of a `restore` plan is not the survivor predicted for the life before, or 0 for the first life, then the kill-run parent shall count the kill as not landed.
- [x] **NC-GYM-CARD-PROOF-129** — If a kill of a kill run did not land, then `card-year run` shall exit 1.
- [x] **NC-GYM-CARD-PROOF-551** — If the phase, epoch, ordinal and byte count in the evidence file of a killed life are those `proof-design.md` §5.5 requires for the plan, but the call it names is one the planned commit cannot make, then `card-year run` shall exit 1 with a failed check.
- [x] **NC-GYM-CARD-PROOF-552** — If the phase, epoch, ordinal and byte count in the evidence file of a killed life are those `proof-design.md` §5.5 requires for the plan, but the call it names is one the planned commit cannot make, then the kill-run parent shall count the kill neither as landed nor as not landed.
- [x] **NC-GYM-CARD-PROOF-130** — When a life was killed, the kill-run parent shall fail the run unless the newest valid image on disk holds the predicted survivor.
- [x] **NC-GYM-CARD-PROOF-131** — When a life was killed and the survivor is at least 1, the kill-run parent shall fail the run unless the surviving header's ingress offset is one more than the index of that epoch's CHECKPOINT.
- [x] **NC-GYM-CARD-PROOF-132** — When a life was killed and the survivor is at least 1, the kill-run parent shall fail the run unless the surviving header's sink offsets and `state_root` equal the reference run's line for that epoch.
- [x] **NC-GYM-CARD-PROOF-133** — When a life was killed and the survivor is 0, the kill-run parent shall fail the run unless neither `sp.a` nor `sp.b` exists.
- [x] **NC-GYM-CARD-PROOF-134** — When a life completes its restore after a kill, the kill-run parent shall fail the run unless the source was positioned at the survivor's ingress offset, or at 0 for survivor 0.
- [x] **NC-GYM-CARD-PROOF-703** — If the evidence file of a killed life names a phase other than `restore` and `epochs.tsv` has no `life` line of that life, then the kill-run parent shall fail the run.
- [x] **NC-GYM-CARD-PROOF-135** — When a life commits an epoch after a kill, the kill-run parent shall fail the run unless the first `epoch` line that life marked `closed` is that of the epoch after the survivor.
- [x] **NC-GYM-CARD-PROOF-136** — When the finishing life of a kill run ends, the kill-run parent shall fail the run unless the verdict of `start` for that life is a pass.
- [x] **NC-GYM-CARD-PROOF-137** — When a kill run in which some survivor was at least 1 ends, the kill-run parent shall fail the run unless at least one life resumed above record 0.

### What every suite reports

- [x] **NC-GYM-CARD-PROOF-138** — When a suite of `card-year attack` ends, it shall print for each kind of fault the number planned and the number landed.
- [x] **NC-GYM-CARD-PROOF-139** — If a planned fault did not land, then a suite of `card-year attack` shall count it apart from the passed cases.
- [x] **NC-GYM-CARD-PROOF-456** — If a planned fault did not land and no other case was run in its place, then a suite of `card-year attack` shall fail.
- [x] **NC-GYM-CARD-PROOF-457** — When a suite of `card-year attack` runs at a larger scale, it shall cover every stream and every topology that it covers at a smaller one.
- [x] **NC-GYM-CARD-PROOF-140** — When a suite of `card-year attack` ends, it shall print for each of its assertions the number of cases in which the assertion was evaluated.
- [x] **NC-GYM-CARD-PROOF-141** — If the condition of a conditional assertion did not hold in a case, then a suite of `card-year attack` shall not count that case as evaluated for that assertion.
- [x] **NC-GYM-CARD-PROOF-142** — If an assertion of a suite of `card-year attack` was evaluated in fewer cases than its floor in the table of scale constants, then the suite shall fail.
- [x] **NC-GYM-CARD-PROOF-143** — The table of scale constants shall give every assertion that has a condition a floor of at least 1 at every scale.
- [x] **NC-GYM-CARD-PROOF-458** — The floor of an assertion without a condition shall be the number of times the suite has to make that assertion at its scale.
- [x] **NC-GYM-CARD-PROOF-144** — When a suite of `card-year attack` that restarts runs ends, it shall print the number of lives that resumed above record 0 apart from the number that started at record 0.

### Suite `kills`

- [x] **NC-GYM-CARD-PROOF-145** — When `card-year attack kills` ends, it shall print, per kill class, the number of kills drawn by seeded lives, to which an explicit plan adds nothing, and the number landed as that class.
- [x] **NC-GYM-CARD-PROOF-459** — At every scale, `card-year attack kills` shall make, over each of its streams other than `year`, `slice` at the scale `long` included, one kill run with explicit plans whose first life is killed in a pull before the first CHECKPOINT and whose second life is killed at the first storage call of the first commit.
- [x] **NC-GYM-CARD-PROOF-700** — At every scale, `card-year attack kills` shall compare, for each of its streams other than `year`, the `reference/` directory of one kill run with the oracle, at the last epoch and over the whole length of both sinks, and fail when they differ.
- [x] **NC-GYM-CARD-PROOF-460** — If no life was killed with survivor 0 over all runs of `card-year attack kills`, then the suite shall fail.
- [x] **NC-GYM-CARD-PROOF-146** — If no kill landed for one of the classes `commit`, `restore`, `source`, `egress`, `dlq` and `tick` over all runs of `card-year attack kills`, then the suite shall fail.
- [x] **NC-GYM-CARD-PROOF-147** — If no kill landed inside one of the commit kinds creation, rewrite after a restart, and in place from the cache over all runs of `card-year attack kills`, then the suite shall fail.
- [x] **NC-GYM-CARD-PROOF-148** — If no `commit` kill or no `restore` kill landed as `after` over all runs of `card-year attack kills`, then the suite shall fail.
- [x] **NC-GYM-CARD-PROOF-149** — If no `dlq` kill landed while the committed DLQ offset was above 0 over all runs of `card-year attack kills`, then the suite shall fail.
- [x] **NC-GYM-CARD-PROOF-150** — Where the scale is `fast`, `card-year attack kills` shall run 3 seeded schedules of 25 kills over each of `short` and `hostile-short`.
- [x] **NC-GYM-CARD-PROOF-151** — Where the scale is `release`, `card-year attack kills` shall run 20 seeded schedules of 25 kills over each of `short`, `hostile-short`, `golden` and `hostile`.
- [x] **NC-GYM-CARD-PROOF-461** — Where the scale is `long`, `card-year attack kills` shall run 100 seeded schedules of 25 kills over each of `short`, `hostile-short`, `golden` and `hostile`.
- [x] **NC-GYM-CARD-PROOF-152** — Where the scale is `long`, `card-year attack kills` shall run one schedule of 300 kills over the world parameter set `slice`.
- [x] **NC-GYM-CARD-PROOF-620** — Where the scale is `fast`, `card-year attack kills` shall run 1 seeded schedule of 25 kills over `hostile-payments`.
- [x] **NC-GYM-CARD-PROOF-621** — Where the scale is `release` or `long`, `card-year attack kills` shall run 5 seeded schedules of 25 kills over each of `payments` and `hostile-payments`.
- [x] **NC-GYM-CARD-PROOF-622** — Where the scale is `long`, `card-year attack kills` shall run one schedule of 100 kills over the world parameter set `year` at rules version 2.
- [x] **NC-GYM-CARD-PROOF-623** — When the schedule over the world parameter set `year` has finished, `card-year attack kills` shall compare the sinks and the last barrier of the killed run with the oracle before the outputs of that run are removed.
- [x] **NC-GYM-CARD-PROOF-724** — When `card-year attack kills` has run a case over a stream of rules version 2, it shall print, for the streams of that version alone, the number of kills drawn and landed as each class, the number landed inside each commit kind, as `after` for `commit` and for `restore`, and as `dlq` above a committed DLQ offset of 0, and the number of lives killed with survivor 0.
- [x] **NC-GYM-CARD-PROOF-725** — At every scale, `card-year attack kills` shall make over the stream of payment case P2 one kill run with an explicit plan whose first life is killed right after the commit of epoch 25, and compare the sinks and the last barrier of the killed run with the oracle before the outputs of that run are removed.
- [x] **NC-GYM-CARD-PROOF-664** — When `card-year attack kills` runs the schedule over the world parameter set `year`, it shall run no other case at the same time.
- [ ] **NC-GYM-CARD-PROOF-665** — When `card-year attack kills` runs the schedule over the world parameter set `year`, the quiet limit of each life shall be 3,600 seconds.
- [x] **NC-GYM-CARD-PROOF-701** — `card-year attack kills` shall give no two of its seeded schedules, over the same stream or over two, the same seed.

### Exhaustive barrier kills

- [x] **NC-GYM-CARD-PROOF-153** — When `card-year attack barriers` attacks an epoch, it shall kill once at every seam call of that epoch's commit.
- [x] **NC-GYM-CARD-PROOF-154** — When `card-year attack barriers` attacks an epoch, it shall tear every `write_at` of that commit at 1 byte, at half its length rounded down and at one byte short of its length.
- [x] **NC-GYM-CARD-PROOF-155** — Where the scale is `release` or `long`, `card-year attack barriers` shall tear every header write at each length from 0 to 128 bytes.
- [x] **NC-GYM-CARD-PROOF-156** — Where the scale is `fast`, `card-year attack barriers` shall tear every header write at every eighth length from 0 to 128 bytes.
- [x] **NC-GYM-CARD-PROOF-157** — When `card-year attack barriers` attacks an epoch above 2, it shall attack it once in a life started from the epoch before and once in a life started from two epochs before.
- [x] **NC-GYM-CARD-PROOF-158** — When a kill of `card-year attack barriers` has landed and its checks passed, the suite shall kill the next life once during its restore, before a third life finishes the run.
- [x] **NC-GYM-CARD-PROOF-159** — When `card-year attack barriers` ends, the kills during restore shall have covered every seam call of a restore that finds two images.
- [x] **NC-GYM-CARD-PROOF-462** — After each kill of `card-year attack barriers`, the suite shall make every check that the kill-run parent makes after a kill.
- [x] **NC-GYM-CARD-PROOF-463** — If the number of kills that landed in `card-year attack barriers` differs from the number planned, then the suite shall fail.
- [x] **NC-GYM-CARD-PROOF-464** — When `card-year attack barriers` starts a killed life, it shall start it from a copy of a run directory that `card-year life --stop-at-epoch` left, or from one without a savepoint for the first epoch.
- [x] **NC-GYM-CARD-PROOF-160** — Where the scale is `fast`, `card-year attack barriers` shall attack epochs 1, 2 and 3, the first epoch with a statement and the last epoch of `short`.
- [x] **NC-GYM-CARD-PROOF-161** — Where the scale is `release` or `long`, `card-year attack barriers` shall attack every epoch of `short`.
- [x] **NC-GYM-CARD-PROOF-162** — Where the scale is `long`, `card-year attack barriers` shall attack every epoch of `golden` and `hostile`.
- [x] **NC-GYM-CARD-PROOF-163** — Where the scale is `long`, `card-year attack barriers` shall run every pair of a commit call and a restore call for one epoch committed in place.
- [x] **NC-GYM-CARD-PROOF-164** — When a run of `card-year attack barriers` finishes, the suite shall fail unless its digest and the offsets and `state_root` of its epoch lines equal those of an uninterrupted run.
- [x] **NC-GYM-CARD-PROOF-780** — At every scale, `card-year attack barriers` shall attack the first epoch of `hostile-short`, from the third in its barrier list on, that has dead letters in its own interval and committed dead letters two epochs before it.
- [x] **NC-GYM-CARD-PROOF-781** — If the epochs that `card-year attack barriers` attacked and the epochs its killed lives started from are not exactly those that PROOF-157, PROOF-160 to PROOF-162 and PROOF-780 ask for of the epochs of an uninterrupted run, then the suite shall fail.
- [x] **NC-GYM-CARD-PROOF-782** — If the calls killed in a commit that `card-year attack barriers` attacked are not, by name, order and synced sink, those of the table in `proof-design.md` §5.3 for the kind of that commit, consecutive `write_at` calls counted as one, then the suite shall fail.
- [x] **NC-GYM-CARD-PROOF-783** — If the writes killed whole in a creation commit or a rewrite after a restart do not cover every byte of an image file of the uninterrupted run exactly once, then `card-year attack barriers` shall fail.
- [x] **NC-GYM-CARD-PROOF-784** — If the file that a killed write of `card-year attack barriers` went to does not hold, over the range of that write, the uninterrupted run's bytes up to the planned cut and the bytes from before the write after it, then the suite shall count the kill as not landed.
- [x] **NC-GYM-CARD-PROOF-785** — When `card-year attack barriers` ends, it shall print how many of its torn writes left other bytes in the file than the whole write leaves.
- [x] **NC-GYM-CARD-PROOF-786** — If none of the tears of a write that `card-year attack barriers` attacked left other bytes in the file than the whole write leaves, then the suite shall fail.
- [x] **NC-GYM-CARD-PROOF-787** — Where the scale is `long`, if a pair of a commit call and a restore call that NC-GYM-CARD-PROOF-163 asks for was not run, then `card-year attack barriers` shall fail.
- [x] **NC-GYM-CARD-PROOF-830** — If a tear that NC-GYM-CARD-PROOF-154, 155 or 156 asks for, of a write that the kills of an attacked commit show, was not made, then `card-year attack barriers` shall fail.
- [x] **NC-GYM-CARD-PROOF-831** — When `start` commits an epoch over real files, its process shall have made, since the commit before, one successful `fdatasync` or `fsync` system call on the egress file and then one on the DLQ file, both before the last one on the image file of that epoch.
- [x] **NC-GYM-CARD-PROOF-832** — When a commit of `start` over real files creates an image file, its process shall make a successful `fsync` system call on the run directory after the last one on that image file.
- [x] **NC-GYM-CARD-PROOF-833** — When `start` begins over real files, its process shall make a successful `fsync` system call on the run directory before the first commit.

## 3. Topology, invariants, oracle, determinism

### Matrix

- [x] **NC-GYM-CARD-PROOF-165** — The full topology matrix shall run every combination of partition `3`, `2,1`, `1,2`, `1,1,1`, batch size 1, 7, 4096, ring capacity 1, 2, 1024 and ownership verification on and off, with the explicit ring capacity 1024 alone for the partition `3`: 60 cells per stream.
- [x] **NC-GYM-CARD-PROOF-166** — Where the scale is `fast`, `card-year attack matrix` shall run 21 cells per stream: the four partitions at the default batch size and ring capacity without verification, the partition `3` at those defaults with verification, and for each of the partitions `2,1` and `1,1,1` every combination of batch size 1 or 4096, ring capacity 1 or 1024 and verification on or off.
- [x] **NC-GYM-CARD-PROOF-167** — If `card-year attack matrix` ran other than 60 cells for a stream of the full matrix, or other than 21 for a stream of the `fast` one, then the suite shall fail.
- [x] **NC-GYM-CARD-PROOF-168** — When a matrix cell over `golden` or `hostile` completes, `card-year attack matrix` shall fail unless its egress, DLQ, export and digest equal the committed goldens.
- [x] **NC-GYM-CARD-PROOF-169** — When a matrix cell over a stream without committed goldens completes, `card-year attack matrix` shall fail unless its outputs equal those of a separate run with the partition `3` and default settings, which does not count as a cell.
- [x] **NC-GYM-CARD-PROOF-170** — `card-year attack matrix` shall run over `golden`, `hostile` and `dense` at every scale.
- [x] **NC-GYM-CARD-PROOF-618** — `card-year attack matrix` shall also run over `hostile-payments` at every scale.
- [x] **NC-GYM-CARD-PROOF-171** — Where the scale is `release` or `long`, `card-year attack matrix` shall run the full matrix over `golden`, `hostile`, `dense` and `dense-hostile`.
- [x] **NC-GYM-CARD-PROOF-619** — Where the scale is `release` or `long`, `card-year attack matrix` shall also run the full matrix over `payments` and `hostile-payments`.
- [x] **NC-GYM-CARD-PROOF-172** — Where the scale is `long`, `card-year attack matrix` shall also run over the world parameter set `slice`.
- [x] **NC-GYM-CARD-PROOF-173** — When `card-year attack matrix` runs, it shall also run the partitions `3`, `2,1` and `1,1,1` as `card-year run` processes over real files and compare them with the same expected outputs.
- [x] **NC-GYM-CARD-PROOF-810** — When a pipeline is assembled, the card year shall note the partition, the batch size, the ring capacity and the ownership verification where it hands them to the engine's builder, and the reports of `start` and of a run in memory shall carry them.
- [x] **NC-GYM-CARD-PROOF-812** — When a matrix cell or a process of the matrix completes, `card-year attack matrix` shall fail unless the topology its run noted, for a process the one it printed, is the topology the case names.
- [x] **NC-GYM-CARD-PROOF-813** — When a matrix cell or a process of the matrix completes, `card-year attack matrix` shall fail unless its `epoch` lines equal, apart from the life number, those of a separate run in memory with the partition `3` and default settings.

### Invariants

- [x] **NC-GYM-CARD-PROOF-174** — When the invariant checker evaluates an image, it shall evaluate each of the invariants V1 to V13 of the rules leaf in the form they have for the rules version of the manifest, whether or not the stream is well formed.
- [x] **NC-GYM-CARD-PROOF-545** — When the invariant checker evaluates an image, at a clean barrier or not, it shall evaluate `NC-GYM-CARD-RULES-INV-029` (`AUTH.window_next >= AUTH.window_base` for every account) and report a violation under the name `INV-029`.
- [x] **NC-GYM-CARD-PROOF-175** — When the invariant checker evaluates an image at a clean barrier, it shall evaluate the invariants V14, V15 and V16 of the rules leaf.
- [x] **NC-GYM-CARD-PROOF-586** — Where the rules version of the manifest is 2, when the invariant checker evaluates an image, it shall evaluate the invariants V19 and V20 of the rules leaf.
- [x] **NC-GYM-CARD-PROOF-587** — Where the rules version of the manifest is 2, when the invariant checker evaluates an image at a clean barrier, it shall evaluate the invariant V21 of the rules leaf.
- [x] **NC-GYM-CARD-PROOF-588** — Where the rules version of the manifest is 2, when the invariant checker evaluates an image at a barrier that is not clean, it shall report V21 as skipped.
- [x] **NC-GYM-CARD-PROOF-589** — Where the rules version of the manifest is 2, when the invariant checker evaluates an image of a run directory, it shall evaluate the invariant V22 of the rules leaf against the accepted PAYMENT records that precede the CHECKPOINT of the image in the ingress, whether or not the barrier is clean.
- [x] **NC-GYM-CARD-PROOF-590** — The invariant checker shall take a PAYMENT as accepted exactly when it passes the host checks of `rules-design.md` §3.3 and the application checks of `rules-design.md` §3.4 for rules version 2 and stands before the first accepted END_OF_STREAM.
- [x] **NC-GYM-CARD-PROOF-660** — The invariant checker shall call no function of the modules `ops` and `settle`.
- [x] **NC-GYM-CARD-PROOF-661** — When an image and the DLQ of a run of rules version 2 are changed as if the last accepted PAYMENT of an account had been dead-lettered and never taken, a test shall require that the invariant checker reports V22.
- [x] **NC-GYM-CARD-PROOF-591** — Where the rules version of the manifest is 2, when `card-year check` is given an image outside a run directory, it shall report V21 and V22 as skipped.
- [x] **NC-GYM-CARD-PROOF-592** — Where the rules version of the manifest is 1, the output of the invariant checker shall name none of V19 to V23, neither as evaluated nor as skipped.
- [x] **NC-GYM-CARD-PROOF-643** — When one of the bytes 32, 38, 48 and 56 of a LEDGER slot, or 41, 44 and 48 of the slot of a cut statement, is set to 1 in an image of rules version 1 on which every invariant holds, and the image is checked without an earlier one, a test shall require that the invariant checker reports V13 and no other invariant.
- [x] **NC-GYM-CARD-PROOF-657** — Where the rules version of the manifest is 1, `card-year compare` and the invariant checker shall name each of the bytes 28 to 63 of a LEDGER slot and 41 to 63 of a STATEMENT slot as a reserved byte.
- [x] **NC-GYM-CARD-PROOF-658** — When byte 32 of a LEDGER slot is set to 1 in the newest image of a run of `golden` and the image is resealed, a test shall require of `card-year check` the line for a changed reserved byte that `proof-design.md` §8 gives.
- [x] **NC-GYM-CARD-PROOF-659** — When byte 32 of a LEDGER slot is set to 1 in the newest image of a run of `golden` and the image is resealed, a test shall require of `card-year compare` the lines for a changed reserved byte that `proof-design.md` §9.2 gives.
- [x] **NC-GYM-CARD-PROOF-644** — Where the rules version of the manifest is 2, when the invariant checker evaluates V18 between two images, it shall also evaluate V23 of the rules leaf between them.
- [x] **NC-GYM-CARD-PROOF-645** — When `LEDGER.past_due` is changed from 1 to 0 in the later of two images of one run of rules version 2 with equal `LEDGER.cycles_closed` on which every invariant holds, a test shall require that the invariant checker reports V23.
- [x] **NC-GYM-CARD-PROOF-176** — When the invariant checker evaluates an image at a barrier that is not clean, it shall report V14, V15 and V16 as skipped.
- [x] **NC-GYM-CARD-PROOF-177** — The invariant checker shall take a barrier as clean when every record between its CHECKPOINT and the last TICK before it that passes host validation, is stamped within `START_NS ..= END_NS` and is stamped later than every earlier such TICK has the `status_flag` of a TICK, a CHECKPOINT or an END_OF_STREAM.
- [x] **NC-GYM-CARD-PROOF-178** — When no TICK before a CHECKPOINT passes host validation with a timestamp within `START_NS ..= END_NS`, the invariant checker shall take that barrier as clean only when every record before the CHECKPOINT has the `status_flag` of a TICK, a CHECKPOINT or an END_OF_STREAM.
- [x] **NC-GYM-CARD-PROOF-179** — The invariant checker shall call no function of `nc-gym-card-oracle`.
- [x] **NC-GYM-CARD-PROOF-180** — When the invariant checker has evaluated a run, it shall print the number of barriers it took as clean and the number it did not, counted over the CHECKPOINTs of the whole ingress that host validation accepts.
- [x] **NC-GYM-CARD-PROOF-181** — If a CHECKPOINT of a well-formed stream that host validation accepts, wherever it lies in the ingress, is not a clean barrier, then the invariant checker shall report a failure.
- [x] **NC-GYM-CARD-PROOF-182** — When `card-year check` is given an image outside a run directory, it shall report V14, V15, V16 and V17 as skipped.
- [x] **NC-GYM-CARD-PROOF-183** — Where `--previous IMAGE` is given, `card-year check` shall evaluate V18 between that image and the checked one, also when an image of an epoch between the two is kept.
- [x] **NC-GYM-CARD-PROOF-465** — If the epoch id of the image given by `--previous` is not below that of the checked image, then `card-year check` shall exit 64.
- [x] **NC-GYM-CARD-PROOF-184** — When the invariant checker evaluates an image of a run directory, it shall evaluate V17 against the egress file up to the image's egress offset, whether or not the stream is well formed.
- [x] **NC-GYM-CARD-PROOF-185** — Where an image of an earlier epoch is kept in `images/` or held by the other savepoint file, the invariant checker shall evaluate V18 between the checked image and the latest of them, also when `--previous` gives an older one.
- [x] **NC-GYM-CARD-PROOF-186** — Where the stream is well formed, the invariant checker shall report a violation when `recon_breaks` is not 0, when `ticks_ignored` is not 0, or when an approval has a flag set.
- [x] **NC-GYM-CARD-PROOF-187** — When the invariant checker reports a violation, the report shall name the invariant, the epoch, the slot and the field on the left of the invariant's formula, the expected value and the found value.
- [x] **NC-GYM-CARD-PROOF-559** — When the invariant checker reports a violation of V17 at an approval, the report shall name the approval's slot id as the slot and `approval_slot` as the field.
- [x] **NC-GYM-CARD-PROOF-188** — If the invariant checker could not evaluate an invariant that the rules leaf defines for the rules version of the manifest, then its output shall name that invariant as skipped.
- [x] **NC-GYM-CARD-PROOF-558** — Where the stream is not well formed, the output of the invariant checker shall name the checks `recon_breaks`, `ticks_ignored` and `approval_flags` as skipped.
- [x] **NC-GYM-CARD-PROOF-466** — When `card-year check` finds no violated invariant and no other check of it fails, it shall exit 0, also when it reports invariants as skipped.
- [x] **NC-GYM-CARD-PROOF-189** — When `card-year check` finds a violated invariant, it shall exit 1.
- [x] **NC-GYM-CARD-PROOF-720** — When `card-year check` is given a run directory in which `sp.a` or `sp.b` exists and is not a valid savepoint image, it shall print to stdout, for each such file, one line with the file and the reason why it is not valid, also when neither file is valid.
- [x] **NC-GYM-CARD-PROOF-721** — If the epoch id of the newest valid savepoint image of the run directory given to `card-year check` is below the greatest epoch id of the `epoch` lines in `epochs.tsv`, then `card-year check` shall judge that image, print its judgement, name both epoch ids in a failed check and exit 1.
- [x] **NC-GYM-CARD-PROOF-722** — Where the epoch id of the newest valid savepoint image of the run directory given to `card-year check` is not below the greatest epoch id of the `epoch` lines in `epochs.tsv`, or `epochs.tsv` has no `epoch` line, a savepoint file that is not a valid image shall not change the exit code of `card-year check`.
- [x] **NC-GYM-CARD-PROOF-723** — If no CHECKPOINT of the ingress that host validation accepts has both the position `ingress_record_offset − 1` and the `sequence_id` that the header of the image judged in a run directory gives, then `card-year check` shall name the image's offset and epoch id in a failed check and exit 1.
- [x] **NC-GYM-CARD-PROOF-190** — Where `--check-invariants` is given, when a commit closes and no kill is planned at its closing call, `card-year run` shall evaluate the invariants on the image read back from disk.
- [x] **NC-GYM-CARD-PROOF-191** — Where `--check-invariants` is given, when a restore ends at an epoch that has no `epoch` line in `epochs.tsv`, `card-year run` shall evaluate the invariants on the restored image.
- [x] **NC-GYM-CARD-PROOF-192** — Where `--check-invariants` is given, if an invariant is violated, then `card-year run` shall continue to the end of the stream.
- [x] **NC-GYM-CARD-PROOF-193** — Where `--check-invariants` is given, if an invariant was violated, then `card-year run` shall exit 1 and name the first violating epoch.
- [x] **NC-GYM-CARD-PROOF-194** — Where `--check-invariants` is given, `card-year run` shall print the line `checked`, with the number of epochs whose image was checked, the length `E` of the barrier list and, when the first is smaller, the words `incomplete, exit 2`.
- [x] **NC-GYM-CARD-PROOF-702** — Where `--check-invariants` is given, if an invariant was evaluated at fewer epochs than the line `checked` counts, then `card-year run` shall print directly after that line the line `skipped`, which names each such invariant and the number of epochs at which it was evaluated.
- [x] **NC-GYM-CARD-PROOF-754** — Where `--check-invariants` is given, if the earlier image that `card-year run` takes from the run directory for its first check has a slot count or a profile other than the one derived from the manifest, or a `run_tag` in its WORLD slot that is neither 0 nor the `RUN_TAG` of the manifest, then `card-year run` shall evaluate no invariant against that image and exit 65 with the code name `CARD-E-IMAGE-FOREIGN`.
- [x] **NC-GYM-CARD-PROOF-195** — Where `--check-invariants` is given, if no check failed and fewer than `E` epochs were checked, then `card-year run` shall exit 2.
- [x] **NC-GYM-CARD-PROOF-196** — Where `--check-invariants` is given to a kill run, `card-year run` shall count as checked every epoch that any of its lives reported as checked, and as evaluated at an epoch every invariant that any of its lives evaluated there.
- [x] **NC-GYM-CARD-PROOF-554** — Where `--check-invariants` is given to a kill run, each life shall report on stderr, in lines that the kill-run parent parses, the epochs whose invariants it checked and, for each of them, the invariants it skipped.
- [x] **NC-GYM-CARD-PROOF-197** — When `card-year attack invariants` runs, it shall evaluate the invariants at every barrier of `golden` and `hostile`.
- [x] **NC-GYM-CARD-PROOF-198** — Where the scale is `release` or `long`, `card-year attack invariants` shall evaluate the invariants at every barrier of `dense` and of every fixture `hostile-<kind>`.
- [x] **NC-GYM-CARD-PROOF-595** — When `card-year attack invariants` runs, it shall evaluate the invariants at every barrier of `payments` and `hostile-payments`.
- [x] **NC-GYM-CARD-PROOF-596** — Where the scale is `release` or `long`, `card-year attack invariants` shall evaluate the invariants at every barrier of every fixture `hostile-payments-<kind>`.
- [x] **NC-GYM-CARD-PROOF-199** — Where the scale is `long`, `card-year attack invariants` shall evaluate the invariants at every barrier of the world parameter set `slice`.
- [x] **NC-GYM-CARD-PROOF-200** — When `card-year attack invariants` runs, it shall evaluate the invariants at every barrier of one kill run over `hostile-short`.
- [x] **NC-GYM-CARD-PROOF-201** — For each of the invariants V1 to V23 and `INV-029`, a test shall change one field the invariant reads in images on which it holds, and require the invariant checker to report that invariant.
- [x] **NC-GYM-CARD-PROOF-202** — When the stored response of a declined approval is changed from `DECLINED_FUNDS` to `DECLINED_NOT_OPEN` in an image, a test shall require that the invariant checker reports no violation.
- [x] **NC-GYM-CARD-PROOF-203** — When the stored response of a declined approval is changed from `DECLINED_FUNDS` to `DECLINED_NOT_OPEN` in an image, a test shall require that `card-year compare` reports that approval's slot.
- [x] **NC-GYM-CARD-PROOF-593** — When an image of the payment case P6 of `proof-design.md` §9.3 at the barrier of 2028-02-02 is changed so that the payment of 2,500 cents stands in `LEDGER.cycle_payments` and no longer in `payments` and `new_balance` of the statement cut there, a test shall require that the invariant checker reports no violation.
- [x] **NC-GYM-CARD-PROOF-594** — When an image of the payment case P6 of `proof-design.md` §9.3 at the barrier of 2028-02-02 is changed so that the payment of 2,500 cents stands in `LEDGER.cycle_payments` and no longer in `payments` and `new_balance` of the statement cut there, a test shall require that the comparison with the oracle reports a difference in a slot.

### Interface of the oracle

- [x] **NC-GYM-CARD-PROOF-204** — The package `nc-gym-card-oracle` shall depend on no crate of the nanocrick workspace.
- [x] **NC-GYM-CARD-PROOF-205** — The package `nc-gym-card-oracle` shall include no source file of `nc-gym-card`.
- [x] **NC-GYM-CARD-PROOF-206** — When `Model::new` of `nc-gym-card-oracle` is given accepted values of `A`, `START_DAY`, `DAYS`, `N`, `I`, `R` and `RUN_TAG`, it shall return, with the types of `proof-design.md` §9.1, a model of the state before the first record.
- [x] **NC-GYM-CARD-PROOF-207** — If `Model::new` of `nc-gym-card-oracle` is given a parameter the rules leaf does not accept, then it shall return an error that names the parameter.
- [x] **NC-GYM-CARD-PROOF-597** — If `Model::new` of `nc-gym-card-oracle` is given a rules version other than 1 and 2, then it shall return an error that names `rules_version`.
- [x] **NC-GYM-CARD-PROOF-208** — When `Model::push` of `nc-gym-card-oracle` is given a 128-byte record, it shall return whether the record is written to egress.
- [x] **NC-GYM-CARD-PROOF-209** — When `Model::push` of `nc-gym-card-oracle` is given a record that is dead-lettered, it shall return the dead-letter reason and the operator index.
- [x] **NC-GYM-CARD-PROOF-210** — When `Model::push` of `nc-gym-card-oracle` is given a CHECKPOINT record, it shall return whether the CHECKPOINT was accepted.
- [x] **NC-GYM-CARD-PROOF-211** — When `Model::push` of `nc-gym-card-oracle` is given an accepted TICK, an accepted END_OF_STREAM, a dropped leg or an accepted PAYMENT, it shall return an outcome with no egress, no dead letter and no accepted CHECKPOINT.
- [x] **NC-GYM-CARD-PROOF-212** — When `Model::push` of `nc-gym-card-oracle` is called after an accepted END_OF_STREAM, it shall leave the bytes of `Model::slots` unchanged.
- [x] **NC-GYM-CARD-PROOF-467** — When `Model::push` of `nc-gym-card-oracle` is called after an accepted END_OF_STREAM, it shall return an outcome with no egress, no dead letter and no accepted CHECKPOINT.
- [x] **NC-GYM-CARD-PROOF-468** — When `Model::slot_count` of `nc-gym-card-oracle` is called, it shall return the `slot_count` the rules leaf derives from the model's parameters.
- [x] **NC-GYM-CARD-PROOF-213** — When `Model::slots` of `nc-gym-card-oracle` is called, it shall return `slot_count × 64` bytes that hold the slot region as of the last record pushed.
- [x] **NC-GYM-CARD-PROOF-598** — When `Model::last_statement` of `nc-gym-card-oracle` is called with an account that has at least one cut statement as of the last record pushed, it shall return the cycle index, the closing day, the due day, the new balance and the minimum payment of the statement cut last.
- [x] **NC-GYM-CARD-PROOF-599** — If `Model::last_statement` of `nc-gym-card-oracle` is called with an account that has no cut statement or with a number that is not below `A`, then it shall return `None`.
- [x] **NC-GYM-CARD-PROOF-600** — When `Model::last_statement` of `nc-gym-card-oracle` is called on a model with rules version 1, it shall return the minimum payment 0 for every statement it returns.
- [x] **NC-GYM-CARD-PROOF-601** — When `Model::last_statement` of `nc-gym-card-oracle` is called, it shall change neither the slots nor any later outcome of the model.
- [x] **NC-GYM-CARD-PROOF-602** — `card-year compare` shall not call `Model::last_statement`.
- [x] **NC-GYM-CARD-PROOF-214** — The function `record_crc` of `nc-gym-card-oracle` shall return the CRC the rules leaf defines for a 128-byte record.
- [x] **NC-GYM-CARD-PROOF-215** — When two models of `nc-gym-card-oracle` that differ only in `RUN_TAG` are given the same records, they shall return the same outcomes.

### Comparison with the oracle

- [x] **NC-GYM-CARD-PROOF-216** — When `card-year compare` runs, it shall take the model's parameters, the rules version among them, from the manifest and the run tag from the stream identity.
- [x] **NC-GYM-CARD-PROOF-217** — When `card-year compare` runs, it shall build the expected egress and DLQ files from the complete records of the ingress and the oracle's outcomes, using the oracle's CRC function.
- [x] **NC-GYM-CARD-PROOF-469** — When the length of the ingress is not a multiple of 128, the comparison with the oracle, called by a suite on a raw run, shall push only the complete records into the oracle.
- [x] **NC-GYM-CARD-PROOF-470** — When the length of the ingress is not a multiple of 128, the comparison with the oracle, called by a suite on a raw run, shall print the number of bytes after the last complete record.
- [x] **NC-GYM-CARD-PROOF-471** — If `epochs.tsv` of the compared run has no `epoch` line for a requested epoch and `card-year compare` finds no difference, then it shall exit 2.
- [x] **NC-GYM-CARD-PROOF-561** — If `epochs.tsv` of the compared run has no `epoch` line for a requested epoch, then `card-year compare` shall name that epoch, whether or not it finds a difference.
- [x] **NC-GYM-CARD-PROOF-562** — If `epochs.tsv` of the compared run has no `epoch` line for a requested epoch, then `card-year compare` shall still compare the other requested epochs and the sink files.
- [x] **NC-GYM-CARD-PROOF-472** — Where `--epochs LIST` is given, `card-year compare` shall check the epochs whose epoch ids are in `LIST`, a list of decimal numbers separated by commas.
- [x] **NC-GYM-CARD-PROOF-473** — If the `LIST` of `--epochs` holds an epoch id that is not in the barrier list, then `card-year compare` shall exit 64, also when the barrier list is empty.
- [x] **NC-GYM-CARD-PROOF-218** — When `card-year compare` checks an epoch, it shall compare all `slot_count × 64` bytes of the image's slot region with `Model::slots`, reserved bytes included.
- [x] **NC-GYM-CARD-PROOF-219** — When `card-year compare` has checked the committed ones of the requested epochs of a run that committed the last epoch of the barrier list without a difference, it shall compare both sink files with the expected ones over their whole length.
- [x] **NC-GYM-CARD-PROOF-474** — When `card-year compare` has checked the committed ones of the requested epochs of a run that did not commit the last epoch of the barrier list without a difference, it shall compare each sink file with the expected one up to the offset in the `epoch` line of the greatest epoch id.
- [x] **NC-GYM-CARD-PROOF-560** — When `card-year compare` checks an epoch, it shall exit 1 unless the egress and DLQ offsets in every `epoch` line of that epoch equal the oracle's counts of egress records and dead letters at that barrier, and the ingress offset equals the position of the barrier record plus one.
- [x] **NC-GYM-CARD-PROOF-220** — Where `--epochs` is not given, `card-year compare` shall check the last entry of the barrier list.
- [x] **NC-GYM-CARD-PROOF-221** — Where `--epochs all` is given, `card-year compare` shall check every entry of the barrier list in ascending order.
- [x] **NC-GYM-CARD-PROOF-222** — When `card-year compare` needs the image of an epoch that has no file in `images/` and no valid image in `sp.a` or `sp.b`, it shall run the pipeline again over the same stream in the scratch directory `compare.tmp/` of the run directory to make the image.
- [x] **NC-GYM-CARD-PROOF-730** — While `card-year compare` runs, `compare.tmp/` shall hold at most two savepoint images at any time, whatever the number of epochs compared.
- [x] **NC-GYM-CARD-PROOF-731** — When `card-year compare` runs the pipeline again, it shall take from that run only the images of epochs that have no file in `images/` and no valid image in `sp.a` or `sp.b`.
- [x] **NC-GYM-CARD-PROOF-732** — If the run directory holds no valid image of the greatest epoch id in `epochs.tsv`, neither in `images/` nor in `sp.a` or `sp.b`, then `card-year compare` shall print a line that names that epoch and exit 1 after its comparison, also when the comparison finds no difference.
- [x] **NC-GYM-CARD-PROOF-733** — When `card-year compare` starts on a run directory that holds a `compare.tmp/` with nothing in it but what `NC-GYM-CARD-PROOF-983` allows there, it shall remove it before it compares.
- [x] **NC-GYM-CARD-PROOF-997** — If `compare.tmp` holds or is anything that `NC-GYM-CARD-PROOF-983` does not allow, then `card-year compare` shall exit 65 with the code name `CARD-E-FOREIGN-FILE`, name what it found and leave every file unchanged.
- [x] **NC-GYM-CARD-PROOF-734** — When `card-year compare` ends without being killed, the run directory shall hold no `compare.tmp/`.
- [x] **NC-GYM-CARD-PROOF-475** — When `card-year compare` looks for the image of an epoch, it shall take the file in `images/` before `sp.a` and `sp.b`.
- [x] **NC-GYM-CARD-PROOF-476** — If a file in `images/` for a requested epoch is not a valid image or has another epoch id in its header, then `card-year compare` shall exit 1 and name the file.
- [x] **NC-GYM-CARD-PROOF-223** — If the `state_root` of an image that `card-year compare` checked differs from any `epoch` line of the compared run for that epoch in `epochs.tsv`, then `card-year compare` shall exit 1.
- [x] **NC-GYM-CARD-PROOF-735** — If the first 128 bytes of an image that `card-year compare` checked differ from the `header` field of any `epoch` line of the compared run for that epoch, then `card-year compare` shall exit 1 and name the epoch and the first differing header field.
- [x] **NC-GYM-CARD-PROOF-739** — If an ingress, egress or dead-letter offset in the header of an image that `card-year compare` checked differs from the oracle's count at that barrier, then `card-year compare` shall exit 1 and name the epoch, the offset and both values.
- [x] **NC-GYM-CARD-PROOF-736** — If the `barrier_timestamp_ns` in the header of an image that `card-year compare` checked differs from the `timestamp_ns` of that epoch's CHECKPOINT record, then `card-year compare` shall exit 1 and name the epoch and both values.
- [x] **NC-GYM-CARD-PROOF-564** — If two `epoch` lines of the compared run for one epoch id differ in any field but the life number and the mark `closed` or `restored`, then `card-year compare` shall exit 1.
- [x] **NC-GYM-CARD-PROOF-224** — When `card-year compare` finds a difference, it shall exit 1, also when a requested epoch was not committed.
- [x] **NC-GYM-CARD-PROOF-563** — Where `--epochs` is not given or is `last` or `all`, if the barrier list of the compared run is empty, then `card-year compare` shall exit 2.
- [x] **NC-GYM-CARD-PROOF-225** — When `card-year compare` has found a difference, it shall check no later epoch.
- [x] **NC-GYM-CARD-PROOF-737** — `card-year compare` shall list an epoch as compared only if it compared the slots of that epoch's image with the oracle's.
- [x] **NC-GYM-CARD-PROOF-226** — When `card-year compare` finds a difference in a slot, it shall print the epoch, the id and kind of the differing slot with the lowest id, the first differing field with its byte range, and both values.
- [x] **NC-GYM-CARD-PROOF-565** — When the first differing byte of the slot that `card-year compare` reports is a reserved byte, the report shall name that byte alone in place of a field.
- [x] **NC-GYM-CARD-PROOF-227** — When `card-year compare` finds a difference in a slot, it shall print the number of slots that differ at that epoch.
- [x] **NC-GYM-CARD-PROOF-228** — When `card-year compare` finds a difference in a slot, it shall print, in ingress order, the last ingress records before that epoch's CHECKPOINT that are addressed to that slot, at most eight.
- [x] **NC-GYM-CARD-PROOF-566** — `card-year compare` shall take an ingress record as addressed to the slot its `domain_id` names, a dead-lettered record included, except a control record whose `domain_id` is 0, which counts as addressed to no slot.
- [x] **NC-GYM-CARD-PROOF-229** — When `card-year compare` finds a difference in a sink, it shall print the index of the first differing record, both records decoded, and the ingress index the oracle derived the record from.
- [x] **NC-GYM-CARD-PROOF-230** — When a test changes one byte of a slot in an image of `images/` and reseals the image, `card-year compare` shall report that slot as the first difference.
- [x] **NC-GYM-CARD-PROOF-477** — When a test changes one byte of an egress record or of a DLQ record of a finished run, `card-year compare` shall report that record as the first difference.
- [x] **NC-GYM-CARD-PROOF-231** — When `card-year attack oracle` runs, it shall compare every barrier of `short`, `hostile-short`, `golden`, `hostile` and `dense`.
- [x] **NC-GYM-CARD-PROOF-232** — Where the scale is `release` or `long`, `card-year attack oracle` shall compare every barrier of every fixture `hostile-<kind>`.
- [x] **NC-GYM-CARD-PROOF-233** — Where the scale is `release` or `long`, `card-year attack oracle` shall compare every barrier of `dense-hostile`.
- [x] **NC-GYM-CARD-PROOF-234** — Where the scale is `release`, `card-year attack oracle` shall compare the last barrier of the world parameter set `slice`.
- [x] **NC-GYM-CARD-PROOF-235** — Where the scale is `long`, `card-year attack oracle` shall compare every barrier of the world parameter set `slice`.
- [x] **NC-GYM-CARD-PROOF-603** — When `card-year attack oracle` runs, it shall compare every barrier of `payments` and `hostile-payments`.
- [x] **NC-GYM-CARD-PROOF-604** — Where the scale is `release` or `long`, `card-year attack oracle` shall compare every barrier of every fixture `hostile-payments-<kind>`.
- [x] **NC-GYM-CARD-PROOF-606** — Where the scale is `long`, `card-year attack oracle` shall compare every barrier of ten further streams made with the parameters of `payments` and other seeds.
- [x] **NC-GYM-CARD-PROOF-607** — When `card-year attack oracle` runs, it shall run every payment case and every rejected case of `proof-design.md` §9.3 through `card-year run` and through the oracle and require equal sinks and, at every barrier, equal slots.
- [x] **NC-GYM-CARD-PROOF-608** — When `card-year attack oracle` runs a payment case, it shall require of the pipeline and of the oracle, each by itself, the field values and the numbers of egress records and dead letters that `proof-design.md` §9.3 states for the case.
- [x] **NC-GYM-CARD-PROOF-609** — When `card-year attack oracle` runs a rejected case of `proof-design.md` §9.3, it shall require one dead letter with reason 11 and operator index 0.
- [x] **NC-GYM-CARD-PROOF-610** — When `card-year attack oracle` runs a rejected case of `proof-design.md` §9.3, it shall require at every barrier the slots of the same stream without the rejected record, except `WORLD.run_tag`.
- [x] **NC-GYM-CARD-PROOF-611** — When `card-year attack oracle` runs a payment case, it shall also run its stream with `card-year life --stop-at-epoch 25`, whose epoch is the CHECKPOINT of 2028-01-25T00:00Z, and then with `card-year run`, and require the sinks and the final slots of the uninterrupted run.
- [x] **NC-GYM-CARD-PROOF-662** — When `card-year attack oracle` runs a payment case, it shall require that the invariant checker reports no violation at any barrier of the run.
- [x] **NC-GYM-CARD-PROOF-612** — When `card-year attack oracle` runs, it shall run the stream `calendar` of `proof-design.md` §9.3 through `card-year run` and through the oracle and require equal sinks and, at every barrier, equal slots.
- [x] **NC-GYM-CARD-PROOF-613** — When `card-year attack oracle` has run the stream `calendar`, it shall require of the pipeline's tables and of the oracle's, each by themselves, that each account that pays its minimum in the last window of every due day, whole or in two parts, has no past-due mark on a statement or in its LEDGER slot at any barrier.
- [x] **NC-GYM-CARD-PROOF-614** — When `card-year attack oracle` has run the stream `calendar`, it shall require of the pipeline's tables and of the oracle's, each by themselves, that each account that pays its minimum in the first window after every due day, and each that pays one cent less than its minimum in the last window of every due day, was marked past due for each of its statements whose due day lies in the range: 4 for a cycle day of 1 to 5, and 3 for one of 6 to 28.
- [x] **NC-GYM-CARD-PROOF-615** — When `card-year attack oracle` runs the stream `calendar`, it shall take the due days at which its payments are placed from a table of month lengths in the attack, and not from the oracle or the code of the pipeline.
- [x] **NC-GYM-CARD-PROOF-616** — When `card-year attack oracle` runs, it shall run the records of `golden` and those of the payment case P0, each at the rules versions 1 and 2, through `card-year run` and require equal egress, equal dead letters and equal slots but for `WORLD.run_tag`, `STATEMENT.flags`, `STATEMENT.minimum_due` and `LEDGER.past_due`.
- [x] **NC-GYM-CARD-PROOF-649** — When `card-year attack oracle` runs, it shall push the records of `golden` and those of the payment case P0 each through two models of the oracle that differ in `rules_version` alone and require equal outcomes and equal slots but for `STATEMENT.flags`, `STATEMENT.minimum_due` and `LEDGER.past_due`.
- [x] **NC-GYM-CARD-PROOF-650** — When `card-year attack oracle` has run the payment cases P1 and P2 of `proof-design.md` §9.3, it shall require equal sinks and, at every barrier from 2028-01-26 on, equal slots but for `WORLD.run_tag`, `LEDGER.past_due` and `STATEMENT.flags`.
- [x] **NC-GYM-CARD-PROOF-236** — Where the scale is `long`, `card-year attack oracle` shall compare every barrier of ten further streams made with the parameters of `golden` and other seeds.
- [x] **NC-GYM-CARD-PROOF-925** — Where the scale is `long`, `card-year attack oracle` shall compare every barrier of three streams of rules version 2 made with the parameters of `year`: one with the set's own seed and two with seeds that differ from it and from each other.
- [x] **NC-GYM-CARD-PROOF-926** — When `card-year attack oracle` compares every barrier of a stream made with the parameters of `year` or `slice`, it shall also compare with the oracle's, and fail the case where they differ, both sinks over their whole length and, at each barrier, the ingress, egress and dead-letter offsets and the `barrier_timestamp_ns` in the image's header.
- [x] **NC-GYM-CARD-PROOF-927** — Where the scale is `release` or `long`, `card-year attack oracle` shall compare every barrier of three further streams of rules version 1 made with the parameters of `slice` and seeds that differ from the set's own and from each other.
- [x] **NC-GYM-CARD-PROOF-928** — Where the scale is `release`, `card-year attack oracle` shall compare every barrier of three further streams made with the parameters of `payments` and three of the ten seeds that it uses for `payments` at the scale `long`.
- [x] **NC-GYM-CARD-PROOF-929** — When a case of `card-year attack oracle` compares every barrier of a stream made with the parameters of `year` or `slice`, it shall run the pipeline over sinks and savepoint storage in memory and create in its scratch directory no file but `ingress.bin`, `ingress.manifest` and the temporary files of the generator.
- [x] **NC-GYM-CARD-PROOF-930** — While a case of `card-year attack oracle` compares every barrier of a stream made with the parameters of `year` or `slice`, it shall hold at any time at most one savepoint image, the one being compared included, besides the savepoint pair of the pipeline that is running.
- [x] **NC-GYM-CARD-PROOF-931** — When `card-year attack oracle` compares every barrier of a stream made with the parameters of `year` or `slice`, it shall take the images from a second run of the pipeline over that stream and fail the case, naming the epoch, if the first 128 bytes of an image differ from those that the run whose sinks it compares committed for that epoch.
- [x] **NC-GYM-CARD-PROOF-932** — If a case of `card-year attack oracle` that was to compare every barrier of a stream made with the parameters of `year` or `slice` found no difference and compared the slots of a number of savepoints other than 367 for `year` or 32 for `slice`, an epoch that no run committed being such a missing savepoint and no difference, then the suite shall fail the case and name both numbers, also where `--case` is given.
- [x] **NC-GYM-CARD-PROOF-933** — When `card-year attack oracle` ends, it shall print, for each case whose comparison of the pipeline with the oracle ended without an error, the number of savepoints whose slots it compared in a run that the case holds to the oracle.
- [x] **NC-GYM-CARD-PROOF-1045** — If only one of the two pipeline runs with which `card-year attack oracle` compares every barrier of a stream made with the parameters of `year` or `slice` committed an epoch and neither run ended with an error, then the suite shall fail the case and name the epoch and the run that committed it.
- [x] **NC-GYM-CARD-PROOF-1046** — If an image that `card-year attack oracle` takes from its second run of the pipeline over a stream made with the parameters of `year` or `slice` is no valid savepoint image, then the suite shall fail the case and name the epoch.
- [x] **NC-GYM-CARD-PROOF-1047** — When a case of `card-year attack oracle` holds two runs of the pipeline to the oracle, each over its own form of the stream, it shall print the number of savepoints compared of each run, as `2 x 61` where the numbers are equal and as `61 and 7` where they are not, and not their sum.
- [x] **NC-GYM-CARD-PROOF-1048** — The id of a case of `card-year attack oracle` over a stream made with the parameters of a set or fixture and another seed shall be the name of that set or fixture, `-seed-` and the seed in decimal.
- [x] **NC-GYM-CARD-PROOF-934** — When a test gives the function with which `card-year attack oracle` compares every barrier of a stream made with the parameters of `year` or `slice` a short stream and one of the defects in the table of `proof-design.md` §9.2, the function shall fail the case and name what the table states for that defect.
- [x] **NC-GYM-CARD-PROOF-738** — If a case of `card-year attack oracle` ends with an error, then the suite shall count it as a failed case, with the error in its report, and run the other cases.

### Determinism

- [x] **NC-GYM-CARD-PROOF-237** — When the generator runs twice with the same parameters, `card-year attack determinism` shall require byte-identical ingress and manifest files.
- [x] **NC-GYM-CARD-PROOF-238** — When the generator runs with two different seeds, `card-year attack determinism` shall require different ingress files.
- [x] **NC-GYM-CARD-PROOF-239** — When one stream is run in two processes and two directories, `card-year attack determinism` shall require equal digests and equal epoch lines apart from the life number, for `short` and `hostile-short`.
- [x] **NC-GYM-CARD-PROOF-617** — When one stream is run in two processes and two directories, `card-year attack determinism` shall require equal digests and equal epoch lines, apart from the life number, also for `payments`, at every scale.
- [x] **NC-GYM-CARD-PROOF-240** — Where the scale is `release` or `long`, `card-year attack determinism` shall require equal digests and equal epoch lines, apart from the life number, from two processes that run `golden`.
- [x] **NC-GYM-CARD-PROOF-241** — Where the scale is `long`, `card-year attack determinism` shall require equal digests and equal epoch lines, apart from the life number, from two processes that run the world parameter set `slice`.
- [x] **NC-GYM-CARD-PROOF-861** — When `hostile-short` is run with the partition `1,1,1` in two processes and two directories, `card-year attack determinism` shall require equal digests and equal epoch lines, apart from the life number, at every scale.
- [x] **NC-GYM-CARD-PROOF-478** — When `card-year attack determinism` runs, it shall require byte-identical kill lists from two runs of one kill schedule over `hostile-short`.
- [x] **NC-GYM-CARD-PROOF-242** — If a `.rs` file of `nc-gym-card` or `nc-gym-card-oracle` that is not exempt contains one of the identifiers `SystemTime`, `Instant`, `UNIX_EPOCH`, `HashMap`, `HashSet`, `RandomState`, `f32` or `f64` anywhere but in a line comment, strings and block comments included, or a floating-point literal outside comments and strings, then the source scan test shall fail.
- [x] **NC-GYM-CARD-PROOF-243** — The source scan test shall exempt the file of the module `measure` from the clock identifiers only.
- [x] **NC-GYM-CARD-PROOF-244** — The source scan test shall exempt no file from all identifiers but the one that holds the scanner.
- [x] **NC-GYM-CARD-PROOF-479** — If the source scan test did not read `src/main.rs`, every file of `src/proof/`, `src/world/` and the pipeline modules of `nc-gym-card`, and `src/lib.rs` of `nc-gym-card-oracle`, then it shall fail.
- [x] **NC-GYM-CARD-PROOF-556** — If the source scan test did not read the file that a `mod` declaration in a file it read names, then it shall fail.
- [x] **NC-GYM-CARD-PROOF-557** — When a `mod` declaration has an attribute `#[path = "…"]`, the source scan test shall take as the file it names that path resolved against the directory of the declaring file, `..` included.
- [x] **NC-GYM-CARD-PROOF-245** — If a `.rs` file of `nc-gym-card` other than `src/proof/probe.rs`, `tests/sync-calls.rs` and `tests/alloc.rs`, or a `.rs` file of `nc-gym-card-oracle`, contains the token `unsafe` outside comments and strings, in an attribute such as `#[unsafe(no_mangle)]` included, then the source scan test shall fail.
- [x] **NC-GYM-CARD-PROOF-246** — When the source scan test runs, it shall first require that every forbidden identifier, a floating-point literal and an `unsafe` block are found in a planted sample.

### Allocations

The *allocation test* is the test binary `tests/alloc.rs` of `nc-gym-card`, and its *cases* are the 28 of `proof-design.md` §11.4. An *allocation* is a request to Rust's global allocator for new memory, zeroed or not, or for a change of the size of a block. A *measured call* is one call of `apply_batch` of the operator in the place of `card.edge`, `card.network` or `card.issuer`, or of `on_tick` of the handler, in the pipeline that a case measures; the run through `assemble` that a case is compared with has none. A measured call of `apply_batch` that returns `m` has *handled* the first `m` records it was given, less, at chain index 1 and 2, those whose verdict was not `PASS` when the call began.

- [x] **NC-GYM-CARD-PROOF-955** — If the calling thread makes an allocation during a measured call, the first call of each operator and of the handler included, then the allocation test shall fail.
- [x] **NC-GYM-CARD-PROOF-1040** — When a case of the allocation test counts an allocation, the report shall name the stream, the topology, the operator or handler, the number of its allocations over the whole case, and the first of its calls that made one, by the ingress position of the first record handled in it or by the id of its TICK.
- [x] **NC-GYM-CARD-PROOF-956** — When the allocation test runs its cases, it shall run each of the streams `short`, `golden`, `hostile`, `payments`, `hostile-payments`, `calendar` and `ignored-ticks` from its first record to its last in the partitions `3` and `1,1,1`, each with ownership verification on and off, at the engine's default batch size and ring capacity, and fail if one of these 28 cases was not run.
- [x] **NC-GYM-CARD-PROOF-957** — For each defective subject D1 to D34 of the table in `proof-design.md` §11.4, a test shall run the harness of the allocation test over it and require exactly the findings the table names for it.
- [x] **NC-GYM-CARD-PROOF-1043** — When `cargo test --release -p nc-gym-card scale_release -- --ignored` runs, the allocation test shall run the defective subjects D1 to D34 in the release build and require the findings of `NC-GYM-CARD-PROOF-957`.
- [x] **NC-GYM-CARD-PROOF-958** — The 28 cases of the allocation test shall run, and be held to every requirement on them, under `cargo test -p nc-gym-card` and, in a release build, under `cargo test --release -p nc-gym-card scale_release -- --ignored`.
- [x] **NC-GYM-CARD-PROOF-959** — If the egress, the dead letters or the export of a case of the allocation test differ from those of a run of the same stream through `assemble` in the same topology, then the allocation test shall fail.
- [x] **NC-GYM-CARD-PROOF-1044** — If the egress, the dead letters or the export of a case of the allocation test over `golden` or `hostile` differ from the committed goldens, then the allocation test shall fail.
- [x] **NC-GYM-CARD-PROOF-960** — If, in a case of the allocation test, the number of records that the measured calls of an operator handled is not equal to the number of data records that the host and the operators before it let through, or the number of measured calls of the handler is not equal to the number of TICKs that were not dead-lettered, then the allocation test shall fail.
- [x] **NC-GYM-CARD-PROOF-961** — If the operators of a case of the allocation test did not run on as many threads as the partition has stages, then the allocation test shall fail.
- [x] **NC-GYM-CARD-PROOF-1041** — If an operator was given more than one record in a measured call of a case with ownership verification on, then the allocation test shall fail.
- [x] **NC-GYM-CARD-PROOF-1042** — If an operator was never given more than one record in a measured call of a case with ownership verification off, then the allocation test shall fail.
- [x] **NC-GYM-CARD-PROOF-962** — If a case of the allocation test has no TICK that the handler dealt with in one of the ways that the table of streams in `proof-design.md` §11.4 requires for its stream, then the allocation test shall fail.
- [x] **NC-GYM-CARD-PROOF-963** — When the allocation test begins a run of its cases, in a debug or a release build, it shall first require that its counter counts an allocation, a zeroed allocation and a change of size made on a thread while counting is switched on there, and none made while it is off or on another thread, and otherwise fail without running a case.
- [x] **NC-GYM-CARD-PROOF-964** — If a case of the allocation test ends with an error or a panic, then the allocation test shall count it as failed, report the reason and, after an error of the engine, the allocations counted before it, and run its other cases.

## 4. Fixtures and coverage floor

- [x] **NC-GYM-CARD-PROOF-247** — The fixture `golden` shall be the world parameter set `slice` with `accounts` 24, `burst_permille` 50 and every other parameter, `seed` included, as in the set.
- [x] **NC-GYM-CARD-PROOF-248** — The fixture `short` shall be the world parameter set `slice` with `accounts` 24, `end_date` 2028-01-08, `settlement_period_s` 14400, `approvals_per_account` 64, `burst_permille` 100, `cycle_day_min` 5, `cycle_day_max` 7 and every other parameter, `seed` included, as in the set.
- [x] **NC-GYM-CARD-PROOF-249** — The fixture `dense` shall be the world parameter set `slice` with 200 accounts, `approvals_per_account` 128, 3 days, `settlement_period_s` 86,400 and `burst_permille` 1,000, and every other parameter, `seed` included, as in the set.
- [x] **NC-GYM-CARD-PROOF-250** — The fixture `hostile` shall be the result of one `mutate` request over `golden` that names every mutation kind the world leaf offers for rules version 1 with the count 2, under mutation seed 1.
- [x] **NC-GYM-CARD-PROOF-251** — The fixture `hostile-short` shall be the result of one `mutate` request over `short` that names every mutation kind the world leaf offers for rules version 1 with the count 1, under mutation seed 1.
- [x] **NC-GYM-CARD-PROOF-252** — For each mutation kind the world leaf offers for rules version 1, the fixture `hostile-<kind>` shall be the result of a `mutate` request over `golden` with that kind alone and the count 3, under mutation seed 1.
- [x] **NC-GYM-CARD-PROOF-253** — The fixture `dense-hostile` shall be the result of a `mutate` request over `dense` with the mutation kind `corrupt_record` alone and the count 200, under mutation seed 1.
- [x] **NC-GYM-CARD-PROOF-756** — If the ingress hash of one of the fixtures `short`, `hostile-short`, `hostile`, `dense` and `dense-hostile`, or the SHA-256 over the 33 ingress hashes of the fixtures `hostile-<kind>` in the order of the mutation kinds of rules version 1, differs from the value a test of the card year holds as a literal, that test shall fail.
- [x] **NC-GYM-CARD-PROOF-757** — If the digest that `card-year run` prints for the world parameter set `slice`, or for the set `payments`, differs from the value a test of the card year holds as a literal, or `gym/card-year/README.md` does not hold both literals, that test shall fail.
- [x] **NC-GYM-CARD-PROOF-624** — The fixture `payments` shall be the world parameter set `payments` of the world leaf, with every parameter as in that set.
- [x] **NC-GYM-CARD-PROOF-625** — The fixture `hostile-payments` shall be the result of one `mutate` request over `payments` that names every mutation kind the world leaf offers for rules version 2 with the count 1, under mutation seed 1.
- [x] **NC-GYM-CARD-PROOF-626** — For each mutation kind the world leaf offers for rules version 2 and not for rules version 1, the fixture `hostile-payments-<kind>` shall be the result of a `mutate` request over `payments` with that kind alone and the count 3, under mutation seed 1.
- [x] **NC-GYM-CARD-PROOF-254** — The fixtures `golden` and `short` shall each have a `slot_count` above 1,024 that is not a multiple of 64.
- [x] **NC-GYM-CARD-PROOF-255** — The fixture `dense` shall have at least one window between two TICKs that holds more than 4,096 records.
- [x] **NC-GYM-CARD-PROOF-256** — When `short` has been run, the image of epoch 5 shall hold no cut statement and the image of epoch 6 at least one.
- [x] **NC-GYM-CARD-PROOF-257** — The fixtures `golden` and `short` shall each contain a record of every record kind the rules leaf defines for rules version 1.
- [x] **NC-GYM-CARD-PROOF-258** — When `golden` or `short` has been run, its export shall hold approvals with each of the response codes `APPROVED`, `DECLINED_FUNDS` and `UNLOGGED`.
- [x] **NC-GYM-CARD-PROOF-259** — When `golden` or `short` has been run, its export shall hold approvals in each of the states `OPEN`, `CLEARED` and `DECLINED`.
- [x] **NC-GYM-CARD-PROOF-260** — When `golden` or `short` has been run, its export shall hold at least one cut statement.
- [x] **NC-GYM-CARD-PROOF-261** — When `hostile` or `hostile-short` has been run, its DLQ shall hold records with each of the reasons 1 to 11.
- [x] **NC-GYM-CARD-PROOF-262** — When `hostile` or `hostile-short` has been run, its export shall hold approvals with each of the response codes `APPROVED`, `DECLINED_FUNDS`, `DECLINED_NOT_OPEN`, `DECLINED_NO_ROUTE` and `UNLOGGED`.
- [x] **NC-GYM-CARD-PROOF-263** — When `hostile` or `hostile-short` has been run, its export shall hold an approval flagged `NO_APPROVAL` and an approval flagged `OVER_CLEARED`.
- [x] **NC-GYM-CARD-PROOF-264** — When `hostile` or `hostile-short` has been run, its export shall hold a `recon_breaks` above 0.
- [x] **NC-GYM-CARD-PROOF-627** — The fixture `payments` shall contain a record of every record kind the rules leaf defines for rules version 2.
- [x] **NC-GYM-CARD-PROOF-628** — The fixture `payments` shall cover 2028-02-29 and end after the third cycle close of at least one account.
- [x] **NC-GYM-CARD-PROOF-629** — When `payments` has been run, among its due tests of statements with a `minimum_due` above 0, at least one shall have found credits equal to the minimum payment, at least one credits above 0 and below it, and at least one no credit.
- [x] **NC-GYM-CARD-PROOF-663** — When `payments` has been run, its export shall hold at least one statement with a `minimum_due` above 2,500 and at least one with a `minimum_due` equal to its `new_balance`, above 0 and below 2,500.
- [x] **NC-GYM-CARD-PROOF-630** — The fixture `payments` shall hold a PAYMENT credited by the step that closes the due day of a statement of the payment's own account with a `minimum_due` above 0 and a PAYMENT credited by the next step after such a step.
- [x] **NC-GYM-CARD-PROOF-631** — The fixture `payments` shall hold a PAYMENT credited by a step that cuts a statement of its account, where the statement of that account directly before the one cut has a `minimum_due` above 0, and a PAYMENT credited by the next step after such a step.
- [x] **NC-GYM-CARD-PROOF-632** — The fixture `payments` shall hold two PAYMENTs of one account in one window.
- [x] **NC-GYM-CARD-PROOF-633** — When `payments` has been run, at least one image of its barriers shall hold a negative `LEDGER.posted_balance`.
- [x] **NC-GYM-CARD-PROOF-634** — When `payments` has been run, its export shall hold a statement with `PAST_DUE` set and a LEDGER slot with `past_due` 1.
- [x] **NC-GYM-CARD-PROOF-635** — When `hostile-payments` has been run, its DLQ shall hold a PAYMENT with reason 11.
- [x] **NC-GYM-CARD-PROOF-636** — The fixture `hostile-payments` shall hold an accepted PAYMENT whose number is not above the highest one its account has taken before it.
- [x] **NC-GYM-CARD-PROOF-265** — The directories `gym/card-year/fixtures/golden/` and `gym/card-year/fixtures/hostile/` shall each hold the files `ingress.sha256`, `egress.sha256`, `dlq.sha256`, `export.sha256` and `digest`, each one value in lowercase hexadecimal and an LF.
- [x] **NC-GYM-CARD-PROOF-637** — The directory `gym/card-year/fixtures/golden/` shall also hold the texts `stdout.txt`, `statements.txt`, `check.txt` and `compare.txt`, which are what the program of the revision named in the file `texts-from.txt` beside them, one line of the 40 lowercase hexadecimal digits of a commit, one that knows rules version 1 alone, printed to stdout for a fresh `card-year run --fixture golden` and then for `card-year report statements`, `card-year check` and `card-year compare --epochs all` over its directory.
- [x] **NC-GYM-CARD-PROOF-266** — When the generated ingress of `golden` or `hostile` differs from its committed SHA-256, the golden test shall fail with a report of the ingress alone, without comparing the pipeline's outputs.
- [x] **NC-GYM-CARD-PROOF-860** — If a file of the committed goldens of `golden` or `hostile` is missing, then every case of `card-year attack matrix` over that fixture shall fail with a report that names the file.
- [x] **NC-GYM-CARD-PROOF-638** — When the text that a fresh `card-year run --fixture golden`, or `card-year report statements`, `card-year check` or `card-year compare --epochs all` over its directory, prints to stdout differs in any byte from the committed text of that command, the golden test shall fail.
- [x] **NC-GYM-CARD-PROOF-656** — No command shall write `stdout.txt`, `statements.txt`, `check.txt`, `compare.txt` or `texts-from.txt` in `gym/card-year/fixtures/golden/`.
- [x] **NC-GYM-CARD-PROOF-639** — No fixture of rules version 2 shall have committed goldens or committed texts.
- [x] **NC-GYM-CARD-PROOF-267** — When `card-year attack matrix --write-golden` runs, it shall write the goldens only if every cell of the matrix at the scale the command runs at, 21 cells per stream at `fast` and 60 at `release` and `long`, agrees with every other and the oracle agrees with the new outputs at every barrier.
- [x] **NC-GYM-CARD-PROOF-480** — If `card-year attack matrix --write-golden` does not write the goldens, then it shall exit 1 with the committed goldens unchanged.
- [x] **NC-GYM-CARD-PROOF-481** — When `card-year attack matrix --write-golden` runs, it shall compare no cell with the goldens committed before.
- [x] **NC-GYM-CARD-PROOF-814** — When `card-year attack matrix --write-golden` writes the goldens, it shall write and sync all files of all fixtures beside the committed ones before it renames the first, and if a write or a rename fails, it shall leave every committed golden as it was and exit 1.
- [x] **NC-GYM-CARD-PROOF-815** — If a cell or the oracle ends with an error during `card-year attack matrix --write-golden`, then the command shall write no golden and exit 1.
- [x] **NC-GYM-CARD-PROOF-268** — No command but `card-year attack matrix --write-golden` shall write the five files of committed goldens of a fixture.

## 5. Simulator sweeps and engine attacks

### Runner

- [x] **NC-GYM-CARD-PROOF-269** — `card-year attack sim` and `card-year attack power` shall build every pipeline with `assemble`.
- [x] **NC-GYM-CARD-PROOF-270** — When `card-year attack sim` and `card-year attack power` restart a run after a fault, they shall use another partition than the run before the fault.
- [x] **NC-GYM-CARD-PROOF-271** — When a run of `card-year attack sim` and `card-year attack power` finishes after a fault, the suite shall fail unless egress, DLQ and export equal those of a run without faults.
- [x] **NC-GYM-CARD-PROOF-272** — When a run of `card-year attack sim` restarts after a fault, the suite shall fail unless the source was positioned at the ingress offset of the predicted survivor.
- [x] **NC-GYM-CARD-PROOF-486** — `card-year attack sim` shall predict the survivor of a crash or a torn write by the rules for a `commit` kill of the kill schedule, from the operation log and the header bytes recorded in it, without reading an image.
- [x] **NC-GYM-CARD-PROOF-487** — If a run that `card-year attack sim` and `card-year attack power` restarted after a fault does not reach END_OF_STREAM where a refusal is not the required outcome, then the suite shall fail.
- [x] **NC-GYM-CARD-PROOF-488** — `card-year attack sim` shall use `/sim/sp` as the savepoint base.
- [x] **NC-GYM-CARD-PROOF-489** — If the run without faults of a sweep has an empty egress or no valid image, or its operation log holds no creation commit or no commit in place, then `card-year attack sim` shall fail.
- [x] **NC-GYM-CARD-PROOF-273** — If the operation log of a run of `card-year attack sim` shows a violation of the commit order, then the suite shall fail.
- [x] **NC-GYM-CARD-PROOF-274** — When a run of `card-year attack sim` and `card-year attack power` finishes after a fault, the suite shall fail if an invariant of the rules leaf is violated on the final image.
- [x] **NC-GYM-CARD-PROOF-275** — If a run of `card-year attack sim` and `card-year attack power` exceeds `nc_dst::scenario::HANG_LIMIT`, then the suite shall report it as a hang and fail.

### Crashes, tears, flips and stalls

- [x] **NC-GYM-CARD-PROOF-276** — `card-year attack sim` shall apply crashes, torn writes and bit flips to `short` at every scale.
- [x] **NC-GYM-CARD-PROOF-277** — Where the scale is `release` or `long`, `card-year attack sim` shall also apply crashes, torn writes and bit flips to `hostile-short`.
- [x] **NC-GYM-CARD-PROOF-278** — `card-year attack sim` shall stall the sinks of runs over `dense-hostile` in the partitions `3`, `2,1` and `1,1,1` at every scale.
- [x] **NC-GYM-CARD-PROOF-279** — Where the scale is `release` or `long`, `card-year attack sim` shall stall the sinks of runs over `dense-hostile` in the partition `1,2` as well.
- [x] **NC-GYM-CARD-PROOF-280** — Where the scale is `long`, `card-year attack sim` shall apply crashes, torn writes, bit flips and stalls to `hostile`.
- [x] **NC-GYM-CARD-PROOF-281** — Where the scale is `long`, `card-year attack sim` shall apply crashes, torn writes and bit flips to `golden`.
- [x] **NC-GYM-CARD-PROOF-282** — When `card-year attack sim` runs, it shall crash once after each storage operation of an uninterrupted run has taken effect, reads and opens included.
- [x] **NC-GYM-CARD-PROOF-283** — Where the scale is `release` or `long`, `card-year attack sim` shall crash once after each storage operation of the restore and of the first commit of a run restarted from epoch 1 and of one restarted from the middle epoch, `E / 2` rounded up.
- [x] **NC-GYM-CARD-PROOF-284** — When `card-year attack sim` runs, it shall tear every `write_at` of an uninterrupted run at 1 byte, at half its length rounded down and at one byte short of its length.
- [x] **NC-GYM-CARD-PROOF-285** — When `card-year attack sim` runs, it shall tear the header write of a creation commit and of two consecutive in-place commits.
- [x] **NC-GYM-CARD-PROOF-286** — Where the scale is `release` or `long`, `card-year attack sim` shall tear each attacked header write at every length from 0 to 128 bytes and at 4,095 bytes.
- [x] **NC-GYM-CARD-PROOF-287** — Where the scale is `fast`, `card-year attack sim` shall tear each attacked header write at every eighth length from 0 to 128 bytes and at 4,095 bytes.
- [x] **NC-GYM-CARD-PROOF-288** — When a bit is flipped in the older of two valid images, `card-year attack sim` shall require the restart to restore the newer image and to finish with the outputs of a run without faults.
- [x] **NC-GYM-CARD-PROOF-289** — When a bit is flipped in the newer of two valid images, `card-year attack sim` shall require the restart to restore the older image and to finish with the outputs of a run without faults.
- [x] **NC-GYM-CARD-PROOF-290** — When a bit is flipped in each of two valid images or in the only valid one, `card-year attack sim` shall require the restart to fail with `NC-E-SAVEPOINT-INVALID`.
- [x] **NC-GYM-CARD-PROOF-291** — When a restart fails because no image is valid, `card-year attack sim` shall require both sinks to be unchanged, where before the restart each of them holds at least one record.
- [x] **NC-GYM-CARD-PROOF-292** — When `card-year attack sim` runs, it shall flip bits in each of the six image regions header, header-page tail, slots, slot tail, Merkle leaves and trailer tail, for each of the rows older of two, newer of two, both of two and the only one.
- [x] **NC-GYM-CARD-PROOF-490** — `card-year attack sim` shall flip 1 seeded bit per region and row at scale `fast`, 4 at `release` and 16 at `long`.
- [x] **NC-GYM-CARD-PROOF-491** — `card-year attack sim` shall make every bit flip after the middle epoch, `E / 2` rounded up, and shall remove the older of the two images before it flips a bit in the only one.
- [x] **NC-GYM-CARD-PROOF-293** — When a bit is flipped in the older or the newer of two valid savepoint files of a real run directory, `card-year attack sim` shall require `card-year run` to exit 0 with the digest of a run without faults.
- [x] **NC-GYM-CARD-PROOF-492** — When a bit is flipped in both of two valid savepoint files of a real run directory, or in the only one, `card-year attack sim` shall require `card-year run` to exit 65 with `NC-E-SAVEPOINT-INVALID`.
- [x] **NC-GYM-CARD-PROOF-294** — When `card-year attack sim` stalls a sink, the stall shall begin at the `push` that carries the chosen record of that sink.
- [x] **NC-GYM-CARD-PROOF-295** — When `card-year attack sim` stalls sinks over a stream in a partition, it shall run each combination of the egress and the DLQ sink, 1, 64 and 100,000 ingress records, and the first, the middle and the last record of that sink, where the middle of `n` records is number `n / 2` rounded down, counted from 0.
- [x] **NC-GYM-CARD-PROOF-493** — When `card-year attack sim` stalls a sink, the pipeline shall have batch size 1 and ring capacity 1,024.
- [x] **NC-GYM-CARD-PROOF-296** — When a stalled run finishes, `card-year attack sim` shall fail unless its outputs equal those of a run without faults.
- [x] **NC-GYM-CARD-PROOF-297** — When `card-year attack sim` ends, it shall print for each stall whether `nc_dst::io::stall` ended it by its length, by the end of the input or because the source stopped moving.
- [x] **NC-GYM-CARD-PROOF-298** — If, for the egress sink or for the DLQ sink, the source handed out 64 or more records during no stall in a multi-stage partition, then `card-year attack sim` shall fail.
- [x] **NC-GYM-CARD-PROOF-777** — If, for one of the two sinks and one of the lengths of PROOF-295, the source handed out no record during any stall of that sink and length in a multi-stage partition, then `card-year attack sim` shall fail.
- [x] **NC-GYM-CARD-PROOF-299** — If the landed count of crashes, torn writes, torn headers, bit flips in any pair of region and row, or stalls of either sink in `card-year attack sim` is 0 or differs from the planned count, a tear of PROOF-847 being counted in neither, then the suite shall fail.
- [x] **NC-GYM-CARD-PROOF-771** — If the number of different cases that `card-year attack sim` ran over a stream for crashes, torn writes, torn headers, bit flips in a pair of region and row, or stalls of a sink differs from the number that the operation log of the run without faults and the scale give, then the suite shall fail.
- [x] **NC-GYM-CARD-PROOF-773** — If `card-year attack sim` did not flip bits in a real run directory for each of the four rows older of two, newer of two, both of two and the only one, where a flip counts only if the image file, read back from the directory, is one that the engine's validation rejects, then the suite shall fail.
- [x] **NC-GYM-CARD-PROOF-774** — When `card-year attack sim` tears a write after `k` bytes, it shall count the tear as landed only if the file then holds the first `k` bytes of the write and past them the bytes it held before the write, and differs both from the file after the whole write and from the file before the write.
- [x] **NC-GYM-CARD-PROOF-847** — When a write torn by `card-year attack sim` after `k` bytes leaves the file equal to that after the whole write or to that before the write, `card-year attack sim` shall judge the restart like any other and shall count and print the case as a fault of a kind of its own.
- [x] **NC-GYM-CARD-PROOF-848** — If fewer than an eighth of the torn writes, or fewer than a third of the torn headers, that `card-year attack sim` made landed as PROOF-774 defines it, then the suite shall fail.
- [x] **NC-GYM-CARD-PROOF-851** — If the operation log of a run without faults in `card-year attack sim` does not hold the complete commit of every epoch of the stream, then the suite shall fail.
- [x] **NC-GYM-CARD-PROOF-494** — `card-year attack sim` shall count a stall as landed when it has begun.
- [x] **NC-GYM-CARD-PROOF-300** — If `savepoint::validate_bytes` accepts an image in which `card-year attack sim` flipped a bit, then the suite shall fail.

### Engine attacks

- [x] **NC-GYM-CARD-PROOF-301** — `card-year attack engine` shall make its raw runs with `assemble` alone, without `start`, `check_images` or a check of `card-year run`, and those that need a process of their own with `card-year life --raw`.
- [x] **NC-GYM-CARD-PROOF-302** — `card-year attack engine` shall make its guarded runs with `card-year run`.
- [x] **NC-GYM-CARD-PROOF-303** — `card-year attack engine` shall take `short` as the base of its attacks, and `hostile-short` for those that damage the DLQ.
- [x] **NC-GYM-CARD-PROOF-495** — `card-year attack engine` shall write the manifest of every altered stream with `manifest_for_edited` and the record counts of the base.
- [x] **NC-GYM-CARD-PROOF-496** — When `card-year attack engine` requires `card-year run` to refuse with exit 65, it shall also require the code name of the refusal.
- [x] **NC-GYM-CARD-PROOF-304** — When a savepoint is resumed over an edited stream that differs from the first only in amounts, on both sides of the cursor, `card-year attack engine` shall require `card-year run` to exit 65 with `CARD-E-IMAGE-FOREIGN` and every file unchanged.
- [x] **NC-GYM-CARD-PROOF-305** — When a savepoint is resumed in a raw run over an edited stream that differs from the first only in amounts, on both sides of the cursor, `card-year attack engine` shall require success with the slots, egress and DLQ that the oracle, given the second manifest's run tag, predicts for the first stream's records before the cursor followed by the second's from the cursor on.
- [x] **NC-GYM-CARD-PROOF-497** — When a savepoint was resumed in a raw run over an edited stream that differs from the first only in amounts, `card-year attack engine` shall require outputs that differ from those of either stream alone.
- [x] **NC-GYM-CARD-PROOF-306** — When one bit of the committed part of egress or of the DLQ is flipped between two lives, `card-year attack engine` shall require `card-year run` to exit 0 with a digest that differs from the undamaged run's.
- [x] **NC-GYM-CARD-PROOF-307** — When the committed part of egress or of the DLQ is replaced by zeros of the same length between two lives, `card-year attack engine` shall require `card-year run` to exit 0 with a digest that differs from the undamaged run's.
- [x] **NC-GYM-CARD-PROOF-308** — When the committed part of egress or of the DLQ was damaged at the same length between two lives, `card-year attack engine` shall require `card-year compare` to name the first damaged record.
- [x] **NC-GYM-CARD-PROOF-498** — When the committed part of egress or of the DLQ was damaged at the same length between two lives, `card-year attack engine` shall require the raw run to return success with the damaged bytes still in the file.
- [x] **NC-GYM-CARD-PROOF-309** — When the `sequence_id` of a CHECKPOINT in the middle of a stream is raised to 2^63 and its CRC left stale, `card-year attack engine` shall require the raw run to dead-letter that CHECKPOINT with reason 4 and to commit the later ones.
- [x] **NC-GYM-CARD-PROOF-310** — When the `sequence_id` of a CHECKPOINT in the middle of a stream is raised to 2^63 and its CRC resealed or its CRC flag cleared, `card-year attack engine` shall require the raw run to return success with every later CHECKPOINT dead-lettered with reason 9.
- [x] **NC-GYM-CARD-PROOF-311** — When a raw run over a stream with an accepted CHECKPOINT of epoch 2^63 is started again, `card-year attack engine` shall require it to commit no further epoch.
- [x] **NC-GYM-CARD-PROOF-312** — When the `sequence_id` of a CHECKPOINT in the middle of a stream is raised to 2^63, with its CRC stale, resealed or its flag cleared, `card-year attack engine` shall require `card-year run` to exit 1 with a failed check on the last epoch or on the length of the barrier list.
- [x] **NC-GYM-CARD-PROOF-313** — When the `sequence_id` of the last CHECKPOINT of a stream is raised to 2^63, with its CRC stale, resealed or its flag cleared, `card-year attack engine` shall require `card-year run` to exit 1 with a failed check on the last epoch or on the length of the barrier list.
- [x] **NC-GYM-CARD-PROOF-499** — When the `sequence_id` of the last CHECKPOINT of a stream is raised to 2^63 and its CRC left stale, `card-year attack engine` shall require the raw run to return success with epoch `E - 1` of the base as its last epoch.
- [x] **NC-GYM-CARD-PROOF-500** — When the `sequence_id` of the last CHECKPOINT of a stream is raised to 2^63 and its CRC resealed or its CRC flag cleared, `card-year attack engine` shall require the raw run to return success with 2^63 as its last epoch.
- [x] **NC-GYM-CARD-PROOF-314** — When both savepoint images are deleted after a commit, `card-year attack engine` shall require `card-year run` to exit 65 with `CARD-E-IMAGES-LOST` and both sinks unchanged.
- [x] **NC-GYM-CARD-PROOF-315** — When both savepoint images are deleted after a commit, `card-year attack engine` shall require the raw run to start from record 0 and to finish with the outputs of an undisturbed run.
- [x] **NC-GYM-CARD-PROOF-316** — When both savepoint images are deleted and the ingress before the cursor is removed, `card-year attack engine` shall require `card-year run` to exit 65 with `CARD-E-IMAGES-LOST` and both sinks unchanged.
- [x] **NC-GYM-CARD-PROOF-317** — When both savepoint images are deleted and the ingress before the cursor is removed, `card-year attack engine` shall require the raw run to return success without the egress records committed before.
- [x] **NC-GYM-CARD-PROOF-318** — When the older or the newer of two valid savepoint images is deleted between two lives, `card-year attack engine` shall require `card-year run` to exit 0 with the digest of an undisturbed run and a `start` line with the epoch and offset of the image that remained.
- [x] **NC-GYM-CARD-PROOF-501** — When the older or the newer of two valid savepoint images is deleted between two lives, `card-year attack engine` shall require the raw run to resume at the ingress offset of the image that remained and to finish with the outputs of an undisturbed run.
- [x] **NC-GYM-CARD-PROOF-319** — When a savepoint is resumed over a stream generated with another `approvals_per_account`, `card-year attack engine` shall require `card-year run` to exit 65 with `CARD-E-IMAGE-FOREIGN` and every file unchanged.
- [x] **NC-GYM-CARD-PROOF-320** — When a savepoint is resumed over a stream generated with another `approvals_per_account`, `card-year attack engine` shall require the raw run to fail with `NC-E-SAVEPOINT-CONFIG`.
- [x] **NC-GYM-CARD-PROOF-321** — When egress or the DLQ is cut shorter than its committed length between two lives, `card-year attack engine` shall require `card-year run` to fail with `NC-E-SINK-SHORT` and to leave both sinks unchanged.
- [x] **NC-GYM-CARD-PROOF-502** — When egress or the DLQ is cut shorter than its committed length between two lives, `card-year attack engine` shall require the raw run to fail with `NC-E-SINK-SHORT` and to leave both sinks unchanged.
- [x] **NC-GYM-CARD-PROOF-322** — When the final CHECKPOINT is removed from a stream, `card-year attack engine` shall require `card-year run` to exit 65 with `CARD-E-STREAM-END`.
- [x] **NC-GYM-CARD-PROOF-323** — When the final CHECKPOINT is removed from a stream that has an approval after its last remaining CHECKPOINT, `card-year attack engine` shall require the raw run to return success with more egress records than the export's egress offset.
- [x] **NC-GYM-CARD-PROOF-324** — When the ingress is cut inside its last record, `card-year attack engine` shall require `card-year run` to exit 65 with `CARD-E-STREAM-END`.
- [x] **NC-GYM-CARD-PROOF-325** — When the ingress is cut inside its last record, `card-year attack engine` shall require the raw run to fail with `NC-E-INPUT-TRUNCATED`.
- [x] **NC-GYM-CARD-PROOF-326** — When `CRC_PRESENT` and the CRC of an authorization leg are cleared and its amount changed, `card-year attack engine` shall require the raw run to return success with the leg in the DLQ with reason 11.
- [x] **NC-GYM-CARD-PROOF-503** — When `CRC_PRESENT` and the CRC of an authorization leg are cleared and its amount changed, `card-year attack engine` shall require `card-year run` to exit 0 with the outputs of the raw run.
- [x] **NC-GYM-CARD-PROOF-327** — When `CRC_PRESENT` and the CRC of a TICK are cleared and its timestamp moved before the previous TICK's, `card-year attack engine` shall require the raw run to return success with `ticks_ignored` 1 in the export.
- [x] **NC-GYM-CARD-PROOF-504** — When `CRC_PRESENT` and the CRC of a TICK are cleared and its timestamp moved before the previous TICK's, `card-year attack engine` shall require `card-year run` to exit 0 with the outputs of the raw run.
- [x] **NC-GYM-CARD-PROOF-328** — When an END_OF_STREAM is inserted directly after a CHECKPOINT in the middle of a stream, `card-year attack engine` shall require the raw run to return success with `records_in` counting the records up to and including the inserted one.
- [x] **NC-GYM-CARD-PROOF-329** — When an END_OF_STREAM is inserted directly after a CHECKPOINT in the middle of a stream, `card-year attack engine` shall require `card-year run` to exit 1 with a failed `RecordsRead` check.
- [x] **NC-GYM-CARD-PROOF-330** — When a raw run is made over a stream with a CHECKPOINT raised to 2^63, with a cleared CRC flag, without its final CHECKPOINT, cut inside its last record or with an END_OF_STREAM in the middle, `card-year attack engine` shall require the oracle, given the complete records, to agree on every slot at every barrier and on every byte the ended run left in egress and DLQ.
- [x] **NC-GYM-CARD-PROOF-331** — When a raw process is paused after a commit, a second raw process resumes from that commit and is killed after a later commit with egress records between the two, and the first then runs to its end, `card-year attack engine` shall require the final egress of a third raw run to have the reference's length and other content.
- [x] **NC-GYM-CARD-PROOF-505** — When a raw process paused after a commit goes on while a second one has run on its directory, `card-year attack engine` shall require every raw process that ends to return success.
- [x] **NC-GYM-CARD-PROOF-506** — When `card-year attack engine` ends, it shall print the number of rounds of two raw processes started at once and the number that left outputs other than the reference's.
- [x] **NC-GYM-CARD-PROOF-752** — When two raw processes started at once have ended, `card-year attack engine` shall count the round whatever their exit codes are, and end the case with an error if neither process wrote a `life` line.
- [x] **NC-GYM-CARD-PROOF-332** — When a `card-year run` process is paused after a commit and a second one is started on its directory, `card-year attack engine` shall require the second to exit 75 with every file unchanged.
- [x] **NC-GYM-CARD-PROOF-333** — When a paused `card-year run` process goes on after a second one was refused, `card-year attack engine` shall require the first to finish with the reference digest.
- [x] **NC-GYM-CARD-PROOF-334** — When a life is paused after a commit and a second life is started on its directory, `card-year attack engine` shall require the second to exit 75 from the lock of `start`, with every file unchanged.
- [x] **NC-GYM-CARD-PROOF-751** — When a paused life goes on after a second one was refused, `card-year attack engine` shall require the first to exit 0 with the reference digest.
- [x] **NC-GYM-CARD-PROOF-335** — When two processes are started at once on one directory and one of them exits 75, `card-year attack engine` shall require the other to exit 0.
- [x] **NC-GYM-CARD-PROOF-336** — When a round of two processes started at once on one directory ends, `card-year attack engine` shall require the reference digest from a following `card-year run`.
- [x] **NC-GYM-CARD-PROOF-337** — When neither of two processes started at once on one directory exits 75, `card-year attack engine` shall count the round as not landed and run another in its place.
- [x] **NC-GYM-CARD-PROOF-750** — If one of two `card-year run` processes or two lives started at once on one directory ends other than with exit code 0 or 75, then `card-year attack engine` shall fail.
- [x] **NC-GYM-CARD-PROOF-507** — `card-year attack engine` shall land 20 rounds with two `card-year run` processes and 20 with two lives.
- [x] **NC-GYM-CARD-PROOF-508** — If `card-year attack engine` has started ten times the planned rounds of two processes without landing the planned number, then the suite shall fail.
- [x] **NC-GYM-CARD-PROOF-753** — If a case of `card-year attack engine` ends with an error, then the suite shall count it as a failed case, run the other cases, and make the command exit 1.
- [x] **NC-GYM-CARD-PROOF-827** — When a half of a case of `card-year attack engine` holds an assertion that reproduces an entry of `BREAKS.md`, the line of that half shall say `shows B-nnn` if every check of the half held and `does not show B-nnn` otherwise.
- [x] **NC-GYM-CARD-PROOF-338** — When `card-year attack engine` prints the result of two processes started at once, it shall contain the words `not replayable`.
- [x] **NC-GYM-CARD-PROOF-339** — When a stream whose first CHECKPOINT was moved to directly before its first TICK is resumed from the image of that commit, `card-year attack engine` shall require the raw run to resume from it.
- [x] **NC-GYM-CARD-PROOF-340** — When a stream whose first CHECKPOINT was moved to directly before its first TICK is resumed from the image of that commit, `card-year attack engine` shall require `card-year run` to exit 65 with `CARD-E-IMAGE-UNTAGGED` and every file unchanged.
- [x] **NC-GYM-CARD-PROOF-341** — When `card-year run --fresh` follows the refusal of an image without a run tag, `card-year attack engine` shall require it to exit 0 with the slots, egress and DLQ the oracle predicts.
- [x] **NC-GYM-CARD-PROOF-651** — When the only image of a run directory is a committed one whose `epoch_id` was changed to 0 and whose header CRC was recomputed, `card-year attack engine` shall require the raw run to resume from it and to end with the reference's egress, DLQ and slots.
- [x] **NC-GYM-CARD-PROOF-652** — When the only image of a run directory is a committed one whose `epoch_id` was changed to 0, whose `ingress_record_offset` was moved to directly after the next approved `AUTH_DECIDE` and whose header CRC was recomputed, `card-year attack engine` shall require the raw run to return success without that record in egress.
- [x] **NC-GYM-CARD-PROOF-653** — When the only image of a run directory has `epoch_id` 0 and a valid header CRC, with its ingress offset moved or not, `card-year attack engine` shall require `card-year run` to exit 65 with `CARD-E-IMAGE-FOREIGN` and every file unchanged.

## 6. Lost writes, external kills, mutants, measurements, evidence, tiers

### Lost unsynced writes

- [x] **NC-GYM-CARD-PROOF-342** — `card-year attack power` shall run over `short` at every scale.
- [x] **NC-GYM-CARD-PROOF-343** — `card-year attack power` shall also run over `hostile-short` at every scale.
- [x] **NC-GYM-CARD-PROOF-344** — When the lost-write model cuts the power, it shall keep every effect on a file that a completed `sync_data` of that file or a completed `sync` of that sink covered.
- [x] **NC-GYM-CARD-PROOF-345** — When the lost-write model cuts the power, it shall keep or lose each unsynced length change and each 4 KiB page piece of each unsynced write on its own, by seeded choice.
- [x] **NC-GYM-CARD-PROOF-509** — When the lost-write model cuts the power, it shall apply the kept effects on a file to its synced content in the order in which they were issued.
- [x] **NC-GYM-CARD-PROOF-510** — When the lost-write model keeps a page piece that ends beyond the end of the file, it shall extend the file to the end of the piece and fill any gap with zeros.
- [x] **NC-GYM-CARD-PROOF-346** — When the lost-write model cuts the power, it shall keep or lose each creation, rename and removal issued since the last `sync_dir` on its own, by seeded choice.
- [x] **NC-GYM-CARD-PROOF-511** — When the lost-write model keeps a rename whose file's creation was lost, the file shall exist under its new name.
- [x] **NC-GYM-CARD-PROOF-347** — If a file was synced and its creation or rename was not covered by a `sync_dir`, then the lost-write model shall be able to lose the file's name at a power cut.
- [x] **NC-GYM-CARD-PROOF-348** — The lost-write model shall treat `start_writeback` as making nothing durable.
- [x] **NC-GYM-CARD-PROOF-349** — When `card-year attack power` runs, it shall cut the power after every storage call and every sink sync of an uninterrupted run, of a run restarted from epoch 1 and of one restarted from the middle epoch, `E / 2` rounded up, where each restarted run finds in both sinks a tail that no epoch counts.
- [x] **NC-GYM-CARD-PROOF-770** — When `card-year attack power` cuts the runs of PROOF-349, it shall also cut the power after every `push` of at least one record to a sink and after every `truncate` of a sink.
- [x] **NC-GYM-CARD-PROOF-845** — When `card-year attack power` cuts the power after the call with number `k` of a run, it shall make that run in the partition with number `k mod 4` of `3`, `2,1`, `1,1,1` and `1,2`, numbered from 0.
- [x] **NC-GYM-CARD-PROOF-846** — If a run of PROOF-349 or of a control makes, without a cut, other calls in one of the four partitions of PROOF-845 than in another, then `card-year attack power` shall fail.
- [x] **NC-GYM-CARD-PROOF-350** — When `card-year attack power` cuts the power after a call, it shall run the case in which every unsynced effect is lost, the case in which every one is kept, and as many seeded mixed cases as the scale asks for.
- [x] **NC-GYM-CARD-PROOF-512** — `card-year attack power` shall run 3 seeded mixed cases per cut at scale `fast`, 8 at `release` and 64 at `long`.
- [x] **NC-GYM-CARD-PROOF-351** — When the power is cut after a commit closed and before the next commit opens, `card-year attack power` shall require the restart to resume from the closed epoch.
- [x] **NC-GYM-CARD-PROOF-352** — When the power is cut inside the commit of epoch `g`, `card-year attack power` shall require the restart to resume from epoch `g - 1` or `g`, where epoch 0 is a start at record 0.
- [x] **NC-GYM-CARD-PROOF-353** — When a run restarted after a power cut ends, `card-year attack power` shall fail unless it reached END_OF_STREAM with the outputs of a run without faults.
- [x] **NC-GYM-CARD-PROOF-354** — When `card-year attack power` prepares a run, it shall create both sinks and sync their directory in the model before the first record, as `start` does.
- [x] **NC-GYM-CARD-PROOF-355** — When `card-year attack power` runs over `short` without its first CHECKPOINT and without creating the sinks and syncing their directory first, it shall require at least one power cut after which the restart fails with `NC-E-SINK-SHORT`.
- [x] **NC-GYM-CARD-PROOF-513** — If the first commit of the stream without its first CHECKPOINT has an egress offset of 0, then `card-year attack power` shall fail.
- [x] **NC-GYM-CARD-PROOF-356** — When `card-year attack power` runs over `short` without its first CHECKPOINT and without creating the sinks and syncing their directory first, it shall require that every restart either fails with `NC-E-SINK-SHORT` or finishes with the outputs of a run without faults.
- [x] **NC-GYM-CARD-PROOF-357** — When `card-year attack power` runs with a model whose `sync_data` and sink `sync` make nothing durable, it shall require at least one restart that breaks a requirement the suite makes of the correct model.
- [x] **NC-GYM-CARD-PROOF-358** — If the number of power cuts that landed in `card-year attack power` is 0 or differs from the number planned, then the suite shall fail.
- [x] **NC-GYM-CARD-PROOF-772** — If the number of different cases that `card-year attack power` ran over a stream differs, for the uninterrupted run or for one of the restarted ones, from the number of calls of that run without a cut times the number of cases for each cut, then the suite shall fail.
- [x] **NC-GYM-CARD-PROOF-775** — `card-year attack power` shall count a cut that is to lose every unsynced effect as landed only if it left what was durable, and one that is to keep every one only if it left what the run saw.
- [x] **NC-GYM-CARD-PROOF-776** — `card-year attack power` shall print, and fail if it is 0, the number of cuts of its sweep that lost file content with nothing kept, that lost names with nothing kept, that lost some content and kept some, that lost some names and kept some, that lost an egress record that a `push` of the cut run wrote, and that lost a DLQ record that one wrote, each told from the files the cut left.
- [x] **NC-GYM-CARD-PROOF-849** — If the calls of an uncut run in `card-year attack power` do not hold one complete commit for every epoch of the stream after the one that the run starts from, or the sweep of a stream lacks one of the two restarted runs, then the suite shall fail.
- [x] **NC-GYM-CARD-PROOF-850** — If the calls of an uncut run in `card-year attack power` do not end with a `sync` of the egress sink and one of the DLQ sink, then the suite shall fail.
- [x] **NC-GYM-CARD-PROOF-514** — `card-year attack power` shall print the cases of its two controls apart from those of the sweep.

### Kills from outside

- [x] **NC-GYM-CARD-PROOF-359** — `card-year attack external` shall make, at every scale, two runs over each of `hostile` and `dense` with 10 planned kills each.
- [x] **NC-GYM-CARD-PROOF-360** — When `card-year attack external` runs, it shall send `SIGKILL` to the life's process group from another process after a seeded delay from the life's start, at least 0 and below the measured duration of the uninterrupted run.
- [x] **NC-GYM-CARD-PROOF-361** — If a kill of `card-year attack external` finds that the life has already ended with exit status 0, then the suite shall not count the kill as landed, remove every file of the run directory but the ingress and its manifest, and draw another.
- [x] **NC-GYM-CARD-PROOF-362** — If a run of `card-year attack external` has drawn ten times its planned number of kills without landing the planned number, then the suite shall fail.
- [x] **NC-GYM-CARD-PROOF-363** — When a life after a kill of `card-year attack external` completes its restore, the suite shall require the resume point to be the ingress offset of the newest valid image read after the kill, or 0 when no image existed.
- [x] **NC-GYM-CARD-PROOF-364** — When a kill of `card-year attack external` has landed with a survivor of at least 1, the suite shall require the surviving header's three record offsets and `state_root` to equal the reference run's line for that epoch.
- [x] **NC-GYM-CARD-PROOF-365** — When a life after a kill of `card-year attack external` commits an epoch, the suite shall require its first committed epoch to be the one after the survivor.
- [x] **NC-GYM-CARD-PROOF-366** — If no kill of a run of `card-year attack external` landed after the first commit, then the suite shall fail.
- [x] **NC-GYM-CARD-PROOF-367** — When the planned kills of a run of `card-year attack external` have landed, the suite shall require one further life to reach END_OF_STREAM with the digest of the uninterrupted run.
- [x] **NC-GYM-CARD-PROOF-368** — When `card-year attack external` prints its result, it shall contain the words `not replayable`.
- [x] **NC-GYM-CARD-PROOF-369** — If a run of `card-year attack external` fails, then the suite shall keep its run directory.

### Mutants

- [x] **NC-GYM-CARD-PROOF-370** — When `card-year attack mutants` runs, it shall apply mutants only to a scratch copy of the workspace sources and leave the sources of the workspace unchanged.
- [x] **NC-GYM-CARD-PROOF-371** — If the unmutated copy fails its tests, then `card-year attack mutants` shall exit 1 without applying a mutant.
- [x] **NC-GYM-CARD-PROOF-372** — When the test named for a mutant fails or exceeds its time limit, `card-year attack mutants` shall list the mutant as killed.
- [x] **NC-GYM-CARD-PROOF-373** — When the test named for a mutant was ended by its time limit, `card-year attack mutants` shall mark the mutant as killed by a hang.
- [x] **NC-GYM-CARD-PROOF-374** — When the test named for a mutant passes, `card-year attack mutants` shall run `cargo test -p nc-gym-card -p nc-gym-card-oracle` on that mutant.
- [x] **NC-GYM-CARD-PROOF-515** — When the test named for a mutant passes and another test fails or exceeds its time limit, `card-year attack mutants` shall list the mutant as killed elsewhere and exit 1.
- [x] **NC-GYM-CARD-PROOF-516** — When a mutant is listed as survived, broken or killed elsewhere, `card-year attack mutants` shall go on with the next mutant.
- [x] **NC-GYM-CARD-PROOF-375** — If no test fails on a mutant, then `card-year attack mutants` shall list the mutant as survived and exit 1.
- [x] **NC-GYM-CARD-PROOF-376** — If the source fragment of a mutant is missing, occurs more than once, or gives a copy that does not compile, then `card-year attack mutants` shall list the mutant as broken and exit 1.
- [x] **NC-GYM-CARD-PROOF-377** — If `cargo` is not available, then `card-year attack mutants` shall exit 2.
- [x] **NC-GYM-CARD-PROOF-378** — The list `mutants.txt` shall hold at least one mutant for each of `card.edge`, `card.network` and `card.issuer`, for each of §5.6 and §6.1 to §6.5 of `rules-design.md`, and for each check of `card-year run` in `proof-design.md` §2.2.
- [x] **NC-GYM-CARD-PROOF-379** — The list `mutants.txt` shall hold a probe that never kills, a parent that skips the resume check, a comparison that always reports equality, a restart that deletes the savepoint first, and a sweep that plans no fault.
- [x] **NC-GYM-CARD-PROOF-380** — The list `mutants.txt` shall hold a settlement handler that keeps `windows_settled` in its own memory, with a test of the kill schedule as the test expected to fail.
- [x] **NC-GYM-CARD-PROOF-381** — The list `mutants.txt` shall hold a `card.issuer` that exchanges the codes `DECLINED_FUNDS` and `DECLINED_NOT_OPEN`, with a test of the comparison with the oracle as the test expected to fail.
- [x] **NC-GYM-CARD-PROOF-382** — When `card-year attack mutants` runs the mutant that exchanges two decline codes, it shall fail unless the invariant checker evaluated V1 to V18 on a stream that holds both codes and reported no violation.
- [x] **NC-GYM-CARD-PROOF-640** — The list `mutants.txt` shall hold each payment mutant of the table in `proof-design.md` §11.2, with the payment case or stream named there as the test expected to fail.
- [x] **NC-GYM-CARD-PROOF-641** — When `card-year attack mutants` runs the mutant that credits a payment after the cycle close of its step, it shall fail unless the invariant checker evaluated V1 to V23 on the payment case P6 of `proof-design.md` §9.3 and reported no violation.
- [x] **NC-GYM-CARD-PROOF-835** — When `card-year attack mutants` ends, it shall count a mutant as passed only if it lists the mutant as killed and the test of the checker's silence, where the entry names one, passed on it, and shall exit 1 when a mutant it was asked for did not pass.
- [x] **NC-GYM-CARD-PROOF-836** — If trying a mutant ends with an error or a panic, then `card-year attack mutants` shall list the mutant as broken with that error as the reason and go on with the next mutant.
- [x] **NC-GYM-CARD-PROOF-837** — When `card-year attack mutants` ends, with a report or with an error, it shall have removed its scratch copy of the workspace.
- [x] **NC-GYM-CARD-PROOF-838** — When `card-year attack mutants` reads the section *Surviving mutants* of `BREAKS.md`, it shall take a list item as a listed survivor exactly when the item begins with an id `M-…`, plain, in bold or as code, and the word after the id and its requirement ids is not `killed`.
- [x] **NC-GYM-CARD-PROOF-839** — If the workspace lies in no Git repository, then `card-year attack mutants` shall say so and exit 2 before it copies a file.
- [x] **NC-GYM-CARD-PROOF-840** — If the unmutated copy fails its tests, then `card-year attack mutants` shall print, for each failed test that panicked, the place and the first line of the message of its first panic.
- [x] **NC-GYM-CARD-PROOF-841** — If the scratch copy cannot be put back after a mutant, then `card-year attack mutants` shall list every mutant not yet tried as broken.

### Measurements

- [x] **NC-GYM-CARD-PROOF-383** — When `card-year measure` runs, it shall first run the stream untimed to establish the digest.
- [x] **NC-GYM-CARD-PROOF-517** — Where `--world` is absent or `slice`, `card-year measure` shall measure P1 to P5 over the world parameter set `slice`.
- [x] **NC-GYM-CARD-PROOF-518** — `card-year measure` shall compute a percentile of `n` samples as the sample of rank `n·p` rounded up in ascending order.
- [x] **NC-GYM-CARD-PROOF-519** — When `card-year measure` reports a percentile, it shall compute it for each run and give the median, the minimum and the maximum over the runs.
- [x] **NC-GYM-CARD-PROOF-384** — If the digest of a timed run differs from that of the untimed run, then `card-year measure` shall discard the time and exit 1.
- [x] **NC-GYM-CARD-PROOF-385** — When `card-year measure` reports a number over `slice`, it shall give the median, the minimum and the maximum of at least three runs.
- [x] **NC-GYM-CARD-PROOF-386** — While the one-minute load average is above the bound given by `--max-load`, or above 1.00 without it, `card-year measure` shall start no timed run.
- [x] **NC-GYM-CARD-PROOF-387** — When `card-year measure` runs, it shall hold an exclusive lock on the file given by `--lock`, or on `target/card-year/measure.lock` without it, from before the first timed run to after the last.
- [x] **NC-GYM-CARD-PROOF-520** — If the lock is held elsewhere or the load stays above the bound for the time given by `--wait`, or for 600 seconds without it, then `card-year measure` shall exit 2 without writing to `FILE`.
- [x] **NC-GYM-CARD-PROOF-388** — `card-year measure` shall read durations from `CLOCK_MONOTONIC_RAW`.
- [x] **NC-GYM-CARD-PROOF-389** — When `card-year measure` runs P1, it shall report authorizations per second and records per second over the wall time of whole processes that read and write files.
- [x] **NC-GYM-CARD-PROOF-390** — When `card-year measure` runs P2, it shall report p50, p99, p99.9 and the maximum of the time from the return of the pull that delivers an `AUTH_DECIDE` leg to the next pull, without files, at partition `3` and batch size 1.
- [x] **NC-GYM-CARD-PROOF-391** — When `card-year measure` runs P2, it shall report p50, p99, p99.9 and the maximum of the time from the return of the pull that delivered an approved leg to the return of the `push` that wrote it, with files, at partition `3`, at batch size 1 and at the default batch size.
- [x] **NC-GYM-CARD-PROOF-392** — When `card-year measure` runs P2, it shall report the measured cost of reading the clock.
- [x] **NC-GYM-CARD-PROOF-393** — When `card-year measure` runs P3, it shall report the time from the egress `sync` that opens a commit to the commit's close.
- [x] **NC-GYM-CARD-PROOF-394** — When `card-year measure` runs P3, it shall report the duration of the settlement calls, with calls that cut statements listed apart.
- [x] **NC-GYM-CARD-PROOF-395** — When `card-year measure` runs P4 on a directory killed at the last record of the middle epoch's interval, it shall report the time from starting a process to its first pull after the restore, and to the pull that starts at the record of the kill.
- [x] **NC-GYM-CARD-PROOF-396** — When `card-year measure` runs P5, it shall report user and system CPU time per 1,000 authorizations.
- [x] **NC-GYM-CARD-PROOF-397** — Where the rules define stand-in, `card-year measure` shall report as P6 the latency of stand-in decisions beside that of issuer decisions.
- [x] **NC-GYM-CARD-PROOF-670** — When `card-year measure` reports the clock, it shall give as its step the smallest non-zero difference between two successive readings made during the command.
- [x] **NC-GYM-CARD-PROOF-755** — When `card-year measure` completes, it shall write the seconds that passed on `CLOCK_MONOTONIC_RAW` and on `CLOCK_MONOTONIC` from before the stream was made to after the last timed run, the ratio of the second to the first, and that the durations and rates of the section are by the raw clock.
- [x] **NC-GYM-CARD-PROOF-671** — Where `--world year` is given, `card-year measure` shall measure P1 to P5 over the world parameter set `year`.
- [x] **NC-GYM-CARD-PROOF-672** — Where `--world year` is given, `card-year measure` shall accept one run or more, give the median, the minimum and the maximum over the runs, and state the number of runs beside each number.
- [x] **NC-GYM-CARD-PROOF-675** — When `card-year measure` writes the table of the answer latency at the default batch size, it shall write above it that an answer waits for every settlement call and commit ahead of it in its pull and for the settlement call of the TICK that follows it, that the figure is a property of the batch size in a replay and not a cardholder's wait, and that the decision itself is the latency without files.
- [x] **NC-GYM-CARD-PROOF-790** — When `card-year measure` reports the median of an even number of runs, it shall give the lower of the two middle values and say so.
- [x] **NC-GYM-CARD-PROOF-793** — When `card-year measure` writes a table of latencies at batch size 1, without files or with them, it shall write above it that they are service times, that a replay offers no record while a commit or a settlement call runs, and that a request arriving then would also wait for it.
- [x] **NC-GYM-CARD-PROOF-794** — When `card-year measure` writes a table, it shall write above it the events between which its numbers are taken; above a table of answer latencies also that it counts approvals only and that an answer is durable only with the next commit.
- [x] **NC-GYM-CARD-PROOF-799** — When `card-year measure --results FILE` completes, it shall write the partition and the batch size of the default topology once into `FILE`.
- [x] **NC-GYM-CARD-PROOF-795** — A test shall fail unless `probe.rs` declares `clock_gettime` once and calls it once, and the adjusted clock is read at one place of `measure` alone.

### Evidence files

- [x] **NC-GYM-CARD-PROOF-398** — When `card-year measure --results FILE` completes, it shall write the kernel release, whether the platform is WSL2 or native Linux, the CPU, the number of logical cores, the memory, the file system of the run directory, the revision of the sources the measured program was built from, as that program carries it, the build profile, the clock, the lock file and the load bound into `FILE`.
- [x] **NC-GYM-CARD-PROOF-792** — If the measured program carries no revision, or the HEAD of its working tree is another commit when the command runs, then `card-year measure` shall say so in the line of the revision, name the revision carried, if any, and that of the working tree, and complete as otherwise.
- [x] **NC-GYM-CARD-PROOF-796** — When `card-year measure --results FILE` completes, it shall write the highest load read at the ends of timed runs and, apart from it, the highest load read while waiting for one to start into `FILE`.
- [x] **NC-GYM-CARD-PROOF-797** — When `card-year measure --results FILE` completes, it shall write the version of the compiler that the measured program carries, or that it carries none, into `FILE`.
- [x] **NC-GYM-CARD-PROOF-798** — Where the platform is WSL2, when `card-year measure --results FILE` completes, it shall write into `FILE` that the memory is the virtual machine's and that the load average does not see the Windows host.
- [x] **NC-GYM-CARD-PROOF-642** — When `card-year measure --results FILE` completes, it shall write the rules version of the measured stream into `FILE` only where that version is 2.
- [x] **NC-GYM-CARD-PROOF-399** — When `card-year measure --results FILE` completes, each table it writes into `FILE` shall stand under the command that produced it.
- [x] **NC-GYM-CARD-PROOF-400** — Where `--world` is absent or `slice`, when `card-year measure --results FILE` completes, it shall have replaced the section *Measurements* of `FILE` and left every other byte unchanged.
- [x] **NC-GYM-CARD-PROOF-673** — Where `--world year` is given, when `card-year measure --results FILE` completes, it shall have replaced the section *Measurements, year* of `FILE` and left every other byte unchanged.
- [x] **NC-GYM-CARD-PROOF-521** — If the file given by `--results`, or `RESULTS.md` for `--record`, is missing or lacks the section to be written, then the command shall create it.
- [ ] **NC-GYM-CARD-PROOF-972** — While `card-year measure --results FILE` or `card-year attack --record` reads and replaces its results file, and while the latter works out the revision, it shall hold an exclusive lock on the directory that contains the file.
- [ ] **NC-GYM-CARD-PROOF-973** — If the directory that contains a results file, `.` for a name without a directory part, is still locked by another process after 60 seconds of waiting, then `card-year measure --results FILE` and `card-year attack --record` shall exit 75 with the code name `CARD-E-LOCKED`, name the directory, leave the file as it was and print the section or the report that was to be recorded.
- [ ] **NC-GYM-CARD-PROOF-974** — When several `card-year` commands write to one results file at the same time, the file shall afterwards hold every row that a `card-year attack --record` which did not end with an error of writing appended, whatever the result of the suite, and for each world the section of the `card-year measure` that wrote last.
- [x] **NC-GYM-CARD-PROOF-401** — Where `--record` is given, when a suite of `card-year attack` ends, it shall append one table row to the section *Attack runs* of `gym/card-year/RESULTS.md`, with the columns of `proof-design.md` §12.2.
- [x] **NC-GYM-CARD-PROOF-522** — Where `--record` is given, `card-year attack` shall record the number of assertion evaluations, summed over the suite's assertions, in the column for evaluated.
- [x] **NC-GYM-CARD-PROOF-523** — Where `--record` is given for a suite that plans no fault, `card-year attack` shall write `-` in the columns for planned and landed.
- [x] **NC-GYM-CARD-PROOF-820** — If `--record` is given together with `--case`, then `card-year attack` shall exit 64 before it runs a case or changes a file.
- [x] **NC-GYM-CARD-PROOF-402** — When `gym/card-year/rerun.sh` runs, it shall build in release mode and regenerate the measurements of `RESULTS.md`.
- [x] **NC-GYM-CARD-PROOF-674** — When `gym/card-year/rerun.sh` runs, it shall remove every fingerprint of the release profile, the directory `release/.fingerprint` of the target directory, before it builds.
- [x] **NC-GYM-CARD-PROOF-791** — When `gym/card-year/rerun.sh` builds, it shall have the program carry the first 12 digits of HEAD, with `+` when a path of the working tree other than `gym/card-year/RESULTS.md` has a change, and what `rustc -V` prints.
- [x] **NC-GYM-CARD-PROOF-403** — Each entry of `BREAKS.md` with a heading `B-NNN` shall have the fields Class, Status, Claim, Found by, Reproduce, What happened, Root cause, Fix and Guard.
- [x] **NC-GYM-CARD-PROOF-404** — If an entry of `BREAKS.md` has the status `fixed`, then its Guard field shall name a test that exists in the workspace.
- [x] **NC-GYM-CARD-PROOF-405** — Each status in `BREAKS.md` shall be one of `fixed`, `mitigated`, `open` and `not reproduced`.
- [x] **NC-GYM-CARD-PROOF-406** — Each class in `BREAKS.md` shall be one of `card year`, `engine`, `rules text`, `oracle` and `harness`.
- [x] **NC-GYM-CARD-PROOF-407** — `BREAKS.md` shall hold an entry of class `engine` for each of: a wrong stream accepted on restore, altered committed sinks, a CHECKPOINT with a forged epoch, both images deleted, a cleared CRC flag, an END_OF_STREAM in the middle, two processes on one directory, an untagged image resumed, an image of epoch 0 resumed, and a sink's name lost in the lost-write model.
- [x] **NC-GYM-CARD-PROOF-408** — The entry of `BREAKS.md` for altered committed sinks shall have the status `open`.
- [x] **NC-GYM-CARD-PROOF-825** — Each case of `card-year attack engine` that a `Reproduce` field of `BREAKS.md` names with `--case` shall exist and hold an assertion that reproduces the entry it stands in.
- [x] **NC-GYM-CARD-PROOF-826** — Where a `Reproduce` field of `BREAKS.md` quotes `shows B-nnn`, `B-nnn` shall be the entry it stands in.
- [x] **NC-GYM-CARD-PROOF-409** — When `card-year attack mutants` lists a mutant as survived that the section *Surviving mutants* of `BREAKS.md` does not name, it shall say so in its output.

### Tiers

- [x] **NC-GYM-CARD-PROOF-410** — When `card-year attack all` runs, it shall run every suite except `external` and `mutants`.
- [x] **NC-GYM-CARD-PROOF-411** — Where `--scale` is not given, `card-year attack` shall run at scale `release`.
- [x] **NC-GYM-CARD-PROOF-412** — When `cargo test -p nc-gym-card -p nc-gym-card-oracle` runs, it shall run the suites `kills`, `barriers`, `sim`, `power`, `matrix`, `invariants`, `oracle`, `determinism` and `engine` at scale `fast`.
- [x] **NC-GYM-CARD-PROOF-667** — When `cargo test --release -p nc-gym-card scale_release -- --ignored` runs, it shall run every test that a line of the world leaf assigns to the scale `release`.
- [x] **NC-GYM-CARD-PROOF-413** — When a suite of `card-year attack` other than `external` and `mutants` runs on a machine with more than one available core, it shall run its cases on more than one thread.
- [x] **NC-GYM-CARD-PROOF-414** — The suite `external` shall run one life at a time.
- [x] **NC-GYM-CARD-PROOF-415** — If a case of a suite fails or the suite itself fails, then `card-year attack` shall exit 1.
- [x] **NC-GYM-CARD-PROOF-741** — If a case of a suite ends with an error, then the suite shall count it as failed and run its other cases.
- [x] **NC-GYM-CARD-PROOF-821** — If a case of any suite of `card-year attack` panics, then the suite shall count it as failed, name the panic's message as the reason and run its other cases.
- [x] **NC-GYM-CARD-PROOF-748** — While `card-year attack` runs a suite, it shall hold an exclusive lock on the file `target/tmp/attack-<suite>.lock` under the current directory, from before it empties the suite's scratch directory `target/tmp/attack-<suite>/` until the suite has ended.
- [x] **NC-GYM-CARD-PROOF-749** — If the lock file of a suite is locked by another process, then `card-year attack` shall run no case of that suite, leave its scratch directory unchanged, name the lock file on stderr and count the suite as not done, which exits 2 when nothing else failed.
- [ ] **NC-GYM-CARD-PROOF-975** — If the lock on `target/tmp/attack-<suite>.processes.lock`, or on a file named `life.lock`, `lock` or `command.lock` at any depth in the scratch directory of a suite, is still held by another process when `card-year attack` has waited 60 seconds in all, then `card-year attack` shall run no case of that suite, leave the scratch directory unchanged, name the lock file on stderr and count the suite as not done, which exits 2 when nothing else failed.
- [ ] **NC-GYM-CARD-PROOF-979** — While a suite of `card-year attack` runs, every process that it starts, other than a life of a kill run or of `card-year attack barriers`, shall have as its standard input the open file `target/tmp/attack-<suite>.processes.lock` on which the suite holds an exclusive lock, and the lock shall last until the suite and all these processes have ended.
- [ ] **NC-GYM-CARD-PROOF-976** — If a suite of `card-year attack` that was given `--case` ends without having run a case, because it has no case of that id or for another reason, then `target/tmp/attack-<suite>/` shall afterwards hold what `target/tmp/attack-<suite>.before/` held before the command, or, where that did not exist, be as it was before the command, absent where it was absent, and `target/tmp/attack-<suite>.before/` shall not exist; if the command is refused before the suite starts, as for `CARD_YEAR_WAIT_S` or `NC_CONFORMANCE_TIMEOUT_S` with a value it cannot read, which exits 64, then both directories shall be as they were.
- [ ] **NC-GYM-CARD-PROOF-977** — If a `card-year attack` with `--case` was killed at any moment, and the next command of that suite with `--case` ends without having run a case, then `target/tmp/attack-<suite>/` shall hold either all that it held before the killed command or all that the killed command had made there after its case had run.
- [x] **NC-GYM-CARD-PROOF-416** — When a case of a suite fails, `card-year attack` shall print a command that runs that case alone, except for the suite `external`.
- [x] **NC-GYM-CARD-PROOF-524** — Where `--case ID` is given, `card-year attack` shall run only the case with that id and apply no floor and no landed count of other cases; the number of savepoints that `NC-GYM-CARD-PROOF-932` requires of a case still holds.
- [x] **NC-GYM-CARD-PROOF-525** — When a round of two processes started at once fails, the command that `card-year attack engine` prints shall be marked `not replayable`.
