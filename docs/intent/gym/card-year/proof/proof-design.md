---
parent: card-year
prefix: NC-GYM-CARD-PROOF
---

# proof — Commands, Digest and Attack Suite (`NC-GYM-CARD-PROOF`)

Parent: `docs/intent/gym/card-year/card-year-design.md`
Depends on: `NC-GYM-CARD-RULES` (byte layouts, payment rules, invariants V1 to V30, VL1 to VL5, VS1 to VS6 and VP1 to VP8, the comparison of a year that changes its version), `NC-GYM-CARD-ENGINE` (assembly, binding, start, end and exit codes of a run), `NC-GYM-CARD-WORLD` (generator, manifest, mutations), `NC-CORE-STATE` (storage seam, commit, restore, export), `NC-CORE-RT` (sources, sinks, partitions, ticks), `NC-DST-SIM` (`SimWorld` and its faults), `NC-DST-CONF` (process helpers of `nc_conformance::cell`)
Specs: `proof-specs.md`
Targets: `gym/card-year/src/main.rs`, `gym/card-year/src/proof/`, `gym/card-year/tests/`, `gym/card-year/oracle/` (interface), `gym/card-year/fixtures/`, `gym/card-year/mutants/`, `gym/card-year/rerun.sh`, `gym/card-year/BREAKS.md`, `gym/card-year/RESULTS.md`

## 1. Context and design philosophy

This leaf turns the card year into evidence. It owns the `card-year` command line, the digest a run is identified by, the interface of the oracle, the attacks that try to break the pipeline, and the two files that record what happened: `BREAKS.md` and `RESULTS.md`.

Principles:

1. **A claim holds only as far as an attack reached.** §13 lists the claims, the attacks on each, and the claims no attack reaches.
2. **An attack must be seen to land, and its check to run.** Every suite counts what it planned, what landed and how often each assertion was evaluated (§1.3). A fault that did not land is not evidence.
3. **Every failure reduces to a command.** A fixture and a plan reproduce it on another machine. The two attacks without that property, the kills from outside (§5.7) and the two processes started at once (N11(b) in §10), say so in their output.
4. **Equal is not the same as right.** Comparing the engine with itself shows independence from kills and topology. Correctness comes from the independent oracle (§9) and the invariants (§8).
5. **The engine is unmodified.** Attacks enter through the public `Source`, `Sink`, `Storage` and `TickHandler` seams, and every pipeline is built by `assemble` (`../engine/engine-design.md` §5.1), so what is attacked is what runs. The one exception is the allocation test (§11.4). It has to wrap the operators, which `assemble` gives to nobody, so it makes the builder calls itself; every case is held to the outputs of the same run through `assemble`.

### 1.1 Words

- **Barrier list**: the CHECKPOINT records that pass host validation, in ingress order. In a well-formed stream that is every CHECKPOINT. For any other stream the oracle supplies the list, since it predicts the fate of every record, control records included.
- **Epoch `g`**: the state committed at the `g`-th entry of the barrier list, counting from 1. `E` is the length of the list and `B(g)` the ingress index of its `g`-th record, with `B(0) = -1`.
- **Epoch id**: the `sequence_id` of that CHECKPOINT, which a savepoint header stores. It equals `g` in a well-formed stream only. Files, plans, options and printed text always use the epoch id; the arithmetic of this document uses `g`. Epoch 0, the state before the first commit, has the id 0.
- **Interval `g`**: ingress positions `B(g-1)+1 ..= B(g)`. Interval `E+1` is what follows the last barrier, the END_OF_STREAM record.
- **Life**: one process that runs the pipeline over a run directory.
- **Survivor** of a kill: the epoch of the newest valid image, 0 when there is none. §5.3 predicts it; the disk is only compared with the prediction.
- **Stream identity**: the SHA-256 of the manifest file without its last line, which states it (`../world/world-design.md` §6.3).
- **Version-1 stream, version-2 stream**: a stream whose manifest gives that rules version, the run parameter `R` of `../rules/rules-design.md` §2.1. Only a version-2 stream can hold accepted payments, and only its statements have a minimum payment.
- **Version-3 stream**: one whose manifest gives rules version 3, which is version 2 with a late fee. What this document says of a version-2 stream or image holds for one of version 3 as well, except where it speaks of version 2 alone or names a stream.
- **Version-4 stream**: one whose manifest gives rules version 4, which is version 3 with an end to every hold (`../rules/approval-life-design.md`). What this document says of a version-3 stream or image holds for it as well, with the same exceptions.
- **Version-5 stream**: one whose manifest gives rules version 5, which is version 4 with a request limit that a record can set (`../rules/mid-year-rule-design.md`). What this document says of a version-4 stream or image holds for it as well, with the same exceptions. Its pipeline has four operators, that of every lower version three.
- **Version-6 stream**: one whose manifest gives rules version 6, which is version 5 with a network that answers for a late issuer (`../rules/stand-in-design.md`). What this document says of a version-5 stream or image holds for it as well, with the same exceptions, but for changed runs, which exist at version 5 alone.
- **Version-7 stream**: one whose manifest gives rules version 7, which is version 6 with clearing in parts and reversals (`../rules/approval-parts-design.md`). §17 says what holds for it.
- **Version-8 stream**: one whose manifest gives rules version 8, which is version 7 with interest (`../rules/interest-design.md`). §18 says what holds for it.
- **Version-9 stream**: one whose manifest gives rules version 9, which is version 8 with refunds (`../rules/refunds-design.md`). §19 says what holds for it.
- **Version-10 stream**: one whose manifest gives rules version 10, which is version 9 with a presentation on every request (`../rules/front-of-path-design.md`). §20 says what holds for it.
- **Changed run**: a run of a version-5 stream whose first lives apply version 4 up to a barrier and whose later lives apply version 5 (`../rules/mid-year-rule-design.md` §1). The words of a comparison of such runs are those of `../rules/mid-year-rule-specs.md`.

### 1.2 Modules

| Module (`src/proof/`) | Holds |
|---|---|
| `probe` | Wrappers over the four seams, at rules version 21 five (§31.4), that record commits, copy images and carry out one planned kill (§5.2) |
| `digest` | The digest and the run summary (§4) |
| `plan`, `schedule` | The text form of a plan; the derivation of a plan from the seed, and the predicted survivor (§5.3, §5.4) |
| `life`, `parent` | One process of a kill run; the parent that launches and checks the lives (§5.1, §5.5) |
| `kills`, `barriers` | The seeded and the exhaustive suite of kills (§5.5, §5.6) |
| `external` | Kills from outside the process (§5.7) |
| `sim` | Pipeline runner over `SimWorld`; storage fault, bit flip and stall sweeps (§6) |
| `power` | In-memory file system that forgets unsynced writes (§6.4) |
| `errors` | Storage and sinks that answer a call with an error while the process lives on (§6.6) |
| `matrix`, `determinism` | Topology matrix (§7); repeated runs (§11.1) |
| `check` | Evaluation of the invariants over images (§8) |
| `compare` | Comparison with the oracle, disagreement report (§9) |
| `change` | Comparison of changed runs with the run that applies one version throughout (§9.7), and of changed years with their first run and the oracle (§9.9) |
| `succeed` | The command that makes the second directory of a changed year (§2.4) |
| `engine_attacks` | Attacks that need no payment rule (§10) |
| `mutants` | Mutation runner (§11.2) |
| `measure` | Measurements P1 to P6 (§12.3) |

Each suite is a library function that takes a scale (`fast`, `release`, `long`; §15). The tests and `card-year attack` call the same functions.

### 1.3 What every suite reports

- **Planned and landed**, per kind of fault. A fault that did not land, for example a kill that came after the process had finished, is counted apart and never as passed.
- **Evaluated**, per assertion: the number of cases in which the assertion was really compared. An assertion with a condition, such as "the first epoch the next life commits, if it commits any", counts only the cases in which the condition held.
- **A floor for each assertion.** An assertion without a condition has as its floor the number of times the suite has to make it: for most that is the number of cases, but some are made once for a stream (`cell-count` of `matrix`, and `ingress-equal` for each stream with committed goldens), once for a barrier (`invariants`) or once for the whole suite (the unmutated copy of `mutants`). One with a condition has a floor in the table of scale constants (§15), at least 1 at every scale, and the suite must contain cases that meet the condition. A suite with an assertion below its floor fails, whatever else passed.
- A planned fault that did not land fails the suite. Only the kills of §5.7 and the simultaneous starts of N11(b) (§10) may be tried again in its place.
- A larger scale covers every stream and every topology of the smaller ones and adds to them. A case id of a smaller scale need not exist at a larger one: the cells of `matrix` that leave batch size and ring capacity to the engine have ids of their own at `fast`, and the full product holds the same topologies under explicit values.
- A case that ends with an error is a failed case. The suite reports it with the error and runs its other cases, so one bad case does not hide what the others would have found.
- Lives that resumed above record 0 are counted apart from those that started at record 0.

The rule meets two ways in which a suite can fool itself: many kills that never land, and a check that is made only when some other condition holds and so is never made.

## 2. Commands

Arguments are parsed by hand. An unknown flag, a missing value or a contradictory combination is a usage error, reported before any file is touched.

A command judges its whole request before it creates a directory or a lock file: the flags, the world parameters of `generate` and `run` with `WorldParams::validate`, the mutation request of `mutate` with `MutationRequest::lines`, the topology of `run` with `Options::validate` of the engine leaf, and the plans or the number of kills of a kill run with the limits of §5.4. When `generate` or `run` finds no manifest in the directory, so that it will have to make the stream, it also asks at this point whether that world can be made at all: whether the oracle takes the parameters, and whether `approvals_per_account` is large enough for the drawn purchases. `run` then also compares the epoch ids of `--keep-images` with the CHECKPOINTs `1` to `D + 1` that a well-formed stream over `D` days has. A request that is refused there leaves nothing behind: no directory, no lock file.

The order of the refusals is: the usage errors of the request (64, 70), the kinds of the files (§2.1), the locks, and then what the directory holds.

What can be read only from a stream or from a base cannot be judged so early. The epoch ids of a mutated fixture are known only when its stream exists, so an unknown id is refused after the stream has been made and before it is run; so is a kill run over a stream without a barrier. In both cases the stream stays, complete. And `mutate` has to read its base, so when that is refused, a directory that did not exist before may remain with an empty `command.lock` in it and nothing else.

| Command | Does |
|---|---|
| `card-year generate [WORLD] [--dir DIR]` | Writes the stream and its manifest, for a mutated fixture by way of its base in `base/` (§2.1). It never overwrites a finished stream and writes none beside the results of a run (`../world/world-design.md` §5.4) |
| `card-year mutate --from DIR --dir DIR --mutation KIND:COUNT … --mutation-seed S` | Writes a mutated stream and its manifest (world leaf) |
| `card-year check-stream DIR` | Lists the well-formed properties the stream breaks (world leaf) |
| `card-year run [WORLD] [--dir DIR] [TOPOLOGY] [--check-invariants] [--keep-images all\|LIST]` | Runs or resumes the stream of the directory, exports, prints the summary and the digest |
| `card-year run --fresh …` | The same, after removing the results of earlier runs of the directory (§2.3) |
| `card-year run … --kill-seed K [--kills M]` | Runs the stream once uninterrupted and once under the seeded kill schedule; prints the kill list, the same summary and the same digest |
| `card-year run [--dir DIR] --apply-rules 4 --stop-at-epoch ID` | Runs or resumes the stream of the directory with the rules of version 4 up to that barrier and ends there (*The first part of a changed run*, below) |
| `card-year run … --kill-at PLAN …` | The same with explicit plans, one per life in order, to replay a break |
| `card-year succeed --from FIRST --dir SECOND [WORLD]` | Makes the second directory of a year that changes its rules version at the newest savepoint of the run in `FIRST` (§2.4) |
| `card-year export DIR [--epoch ID] [--out FILE]` | `savepoint export` of the last state the run recorded, or of the epoch asked for (*The last recorded state*, below), to `DIR/export.bin` by default. Exit 66 without an image file, 65 when none is valid or the last recorded state cannot be shown, 64 when `FILE` is a directory or a name that a run directory reaches (§2.1) |
| `card-year report statements\|decisions\|summary (DIR\|IMAGE --manifest FILE) [--account A]` | Renders statements, authorization decisions or the summary counts of an image as text. Each statement is one line that begins with `statement` (below), each decision one that begins with `request`. The requests of an image are its approval slots with a non-zero byte. `summary` counts the whole table, so `--account` beside it is a usage error that names the option |
| `card-year check (DIR [--epoch ID]\|IMAGE --manifest FILE) [--previous IMAGE]` | Evaluates the invariants (§8) on the last state the run recorded, on the epoch asked for, or on one image. `--epoch` beside `--manifest` is a usage error |
| `card-year compare DIR [--epochs last\|all\|LIST]` | Compares a run with the oracle (§9). `LIST` is epoch ids separated by commas; default `last` |
| `card-year attack SUITE… [--scale fast\|release\|long] [--record] [--case ID]` | Runs attack suites: `kills`, `barriers`, `sim`, `power`, `errors`, `matrix`, `invariants`, `oracle`, `change`, `determinism`, `engine`, `external`, `mutants`, or `all` (every suite but `external` and `mutants`). The default scale is `release`. `--case` runs one case of one suite, without floors, as the command printed for a failed case does |
| `card-year attack matrix --write-golden` | Rewrites the committed goldens (§3). Exit 1 when it refuses |
| `card-year measure --results FILE [--world slice\|year] [--lock FILE] [--max-load L] [--wait S] [--runs R]` | Measures P1 to P5 over `slice`, the default, or over `year`, and P6 over `standin` (§12.3) |

- `WORLD` is a named parameter set of the world leaf (`--world NAME`, default `slice`), any of its parameters as flags, or `--fixture NAME` (§3). `--rules-version 1|2|3|4|5|6|7|8|9|10|11|12|13|14|15|16|17|18|20|21` chooses the rules version; without it the set does. It takes effect before any other flag, since only version 2 and higher have payment settings, only version 3 and higher the fee amounts `--late-fee-first` and `--late-fee-repeat`, only version 4 and higher `--hold-days` and `--uncleared-permille`, only version 5 and higher the five of the request limits, from `--request-limit-permille` to `--request-limit-spread-days`, only version 6 and higher the ten of stand-in, from `--standin-timer-ms` to `--advice-delay-max-s`, only version 7 and higher the four of parts and reversals, from `--split-permille` to `--reversal-permille` (§17.1), only version 8 and higher the three of interest (§18.1), only version 9 and higher the seven of refunds (§19.1), only version 10 and higher the ten of the presentation (§20.1), only version 11 and higher the four of disputes (§21.1), only version 12 and higher the seven of the credentials (§22.1), only version 13 and higher the eight of estimates and extending requests (§23.1), only version 14 and higher the six of payouts and take-backs, from `--payout-days` to `--refund-take-back-permille` (§24.1), only version 15 and higher the five of places and returns, from `--payment-places` to `--payment-again-days-max` (§25.1), only version 16 and higher those of §26.1, only version 17 and higher the eight of the days of stand-in (§27.1), and only versions 20 and 21 the ten of the entry limits (§30.1); a flag for a setting that the version lacks is a usage error. With `--rules-version 3`, a set of rules version 1 or 2 and no fee amount, the run has the default amounts of the rules leaf. With `--rules-version 4` (`NC-GYM-CARD-PROOF-1191`) a set of a lower version gets the default term of 7 days and the world leaf's default for purchases never cleared in the same way (`NC-GYM-CARD-PROOF-1193`); either flag at a lower version is the usage error just named (`NC-GYM-CARD-PROOF-1192`). With `--rules-version 5` (`NC-GYM-CARD-PROOF-1237`) a set of a lower version gets the world leaf's defaults for the limits as well (`NC-GYM-CARD-PROOF-1239`), and a flag for one of them at a lower version is the same usage error (`NC-GYM-CARD-PROOF-1238`). The same holds of `--rules-version 6` (`NC-GYM-CARD-PROOF-1318`) with the defaults of stand-in (`NC-GYM-CARD-PROOF-1320`) and the flags for them (`NC-GYM-CARD-PROOF-1319`), of `--rules-version 7` with the defaults and the flags of parts and reversals (§17.1), of `--rules-version 8` with those of interest (§18.1), of `--rules-version 9` with those of refunds (§19.1), of `--rules-version 10` with those of the presentation (§20.1), of `--rules-version 12` with those of the credentials (§22.1), of `--rules-version 13` with those of estimates and extending requests (§23.1), of `--rules-version 17` with those of the days of stand-in (§27.1), and of `--rules-version 20` with those of the entry limits (§30.1). The version is that which the flags name, also when the directory already holds a stream of another. A fixture fixes its own version, so the flag beside `--fixture` is a usage error too. `--rules-version` counts among the flags that name a stream: alone it names `slice` at that version. When the directory holds another stream than the flags name, `run` refuses with 65 (`CARD-E-STREAM-DIFFERS`, or `CARD-E-MANIFEST` where the manifest's rules version is none of 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 20 and 21) and `generate` with 64 (`../world/world-design.md` §5.4). Without such a flag `run`, and every command that only reads, takes the version from the manifest.
- `TOPOLOGY` is `--partition a,b,…`, `--batch N`, `--ring N`, `--verify-ownership`, with the defaults of the engine leaf.
- The flag of a world parameter is its name in the manifest with hyphens for underscores, such as `--burst-permille`. `--seed` and `--mutation-seed` are written as the manifest writes them, 16 lowercase hexadecimal digits without a prefix; `--kill-seed` and `--kills` are decimal.
- A flag that takes one value and is given twice is a usage error.
- `DIR` defaults to `target/card-year/<name>-<16 hex>` under the current directory. `<name>` is the fixture name, else the name of the parameter set the flags start from. The digits are the first 16 of a SHA-256 over text: the parameter lines of the manifest (`WorldParams::lines`, `../world/world-design.md` §11), the line `generator_version = <n>`, at rules version 2 or higher the line `rules_version = <R>`, and for a mutated fixture the lines of its mutation request (`MutationRequest::lines`), each with its LF. All of it is known before the stream exists, so a second `run` finds and resumes the first, and `generate` and `run` name the same directory.
- `run` on a directory that holds a manifest needs no `WORLD`. The default `slice` applies only where there is none.
- `PLAN` is defined in §5.4.
- `card-year life`, which the parent of §5 and the attacks of §10 use to start one process, is internal, as are the flag `--pause-at` (§5.2) and `card-year timed-life`, the recovering process that `measure` times for P4 (§12.3). The usage text names none of them. `card-year life --raw` runs `assemble` with the probe and nothing else, for the attacks of §10 that need an unguarded process. `card-year life --stop-at-epoch ID` runs through `start` with the probe, passes the epoch id as `stop_at_epoch` and no expected values, and so leaves a sound run directory that ends at that epoch, `epochs.tsv` included (§5.6). It takes `--apply-rules` and `--unchecked-change` as `run` does, and with `--life-record FILE` it writes a life record (§9.7).
- `--kill-seed` and `--kill-at` exclude the `TOPOLOGY` flags, since each plan carries its own, and `--fresh`, `--keep-images` and `--pause-at`. Any of these together is a usage error.

**`--apply-rules` at version 6.** There is no changed run into or out of version 6 under one manifest (`../rules/stand-in-design.md` §12). A year that changes from 5 to 6 has two manifests (§2.4), and under the second the flag admits its version alone (`NC-GYM-CARD-ENGINE-RUN-242`). The engine leaf refuses the flag with another value over a version-6 stream, and with the value 6 over any other (`NC-GYM-CARD-PROOF-1325`). Versions 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 20 and 21 have no changed run either, and no year changes to or from one of them (§17.1, §18.1, §19.1, §20.1, §22.1, §27.1).

**The first part of a changed run.** `card-year run --apply-rules V --stop-at-epoch ID` gives both values to the engine leaf as `apply_version` and `stop_at_epoch` (`NC-GYM-CARD-PROOF-1245`). The stream and its identity stay as they are; the process applies the rules of version `V` to it. The next `card-year run` without the two flags applies the version of the manifest and finishes the run (`../engine/engine-design.md` §5.7).

- `--apply-rules` needs `--stop-at-epoch` or `--unchecked-change`, and `--stop-at-epoch` needs `--apply-rules`. Both exclude `--kill-seed`, `--kill-at`, `--fresh`, `--keep-images` and `--pause-at`. Anything else is a usage error (`NC-GYM-CARD-PROOF-1246`).
- What may be asked is decided by the engine leaf. Its refusals, `CARD-E-VERSION` (64) and for a barrier that the run has passed `NC-E-USAGE` (64), end the command as any error of `start` does, with every file unchanged (`NC-GYM-CARD-PROOF-1247`).
- Before it calls `start`, the command asks `stands_at_stop`. When the run stands at the barrier already, it applies nothing and ends as below (`NC-GYM-CARD-PROOF-1248`).
- A part has no result. The command prints the lines `identity`, `rules`, `start` and, as the last one, `stopped    at epoch <ID>, rules <V> applied`, exits 0, and writes neither `export.bin` nor `digest.txt` (`NC-GYM-CARD-PROOF-1249`). In the case before, the line `start` is left out. `card-year life` at a stop already reached does the same: it applies nothing, exits 0 and writes no life record. The suite of §9.7 plans no such life.
- `--unchecked-change` passes `unchecked_change`. It is accepted with and without the other two and is there for comparisons, whose lives must have equal arguments (`NC-GYM-CARD-PROOF-1250`).

**Exit codes.** The first row that applies decides.

| Exit code | When |
|---|---|
| that of the error | An error ended the command: of `start` or another function of the engine leaf (`../engine/engine-design.md` §5.6), of the world leaf (`../world/world-design.md` §11), or a usage error (64). For an error of `start`, `lock_dir`, `check_inputs`, `check_limits` or `Options::validate`, the last line of stderr has its code name and message |
| 1 | A check failed: an end check in the verdict of `start`, a check of this leaf, or a kill that did not land |
| 2 | Nothing failed, but something asked for could not be done: `cargo` missing for the `mutants` suite, or no Git repository around the workspace, invariants or kept images asked for on epochs that an earlier run committed, an epoch to compare that the run never committed, a comparison of the last or of all epochs of a run without a barrier, a suite whose scratch directory another process works in, a measurement that never got its lock or a load at or below its bound (§12.3) |
| 0 | None of these |

The refusals of `run` itself, and one of `generate` and `mutate`, have code names in the style of the engine leaf, so that a user and a test can tell which check refused:

| Code name | Exit code | Refusal |
|---|---|---|
| `CARD-E-LOCKED` | 75 | `command.lock` is held; or, after 60 seconds of waiting, a process still works in a directory of an earlier run of the same kill schedule (§5.1), or another writer still holds the lock of a results file (§12.2) |
| `CARD-E-STREAM-DIFFERS` | 65 | The flags ask for another stream than the manifest's |
| `CARD-E-STREAM-LOST` | 65 | `run`: a result of a run exists and no manifest: a savepoint image, a sink, an export, a digest, one of their temporary files, `images`, `compare.tmp`, or an `epochs.tsv` with an `epoch` line. `generate` and `mutate`: the same, and an `epochs.tsv` without such a line as well (`../world/world-design.md` §5.4) |
| `CARD-E-EVIDENCE` | 65 | `epochs.tsv` has a complete line that is malformed: a first line other than `format 1`, a later one not of the form of §2.1, or an `epoch` line whose epoch id, offsets or `state_root` are not those of its own header |
| `CARD-E-IMAGES-LOST` | 65 | An `epoch` line exists and no savepoint image |
| `CARD-E-FOREIGN-FILE` | 65 | `--fresh`, `compare` or a kill run would have to remove something that no command of this program makes (§2.3, §5.1) |

Two more of its refusals have names of the engine leaf: `CARD-E-FILE-KIND` (65) for a file of the run directory that is no plain file (§2.1), and `CARD-E-CHANGED` or `CARD-E-INGRESS-MISMATCH` (65) for files that something changed while the run was alive (§2.2, step 5).

`export`, `check` and `report` have one of their own, `CARD-E-NOT-LAST` (65): the newest valid image is not shown to be the last state the run recorded (below). Where they read `epochs.tsv`, they refuse with `CARD-E-EVIDENCE`, for the line `changed` with `CARD-E-CHANGED` and for a file that is no regular file with `CARD-E-FILE-KIND` as well, and `check` and `report` with `CARD-E-LOCKED` when a run keeps working in the directory they read.

**Standard output that cannot be written.** A command whose output nobody receives must not end as a success. Before a command works, `card-year` writes zero bytes through a duplicate of standard output. When the system refuses that, for example because standard output is open for reading only or is `/dev/full`, the command ends with `NC-E-IO` (74), names standard output on stderr and has touched no file. Usage errors come first and need no standard output: a command line that is refused, and every request that `generate`, `mutate` or `run` refuses before it creates a directory or a lock file (above), ends with 64. A usage error that depends on what the directory holds comes after the check: an epoch id that is not in the stream, and a world that cannot be made, which is one only where no stream stands yet. The internal commands `life` and `timed-life` make the check too. Three cases lie outside it:

- A pipe whose reader has gone accepts zero bytes. The command works, and ends with 74 when it writes; `run` has written `digest.txt` by then.
- `/dev/null` accepts everything. A caller that sends the output there has asked for the exit code alone.
- A standard output that is **closed** cannot be told from that. Rust's runtime opens `/dev/null` in the place of a closed descriptor before the program begins, so the command works and exits by its checks (§13.2).

**Commands that read a run without running it.** `report`, `check` and `compare` must not describe one run by the parameters of another.

- Given a run directory, each calls `check_inputs` of the engine leaf with default options before it reads anything else there, and ends with its error if it returns one. A directory that does not exist is `NC-E-INPUT-MISSING` (66) and is not created.
- The manifest reader accepts a rules version other than 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 20 and 21 (`../world/world-design.md` §6.1), but there are no rules to run or judge such a stream by. `run`, `compare`, `report` and `check` refuse it with the engine leaf's `CARD-E-MANIFEST` (65) before they print anything, whether the manifest lies in a run directory or is given beside an image, and name the version. They do so too when the reader refuses the manifest for another reason first, such as payment lines, which it knows from version 2 on, the lines of the fee amounts, which it knows from version 3 on, those of a term and of purchases never cleared, which it knows from version 4 on, those of the request limits, which it knows from version 5 on, those of stand-in, which it knows from version 6 on, those of parts and reversals, which it knows from version 7 on, those of interest, which it knows from version 8 on, those of refunds, which it knows from version 9 on, those of the presentation, which it knows from version 10 on, those of disputes, which it knows from version 11 on, those of the credentials, which it knows from version 12 on, those of estimates and extending requests, which it knows from version 13 on, those of offers, which it knows from version 16 on, those of the days of stand-in, which it knows from version 17 on, or those of the entry limits, which it knows for versions 20 and 21. A manifest whose last line does not state the hash of the rest is damaged, and every command says that and nothing of a version, whatever its line `rules_version` reads. `run` refuses before it compares its flags with the manifest. `generate` and `mutate` refuse it as the world leaf says (`../world/world-design.md` §5.4, §8.1).
- Given an image and a manifest file, `report` and `check` read no ingress; no command reads an ingress file beside a separate manifest. The function of this leaf that checks an ingress file against a manifest refuses one whose length or SHA-256 is not the manifest's, with `CARD-E-INGRESS-MISMATCH` (65).
- Every image one of them reads, that of `--previous` included, must have the slot count and profile derived from the manifest and a `WORLD.run_tag` that is the manifest's `RUN_TAG` or 0. Any other is refused with the engine leaf's name for it, `CARD-E-IMAGE-FOREIGN` (65), except that `check DIR` counts a kept image of another slot count or profile, which it only compares with, as a failed check (§8). A tag of 0 is that of an image committed before settlement handled any TICK. It is accepted, and the output says that the image carries no run tag, so that nobody takes the match for proven.

**The last recorded state.** Without `--epoch`, `export`, `check` and `report DIR` speak of the last state the run recorded, and an older state must never pass for it. The newest valid image of `sp.a` and `sp.b` is that state when all of this holds:

- `epochs.tsv` has an `epoch` line, and the greatest epoch id of its `epoch` lines, wherever it stands, is the image's. A file that does not exist has no line.
- The first 128 bytes of the image's header, which hold its epoch, cursors and `state_root`, are the header in every `epoch` line of that epoch. The file of another run fails here.
- `epochs.tsv` does not end in an unfinished line that begins like an `epoch` line, with `e`. Such a line was being written for a commit that had closed, so the lines before it do not name the last one. An unfinished `life` line says nothing about a commit and is passed over.

When one of them fails, `export` refuses with `CARD-E-NOT-LAST` and leaves every file as it was, an earlier `export.bin` included. `check` and `report` refuse too, unless the image is older than the last recorded epoch and no line of its own epoch has another header: then they print what they were asked for and exit 1 (§8 and below). The message says which condition failed, and gives the image's epoch, what `epochs.tsv` records and each savepoint file that is not valid. It also names the way out:

- Except in the next case: `run`, which goes on from that image and records what it commits. A process killed between the installation of an image and the end of its line leaves such a directory, and so does a damaged newest image, whose epoch `run` makes again.
- A line of the image's epoch has another header. `run` writes no second line for a recorded epoch, so it does not help; `--epoch ID` takes the image as it is, and `run --fresh` starts over. `report`, which has no `--epoch`, names `IMAGE --manifest FILE` in its place.

Beside a valid image, a complete line that is malformed is refused with `CARD-E-EVIDENCE` and never passed over, since it could be the last one. The line `changed` (§2.2, step 5) is refused there with `CARD-E-CHANGED`. Two valid images of one epoch are `NC-E-INVARIANT` (70), as they are for the engine, with `--epoch` as without.

**Which refusal comes first.** Several of these can hold at once. `export`, `check` and `report DIR` make the first that applies, in this order, and only when none does do they export, judge or report:

1. What needs no image and no `epochs.tsv`: a usage error of the command line (64); then a standard output that cannot be written, `NC-E-IO` (74, above); then for `export` the file to write, as below and in §2.1, and then `command.lock` (75); for `check` and `report` the error of `check_inputs`.
2. `sp.a` or `sp.b` cannot be read, or the memory for it cannot be had: `NC-E-IO` (74).
3. Without `--epoch`, a run keeps working in the directory (below): `CARD-E-LOCKED` (75).
4. `check` and `report`: `sp.a` or `sp.b` is of another run, `CARD-E-IMAGE-FOREIGN` (65). `export` has no manifest to compare with and passes over this.
5. Two valid images of one epoch: `NC-E-INVARIANT` (70).
6. The image to speak of.
   - Without `--epoch`, in this order: no valid image, `NC-E-INPUT-MISSING` (66) when neither savepoint file exists, else `NC-E-SAVEPOINT-INVALID` (65); `epochs.tsv` cannot be read, `NC-E-IO` (74), or is no regular file, `CARD-E-FILE-KIND` (65); it holds a malformed line, `CARD-E-EVIDENCE`, or the line `changed`, `CARD-E-CHANGED` (both 65); the newest valid image is not the last recorded state, `CARD-E-NOT-LAST` (65). Of a malformed line and the line `changed` the one that stands first in the file decides, but bytes that are no UTF-8 text in the complete lines make the whole file malformed, wherever they stand.
   - With `--epoch ID`, when neither savepoint file is a valid image of that epoch, what is wrong with `images/epoch-<ID>.img`, in this order: it does not exist, `NC-E-INPUT-MISSING` (66); it cannot be read, `NC-E-IO` (74); its header page is not valid or its length is another than the header requires, `NC-E-SAVEPOINT-INVALID` (65); under `check` its slot count or profile is that of another run, `CARD-E-IMAGE-FOREIGN` (65); the memory for it cannot be had, `NC-E-IO` (74); its slots are damaged or it is of another epoch, `NC-E-SAVEPOINT-INVALID` (65); under `check` its run tag is that of another run, `CARD-E-IMAGE-FOREIGN` (65).
7. `check`: the image of `--previous` does not exist (66), cannot be read (74), is no valid image or is of another run (65).
8. `check`: `images/` or the latest kept image of an epoch before the judged one cannot be read (74), or that image has the run tag of another run (65). Anything else wrong with it is a failed check and no refusal (§8).
9. `check`: `egress.bin` or `dlq.bin` does not exist (66) or is no regular file (74), `egress.bin` first; then `egress.bin` cannot be read (74).
10. `check`: the image of `--previous` is not of an earlier epoch than the judged one (64). `report`: the stream has no account of the number that `--account` gives (64).

Under `check` and `report` an image older than the last recorded epoch is no refusal: the judgement or the report with exit 1 comes after all of these. Of the refusals for one image the one that its header page gives comes first, as *Reading an image* below orders them: no valid header or another length, another slot count or profile, no memory, damaged slots, another epoch than its name gives, another run tag.

**A sentence that promises a result of `export`, `check` or `report` over a run directory speaks of a directory in which no earlier refusal of this order applies**, here, in §8 and in `proof-specs.md`: for a refusal, none that stands before it; for an export, a judgement, a report, a line printed or an exit code of 0 or 1, none at all. The exception is a sentence that names the earlier refusal itself.

What is wrong with the images comes before `epochs.tsv`, because that file only says which image is the last: where no image can be taken, no evidence helps, and the reader needs to know about the images. `run` and `compare` need the evidence for themselves and judge it before they read an image.

**Beside a run that is alive.** `check` and `report` take no lock, and a run installs an image before it writes its line. They read `epochs.tsv`, then the images, then `epochs.tsv` again. When the two readings differ they start over, at most five times in all, and then refuse with `CARD-E-LOCKED` (75) and say that a run is working there. Two readings are the same when they give the same `life` and `epoch` lines and agree on whether an unfinished line that begins with `e` follows. Two that refuse the file in the same words are the same too: more of it would not change the answer. An image whose line is still missing at both readings is refused like one that a kill left. `export` reads in the same way, although `command.lock` keeps `run` out.

**One epoch by name.** `--epoch ID` of `export` and `check` takes the valid image of that epoch in `sp.a` or `sp.b`, else `images/epoch-<ID>.img`. `epochs.tsv` is not read then, a damaged savepoint file does not change the exit code, and the output names the epoch. An epoch that no file holds is `NC-E-INPUT-MISSING` (66), with the savepoint files that are not valid in the message, since one of them may have held it. A kept file that is no valid image of the epoch in its name is `NC-E-SAVEPOINT-INVALID` (65).

**How `export` writes.** It validates the image it read and writes those bytes to a temporary file in the target's directory, whose links are resolved first, by their text (§2.1). The temporary file is `card-year-export-<process id>-<n>.tmp` with the first `n` from 0 whose name is free. It is opened so that the open fails when anything has that name, a link that leads nowhere included; so nothing that exists is opened, cut or replaced, and two exports never share one. It is synced, read back and validated, and renamed onto the target; then the directory is synced. The target itself is not followed: a link of that name is replaced, and what it leads to is left alone. A command that ends with an error removes its temporary file, and a target that existed stays as it was unless the rename was made. A command that is killed leaves the temporary file; nothing reads it, `--fresh` does not remove it, and it can be deleted. Of several exports to one file the last rename decides, and the file is whole.

**Reading an image.** A file's length says nothing until its header is checked: a sparse file can claim more than the machine has. Every command of this leaf that reads a savepoint file, a kept image or an export first reads the 4,096 bytes of the header page and checks them. The header's `slot_count` gives the length the file must have. A file whose header page is not valid, or whose length is another, is not a valid image, and no memory is taken for it. `check` and `report` also compare the header's slot count and profile with the manifest's at that point, so a sound header of a huge foreign table is refused as foreign. The memory for the rest is asked for in a way that can be refused, and a refusal is `NC-E-IO` (74), as in the engine leaf's image check. The engine reads the pair by itself when `run` restores and exports.

**A damaged savepoint file under `report`.** `report DIR` reports the newest valid image, and a reader must be able to tell when that is not the last state the run committed.

- Each of `sp.a` and `sp.b` that exists and is not a valid image is named on stdout, one line each.
- An image older than the greatest epoch id in `epochs.tsv` is a failed check: the report is printed, and the command names both epoch ids and exits 1.
- An image that is not the last recorded state for any other reason is refused with `CARD-E-NOT-LAST`, and no report is printed.
- A torn file whose commit has no `epoch` line is what a kill during a commit leaves. It is named, and the exit code is 0.
- Where a report is printed in one of these cases, the output names the epoch of the image reported. Otherwise the text holds the report and nothing about files or epochs.

**The scratch directory of a suite.** `attack` runs a suite in `target/tmp/attack-<suite>/` under the current directory and empties it first, because a run directory left by an earlier suite would be found and resumed. Before that it takes an exclusive lock on `target/tmp/attack-<suite>.lock`, without waiting, and holds it until the suite has ended. The lock file lies beside the directory, where the emptying does not reach it. A suite whose lock is held is not run and counts as not done.

That lock is free as soon as the `attack` has died, and a process it started may outlive it. The suite therefore holds a second lock file beside the directory, `target/tmp/attack-<suite>.processes.lock`, and every process it starts gets the open file as its standard input, which none of them reads. The lock belongs to the open file, so it lasts until the last of these processes is gone, whatever locks they take themselves. The lives of `kills` and `barriers` are the exception: they have a pipe there and hold `life.lock` instead (§5.1). The next command of the suite waits for the second lock, and then for every file named `life.lock`, `lock` or `command.lock` at any depth in the scratch directory, one after another. That is enough, because whatever could start another process there held the second lock. Only then does it touch the directory. It waits at most 60 seconds in all; a suite that something still works in is not run and counts as not done, and the message names the lock file. The waits of this section, of §5.1 and of §12.2 are 60 seconds unless `CARD_YEAR_WAIT_S` gives another whole number of seconds, which the tests use.

The scratch directory of a failed suite is evidence, and a refused command must not remove it. Only the suite itself knows its case ids, and some suites know them only once they have made their streams. What can be refused without the suite is refused before the directory is touched: a variable the suites read, `CARD_YEAR_WAIT_S` or `NC_CONFORMANCE_TIMEOUT_S`, that does not hold what it should ends the command with 64, also for a suite that does not use it. With `--case` the command renames the directory to `target/tmp/attack-<suite>.before/` instead of emptying it, and gives the suite an empty one.

- **No case has run** when the suite ends: it refused the id, or could not run, or an error ended it before the first case. The new directory is removed, and the old one gets its name back. Where there was none, there is none afterwards.
- **A case has run**, whatever its result: the new directory stays and the old one goes. It is first renamed to `attack-<suite>.rubbish/` and then removed. A command killed in between leaves a directory under that name, never a half-removed `.before/`; every command of the suite removes such rubbish at its start.
- **An `attack-<suite>.before/` at the start** is what a killed replay left. It holds the older evidence, so a command with `--case` keeps it and removes the unfinished scratch of the killed replay. When that command then runs no case, the older evidence is what gets the name back. A command without `--case` removes both.

Unavailable is never reported as passed. Failed checks are printed to stderr with the value required and the value found.

**The line of a statement.** Amounts are cents, dates `YYYY-MM-DD`:

```
statement account <a> cycle <c> closed <date> due <date> previous <cents> purchases <cents> in <n> postings, new balance <cents>
```

For a version-2 stream the same line continues with `, payments <cents>, minimum due <cents>` and, when the statement carries the mark, ` PAST_DUE`. That mark says that the account missed the minimum of the statement *before* this one (`../rules/rules-design.md` §6.5).

For a version-3 stream `, late fee <cents>, fees this year <cents>, late fee up to <cents>` stands between the minimum and the mark, on the line of every cut statement. The first is `STATEMENT.late_fee`, the fee of the statement period. The second is the year-to-date total of `../rules/rules-design.md` §6.6: the late fees on the account's statements up to and including this one whose closing day lies in the same calendar year. No slot holds it; the report adds it up from the image it reads. The third is the fee that a late payment can cost at most, the greater of `late_fee_first` and `late_fee_repeat` in the manifest (`../rules/rules-design.md` §6.4). It is printed as a plain number of cents like every other amount, and as 0 when both amounts are 0. The statement of cycle 1 of fee case F0 is the line

```
statement account 0 cycle 1 closed 2028-02-01 due 2028-02-24 previous 600000 purchases 0 in 0 postings, new balance 603000, payments 0, minimum due 9030, late fee 3000, fees this year 3000, late fee up to 4100 PAST_DUE
```

The words `, late fee ` stand twice on the line. The fee that was charged is the first, and what follows the second is `up to`.

Version 4 adds nothing to the line. An expiry is no posting and leaves no trace on a statement, and a late clearing is one of its purchases (`NC-GYM-CARD-PROOF-1196`). Neither does version 5: a statement tells nothing of a request limit (`NC-GYM-CARD-PROOF-1242`). Nor does version 6: a statement does not tell who approved a purchase. At version 7 the line is again that of the version before (§17.1). Version 8 adds the rate, the sum of daily balances and the interest (§18.1). Version 9 adds the refunds (§19.1). Version 10 adds nothing: a statement does not tell how a purchase was presented.

**A version-1 stream prints what version 1 defines.** Every line, column and invariant name that belongs to payments appears only where the manifest says version 2 or higher, and what belongs to the late fee only where it says version 3 or higher. The state `EXPIRED`, the flag `AFTER_END` and the invariants V26 to V30 are named only where it says version 4 or higher, and the response code `DECLINED_LIMIT` and the invariants VL1 to VL5 only where it says version 5 or higher (`NC-GYM-CARD-PROOF-1241`), and `STANDIN_APPROVED`, `STANDIN_DECLINED`, the line `advices` and the invariants VS1 to VS6 only where it says version 6 or higher (`NC-GYM-CARD-PROOF-1324`). The state `REVERSED` and the invariants VP1 to VP8 are named only where it says version 7 or higher (`NC-GYM-CARD-PROOF-1456`), and interest and the invariants VI1 to VI6 only where it says version 8 or higher (`NC-GYM-CARD-PROOF-1538`), and refunds and the invariants VR1 to VR8 only where it says version 9 or higher (`NC-GYM-CARD-PROOF-1609`), and presentations and the invariants VF1 to VF4 only where it says version 10 (`NC-GYM-CARD-PROOF-1687`). The text of a version-1 run is therefore the same from any program that follows these rules, whether or not it also knows a later one, and `digest.txt` files stay comparable. The golden test holds four texts to this byte by byte: those of `run`, `report statements`, `check`, up to its last line, and `compare` over `golden` (§3). Four texts over `payments` hold version 2 in the same way, that of `check` with its last line. For the others, only the form is required (§13.2).

### 2.1 The run directory

The engine leaf defines `ingress.bin`, `ingress.manifest`, `sp.a`, `sp.b`, `egress.bin`, `dlq.bin` and `lock` (`../engine/engine-design.md` §5.3). At rules version 21 the engine leaf has `numbers.bin` too (§25.4 there). This leaf adds:

| File | Content |
|---|---|
| `epochs.tsv` | What was committed, line by line (below) |
| `images/epoch-<epoch id>.img` | Copies of committed images, with `--keep-images` |
| `export.bin`, `digest.txt` | The export that `run` or `export` wrote (§2), and the text `run` printed to stdout. `run` writes both also when a check failed, each under its name with `.tmp` appended and then renamed, so a kill leaves the earlier file or the whole new one; `savepoint::export` of the engine does so for the export. A `.tmp` file that a kill left is overwritten |
| `command.lock` | Empty; locked while a command works on the directory |
| `life.lock` | Only in a directory whose lives a kill run or `attack barriers` starts. Empty; locked from before a life's process exists until it is gone (§5.1) |
| `first.manifest` | Beside a successor manifest: the manifest of the first part (`../engine/engine-design.md` §5.8) |
| `base/` | For a mutated fixture: the base stream and its manifest, from which `generate` or `run` made the directory's own stream. It is kept |
| `compare.tmp/` | Scratch of `compare`: a second run over the same stream, from which it takes the images the directory lacks (§9.2). `compare` removes it at its end; one that a killed `compare` left is removed by the next `compare` or by `run --fresh`, both of which refuse it by the rule of §2.3 when it holds anything else |
| `kill-<K>-<M>/`, `kill-at-<16 hex>/` | A kill run: `reference/` and `killed/`, each a run directory whose ingress is a hard link and whose manifest is a copy; `kills.txt`, the kill list; `life-<j>.tsv`, what life `j` observed; `digest.txt`. The digits are the first 16 of the SHA-256 of the plans, each followed by an LF |

**`epochs.tsv`** has the first line `format 1`. Every other line has fields separated by one tab:

```
life   <life> <epoch id> <ingress offset>
applied <life> <version>
epoch  closed|restored <life> <epoch id> <ingress offset> <egress offset> <DLQ offset> <state_root> <header>
changed
```

- The line `changed` says that a run found its files changed at its end (§2.2, step 5). A command that reads the file refuses it; `export`, `check` and `report` first say what is wrong with the images (§2).
- The `life` line is appended when a restore ends and gives the resume point, `0 0` on a fresh start.
- The line `applied` is appended directly after its `life` line by a life that applies another rules version than the manifest's, and by no other (`NC-GYM-CARD-PROOF-1251`). So the file of a run without a change has no such line. A second one for a life, one that names the version of the manifest, one beside a manifest of another version than 5, one beside a successor manifest (`NC-GYM-CARD-PROOF-1408`), or one that does not follow the `life` line of its life is malformed (`NC-GYM-CARD-PROOF-1252`).
- An `epoch` line is appended when a commit closes, marked `closed`. When a restore ends at an epoch that has no line yet, the restoring life appends the line after its own `life` line, marked `restored` (§5.2). An `epoch` line is the evidence that the epoch was committed.
- Offsets are record counts in decimal; `state_root` is 64 and `header` 256 lowercase hexadecimal digits, the first 128 bytes of the savepoint header. The header repeats the epoch id, the offsets and the root. A line in which the two differ is malformed for every reader, so one changed digit cannot turn a later epoch into an earlier one.

**Rules for the files:**

- **Two locks.** `lock` belongs to `start`: it protects the savepoint pair and the sinks from a second pipeline, and is held by the process that runs one. `command.lock` protects the sequence of steps of one command, such as generating and then running, or a whole kill schedule. `generate`, `mutate`, `run`, `compare` and `export` take it on the directory they are given, exclusively and without waiting, and hold it to their end. Both refuse with exit 75, and the kernel releases both when the process dies. `lock` is taken through `lock_dir` of the engine leaf, which locks that file and the run directory itself; `command.lock` is taken here with the same call of the standard library. They must be separate, because a lock belongs to an open file: a command that held the locks of `lock_dir` would make its own `start` refuse, and a kill-run parent every one of its lives. The lives take `lock` through `start` and never `command.lock`.
- **One directory per command.** `run` resolves the symbolic links of its path once, before it takes `command.lock`, and uses the resolved path from then on. A link turned to another directory during the command therefore leads neither its removals nor its results there. `generate`, `mutate` and `run` lock and write only the directory they are given and what lies in it. `mutate` locks its target and not its base, which it only reads and whose hash the world leaf checks. `--from` and `--dir` that name the same path are a usage error (64), judged from the flags before the file system is looked at, so also when nothing exists there. Two paths that lead to one directory once symbolic links are resolved are the same error, found before any lock is taken. The base of a mutated fixture is generated into `base/` inside the target and under the target's `command.lock`; `base/` has no lock file of its own.
- **Plain files.** `run` opens files by their names, so before it takes `command.lock`, and before it changes anything, it judges each name that it will open by the rule of `../engine/engine-design.md` §5.4. A directory in the place of a file gives `NC-E-IO` (74), everything else that does not fit `CARD-E-FILE-KIND` (65).

  | Name | What it must be where it exists | Judged |
  |---|---|---|
  | `command.lock`, `lock` | a plain file | always |
  | `epochs.tsv`, `export.bin`, `digest.txt`, `sp.a`, `sp.b`, `egress.bin`, `dlq.bin`, at rules version 21 `numbers.bin`, and with `.tmp` appended the names of the two images, the export and the digest | a plain file | unless `--fresh` is given |
  | `ingress.bin.tmp`, `ingress.manifest.tmp`, here and in `base/` | a plain file | when the directory holds no manifest |
  | `base/ingress.bin`, `base/ingress.manifest` | a regular file, no link | when the directory holds no manifest |
  | `base` | a directory, no link | when the directory holds no manifest |
  | `images` | a directory, no link | with `--keep-images` or `--check-invariants`, unless `--fresh` is given |
  | `images/epoch-<epoch id>.img` | a regular file, no link | as `images` |
  | `images/epoch-<epoch id>.img.tmp` | a plain file | as `images` |

  Under `--fresh` the results are removed and never opened, so their kind does not matter (§2.3). A life judges `epochs.tsv` and `images/` by the same table before it runs, and `start` the files of the engine leaf.
- "Every file as it was", said of a refusal, allows for one addition: an empty lock file.
- A command that only reads `epochs.tsv` looks at it before it opens it, because the open of a FIFO would wait for a writer, in `export` and `compare` with `command.lock` held. It must be a regular file once links are followed, under any number of names; anything else is `CARD-E-FILE-KIND` (65), and a directory `NC-E-IO` (74).
- The probe opens its files when `start` applies the wrappers, so under `lock`.
- An `epochs.tsv` with another first line or any other malformed complete line is refused with 65, except under `--fresh`. A last line without a newline is what a kill during an append leaves; it is cut off before the next append. A file that is empty after that is begun anew.
- A line that cannot be appended, or an image that cannot be copied, ends the process at once with 74 (§5.2). Evidence that silently stops would read as a pass.
- `export DIR --out FILE` refuses with 64, and leaves nothing behind, not even a lock file, when `FILE` is a name that a run directory **reaches**. The export's rename changes one thing: one name in one directory. So one rule decides, and it speaks of names. A run directory reaches
  1. each name that this section or `../engine/engine-design.md` §5.3 gives a file or directory of it, whether or not anything has that name yet. The temporary names count as well: `sp.a.tmp`, `sp.b.tmp`, `export.bin.tmp`, `digest.txt.tmp`, and the generator's `ingress.bin.tmp` and `ingress.manifest.tmp`. A directory with a finished stream needs neither of the last two; they count all the same, because a rule without an exception is easier to keep and a refusal costs only the choice of another name;
  2. where a reached name is a link, each name that the system passes on the way to the link's end, further links and the end itself included, whether or not anything is there;
  3. where a reached name is a directory or leads to one, every name in that directory, new names included, and so on at any depth.
- How the rule is applied:
  - A path **passes** each directory in which the system looks up a part of it, a name or `..`, and the same holds for the text of each link on the way. A directory that is entered and left at once by `..` is therefore passed. A relative path is taken from the root, so the current directory and those above it are passed too.
  - `FILE` is judged against `DIR` and against every directory that holds an `ingress.manifest` and that the path of `FILE` passes, since each of those is a run directory: those above `DIR`, beside it and inside it, and those that only a link on the path goes through. The names passed on the way to `DIR` count as reached, so a link that `DIR` is given by is not replaced. A run directory that is neither passed nor `DIR` is not looked for.
  - `export.bin` of `DIR` itself, the export's own file, is not reached by its name; that of another run is, because it would then describe the wrong run.
  - `reference/` and `killed/` are entries of a kill directory, which the run around them reaches with every name in it (rule 3). So that such a kept run can be exported into itself, there is one exception, for `FILE` in `DIR` and a run directory other than `DIR`: where that run finds `DIR` as an entry, and no link, of a directory that it lists, it does not reach the names in `DIR` by that. No other way to them is excepted:
    - `DIR` is a directory of the other run by its name: its `images/`, `base/` or `compare.tmp/`, or a kill directory (rule 1). Every name in it is reached, because the other run keeps its own files there. `export` without `--out` still writes `DIR/export.bin`.
    - A link of the other run leads to `DIR`, or to a name in it (rule 2).
    - `DIR` reaches its own names, whatever way leads back to it.
  - Directories are told apart by device and file number, not by path. Each is listed once, which ends every cycle. Names are compared exactly (§13.2). The last name of `FILE` is not followed.
  - **How far the promise goes.** The search goes by text: the paths of `DIR` and `FILE` as they are given, a relative one behind the path of the current directory, and the text of each link it finds. So a refusal is promised for a `FILE` that a run directory reaches on a way of which two things are true, the paths of `DIR` and `FILE` included. No mount gives a directory or a file on it a second path, and the text of every path on it leads to the place that the system goes to. Where one of the two fails, nothing is promised for a file that is reached only on that way, and the export may replace it with exit 0 (§13.2).
    - The first fails for whatever a mount of any kind shows at more than one place, and then for all of its paths alike. The search lists such a directory from one path only, the first it meets, and follows the relative links in it from there.
    - The second fails for a link of `/proc` such as `/proc/<pid>/root`, whose text is not where the system goes, and for a current directory whose path a later mount has covered. Nor is it promised that the export writes at the place that the system goes to: the directory that it writes into is found by text too, with and without `--out`. So a target behind such a link, or named by a relative path in such a directory, is written at the place that the text names, and what has the name there is replaced.
  - One thing is held beside that promise. Where a bind mount shows a directory at two places, and of all paths and links that the search follows only the path of `FILE` goes through one of them, a name in the directory that `DIR` reaches at the other place is refused there too. So `--out` into a bind mount of `images/` is refused like `--out` into `images/`.
  - A link may lead to a directory that holds the run. Then everything in that directory is reached, the whole run included: every `--out` there is refused, but for the exception above, and so is every place that a link in it leads to. `export` without `--out` makes no search and still writes `export.bin`, also when a file of the run is a link to it (§13.2).
  - A directory that cannot be listed, or a name that cannot be looked up, for want of a permission for example, may hide a link to `FILE`. Unless `FILE` is refused already, the command then ends with `NC-E-IO` (74), names the place and leaves nothing behind. Something that does not exist hides nothing, and a chain of more than 40 links, which the system does not follow either, ends there.
  - A kill directory is a name of the two forms in the table above; another name that begins with `kill-` is an ordinary one.
  - Any other name in a run directory is written as asked.
- A target of `export`, the default `export.bin` included, that exists and is neither a plain file nor a link, such as a directory or a pipe, is refused in the same way with 64. So is a `FILE` that ends in `/`, `.` or `..`. The refusal of what exists is not promised where the text of the path leads elsewhere than the system goes (above).
- An image is copied under a temporary name and renamed, so a file in `images/` is complete.
- In a directory without a kill run, the life number is the count of `life` lines before it.
- An existing directory of the same kill run is removed and made again, provided that it holds nothing but what a kill run makes: `kills.txt`, `digest.txt`, the files `life-<j>.tsv`, and `reference/` and `killed/` with nothing in them but what a run directory has, as for `compare.tmp/` in §2.3, and `life.lock`. Anything else is refused with `CARD-E-FOREIGN-FILE` and named, and nothing is removed. A symbolic link in the place of the directory is removed and what it leads to stays. First the command makes sure that no process works in the directory (§5.1); it looks for such files and removes the directory while it holds the locks. So a parent that was itself killed leaves nothing to clean up. A kill run that exits 0 removes `reference/` and `killed/` and keeps the evidence files; any other keeps everything.

### 2.2 What `run` does and checks

1. **Take `command.lock` and find the stream.** The options and world parameters have been validated by then (§2). A directory that holds no `ingress.manifest` holds no stream: `run`, like `generate`, generates the world its flags name, the default world when they name none, and the generator replaces whatever unfinished `ingress.bin` or temporary file it finds. So after a killed `generate --world year`, a plain `run` makes the default world. Before the generator starts, `run` calls `check_limits` of the engine leaf with the slot count of the world it is about to generate, so a world that this process has no memory for is refused before anything is written but an empty `command.lock`. The topology is that of the flags, in a run with `--kill-at` that of the plan with the most stages, the first of several, and in one with `--kill-seed` the engine's default, in which the reference runs, because the plans are drawn only once the stream exists. `start` makes the same check for every process that runs a stream. Once the stream exists, `run` calls `check_inputs` of the engine leaf with its options. That call is its only source of the manifest and its first look at the ingress, so a broken input is reported as `start` would report it. The stream in the directory is the one that is run; when parameters or a fixture were also given and the parameters, the kind or the mutation lines differ from the manifest, it refuses with 65. No command replaces a finished stream; a different one goes into another directory. A directory without a manifest that holds anything of a run, a savepoint image, a sink, an export, a digest, `images/`, `compare.tmp/` or an `epoch` line, has lost its stream; `run`, with `--fresh` as well, refuses it with 65 instead of generating one beside them. An `epochs.tsv` without an `epoch` line records no result and is accepted.
2. **Guard against lost images.** When `epochs.tsv` has an `epoch` line and neither `sp.a` nor `sp.b` exists, `run` refuses with 65 and leaves every file as it was. The engine would treat this as a fresh start and cut both sinks to zero. The message names the two ways on: put the images back, or `--fresh` (§2.3), in whose place `succeed` stands for the second directory of a changed year (§2.4). Sinks that hold records without such a line are accepted, because a kill before the first commit leaves exactly that.
3. **Call `start`** of the engine leaf, with the probe of §5.2 as wrappers. `start` owns the lock, the start checks and the end checks that need no expectation (`../engine/engine-design.md` §5.4, §5.5). It is also given the values to expect:

   | Stream | Last epoch | Egress records | Dead letters |
   |---|---|---|---|
   | well formed | `records_checkpoint` of the manifest | `requests_expected_approved` of the manifest | 0 |
   | edited, with the counts of a well-formed base | `records_checkpoint` of the manifest | the oracle | the oracle |
   | any other | the oracle: epoch id of the last entry of the barrier list | the oracle | the oracle |

   The table holds for every rules version. A payment that is accepted is dropped like any other leg without output, so it counts in neither of the last two columns.

   An `edited` manifest does not say whose counts it carries (`../world/world-design.md` §8.4). `run` takes them for those of a well-formed base when `base_kind` is `well-formed` and `records_checkpoint` is `D + 1`, the number of CHECKPOINTs in every well-formed stream over the `D` days of the manifest's dates. With the counts of a file that lost or gained a CHECKPOINT the number differs, and then it is a count of records and no epoch id. When the file has as many CHECKPOINTs as its base, both choices write the same number.

4. **Check what only this leaf can see**, once `start` has returned:
   - the epochs the probe saw committed are the entries of the barrier list after the resume point, up to the epoch it stopped at when `stop_at_epoch` was given;
   - for a well-formed stream and one edited with the counts of a well-formed base, the barrier list is as long as the manifest's `records_checkpoint`;
   - `records_in = records_out + records_dlq + records_dropped + records_control`;
   - the egress and DLQ offsets in the export header equal the record counts of the two files;
   - `epoch` lines for one epoch agree in every field but the mark and the life, whichever lives wrote them.
5. **Write the results**: `export.bin`, the printed text and `digest.txt`. Where the engine was given a topology, a line that names it is printed first and is not in `digest.txt` (§7). A run after which no image is valid has no digest and exits 1.

   When the text is complete, and before it is printed or `digest.txt` is written, `run` looks at the files once more. It calls `Begun::check` of the engine leaf (`../engine/engine-design.md` §5.5): directory, manifest and ingress are those the command began with, and both sinks are exactly as long as the records the engine counted. Then it compares the epoch id and the `state_root` in `export.bin` with those of the last epoch the run committed, or of the one it resumed from when it committed none; `CARD-E-CHANGED` when they differ. If either comparison fails, the command ends with that error, prints no digest and leaves `digest.txt` as it was; `export.bin` is already the new one. The comparison wins over a failed check and over an error met while the text was made, since both may only be its consequence.

   A sink of another length is found earlier, by `start`, before the next records are appended to it and before the next commit (`../engine/engine-design.md` §5.5). So a run that is killed after such a change leaves no image that counts the damaged part. The next one cuts off what was added, and refuses a sink that is shorter than its image counts.

   A run that refuses for a change, at its end or because `start` did, leaves the damage in the directory. So before the refusal `run` appends the line `changed` to `epochs.tsv`, and every command that reads this file refuses it from then on with `CARD-E-CHANGED` and the advice `card-year run --fresh`, which removes the line with the file. `export`, `check` and `report` first say what is wrong with the images (§2), and with `--epoch` they do not read the file. The line is not written when the path leads to another directory than at the beginning, or when a file could not be read (74).

   The comparisons come after the last reading of the files, so a change that is still there when they are made cannot have entered the digest unseen, but for changed bytes in a sink that keeps its length (N2); neither the comparison before a commit nor the one at the end finds those. They are no promise about a program that writes later, or that puts back what it changed; a byte of `export.bin` that is changed for the reading and then put back is such a case. A life compares in the same way at its end, with the newest image in the place of the export. A life with `--stop-at-epoch` or `--raw` does not: it prepares a directory for a suite that looks at the files itself, and with `--raw` nothing but the engine and the probe is to run.

`card-year run` is therefore stricter than the pipeline: it refuses streams the rules give a meaning to, such as one that does not end in CHECKPOINT and END_OF_STREAM. The suites run those through `assemble` and compare them with the oracle all the same (§10).

The guard depends on `epochs.tsv`. An epoch installed by a life that died before writing its line, and whose images are deleted before the next start, leaves no trace and starts afresh.

### 2.3 Starting a directory over

`card-year run --fresh` is the one way to begin again from the first record. It removes the results of earlier runs, by name and nothing else: `sp.a`, `sp.b`, `egress.bin`, `dlq.bin`, at rules version 21 `numbers.bin`, `export.bin`, `digest.txt`, the temporary files of the savepoint pair, the export and the digest, `images/`, the `compare.tmp/` that a killed `compare` left and, last, `epochs.tsv`; it syncs the directory and then runs as usual. It keeps `ingress.bin`, `ingress.manifest`, `base/`, and the `kill-…/` directories, which are runs of their own, and every file whose name it does not know.

- It refuses before it removes. It calls `lock_dir` and then `check_inputs` of the engine leaf (`../engine/engine-design.md` §5.1), all its flags must agree with the manifest that returns, every epoch id in the list of `--keep-images` must be in the barrier list (else 64), and `check_limits` must find the memory and the threads for the run. An error of any of these functions is reported like an error of `start`. A stream that could not run again keeps its old results, but for a run that the lower bound of `check_limits` lets pass and that then runs out of memory (§13.2). What the next point refuses is looked for last.
- **It removes only what this program makes.** `images/` goes as a whole when it holds nothing but regular files or links named `epoch-<epoch id>.img`, with or without `.tmp` appended; the epoch id is written as the program writes it, a decimal number from 1 without leading zeros. `compare.tmp/` goes when it holds nothing but files that a run directory has: the stream, `lock`, `command.lock`, the results named above, and an `images/` of that kind. When anything else is in either, a directory at the name of a file included, when `images` or `compare.tmp` is a file, or when a directory stands at the name of a file in the run directory, `--fresh` refuses with `CARD-E-FOREIGN-FILE` (65), names it and has removed nothing. A symbolic link at one of these names is removed, and what it leads to stays.
- It holds the `DirLock` of `lock_dir` as well as `command.lock` from before these checks until it has removed the files, and drops the `DirLock` before it calls `start`.
- `epochs.tsv` goes last, so a `--fresh` that is killed halfway leaves a directory that either resumes or is refused, and never one that silently starts over.
- No other command removes a run's results, and none takes this path by itself. Both refusals that need it name it: the guard of §2.2, and that of `start` for an image without a run tag. `run` recognises the second by its code name `CARD-E-IMAGE-UNTAGGED` and adds the command to the message.
- In a directory without a manifest and without results there is nothing to remove: `--fresh` generates the stream its flags name and runs it, as a plain `run` does.
- With `--kill-seed` or `--kill-at` it is a usage error: a kill run works in directories of its own.

### 2.4 The second directory of a changed year

`card-year succeed --from FIRST --dir SECOND` turns a run that stands at a barrier into the first part of a changed year (`../rules/year-change-design.md`, `../engine/engine-design.md` §5.8). The whole of a changed year is then four commands:

```
card-year run     --world standin --rules-version 5 --dir first --apply-rules 5 --stop-at-epoch 29
card-year succeed --from first --dir second --world standin
card-year run     --dir second
card-year compare second --epochs all
```

The first is a run of version 5 and nothing else. It may as well have been killed or have stopped by itself: what counts is its newest savepoint. `--from` names a directory that is only read, but for its lock files.

1. **What is asked.** `--rules-version` is by default the first run's plus 1. The settings of the stream are those of the first manifest. `WORLD` gives the settings that only the newer version has, by a named set, by flags or, without either, by their defaults (`NC-GYM-CARD-PROOF-1394`). A set or a flag that gives a setting of the first manifest another value is a usage error, so is a first manifest that is not `well-formed`, since no generator can go on from an edited stream, so is one of another generator version, whose stream this program could not make again, and so are `--from` and `--dir` that name one directory (`NC-GYM-CARD-PROOF-1395`, `NC-GYM-CARD-PROOF-1396`).
2. **Whether it may change.** The command takes `command.lock` and `lock` of `FIRST`. A `FIRST` that does not exist or has no manifest is `NC-E-INPUT-MISSING` (66). It reads `epochs.tsv` there: with a line `applied` the run has changed its version already, under one manifest, and is refused with `CARD-E-PREDECESSOR` (65); a line `changed` or a malformed one is refused as by every command (`NC-GYM-CARD-PROOF-1442`). Where the file is missing nothing says which version the lives applied, and the refusal is that of a line `applied` (`NC-GYM-CARD-PROOF-1445`). Then it calls `offered_change`, whose refusals end the command: `CARD-E-VERSION` (64) for a pair that is not offered, so for every pair with version 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 20 or 21 and for the default after a first run of version 6, `CARD-E-PREDECESSOR` (65) for a run that cannot be a first part, a finished one among them.
3. **What stands in `SECOND`.** Its two locks are taken now, when it exists. When it holds a successor manifest with the same parameter lines and the same ten lines, there is nothing to do, and the command says so and exits 0 (`NC-GYM-CARD-PROOF-1397`). Any other manifest there is refused with 64. Without a manifest the directory may hold what a killed `succeed` leaves, `ingress.bin`, `first.manifest`, `sp.a`, `egress.bin`, `dlq.bin`, `images/` with the image of `E`, the temporary files of these and the lock files, and is made anew; a file with another name of §2.1 is refused with `CARD-E-FOREIGN-FILE` (65), and nothing is removed (`NC-GYM-CARD-PROOF-1398`).
4. **What is written.** `generate_changed` of the world leaf judges the parameters first: from 4 to 5 a first limit that could stand before `E` is refused with 64 (`NC-GYM-CARD-WORLD-562`). Up to here nothing has been made: a `SECOND` that was not there is still not there (`NC-GYM-CARD-PROOF-1441`). Then it writes the stream; a copy of the image of `E` as `images/epoch-<E>.img`; then `install_change`, whose last step gives the manifest its name (`NC-GYM-CARD-PROOF-1393`). A command that is killed before that leaves no run, and the same command again gives the same bytes (`NC-GYM-CARD-PROOF-1399`). `FIRST` keeps every file as it was (`NC-GYM-CARD-PROOF-1400`).
   The refusals come in the order of these four points (`NC-GYM-CARD-PROOF-1440`).
5. **What is printed.** The lines `first`, with the identity and the version of the first manifest; `change`, with `E`, the number of records and the version; and `identity`, that of the successor manifest (`NC-GYM-CARD-PROOF-1401`).

**The commands over `SECOND`** are those over any run directory, with these differences:

- `run` resumes from the image of `E` in its first life, which appends `life 0 <E> <offset>` and the `epoch` line `restored` as for any restore that finds none (§2.1, `NC-GYM-CARD-PROOF-1402`). A directory that `start` refuses with `CARD-E-PREDECESSOR` ends the command with 65 and a message that names `succeed` (`NC-GYM-CARD-PROOF-1404`). The numbers it passes to `start` are those of the whole stream (§2.2), since the sinks hold the first part too. Where they come from the oracle, `run` gives it the version, the tag and the epoch of the first part, as `compare` does (`NC-GYM-CARD-PROOF-1407`).
- `run --fresh`, `--kill-seed` and `--kill-at` begin at record 0 and are refused with 64 under a successor manifest, with a message that names `succeed` (`NC-GYM-CARD-PROOF-1403`). To begin the second part again, remove the directory and make it again. Every other message that would name `--fresh` as a way out names `succeed` under a successor manifest, and beside it the other ways out as under an ordinary one (`NC-GYM-CARD-PROOF-1439`).
- `check`, `report` and `compare` take the image of `E` as one of the first part: its tag is the first one, and it is judged and printed with the older version (`NC-GYM-CARD-PROOF-1405`). `check` over a later image judges VS1 and VS6 with the bounds of the rules leaf (`NC-GYM-CARD-PROOF-1406`). A planted table for each of the two shows it (`NC-GYM-CARD-PROOF-1443`).
- `compare` gives the oracle the version, the tag and the epoch of the first part and compares every byte of every requested barrier from `E` on. With `--epochs all` these are the ones requested: the directory never had those before `E`, the command prints how many they are, and it exits 0 when nothing differs (`NC-GYM-CARD-PROOF-1436`). A `LIST` may name one of them; it is then an epoch without an `epoch` line, named and ended with 2 (§9.2). Where it needs a second run in `compare.tmp/`, that run begins with `images/epoch-<E>.img` and both sinks cut to their length at `E` (`NC-GYM-CARD-PROOF-1407`). A comparison that needs this image and does not find it ends with 2.
- `run --check-invariants` and `--keep-images all` count from `E` as well: the second part has done all that was asked when every barrier from `E` on was checked or kept (`NC-GYM-CARD-PROOF-1437`, `NC-GYM-CARD-PROOF-1438`). A run from `E` to the end in one life with both flags, and `compare --epochs all` after it, exit 0 (`NC-GYM-CARD-PROOF-1444`).

## 3. Streams

Every stream comes from the world leaf: from `generate`, from `mutate`, or from an edit whose manifest the world leaf writes with the kind `edited`.

| Name | Stream |
|---|---|
| `golden` | `slice` with `A = 24` and bursts on 50 account-days per 1,000. One whole month, well formed |
| `hostile` | `golden` with every mutation kind of the world leaf applied twice |
| `hostile-<kind>` | `golden` with one mutation kind applied three times, so that a failure points at that kind |
| `short` | Well formed and small, for suites that run a stream hundreds of times. `A = 24`, `N = 64`, 8 days, the last day 2028-01-08, a settlement step every 4 hours, bursts on 100 account-days per 1,000, cycle days 5 to 7. It has 9 epochs, and its first statements are in epoch 6 |
| `hostile-short` | `short` with every mutation kind applied once |
| `dense` | Well formed. `A = 200`, `N = 128`, 3 days, one settlement step per day, a burst on every account-day. Its largest window exceeds 4,096 records |
| `dense-hostile` | `dense` with 200 applications of `corrupt_record`, so that dead letters fall into large windows |
| `slice` | The world leaf's default world, which `card-year run` uses without arguments |
| `payments` | The world leaf's set `payments`, its small world of rules version 2. Well formed; at least three statements for some account, 29 February in its range |
| `hostile-payments` | `payments` with every mutation kind of version 2 (`mutation_kinds(2)`, which includes those of version 1) applied once |
| `hostile-payments-<kind>` | `payments` with one mutation kind applied three times, for each kind that version 1 does not have, such as `hostile-payments-payment_flood` |
| `fees` | The world leaf's set `fees`, its small world of rules version 3. Well formed; twelve cycles, late fees of every kind |
| `hostile-fees` | `fees` with every mutation kind of version 3 (`mutation_kinds(3)`) applied once |
| `expiry` | The world leaf's set `expiry`, its small world of rules version 4. Well formed; a term of three days, one purchase in five never cleared |
| `hostile-expiry` | `expiry` with every mutation kind of version 4 (`mutation_kinds(4)`) applied once |
| `hostile-expiry-clearing_after_expiry` | `expiry` with the one mutation kind that version 3 does not have applied three times |
| `limits` | The world leaf's set `limits`, its small world of rules version 5. Well formed; a year of 366 days, request limits set from August on |
| `hostile-limits` | `limits` with every mutation kind of version 5 (`mutation_kinds(5)`) applied once |
| `hostile-limits-<kind>` | `limits` with one mutation kind applied three times, for each of the seven kinds that version 4 does not have, such as `hostile-limits-limit_changed` |
| `standin` | The world leaf's set `standin`, its small world of rules version 6. Well formed; eleven weeks, issuers that fall silent, approvals by the network and their advices (`NC-GYM-CARD-PROOF-1326`) |
| `standin-noon` | `standin` with a CHECKPOINT after each TICK, those off midnight included, numbered anew (`NC-GYM-CARD-PROOF-1329`) |
| `hostile-standin` | `standin` with every mutation kind of version 6 (`mutation_kinds(6)`) applied once (`NC-GYM-CARD-PROOF-1327`) |
| `hostile-standin-<kind>` | `standin` with one mutation kind applied three times, for each of the eleven kinds that version 5 does not have, such as `hostile-standin-advice_lost` (`NC-GYM-CARD-PROOF-1328`) |
| `changed-limits` | A changed year from version 4 to 5: the set `limits`, changed at the CHECKPOINT of 15 July, 197 (`NC-GYM-CARD-PROOF-1409`) |
| `changed-standin` | A changed year from version 5 to 6: the set `standin`, changed at the CHECKPOINT of 29 January, 29 (`NC-GYM-CARD-PROOF-1410`) |
| `changed-noon` | The same with a CHECKPOINT after each TICK in both parts, changed at that of 31 January at noon, 62 (`NC-GYM-CARD-PROOF-1411`) |

The last three are pairs of directories and no streams: a first run and the second directory made from it (§2.4). `--fixture` does not name them, because it names one directory. The suites make them. The allocation test takes the second part of `changed-standin` too, with the TICK that levels (`NC-GYM-CARD-PROOF-1432`).

The suites also run the world leaf's set `year`, its full year of rules version 2. It is a world set and no fixture: `--world year` names it, and `--fixture year` is refused with 64 like any unknown name.

The fixtures from `golden` to `dense-hostile` are version-1 streams, and "every mutation kind" means for them every kind the world leaf offers for version 1 (`mutation_kinds(1)`). They keep the `seed` of the set `slice`. Every mutated fixture of any version is a single `mutate` request under mutation seed 1. `short` and `hostile-short` are therefore the two reference streams whose digests the world leaf pins (`../world/world-design.md` §3.4), and a change to either has to be made in both leaves.

Tests assert what the attacks need: `golden` and `short` each have a `slot_count` above 1,024 (two Merkle chunks or more) that is not a multiple of 64 (the slot region has a zero tail); an image of `short` holds a statement at epoch 6 and none at epoch 5; and the largest window of `dense` holds more than 4,096 records. A window that size fills the largest batch and overflows the largest ring of §7.

A fixture's name stands on the command line and in the name of the default directory. No manifest holds it: a manifest gives the parameters and, for a mutated stream, the kinds, counts and seed of the mutation. `--fixture payments` and `--world payments` therefore name the same stream and the same directory.

**Pinned streams.** A fixture's name says what it is made from, not which bytes result. A test holds the ingress hashes of `short`, `hostile-short`, `hostile`, `dense` and `dense-hostile` as literals, and one SHA-256 over the 33 ingress hashes of `hostile-<kind>`. The hash of `golden` is among the goldens. So a change to the generator or to a mutation that alters a version-1 stream fails a test, also where no golden exists. A test also holds as literals the digests that `card-year run` prints for the sets `slice` and `payments`, and requires `gym/card-year/README.md`, which shows both, to hold them.

**Coverage floor.** Digests of empty outputs compare equal. A test therefore asserts that `golden` and `short` each contain every record kind; the response codes `APPROVED`, `DECLINED_FUNDS` and `UNLOGGED`; the approval states `OPEN`, `CLEARED` and `DECLINED`; and a statement. A second test asserts that `hostile` and `hostile-short` each contain every dead-letter reason from 1 to 11, every response code, both approval flags and a `recon_breaks` above 0.

`payments` has a floor of its own, because a stream in which everybody pays in full tests little. Only statements that ask for a minimum above 0 count, since an account that owes nothing passes every due test. It holds a due test that finds exactly the minimum, one that finds less, and one that finds nothing; a minimum above 2,500, which is a percentage, and one below, which is the whole balance; a payment credited by the step that closes the due day of a statement of its own account, and one credited by the step after; the same two around the cut of a statement, where the account's statement directly before the one cut is the one that asks for a minimum; two payments of one account in one window; a credit balance; and, at its end, a mark on a statement and a mark still on the ledger. All of this is read from the pipeline's images. `hostile-payments` holds a payment that is dead-lettered and one whose number has been overtaken.

`hostile-fees` has a floor as well, because every well-formed stream leaves `LEDGER.payments_owed` 0 and would pass a program that knows nothing of it (`../rules/rules-design.md` §9). It holds at least one payment that is taken out of turn and at least one that is lost because its number is more than five below the highest, both by the definition of V22 and so read from the stream alone; and an image with a `payments_owed` other than 0.

The two mutated fixtures of version 4 have a floor for the same reason: a well-formed stream has no clearing after an expiry, and would pass a program that does not post one. `hostile-expiry` and `hostile-expiry-clearing_after_expiry` each hold, at their last barrier, at least one approval that is `EXPIRED`, has a `posted` other than 0 and carries `AFTER_END` (`NC-GYM-CARD-PROOF-1219`, `NC-GYM-CARD-PROOF-1220`). What `expiry` itself has to hold is required by the world leaf (`../world/world-design.md` §2.6).

The mutated fixtures of version 5 have a floor because a well-formed stream leaves out what a limit has to withstand. `hostile-limits` holds a dead-lettered `LIMIT_SET`, an accepted one for an account that is limited already with another value, and one that stands before the opening of its account (`NC-GYM-CARD-PROOF-1262`). `hostile-limits-request_repeated_after_limit` holds a leg from before a limit that is counted after it (`NC-GYM-CARD-PROOF-1263`). What `limits` itself has to hold is required by the world leaf (`../world/world-design.md` §2.7).

The streams of version 6 have three floors. `standin-noon` is there because every barrier of `standin` has counters of 0 (`../rules/stand-in-design.md` §10). It must hold a barrier with a counter above 0 on which a later answer depends: an oracle that goes on from that table with the counters set to 0 gives another response before the next barrier (`NC-GYM-CARD-PROOF-1330`). The two Python models find 34 of its 151 barriers with a counter above 0, and 2 on which an answer depends. That is few, so the claim that the counters survive a stop rests on the aimed kills of §9.8 and not on this stream. `hostile-standin` holds an advice that is dead-lettered, one that comes twice, one before its request and one for a request the issuer answered (`NC-GYM-CARD-PROOF-1331`). `hostile-standin-advice_lost` ends with an approval without the advice that `standin` has for it (`NC-GYM-CARD-PROOF-1332`).

The changed years have floors of their own (`NC-GYM-CARD-PROOF-1412`, `NC-GYM-CARD-PROOF-1413`, `NC-GYM-CARD-PROOF-1414`): what stands open at the change has to matter after it. The Python model finds, with "at `E`" for the table there:

| Year | Requests after `E` | Late ones | Request limits half used at `E` | Requests refused at one of these in the same cycle | Holds open at `E` and cleared after it | Holds open at `E` that expire | Late fees of the running cycle at `E` | Barriers after `E` with a counter above 0 |
|---|---|---|---|---|---|---|---|---|
| `changed-limits` | 1,723 | 0 | 0 | 0 | 10 | 6 | 1 | 0 |
| `changed-standin` | 963 | 165 | 1 | 5 | 18 | 15 | 3 | 0 |
| `changed-noon` | 896 | 159 | 0 | 0 | 23 | 11 | 3 | 23 |

`changed-limits` cannot have a limit at `E`, since the generator sets none before it. `standin-noon` remains what it was, with its weak claim, and says nothing about a change. `changed-noon` does not replace it: it is there for a change in the middle of a day, with late requests before the first TICK and accounts that make none until the next barrier.

When a fixture misses the floor its parameters or its seed change, never the floor. The floor asks for situations and never for a number of records, so a world can be tuned without touching it.

**Goldens.** `gym/card-year/fixtures/golden/` and `fixtures/hostile/` commit `ingress.sha256`, `egress.sha256`, `dlq.sha256`, `export.sha256` and `digest`, in lowercase hexadecimal. The outputs are not committed. A separate ingress digest tells a changed generator from a changed pipeline. Goldens are rewritten only by `card-year attack matrix --write-golden`, which does not compare with the old ones and refuses unless all cells of the matrix at the scale it runs at (§7) agree with each other and the oracle agrees at every barrier of the new output (§9). A cell or an oracle that ends with an error counts as a refusal. All files are written and synced beside the old ones before the first is renamed, and a rename that fails puts the old ones back; a loss of power between two renames can still leave both kinds, which the next golden test reports. A golden file that is missing fails every case of the matrix over its fixture: nothing the suite ran itself takes its place. The commit that changes them names the rule or generator change that caused it.

**Texts of version 1.** `fixtures/golden/` also commits `stdout.txt`, `statements.txt`, `check.txt` and `compare.txt`: what a fresh `run` of `golden` prints to stdout, and after it `report statements`, `check` and `compare --epochs all` over its directory. The output of `check` is its text followed by the line `judged` (§8), which the program of that text does not print; the other three are equal to theirs. They come from a program that knows rules version 1 alone, of the revision that the file `texts-from.txt` beside them names. A text made by a program that also knows a later version would prove only that the program agrees with itself. No command writes these files, `--write-golden` included. A commit that changes one gives the reason.

**Texts of version 2.** `fixtures/payments/` commits the same four texts for the fixture `payments`, with a `texts-from.txt` of its own. They come from a program that knows the rules versions 1 and 2 alone, so they show that the late fee changes no byte of what these four commands print for `payments`. That program prints the line `judged`, so the output of `check` equals its text as well. The rules above on who writes them hold here too.

Version-2 streams have no goldens. The oracle judges them at every barrier, and the payment cases of §9.3 carry their expected values in the text of this document.

**Which suite runs over which stream.** Each scale adds to the one before it.

| Suite | `fast` | `release` adds | `long` adds |
|---|---|---|---|
| `kills` | `short`, `hostile-short`: 3 seeds each with 25 kills; `hostile-payments`: 1 seed with 25 kills; the fixed plans of §5.5; the stream of payment case P2: the fixed plans and `P2-uncredited` | 20 seeds, and `golden` and `hostile` as well; `payments`, `hostile-payments`: 5 seeds | 100 seeds; `slice` under 300 kills; `year` under 100 kills, and its last barrier compared with the oracle |
| `barriers` | `short`: epochs 1, 2, 3, the first with a statement, the last; one epoch of `hostile-short` (§5.6); headers torn at every eighth byte | every epoch of `short`; headers torn at every byte | every epoch of `golden` and `hostile`; the full product of §5.6 |
| `sim` faults | `short`; headers torn at every eighth byte | `hostile-short`; headers at every byte; crashes in restarted runs | `golden`, `hostile` |
| `sim` stalls | `dense-hostile` in the partitions `3`, `2,1`, `1,1,1` | the partition `1,2` | `hostile` |
| `power` | `short`, `hostile-short`; restarted runs of both; 3 mixed cases per cut | 8 mixed cases | 64 mixed cases |
| `errors` | `hostile-short`, `hostile-short-v2` (§6.6); restarted runs of both; the file size limit, `/dev/full` and the three cases of an unsynced image (B-072); after each error the storage either works again or keeps failing, in turn | `short`, `short-v2`; both continuations of each error | every case in all four partitions |
| `matrix` | `golden`, `hostile`, `dense`, `hostile-payments`, 21 cells each (§7) | `golden`, `hostile`, `dense`, `dense-hostile`, `payments`, `hostile-payments` in full | `slice` |
| `invariants` | `golden`, `hostile`, `payments`, `hostile-payments`; one killed run of `hostile-short` | each `hostile-<kind>` and `hostile-payments-<kind>`, `dense` | `slice` |
| `oracle` | `short`, `hostile-short`, `golden`, `hostile`, `dense`, `payments`, `hostile-payments`, every barrier; the payment cases and `calendar` (§9.3); `golden` and P0 at the rules versions 1 and 2 | each `hostile-<kind>` and `hostile-payments-<kind>`, `dense-hostile`; `slice`, last barrier; three more seeds each of `slice` and `payments`, every barrier | `slice`, every barrier; ten more seeds each of `golden` and `payments`; `year` and two more seeds of it, every barrier (§9.2) |
| `determinism` | `short`, `hostile-short`, `payments`; `hostile-short` in the partition `1,1,1` as well | `golden` | `slice` |
| `engine` | `short`, `hostile-short` for the DLQ halves, the same at every scale | — | — |
| `external` | `hostile`, `dense`, the same at every scale; not part of `all` | — | — |
| `mutants` | — | — | the workspace |

**Version-3 streams in the suites.** They join where the late fee or an owed payment number can go wrong in a way that no stream of version 2 shows:

| Suite | `fast` | `release` adds |
|---|---|---|
| `oracle` | `fees`, `hostile-fees`, every barrier; the fee cases, the cases of overtaken payments, `calendar-fees` and the comparisons of versions 2 and 3 (§9.4) | — |
| `invariants` | `fees`, `hostile-fees` | — |
| `kills` | the stream of fee case F0: the fixed plans and `F0-aimed` (§9.4) | — |
| `matrix` | — | `fees` in full |
| `determinism` | — | `fees` |

`long` adds nothing. The other suites run no version-3 stream (§13.2). Which fees `fees` has to hold is required by the world leaf, beside the parameters that bring them about; no version-3 stream has goldens or texts.

**Version-4 streams in the suites.** They join where a hold that ends by time can go wrong. The fixture `expiry` is the world leaf's set of that name (`NC-GYM-CARD-PROOF-1216`), `hostile-expiry` is that stream with every mutation kind of version 4 applied once (`NC-GYM-CARD-PROOF-1217`), and `hostile-expiry-clearing_after_expiry` is that stream with the kind of that name alone, applied three times (`NC-GYM-CARD-PROOF-1218`):

| Suite | `fast` | `release` adds |
|---|---|---|
| `oracle` | `expiry`, `hostile-expiry`, every barrier (`NC-GYM-CARD-PROOF-1221`); the expiry cases and the comparisons of versions 3 and 4 (§9.5) | `hostile-expiry-clearing_after_expiry`, every barrier (`NC-GYM-CARD-PROOF-1222`) |
| `invariants` | `expiry`, `hostile-expiry` (`NC-GYM-CARD-PROOF-1203`) | `hostile-expiry-clearing_after_expiry` |
| `kills` | the stream of expiry case L26: the fixed plans and `L26-aimed` (§9.5) | `expiry`: 3 seeds with 25 kills each (`NC-GYM-CARD-PROOF-1227`) |
| `matrix` | — | `expiry` in full (`NC-GYM-CARD-PROOF-1228`) |
| `determinism` | — | `expiry` (`NC-GYM-CARD-PROOF-1229`) |

`long` adds nothing, and the other suites run no version-4 stream (§13.2). The seeded kills are there because a hold in `expiry` lives through three commits or four: nearly every kill falls between an approval and its expiry. No version-4 stream has goldens or texts.

**Version-5 streams in the suites.** They join where a count that lives in the table can go wrong, and where a fourth operator can. The fixture `limits` is the world leaf's set of that name (`NC-GYM-CARD-PROOF-1259`), `hostile-limits` that stream with every mutation kind of version 5 applied once (`NC-GYM-CARD-PROOF-1260`), and each `hostile-limits-<kind>` that stream with one new kind applied three times (`NC-GYM-CARD-PROOF-1261`):

| Suite | `fast` | `release` adds |
|---|---|---|
| `oracle` | `limits`, `hostile-limits`, every barrier (`NC-GYM-CARD-PROOF-1264`); the limit cases and the comparisons of versions 4 and 5 (§9.6) | each `hostile-limits-<kind>`, every barrier (`NC-GYM-CARD-PROOF-1265`) |
| `invariants` | `limits`, `hostile-limits` (`NC-GYM-CARD-PROOF-1266`) | each `hostile-limits-<kind>` |
| `kills` | the stream of the limit case Y1: the fixed plans and `Y1-aimed` (§9.6) | `limits`: 3 seeds with 25 kills each (`NC-GYM-CARD-PROOF-1267`) |
| `matrix` | `limits`, 25 cells (§7) | `limits` in full (`NC-GYM-CARD-PROOF-1268`) |
| `determinism` | — | `limits` (`NC-GYM-CARD-PROOF-1269`) |
| `change` | the streams of Y1 and Z (§9.7) | `limits`, changed at three barriers; at `long`, at every offered one |

`long` adds nothing but what the last row says, and the other suites run no version-5 stream (§13.2). `matrix` runs one in the merge gate, unlike at versions 3 and 4, because version 5 changes the chain and not only what settlement computes. No version-5 stream has goldens or texts.

**Version-6 streams in the suites.** They join where the books of two parties can come apart, and where a counter that lives for a day can be lost:

| Suite | `fast` | `release` adds |
|---|---|---|
| `oracle` | `standin`, `standin-noon`, `hostile-standin`, every barrier (`NC-GYM-CARD-PROOF-1333`); the stand-in cases and the comparison of versions 5 and 6 (§9.8) | each `hostile-standin-<kind>`, every barrier (`NC-GYM-CARD-PROOF-1334`) |
| `invariants` | `standin`, `standin-noon`, `hostile-standin` (`NC-GYM-CARD-PROOF-1335`) | each `hostile-standin-<kind>` |
| `kills` | the streams of the stand-in cases S41 and S64: the fixed plans and the aimed ones (§9.8) | `standin-noon`: 3 seeds with 25 kills each (`NC-GYM-CARD-PROOF-1336`) |
| `matrix` | `standin`, 25 cells (§7) | `standin` in full (`NC-GYM-CARD-PROOF-1338`) |
| `determinism` | — | `standin` (`NC-GYM-CARD-PROOF-1339`) |

`long` adds nothing, and the other suites run no version-6 stream (§13.2). The seeded kills run over `standin-noon` and not over `standin`, and fail when no life was resumed from an image with a counter above 0, or none from one with an approval that waits for its advice (`NC-GYM-CARD-PROOF-1337`). No version-6 stream has goldens or texts.

**Changed years in the suites.** They join `change`, which makes both directories of each (§9.9), at `fast` with the streams of the worked examples, `changed-standin` and `changed-noon`, and from `release` on with `changed-limits` as well. `invariants` judges every barrier of them (`NC-GYM-CARD-PROOF-1429`), and `matrix` runs the second part of `changed-standin` in full from `release` on (`NC-GYM-CARD-PROOF-1430`). The other suites run none (§13.2).

## 4. The digest

```
digest = SHA-256( "nanocrick card-year digest 1\n"
                  || u64le(len(egress)) || egress
                  || u64le(len(dlq))    || dlq
                  || u64le(len(export)) || export )
```

`egress` and `dlq` are the bytes of the two sink files and `export` the bytes `savepoint export` writes for epoch `E`; lengths are in bytes, `u64le` is eight little-endian bytes, and the first line, the same for every rules version, is 28 characters of ASCII and one LF, 29 bytes. The lengths keep bytes from moving between files unnoticed.

`run` prints to stdout, in this order and with the digest as the last line:

```
identity   <64 hex>
rules      <R>                                        from rules version 2 on
stream     <records> records, <E> epochs, <ticks> ticks
start      fresh | resumed from epoch <epoch id> at record <offset>
responses  <name>:<count> …
advices    <count> by the network, <count> without an advice  from rules version 6 on
presentations  proven:<count> claimed:<count> refused:<count>  from rules version 10 on
states     <name>:<count> …
flags      <name>:<count> …
statements <count> cut
balances   <cents> posted, <cents> held
payments   <cents> credited, <cents> waiting          from rules version 2 on
minimums   <cents> due, <count> missed                from rules version 2 on
fees       <cents> charged, <cents> not on a statement  from rules version 3 on
interest   <cents> on <n> statements                  from rules version 8 on
refunds    <n> for <cents>, above their purchase <n>, of a purchase never charged <n>, rejected <n>  from rules version 9 on
world      recon_breaks:<count> ticks_ignored:<count>
egress     <records> records  <sha256>
dlq        <records> records  <sha256>  <reason>:<count> …
export     epoch <epoch id>, <bytes> bytes  <sha256>
checked    <n> of <E> epochs [incomplete, exit 2]     only with --check-invariants
skipped    <invariant> (evaluated at <n>), …          only when an invariant was evaluated at fewer epochs than that
kept       <n> of <m> images                          only with --keep-images
digest     <64 hex>
```

Each label is padded to 11 characters. Names are those of the rules leaf in the order of their codes, reasons are numbers in ascending order, and a count of 0 is printed: the reasons 1 to 11 always, and any other that is found. At rules version 4 and higher the line `states` therefore ends with `EXPIRED`, which from version 7 on `REVERSED` follows (`NC-GYM-CARD-PROOF-1455`), and the line `flags` with `AFTER_END`, each with its count (`NC-GYM-CARD-PROOF-1194`), and in an offer stream the line `flags` with `IN_OFFER` behind it (`NC-GYM-CARD-PROOF-2174`); below version 4 neither `EXPIRED` nor `AFTER_END` is printed (`NC-GYM-CARD-PROOF-1195`). From rules version 5 on the line `responses` has `DECLINED_LIMIT` with its count between `DECLINED_NO_ROUTE` and `UNLOGGED` (`NC-GYM-CARD-PROOF-1240`), and `report decisions` prints that name for the code 5 (`NC-GYM-CARD-PROOF-1243`). From rules version 6 on `STANDIN_APPROVED` and `STANDIN_DECLINED` follow it, with their counts (`NC-GYM-CARD-PROOF-1321`), and `report decisions` prints these names for 6 and 7 (`NC-GYM-CARD-PROOF-1322`). A line `advices` then says how many approvals the network gave and for how many of them no advice has come (`NC-GYM-CARD-PROOF-1323`). The second number counts open items: an issuer would have somebody look for each of them, and an old one more than a young one. The program cannot say which of them were lost and which are still on their way, so it does not call them a failure. No line counts limits: how many a stream sets is in its manifest. The approvals counted are the approval slots with a non-zero byte. Square brackets mark what is printed only when it applies, and are not printed themselves: `incomplete, exit 2` follows on the line `checked` when fewer than `E` epochs were checked. Under a successor manifest `E` stands there for the number of barriers from `change_epoch` on (§2.4). The line `skipped` names, in the order of their names, the invariants that were not evaluated at every epoch the line `checked` counts, each with the number of epochs at which it was (§8). `ticks` counts every record with the `status_flag` of a TICK. A kill run prints its kill list before these lines, which are then those of the finishing life.

- **`payments`.** *Credited* is what settlement has taken off the accounts' balances: the payments on all cut statements and those of the open cycles. *Waiting* is what has arrived since the last settlement step, the sum of `payments_window` over the ledgers. From version 3 on that is 43 bits of its six bytes, and the owed numbers beside it are no money and enter no line. It is 0 at the end of a well-formed stream.
- **`minimums`.** *Due* is the sum of the minimum payments of all cut statements. *Missed* counts the marks on statements and those still on a ledger. A mark moves from the ledger to the next statement, so each missed minimum counts once.
- **`fees`.** *Charged* is the sum of the late fees on all cut statements and of those the ledgers still hold for the open cycles; *not on a statement* is the second part alone. With this line the posted balances can be accounted for: purchases posted, minus payments credited, plus fees charged.
- **`rules`** is absent from the text of version 1, whose first lines are `identity` and `stream`. `report summary` prints the lines from `responses` to `world`, so the lines on payments and fees and not `rules`.

The lines from `responses` to `world` are read from the export, not from counters of the run. Two runs of one stream with the same topology print the same text except for the lines `start`, `checked`, `skipped` and `kept`.

**What an equal digest shows:** the two runs wrote the same egress and dead letters, and ended with the same bytes in every slot and the same cursors. The WORLD slot carries the run tag, so runs of two manifests have different digests even when nothing else differs.

**Dead letters and CRCs.** A dead letter keeps the CRC of the record as it arrived, while its reason and operator index are rewritten. So it never passes its own CRC check, by design, and no command or test here checks one. Egress records do carry a valid CRC.

**What it does not show:** that the output is right (§8, §9); that a restarted run used its savepoint, since a replay from record 0 gives the same digest (§5.5); or that anything happened (the coverage floor, §3).

## 5. The kill schedule

### 5.1 Parent and lives

`card-year run --kill-seed K --kills M` (default `M = 25`, from 1 to 10,000; a stream with an empty barrier list is a usage error):

1. runs `reference/` uninterrupted, in a child process with the default topology, and keeps its digest and `epochs.tsv`;
2. runs `killed/`: for life `j = 0 … M-1` it derives a plan (§5.3), prepares the directory, starts a child that carries the plan out, and checks the kill (§5.5); then it starts life `M`, whose plan is to finish, and which must reach END_OF_STREAM. The first kill that did not land or failed a check ends the run, since later plans build on the survivor;
3. compares the digest with the reference's, and requires the same `E` distinct epochs with the same offsets and `state_root` in both `epochs.tsv` files. This compares the state at every barrier, not only at the end;
4. prints the kill list, then the lines of §4 for the finishing life, and writes both to the kill run's `digest.txt`.

The parent holds the barrier list. It starts each life in a process group of its own. The suite `barriers` starts its lives in the same way, and what follows holds for both.

**A life that hangs.** A life is stopped only for standing still. How long it runs does not matter; slowness matters only where one silent stretch gets longer than the limit below. The parent looks once a second at the files of the life's run directory, subdirectories included. A file that appeared, went away or changed its size, its modification time or its inode is progress. When no look has found progress for the length of the *quiet limit*, the parent kills the process group, and the life counts as hung, which is a failure. The message names the limit and the directory, and says that no file there changed for that long. The time is counted in looks, so no clock is read.

| Lives | Quiet limit |
|---|---|
| of the command, and of the suites at `release` and `long` | `nc_conformance::cell::time_limit()`: 900 s unless `NC_CONFORMANCE_TIMEOUT_S` gives another number |
| of `kills` and `barriers` at `fast` | 300 s |
| of the schedule over `year` in `kills` | 3,600 s |

A sound life also has stretches in which it writes nothing: it hashes the ingress, has the oracle work out what to expect of an altered stream, waits for a sync, or computes the digest. The limits are meant to lie far above these. Over a stream so long that they do not, `NC_CONFORMANCE_TIMEOUT_S` raises the limit of the command.

**A life whose parent is gone.** Ctrl-C reaches only the parent, since each life has a process group of its own, and `SIGKILL` ends only the process it is sent to. Two things keep a life that is left over from harming the next command:

- **It ends itself.** The parent holds the write end of a pipe that is the life's standard input, and never writes to it. The kernel closes the pipe when the parent is gone, however it ended. A thread of the life waits for that and sends its own process `SIGKILL`, so the directory is left as by any other kill. The parent asks for this with the environment variable `CARD_YEAR_PARENT=stdin`; a life started without it does not look at its standard input. While the parent lives the thread does nothing, so it moves no planned kill. The parent has to take the write end out of the child's handle, because the standard library closes it before it waits for a child.
- **Its directory is not touched while it lives.** The parent locks `life.lock` in the run directory and hands the open file to the life as its standard output, which a life does not use. The lock belongs to the open file, so the life holds it from the moment it exists, before it has run any code, and the kernel frees it when the process is gone. An unlock through any copy of the handle would free it for the life as well, so the parent unlocks only after it has waited for the life. It then does so explicitly: another process that the parent is starting at that moment holds a copy of the handle until it runs its own program. A parent that finds `life.lock` held waits for it as below. The locks that `start` takes are not enough: a life whose parent died just after starting it does not have them yet.

A kill run that finds a directory of its own name first takes the lock on every file named `life.lock`, `lock` or `command.lock` in it, at any depth, so also those of a kill run that a user started in `killed/`. It waits for the holders, at most 60 seconds in all, and holds the locks until it has looked for what no kill run makes (§2.1) and has removed the old directory. Once it holds them all it lists the directory again, and goes on until the list has not grown. A lock on a file that was removed keeps nobody out, so after every wait the device and the inode of the open file are compared with those at its path, and the file is opened again when they differ. `life.lock`, `command.lock` and the locks of a suite are taken in the same way. If one is still held then, it refuses with `CARD-E-LOCKED` (75), names the run directory, and leaves everything in place. The function that makes a kill run does this, so it holds for the suites too.

### 5.2 The probe

The probe wraps the engine's `FsStorage`, `FileSource`, two `FileSink`s and the settlement handler, through the trait `Wrappers` of the engine leaf. All wrappers share one state and forward every call unchanged. Three trait methods, `sidecar_offset`, `restore_sidecar` and `start_writeback`, have default bodies: a wrapper that omits one compiles and silently changes the run, so all are forwarded. In every run the probe keeps `epochs.tsv`, and on request copies images and checks invariants.

**A kill at a call** means that the call takes effect and the process dies before it returns. A life with a kill planned:

1. performs the planned call, or the planned prefix of a write;
2. writes what it did to `life-<j>.tsv` and syncs that file;
3. sets a shared flag that blocks every later call on any seam forever, so no other stage thread can act;
4. sends itself `SIGKILL`.

A kill before call `n` is the kill at call `n - 1` and has no form of its own.

**Evidence that cannot be written.** When the probe cannot write a line of `epochs.tsv`, a life's evidence file or an image copy, it prints the error with the code name `NC-E-IO` on standard error and calls `std::process::exit(74)` from inside the seam call it is in. It returns no error of its own through a seam. A run whose evidence cannot be recorded must not continue, since what it commits afterwards could not be told from what was never checked. An error returned through a seam would look like a fault of the engine's files and would leave the other stages running until the engine had wound down. The end of the process at any instant is what the engine already has to survive.

The evidence file has one line per field, name and value separated by a tab. It holds what the probe observed and nothing copied from the plan:

| Field | Value |
|---|---|
| `phase` | `commit`, `restore`, `source`, `egress`, `dlq`, `tick`, or `after` for a call past the end of a commit or restore |
| `epoch` | Epoch id of the commit in progress; in every other phase that of the last epoch this life restored or committed, 0 for none. In the phase `restore` it is therefore always 0 |
| `ordinal` | Number of the call within its commit or restore; ingress position for `source` and `tick`; record index in the file for the sinks |
| `call`, `file` | Method name of the seam call and file name, with two exceptions for `call`: the header write, which is the `write_at` at offset 0 of an image, is `header`, and the `sync_data` that follows the header write of a commit in place is `sync_header`. The `sync_data` of a creation or a replacement, which comes before the rename, is `sync_data` |
| `offset`, `length`, `written` | For a write: byte offset, bytes asked for, bytes written; otherwise `-` |
| `calls` | For `after`: how many calls the finished commit or restore made |

The signal is sent through one `unsafe` foreign call to `kill`; `unsafe` code is allowed in the module `probe` and in two test files (§11.3, §11.4). A `Sink` takes whole records only, so the probe writes the leading bytes of a torn sink record through an append handle of its own on the same file.

**Pulls.** The probe shortens a pull that would cross a planned position so that it ends there; the next pull then starts at it. It never returns a pull of 0 records of its own making, because the engine takes that as the end of the input, and never an error of its own.

For the overlap of §10 the probe can also **pause**. `--pause-at P` acts in the first pull that starts at ingress position `P`: the probe creates the file `paused` in the run directory and blocks every seam until a file `continue` appears there.

The probe recognises phases from the calls alone, and each at the moment the call begins:

- **Restore** is every seam call up to and including the source's `restore_sidecar`, which the engine makes once, last. The position of the last `seek` before it is the resume offset the engine used.
- **Commit.** The terminal stage syncs egress once for each accepted CHECKPOINT and once more at END_OF_STREAM. So the `k`-th egress `sync` of a life that resumed from `s` is call 0 of the commit of epoch `s + k`; no later call is needed to know it. The commit's calls are those the terminal stage makes on the sinks and the storage from there on. The sync at END_OF_STREAM comes after all epochs are committed and is followed by no storage call; it opens no commit.
- A commit **closes** at the `sync_dir` after the rename, or at the `sync_data` after the header write.

**When evidence is written.** The epoch's line goes into `epochs.tsv`, its image is copied and its invariants are checked when the commit closes. A kill from the installing call (§5.3) up to and including the closing call leaves an epoch that is installed and has no line: at the closing call the process dies before the `closed` line is written, the image copied or the invariants checked. So at the end of every restore the probe reads the restored header, and when `epochs.tsv` has no line for that epoch it writes the line, marked `restored`, and does the copy and the check then.

### 5.3 From seed to instant

Each life draws eleven values from a generator of its own:

```
G(K, j) = SplitMix64::new(splitmix64_once(splitmix64_once(K) ^ j))
d0 class, d1 epoch, d2 index, d3 cut, d4 partition, d5 batch, d6 ring, d7 verify,
d8 egress tail, d9 DLQ tail, d10 fill seed
```

All eleven are drawn every time, in this order, so no choice shifts another. All are unsigned 64-bit values, every division truncates, and every list and count below starts at 0.

With survivor `s` before the life (0 before the first), `R = E - s` epochs left and `k = M - j` kills left, this one included, the target epoch is `g = s + 1 + (d1 mod w)`, where `w = clamp(2R / (k+1), min(2, R), R)`. This spreads the kills over the whole stream whatever `M` is, and always leaves the second epoch after a restart within reach. The first life is planned like the others.

| Class | `d0 mod 16` | Instant | Predicted survivor |
|---|---|---|---|
| `commit` | 0..5 | Call `d2 mod 16` of the commit of `g` | below |
| `restore` | 6..8 | Call `d2 mod 20` of the restore | `s` |
| `source` | 9..10 | The pull that starts at ingress position `p`, the `(d2 mod length)`-th of interval `g`, once its records are in the buffer | `g-1` |
| `egress` | 11..12 | The `(d2 mod count)`-th egress record of interval `g`: the records before it are written, then the first `d3 mod 128` bytes of it | `g-1` |
| `dlq` | 13 | The same for the DLQ | `g-1` |
| `tick` | 14..15 | The return of the settlement handler from the `(d2 mod count)`-th accepted TICK of interval `g` | `g-1` |

Rules that make every plan land:

- **Past the end.** When the commit or restore has fewer calls than the index of the plan, drawn or explicit, the kill lands in the phase `after`: on the next call of any seam after the commit or restore closes. The cut of the plan is not applied, since there is no planned write for it to tear. Which call it is depends on thread timing and changes nothing, so the resolved plan is listed as `after:-`.
- **Nothing to hit.** `egress`, `dlq` and `tick` become `source` when the interval holds none. The parent takes the counts from the reference's `epochs.tsv` and from the accepted TICKs of the ingress: a TICK that host validation rejects never reaches the handler, so the parent leaves it out when it reads the stream, and the list of TICKs it hands to the schedule holds only the others.
- **All epochs committed** (`R = 0`). The plan is `restore` when `d0` is even, else `source` at the END_OF_STREAM record, in interval `E+1`. The survivor of both is `E`.

**The calls of a commit**, as `crates/nanocrick-core/src/savepoint.rs` makes them (`Store::commit`). The **installing call** is the one from which on epoch `g` is on disk.

| Kind | When | Calls, from 0 | Installing call |
|---|---|---|---|
| creation (`commit_create`) | The target file does not exist: epochs 1 and 2 | egress `sync`, DLQ `sync`, `exists`, `open`, `set_len`, `write_at` slots, `write_at` trailer, `write_at` header, `sync_data`, `rename`, `sync_dir` | the `rename` |
| replacement after a restart (`commit_create`) | The first commit of a life, for `g > 2`: the target file exists, and the store does not know its content | The same as a creation | the `rename`, which replaces the image of epoch `g-2` |
| in place from the cache (`commit_in_place`) | Every other | egress `sync`, DLQ `sync`, `exists`, `open`, `write_at` slots, `start_writeback`, `write_at` trailer, `sync_data`, `write_at` header, `sync_data` | the header `write_at` |

A commit in place writes its slots in one `write_at` per run of consecutive dirty pages, one run being split in two. With every page dirty that is two writes, and each kind makes 11 calls. With scattered dirty pages there are more, so a call's number does not tell its name, and no number is hard-coded. A test holds the table against the engine.

**The calls of a restore:**

| Images on disk | Calls, from 0 |
|---|---|
| two | `remove` twice; for each file `open`, `len`, `read_at`; source `len_records`, `seek`, `pull`, `seek`; egress `len_records`, DLQ `len_records`, egress `truncate`, DLQ `truncate`; `restore_sidecar`: 17 |
| one | The same with only `open` for the missing file: 15 |
| none | `remove` twice, `open` twice, one `seek`, the four sink calls, `restore_sidecar`: 10 |

`start` reads the images and the ingress once more before it applies the wrappers; those reads are not calls of the restore.

**The cut.** A `write_at` planned in `commit` is whole when `d3` is even and torn when it is odd: the first `(d3 >> 1) mod length` bytes reach the file. For a header write the modulus is 129, so the cut falls in or just after the 128 meaningful bytes. The parent does not know which call an index will meet, so it hands `d3` to the life as `~<d3>`, and the probe resolves it.

**The survivor of a `commit` kill** follows from the call that the evidence names, never from an image:

- before the installing call: `g-1`;
- from the installing call on, `after` included: `g`;
- a torn write of a creation or a replacement, header included: `g-1`. It went to the temporary file. For epoch 1 that means no image at all, and the next life rightly starts at record 0;
- a torn header of a commit in place, cut at `c`: the page now holds bytes `0 .. c` of the new header and bytes `c .. 128` of what was there. The survivor is `g` when `c >= 128` or those old bytes equal the new ones, else `g-1`. What was there is the header of epoch `g-2`, which that file held. The reference's `epochs.tsv` has both headers.

A torn slot or trailer write in place leaves the target invalid or stale and the other image untouched: `g-1`.

**Topology.** Below rules version 5 `d4 mod 4` selects a partition from `3`, `2,1`, `1,2`, `1,1,1`, and from version 5 on `d4 mod 8` one from `4`, `3,1`, `2,2`, `1,3`, `2,1,1`, `1,2,1`, `1,1,2`, `1,1,1,1` (`NC-GYM-CARD-PROOF-1253`); `d5 mod 7` a batch size from 1, 2, 3, 7, 64, 333, 4096; `d6 mod 5` a ring capacity from 1, 2, 4, 16, 1024; ownership verification is on when `d7` is odd.

**Garbage tail.** Before a life starts, the parent appends `d8 mod 512` bytes to egress and then `d9 mod 512` to the DLQ. They are consecutive bytes of one stream, the successive draws of `SplitMix64::new(d10)`, eight little-endian bytes each; the DLQ tail begins at the byte after the last one egress took. The tail belongs to the life about to start and is part of its plan. Most lengths end inside a record. The first life has tails too, since a fresh start must cut them, and the finishing life takes topology and tails from its own draws.

### 5.4 Plans and the kill list

```
PLAN     = (KILL | "finish") "@" TOPOLOGY "+" TAIL
KILL     = class ":" epoch ":" index ":" cut
class    = "commit" | "restore" | "source" | "egress" | "dlq" | "tick"
epoch    = N                                   an epoch id
index    = N | "after"                         "after" for commit and restore only
cut      = "-" | N | "~" N                     "~" for commit only
TOPOLOGY = N *("," N) "/b" N "/r" N "/v" ("0" | "1")
TAIL     = L "," L "," HEX                     egress bytes, DLQ bytes, fill seed
N        = decimal digits without a leading zero, at most 2^64 - 1
L        = N, at most 1,048,576
HEX      = "0x" and 16 lowercase hexadecimal digits
```

A plan has no spaces. One outside this grammar is a usage error (exit 64), and so is one whose fields do not fit the row of its class:

| Class | `epoch` | `index` | `cut` |
|---|---|---|---|
| `commit` | that of `g` | call number, or `after` | bytes written of a torn `write_at`; `~<d3>` for a drawn one; else `-`, always with `after` |
| `restore` | the epoch being restored, 0 for none | call number, or `after` | `-` |
| `source` | that of `g`, or of `E` for the END_OF_STREAM record | ingress position | `-` |
| `egress`, `dlq` | that of `g` | record index in the file | bytes written of that record, 0 to 127 |
| `tick` | that of `g` | ingress position of the TICK | `-` |

The misfits are a cut on a `restore`, `source` or `tick` plan, no cut on an `egress` or `dlq` plan, a cut of 128 or more on one of these two, and the index `after` together with a cut, be it a number or `~<d3>`.

**Limits.** Some numbers decide how much memory or how many processes a kill run takes, and each has a limit. Beyond it the command is a usage error (exit 64), before it creates a directory or starts a life:

- a tail length is at most 1,048,576 bytes, since the parent makes the garbage in memory. A drawn one is below 512;
- the topology is one that `Options::validate` of the engine leaf accepts, since a batch and a ring are allocated in full;
- a kill run has at most 10,000 kills, seeded or explicit, since each is a process. The kill list of such a run still fits one command line.

Epoch, index, cut and fill seed have none but that of `N`: they are only compared with what the life meets, or mixed into the generator. A plan whose epoch or index is beyond the stream is one that cannot land.

The kill list has one line per life, the finishing one included. Each is an argument of the command that replays it, two spaces, and a comment:

```
--kill-at commit:17:6:57@2,1/b7/r2/v1+311,45,0x9f3c61d2a7b80e14  # life 3: drew commit, replacement, write_at, survivor 16
--kill-at source:17:81240:-@3/b4096/r16/v0+12,500,0x51f00c9b7d2e6a83  # life 4: drew dlq, survivor 16
--kill-at finish@1,2/b64/r4/v0+0,77,0x03d1b2c4e5f60718  # life 5: finish
```

The comment is `life <j>: ` and then, separated by commas, `drew <class>` (or `given` for an explicit plan), for a commit its kind (`creation`, `replacement`, `cached`), for a numbered index the call, and the survivor. The line of the finishing life has the word `finish` in place of all these. The list prints resolved values: a cut in bytes, and `after:-` for an index past the end, whatever cut the plan had. When explicit plans end without `finish`, a finishing life with the default topology and no tail follows. `finish` may stand only as the last plan of a list; anywhere else the list is a usage error. A list that holds `finish` alone is accepted, and `killed/` is then run in one life without a kill. A plan that cannot land, for example one for an epoch already committed, is a kill that did not land.

**Why a schedule replays on another machine.** The parent needs only `K`, `M`, the ingress and the reference's epoch lines, all of which are functions of the stream. Each instant is a position in a sequence that does not depend on timing:

- Restore runs before any stage thread starts. During a commit, stage 0 waits for the acknowledgement and the terminal stage makes every call, in an order that depends only on the state and the files present (`NC-CORE-STATE-066`).
- Stage 0 pulls again only when every record of the previous pull has been handed on and every barrier among them acknowledged. With a pull ending at `p`, all barriers before `p` are committed at the kill and none after it, for any batch size and partition.
- Sink kills count records, not `push` calls, whose number varies between identical multi-stage runs. The terminal stage writes records and commits barriers in ingress order.

How far other stages had advanced at the kill does vary. Nothing they did is committed, so it changes neither the survivor nor the next plan. Two runs with one `K` and `M` print the same list.

### 5.5 What is checked

After every kill:

1. The child died of signal 9, and phase, epoch, ordinal and bytes written in its evidence file are those of the plan, with these particulars:
   - The epoch in the evidence of a `source`, `egress`, `dlq` or `tick` kill planned in interval `g` is that of `g-1`.
   - The epoch in the evidence of a kill in the phase `restore` is 0, and the epoch of its plan is the survivor predicted for the life before (0 for the first life).
   - For a drawn cut the parent recomputes the bytes from the length in the evidence.
   - For an index past the end it requires the phase `after` and an index not below `calls`, and no bytes written.

   Any other ending is a kill that **did not land**, whatever call the evidence names, and the run fails. Only when all of this agrees with the plan is the name of the call judged. If it is one the planned commit cannot make, by the commit table of §5.3, the run fails a check (exit 1), and the kill is counted neither as landed nor as not landed.
2. The survivor on disk, read from both images, is the one §5.3 predicts.
3. The surviving header's ingress offset is `B(survivor) + 1`, and its sink offsets and `state_root` equal the reference's line for that epoch. For survivor 0, neither image exists.
4. The next life that gets past its restore sought exactly that offset, or 0 for survivor 0. What it sought stands in its `life` line, which the probe writes when the restore ends. A killed life whose evidence names any phase but `restore` got past it, so a missing line fails the run whether or not the life committed anything.
5. The first `epoch` line the next life marks `closed`, if there is one, is that of `survivor + 1`.

At the end of the run: the kills landed number `M`; the finishing life's verdict from `start` is a pass, which includes that its first record plus `records_in` is the length of the ingress; and when any survivor was at least 1, at least one life resumed above record 0. A run that recovered by replaying from the start fails checks 4 and 5 although its digest is right. Over `year` the suite makes one seeded schedule of 100 kills and no run of explicit plans, and it does not compare that schedule's `reference/` with the oracle. It compares the killed run itself: both sinks and the last barrier. A run that reached its end but failed another check is compared too, and its outputs stay. The suite calls the kill run as a function and removes `killed/` itself, after the comparison and only when everything passed. No other case runs beside this schedule, and each of its lives has a quiet limit of 3,600 seconds (§5.1): a life hashes the whole year before it writes anything, and on a loaded machine that could look like a hang.

**Counted by the suite.** One seeded run cannot promise that every class occurs. `attack kills` therefore sums, over all its runs, the kills that landed per actual class, per commit kind (creation, replacement after a restart, in place from the cache), as `after` for commit and restore, and with survivor 0. It prints drawn and actual counts side by side, where only the plans of seeded lives are drawn and an explicit plan draws nothing, and fails when one of these sums is zero, or when no `dlq` kill landed with a non-zero committed DLQ offset. The seeds are constants, so whether the sums are reached is settled when the seeds are chosen. Each stream has a range of seeds of its own: a plan depends on the seed and little on the stream, so two streams under one seed would repeat each other's draws.

**Streams of rules version 2.** The sums above run over all streams, and those of version 1 reach them alone. The report therefore also has a line for each class and each sum over the streams of version 2 only, marked `rules version 2:`. They inform and are no check (§13.2). These streams are `payments`, `hostile-payments`, `year` and the stream of payment case P2 (§9.3).

One kill is aimed. The case `P2-uncredited` kills directly after the commit of epoch 25 over the stream of P2. The image of that epoch holds a payment that has arrived and is not yet credited, so the next life has to credit it from the image alone. The killed run is compared with the oracle, as the one over `year` is. P2 also has its run of the explicit plans below.

**What only `attack barriers` is certain to hit.** The sums ask for classes and commit kinds, not for single calls. A seeded schedule meets a given call only by chance, and the smaller scales make too few kills to promise each one: the `rename` that installs a creation or a replacement, or a torn header, may be met by none, and `attack kills` passes all the same. `attack barriers` (§5.6) counts through the calls of each commit it attacks, so the `rename`, both `sync`s, every `set_len`, `write_at` and `sync_data`, and the tears of slots, trailer and header are hit by construction. What `attack kills` adds is what that suite holds fixed: many kills in one run, drawn topologies, and the kills between commits.

**The reference against the oracle.** The killed run is compared with `reference/`, which the same binary wrote, so a defect that corrupts both alike passes every check above. For one run over each stream other than `year`, that of the explicit plans below, the suite therefore compares `reference/` with the oracle, as `card-year compare DIR` does (§9.2): the last epoch and both sinks over their whole length. A difference fails the suite, and no life of that run is started.

Survivor 0 does not depend on the seeds. At every scale the suite also makes one run of explicit plans over each of its streams other than `year`, `slice` at the scale `long` included: the first life dies in a pull before the first CHECKPOINT, and the second, which starts from nothing, at the first storage call of the first commit.

### 5.6 Exhaustive kills (`attack barriers`)

For each target epoch `g`, the suite kills at **every** call of the commit of `g`, counting up until the kill lists as `after`. The evidence of these kills gives the length of each `write_at`. The suite then tears each one at 1 byte, half its length rounded down and one byte short, and each header write at a series of bytes from 0 to 128 (§3). The number planned is fixed at that point, and the suite fails unless as many landed.

- **Dead letters.** `short` has none, so over it every comparison of the DLQ is one of empty with empty. At every scale the suite therefore also attacks one epoch of `hostile-short`, with every call, tear and restore call as for `short`: the first `g > 2` with dead letters in its own interval and with committed ones at `g-2`. Whichever epoch the killed life starts from, the DLQ then holds records that a restart must keep and records that it must cut.

- **Commit kinds.** The first commit after a restart replaces its target through a temporary file, because the store does not know that file's content (state LLD §5 step 2); from the second on, a commit writes in place from the cache. Each `g > 2` is therefore attacked twice, in a life started from epoch `g-1` and in one started from `g-2`. Epochs 1 and 2 are the creation commits.
- **Second kill.** Each recovery is itself killed once during its restore, at a call that rotates through all restore calls, and the third life must finish. The `long` scale runs the full product of commit calls and restore calls for one epoch above 2, in both of its commit kinds.
- **What was attacked.** A plan that lost an epoch, a call or a cut would lose its checks with it. The suite therefore works out the attacks a second time, from the epochs of the uninterrupted run, and the cuts of each write from its length, and fails when one is missing. It holds the calls killed in each commit against the table of §5.3, both sink `sync`s by file. The writes of a creation or a replacement must add up to one whole image. A `sync` that the engine's commit leaves out or moves changes nothing on disk that a kill can show, because the page cache survives; here it shows as a call that is missing or out of order. That is all these kills say of a `sync`: which calls the commit makes at the seam, and in what order. Whether the file adapter behind the seam then reaches the disk is shown by no kill (§13.2).
- **What is left to `attack sim`.** One kill never leaves two damaged images, and after a torn commit the other image wins by its header alone. A restore that accepts damaged images, or takes two of them for a fresh start, therefore passes here; the bit flips of §6.2 are the attack on it.
- **What a tear left.** That a write was torn is read from the file and not taken from the probe. After a kill at a write, its range must hold the bytes of the uninterrupted run's image up to the cut, and after it what stood there before: zeros in the temporary file of a creation or a replacement, the image of `g-2` in a commit from the cache. Anything else is a kill that did not land. Some cuts leave the same bytes as the whole write, such as one behind the 128 bytes of a header. They are made and counted apart, and at least one tear of every write must show.
- **Counting.** The report gives for each check the number of cases in which it was made (§1.3). A case has two kills and owes some checks after each, and it fails when it made one of them less often than it owes.

The lives start from copies of run directories that `card-year life --stop-at-epoch` left, or of one without a savepoint for epoch 1. The probe is in place in such a life, so the directory has an `epochs.tsv` with every epoch it holds, and the next life finds the restored epoch already recorded as `closed`. It is given no expected values, because the end of the whole stream is not its end. The five checks of §5.5 apply to each kill, and the comparison with the reference to each finished run.

### 5.7 Kills from outside (`attack external`)

The probe can only kill at a seam. This suite kills the process group from outside, so kills also land inside operators, settlement and hashing. It makes two runs over each of its streams with 10 planned kills each. The delay from the start of a life is drawn between 0 and the measured duration of an uninterrupted run. The delays are seeded; where they land is not. The output labels the suite **not replayable**.

- A kill that arrives after the life ended with exit status 0 did not land. That life has finished the stream, so nothing would be left for the next one: the suite empties the run directory except for the stream and goes on with another draw. Kills that landed before stay counted. A life that ended in any other way before its kill fails the run. A run also fails after ten times its planned number of draws.
- There is no planned instant and no predicted survivor. The parent reads the survivor from the images after each kill and applies checks 3, 4 and 5 of §5.5 to it.
- At least one kill per run must land after the first commit. After the planned kills one more life must reach END_OF_STREAM with the reference digest.
- On a failure the run directory is kept, and the break is worked down to a plan that replays, or recorded as not reduced.

## 6. Simulator sweeps (`attack sim`, `attack power`, `attack errors`)

The sweeps run the pipeline that `assemble` builds over `SimSource`, `SimSink` and `SimStorage` of `nanocrick-dst`, with `/sim` as the run directory, because `scenario::export` and `case::flip_bit` look for the images at `/sim/sp`. `scenario::run_once` is tied to the reference chain's layout, profile and partitions, so `proof::sim` has its own runner on the public parts: `SimWorld::begin_run`, `stream::predicted_epochs`, `scenario::{export, outputs, order_violations}`, `case::{flip_bit, append_garbage}` and `io::stall`. Every run has the time limit `scenario::HANG_LIMIT`, after which it counts as a hang.

Each sweep starts with a baseline run over a fresh world. The baseline must have a non-empty egress, a valid image, and in its operation log both creation commits and commits in place; otherwise the comparisons below would hold for nothing. After each fault the sweep restarts with another partition, and requires: that the run reaches END_OF_STREAM, unless a refusal is the required outcome; egress, DLQ and export equal to the baseline's; and the invariants of §8 on the final image. `attack sim` also requires the resume offset (`last_seek`) of the predicted survivor and no commit-order violation in the operation log. All this holds for `sim` and `power` except where one is named; §6.6 states what `errors` requires.

### 6.1 Crashes and torn writes

`SimWorld` applies the operation and then crashes, and it keeps every completed write, synced or not. A crash at an operation therefore means what a kill at a call means in §5, and the survivor is predicted by the same rules: from the operation log, which names the operation, and the header bytes the log recorded, never from the images after the crash.

- **Crash after every storage operation** of the baseline's log, reads and opens included. At the larger scales also after every operation of the restore and first commit of a restarted run, once restarted from epoch 1, where one image exists, and once from the middle epoch, `E/2` rounded up, where two do.
- **Torn `write_at`** at 1 byte, half its length rounded down and one byte short, for every write in the log. A tear has landed when the file shows it: the first bytes of the write, and past them what the file held before. The file before the write and after all of it come from two further runs that crash on either side of it. A tear can leave a file equal to one of these two, for example when all bytes past the cut are zeros in both. Such a case tests a crash and no tear. It runs and is judged, but it is counted apart, as a torn write or header "without a trace", and the suite fails when fewer than an eighth of the torn writes or a third of the torn headers show in the file, about half of what the sweeps of `short` and `hostile-short` give.
- **Torn header** at a series of bytes from 0 to 128 (§3) and at 4,095, for a creation commit and for two consecutive in-place commits, so that both files are the target once. A torn creation header is in a temporary file, which restore deletes, so its survivor is the previous epoch at every length.

### 6.2 Bit flips

One bit is flipped between two runs, in each of the six regions of an image (header, header-page tail, slots, slot tail, Merkle leaves, trailer tail) and for each row of the table, at seeded positions: 1 per region and row at `fast`, 4 at `release`, 16 at `long`. The run before stops at the middle epoch. For the last row the older image is then removed, which leaves the directory as it is after a first commit, with one difference: the sinks hold records that the image counts. After the first commit of a well-formed stream both are empty, and a refusal that emptied them would not show. Before the restart both sinks also get a tail of garbage, so that neither is empty on a stream without dead letters.

| Images valid before | Flipped | Required outcome |
|---|---|---|
| `g-1` and `g` | the older | Restores `g`, finishes with the baseline's outputs |
| `g-1` and `g` | the newer | Restores `g-1`, commits `g` again, finishes with the baseline's outputs |
| `g-1` and `g` | both | Refuses with `NC-E-SAVEPOINT-INVALID`; sinks unchanged |
| only `g` | the only one | Refuses with `NC-E-SAVEPOINT-INVALID`; sinks unchanged |

A restart that restores the newer image shows nothing about a flip in the older one. So `savepoint::validate_bytes` must reject every flipped image by itself as well.

A single flipped bit never reaches the comparison of the Merkle root: the CRC of the header, or the hash of a leaf, stops it first. An engine that did not compare the root would pass this sweep. The engine's own tests cover that comparison.

Finishing with other bytes, or restoring the flipped image, is silent corruption and fails the sweep. Refusal is the correct outcome when no valid image is left. Kills and bit flips are therefore never mixed in the command that promises the same digest. One flip per table row also runs through `card-year run` on real files: exit 0 with the same digest in the first two rows, exit 65 in the others. In the first two rows a command over untouched images would do the same, so the flip counts only when the file read back from the directory fails validation. The run before the flip is bounded by the time limit like every other.

### 6.3 Stalled sinks

A stall holds a sink inside `push` while the source goes on, until the source has handed out a given number of records, is exhausted, or stops moving, which means that the pipeline is full. The runner's own sink wrapper starts it, with `nc_dst::io::stall`, at the push that carries a chosen **record** of that sink: the first, the middle (`n/2` rounded down, counted from 0) or the last of the `n` records the baseline wrote there. A stall has landed when it has begun. Every topology writes that record, whereas the number of `push` calls varies, and a push can be empty.

The lengths are 1, 64 and 100,000 ingress records. Every combination of sink, length and record runs, 18 stalls per stream and partition, at batch size 1 and ring capacity 1,024: a large batch would hand the source's records out before the stall begins, and a small ring would stop the source before 64. A TICK bounds how far the source can run ahead, so the longest stall ends by saturation or at the end of the input. The sweep prints how each stall ended, and requires that in a multi-stage partition the source handed out 64 records or more during at least one stall per sink, and at least one record during a stall of each sink and length. So a stall of one length that holds nothing back is not covered by those of another. `nc_dst::io::stall` takes a source whose thread is not scheduled for one that has stopped; the wrapper therefore sleeps after such an end and goes on with the stall if the source moved meanwhile, so that a loaded machine does not fail the sweep. Every run must finish with the baseline's outputs.

### 6.4 Lost unsynced writes

`SIGKILL` and `SimStorage` both keep every completed write. A power cut does not. `proof::power` is an in-memory file system behind the `Storage` and `Sink` seams that remembers what was synced:

- Each file has durable content and a list of pending effects: length changes (`set_len`, a sink's `truncate`), and writes split at 4 KiB page boundaries. An append is a write. A page piece that is kept beyond the end of the file extends it, and a gap is zeros. `sync_data`, or a sink's `sync`, makes that file's pending effects durable.
- The directory has durable names and a list of pending creations, renames and removals. `sync_dir` makes them durable. Syncing a file does not make its name durable. `start_writeback` promises nothing.
- A **power cut** after call `k` keeps the durable content, a seeded subset of each file's pending effects (each kept or lost on its own, applied in issue order), and a seeded subset of the pending directory changes, chosen in the same way. A rename that is kept gives the file its new name even when the creation of the old one is lost. It forgets the rest.

The sweep runs over `short` and over `hostile-short`, since `short` has no dead letter and a DLQ that is never synced loses nothing there. It cuts three runs of each stream:

- an uninterrupted run, from the first call of the start to the last;
- a run restarted from epoch 1, where one image exists, and one restarted from the middle epoch, where two do, each from the first call of the start over the restore to the end of the stream. A recovery has work of its own that a power cut can undo: it cuts the sinks, and its first commit replaces a file. Its later commits are cut too, since an engine may treat a restored run differently for as long as it lives. Both sinks hold a tail past the counted records, so the cutting has an effect to lose.

It cuts after every storage call, every sync of a sink, every push of records and every truncation of a sink. The cuts after a push are the ones with records at stake that no sync has covered; after a sync there are none. Each cut runs "all lost", "all kept" and a number of seeded mixed cases (§3); a kept rename of a lost creation occurs only in a mixed one. The run that is cut takes one of the four partitions in turn, by the number of the call, because a pipeline of several stages commits by a path of its own: the last stage syncs and commits while the others wait. The calls themselves come in the same order in every partition, since a stage hands on whole sub-batches and only the last one writes; the suite makes each uncut run in all four and fails when their calls differ. A cut that was to lose everything must have left what was durable, and one that was to keep everything what the run saw. The suite counts the kinds of loss that really occurred, from the files, and requires each at least once: content and names with nothing kept, content and names in part, egress records, dead letters. For the last two only a record counts that a push of the cut run wrote and the file no longer holds: a restarted run also has the cutting of a tail to lose, and that would hide a model in which no push is ever at stake.

A cut after a commit closed must leave that epoch as the survivor; a cut inside the commit of `g` leaves `g-1` or `g`; the restarted run must finish with the baseline's outputs.

`start` creates the sinks and syncs their directory before the first record, and the sweep does the same before it calls `assemble`. Two controls show that the model can fail a run:

- **Sinks without that step**, over `short` without its first CHECKPOINT. The engine never syncs the directory entry of a sink. A cut between the rename of the first savepoint and the `sync_dir` after it can keep the savepoint and lose a sink's name. The restart notices only when that savepoint counts records in the sink. In a well-formed stream the first commit follows the openings and counts none, and the `sync_dir` that closes it makes the sinks' names durable for good; hence the edit, which makes the first commit one with egress records. The sweep requires that it has. The sweep requires at least one such case, and that each ends in the refusal `NC-E-SINK-SHORT`, never in success with other outputs. This is a finding about the model only: whether a real file system behaves so is not tested.
- **Syncs that do nothing.** With every `sync_data` and every sink `sync` ignored, at least one restart must break a requirement of the sweep, by an error or by a wrong survivor or output.

This supports the statement "survives the loss of unsynced writes as modelled". The model keeps or loses a page whole, so it never combines a torn page with lost writes. An engine that omits the sync between the slots and the header of a commit in place passes here: the Merkle check refuses a header over lost slots, and the older image takes over. `attack sim` finds that omission in the operation log. The sweep is not evidence about a drive that acknowledges a sync it did not perform, or about a particular file system. The claim made for real processes is "survives `kill -9`", never "survives power loss".

### 6.5 Counting

Each sweep prints planned and landed counts for crashes, torn writes, torn headers, flips per region and table row, stalls per sink, and power cuts, with the runs of the two controls apart. It fails when one of these counts is zero, when it differs from the plan, or when a flipped image passes validation.

The plan itself is checked too. The run without faults fixes how many cases there are: one crash for each operation in its log, three tears for each write, so many cuts for each call. Each suite computes these numbers from the log, the calls and the scale, apart from the code that lists the cases. The log and the calls are checked in their turn, since cases planned from a shortened one would agree with it: they must hold the complete commit of every epoch, for a restarted run of every epoch after its start, and the calls must end with the syncs of both sinks that END_OF_STREAM asks for. A suite fails when it ran more or fewer different cases (a tear without a trace is one of the planned tears), or fewer than four flips in a run directory. The floors of the assertions cannot show this, since they are half of the usual count.

### 6.6 Storage that answers with an error (`attack errors`)

A kill ends the process and a power cut ends the machine. A full disk does neither: a call returns an error and the program decides what to do next. `proof::errors` runs the pipeline over files in memory that number every call of the storage seam and of both sinks and make one of them fail. The files follow the rules of §6.4 for what is durable, with one addition, the failed sync below.

**Streams.** `hostile-short` and `hostile-short-v2`, and at the larger scales also `short` and `short-v2`. `short-v2` has the parameters of `short` (§3) at rules version 2, with the default payment settings of the world leaf but for these: `cycle_day_min = 2`, `cycle_day_max = 4`, `payment_split_permille = 500`, and `payment_lead_weights` of 21 times 1 and then 1000000, which puts nearly every payment 21 days before its due day. Without them the eight days hold hardly a payment. `hostile-short-v2` is `short-v2` with every mutation kind of version 2 applied once, under mutation seed 1. Both are made by the suite and are no fixtures: no command knows their names. The suite fails when a version-2 stream holds no accepted payment or a hostile one no dead letter.

**Calls.** Three runs of each stream are attacked, those of §6.4: one from record 0, one restarted from epoch 1 and one from the middle epoch. A restarted run finds in both sinks a tail past the counted records, three records and a part of a fourth, so that a `truncate` has something to cut. Each run begins with what `start` does through the storage, the look at the images and the creation of the sinks, and goes to the end of the stream. A `push` of no record is no call.

| Kinds of call, each counted by itself | Errors |
|---|---|
| `exists`, `open-read`, `open-rewrite`, `len`, `read-at`, `start-writeback`; `egress-len`, `dlq-len` | `io` |
| `open-create`, `set-len`, `rename`, `remove`, `sync-data`, `sync-dir`; `egress-truncate`, `dlq-truncate`, `egress-sync`, `dlq-sync` | `full`, `io`, `late` |
| `write-at`; `egress-push`, `dlq-push` | `full`, `io`, `late`, `short` |

- **`full`**: a full disk (`StorageFull`), and the call had no effect. **`io`**: an input/output error, and the call had no effect. **`late`**: an input/output error, and the call had its whole effect, as when a rename is done and its journal entry fails.
- **`short`**: the first half of the bytes, rounded down, is in the file and the call returns the error of a full disk. The seams have no way to return a count: `write_at` and `push` promise all bytes or an error. So this is how a short write shows there. The count itself is seen by the adapters only (below).
- **The text of an error** holds the number of the call that returned it, so the first error can be told from every later one.
- **A sync that fails without effect** makes nothing durable, and the effects on that file that were pending count as clean from then on: no later sync, in that run or in another process, makes them durable, and a power cut loses them. What is written afterwards is synced as usual. Linux treats the pages of a failed `fsync` so. It writes whole pages, however, so a later write to the same page would carry the lost bytes along; here it does not, which can show a loss that Linux would not have and hides none. An engine that tries the sync again would be told that all is well.

After the error the storage goes on in one of two ways. It **works again**, or it **keeps failing**: every later call that changes or syncs a file returns an error of the same kind without effect, while reads still work.

**What the run that met the error must do**

1. `reports-the-error`: it ends within the time limit with `NC-E-IO`, exit 74, and the text of the injected error. Success, another code or the text of a later error is a failure.
2. `no-panic`: neither it nor the next run ends with a panic or with the engine's report of one. The engine reports a panic of an earlier stage before an error of the last stage, which makes the storage calls, so the error does not hide it.
3. `no-call-after`: it makes no call of the storage seam after the call that was made to fail. So no commit goes on, and none begins.
4. `counted-output-synced`: for every image that is valid as the program sees the file, the header's counts of egress records and dead letters are those of the run without errors at that epoch, and so many records are in the durable content of each sink, byte for byte those of that run. This looks at the files and not at the calls, so it also finds a lost record that the engine counted. The report prints in how many cases there was an image to look at.

**What the next run must do.** The files are given, as the first program saw them, to a run in another partition on storage that works, under the same time limit. These checks are made:

- `resumes-from-predicted`: it resumes from the epoch predicted from the calls alone. That is the epoch `g` of a commit once its image is in place, and the epoch before until then, where epoch 0 is a start at record 0. The image is in place when the header write of a commit in place, or the rename of a creation or a replacement, has had its effect: that call succeeded, or it failed with `late`, or it is the header write and failed with `short`, whose half of the page holds the whole header. A failed sync of a sink before the commit means `g - 1`: the epoch is not committed.
- `restart-finishes`: it reaches END_OF_STREAM.
- `outputs-equal` and `invariants`: egress, DLQ and export are those of the run without errors, and no invariant is violated on the final image.
- `outputs-durable`: a power cut at the end that loses every unsynced effect leaves both sinks whole, under their names, and a valid image. So the first run cannot leave a loss behind that the second does not see, such as sinks whose names never reached the disk.

`oracle-agrees`: the run without errors is itself compared with the oracle, on every slot at every barrier and in both sinks, once for each stream, so equal outputs are right ones.

**Partitions and continuations.** The calls of one kind are numbered over the three runs of a stream, from 0. The cases that fail call `n` of its kind run in partition `n mod 4` of `3`, `2,1`, `1,1,1`, `1,2`, at `long` in all four. At `fast` the storage works again when `n + n / 4`, the quotient rounded down, is even and keeps failing when it is odd; the larger scales run both. So even a rename, of which a stream has few, fails in one stage and in several and meets both continuations. The calls come in the same order in every partition, which the suite checks as in §6.4.

**Counting.** The plan is computed from the calls of the runs without errors, apart from the list of cases. The calls must hold the complete commit of every epoch and end with the syncs of both sinks. An error has landed when the files returned it to the run. The suite prints the errors planned and landed for each pair of kind of call and error in two separate splits, one stage against several and works again against keeps failing, each summed over the streams. It fails if a count of either split is 0 or differs from the plan.

**Case ids.** `<stream>:<run>:<call>:<kind>:<error>:<continuation>:<partition>`, where `<run>` is `from-0`, `from-1` or `from-<middle>` and `<call>` the number of the call in that run; `<stream>:oracle`; `<stream>:limit:image` and `<stream>:limit:egress`; `dev-full:<adapter>:<call>`; `hostile-short:unsynced-image:failed-sync`, `hostile-short:unsynced-image:kill` and `hostile-short:unsynced-image:failed-directory-sync`.

**The real adapters.** The files in memory stand in the place of `FileSink` and `FsStorage`. Two smaller groups reach them, at every scale:

- *A file size limit*, over `hostile-short` and `hostile-short-v2`. `card-year run` is started by `sh` with `ulimit -f` and with `SIGXFSZ` ignored. The kernel then writes the part of a buffer that fits, returns that count, and refuses the rest. In `limit:image` the limit is below the size of an image, and the directory holds the finished stream and nothing else. In `limit:egress` a life has stopped at the middle epoch, and the limit lies inside a `push` to egress of the interval after it, at least one record from either end of that push. The pushes are those of the run without errors, and the suite fails when the interval has no push that spans a possible limit. `limit-fails`: the command exits 74 with `NC-E-IO`, names the file, prints no digest and leaves no `digest.txt`, and in `limit:egress` the file `egress.bin` ends exactly at the limit, so the kernel took a part of that push. `limit-recovers`: the same command without the limit exits 0 with the digest of a run without errors.
- *`/dev/full`.* `FileSink` and `FsStorage` are opened on this device, whose writes fail for want of space and which can be neither synced nor cut. `adapter-passes-on`: the open succeeds, `push` and `write_at` return the error of a full disk, and `sync`, `truncate`, `sync_data` and `set_len` return an error.

**An image that a restart finds and the disk does not have (B-072).** A run resumes from the image it finds, whether or not that image is on the disk, and does not make it durable. The other image may then be the only durable one. The first commit after a restart therefore replaces that one through a temporary file and never overwrites it in place (state LLD §5 step 2), so an image whose header is not on the disk costs at most its own epoch.

An image can also lack its name on the disk, because the directory sync of its creation failed. For that the engine relies on a later directory sync, and state LLD §5.1 names the file systems of which it assumes that such a sync covers the failed one. The files of this suite do not grant the assumption: a failed directory sync forgets the names for good, as a failed `sync_data` forgets the bytes. The two models differ on purpose, so that a case shows what is lost where the assumption does not hold. The engine accepts this loss as a limit (`../../../core/state/decisions/first-commit-after-restore.md`, *Limits*).

Three cases attack such images, over `hostile-short` at every scale. The first run starts at record 0 in the partition `3`, the second goes on over its files in `2,1`, the restart after the cut runs in `1,1,1`:

| Case | The call that fails, or after which the first run is killed | What is not durable | The second run resumes from | Required |
|---|---|---|---|---|
| `unsynced-image:failed-sync` | The closing `sync_data` of the first commit in place, that of the third epoch, fails with `io`; the storage works again | The header, for good | The third epoch | A valid image after every cut |
| `unsynced-image:kill` | A kill directly after the header write of the same commit. What was unsynced may still be synced | The header, until a sync | The third epoch | A valid image after every cut |
| `unsynced-image:failed-directory-sync` | The directory sync of the second creation, that of the second epoch, fails with `io`; the storage works again | The name of the image, for good: no later directory sync brings it back | The second epoch | No valid image after exactly two cuts of every second commit from the third on |

The power is cut, with every unsynced effect lost, after each call of the second run, from its first to its last, and a restart follows each cut. In each case the second run has to resume from the epoch of the table and to reach the end of the stream over five commits or more.

- `survives-the-cut`, for `failed-sync` and `kill`: after every cut an image is valid, of whichever epoch, and the restart finishes with the outputs of a run without errors.
- `loses-both-images`, for `failed-directory-sync`: no image is valid and the restart refuses with `NC-E-SAVEPOINT-INVALID` after exactly these calls: the first `sync_data` and the header write of the second run's third commit, and of every second commit after it. After every other call the restart finishes as above. The first commit replaces the older image and is safe. The second writes in place into the file whose name is not on the disk. The third overwrites the only image that has a name there. No later commit of the run gives the other file a name, so the fifth commit loses as the third does, and so on for as long as the run lasts. Five commits are the fewest that show the loss come back. The loss can outlive the run: one that ends on the image without a name, after an even number of commits or none, leaves the next run to lose in the same way. A next run that restores the other image replaces the nameless one with its first commit, which ends it. No case has a third run.

Each case is judged alone and prints one line. `failed-sync` and `kill` say `survives: the engine closes this way into B-072 of BREAKS.md` when they pass. `failed-directory-sync` says `shows the accepted limit of B-072 of BREAKS.md` when it passes, so nobody reads its pass as a claim that held. It says `does not show the accepted limit of B-072 of BREAKS.md` when the second run resumed from the epoch of the table and the restart finished with the right outputs after every cut: the engine then covers more than its decision says, and the case is red until it is changed. Everything else, a loss at another cut or another error, is an ordinary failure, whose line begins with `failed:` and says what was found.

Syncing the restored image and the directory before the first commit does not close the third way: after a failed sync the names count as written, and a further sync writes nothing. Writing the restored image anew through a temporary file closes it, for one more whole image written at each restart. A kill between the rename and the directory sync is no fourth case: `start` syncs the directory when it creates the sinks (engine-design.md §5.4), before the first commit, and the name can still be synced.

**The suite must be able to fail.** Each assertion is handed a subject with a defect, and the suite must fail it under the assertion's name:

| Assertion | Defective subject |
|---|---|
| `reports-the-error` | A run that swallows the failed sync of a sink and reports success; one that ignores a failed `push` and stops at the next failing sync |
| `no-hang` | A run that does not end after the error |
| `no-panic` | A run that panics on the error, as the first run and as the next |
| `no-call-after` | A run that ignores a failed `write_at` of an image and goes on with its commit |
| `counted-output-synced` | A run that commits after a failed `push` to egress; one that commits after a failed sync of the DLQ, or after a second try of it |
| `resumes-from-predicted` | A next run from which the newest image was taken away; one that starts at record 0 |
| `restart-finishes` | A next run that ends with an error |
| `outputs-equal` | A next run that leaves one byte of a dead letter changed |
| `outputs-durable` | A next run that writes a sink again after its last sync |
| `invariants` | A final image that violates an invariant |
| `oracle-agrees` | A run without errors with one egress record changed |
| `limit-fails` | A command that exits 0 and prints a digest under the limit; one that leaves `egress.bin` short of the limit |
| `limit-recovers` | A command that prints another digest |
| `adapter-passes-on` | A sink and a storage whose calls report success |
| `survives-the-cut` | A second run whose first commit overwrites the older image in place, and so loses both images at two cuts; one that renames its replacement before the content is synced; one that skips the closing `sync_data` of its first commit in place, and so loses in the commit after it; one that skips it from its fourth commit on; one that resumes from the older image; one that stops before the end of the stream; a restart that refuses after one cut, or after every one; one that gives wrong outputs |
| `loses-both-images` | An engine that makes the restored image durable, with its name, before its first commit, and so loses nothing; one whose first commit overwrites the older image in place, and so loses at more cuts; one that skips the closing `sync_data` from its fourth commit on, and so loses at more cuts, all of the further ones after its third commit; one that writes the restored image anew before its fourth commit, and so loses in its third commit alone; one that resumes from the older image; one that stops before the end of the stream; a restart that succeeds after one of the losing cuts, or after each; one that refuses after every cut; one that refuses with another code; one that gives wrong outputs after another cut |
| The counts | A list of cases that is one short; files that never return the error; a stream without a payment or a dead letter; a restarted run without a tail; calls that differ between partitions, lack a commit or lack the closing syncs |

## 7. Topology matrix (`attack matrix`)

The axes, in process with in-memory source, sinks and storage:

| Axis | Values |
|---|---|
| Partition | `3`, `2,1`, `1,2`, `1,1,1`: every composition of the three operators. For a version-5 stream, which has four: `4`, `3,1`, `2,2`, `1,3`, `2,1,1`, `1,2,1`, `1,1,2`, `1,1,1,1` |
| Batch size | 1, 7, 4096 |
| Ring capacity | 1, 2, 1024 (for the partitions `3` and `4`, which have no ring, only an explicit 1024) |
| Ownership verification | on, off |

Below version 5 the full matrix has 60 cells per stream. The `fast` scale runs, per stream, every partition at the default batch size and ring capacity, and every combination of batch size 1 or 4,096, ring capacity 1 or 1,024 and verification on or off for the partitions `2,1` and `1,1,1`. One more cell runs the partition `3` at the defaults with verification: between stages the engine does not check the bytes that operators of other stages own, so only a single stage compares every operator with every other. That is 4 + 16 + 1 = 21 cells. The suite fails when it ran another number of cells than 60 or 21.

Over a version-5 stream the full matrix has 6 cells for the partition `4` and 18 for each of the seven others, 132 in all (`NC-GYM-CARD-PROOF-1254`). The `fast` scale runs the eight partitions at the defaults, `4` once more with verification, and the eight combinations for each of `3,1` and `1,1,1,1`: 25 cells (`NC-GYM-CARD-PROOF-1255`). Another number fails the suite (`NC-GYM-CARD-PROOF-1256`). What this section says below of the partition `3` holds there for `4` (`NC-GYM-CARD-PROOF-1257`), and the partitions that run through the binary are `4`, `3,1` and `1,1,1,1` (`NC-GYM-CARD-PROOF-1258`).

- **Equality.** Every cell over `golden` or `hostile` must equal the committed goldens. Every cell over another stream must equal a separate run of it with the partition `3` and default settings, which is not counted as a cell. Outputs alone would hide a table that differs at a barrier and is right again at the end, so the `epoch` lines of every cell and process, with the state root and the offsets of each barrier, must equal those of such a separate run as well, over `golden` and `hostile` too.
- **The topology is witnessed.** Equal outputs do not show that a cell ran under its own topology. `assemble` notes each value where it hands it to the engine's builder, and the case fails when what was noted is not what it asked for. `card-year run` prints the noted values as a line of their own before its results, unless the engine was left its defaults; the line is not part of `digest.txt`. The engine tells nobody its own settings, so that the builder obeys them is left to the unit tests of the assembly, which observe threads, pull lengths and rings.
- **Windows.** An ordinary stream has a few dozen records between two TICKs, and a TICK ends a batch. Only `dense` and `dense-hostile` fill a batch of 4,096 or a ring of 1,024, which is why they are in the matrix.
- **Debug and release.** Under `cargo test` the matrix runs in a debug build, where a slot access outside an operator's mask panics and integer overflow panics. `card-year attack matrix` runs it in the build of the binary, normally release. Both compare with the same goldens.
- **Through the binary.** The partitions `3`, `2,1` and `1,1,1` also run as processes over real files.

## 8. Invariants at every barrier (`attack invariants`)

The rules leaf defines the invariants V1 to V30, VL1 to VL5, VS1 to VS6, from version 7 on VP1 to VP8 (§17.4), from version 8 on VI1 to VI6 (§18.4), from version 9 on VR1 to VR8 (§19.4), from version 10 on VF1 to VF4 (§20.4), from version 11 on DV1 to DV11 (§21.4), from version 12 on VT1 to VT7 (§22.4), from version 13 on VK1 to VK10 (§23.4), from version 14 on VC1 to VC12 (§24.4), from version 15 on VY1 to VY10 (§25.4), from version 17 on VS7 to VS15 (§27.4), from version 20 on VE1 to VE9 (§30.4) and at version 21 VN1 to VN6 (§31.6), and the points at which each holds (`../rules/rules-design.md` §7, `../rules/approval-life-design.md` §6, `../rules/mid-year-rule-design.md` §7, `../rules/stand-in-design.md` §9, `../rules/approval-parts-design.md` §8, `../rules/interest-design.md` §8, `../rules/refunds-design.md` §8, `../rules/front-of-path-design.md` §7, `../rules/disputes-design.md` §12, `../rules/tokens-design.md` §8, `../rules/approval-kinds-design.md` §10, `../rules/stand-in-complete-design.md` §13, `../rules/entry-limits-design.md` §8, `../rules/card-numbers-design.md` §8). `proof::check` evaluates them over the bytes of committed images, using the rules leaf's layouts and the parameters of the manifest, the rules version among them, and returns violations as (invariant, epoch, slot, field, expected, found). Slot and field are those on the left of the invariant's formula; for V17 they are the approval's slot id and `approval_slot`. It also evaluates `NC-GYM-CARD-RULES-INV-029`, which has no V number and is reported as `INV-029`.

| Invariants | Need | Evaluated |
|---|---|---|
| V1 to V13 | one image | at every barrier of any stream. At rules version 1, V2 to V4 take `payments` and `cycle_payments` as 0 without reading them, and V13 requires every byte of the version-2 fields to be 0 |
| V19, V20 | one image | at every barrier of any version-2 stream |
| `INV-029`: `window_next >= window_base` for every account | one image | at every barrier of any stream, clean or not |
| V14 to V16 | one image, and the ingress | at a clean barrier (below) |
| V24, V25 | one image | at every barrier of any version-3 stream. They derive each late fee again from the statements. In a stream of version 1 or 2, V13 requires every byte of the fee fields to be 0 |
| V26, V27, V28 | one image, and the term of the manifest | at every barrier of any version-4 stream (`NC-GYM-CARD-PROOF-1197`) |
| V21 | one image, and the ingress | at a clean barrier of a version-2 stream; from version 3 on it reads the 43 bits of `payments_window` and says nothing of `payments_owed` |
| V22 | an image and the ingress | at every barrier of a version-2 stream, clean or not, for a run directory; from version 3 on with the payments taken out of turn and with `payments_owed` |
| V17 | an image and the egress file | at every barrier of any stream, for a run directory |
| V18 | two images | between an image and the latest one of an earlier epoch in `images/` or the other savepoint file, and between it and that of `--previous`. When `--previous` is older than a kept image, both comparisons are made |
| V23 | two images | wherever V18 is, for a version-2 stream |
| V29, V30 | two images, and the term of the manifest | wherever V18 is, for a version-4 stream (`NC-GYM-CARD-PROOF-1198`) |
| VL1, VL2, VL3 | one image | at every barrier of any version-5 stream, clean or not (`NC-GYM-CARD-PROOF-1270`) |
| VL4 | two images | wherever V18 is, for a version-5 stream (`NC-GYM-CARD-PROOF-1271`) |
| VL5 | an image and the ingress | at every barrier of a version-5 stream, clean or not, for a run directory (`NC-GYM-CARD-PROOF-1272`) |
| VS1, VS2 | one image | at every barrier of any version-6 stream, clean or not (`NC-GYM-CARD-PROOF-1341`) |
| VS3 | one image, and the ingress | at a clean barrier of a version-6 stream whose last effective TICK stands at 00:00 UTC and not at `START_NS` (`NC-GYM-CARD-PROOF-1342`) |
| VS4 | one image | at every barrier of a well-formed version-6 stream (`NC-GYM-CARD-PROOF-1343`) |
| VS5 | an image and the ingress | at every barrier of a well-formed version-6 stream, for a run directory (`NC-GYM-CARD-PROOF-1343`) |
| VS6 | an image, the ingress and the egress file | at every barrier of a version-6 stream, clean or not, for a run directory (`NC-GYM-CARD-PROOF-1344`) |
| `recon_breaks = 0`, `ticks_ignored = 0`, no approval flag (`NC-GYM-CARD-PROOF-186`, versions 1 to 5); at version 6 `NO_APPROVAL` is allowed on an approval with `response` 6, and nothing else (`NC-GYM-CARD-PROOF-1376`); from version 7 on `AFTER_END` is allowed there too, but only beside `NO_APPROVAL` (`NC-GYM-CARD-PROOF-1507`); from 17 on bit 5 (`UNREPORTED`) as well (`NC-GYM-CARD-PROOF-2222`); where accounts have offers, `IN_OFFER` is set aside in the last two | one image | for a well-formed stream; for any other they are named as skipped, as `recon_breaks`, `ticks_ignored` and `approval_flags` |

**Clean barriers.** The table does not record whether a barrier is clean, so the checker decides it from the ingress. It does so by structure and without the oracle: the checker is a second line of evidence, and must not borrow the first one's reading of the rules. Among the records before the CHECKPOINT, take the last TICK that passes the host checks, is stamped within `START_NS ..= END_NS`, and is stamped later than every earlier such TICK. The barrier is clean when every record between that TICK and the CHECKPOINT is a control record, which is decided by its `status_flag` alone (`../world/world-design.md` §1.1); when there is no such TICK, when every record before the CHECKPOINT is one. A data record that is itself rejected makes a barrier count as not clean, so the rule errs only towards skipping.

**Payments the stream holds.** V22 compares the ledger with the payments that arrived. The checker reads the ingress once and notes, for each accepted PAYMENT, its position, account, number and amount, and whether it is taken. At version 2 that is when its number is above every earlier one of the account. From version 3 on it is also when the account has had no accepted PAYMENT with its number and the highest number before it is at most five above. The checker decides this from the numbers of the stream, by a list of those that each account has had, and never from `payments_owed`, which is what it judges: from the same list it derives the five bits for the image and requires them bit for bit. An image is then compared with the notes up to its ingress offset. A PAYMENT is accepted when it passes the host checks of `../rules/rules-design.md` §3.3 and the application checks of `../rules/rules-design.md` §3.4 and stands before an accepted END_OF_STREAM. For the host checks the checker uses the engine's own validation, as for clean barriers. The application checks it has written out itself and calls nothing of `ops` or `settle`: with the operators' own test, a payment wrongly refused would be missing on both sides. A test takes such a payment out of the table and puts it among the dead letters, and requires V22 to be reported.

**Requests the stream holds.** VL5 compares the three fields of a limit with the records. The checker notes, for each account, its first accepted `LIMIT_SET` and every accepted `AUTH_DECIDE` after it, with position and request number. Accepted is decided as for a PAYMENT, by the checker's own reading of the application checks. The step that closed the account's last cycle is taken from `cut_day` of its last statement in the image, which other invariants judge. The checker never reads `limit_next` to decide which requests count (`NC-GYM-CARD-PROOF-1272`).

**The field a violation names** is the one on the left of the relation as the rules state it: `minimum_due` for V19; `past_due` for V20, or `flags` where the mark is on a statement; `payments_window` for V21; `payment_next`, for the sum `payments_window` and for the owed numbers `payments_owed` for V22, each reported when it is wrong; `past_due` for V23; `late_fee` for V24; `cycle_late_fee` for V25; `settled_s` for V26, V29 and V30; `flags` for V27; for V28 the first of `legs`, `response`, `hold` and `flags` that is wrong (`NC-GYM-CARD-PROOF-1201`). For VL1 to VL5 it is the first of `request_limit`, `cycle_requests` and `limit_next` that breaks the relation, for VL3 `limit_next`, `request_limit` or `status`, always of the account's AUTH slot (`NC-GYM-CARD-PROOF-1273`). For VS1, VS2, VS3 and VS6 it is the first of `standin_sum`, `network_next` and `standin_count` that breaks the relation, for VS4 `standin_count` where the number is above its limit and `standin_sum` otherwise, and for VS5 `response` of the approval (`NC-GYM-CARD-PROOF-1347`).

**Below rules version 4** the checker names none of V26 to V30, neither as evaluated nor as skipped (`NC-GYM-CARD-PROOF-1199`), and allows no approval to pass from `OPEN` to `EXPIRED` under V18.

**Below rules version 5** the checker names none of VL1 to VL5, neither as evaluated nor as skipped (`NC-GYM-CARD-PROOF-1274`). The bytes 40 to 47 of an AUTH slot are reserved bytes there, for `check` and `compare`, and one of them that is not 0 violates V13 alone (`NC-GYM-CARD-PROOF-1275`, `NC-GYM-CARD-PROOF-1276`).

**From rules version 6 on** V10, V16, V17 and V28 have the form of `../rules/stand-in-design.md` §9, and at version 6 V8, V11 and V13 as well (`NC-GYM-CARD-PROOF-1345`); from version 7 on V8 and V11 have another (§17.4), and V13 has one of its own at version 7 (§17.4), at version 8 (§18.4), at version 9 (§19.4), at version 10 (§20.4) and at version 12 (§22.4). VS3 to VS6 are named as skipped where the barrier, the kind of the manifest, a missing ingress or, for VS6, a missing egress file does not allow them (`NC-GYM-CARD-PROOF-1346`). *Well formed* is what the manifest says by `kind = well-formed`, so VS4 and VS5 are skipped over every mutated and edited stream, `standin-noon` among them. **Below rules version 6** the checker names none of VS1 to VS6 (`NC-GYM-CARD-PROOF-1348`). The bytes 32 to 39 of an AUTH slot are reserved bytes there, for `check` and `compare`, and one of them that is not 0 violates V13 alone (`NC-GYM-CARD-PROOF-1349`, `NC-GYM-CARD-PROOF-1350`). Byte 39 stays reserved up to version 19; from version 20 on it holds the points used (§30.4).

**Which version judges an image.** A table of a changed run is judged by the version of the life that committed it (`NC-GYM-CARD-RULES-LIMIT-050`). `epochs.tsv` tells that version: an `epoch` line marked `closed` names the life that committed it, and that life applied what its line `applied` says, or without one the version of the manifest. A line marked `restored` was written by the life after; the table was committed by the last life before the writer whose `life` line gives another epoch id. A life between the two that was killed right after its restore names the epoch itself (`NC-GYM-CARD-PROOF-1277`). An image outside a run directory comes without such a file and is judged by the version of the manifest given with it. `run --check-invariants` judges by the version it applies.

**Rules version 2.** Below version 3 the checker names neither V24 nor V25, neither as evaluated nor as skipped. It reads all 48 bits at LEDGER 32 as `payments_window` and does not know the name `payments_owed`. LEDGER bytes 58 to 59 and STATEMENT bytes 42 to 43 are reserved bytes for `check` and `compare`, for the reasons given next for version 1.

**Rules version 1.** The checker names none of V19 to V23, neither as evaluated nor as skipped. They would say nothing new: V13 requires every byte of the payment fields to be 0. A damaged payment field of a LEDGER slot, or of a cut STATEMENT slot judged without an earlier image, is therefore reported once, as V13, and not a second time by V2 to V4. In a statement that is not cut V5 is reported as well, since it requires such a slot to be all zeros. With an earlier image that already holds the same cut statement, V18 reports the changed byte too, as it does any other. The bytes of these fields are reserved bytes at version 1, for `check` and `compare` alike, and carry no field name. For LEDGER byte 32 set to 1, `check` prints to stderr:

```
failed: V13: epoch <epoch id>, slot <slot>, field reserved: expected 0, found 0x01 at byte 32
```

The checker reports how many barriers it took as clean and how many it skipped, counted over the accepted CHECKPOINTs of the whole ingress. A CHECKPOINT that host validation rejects is no barrier. In a well-formed stream every barrier must be clean, and one that is not is a failure.

An invariant that could not be evaluated is named as skipped in the output, never counted as passed. For an image outside a run directory `card-year check` evaluates V1 to V13 and `INV-029`, for a version-2 image V19 and V20 as well, for a version-3 image also V24 and V25, for a version-4 image also V26 to V28, for a version-5 image also VL1 to VL3, for a version-6 image also VS1 and VS2, and VS4 where the manifest is `well-formed`, for a version-7 image also VP1 to VP3, for a version-8 image also VI1 to VI4, for a version-9 image also VR1 to VR5, and V18, for a version-2 image V23, for a version-4 image V29 and V30, for a version-5 image VL4, for a version-7 image VP7, for a version-8 image VI6 and for a version-9 image VR7 as well, when `--previous` gives it a second image, which must be of an earlier epoch (else 64). Skipped invariants do not change its exit code: it was asked for what the image allows.

**Which image a run directory is judged by.** `card-year check DIR` judges the newest valid savepoint image, or with `--epoch ID` the image of that epoch (§2), once. A clean judgement of an old state must not pass for one of the final state, so without `--epoch` the command judges the last state the run recorded, and says so when it cannot:

- Every savepoint file that is present and not a valid image is named on stdout, one line each, with the reason.
- When `epochs.tsv` records a later epoch than the image's, the state the run last committed is not the one judged. The judgement is printed, and the command exits 1. An `epochs.tsv` that cannot be read as §2.1 defines it ends the command with its error.
- When the image is not shown to be the last recorded state for any other reason of §2 (no `epoch` line, a line of the image's epoch with another header, also when a later epoch is recorded, an image later than every line, an unfinished `epoch` line), nothing says which state it is. The command prints no judgement and refuses with `CARD-E-NOT-LAST`. An image changed and resealed by hand is refused in this way too, and is judged with `--epoch`.
- `egress.bin` and `dlq.bin` must each be a file, links followed, that holds at least the records the image counts, in complete records of 128 bytes. One that holds fewer is a failed check that names the file and both numbers, and V17 is judged against the records there are. One that does not exist, a link that leads nowhere included, is `NC-E-INPUT-MISSING` (66), also where the image counts no record, and one that is no regular file `NC-E-IO` (74). Both refusals come before any judgement. More records are no failure, because a killed run leaves them. Of the contents `check` reads only what V17 needs.
- A torn file whose commit `epochs.tsv` does not record is what a kill inside a commit leaves. It is named, and the exit code is that of the judgement.
- Of the images in `images/` that V18 could be judged against, only the one with the greatest epoch id below the judged image's in its name is read. `run` never leaves a torn one there. One that is no valid image, that has another slot count or profile, or that is of another epoch than its name gives is a failed check, which names the file or, for another slot count or profile, the epoch in its header; the judgement is printed, no older kept image is taken instead, and the command exits 1. One with the run tag of another run is refused (§2).
- The image's cursor and epoch id must name one barrier of the directory's ingress. Otherwise nothing ties the image to the stream, V14 to V16 cannot be placed, and the command exits 1. An image given with `--manifest` has no ingress beside it, and this is not checked.

The line `evaluated` names the checks made on that one image; V18 is among them when there was an earlier image to compare with. The line `barriers` counts the clean barriers of the ingress, not images judged. The last line says what the result is about, and that it is not about the outputs:

```
judged     the state at epoch <epoch id>, <which>; the contents of egress.bin and dlq.bin are for compare to judge
```

`<which>` is `the last that epochs.tsv records`; `not the last that epochs.tsv records`, when the command exits 1 for that reason; or `as asked`, with `--epoch`. For an image given with `--manifest` the line is

```
judged     the state at epoch <epoch id>, one image alone; the outputs of its run are for compare to judge
```

**What the invariants cannot see.** No invariant ties a decline code to its cause. A stored response changed from `DECLINED_FUNDS` to `DECLINED_NOT_OPEN` passes V1 to V18, and only the comparison with the oracle finds it. A test makes that change and requires both: silence from the checker and a report from `compare`. §13.2 lists the other defects of this kind.

Nor does any invariant see a payment credited after the cycle close of its step instead of before it. The payment then stands on the next statement, every sum still holds, and V1 to V30 pass. A test moves a payment in this way and requires silence from the checker and a report from the comparison.

A wrong past-due mark is seen, but not in every image by itself. V20 is exact at the barrier whose last settlement step ended the due day. At a later barrier, once a late payment has reached the minimum, one table fits both a mark and none, and V23, which compares two barriers, finds a mark that was lost. From version 3 on V25 finds it in the one table as well, unless the late fee was 0 or was lost with the mark.

Some wrong expiries pass V1 to V30; `../rules/approval-life-design.md` §6 lists them. A test plants the *unnoticed expiries* of this table and requires silence from the checker at every barrier and a report from the comparison (`NC-GYM-CARD-PROOF-1233`):

| Example | Planted at the barriers | Right | Planted | The wrong rule behind it |
|---|---|---|---|---|
| L1 | from 9 January on | slot 7: `settled_s` 777,600 | 727,200, the second of 8 January 10:00 | a hold ends at a step that closes no day, or `settled_s` is the end of the term |
| L4 | from 9 January on | slot 7: `CLEARED`, `flags` 0 | `EXPIRED`, `flags` 4 | expiries are looked for before the step posts |
| L31 | 9 January 12:00 alone | slots 7 and 8: `EXPIRED`, `hold` 0, `settled_s` 820,800 | `OPEN`, `hold` 30,000 and 10,000, `settled_s` 208,800 | the end of the closed day decides |
| L31 | 9 January 12:00 alone | slot 8: `EXPIRED`, `hold` 0, `settled_s` 820,800 | `OPEN`, `hold` 10,000, `settled_s` 208,800 | a step ends one hold of an account |
| L10 | from 11 January on | slot 7: `settled_s` 882,000 | 864,000 | `settled_s` is the midnight before the step |
| L5 | from 10 January on | slot 7: `settled_s` 781,200 | 777,600 | a late clearing leaves `settled_s` |
| L7 | from 10 January on | slot 7: `flags` 6 | 4 | a late clearing has no `OVER_CLEARED` |
| L5 | 10 January alone | slot 3: `cycle_purchase_count` 1 | 0 | a late clearing is not counted |

Six wrong programs around a request limit pass V1 to V30 and VL1 to VL5 as well; the table in `../rules/mid-year-rule-design.md` §7 lists them with the examples that state the right values. They are mutants of §11.2, and the checker is run on them and expected to miss them (`NC-GYM-CARD-PROOF-1279`).

Wrong programs around stand-in pass V1 to V30, VL1 to VL5 and VS1 to VS6 as well. The table of stand-in mutants in §11.2 marks them; the checker is run on each and expected to miss it (`NC-GYM-CARD-PROOF-1351`). Two more, which log the code of the issuer in the place of the network's, are missed over every stream that is not well formed and found by VS5 over `standin` (`NC-GYM-CARD-PROOF-1352`).

- `card-year run --check-invariants` checks each image when its commit closes, reading it back from disk, so what is checked is what was committed and not the live table. For V18 the earlier image is the one checked before in the same process. The first check of a process has none in memory and takes the latest earlier one the directory holds, as `card-year check` does, so the step from the epoch a life resumed from to the first it commits is judged like any other. When that image is of another run, `run` ends with `CARD-E-IMAGE-FOREIGN` (65). A violation is recorded, the run continues, and `run` exits 1 at its end with the first violating epoch. The line `skipped` names the invariants that were evaluated at fewer epochs than were checked: V18, from rules version 4 on V29 and V30 (`NC-GYM-CARD-PROOF-1200`), from rules version 5 on VL4 (`NC-GYM-CARD-PROOF-1278`), from rules version 7 on VP7 (`NC-GYM-CARD-PROOF-1476`) from rules version 8 on VI6 (`NC-GYM-CARD-PROOF-1556`) and from rules version 9 on VR7 (`NC-GYM-CARD-PROOF-1645`), when the first epoch of the stream is among them, which has no earlier one, V14 to V16, and from rules version 7 on VP4 to VP6, and from rules version 9 on VR6, when a barrier is not clean, and over a stream that is not well formed the three checks that need one, with 0. The line `checked` gives how many of the `E` epochs were checked. When that is fewer than `E`, as over a directory whose run was resumed or already finished, `run` exits 2 and the line says so. In a kill run the epochs checked by all lives count together: each life reports the epochs whose invariants it checked, and what it skipped at each, on standard error, in lines the parent parses.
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
    pub rules_version: u32, // R
    pub run_tag: u64,       // RUN_TAG
    pub late_fee_first: u32,  // LATE_FEE_FIRST; not read at R <= 2
    pub late_fee_repeat: u32, // LATE_FEE_REPEAT; not read at R <= 2
    pub hold_days: u32,       // HOLD_DAYS; not read at R <= 3
}

pub struct DeadLetter { pub reason: u16, pub op_index: u8 }

pub struct Outcome {
    pub egress: bool,                    // the record is written to egress
    pub dead_letter: Option<DeadLetter>, // the record is dead-lettered
    pub checkpoint: bool,                // an accepted CHECKPOINT: a barrier
}

pub struct LastStatement {
    pub cycle: u32,         // cycle_index
    pub closing_day: u32,   // epoch days
    pub due_day: u32,
    pub new_balance: i64,   // cents; negative for a credit balance
    pub minimum_due: u32,   // cents; 0 at rules version 1
}

impl Model {
    pub fn new(params: &Params) -> Result<Model, String>;
    pub fn push(&mut self, record: &[u8; 128]) -> Outcome;
    pub fn slot_count(&self) -> u64;
    pub fn slots(&self) -> Vec<u8>;      // slot_count × 64 bytes, as of the last push
    pub fn last_statement(&self, account: u32) -> Option<LastStatement>;
    pub fn from_table(params: &Params, slots: &[u8], epoch: u64) -> Result<Model, String>; // for tests alone
}

pub fn record_crc(record: &[u8; 128]) -> u32;
```

- All items are public, and `Model` is a struct whose fields are private.
- `new` refuses parameters that `rules-design.md` §2 does not accept, with a message that names the parameter. The two fee amounts are parameters at `R >= 3` only. Below that `new` refuses no value of theirs and nothing the model does depends on them. The same holds of `hold_days` below `R = 4`; at `R >= 4` a value outside `1 ..= 3,660` is refused (`NC-GYM-CARD-PROOF-1205`, `NC-GYM-CARD-PROOF-1206`). At `R = 5` the parameters are those of `R = 4`, and the model takes `LIMIT_SET` records (`NC-GYM-CARD-PROOF-1280`). At `R = 6` the model has the four stand-in parameters as `u32` fields of `Params` as well (`NC-GYM-CARD-PROOF-1353`). One outside its range is refused by name (`NC-GYM-CARD-PROOF-1354`); below `R = 6` their values are neither judged nor of influence (`NC-GYM-CARD-PROOF-1355`). At `R = 7` the parameters are those of `R = 6` (`NC-GYM-CARD-PROOF-1483`), with at most 2,047 approvals an account (`NC-GYM-CARD-PROOF-1484`), and at `R = 8` those of `R = 7` (`NC-GYM-CARD-PROOF-1563`). At `R = 9` the model has `refunds_per_account` as well (`NC-GYM-CARD-PROOF-1623`, `NC-GYM-CARD-PROOF-1624`), which it does not judge below that (`NC-GYM-CARD-PROOF-1625`). At `R = 10` the parameters are those of `R = 9` (`NC-GYM-CARD-PROOF-1701`).
- Whoever writes the oracle works from the text of the rules leaf and this section alone: not from the code or the tests of the pipeline, nor from the text of the engine leaf. Two programs written from each other would agree on a shared error.
- `push` takes every complete record of the stream in order, control records included. `egress` and `dead_letter` never both apply. An accepted control record, a dropped leg or an accepted PAYMENT has neither.
- After an accepted END_OF_STREAM, `push` changes nothing and returns an outcome with nothing set.
- `slots` may be costly. It is called at barriers, never per record. How a `Model` stores its state is its own affair; a slot no record has reached reads as zeros.
- `Params` and `Outcome` hold plain integers and flags, so neither side's types cross the boundary.
- `last_statement` gives the statement an account cut last, as of the last push, and `None` for an account without one. It changes nothing. A generator that has just pushed a TICK learns from it what the cardholder now owes and by when, and can choose a payment. The comparison never calls it, so an error in it can shape a stream but not hide a difference.
- `prior: Option<Prior>` in `Params`, with `pub struct Prior { pub rules_version: u32, pub run_tag: u64, pub epoch: u64 }`, holds the three parameters of a changed year (`../rules/year-change-design.md` §4) and is `None` for every other run (`NC-GYM-CARD-PROOF-1433`, `NC-GYM-CARD-PROOF-1435`). `new` refuses a pair, a tag or an epoch that `SWITCH-055` or `SWITCH-057` refuses (`NC-GYM-CARD-PROOF-1434`). A model with a `prior` takes the whole stream from its first record. `from_table` given an `epoch` of at least that of `prior` goes on in the second part.
- `from_table` goes on from the bytes that `slots` gave after an accepted CHECKPOINT with the `sequence_id` `epoch` (`NC-GYM-CARD-PROOF-1377`). It is for tests that ask what would follow from another table, such as the floor of `standin-noon` (`NC-GYM-CARD-PROOF-1330`). No command and no suite calls it: an oracle that continued from the pipeline's table would inherit its errors.
- At `R >= 3` the minimum that `last_statement` gives contains the late fee, as `STATEMENT.minimum_due` does.
- `last_statement` is asked once per account and cycle, so its cost must not grow with the number of slots.
- A note, not part of the interface: the package is written in two halves, the judging of records with the effect of a leg, and settlement. They share the parameters and nothing else, and meet where an accepted TICK is applied.

`RUN_TAG` influences no outcome and one field of the WORLD slot. The generator, which asks a model which purchases to clear and what a statement asks for, builds it with `RUN_TAG` 1, because the real tag exists only once the manifest is written. The comparison uses the real one.

### 9.2 Comparison

`compare` reads the parameters from the manifest and pushes the ingress of the finished run through a model of its own. It builds the two sink files it expects from the outcomes and the ingress bytes, in the output forms of `rules-design.md` §3.5 and with the oracle's CRC function, not the engine's. At each barrier it asks the model for the slot region.

**Which epochs.** It walks the requested ones in ascending order. `all` requests every entry of the barrier list, and under a successor manifest every one from `change_epoch` on, since the first part was committed in another directory (§2.4). An epoch without an `epoch` line in the run's `epochs.tsv` was not committed as far as anyone can show. `compare` names it, still compares the other requested epochs and the sinks, and exits 1 when they differ and 2 (not checked) when they do not, never 0. Every requested epoch the run did not commit is named, wherever a difference ends the comparison. It does not make up for the epoch with a run of its own. An explicit `LIST` that names an epoch which is no barrier of the stream is a usage error (64), also on a stream without any barrier. With `last` or `all`, a run without any barrier has nothing to compare and gives exit 2.

**Which image.** `images/` first, then `sp.a` and `sp.b`. A file in `images/` that is not a valid image, or whose header has another epoch id, is a difference (exit 1). An image whose slot count or profile is not the model's is no difference but a refusal, `CARD-E-IMAGE-FOREIGN` (65). Slots are compared byte for byte, reserved bytes included, and then the `state_root` of the image with the compared run's line, whichever image it was; a difference in either is a failure. The report lists as compared only the epochs whose slots were.

**Images made again.** An epoch with no file in `images/` and no valid image in the pair has no image to compare. `compare` then runs the pipeline once more over the same stream in `compare.tmp/`, inside the run directory so that the ingress can be a hard link. Such an image stands for the run only when the run had the same state, since its root must equal the run's `epoch` line. The second run hands over each wanted image in memory when its commit closes, waits until it is taken, and ends after the last wanted one. On disk it has only its own savepoint pair, whose older file each commit overwrites. So `compare.tmp/` never holds more than two images, whether one epoch is missing or every epoch of a year, and epochs whose image the run directory holds are never taken from it.

**The final state of the run** is not replaceable in this way. When the directory holds no valid image of the last epoch `epochs.tsv` records (the greatest epoch id), what the run committed last is lost, however well it can be made again. `compare` finishes its comparison, says so in a line and exits 1. A directory that holds that image gets no such line.

**The run's own record.** The first 128 bytes of the image must be the `header` field of the run's `epoch` line, the offsets in them those of the oracle, and the barrier timestamp in them that of the CHECKPOINT record. At every compared barrier the three offsets in the run's `epoch` line must equal the oracle's own: egress and dead letters its counts at that barrier, `ingress` the position of the barrier record plus one. When `epochs.tsv` holds more than one line for the epoch, every one of them must agree with the comparison, and two that differ in more than the mark and the life are a failed check (exit 1).

**The sinks** come last. When the run committed the last epoch of the barrier list, both files must equal the expected ones over their whole length. Otherwise they are compared up to the offsets of the latest epoch committed, since what follows is not yet final.

**A trailing partial record.** An ingress whose length is not a multiple of 128 ends in 1 to 127 bytes that are no record (`rules-design.md` §3.3). The oracle is pushed the complete records only. `compare` prints how many bytes follow. The engine must report a truncated input, write nothing for them to either output and change no slot, so its sinks and slots must equal what the complete records give. The commands `run` and `compare` refuse such a file through `check_inputs`; the suites reach the case through `assemble` and call the comparison as a function (§10).

The first difference ends the walk and is reported, with exit 1:

```
epoch 9 (record 1387), slot 6, AUTH, account 5
field      open_to_buy   bytes 8..16
engine     241000
oracle     245500
slots differing at this epoch: 3   (6, 30, 1399)
records addressed to slot 6:
  …
  1254  AUTH_DECIDE   1200 cents …
  1289  AUTH_DECIDE   4500 cents …
last effective TICK before the barrier: record 1386
```

The slot reported in detail is the differing one with the lowest id. Field names and offsets come from the rules leaf's slot layouts; for a difference in reserved bytes the report names the first differing byte. Which bytes are reserved depends on the rules version. At version 1, LEDGER byte 32 set to 1 gives the lines `field      reserved   bytes 32..33`, `engine     1` and `oracle     0`. From version 3 on two fields share the bytes 32 to 37 of LEDGER. A difference there is reported as `payments_window` when the low 43 bits differ, else as `payments_owed`, both with `bytes 32..38`; the two values printed are those of the field that is named, and never of the 48 bits together. The addressed records are the last ones before that epoch's CHECKPOINT, at most eight, in ingress order. A record counts for the slot its `domain_id` names, a dead-lettered one included, except a control record whose `domain_id` is 0, which counts for no slot. For a sink the report gives the first differing record index, both records decoded, and the ingress index the oracle derived it from.

A disagreement is a finding in the engine side, the oracle or the rules text. The report does not say which. Neither side is changed until the rules text has been read again and, when it allows both readings, corrected first.

The generator asks the oracle which purchases to clear and which minimum a cardholder meets or misses, so a well-formed stream is shaped by the oracle's reading of the rules. The mutated streams, the payment cases of §9.3 and the cases of §9.4 to §9.6, §9.8, §17.3, §18.3 and §19.3 are what take both sides outside it.

**The comparison is attacked too.** A test changes one byte in each of a slot, an egress record and a DLQ record of a finished run, and requires `compare` to report exactly that place. The slot is changed in a kept image whose hashes are then recomputed; otherwise the image would be refused as invalid before any slot is looked at.

**World sets at every barrier.** The images of all savepoints of `year` do not fit in memory, and to write them to disk would serve nothing but this comparison. A case of `attack oracle` that compares every barrier of `slice` or `year`, with the set's own seed or another, therefore keeps no image. It runs the pipeline twice over one stream, with source, sinks and savepoint storage in memory and in the default topology:

1. The first run goes to its end. Of it the case keeps both outputs and the 128 header bytes of each commit.
2. The second stops when a commit closes, hands over that image and stands still until the image has been compared and dropped. Beside the pipeline's own savepoint pair the case so holds one image at most.

`slice` would fit in memory. It takes the same path so that the path runs at the scale `release` too.

At each barrier the comparison above steps the oracle to the CHECKPOINT and compares every slot, then the header of the image with that of the first run, and the three offsets and the barrier timestamp in it with the oracle's. At the end it compares both outputs of the first run over their whole length. An epoch that only one of the two runs committed counts as a header that differs: the case fails and names the epoch. So the images stand for the run whose outputs are compared. An image is read with the engine's own validation, as everywhere in this leaf, and one that is not valid fails the case.

Such a case has a **required number** of savepoints: one for each day of the set's range and the one at its start, 367 for `year` and 32 for `slice`. A case that found no difference and compared another number fails, also under `--case`. An epoch that neither run committed is such a missing savepoint: the case names both numbers and the epoch. This is no floor of §1.3, which counts evaluations over a whole suite and does not apply to a single case. The numbers are written down in the suite and not taken from the stream, so that a stream that came out too short is noticed. A case that found a difference ended there; it reports the difference and nothing about the number. For every case of the suite whose comparison ended without an error, the payment cases included, the report has a line with the number of savepoints compared. When one of the two runs of a world set ends with an error, that error is what the case reports, wherever the run was: the case fails, and the report states neither an epoch nor a number of savepoints for it. A case that holds two runs to the oracle, such as `P0-versions`, prints it for each, as `2 x 61`. A rejected case prints that of the run with the rejected record; the run without it is only compared with that one.

The cases run on the pool like all others, since nothing in them depends on time. Those of `year` are handed out first, because the longest case bounds the time of the suite. The seeds are fixed numbers, and a case id ends in its seed, as in `year-seed-9001`. A seed whose stream the generator refuses, for example because an account makes more requests than it has approval slots, is a failed case and not a skipped one.

**The comparison of world sets is attacked too.** The function that runs such a case takes the stream, the required number and the way a pipeline is put together. In the fast tier a test gives it `short`, and `hostile-short` for the dead letters. It has to pass both, and then to fail with each of these defects alone:

| Defect | The case must fail and name |
|---|---|
| Settlement changes one byte of a cut statement at the TICK of 00:00 UTC directly before a CHECKPOINT in the middle of the stream, and puts it back at the next TICK. The outputs and every later table are right | the epoch, the slot and the field |
| One record on its way to egress, or one on its way to the dead letters, has a byte changed | the output and the index of the record |
| The second run writes another barrier timestamp into the header of one image | the epoch and the header field |
| One of the two runs, the first or the second, does not commit one epoch | the epoch |
| Both runs miss the same epoch | both numbers |
| The second run writes a header whose CRC is wrong | the epoch |
| The source of one of the two runs, the first or the second, gives an error instead of a record, in the middle of the stream or after its last CHECKPOINT | the error, and no number of savepoints |
| None, but the required number is one more than the stream has | both numbers |

**What the suite `oracle` does not show.** Its runs write to sinks and storage in memory, so it says that the operators, settlement and the engine compute what the rules say, and nothing about the files a run leaves: a file sink that damaged every record would pass it. That the files hold those results is the claim of `card-year compare DIR`, which reads the sinks and images of a run from disk, and of the suite `matrix`, whose processes run the binary over real files and are held to the same expected outputs as its cells (§7). `compare DIR --epochs all` makes the comparison at every savepoint over files too, and needs no kept image for it: the images made again come from a run over real files, one at a time, and each must have the `state_root` of the run in `DIR`. No suite does this for `year`. A case that ends with an error is a failed case: the suite reports it, runs the others and does not pass.

### 9.3 Payments at their edges

The pipeline and the oracle are written from one text, so both can misread it in the same way. The cases below therefore state their expected values here, worked out by hand from `../rules/rules-design.md` §6.5, and each program is held to them by itself.

**Payment cases.** Each is the stream of the worked example in `../rules/rules-design.md` §10.2 with other payments: `A = 2`, 60 days from 2028-01-01, a TICK every hour, a CHECKPOINT after each TICK at 00:00. Account 0 owes 30,000 cents on its first statement, with a minimum of 2,500 due on 24 January; the next statement is cut on 2 February. Unless the case says otherwise there is one payment, with number 0, to slot 3. Statement 0 is the first one, statement 1 the one cut on 2 February. "The due window" ends with the TICK of 25 January 00:00, "the cut window" with that of 2 February 00:00.

| Case | Payment | Must hold |
|---|---|---|
| P0 | none | `past_due` 1 at the barrier of 25 January; on statement 1 `PAST_DUE`, `minimum_due` 2,500; `past_due` 0 at the barrier of 2 February |
| P1 | 2,500, stamped 24 January 23:30, directly before the TICK of 25 January 00:00 | `past_due` 0 and `cycle_payments` 2,500 at the barrier of 25 January; statement 1 without mark |
| P2 | 2,500, stamped 24 January 23:30, but directly after the TICK of 25 January 00:00 and before its CHECKPOINT | At the barrier of 25 January `past_due` 1, `payments_window` 2,500, `payment_next` 1, `cycle_payments` 0; at that of 26 January `past_due` 1, `cycle_payments` 2,500; on statement 1 `payments` 2,500, `new_balance` 27,500 and `PAST_DUE` |
| P3 | 2,499 in the due window | `past_due` 1 at the barrier of 25 January |
| P4 | 1,250 in the window that ends 24 January 12:00, and 1,250 with number 1 in the due window | `past_due` 0 at the barrier of 25 January |
| P5 | 2,500, stamped 25 January 00:30, but before the TICK of 25 January 00:00 | as P1 |
| P6 | 2,500 in the cut window | on statement 1 `payments` 2,500, `new_balance` 27,500 and `PAST_DUE`; `cycle_payments` 0 at the barrier of 2 February |
| P7 | 2,500 in the window after the cut window | on statement 1 `payments` 0, `new_balance` 30,000 and `PAST_DUE`; `cycle_payments` 2,500 at the barrier of 3 February |
| P8 | 2,500, stamped 25 January 12:00, in a stream without the TICKs from 25 January 00:00 to 23:00, whose CHECKPOINTs stay | `past_due` 0 at the barrier of 26 January: one step closes both days and counts what it credits |
| P8, twin | as P8, but 2,499 | `past_due` 0 at the barrier of 25 January and 1 at that of 26 January: the step that closes several days makes the due test |
| P9 | 40,000 on 10 January | `posted_balance` −10,000 and `open_to_buy` 60,000 at the barrier of 11 January; on statement 1 `new_balance` −10,000 and `minimum_due` 0; `past_due` 0 at the barrier of 25 February |
| P10 | 2,500 on 10 January, the same record again in that window, and again a day later | `cycle_payments` 2,500 and `payment_next` 1 at the barrier of 12 January |
| P11 | on 10 January, in one window, 2,500 with number 5, then 1,000 with number 3 and 1,000 with number 4 | `cycle_payments` 2,500 and `payment_next` 6 at the barrier of 11 January. At version 3 the outcome is another one (§9.4) |
| P12 | on 10 January 2,500 with number 65,534, then 1,000 with number 65,534 | `cycle_payments` 2,500 and `payment_next` 65,535 at the barrier of 11 January |
| P13 | 1,000 on 10 January to slot 4, the ledger of account 1, which never opens | in slot 4 `posted_balance` −1,000 and `cycle_payments` 1,000 at the barrier of 11 January |
| P14 | 43 payments of 99,999,999 in one window of 10 January, numbered 0 to 42 | `cycle_payments` 4,299,999,957, `posted_balance` −4,299,969,957 and `payment_next` 43 at the barrier of 11 January: the sum of a window exceeds 32 bits |
| P15 | The account opens with a limit of 500,000, buys once, for 250,100, and pays 2,501 in the due window | on statement 0 `new_balance` 250,100 and `minimum_due` 2,501; `past_due` 0 at the barrier of 25 January |
| P16 | as P15, but pays 2,500 | `past_due` 1 at the barrier of 25 January |
| P17 | The account buys once, for 1,000, and pays 1,000 in the due window | on statement 0 `new_balance` 1,000 and `minimum_due` 1,000; `past_due` 0 at the barrier of 25 January |
| P18 | as P17, but pays 999 | `past_due` 1 at the barrier of 25 January |
| P19 | 40,000 on 10 January, and on 11 January at 09:30 a request for 55,000, more than the credit limit, for approval slot 11 | the request is `APPROVED`; `open_to_buy` 5,000 at the barrier of 12 January |
| P20 | in one window of 10 January 1 cent stamped `OPEN_NS`, and 1 cent with number 1 stamped `END_NS − 1` | `cycle_payments` 2 and `payment_next` 2 at the barrier of 11 January |
| P21 | 2,500, stamped 11 January 12:00, in a stream without the TICKs from 10 January 01:00 to 12 January 00:00, whose CHECKPOINTs stay | `payments_window` 2,500, `payment_next` 1 and `cycle_payments` 0 at the barrier of 12 January; `cycle_payments` 2,500 at that of 13 January |

Every payment case ends with one egress record, that of the first request, and P19 with two. None has a dead letter. P15 to P18 leave out the second request of the worked example, which is declined there. Each case is a test of its own name. The twin of P8 is a test only and no case of the suite `oracle`. P8 alone would also pass if a step across several days made no due test at all.

In P21 two CHECKPOINTs follow each other without a TICK, and then a third with nothing but the payment before it. Only the payment can have marked the page that the last commit has to write.

**Rejected cases.** One record is added to P1. It must end in the dead letters with reason 11 and operator index 0, and every slot must stay as in P1. The record is a payment of 2,500 with number 1 on 10 January to slot 3 with `account_slot` 1, but with one of these changes:

- number 65,535;
- `account_slot` 2; or `domain_id` 1;
- `domain_id` 5 with `account_slot` 3, or `domain_id` 2 with `account_slot` 0: `account_slot + A = domain_id` holds in both, and only the kind of the slot, a STATEMENT and an AUTH slot, is wrong;
- record byte 70 or 127 set to 1;
- `primary_value` 0, −1 or 100,000,000; or `secondary_value` 1;
- a timestamp of `OPEN_NS − 1` or `END_NS`;
- the CRC flag and the CRC cleared. Every other record gets the CRC of its new bytes.

One more rejected case runs P1 itself at `R = 1`: its payment is rejected, and the slots are those of P0 at `R = 1`.

**How the cases run.** The program under test is the one a user runs, `card-year run` with its start checks. The attack writes each stream and has the world leaf write a manifest of kind `edited` for it, with the case's parameters and the counts of the file. The stream has a CHECKPOINT for every day and one more, as a well-formed one has, and ends with END_OF_STREAM.

P1 and P2 differ only in the side of the TICK on which the payment stands. From the barrier of 26 January on their tables are equal but for the mark, so the mark influences nothing else.

Each payment case is also stopped after the commit of 25 January, which is epoch 25, by `card-year life --stop-at-epoch`, and finished by `card-year run`. That is how the suite `barriers` prepares a directory (§5.6). Nothing is killed here; the suite `kills` aims a kill at the same point of P2 (§5.5). In P2 that image holds a payment that has arrived and is not yet credited, which a well-formed stream never commits.

**`calendar`.** `attack oracle` writes this version-2 stream itself, since no draw promises every date. It is no fixture: `--fixture` does not know the name. It runs from 2027-12-01 to 2028-03-31, so over a year's end, 29 February and four statements per account, with TICKs at 00:00 and 12:00 and a CHECKPOINT after each TICK at 00:00. For each cycle day from 1 to 28 it has four accounts. Each buys once, for 100,000 cents on 1 December, and the purchase is cleared in time to be posted by the TICK of 2 December 00:00, before the first cycle closes. So every minimum is 2,500, and then behaves alike on every statement:

| Account | Pays | Marks |
|---|---|---|
| on time | the minimum in the last window of the due day | none |
| in parts | 1,000 a day earlier and 1,500 in the last window of the due day | none |
| late | the minimum in the first window after the due day | one for each due day in the range |
| short | 2,499 in the last window of the due day | one for each due day in the range |

A cycle day of 1 to 5 has its due day in the month of the cut, and all four lie in the range. A later cycle day has it in the following month, and the fourth lies in April, outside. The attack places the payments by a table of month lengths of its own.

**Versions 1 and 2.** A stream without payments must run alike under both, but for the minimum and the marks (`NC-GYM-CARD-RULES-WIRE-125`). The suite runs the same record bytes under a manifest of each version, for `golden` and for P0, through the pipeline and through the oracle. P0 is there because it is certain to be marked past due at version 2. The pipeline takes the version from the manifest and the run tag from the stream identity, so there the two tables differ in `WORLD.run_tag` as well. The oracle is given one tag for both. For the same reason every comparison of two different streams in this section leaves the tag out.

### 9.4 Late fees

**Fee cases.** The worked examples F0 to F22 of `../rules/rules-design.md` §10.3 are cases of `attack oracle`, at every scale. That section gives each its records, run parameters and values, and a case adds nothing to it. F1 continues the run of F0, so the two are one stream. Every variant the section describes is a case too: both ranges of F10, F7 without its payment, F9 with the payment stamped 25 January 00:00:00, and F22 with both amounts 0. That makes 26 streams. With the two of `wide-minimum` and `wide-amount` below the suite has **28 fee streams**, and it fails when it ran another number.

- **Streams.** The attack writes each stream itself, as for the payment cases of §9.3, with a manifest of kind `edited` that states the case's two fee amounts. F12, F13, F17 and F18 have fewer CHECKPOINTs than days, so `run` takes its expected counts from the oracle (§2.2).
- **Pipeline and oracle.** `card-year run` and the oracle must agree on both sinks and, at every barrier, on every slot. No invariant may be violated at any barrier.
- **The stated values.** Each program by itself is held to every slot value §10.3 states for the case that stands in an image at a barrier of its stream, the table "The end of each run" and the general sentences at the head of the section included. The attack holds these values as constants, taken from neither program. A mistake that both programs share leaves them equal and shows only here. The barriers are:
  - for a value stated after a TICK, the first CHECKPOINT after that TICK, unless a later record has changed the value by then;
  - for a statement, every barrier from the one after its cut to the last, because a cut statement stays as it is;
  - for the end of the run, the last barrier;
  - for a general sentence, every barrier it speaks of.

  A value that exists only between two barriers, such as `open_to_buy` while a hold stands, is not judged here: no image has it. The unit tests of settlement hold those (`../engine/engine-design.md` §4).
- **The year-to-date totals** are in no slot, so no comparison of tables sees them. Where §10.3 states one, the line that `card-year report statements` prints for that statement must show it. For F16, the case with two accounts, it must show 3,000 on S1 of account 0 and 0 on S1 of account 1: a total belongs to one account.

- **The possible late fee** is on the line of every statement and in no slot either. For F0 and both streams of F22, §10.3 writes out lines, whole or by their ends; those that `card-year report statements` prints must agree with them.

**`wide-minimum` and `wide-amount`.** In the cases above no minimum and no amount needs more than 14 bits, while `late_fee` is a `u16` and `minimum_due` a `u32`. These two cases have the records of F16 without its payment, 60 days, credit limits of 20,000,000, a purchase of 9,997,000 on account 0 and one of 6,553,600 on account 1. `wide-minimum` has the default fee amounts, `wide-amount` has 65,535 for both:

| Case, account | S0: `minimum_due` | Fee of 25 January | S1: `new_balance`, `minimum_due` | Fee of 25 February | `posted_balance` at the end |
|---|---|---|---|---|---|
| `wide-minimum`, 0 | 99,970 | 3,000 | 10,000,000, 103,000 | 4,100 | 10,004,100 |
| `wide-minimum`, 1 | 65,536 | 3,000 | 6,556,600, 68,566 | 4,100 | 6,560,700 |
| `wide-amount`, 0 | 99,970 | 65,535 | 10,062,535, 166,160 | 65,535 | 10,128,070 |
| `wide-amount`, 1 | 65,536 | 65,535 | 6,619,135, 131,726 | 65,535 | 6,684,670 |

The low 16 bits of 65,536 are 0, so a program that caps with them charges account 1 nothing. They are fee cases like the others, with their values stated here.

**`calendar-fees`.** The records of `calendar` (§9.3) once more under a manifest of rules version 3 with the default fee amounts. It charges fees on every due day of the month that a cycle day can give, and over a year's end. The records are the same, so the late account still pays 2,500 and the short one 2,499, which from the second statement on is less than the minimum. The marks therefore stay those of `calendar`. An account on time or in parts is charged nothing. A late and a short account are charged the same fees:

| Failed due test of | Minimum missed | Late fee |
|---|---|---|
| the first statement | 2,500 | 2,500: the first amount, capped |
| the second | 1,000 + 2,500 = 3,500 | 3,500: the repeat amount, capped |
| the third | 1,010 + 3,500 = 4,510 | 4,100 |
| the fourth, for a cycle day of 1 to 5 only | 1,026 + 4,100 = 5,126 | 4,100, still on the ledger at the end |

**Overtaken payments.** The worked examples T1 to T12 of `../rules/rules-design.md` §10.4 are cases of `attack oracle` as well, at every scale: with the two forms of T3, T6 and T9 **15 streams**, and the suite fails when it ran another number. T12 has the payments of P11 (§9.3) under version 3. All that is said above of the streams, of pipeline and oracle and of the stated values holds for them too. §10.4 states many values for the moment between two payments; at a barrier only those can be seen that still stand there, and unit tests of `card.network` hold the others. T8 has its barrier between the two payments, so its image of epoch 11 holds a sum and an owed number together.

Each of the 15 streams is also stopped after the commit of 11 January, which is epoch 11, by `card-year life --stop-at-epoch`, and finished by `card-year run`; sinks, tables at every later barrier and digest must be those of the uninterrupted run. In T6a, T6b, T7 and T8 the owed number is then known from the image alone.

**Versions 2 and 3.** As long as each account's payment numbers come in order with none left out, the two versions agree without a missed minimum (`NC-GYM-CARD-RULES-WIRE-145`), and so they do when both fee amounts are 0 (`NC-GYM-CARD-RULES-WIRE-146`). A stream with an overtaken payment or a number left out is not compared across the two. The suite runs the records of F8 at both versions, and those of P0 (§9.3) at version 2 and at version 3 with both amounts 0. Pipeline and oracle each have to give equal tables and sinks, but for `WORLD.run_tag` in the pipeline's, as in §9.3.

**Kills on both sides of a charge: `F0-aimed`.** At every scale `attack kills` makes one run of explicit plans over the stream of F0. Its first fee is charged by the TICK of 25 January 00:00, in interval 25, and its repeat fee by that of 25 February 00:00, in interval 56. Four lives are killed, in this order:

| Kill | Survivor | What the next life must do |
|---|---|---|
| right after the commit of epoch 24 | 24 | charge the first fee |
| when the handler returns from the TICK of 25 January 00:00 | 24 | charge it again: the charge was in memory only |
| right after the commit of epoch 25 | 25 | not charge it a second time |
| when the handler returns from the TICK of 25 February 00:00 | 55 | decide the repeat amount from the image, which has the earlier fee on statement 1 |

The stream is one of the streams of `attack kills`, so the run of explicit plans of §5.5 is made over it as well. The report counts the kills over it on lines of their own, marked `rules version 3:`, and not among those of version 2. The checks of §5.5 apply. In addition the sinks and the last barrier of the killed run are compared with the oracle, and its last LEDGER slot 3 must hold `cycle_late_fee` 4,100 and `posted_balance` 611,200. A handler that remembers in its own memory that it has charged an account passes every uninterrupted run. It fails here, and is a mutant of §11.2.

**The checks are attacked too.** Each assertion of this section, and each that a version-3 stream brings to another suite, is given a subject with a defect and has to fail:

| Assertion | Defective subject |
|---|---|
| The stated values of a fee case, for the pipeline and for the oracle | each stated value in turn, changed by one in the values read |
| Equal slots | an image of F0 with another `cycle_late_fee` |
| The stated year-to-date totals | a printed line with a total one cent higher |
| V24 and V25 | the images below; for the suite `invariants`, an image of `fees` with one fee changed |
| The fees of `calendar-fees` | one fee changed by a cent, and a fee on an account that pays on time |
| Equality of versions 2 and 3 | P0 at version 3 with the default amounts |
| `F0-aimed` | the mutant that remembers; a last LEDGER slot with only `cycle_late_fee` wrong, and one with only `posted_balance` wrong, which is what that mutant leaves; a killed run with another egress |
| No invariant violated in a fee case | an image of F0 with a fee one cent higher |
| The stated values of a case of overtaken payments | each stated value in turn, changed by one in the values read; `payments_owed` with each of its five bits turned over |
| The lines with the possible late fee | a printed line that names the lesser of the two amounts, and one without the words `late fee up to` |
| V22 on `payments_owed` | an image of `hostile-fees` with one of the five bits turned over, for each of the five; one in which a payment taken out of turn is missing from the balance and its bit is still set |
| `matrix` and `determinism` over `fees` | an output of `fees` with one `late_fee` changed |

A single changed field violates several invariants at once and says little about V24 and V25. So a test also writes into images what a wrong program would have left, with every sum right: `cycle_late_fee` of the account is replaced, and `posted_balance` and `open_to_buy` move by the difference. Each image is judged without an earlier one. The days are those of 2028. The checker must report V25 and nothing else:

| Image | Right | Planted | The wrong rule behind it |
|---|---|---|---|
| F4, 25 January | 2,500 | 3,000 | no cap |
| F2, 25 July | 4,100 | 3,000 | a look back over five cycles |
| F3, 25 August | 3,000 | 4,100 | a look back over seven |
| F2, 25 August | 4,100 | 3,000 | only a fee at the first amount counts |
| F14, 25 February | 0 | 4,100 | a mark counts as a fee |
| F15, 25 February | 4,100 | 3,000 | a capped fee does not count |
| F16, account 1, 25 February | 3,000 | 4,100 | the look back reaches the account before |

For V24 the test takes the image of F2 at the barrier of 2 September and gives S8 a `late_fee` of 3,000 in place of 4,100, a `new_balance` of 560,100 and a `minimum_due` of 8,601, and moves `posted_balance` and `open_to_buy` to match. The checker must report V24 and nothing else.

### 9.5 Expiry

**Expiry cases.** The worked examples L1 to L32 and X1 of `../rules/approval-life-examples.md` are cases of `attack oracle`, at every scale. Each example is one stream, so the suite has **33 expiry streams**, and it fails when it ran another number (`NC-GYM-CARD-PROOF-1207`). L21 runs at rules version 3, all others at version 4. X2 has no stream: its rows are given to `RunConstants::new` of the pipeline and to `Model::new` of the oracle, and each has to accept and to refuse what the row says (`NC-GYM-CARD-PROOF-1212`).

- **Streams.** The attack writes each stream itself, as for the fee cases of §9.4, with a manifest of kind `edited` that states the example's `hold_days` and an `uncleared_permille` of 0. L9, L10, L23 and L30 have fewer CHECKPOINTs than days, and L31 has one at noon in the place of one at midnight, so `run` takes its expected counts from the oracle (§2.2).
- **Pipeline and oracle.** `card-year run` and the oracle must agree on both sinks and, at every barrier, on every slot (`NC-GYM-CARD-PROOF-1208`). No invariant may be violated at any barrier (`NC-GYM-CARD-PROOF-1204`).
- **The stated values.** The pipeline (`NC-GYM-CARD-PROOF-1209`) and the oracle (`NC-GYM-CARD-PROOF-1210`) are each held by themselves to every slot value that the example states and that stands in an image at a barrier of its stream. Which barrier a value belongs to is decided as in §9.4, and the attack holds the values as constants, taken from neither program. A value that only stands between two barriers, such as the hold of L25 at 8 January 10:00, is held by the unit tests of settlement (`../engine/engine-design.md` §4). L31 is the one stream that tells the second of the step from the end of the closed day, so its values are asked for by a line of their own (`NC-GYM-CARD-PROOF-1236`).
- **Restarts.** Each stream is also stopped by `card-year life --stop-at-epoch` after the commit of its fifth epoch, L30 after that of its second, and finished by `card-year run`. Sinks, digest and the tables at every later barrier must be those of the uninterrupted run (`NC-GYM-CARD-PROOF-1213`). For L26 this is the stop that the example describes. The process that ends the hold has then seen neither the request nor the step that confirmed it.

**Versions 3 and 4.** As long as nothing expires, the two versions give one table (`NC-GYM-CARD-RULES-LIFE-006`). The suite runs the records of L1 and those of fee case F0 (§9.4) at version 3 and at version 4 with a term of 3,660 days. Pipeline and oracle each have to give equal tables and sinks, but for `WORLD.run_tag` in the pipeline's (`NC-GYM-CARD-PROOF-1214`). `compare` gives the model the term that the manifest states (`NC-GYM-CARD-PROOF-1234`).

**Kills around an expiry: `L26-aimed`.** At every scale `attack kills` makes one run of explicit plans over the stream of L26 (`NC-GYM-CARD-PROOF-1223`). The TICK of the `n`-th of January at 00:00 stands in interval `n`. The first hold is confirmed on 1 January and ends with the TICK of 9 January, the second is confirmed on 5 January and ends with that of 13 January. Four lives are killed, in this order:

| Kill | Survivor | What the next life must do |
|---|---|---|
| right after the commit of epoch 5 | 5 | end the first hold, of which it sees no record |
| when the handler returns from the TICK of 9 January 00:00 | 8 | end it again: the expiry was in memory only |
| right after the commit of epoch 9 | 9 | not release the first hold a second time |
| when the handler returns from the TICK of 13 January 00:00 | 12 | end the second hold, of which it sees no record |

The stream is one of the streams of `attack kills`, so the run of explicit plans of §5.5 is made over it as well. The report counts the kills over version-4 streams on lines of their own, marked `rules version 4:` (`NC-GYM-CARD-PROOF-1225`). The checks of §5.5 apply. In addition the sinks and the last barrier of the killed run are compared with the oracle (`NC-GYM-CARD-PROOF-1235`), and its last table must hold slot 7 as `EXPIRED` with `settled_s` 777,600, slot 8 as `EXPIRED` with 1,123,200, and `confirmed_holds` 0 in LEDGER slot 3 (`NC-GYM-CARD-PROOF-1224`). A handler that lists the ends of terms in its own memory as it confirms passes every uninterrupted run and fails here. It is a mutant of §11.2.

**The checks are attacked too.** Each is given a subject with a defect and has to fail:

| Assertion | Defective subject |
|---|---|
| The stated values of an expiry case, for the pipeline and for the oracle | each stated value in turn, changed by one in the values read (`NC-GYM-CARD-PROOF-1211`) |
| Equality of versions 3 and 4 | the records of L1 at version 4 with a term of 7 days (`NC-GYM-CARD-PROOF-1215`) |
| `L26-aimed` | the mutant that remembers; a last table in which slot 7 is still `OPEN`, one with slot 8 `EXPIRED` and `confirmed_holds` 20,000, and a killed run with another egress (`NC-GYM-CARD-PROOF-1226`) |
| V26 to V30 | the images below (`NC-GYM-CARD-PROOF-1202`) |
| `matrix` and `determinism` over `expiry` | an output of `expiry` in which one approval that is `EXPIRED` has another `settled_s` (`NC-GYM-CARD-PROOF-1230`) |

For V26 to V30 a test writes into images what a wrong program would have left, with every sum right: where a hold is planted or taken away, `confirmed_holds` and `open_to_buy` of the account move with it. "Before" names the image given as the earlier one. The images are judged outside a run directory, so V17, which reads the egress file and would notice the fourth row as well, is not evaluated. The checker must report the invariant of the row and nothing else:

| Image | Before | Right | Planted | Reported | The wrong rule behind it |
|---|---|---|---|---|---|
| L1, 9 January | — | `EXPIRED`, `hold` 0, `settled_s` 777,600 | `OPEN`, `hold` 30,000, `settled_s` 122,400 | V26 | nothing expires |
| L5, 10 January | — | `flags` 4 | `flags` 0 | V27 | a late clearing without its mark |
| L1, 9 January | — | `flags` 0 | `flags` 4 | V27 | the mark is set at the expiry |
| L1, 9 January | — | `response` 1 | `response` 2 | V28 | a declined request expires |
| L1, 9 January | — | `legs` 1 | `legs` 0 | V28 | a decision without its record leg expires |
| L5, 10 January | — | `flags` 4 | `flags` 5 | V28 | a late clearing counts as one without an approval |
| L1, 8 January | 7 January | `OPEN`, `hold` 30,000, `settled_s` 122,400 | `EXPIRED`, `hold` 0, `settled_s` 691,200 | V29 | the term is a day short |
| L1, 6 January | 5 January | `settled_s` 122,400 | `settled_s` 518,400 | V30 | each day starts the term again |

### 9.6 Request limits

**Limit cases.** The worked examples of `../rules/mid-year-rule-examples.md` are cases of `attack oracle`, at every scale. K1 to K33 are one stream each. Of the examples about a change, Y1, Y5, Y6, Y7, Y8, Y9, Y12, Y13 and Y16 have records of their own and are one stream each. So the suite has **42 limit streams**, and it fails when it ran another number (`NC-GYM-CARD-PROOF-1281`). K29 runs at rules version 4, all others at version 5.

- **Streams.** The attack writes each stream itself, as for the expiry cases of §9.5, with a manifest of kind `edited` that states the example's `hold_days`, an `uncleared_permille` of 0 and the default settings of the world leaf for the limits. Y5 and Y16 have a CHECKPOINT inside a window, and K24 has fewer CHECKPOINTs than days.
- **Pipeline and oracle.** `card-year run` and the oracle must agree on both sinks and, at every barrier, on every slot (`NC-GYM-CARD-PROOF-1282`). No invariant may be violated at any barrier (`NC-GYM-CARD-PROOF-1283`).
- **The stated values.** The pipeline (`NC-GYM-CARD-PROOF-1284`) and the oracle (`NC-GYM-CARD-PROOF-1285`) are each held by themselves to every slot value that the example states and that stands in an image at a barrier of its stream, and to its numbers of egress records and dead letters. Which barrier a value belongs to is decided as in §9.4. Every value of a table row that stands between two barriers is held by the unit tests of the operators and of settlement.
- **Digests.** For Y1 and Y16 the examples give the SHA-256 of tables. They rest on `RUN_TAG` 77, so the oracle is held to them by a model with that tag (`NC-GYM-CARD-PROOF-1286`). The pipeline, whose tag comes from the manifest, is held to the same tables with `WORLD.run_tag` set to 77 in the bytes read.

**`card.limit` writes AUTH and nothing else.** The oracle would find a write to another slot as a difference, but only where the slot is not written back later. So a test looks at each step: it hands every record of the 42 streams and of `hostile-limits` to the operator alone, over the table the oracle has before that record, and requires that no slot but the AUTH slot the record addresses has another byte afterwards, and in that slot only the bytes 40 to 45 (`NC-GYM-CARD-PROOF-1287`). An operator that also notes the count in the LEDGER slot of the account, where version 5 reserves nothing for it, must fail it (`NC-GYM-CARD-PROOF-1288`).

**Versions 4 and 5.** As long as no `LIMIT_SET` is accepted, the two versions give one table (`NC-GYM-CARD-RULES-LIMIT-002`). The suite runs the records of `expiry` and those of the expiry case L1 at version 4 and at version 5. Pipeline and oracle each have to give equal tables and sinks, but for `WORLD.run_tag` in the pipeline's (`NC-GYM-CARD-PROOF-1289`). The check is shown able to fail with the records of K1 (`NC-GYM-CARD-PROOF-1290`).

**Kills around a count: `Y1-aimed`.** At every scale `attack kills` makes one run of explicit plans over the stream of Y1 (`NC-GYM-CARD-PROOF-1291`). The `LIMIT_SET` stands on 7 February, in interval 39, the two requests that use it up on 8 February, in interval 40, the refused one on 9 February, in interval 41, and the cycle closes with the TICK of 11 February 00:00, in interval 42. Four lives are killed, in this order:

| Kill | Survivor | What the next life must do |
|---|---|---|
| when the handler returns from the TICK of 8 February 11:00 | 39 | count the requests 3 and 4 again, from 0: the count was in memory only |
| right after the commit of epoch 40 | 40 | refuse request 5 by a count of which it sees no record |
| when the handler returns from the TICK of 11 February 00:00 | 41 | set the count back to 0 again: the reset was in memory only |
| right after the commit of epoch 42 | 42 | approve request 6 |

The stream is one of the streams of `attack kills`, so the run of explicit plans of §5.5 is made over it as well. The kills over version-5 streams are counted on lines of their own, marked `rules version 5:` (`NC-GYM-CARD-PROOF-1292`). The checks of §5.5 apply. In addition the sinks and the last barrier of the killed run are compared with the oracle, and its last AUTH slot 1 must hold `request_limit` 2, `cycle_requests` 1 and `limit_next` 7 (`NC-GYM-CARD-PROOF-1293`). An operator that keeps the count in its own memory passes every uninterrupted run and fails here. It is a mutant of §11.2.

**The checks are attacked too.** Each is given a subject with a defect and has to fail:

| Assertion | Defective subject |
|---|---|
| The stated values of a limit case, for the pipeline and for the oracle | each stated value in turn, changed by one in the values read (`NC-GYM-CARD-PROOF-1294`) |
| Equality of versions 4 and 5 | the records of K1 (`NC-GYM-CARD-PROOF-1290`) |
| `Y1-aimed` | the mutant that remembers; a last table with `cycle_requests` 2, one with `limit_next` 6, and a killed run with another egress (`NC-GYM-CARD-PROOF-1295`) |
| VL1 to VL5 and V13 | the images below (`NC-GYM-CARD-PROOF-1296`) |
| `matrix` and `determinism` over `limits` | an output of `limits` in which one AUTH slot has another `cycle_requests` (`NC-GYM-CARD-PROOF-1297`) |

In each image below one field is another one than the example states, and every other byte is right. "Before" names the image given as the earlier one. Only the fifth is judged with its ingress. The checker must report the invariant of the row and nothing else:

| Image | Before | AUTH slot 1 | Right | Planted | Reported | The wrong rule behind it |
|---|---|---|---|---|---|---|
| K2, 13 January | — | `limit_next` | 0 | 1 | VL1 | an account without a limit is counted |
| Y1, epoch 40 | — | `cycle_requests` | 2 | 3 | VL2 | one request more than the limit is within it |
| Y1, epoch 41 | — | `limit_next` | 6 | 5 | VL3 | a refused request is not noted |
| Y1, epoch 41 | epoch 40 | `cycle_requests` | 2 | 1 | VL4 | the count falls within a cycle |
| Y1, epoch 40, with its ingress | epoch 39 | `cycle_requests` | 2 | 1 | VL5 | a request is not counted |
| Y1, epoch 40 | — | reserved byte 46 | 0 | 1 | V13 | a third counter |
| Y1, epoch 38, committed with version 4 | — | `cycle_requests` | 0 | 1 | V13 | the version before writes the bytes that the new rule claims |

### 9.7 A year that changes its rules (`attack change`)

`../rules/mid-year-rule-design.md` §9 states the claim, §10 the comparison that supports it, and `../rules/mid-year-rule-specs.md` the lines a comparison has to meet. This suite is the program that makes the comparison and reports its result. It is part of `attack all`.

**The runs.** Every life is a process of its own, started from the file of the running `card-year` (`NC-GYM-CARD-PROOF-1298`), as `card-year life` with `--unchecked-change` and `--life-record`, and for a part that ends at a barrier with `--stop-at-epoch` (`NC-GYM-CARD-PROOF-1299`). The suite makes for each stream the runs T0 to T3 and N1 to N5 of the rules leaf:

| Run | Over Y1 | Over `Z` (Y16) | Over `limits` |
|---|---|---|---|
| T0 | one life | one life | one life |
| T1: a change at each of | epochs 1 to 38 | epochs 1 to 53 | the first offered epoch, the earliest one in July at which the cases of `SWITCH-048` stand, and the last offered one; at `long` every offered epoch |
| T2: a change at the last offered epoch, with one kill for each run | in the first part while it reads; in the commit of that epoch; in its restore by the second part; right after the commit of epoch 40 | the same three; right after the commit of epoch 54 | the same three; right after the commit of the first epoch at which an account has a count above 0 |
| T3 | version 4 to epoch 10, 5 to 20, 4 to 30, 5 to 35, 4 to 38, then 5 | version 4 to epoch 3, 5 to 6, 4 to 53, then 5 | version 4 to the third offered epoch, 5 to the sixth, 4 to the last, then 5 |
| N1 | version 4 throughout | the same | the same |
| N2 | the fourth run of T2, with every count set to 0 in the image resumed from | the same | the same |
| N3 | a change at the last offered epoch, with an image of zero slots in place of the committed one | the same | the same |
| N4 | version 4 to epoch 39, then 5 | version 4 to epoch 54, then 5 | version 4 to the first epoch after the first `LIMIT_SET`, then 5 |
| N5 | version 5 to epoch 40, then 4 | version 5 to epoch 54, then 4 | version 5 to the epoch of the fourth run of T2, then 4 |

`Y1` and `Z` run at every scale (`NC-GYM-CARD-PROOF-1300`), `limits` from `release` on (`NC-GYM-CARD-PROOF-1301`) and at `long` with a change at every offered barrier (`NC-GYM-CARD-PROOF-1302`). Over a well-formed year alone the comparison is incomplete: it has no barrier inside a window and no payment owed (`../rules/mid-year-rule-design.md` §10.4). `Z` brings both. Images for N2 and N3 are written by the suite between two lives, with a valid header, and the life that restores one cannot tell.

**The chain of a first part.** What a life applied is attested by its own record and by no byte of the table. The record says what the assembled pipeline was built from, not what was asked for. Beside it a test looks at the pipeline from outside: for the manifest of `limits` it assembles with `apply_version` 4 and with none. The first has to accept the partition `1,1,1` and to refuse `1,1,1,1`, the second the reverse, and with one operator in each stage the first has to run on three operator threads and the second on four (`NC-GYM-CARD-PROOF-1303`). So a life of the version before has three operators and no `card.limit`. The test shows this for the assembly that the lives use. It does not observe the lives of a comparison.

**The life record.** With `--life-record FILE` a life writes text lines `name = value` as it goes, and the suite adds what only the starter of a process can know (`NC-GYM-CARD-PROOF-1304`):

| Written by | Lines | Taken from |
|---|---|---|
| the suite, before the start | `executable`, `arguments` | the SHA-256 of the file it starts, computed by itself; the argument list |
| the life | `rules` | `R` of the constants that `assemble` gave to the operators and to settlement (`../engine/engine-design.md` §5.7), never the flag |
| the life, when its restore ends | `restored`, `table` | the epoch and the position from the engine; the SHA-256 of the slot region it begins with |
| the life, as it reads | `first`, `phase`, `reached` | the first position pulled; `reading`, `commit <epoch>` or `restore <epoch>` at each change of phase; the position reached, at each barrier and directly before a planned kill |
| the life, at an orderly end | `stopped` or `ended`, `records` | the barrier it was given, or the end of the stream; the number of records read |
| the suite, after the process | `signal`, `exit`, `record_sha256` | the status of the process; the SHA-256 of what the life wrote |

A file that has another SHA-256 when the comparison is judged was changed after the life ended.

**The exit code of a life.** `start` holds an ordinary run to the numbers of egress records and dead letters of the whole stream at the manifest's version (§2.2). N1 to N5 have to miss them. A life that writes a life record is therefore given no expected values, with a stop or without one (`NC-GYM-CARD-PROOF-1316`); the flag is internal and every life of the suite has it. The other end checks stay: the epochs committed, the sinks against the savepoint, the lines of `epochs.tsv`. N1 to N5 pass these, so every life that was not killed has to exit 0, and another code makes the comparison failed (`NC-GYM-CARD-PROOF-1317`). Nothing is lost by it. T0 is compared with the oracle byte for byte and every other run with T0, and that is where a run N1 to N5 has to differ.

**The result.** The suite judges the comparison by the lines of the rules leaf and reports one of three words (`NC-GYM-CARD-PROOF-1305`): *failed* ends the command with exit code 1, *incomplete*, with the number of each line that is not met, with 2, and *passed* with 0 (`NC-GYM-CARD-PROOF-1306`). It prints each stream with its parameters, each `E`, each run with its lives and digests, and the sentences that `SWITCH-049` and `SWITCH-050` ask for: that no change was tried after the first record of kind 6, that the version of a first part is attested by the program and stands in no byte of the table, and whether the claim is shown for a year (`NC-GYM-CARD-PROOF-1307`). At `fast` it is not, and the text says so. The images of every changed run are also judged by the invariants, each by the version of the life that committed it (`NC-GYM-CARD-PROOF-1308`).

**What the suite cannot see.** Two forgeries pass it. Evidence that is written by hand to fit, with the claim that the lives were started, meets every line. So does an executable that applies version 5 where the bytes cannot tell and records 4. The first is met only by a second party that repeats the runs from the digests of the report, the second only by reading the source. A pass therefore reads: if the records are what the lives left, and the program does not lie about its version, the claim holds for these streams, barriers and kills (`../rules/mid-year-rule-design.md` §10.5).

**The judge is attacked too.** Each row of the example Y17 changes one thing in a complete comparison over `Z` and states the result and the line. A test makes each and requires both (`NC-GYM-CARD-PROOF-1309`). The two forgeries are among the cases and have to pass: a judge that starts to fail them makes the text above wrong (`NC-GYM-CARD-PROOF-1310`). The refusals of the example Y15 are cases as well, asked of `card-year run` and of `card-year life`, with every file of the run compared before and after (`NC-GYM-CARD-PROOF-1311`).

### 9.8 The network answers for a late issuer

**Stand-in cases.** The worked examples of `../rules/stand-in-examples.md` are cases of `attack oracle`, at every scale. S44, S45 and S66 are about parameters, bytes and a manifest and belong to unit tests. The other **69** are one stream each, S43 at rules version 5 and all others at version 6, and the suite fails when it ran another number (`NC-GYM-CARD-PROOF-1356`).

- **Streams.** The attack writes each stream itself, as for the limit cases of §9.6, with a manifest of kind `edited` that states the example's four stand-in parameters. It puts a CHECKPOINT after each TICK, at each row of state and after the last record, beside those the example lists and never two in a row, and numbers them in stream order. A barrier changes no slot, so the values of the examples stay as they are. With one at each row of state, every value stands in an image, those in the middle of a window as well.
- **Pipeline and oracle** must agree on both sinks and, at every barrier, on every slot (`NC-GYM-CARD-PROOF-1357`). No invariant may be violated at any barrier (`NC-GYM-CARD-PROOF-1358`).
- **The stated values.** The pipeline (`NC-GYM-CARD-PROOF-1359`) and the oracle (`NC-GYM-CARD-PROOF-1360`) are each held by themselves to every slot value that the example states, and to its numbers of egress records and dead letters.

**`card.network` writes AUTH bytes 32 to 38, its LEDGER bytes, and nothing else.** Its mask covers the bytes 32 to 39 of every slot, so the engine's check of ownership does not see a write to an APPROVAL slot. A test hands every record of the stand-in cases and of `hostile-standin` to the operator alone and compares the whole table (`NC-GYM-CARD-PROOF-1364`). An operator that also counts on the APPROVAL slot must fail it (`NC-GYM-CARD-PROOF-1365`).

**Versions 5 and 6.** Without a late request and without an advice the two versions give one table, but for `network_next` (`NC-GYM-CARD-RULES-STANDIN-009`). The suite runs the records of `limits` and those of the limit case K1 at both (`NC-GYM-CARD-PROOF-1362`). The check is shown able to fail with the records of S02 (`NC-GYM-CARD-PROOF-1363`).

**Kills between approval and advice.** At every scale `attack kills` makes a run of explicit plans over the stream of S41 (`NC-GYM-CARD-PROOF-1367`). The CHECKPOINT that the example lists stands at 10:40, inside a day and inside a window. Its image has `standin_sum` 40,000 and `standin_count` 2, one approval that waits for its advice, and one whose decision is still in the log. Three lives are killed, in this order:

| Kill | What the next life must do |
|---|---|
| right after the commit at 10:40 | decline request 2 for a sum of which it sees no record, drop the repeat of request 1, and place the hold of request 0 when its advice comes |
| when the handler returns from the TICK of 11:00 | do the same again: hold and declines were in memory only |
| right after the commit that follows that TICK | keep the hold, and leave approval 1 waiting |

A second run over the stream of S64 is killed right after the commit of its listed CHECKPOINT, whose image also has a request limit in use and a payment that is owed (`NC-GYM-CARD-PROOF-1368`). In both, the sinks and every barrier must equal the oracle's, and the image the second life began with must have a counter above 0 and a waiting approval, or the kill has shown nothing (`NC-GYM-CARD-PROOF-1369`). The kills over version-6 streams are counted on lines of their own, marked `rules version 6:`, with the number of lives resumed from such images (`NC-GYM-CARD-PROOF-1340`).

**The checks are attacked too.**

| Assertion | Defective subject |
|---|---|
| The stated values of a stand-in case, for the pipeline and for the oracle | each stated value in turn, changed by one in the values read (`NC-GYM-CARD-PROOF-1361`) |
| Equality of versions 5 and 6 | the records of S02 (`NC-GYM-CARD-PROOF-1363`) |
| The aimed kills | a table without the sum, one without the hold, another egress, and a second life that began with counters of 0 (`NC-GYM-CARD-PROOF-1370`) |
| VS1 to VS4, VS6, V13 and the flags of a well-formed stream | the images below (`NC-GYM-CARD-PROOF-1366`) |
| `matrix` and `determinism` over `standin` | an output in which one AUTH slot has another `network_next` (`NC-GYM-CARD-PROOF-1371`) |

In each image below one field is another one than the example states, and every other byte is right. The image is that of S41 at 10:40, and the slot is AUTH slot 1. The checker must report the invariant of the row and nothing else:

| Field | Right | Planted | Judged with ingress and egress | Reported | The wrong rule behind it |
|---|---|---|---|---|---|
| `network_next` | 2 | 3 | no | VS1 | a number is counted twice |
| `standin_count` | 2 | 1 | no | VS2 | an approval raises the sum and not the number |
| `standin_sum` | 40,000 | 40,001 | no | VS2 | an amount is not the request's |
| `standin_sum` | 40,000 | 39,999 | yes | VS6 | the same, on the side the limits allow |
| `standin_count` | 2 | 3 | yes | VS6 | a repeat is counted |
| reserved byte 39 | 0 | 1 | no | V13 | a third counter |

The images of the second table are that of the last barrier of `standin` with other values, so the stream is well formed and the barrier is clean. VS3 needs two fields, because VS2 reports a counter that is alone. Without the egress file VS6, which would find the same, is skipped:

| Field | Right | Planted | Judged with | Reported | The wrong rule behind it |
|---|---|---|---|---|---|
| `standin_sum` and `standin_count` of AUTH slot 1 | 0 and 0 | 1 and 1 | the ingress | VS3 | the step at midnight forgets an account |
| `request_amount` of APPROVAL slot 997, which waits for its advice | 2,285 | 15,001 | the ingress and the egress file | VS4 | the network approves above its limit |
| `flags` of APPROVAL slot 83, `CLEARED` with `response` 1 | 0 | 1 | the ingress and the egress file | `approval_flags` | a clearing of an approval by the issuer is posted without its hold |

### 9.9 A year with two manifests

`../rules/year-change-design.md` states the outcome of a changed year, and §8 there how it is judged. The suite `change` makes these comparisons as well. They have a result of their own beside that of §9.7, by the same three words, judged by `SWITCH-083` to `SWITCH-092` (`NC-GYM-CARD-PROOF-1420`).

**The worked examples.** J01 to J26 and J31 to J33 of `../rules/year-change-examples.md` are one stream each, and the suite fails when it ran another number than **29** (`NC-GYM-CARD-PROOF-1415`).

- The pipeline and the oracle must agree on both sinks and on every slot at every barrier, and each by itself is held to the values that the example states and that stand in an image (`NC-GYM-CARD-PROOF-1416`, `NC-GYM-CARD-PROOF-1417`). Each stream has a CHECKPOINT of the suite's own after each TICK, at each row of state and at the end, as the stand-in cases have, but none in the unlevelled stretch, where it would take the offer away. The CHECKPOINTs are numbered anew in stream order, and `E` is the new number of the one that the example names. For five examples no command makes the second directory: J06, J07, J08 and J33 change from 5 to 6 inside a window, and in J13 no TICK follows `E`. The suite asks for the refusal, and runs them through `assemble` over the images that the first part left, without `start` (`NC-GYM-CARD-PROOF-1418`).
- Every stream that is offered is run with a stop at every barrier too, each life another process (`NC-GYM-CARD-PROOF-1419`).

**The runs over the three changed years** (`NC-GYM-CARD-PROOF-1421`):

| Run | Is | Compared with |
|---|---|---|
| A | the first run, under its own manifest, to `E` | the oracle of the older version, nothing masked |
| B | the second directory, made by the functions of §2.4 and run to the end without a kill | the oracle with both versions, nothing masked; the bytes up to `E` with run A |
| C | the same with kills: in the first part while it reads; in the commit of `E`; in the restore of `E` by the second part; between `E` and the first TICK after it; in the commit of the first barrier after `E` | run B, every byte |
| W | the whole year at the newer version under an ordinary manifest over the same stream | run B, where `SWITCH-068` or `SWITCH-069` compares them, with what these lines mask |
| P1 | a program that applies the newer version from the first record and writes the first part's tag up to `E` | run A at `E`: it has to differ in a stream with a witness |
| P2 | the program of run C, which comes back from every restart with `network_next` 0 on every account | run B at each barrier: it has to differ at one |

P1 and P2 are the suite's own, built from `assemble` with a wrapper around storage and handler. A P1 or P2 that is not found makes the result *failed* (`NC-GYM-CARD-PROOF-1422`, `NC-GYM-CARD-PROOF-1423`). For P2 that asks for more than a kill: in a well-formed year requests and TICKs follow the barrier of the restart. An account's next request makes its number right again, and no TICK does but the first after `E`. So the loss shows at the next barrier on every account that was silent until then, when the restart was at a barrier after that TICK.

**The witness.** The report has a line for each stream: the pair, `E`, and whether the table at `E` differs from one of the newer version, or the outputs up to it do (`NC-GYM-CARD-PROOF-1424`). For 5 to 6 `changed-standin` has it on all 16 accounts. For 4 to 5 `changed-limits` has none, and J25 has: a `LIMIT_SET` in the first part that version 4 rejects.

**The two directories under attack.** Each row of J29 is a case: the directory is altered as the row says, `card-year run` has to end with the code of the row, and every file has to be the one that was there (`NC-GYM-CARD-PROOF-1425`). Each row of J30 is a case for `succeed` (`NC-GYM-CARD-PROOF-1426`). And `succeed` over the first run of `changed-standin` is killed at each of its calls that write, sync or rename, by a storage that ends the process there: the second directory then has no `ingress.manifest`, or it is complete, `run` refuses the first kind, and the command given again makes the bytes of one that was never killed (`NC-GYM-CARD-PROOF-1427`).

**What the comparison sees that it could not before.** A changed run (§9.7) is held against a run of the newer version, so the older version is only as real as the record of a life. Here the first part is held against its own manifest. For 5 to 6 the older version is in the bytes of every generated year with an accepted `AUTH_DECIDE` before `E`. And a savepoint says which part it belongs to, so a mixture of the two is refused and not compared.

**What it does not see** is in `../rules/year-change-design.md` §10. The report says it in the words that `SWITCH-088` asks for (`NC-GYM-CARD-PROOF-1428`).

## 10. Engine attacks that need no payment rule (`attack engine`)

Each attack runs twice. **Raw** calls `assemble` alone, without the engine leaf's start checks and without this leaf's guard, and records what the engine does. **Guarded** is `card-year run`, which goes through `start`. A raw run that has to be a process of its own is `card-year life --raw`. The raw expectation is asserted too, so a later engine fix turns the test red and the entry in `BREAKS.md` is revisited.

An altered stream here is an edit whose manifest the world leaf writes with the kind `edited` and the base's counts (`../world/world-design.md` §8.4). The manifest then still promises what the base held, and its length and hash are the file's, so the attack reaches the check it is meant for instead of being stopped at the hash. Many checks exit with 65; each guarded refusal is therefore required by its code name as well.

| Id | Attack | Raw engine | Guarded: required outcome |
|---|---|---|---|
| N1 | **Wrong stream.** Resume over a stream that differs only in amounts, before and after the cursor, with CRCs resealed: the CHECKPOINTs are of the same epochs at the same positions | Success, with what the oracle predicts for the first stream up to the cursor continued by the second. That is neither stream's own output, since the second meets the balances of the first | `CARD-E-IMAGE-FOREIGN`, exit 65; only the run tag differs |
| N2 | **Altered sinks.** In the committed part of egress, and of the DLQ, between lives: (a) flip a bit; (b) replace all of it by zeros | Success; the damage stays | **Exit 0: not protected at resume.** The digest differs from the reference, and `compare` names the record |
| N3 | **Forged epoch.** Raise the `sequence_id` of a CHECKPOINT to 2^63, once in the middle of the stream and once at its last CHECKPOINT: (a) CRC left stale; (b) CRC resealed; (c) CRC flag cleared | (a) dead-letters it with reason 4 and commits the later ones; (b), (c) commit it, then dead-letter every later CHECKPOINT with reason 9, and a restart commits nothing more either. All return success with the right outputs | Exit 1. (a) In the middle, only the barrier list, shorter than the manifest's count, shows it; at the end, the newest image's offset does too. (b), (c) The expected last epoch in both places, and the newest image's offset in the middle only |
| N4 | **Lost images.** Delete both images after a commit: (a) with the whole ingress; (b) with the ingress before the cursor removed as well | (a) starts afresh, cuts both sinks to zero, and replays to the right output; (b) returns success with the committed records gone and wrong state | `CARD-E-IMAGES-LOST`, exit 65; sinks unchanged |
| N5 | Delete one of two valid images, the older or the newer | Resumes from the other, to the same outputs | The same digest, and the `start` line names the image that remained |
| N6 | Resume a savepoint over a stream generated with another `N` | `NC-E-SAVEPOINT-CONFIG`, exit 78 | `CARD-E-IMAGE-FOREIGN`, exit 65 |
| N7 | Cut the committed part of egress, and of the DLQ, short | `NC-E-SINK-SHORT`, exit 65, both sinks unchanged | The same |
| N8 | **Uncovered end.** (a) Remove the final CHECKPOINT; (b) cut the ingress inside its last record | (a) returns success with egress ahead of the export; (b) `NC-E-INPUT-TRUNCATED`, after the complete records reached the sinks | `CARD-E-STREAM-END`, exit 65 |
| N9 | **Cleared CRC.** Clear `CRC_PRESENT` and the CRC, and change (a) the amount of an authorization leg, (b) the timestamp of a TICK to before the previous one | (a) passes the host and is refused by `card.edge` with reason 11; (b) accepted, and ignored by settlement | Exit 0 with the outputs of the raw run, on which the oracle agrees in every byte |
| N10 | **END_OF_STREAM in the middle**, inserted directly after a CHECKPOINT | Success; `records_in` ends at the inserted record and the rest is never processed, on a restart either | Exit 1, end check `RecordsRead` |
| N11 | **Two processes on one directory.** (a) An overlap built from pause points; (b) both started at once. Each with two `card-year run`, which meet at `command.lock`, and with two bare lives, which meet at `lock` | (a) every process that ends exits 0, and egress keeps its length with some records twice and others missing, also after a third run; (b) counted, not asserted | (a) the second exits 75 and changes no file, the first finishes with the reference digest; (b) one exits 0 and one 75, no process ends otherwise, and the output is right in every round |
| N12 | **Untagged image.** The first CHECKPOINT is moved to directly before the first TICK, which keeps the number and the epochs of all CHECKPOINTs. Resume after a kill that follows its commit | Resumes from it | `CARD-E-IMAGE-UNTAGGED`, exit 65, with the message naming `--fresh`; `run --fresh` then exits 0 with the outputs the oracle predicts |
| N13 | **Image of epoch 0.** Only one image is left. Its `epoch_id` is set to 0 and the header CRC recomputed, with the state untouched: (a) nothing else; (b) the ingress offset is moved to directly after the next approved `AUTH_DECIDE` | The engine tests the barrier record only for an epoch above 0. (a) resumes, to the reference's outputs; (b) resumes there and returns success, and egress lacks that approval | `CARD-E-IMAGE-FOREIGN`, exit 65, every file unchanged (`NC-GYM-CARD-ENGINE-RUN-155`). In (a) the epoch alone gives the image away |

- **N9 and control records.** `card.edge` sees data records only. For control records the protection is the match of ingress and manifest: damage after the manifest was written is refused at the start. A stream that was made with such a record is run as the rules say. A TICK that goes back is ignored and counted in `ticks_ignored`, and a CHECKPOINT is N3(c).
- **N3, N8(a), N8(b), N9 and N10** are streams the rules define and `run` refuses or fails, but for N9. Their raw runs are compared with the oracle as well: slots at every barrier, egress and dead letters. For N8(b) the oracle is given the complete records and the sinks are compared as the ended run left them (§9.2). N8(a) needs an approval after the last remaining CHECKPOINT, which in `short` is anywhere in the last day.
- **N11(a)** replays. Process 1 pauses (`--pause-at`) at the first record after the CHECKPOINT of epoch `a`; the engine pulls that record only when `a` is committed. Process 2 resumes from epoch `a` and is killed after a later epoch is durable, with egress records between the two; without them nothing would be written twice. Process 1 goes on to its end, and a third process runs after it. **N11(b)** depends on timing, and its output says `not replayable`. Whether two processes really met shows in the lock, not in their lifetimes: a round has landed when one of them was refused with 75. Otherwise it is run again, up to ten times the 20 rounds planned for each of the two pairings. Output that is wrong in any round, landed or not, fails the suite, and so does any exit other than 0 or 75, which no lock explains. Rounds of two raw processes are counted whatever their exits, since nothing keeps the two apart; a round in which neither got as far as a `life` line was not made and is an error. In (a) the first of two lives, like the first of two runs, has to finish with exit 0 and the reference digest: one that failed did not hold its lock to the end.
- **A case that ends with an error**, such as a file that cannot be written, is a failed case. The other cases still run, and the command exits 1.

`SIGKILL` of a pipeline with a tick handler on an application profile is what every kill of §5 is, with the `tick` class aimed at the handler itself. The directory entries of the sinks are attacked in the model of §6.4.

Each behaviour of the engine that this table shows to be unsafe on its own (N1 to N4, N9 to N13, the sinks' names of §6.4 and the image without a durable name of §6.6) has an entry in `BREAKS.md` with the class `engine`, its command and its seed, and a request in §16 or in `../engine/engine-design.md` §8. This leaf does not change `crates/`.

## 11. Attacks on the suite itself

### 11.1 Determinism (`attack determinism`)

- The generator run twice with one seed gives the same ingress and manifest; two seeds give different ingress.
- Two runs of one stream in separate processes and directories give the same digest and the same epoch lines apart from the life. These runs have the default topology, one stage. `hostile-short` also runs twice with the partition `1,1,1`, where three threads could order their work differently from process to process.
- One kill schedule run twice gives the same kill list.
- **Source scan.** A test reads every `.rs` file of `nc-gym-card` and `nc-gym-card-oracle` and rejects the identifiers `SystemTime`, `Instant`, `UNIX_EPOCH`, `HashMap`, `HashSet`, `RandomState`, `f32` and `f64`, and floating-point literals. An identifier counts wherever it stands except in a line comment, so also in a string and in a block comment. A floating-point literal and the token `unsafe` count only in code, that is outside comments and strings; an attribute such as `#[unsafe(no_mangle)]` is code. A list in `src/proof/scan.rs` exempts whole files, each with a reason: `src/proof/measure.rs`, which reads the date for the rows of *Attack runs* in `RESULTS.md` (§12.2), from the clock identifiers only; and the scanner's own source file, which has to spell the identifiers, from all. The test first scans a planted sample and requires each identifier, a floating-point literal and an `unsafe` block to be found. It also fails unless it has read the files of both packages it is meant to cover, so that a moved directory cannot leave it scanning nothing, and every file that a `mod` declaration in a file it read names. For a declaration with `#[path = "…"]` that is the path resolved against the directory of the declaring file, `..` included. A second scan rejects `unsafe` in both packages outside three files of `nc-gym-card`: `src/proof/probe.rs`, which holds the foreign calls `kill` (§5.2) and `clock_gettime` (§12.3); `tests/sync-calls.rs`, which defines two functions of the C library (§11.3); and `tests/alloc.rs`, because Rust lets a global allocator be written only as an `unsafe impl` (§11.4).

### 11.2 Mutants (`attack mutants`)

`gym/card-year/mutants/mutants.txt` lists mutants, each with an id, a file, an exact source fragment that occurs once in it, its replacement, and the test expected to fail. The runner copies the workspace sources to a scratch directory under `target/tmp`, requires the unmutated copy to pass, then applies one mutant at a time, builds the copy from nothing, and runs the named test, and the whole fast tier when that test stays green.

- **Killed**: the named test fails, or exceeds its time limit; a hang is listed as such. **Killed elsewhere**: the named test passes and another one fails; the entry's expectation is wrong and has to be corrected. **Survived**: nothing fails. **Broken**: the fragment is missing, occurs more than once, the copy does not compile, or an error or a panic ended the trial. Survived, broken and killed elsewhere all make the suite exit 1, after the remaining mutants have run.
- Each operator, each of §5.6 and §6.1 to §6.6 of `rules-design.md` and each check of §2.2 has at least one mutant: a comparison turned around, a step left out, a constant changed by one, a missing bound.
- The harness has mutants as well: a probe that never kills, a parent that skips the resume check, a comparison that always reports equality, a restart that deletes the savepoint first, a sweep that plans no fault.
- Two mutants aim at a known blind spot. **Settlement with a memory**: the handler keeps `windows_settled` in its own memory and writes it to the slot. The engine does not notice, an uninterrupted run is right, and the kill schedule must catch it. **Swapped decline codes**: `card.issuer` writes `DECLINED_FUNDS` for `DECLINED_NOT_OPEN` and the reverse. The comparison with the oracle must catch it. The invariant checker is run on it as well over a stream that holds both codes, and is expected to miss it (§8); the entry says so, and a checker that starts to report it makes the entry wrong and the suite fail.

The payment rules have these mutants. Each is made in the pipeline, and each names the cheapest test that must fail. Where the invariant checker is run on P6, the test builds the stream of that case itself and holds it to the values §9.3 states:

| Mutant | Caught by |
|---|---|
| A payment is taken at `R = 1`: `card.edge`, where version 1 refuses kind 5, lets it pass | P1 at `R = 1`, whose dead letter is missing |
| `payment_next` is not advanced, so a repeat is credited twice | P10 |
| A payment is taken whatever its number | P11 |
| `payments_window` is not cleared after the credit, so the next step credits it again | P10 |
| `payments_window` is summed in 32 bits | P14 |
| A payment is credited after the cycle close of its step | P6. The invariant checker is run on it as well and is expected to miss it (§8) |
| The credit reaches `cycle_payments` and not `posted_balance` | P9 |
| The due test runs before the credit | P1 |
| The due test counts equality as missed | P1 |
| The minimum is one cent too high | P1 |
| The minimum is one cent too low | P3 |
| The past-due mark is never set | P0 |
| A late payment clears the mark | P2 |
| The mark is not moved to the next statement: neither set on the statement that is cut nor cleared on the ledger | P0 |
| `cycle_payments` is not cleared at the cut | P6 |
| A credit balance is cut off at 0 | P9 |
| The minimum of a negative balance is not 0 | P9 |
| The due day is tested one day late | P0 |
| The minimum has no percentage: 2,500 or the balance | P15 |
| The minimum is not capped at the balance | P17 |
| The check that `domain_id` is a LEDGER slot is left out | the rejected case `domain_id` 5 |
| The check of `account_slot` is left out | the rejected case `account_slot` 2 |
| The check of the number 65,535 is left out | the rejected case with that number |
| The check of the payload's zero bytes is left out | the rejected case of byte 70 |

The late fee has these mutants, made in settlement but for the three of the report. "F" names a fee case of §9.4:

| Mutant | Caught by |
|---|---|
| The look back covers five cycles | F2 |
| The look back covers seven cycles | F3 |
| The look back has no lower bound at statement 0 and reads the account before | F16 |
| The cap is left out | F4 |
| The cap is the part of the minimum still unpaid | F6 |
| The two amounts are exchanged | F0 |
| The repeat amount is decided from the marks and not from the fees | F14 |
| Only a fee equal to the first amount makes a repeat | F2 |
| A capped fee does not count as an earlier fee | F15 |
| The fee is charged after the cycle closes of its step | F12 |
| The fee is added to `cycle_purchases` as well | F0 |
| `cycle_late_fee` is cleared at the end of the step and not at each close | F17 |
| All due tests of a step are made before its closes | F18 |
| The fee is left out of the minimum | F0 |
| A fee is charged at `R = 2` | P0 |
| The repeat amount is decided from what the handler remembers of its own charges | `F0-aimed` of the suite `kills`. F0 without a kill is run on it as well and is expected to pass |
| The report counts a fee in the year of the statement's due day | F19 |
| The report adds up the fees of all years | F11 |
| The report adds up the fees of all accounts | F16 |
| The cap is read from the low 16 bits of the minimum | `wide-minimum` |
| A fee amount is read as a signed 16-bit number | `wide-amount` |

Payments out of turn have these mutants, made in `card.network`, but for the first two, which are made in settlement, and the last two, which are made in the report. "T" names a case of §9.4 on overtaken payments:

| Mutant | Caught by |
|---|---|
| The step credits all 48 bits, so an owed number becomes money | T7 |
| The step clears the owed numbers with the window | T7 |
| The reach is four numbers | T2 |
| The number one below the five is taken as well | T2 |
| A payment taken out of turn leaves its bit set, so a repeat is credited again | T10 |
| A payment taken out of turn lowers `payment_next` to its own number | T1 |
| Owed numbers do not move when a payment is taken | T4 |
| Owed numbers are forgotten when a payment with a number at or above `payment_next` is taken | T5 |
| The numbers just passed over are not marked | T1 |
| The number that was the highest is marked as owed | T5 |
| The operator writes the owed numbers to the slot and decides from a copy in its own memory | T8, stopped and resumed. T8 without a stop is run on it as well and is expected to pass |
| A payment is taken out of turn at `R = 2` | P11 |
| The report names the first amount as the possible late fee | F0 |
| The report names the repeat amount as the possible late fee | F22 |

The expiry has these mutants, made in settlement (`NC-GYM-CARD-PROOF-1231`). "L" names an expiry case of §9.5:

| Mutant | Caught by |
|---|---|
| Nothing expires | L1 |
| A hold expires at `R = 3` | L21 |
| The term ends after equality and not at it | L2 |
| The term is counted from the request | L23 |
| A hold expires at any step once its term is over | L25 |
| The term is a constant of 7 days | L20 |
| The step looks for expiries before it posts | L4 |
| The term is compared with the end of the last closed day | L31 |
| A step ends one hold of an account and leaves the others | L31 |
| The look stops at the account's first hold that is still within its term | L32 |
| An expiry writes the midnight before the step into `settled_s` | L10 |
| A clearing after the expiry leaves `settled_s` | L5 |
| A clearing after the expiry is left out of `cycle_purchase_count` | L5 |
| The step looks only at approvals that a record or the confirm rule has named | L1 |
| An expiry leaves `settled_s` as it was | L1 |
| An expiry leaves `LEDGER.confirmed_holds` as it was | L1 |
| `open_to_buy` is computed before the expiry | L11 |
| A clearing after the expiry is not posted | L5 |
| A clearing after the expiry is posted only as far as the open-to-buy reaches | L27 |
| A clearing after the expiry makes the approval `CLEARED` | L5 |
| A clearing after the expiry has no `AFTER_END` | L5 |
| A clearing after the expiry above the approved amount has `AFTER_END` alone | L7 |
| A clearing after the expiry lowers `confirmed_holds` again | L12 |
| The handler lists the ends of terms in its own memory as it confirms, and expires what the list names | `L26-aimed` of the suite `kills`. L26 without a stop is run on it as well and is expected to pass (`NC-GYM-CARD-PROOF-1232`) |

The request limit has these mutants, made in `card.limit`, in `card.issuer` and in settlement (`NC-GYM-CARD-PROOF-1312`). "K" and "Y" name a limit case of §9.6:

| Mutant | Caught by |
|---|---|
| A request below `window_base` is not tested | K14 |
| A request beyond the log is not tested | K11 |
| A request with a taken log entry is not tested | K10 |
| A request of an account that is not open is not tested | K6 |
| A request with a wrong issuer is not tested | K3 |
| A request declined for its amount is not counted | K3 |
| `limit_next` stays when the limit is used up | K1 |
| `limit_next` becomes the number itself | K1 |
| An overtaken request is counted and not refused | K8 |
| An overtaken request is within the limit and not counted | K8. The invariant checker misses it |
| An overtaken request uses one up | K7 |
| Numbers that were left out are counted | K9 |
| One request more than the limit is approved | K1 |
| The close also clears `limit_next` | K21 |
| The close also clears `request_limit` | K21 |
| The count is never set back | K21 |
| The count is set back on the first of each month | K22 |
| The count is set back by every step that closes a day | K18 |
| A close sets the count of every account back | K25 |
| A later `LIMIT_SET` replaces the first | K19 |
| A `LIMIT_SET` sets the count back | K19 |
| A `LIMIT_SET` needs an open account | K6 |
| A second `LIMIT_SET` is dead-lettered | K19. The invariant checker misses it |
| The limit starts with the requests of the window | K5 |
| `limit_next` starts from `window_next` | K14 |
| The limit is tested before the route | K4 |
| The limit is tested before the open account | K6 |
| The funds are tested before the limit | K4. The invariant checker misses it |
| A refused request leaves no entry in the log | K1. The invariant checker misses it |
| A refused request does not raise `window_next` | K1 |
| A refused request gets `DECLINED_FUNDS` | K1. The invariant checker misses it |
| A limit of 65,536 is accepted, and stored as 0 | K28 |
| A limit of 0 is accepted | K28. The invariant checker misses it |
| The payload of a `LIMIT_SET` is not looked at | K28 |
| Kind 6 is known at version 4 | K29 |
| `card.limit` keeps the count in its own memory | `Y1-aimed` of the suite `kills`. Y1 without a stop is run on it as well and is expected to pass (`NC-GYM-CARD-PROOF-1313`) |
| `card.limit` writes the count into the LEDGER slot as well | the test of single steps in §9.6 |
| `card.issuer` reads the scratch byte at version 4 | K29 |
| `apply_version` is noted in the life record and not given to the chain | the test on the assembled chain in §9.7 |

Stand-in has these mutants, made in `card.edge`, in `card.network`, in `card.issuer` and in settlement (`NC-GYM-CARD-PROOF-1372`). "S" names a stand-in case of §9.8:

| Mutant | Caught by |
|---|---|
| An answer at the last millisecond is late | S01 |
| An answer one millisecond late is in time | S02 |
| "never" is an answer | S03 |
| The wrong issuer is stood in for | S05 |
| The greatest amount is itself too much | S07 |
| The greatest sum is itself too much | S08 |
| The greatest number is one more | S10 |
| The sum is not compared | S08 |
| A declined request uses the limits up | S07 |
| An overtaken request is approved | S20 |
| An overtaken request in time is declined by the network | S20. The invariant checker misses it |
| `network_next` is the number itself | S01 |
| `network_next` rises only with late requests | S01 |
| `network_next` rises only with routed requests | S05 |
| `network_next` is kept in 8 bits | S65 |
| A repeat counts again | S17 |
| The network looks at the credit | S23 |
| The network looks at the status | S25 |
| The network knows the request limit | S53 |
| A late request is not counted for the request limit | S53 |
| Only an approved late request is counted for the request limit | S54 |
| Only a late request that is logged is counted for the request limit | S57 |
| An approval by the network is a hold of the window | S02. The invariant checker misses it |
| A stand-in approval has the code of the issuer's | S02. Of the invariants only VS5 finds it, over `standin` |
| A stand-in decline has the code of the funds | S07. Of the invariants only VS5 finds it, over `standin` |
| `window_next` stays for a late request | S02 |
| Beyond the log the network counts nothing | S22. The invariant checker misses it |
| Beyond the log an approval reaches egress | S22 |
| A declined request reaches egress | S07 |
| The counters end with every step | S02 |
| The counters end only for open accounts | S25 |
| The sum ends with the day and the number does not | S11 |
| `network_next` ends with the day | S11 |
| The counters never end | S11 |
| The advice alone makes the hold | S37 |
| An approval is confirmed without its advice | S03 |
| An approval without its advice is declined at once | S03 |
| The hold is dated by the request | S02 |
| An approval without its advice ends with the term | S59 |
| A clearing brings the advice with it | S27. The invariant checker misses it |
| An advice after the clearing takes the mark back | S30. The invariant checker misses it |
| The hold is the advised amount | S35. The invariant checker misses it |
| An advice counts for an approval that was named before | S32. The invariant checker misses it |
| An advice sets the bit of the clearing | S02 |
| The answer time of the record leg is refused | S01. The invariant checker misses it |
| The payload behind the answer time is not read | S42. The invariant checker misses it |
| Version 5 knows the advice | S43 |
| Version 5 reads the answer time | S43 |
| The reset ends the count of the request limit as well | S67 |
| The reset stops at the first account | S68 |
| The reset leaves out the last account | S68 |
| The hold that a clearing releases is the amount of the clearing | S69 |
| An advice writes an amount of clearing where none stands | S69. The invariant checker misses it |
| A request that the network declines at a limit that is used up has the issuer's code | S70. The invariant checker misses it |
| A clearing without an advice waits when the step closes a day | S71 |
| A clearing may carry the answer time | S72. The invariant checker misses it |
| The handler's queue does not note the slot of an `ADVICE` | S28, S31, S60, by the handler's own check in a debug build and by the oracle in a release build |
| `card.network` takes both counters as 0 at the first late request of an account in each process | the aimed kills over S41 (§9.8). S41 without a stop and `standin` under kills are run on it as well and are expected to pass (`NC-GYM-CARD-PROOF-1373`) |
| `card.network` writes the number of approvals into the APPROVAL slot as well | the test of single steps in §9.8 |

Mutants of a changed year, each with the case of `../rules/year-change-examples.md` that fails first (`NC-GYM-CARD-PROOF-1431`):

| Mutant | Killed by |
|---|---|
| Settlement levels at the first effective TICK alone | J09 |
| Settlement does not level | J04 |
| Settlement levels open accounts alone | J05 |
| Settlement levels one of the two bytes | J22 |
| `levels` is true in a year from 4 to 5 | J26 |
| The second part takes the tag of the first | J01 |
| The second part applies the older version up to its first CHECKPOINT | J01 |
| `card.network` does not compare the number of approvals before the first TICK | J12 |
| `check_images` admits every image with the first tag | the row of J29 with the image of epoch 3 of the first run |
| `check_images` compares the epoch of the image of `E` and not its root | the row of J29 with a byte of the image changed and its root computed again |
| `start` takes the common parameters without comparing them | the row of J29 with `hold_days = 8` |
| `start` begins at record 0 where no image is | the row of J29 without an image |
| `offered_change` does not look for the closed barrier | the row of J30 that stops inside a window |
| `install_change` writes the manifest before the sinks | the kills of the command in §9.9 |

**Each mutant is built from nothing.** Cargo decides by file times whether a build is current. Where the wall clock of a machine steps back, a source just written can be older than the last build, and the program of the last mutant would answer for this one: a mutant that no test notices could be listed as killed. So the runner removes the copy's target directory, whole, after it has applied a mutant and again after it has put the source back. It relies on nothing inside that directory, because how Cargo arranges its intermediate output is internal to Cargo and differs between its releases. Every call of Cargo gets the directory `target` of the copy both as its target directory (`CARGO_TARGET_DIR`) and as the directory for intermediate output (`CARGO_BUILD_BUILD_DIR`), and these variables take precedence over Cargo's configuration files. So no setting of the user can keep a build where the removal does not reach it, and no mutant's program stays behind in the user's own build. A removal that fails is an error like any other: the mutant just applied is broken, and when it fails after the source was put back, so are the mutants that remain. The price is one debug build of the dependency tree for each mutant.

The copy has no `.git`, and tests of the fast tier ask Git for the repository they are in. They find the one around the workspace, so without one the suite says so and stops before it copies anything. When the unmutated copy fails, the suite prints each failed test with the first line of its first panic. The copy is removed however the suite ends; when it cannot be put back after a mutant, its builds included, the mutants that remain are broken, since the next would be judged together with the last.

A survivor is a gap in the suite. Whoever finds it lists it in `BREAKS.md` under *Surviving mutants* until a test kills it; the suite says when one is not listed there and never edits the file.

### 11.3 The sync calls that reach the kernel

The suites see a `sync` at the seam and not what the file adapter behind it does (§5.6, §13.2). The test binary `tests/sync-calls.rs` sees the system calls. It defines `fdatasync` and `fsync` as functions of its own, to which the linker resolves the standard library's references; each makes the real system call and notes the file behind the descriptor. The binary first syncs a file of its own and requires both calls to be noted, so a toolchain that links differently fails the test instead of passing or blaming the engine.

Its one test runs `hostile-short` through `start` without a probe, in two lives, so that creations, replacements after a restart and commits from the cache all occur. It requires the whole sequence of syncs: the run directory once the sinks are in it, then for each epoch egress, the DLQ and the image, and the directory again after each creation and each replacement. The binary holds one test because the notes are of the whole process. It is compiled on Linux for x86-64 and AArch64 only, whose system call numbers it names.

### 11.4 Allocations inside the operators and the handler

The engine leaf requires that no operator allocates while it handles a record (`NC-GYM-CARD-ENGINE-OPS-031`) and that `Settlement` allocates nothing while it handles a TICK (`NC-GYM-CARD-ENGINE-TICK-013`). Its own tests look for words in the source text, and a text scan misses every way to allocate that it has no word for. The test binary `tests/alloc.rs`, called the *allocation test* here and in `proof-specs.md`, counts instead.

**The counter.** The binary's global allocator passes every request to the system allocator. A request for new memory, zeroed or not, or for a change of size is counted when it comes from a thread on which counting is switched on. Switch and count belong to the thread, so neither the engine's work on other threads nor a test running beside this one is counted. A release of memory is not counted. Every run of cases, in either build, begins with a check of the counter: it must see an allocation, a zeroed allocation and a change of size made with counting on, and none made with counting off or on another thread. If it does not, no case is run and the run of cases fails.

**What is measured.** Each operator of `ops::chain` and the `Settlement` of `Settlement::with_source` stands in a wrapper that switches counting on for exactly one call of `apply_batch` or `on_tick`, and off again when the call returns or panics. The wrapper hands the whole batch on, so the engine's default `apply_batch` runs as in any run, inside the measured call. Every such call has to count zero, the first one included. The engine's own requirement (`NC-CORE-RT-033`) exempts a warm-up, in which its buffers grow; the operators have no buffer, and the two of the handler get their full size when the pipeline is assembled (`../engine/engine-design.md` §4.1), so nothing here needs one.

**What a failure says.** The stream, the topology, the operator or the handler, the number of allocations it made in the whole case, and where the first was made: for an operator the ingress position of the first record it handled in that call, for the handler the id of the TICK. With verification on a call has one record, and the position is that of the record itself.

**The cases.** Below version 5, each stream of the table runs from its first record to its last, in memory, in the partitions `3` and `1,1,1`, with ownership verification on and off, at the engine's default batch size and ring capacity: 28 cases. `short`, `golden` and `hostile` have rules version 1, `payments`, `hostile-payments` and `calendar` (§9.3) version 2. `limits` runs at rules version 5 in the partitions `4` and `1,1,1,1`, with verification on and off: 4 cases more (`NC-GYM-CARD-PROOF-1314`), and `standin` at rules version 6 in the same way: another 4 (`NC-GYM-CARD-PROOF-1374`). `parts` runs at rules version 7 in the same way: 4 more (§17.7), and so does `interest` at rules version 8: another 4 (§18.7), `refunds` at rules version 9: another 4 (§19.7), `presented` at rules version 10: another 4 (§20.7), `disputes` at rules version 11: another 4 (§21.7), `credentialed` at rules version 12: another 4 (§22.6), `stays` at rules version 13: another 4 (§23.7), `credits` at rules version 14: another 4 (§24.8), `returns` at rules version 15: another 4 (§25.7), `offers` at rules version 16: another 4 (§26.7), `limited` at rules version 20: another 4 (§30.6), and `resolved` at rules version 21: another 4 (§31.8). That makes 84. No fixture has an ignored TICK, which takes a branch of its own in the handler. The rules know two kinds, a timestamp outside the run and one not after the last effective TICK, and both must occur. `ignored-ticks` is therefore made by the test: the records of `short`, with a TICK of timestamp 0 before the first record and its tenth TICK given twice.

| Stream | A step that visits every approval | A step that visits noted approvals | A TICK ignored for a timestamp outside the run | A TICK ignored as not after the last effective one |
|---|---|---|---|---|
| `short`, `golden`, `hostile`, `payments`, `hostile-payments`, `limits`, `standin`, `parts`, `interest`, `refunds`, `presented`, `credentialed` | required | required | — | — |
| `ignored-ticks` | required | required | required | required |
| `calendar` | required | — | — | — |

The columns are the ways in which the handler deals with a TICK (`../engine/engine-design.md` §4.1), and a case fails when one that is required for its stream did not occur. A step *visits noted approvals* when it visits more than those of the accounts' windows and fewer than all, so a handler that always scans, or whose queue is always empty, does not pass for the real one. `calendar` cannot have such a step: it has one approval an account and fits into one pull, so every step finds every approval noted.

A case that ends with an error or a panic is a failed case, reported with the reason, and the others run all the same. When the engine ends it with an error, the allocations of the calls that returned before the error are reported as well; the case is held to nothing else, because the other checks need a whole run. The gate runs the cases in a debug build, where the handler's two checks on its index run inside the measured call. The scale `release` runs them in a release build, which has other code after inlining and no such checks. The same test then first runs every defective subject below, since a counter that works in one build can be blind in the other.

**What makes a count of zero mean something.** Each case is held to more than its count:

- Egress, dead letters and export equal those of a run of the same stream through `assemble` in the same topology, so what was measured is the card year's pipeline. Over `golden` and `hostile` they equal the committed goldens as well, so the run they are compared with is not the test's own copy.
- Each operator handled, inside measured calls, exactly the records that reached it, and the handler exactly the valid TICKs. The expected numbers come from the ingress and the dead letters: `card.edge` gets every data record but those the host rejected, every later operator gets those without the ones `card.edge` rejected, and the handler gets the TICKs that are not among the dead letters. The length of a batch is not the number handled. After a rejection the engine hands the rest of the batch over again, and in one stage a rejected record stays in the batch that later operators skip through. A call has handled the first `m` records, where `m` is what it returned, less those that came to a later operator with a verdict other than `PASS`.
- The topology is the one the case names. The three operators ran on one thread or on three, the four of versions 5 to 18, 20 and 21 on one or on four. With verification on, no operator had a call with more than one record; with it off, each operator had one.

**Shown able to fail.** The harness runs each defective subject below and requires exactly the findings in the last column, no more and no fewer. Where no stream is named it is `short`.

| Id | Defective subject | Findings |
|---|---|---|
| D1, D2, D3 | `card.edge`, `card.network` or `card.issuer` allocates once, at the first record it handles; in both partitions, verification on. D1 asks for new memory, D2 for zeroed memory, D3 for a change of size | one allocation, of that operator, at that record |
| D4 | The handler allocates once, at its first TICK; in both partitions | one allocation, of the handler, at that TICK |
| D5, D6, D7 | As D1 to D3, at the hundredth record the operator handles | as there |
| D8 | As D4, at the tenth TICK | as there |
| D9 | One byte of egress is changed after the run | egress differs |
| D10 | One byte of the dead letters is changed after the run, over `hostile` | the dead letters differ from the run through `assemble`, and from the golden |
| D11 | One byte of the export is changed after the run | the export differs |
| D12 | `card.network` runs without its wrapper | records of `card.network` |
| D13 | The handler runs without its wrapper | TICKs of the handler, and both ways required of `short` |
| D14 | The wrapper counts the length of the batch as handled, over `hostile` in the partition `3` without verification | records of each of the three operators |
| D15, D16 | The partition is `3` where the case names `1,1,1`, and the reverse | threads |
| D17 | Verification is off where the case names it on | a call with more than one record, for each operator |
| D18 | Verification is on where the case names it off | no call with more than one record, for each operator |
| D19 | A handler made by `Settlement::new` | no step visited noted approvals |
| D20 | A handler that reports a full scan as one visit fewer | no step visited every approval |
| D21 | The records of `short` under the name `ignored-ticks` | no ignored TICK of either kind |
| D22 | A run of cases that leaves one out | that case was not run |
| D23 to D27 | A counter that misses an allocation, a zeroed allocation or a change of size, that counts while it is off, or that counts another thread. The fault is put into what the counter shows; the check is the one every run makes | the counter, and no case was run |
| D28 | `card.issuer` returns an undefined verdict | the case ended with the engine's error |
| D29 | The making of a pipeline panics in the first of two cases | the first case panicked; the second ran |
| D30 | `card.edge` allocates twice at the first record it handles and once at the hundredth; verification on | three allocations, of `card.edge`, at the first record |
| D31 | `card.network` allocates once, over `hostile` with verification on, at a record behind one that `card.edge` rejected | one allocation, of `card.network`, at the ingress position of that record |
| D32 | As D5, in one stage without verification | one allocation, of `card.edge`, at the first record of the call |
| D33 | A handler that reports a step below a full scan as having visited the approvals of the windows alone | no step visited noted approvals |
| D34 | `card.issuer` allocates at the first record it handles and returns an undefined verdict at the hundredth | one allocation, of `card.issuer`, at the first record; the case ended with the engine's error |
| D35 | `card.limit` allocates once, at the first record it handles, over `limits`; in both partitions, verification on | one allocation, of `card.limit`, at that record (`NC-GYM-CARD-PROOF-1315`) |
| D36 | The partition is `4` where the case over `limits` names `1,1,1,1`, and the reverse | threads (`NC-GYM-CARD-PROOF-1315`) |
| D37 | `card.network` allocates once, at the first late request it answers, over `standin`; in both partitions, verification on | one allocation, of `card.network`, at that record (`NC-GYM-CARD-PROOF-1375`) |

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
- `mitigated` is a break whose cause stands in whole or in part: one in the engine that the card year guards against, or one of any class that is closed in part, and then the entry says what stays open. `open` is one that nothing guards against, such as N2.
- A break in the harness or the oracle counts, and its class says so.
- The file ends with *Surviving mutants* (§11.2).

### 12.2 `RESULTS.md`

- **Measurements**, rewritten as a whole by `card-year measure --results`: the platform (WSL2 or native Linux with the kernel release, CPU with its logical cores, memory, file system of the run directory, revision and compiler of the program measured, build profile), the default topology, the clock with its step, the lock and load bound with the highest load at the ends of timed runs and, apart from it, that while waiting for one to start, the stream with its counts, only for a version-2 stream the line `- **Rules version**: 2` below it, and the digest (`measure` runs `slice`, of version 1, or `year`, of version 2, and no stream of version 3); then one table per measurement, with the command that produced it above each and the events its numbers run between. On WSL2 a line says that the memory is the virtual machine's and that the load average does not see the Windows host.
- **Measurements, year**, the same section over the parameter set `year`, rewritten as a whole by `card-year measure --results --world year`. Each of the two commands rewrites its own section and keeps the other as it finds it, so one evidence file holds both, each with the platform, load and revision of its own runs.
- **Attack runs**, a table to which `card-year attack … --record` appends one row per suite, `all` included. `measure` keeps this section as it finds it, with either world.

```
| Date (UTC) | Revision | Build | Command | Planned | Landed | Evaluated | Passed | Failed | Result |
| <YYYY-MM-DD> | <12 hex digits>[+] | debug \| release | `card-year attack <suite> --scale <scale>` | <n> \| - | <n> \| - | <n> | <n> | <n> | pass \| FAIL: <reason> |
```

The revision in this table is the first 12 digits of the commit, with `+` for a changed working tree, and the command the one that runs this suite alone. Planned and landed count faults, `-` for a suite without any; passed and failed count cases; evaluated is the number of assertion evaluations, summed over the suite's assertions; the result is `pass`, or `FAIL:` with the suite's reason in one line of at most 100 characters. Both commands write `gym/card-year/RESULTS.md` when run from the workspace root, and create the file or the section when it is missing.

**Several writers.** Two suites, or a suite and `measure`, may end at the same moment. Each of them reads the file, changes its text and puts a new file in its place, so without a lock the later one would undo what the earlier one wrote. A writer therefore holds an exclusive lock on the directory that contains the file, from before it reads until the new file is in place. `attack --record` also works out the revision under this lock, since another writer's temporary file would make the working tree look changed. The lock is on the directory because the file itself is replaced, and a lock file beside it would be one more untracked file in the working tree. A writer that finds the lock held waits, at most 60 seconds, and then ends with `CARD-E-LOCKED` (75), names the directory, and changes nothing. What it wanted to write is printed all the same, so hours of work are not lost with it: the report of the suite, or the section of `measure`.

`gym/card-year/rerun.sh` builds in release mode and regenerates the measurements with one command; its arguments go to `measure`, so `rerun.sh --world year` regenerates those over the year. It builds in a directory of its own, `rerun` in the target directory, which holds the final and the intermediate output of this build and which it removes whole before each build: Cargo compares file times, and on a machine whose wall clock steps backwards it can take the output of older sources, the engine's as much as the card year's, for current. In an empty directory everything is built anew, whichever way a release of Cargo arranges its output, and the only program there to be measured is the one this build made. The other programs in the target directory stay as they are.

The revision of the measurements is that of the sources the measured program was built from, and the program carries it. `rerun.sh` hands two texts to the build, which are compiled in: `CARD_YEAR_REVISION`, the first 12 digits of HEAD with `+` when the working tree has a change outside `RESULTS.md`, and `CARD_YEAR_COMPILER`, what `rustc -V` prints. When `measure` runs, the working tree may have moved on. Where its HEAD is another commit than the program's, or the program carries no revision because it was built without `rerun.sh`, the revision line says so and names both sides, and the command goes on.

### 12.3 Measurements

| Id | Measures | How |
|---|---|---|
| P1 | Authorizations per second, files included | Wall time from starting the process to its exit, over `slice`, and over a skewed world once the world leaf offers one. Records per second beside it, since one authorization takes several records |
| P2 | Decision latency: p50, p99, p99.9, maximum | (a) Without files, partition `3`, batch size 1: from the return of the pull that delivers an `AUTH_DECIDE` leg to the next pull, by when the leg has passed validation, the three operators and the terminal stage. (b) With files: from the return of the pull that delivered an approved leg to the return of the `push` that wrote it, partition `3`, at batch size 1 and at the default. The cost of reading the clock is measured and printed, and so is its step |
| P3 | Commit pause and settlement pause | From the egress `sync` that opens a commit to its close, and the duration of each settlement call; days with statements listed apart |
| P4 | Recovery time | From starting the process to the first pull after the restore, over a directory killed at the last record of the middle epoch's interval; and to the pull that starts at the record of the kill |
| P5 | Compute per 1,000 authorizations | User and system CPU time of a whole run. Any conversion to money names its price per core-hour and that price's source |
| P6 | Stand-in decision latency beside the issuer path (`NC-GYM-CARD-PROOF-397`) | As P2(a), over the set `standin` at rules version 6 and in the partition `4`: the requests that are late and those that are in time, each group with its number. The set has few late requests, so their high percentiles are single samples |
| P7 | What the evidence value of rules version 10 costs | Three programs over one course of events (§20.6) |

The latencies at batch size 1 are service times. A replay offers no record while a commit or a settlement call runs, so no sample holds a wait for one; a request that arrived then would also wait for it, and P3 shows how long. An answer counts as given once it is written to the egress file; it is durable only with the next commit. The answer latencies count approvals alone, since a declined request has no egress record.

The answer latency at the default batch is a property of the batch in a replay. One pull brings up to 4,096 records, which all share its instant of return, and the engine pushes at each TICK and CHECKPOINT; an answer therefore waits for every settlement call and commit ahead of it in its pull, and for the settlement call of the TICK that follows it, which runs before the push. A cardholder's wait would be another: in a replay the records already lie in the file, and the time to fill a batch does not show. The decision itself is figure (a), without files. The section says all this above the tables.

All instants are read at the seams the probe wraps. An untimed run establishes the digest first; a timed run whose digest differs is a failure and its time is discarded. P1 to P5 run over the parameter set of `--world`, and P6 over `standin` whatever it names, since neither `slice` nor `year` has a late request. Each number is the median of the runs, with minimum and maximum; of an even number of runs the median is the lower of the two middle values, so that every number printed was measured. Over `slice` there are at least three runs, the default; `--world year` also accepts one or two, since a run over it takes minutes. Every number stands with its number of runs, and a section over fewer than three says that its spread shows no variation between runs; a percentile is computed for each run first, as the sample of rank `n·p` rounded up. Durations are read from `CLOCK_MONOTONIC_RAW`, through the module `probe`. While the kernel corrects the calendar time it may run the ordinary monotonic clock up to a tenth faster or slower, and sleeps with it; the raw clock is not corrected, so `measure` relies on it alone, and only on its never going back and its steady rate. The section states how far the two clocks were apart: the seconds that passed on each from before the stream was made to after the last timed run, and the adjusted clock's over the raw one's. The ratio is a statement and no check. A reader needs it to compare the figures with times taken elsewhere on the same machine, which mostly come from the adjusted clock. A clock can advance in steps far wider than a reading takes, and a latency of a few steps is known only to the step. `measure` therefore reads the clock many times in a row and prints the smallest non-zero difference between two successive readings as its step. `measure` holds the lock (`--lock`, default `target/card-year/measure.lock`) over all timed runs, and starts one only while the one-minute load average is at or below the bound (`--max-load`, default 1.00). Its own runs raise the load, so it waits, at most `--wait` seconds (default 600); then it gives up with exit 2 and writes nothing. Percentiles come from integer nanosecond samples; no floating point is used.

## 13. Claims

### 13.1 Attacked by this suite

| Id | Claim | Attacks |
|---|---|---|
| R1 | A run killed with `kill -9` at any point and resumed gives byte-identical egress, dead letters and export, which holds every statement and decision | §5 (seeded, exhaustive, external), §6.1 |
| R1, in part | Two processes cannot run one directory at once | N11 |
| R2 | Under faults in the savepoint pair, a run resumes from the newest valid image, refuses when none is valid, and never continues from a damaged one | §6.1, §6.2, §6.4, N4, N5, N13 |
| R2, in part | One call of the storage or of a sink that fails with a full disk, an input/output error, a short write or a failed sync ends the run with that error, no later savepoint is committed, and the next run on working storage gives the right output, at the rules versions 1 and 2 | §6.6, on files in memory; for `FileSink` and `FsStorage` only a short write under a file size limit and the errors of `/dev/full`. The next run gives the right output, but where a directory sync failed, a power cut during that run can lose both images (B-072, §13.2) |
| R3 | Output does not depend on stage partition, batch size or ring capacity, up to windows larger than the largest batch and ring of §7 | §7, §6.3, and a new topology for every life in §5 |
| R5 | Money is conserved, per account, at every barrier, payments included | §8, §9 |
| R7 | Every approval ends in at most one final state and never leaves it, for the message kinds the rules define | V18 in §8, §9 over `hostile` |
| R8, in part | A payment is credited exactly once, by the step that ends its window; each statement asks for the minimum of the rules leaf; an account is marked past due exactly when the credits have not reached that minimum by the step that closes the due day | §9 over `payments` and `hostile-payments`; the cases and `calendar` of §9.3, for every cycle day and each branch of the minimum but its upper bound; V19 to V23 in §8; kills over both streams in §5 |
| R8, in part | At rules version 3 each missed minimum costs one late fee, of the first or the repeat amount and never above that minimum, posted by the step that closes the due day and shown on the statement of its cycle with the total of the calendar year and the most that a late payment can cost | the fee cases and `calendar-fees` of §9.4, `fees` and `hostile-fees` in §9; V24 and V25 in §8; `F0-aimed` in §5 |
| R8, in part | At rules version 3 a payment that arrives after a higher number is credited once, by the step that ends its own window, when its number is at most five below the highest | the cases T1 to T12 of §9.4, stopped and resumed as well; `hostile-fees` in §9 and V22 over it in §8 |
| R7, in part | At rules version 4 a hold that no clearing has ended in its term is released once, by the first step that stands at or after the end of the term and closes a day, also in a run that was killed or stopped in between; a clearing that comes later is posted in full and flagged | the expiry cases of §9.5, stopped and resumed as well; `expiry` and `hostile-expiry` in §9; V26 to V30 in §8; `L26-aimed` and, from the scale `release` on, seeded kills over `expiry` in §5 |
| R8, in part | At rules version 5 an account with a request limit is refused every request beyond the limit in its cycle, whether or not the run was killed after the requests that used it up, and is served again after the cycle closes | the limit cases of §9.6; `limits` and `hostile-limits` in §9; VL1 to VL5 in §8; `Y1-aimed` and, from the scale `release` on, seeded kills over `limits` in §5 |
| R8, in part | At rules version 6 a request whose issuer is late is answered by the network within its three limits; its approval reaches the issuer's books by its advice, once, or by its clearing, in full and flagged; both books come back together after a kill between the two, the counters of the network included | the stand-in cases of §9.8; `standin`, `standin-noon` and `hostile-standin` in §9; VS1 to VS6 in §8; the aimed kills over S41 and S64 and, from the scale `release` on, seeded kills over `standin-noon` in §5 |
| R4 | A savepoint committed at a barrier before the first record of kind 6, by lives that applied rules version 4 **as their own records attest**, is continued under version 5, whose fourth operator keeps its state on bytes no earlier rule uses, without a conversion and with the bytes of the run that applied version 5 throughout | `attack change` in §9.7: over Y1 and `Z` at every scale, over a year changed in July from the scale `release` on. The test on the assembled chain there shows that the program has a chain of three operators for version 4 |
| R4 | A year that ran under a manifest of rules version 4 or 5 is continued from a savepoint, where the change is offered, in a second directory under a manifest of the next version, 5 or 6, without a conversion. The outputs and tables of both parts are those that the rules give for the whole year, also when a life of either part is killed. §13.2 says how far the version of the first part is observed | `attack change` in §9.9: over J01 to J26 and J31 to J33, `changed-standin` and `changed-noon` at every scale, over `changed-limits` from the scale `release` on. J29 and J30 alter the two directories, and `succeed` is killed at each of its calls that write, sync or rename |
| R9 | One seed gives one output | §11.1 |
| R10 | A malformed record of the kinds the mutations produce reaches the dead letters with the right reason, in order, without a crash | §9 over `hostile`, N3, N9 |
| R11 | Year rollover, 29 February, and more than one statement per account | `calendar` in §9.3, `payments` in §3 and, at version 3, `fees` and the cases F11, F19 and F21 in §9.4 at every scale; at the scale `long` only, `year` against the oracle at every barrier, for three seeds (§9.2), and `year` under kills, with the last barrier compared |
| — | `card.edge`, `card.network` and `card.issuer` allocate no heap memory while they handle a record, nor `Settlement` while it handles a TICK, from the first call on | §11.4, over seven streams of the rules versions 1 and 2, ignored TICKs among them, one of each version from 5 to 10 and one of version 12, in one stage and in three, with ownership verification on and off. The gate counts in a debug build, the scale `release` in a release build |

### 13.2 Not attacked, or known to be false

| Id | Claim | State |
|---|---|---|
| — | Damage to committed egress or dead letters is noticed at resume | **False**, shown by N2. The engine compares lengths only, and nothing here guards the resume. The digest and `compare` show the damage; `run` alone exits 0 |
| — | `export`, `check` and `report` are right over every damaged run directory | No suite damages a directory and then gives it to these commands. Tests of the commands hold the damages that §2 and §8 name, one at a time |
| — | `export --out` spares a run's files on a file system that ignores case | **Not attacked**. Names are compared exactly, so `EGRESS.BIN` passes there for another file. Nor was a file system attacked on which device and file number do not stay with a directory |
| — | `export --out` spares the files of every run | **False** for a run directory that is neither `DIR` nor passed by the path of `FILE`. When a link of such a run leads to `FILE`, or a mount shows its directory at the place of `FILE`, the file is replaced with exit 0; nothing says where such runs are. A passed run directory that has lost its `ingress.manifest` is not known for one, and its files are replaced in the same way. It is also false when a link is made or turned between the search and the rename |
| — | `export --out` spares the files of `DIR`, and of a run directory that is passed, whatever is mounted and wherever a path leads | **False**. The search goes by text (§2.1). It promises nothing for a file that the run reads only by way of a directory or a file that a mount of any kind shows at more than one place, or only by way of a path whose text does not lead where the system goes. Such a file may be replaced with exit 0, and the run shows it at once or when the mount is made again. Examples, which do not exhaust it: a file of the run that is a bind mount of `FILE`; an `images/` that is an overlay, with `FILE` in one of its layers; a relative link out of a directory with two mounts, whichever of them `DIR`, `FILE` or another link goes through, both included; a run given as `/proc/<pid>/root/…`; `export .` in a directory whose path a later mount has covered. The search also knows only what is mounted at the time of the command, and reads links from the root of its own process. So nothing is promised for a file that the run reads only while something else is mounted than now, or from another root: the export may replace it with exit 0, and the run reads it again once the mount is made or undone |
| — | `export` writes at the place that the system goes to for `FILE`, or for `DIR/export.bin` | **False** where the text of the path leads elsewhere (§2.1). `--out /proc/<pid>/root/a/x`, with a process in another mount namespace, writes `/a/x` of the caller's own namespace, replaces what is there, prints the path as it was given and exits 0. Without `--out`, `DIR/export.bin` goes astray in the same way when `DIR` is given so |
| — | `export` without `--out` spares every file of `DIR` | **False**. It makes no search. When a kept image, or another file of the run, is a link to `DIR/export.bin`, the export replaces what the link leads to with exit 0. `run` writes that name too |
| — | No command ends without a message for want of memory | **False**. The memory for an image is asked for in a way that can be refused; other memory is not. A machine that grants more than it has can still kill the process while it reads |
| — | `export`, `check` and `report` notice when the last commit is gone together with its record | **False**. With the newest image and every line of its epoch removed from `epochs.tsv`, the directory looks like that of a run stopped one epoch earlier. `run` recomputes the epoch; `compare` reports it as not committed |
| — | The invariants notice a wrong reason for a decline | **False**, shown by the test of §8. Only the comparison with the oracle does, so an error shared by both programs' reading would pass |
| — | The invariants notice a due date that is one cycle late | **False**. They accept any fitting due day, not only the earliest (`NC-GYM-CARD-RULES-INV-006`). Only the comparison with the oracle finds it |
| — | The invariants notice a statement cut a day late | **False**. V6 asks only that the cut comes after the closing day. The comparison with the oracle finds it |
| — | The invariants notice a credit limit exceeded | **False**. No invariant bounds an approval by the limit. A clearing above its approval sets a flag that a well-formed stream may not have, so an excess can show there, but on a short stream it stays silent. The comparison with the oracle finds it, and so does the number of egress records `run` expects of a well-formed stream |
| — | The invariants notice a wrong count of purchases, on the statement or in the open cycle | **False**. They sum amounts and count nothing; V18 notices only a change to a statement already cut. The comparison with the oracle finds it |
| — | The invariants notice a wrong merchant, category or time (`merchant`, `mcc`, `request_s`, `clearing_s`, `settled_s`) on an approval | **False**. No invariant reads these fields. The comparison with the oracle finds them |
| — | The invariants notice a wrong `AUTH.status`, `WORLD.windows_settled`, or a time of the last settlement wrong within its day | **False**. No invariant reads the first two, and V12 reads only the day of the third. The comparison with the oracle finds them |
| — | The invariants notice codes the rules do not define: an undefined response code on a declined approval, an undefined bit of `legs` or, in a stream that is not well formed, of `flags`, or an undefined `state` where there is no earlier image | **False**. They test the defined values and bits only. The comparison with the oracle finds them |
| — | The invariants notice every wrong amount or leg bit of an approval | **False**. `request_amount` is read only while the approval is open or marked `OVER_CLEARED`, `clearing_amount` only once it is posted, and the `AUTH_RECORD` bit of a cleared approval never. The comparison with the oracle finds them |
| — | The invariants judge the anomaly marks of a stream that is not well formed | **False**. There a missing `OVER_CLEARED`, a wrong `NO_APPROVAL` on a cleared approval, and a wrong `ticks_ignored` or `recon_breaks` pass. The comparison with the oracle finds them |
| — | The invariants notice a run tag of 0 in a state that settlement has written | **False**. `check` prints that the image carries no run tag and accepts it. The comparison with the oracle finds it |
| — | A commit that writes only the pages that changed is correct | Not attacked. A handled TICK makes the engine mark the whole table dirty, and every interval contains one, so every commit writes every page. There are two exceptions: the first interval of N12 (§10), whose commit creates its file and writes it whole, and an interval of P21 (§9.3), whose table is a single page. The engine's own tests cover partial commits |
| R3, in part | Parties run as several pipelines give the same output as one | The design is one pipeline; there is no second form to compare |
| R4, in part | That version 4 ran before the change, in a changed run or in a generated year that changes from 4 to 5 | **Attested, not observed**. For a year from 5 to 6 with an accepted `AUTH_DECIDE` before the change it is observed, unless the program put the older bytes back (§9.9). No byte of a table, of a savepoint header or of an output bears witness to the version of a first part. It stands in the record that the life wrote about itself. Evidence forged to fit and a program that applies version 5 and records 4 both pass `attack change` (§9.7) |
| R4, in part | A rule that nobody had foreseen when the year began | Not claimed. The manifest names version 5 from the first record, and one program holds both versions. The first part of a changed year (§9.9) runs under a manifest that knows nothing of the newer version. That this manifest was written before anybody thought of the change is attested as well: the program that runs the first part holds both versions |
| R4, in part | A change under one manifest after the first record of kind 6, back to version 4, or between other versions than 4 and 5 | Not claimed: the rules exclude the first two, and a program refuses the third (`../rules/mid-year-rule-design.md` §9.2) |
| R4, in part | A change between other versions than 4 and 5 or 5 and 6, back, or twice in a year | Not claimed: refused (`../rules/year-change-design.md` §3) |
| R5, in part | Settlement positions across the network sum to zero | The rules define no network settlement yet |
| R6, in part | Stand-in is correct when the issuer's answer and the timer race | At rules versions 1 to 5 the rules define no stand-in. From version 6 on the answer time of the request is compared with the timer, to the millisecond. What follows from it is claimed for version 6 in §13.1, and for versions 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 20 and 21 only as far as §17.5, §18.5, §19.5, §20.5 and §27.6 say. A race is not claimed, because there is none: no clock runs, and never do both answer (the row on both answering, below) |
| R7, in part | Reversal and clearing in parts beyond what §17.5 claims | At rules versions 1 to 6 the rules define neither: an approval has one clearing, and a reversal is dead-lettered. From version 7 on they define both. §17.5 says what is claimed of them, and its second table what is not |
| R8, in part | The account obeys Regulation Z beyond the statement dates of V6 and the payments of §13.1 | No second rate, no fee other than the late fee, no refund of a credit balance or minimum-payment warning. The minimum and the amounts of the late fee are house rules, and so is the cut-off at the end of the UTC day |
| — | The invariants notice a payment that is credited after the cycle close and so lands on the next statement | **False**, shown by the test of §8 and a mutant of §11.2. Only the comparison with the oracle and case P6 find it |
| — | A payment that arrives after one with a higher number is not lost | **False** by rule: at version 2 it has no effect, and at version 3 neither when its number is more than five below the highest. It leaves no dead letter. Only a comparison with the stream shows it (V22) |
| — | A well-formed stream shows anything about overtaken payments | **False**: `payments_owed` is 0 in every image of one, those of `fees` included. Only mutated streams and streams written by hand set a bit |
| — | A returned, reversed or disputed payment | The rules define none |
| — | The upper bound of the minimum, 99,999,999 cents | No stream reaches a balance near 10,000,000,000 cents. The tests of the rules leaf's value table call the two settlement functions directly |
| — | More than 65,535 payments of one account | The rules end the numbers there; P12 shows the last one. Nothing tests what an operator should do next |
| — | Payment fields under storage faults, lost writes, the engine attacks and kills from outside | The suites `barriers`, `sim`, `power`, `engine` (N13 included) and `external` run no stream of rules version 2; `errors` does (§6.6). A commit does not look at what a slot means, but these suites do not show it for these fields. Version 2 is attacked by the seeded kills, the oracle at every barrier, the payment cases and the invariants |
| — | Kills over streams of rules version 2 reach every class, commit kind and special instant | Not required. The floors of §5.5 hold over all streams together. The engine's commit does not know what the bytes mean, so a kill inside it is the same attack at every version. The report shows the counts of version 2, and a reader has to look at them |
| — | Every suite says which invariants it skipped | **False**. `card-year check` and `run --check-invariants` name them (`NC-GYM-CARD-PROOF-188`, `NC-GYM-CARD-PROOF-702`). The judge of `sim` and `power` requires only that the checker evaluated something on the final image, and the suite `invariants` is held by a floor for each invariant and stream. With `--case` those floors do not apply, so such a run can skip an invariant in silence |
| — | The checker shares no rule with the pipeline or the oracle | Shown by a scan for words only: a test looks in `check.rs` and `check_cmd.rs` for the names of the modules `ops`, `settle` and `predict` and of the oracle. A rule reached through another module, or copied, passes it. The slot layouts and the constants of the minimum payment come from the module `wire`, which the pipeline uses too |
| — | A kill inside the commit of an image that holds an uncredited payment, or in the restore from one | The case `P2-uncredited` (§5.5) kills directly after such a commit. No kill is aimed at a call of the commit itself or of the restore that follows, nor at the image of P21 |
| — | Two cycles closed by one step while payments arrive | No case states values for it: F17 closes two cycles in one step without a payment. A fixture reaches it only by chance |
| — | The invariants hold at every barrier of `year` | No suite evaluates an invariant at any barrier of `year`. The oracle's table is compared at every one of these barriers (§9.2) |
| — | The state is right between two savepoints | Not looked at. `slice` and `year` settle every hour and have a CHECKPOINT after the TICK of 00:00 UTC only. A slot that is wrong after another TICK, right again by midnight and never read for an output passes the comparison, and the defects of §9.2 do not include one |
| — | `year` gives the same state in every topology | `attack oracle` runs it in the default topology alone. The kills over `year` draw a topology for each life and compare the headers of all epochs with a reference |
| — | The `state_root` of an image is the hash the format defines | An image is read with the engine's own validation. An engine that computes the hash wrongly where it writes and where it checks passes this suite; the engine's own tests hold the format |
| — | The files of a run over `year` hold the right state at every savepoint | The comparison at every barrier is over a run in memory. Of the killed run, which writes files, the last barrier and both outputs are compared with the oracle, and the `epoch` lines with those of its reference. `card-year compare DIR --epochs all` would show it; no suite runs it over `year` |
| — | Engine and oracle agree for every seed | Shown for fixed seeds only (§3): each set's own; at `release`, three more of `slice` and three of `payments`; at `long`, two more of `year` as well, and ten each of `golden` and `payments`. The seeds of a set share its parameters, so none reaches a situation that these cannot produce |
| — | An image of a run resumed under another rules version | Refused by the run tag. Only a test of the engine leaf shows it (`NC-GYM-CARD-ENGINE-RUN-147`) |
| — | Every text of a version-1 or version-2 run to the byte | Four texts over `golden` and four over `payments` are (§3). `report decisions`, `generate`, `mutate` and `check-stream`, a kill list, and the text of a resumed run or of a hostile stream have a required form only |
| — | A replay in `attack power` never loses what it left in the scratch directory | **False**. When a later variant of the suite ends with an error after the wanted case has run, the command brings the older evidence back and removes the new. The cases of `power` run in memory, so only the generated streams are lost |
| — | The section *Measurements* names everything its numbers depend on | It gives no date, generator version or profile overrides (`RUSTFLAGS`, `CARGO_PROFILE_RELEASE_*`), and it calls a WSL2 kernel whose release name lacks "WSL2" native Linux |
| — | No write to `RESULTS.md` is ever lost | The new text is synced and renamed into place, but the directory is not synced, so a power cut may bring back the old text. The lock of §12.2 keeps out only programs that take it: what an editor or Git writes at the same moment can be lost |
| — | The operators that `assemble` hands to the engine are the ones the allocation test measures | An allocation leaves no trace in egress, dead letters or export, so an operator wrapped inside `assemble` that allocates for each record passes. That `assemble` hands over `chain` and `Settlement` as they are is read, not tested |
| — | Every branch of the operators and the handler is measured for allocations | The streams never reach: in `card.edge`, a leg whose `account_slot` names no account and a payment whose `domain_id` is no LEDGER slot; in `card.issuer`, `ACCOUNT_OPEN` for an open account and a leg that names no request; in the handler, a step that closes more than one day, an account that already has all its statements, and an approval still due after a step |
| — | The operators and the handler allocate nothing in every situation | §11.4 counts over fourteen streams that run from record 0. It has no resumed run, none of the partitions `1,2` and `2,1`, no batch or ring other than the default, and no queue of noted approvals that overflows. That the handler forgets the approvals noted in an earlier pull is measured only in streams longer than one batch, and nothing requires that one of them is. The build that users run is counted at the scale `release` alone. The test sees only what goes through Rust's global allocator, not memory taken from the C library or the kernel directly. An allocation made on a thread that an operator starts is not counted, but starting the thread is |
| — | Noting the addressed approvals allocates nothing (`NC-GYM-CARD-ENGINE-SETTLE-079`), on the side of the source | Not measured. §11.4 counts inside `on_tick`, where the handler takes the noted slots, and not inside `pull`, where they are noted. A test of the engine leaf looks at the buffers |
| R9, in part | The same output on other processors, on file systems other than ext4 and under another allocator | The suites ran on two machines, both with Intel processors and ext4, one under WSL2 and one under native Linux, and they use the default allocator |
| R10, in part | Arbitrary bytes at the ingress | The mutations are a fixed list of kinds; there is no fuzzer |
| R11, in part | A date range that begins before February 2027 or ends after May 2029; one of more than twelve months | No stream of the suite has one |
| R12 | Interest arithmetic is exact; balances near the 64-bit limit | Interest is exact from rules version 8 on (§18.5, §19.5). Balances near the limit are asked of the division alone |
| R13 | Tokens and virtual card numbers keep their mappings | The rules define none yet |
| R14 | It holds as accounts and transactions grow until memory or time runs out | No scale run is defined |
| — | Survives a real power loss | Only the model of §6.4 is attacked. It says nothing about a drive that acknowledges a sync it did not make, about a real file system's order of directory changes, or about a torn page together with lost writes |
| — | `attack barriers` passes at the scale `long` | Unproven: it has not been run at that scale. It plans about eight times the cases of `release`, most of them over streams whose lives take longer. Every kill over `golden` and `hostile` and the full product of §5.6 are therefore unproven. The floors of `long` are those of `release`; what a shorter list of epochs or pairs would lose fails the suite by the counts of §5.6 and not by a floor |
| — | A `sync` of the real file adapters, `FileSink` and `FsStorage`, reaches the disk | No kill shows it. `attack kills` and `attack barriers` see that the call was made at the seam, and what the kernel holds survives a kill whether or not it was synced; `attack sim` and `attack power` put simulated files in the place of the adapters. An adapter whose `sync` does nothing passes all four. `tests/sync-calls.rs` (§11.3) shows that the system calls are made, on the right files and in the right order; what a drive does with them is not attacked |
| — | A manifest damaged on disk is refused by every command | Held by tests and by no suite, since each suite runs over manifests the program wrote. The tests invert every bit of a manifest under the reader (`NC-GYM-CARD-WORLD-325`) and hold the refusal by `run` and the commands of §2 that read a manifest (`NC-GYM-CARD-ENGINE-RUN-187`, `NC-GYM-CARD-WORLD-327`, `332` to `337`). Not held for the internal `card-year life --raw`, which makes no start check |
| — | A second power cut in a life that recovers from a first one | `power` cuts restarted runs, but each restarts from a stopped run whose files are whole, with a tail in the sinks. No case cuts twice, so none recovers from a half-written image and is cut again |
| — | The suite `power` alone shows that the model of §6.4 forgets what a disk may forget | A model in which a sync of one file makes every file durable, or in which image writes, started writeback or a truncation are durable at once, passes the suite, some of them even with an engine that never syncs the DLQ or skips the sync before the rename. Tests of the model catch each of these; the suite's own counts catch only a model that makes every cut of one kind harmless |
| — | A stall of a sink in `sim` is one that held records back | The suite takes the number of records handed out during a stall from the stall itself and counts only the best stall for each sink and length. Whether records are handed out during a stall depends on scheduling, so most stalls of a run can pass without having held anything |
| — | A run that resumes from an image that is not on the disk survives a power cut | Shown for an image whose closing sync failed, or was never made because of a kill: `survives-the-cut` (§6.6), over one stream, up to its end and for cuts that lose every unsynced effect. **False** for an image whose directory sync failed, on files in memory where no later sync brings its name back (`BREAKS.md`, B-072, open): both images can be lost during the third commit after the restart and during every second one after it, for as long as the run lasts, and again in the next run when the run ends on the image without a name. The case sees the third and the fifth commit of one run and no next run. The engine assumes of the file systems that state LLD §5.1 names that a later directory sync covers a failed one, and nothing here tests that assumption |
| — | A storage error is handled wherever the program touches a file | Attacked for the storage seam and the two sinks. Calls of a sink after the failed call are not judged. Not attacked: an ingress that fails to read, the calls `start` makes past the wrappers (its look at the images, the creation of the sinks, the locks, the end checks) when they run on real files, `epochs.tsv` and `images/`, and the export and `digest.txt` |
| — | `FileSink` and `FsStorage` pass on an `EIO` of a sync of a regular file | Not attacked. `/dev/full` shows that they pass on the error of a sync that cannot be made, and `tests/sync-calls.rs` that the call is made. A failed `sync_file_range` is ignored inside `FsStorage` and `FileSink`, as their source says; no case makes it fail there |
| — | Two storage errors in one run, or an error in the run that recovers from one | No case has a second error of another kind or a second failed life. Only the creation of the sinks is tested after up to three starts that failed, were killed or lost their power, on files in memory (`NC-GYM-CARD-ENGINE-RUN-194`) |
| — | A run that follows a `--fresh` whose directory sync failed survives a power cut | **False**, on files in memory (`BREAKS.md`, B-095, open): the removal of the old images may never reach the disk, since a failed sync leaves it counted as written and the next sync holds only the new names of the sinks. A second `--fresh` that reports success does not help: it finds nothing left to remove. The same happens without a failed `--fresh` when one is killed before its sync and the directory sync of the next start then fails. A power cut before the second commit of the new run brings back an old image of a late epoch beside the new, short sinks. The restart refuses with `NC-E-SINK-SHORT`, and only a `--fresh` after the power cut goes on. A test holds the first of these ways and passes while at least one cut loses; the other two have none |
| — | The first life of a case of `attack engine` is sound in every respect | Not judged. Of a first life that is told to stop at an epoch the suite checks only that its newest image has that epoch. A pass therefore shows what the engine and `run` do with the directory that life left; that the directory was right shows only where the case goes on to compare digests or the oracle's answer, and not where it ends in a refusal |
| — | Every known defect that a suite should catch has a mutant | **False**. Two have none: a restart that sets `LEDGER.payments_window` to 0, and a settlement index that forgets the approvals it has noted at a TICK that is not effective |
| — | Whatever panics inside `card-year attack` becomes a failed case | **False** outside the cases. A panic while `matrix` prepares a stream ends the command with exit 101 and no report, and no later suite runs; an error at the same place fails the cases of that stream |
| — | Every guard that turns a panicking case into a failed one has a test | **False** for four of them: those around the processes of `matrix`, around `determinism`, around `engine` and around `invariants`. With these guards removed no test fails |
| — | A cell of `matrix` proves which topology the engine ran with | The cell compares what `run` noted beside its calls of the engine's builder. With a builder call removed and the note kept the suite passes; tests of `run::assemble` fail, so the repository holds it and the suite alone does not |
| — | The test that `determinism` runs its cases through the pool can fail for every way of not doing so | It reads the source text and is met by any line that calls the pool in that module |
| — | A revision with no `+` names a tree without a change | It holds for a change of a file's size, a new file and a removed one. An edit that keeps the size, made within seconds of Git's last look at the file, can be missed on a machine whose clock steps back, because Git compares sizes and times first |
| — | A kill run is safe when its parent is killed | No suite kills a parent; `kills` and `external` kill lives. Tests kill the parent of a run over `short` and repeat the command, at a few chosen moments and not over a schedule |
| — | A process that outlives a killed `attack` ends soon | **False** outside the lives of `kills` and `barriers`. What the other suites start, such as the `card-year run` of `matrix`, a life of `external` or the `cargo` of `mutants`, runs to its own end. The next command of the suite waits for it, at most 60 seconds, and then counts the suite as not done. A process of N11(a) that waits at its pause point has no end of its own: `attack engine` stays not done until somebody ends that process |
| — | A killed `cargo test` leaves nothing that disturbs the next one | **False**. The tests call the suites as functions and empty their scratch directories themselves, without looking at a lock. Only the directory of a kill run is looked at there |
| — | A slow machine never fails a suite | **False**. A life of `kills` or `barriers` fails when one stretch in which it writes nothing gets longer than its quiet limit (§5.1). The other processes have a limit on their whole duration (§15). No suite makes the machine slow; for lives a test uses one that is slow and moves |
| — | A life that never ends is stopped | **False** for one that keeps changing files without getting on. It counts as moving |
| — | A command whose standard output is closed (`>&-`) says so | **False**. It exits as if its output had been read. The runtime has put `/dev/null`, open for reading and writing, in the place of the closed descriptor, and many callers pass exactly that to discard output. Only code that runs before the runtime could see the difference, and the package allows no such code. No suite starts a command without a standard output; a test does |
| — | A run that gets no thread ends in a named refusal | **False** in one moment. The check before the pipeline is built refuses by name (`../engine/engine-design.md` §5.4). When the system refuses between that check and the engine's own start, the engine panics and the command exits 101. Another process of the user can take the last thread, and at a limit of exactly the threads the run needs the check itself can cause it, because the kernel counts a joined thread for a moment longer: in 27 of 2,000 trials of a small program the same number of threads could not be started again at once. No suite starts a run under a limit on threads; tests do |
| — | A run that gets no memory ends in a named refusal | **False** beyond the check of the same section. That check asks for a lower bound of the need, so a process that has more than the bound and less than the need aborts (exit 134 in a shell), and the kernel kills one that writes more than a machine or a container has. Under `--fresh` the old results are gone by then. The check itself can abort where the memory left suffices for a thread's stack and not for what the runtime sets up in a thread, a window of some 30 KiB in one sweep; nothing has been changed then. The generator, the oracle's lists, the growth of the results at the end of a run and the address space the allocator sets aside for each thread are in no sum. A process with too little memory even to begin aborts too, or is not loaded. No suite starts a run under a limit on memory; tests do |
| — | A run that meets a file-size limit (`ulimit -f`) ends in a named refusal | **False**. The kernel ends the process with SIGXFSZ, without a message, unless the caller has set that signal to be ignored. To the run this is a kill like any other, and a test resumes from it; no suite uses that signal |
| — | More than two processes on one directory, or two that run different streams | N11 starts two on one stream |
| — | The start checks hold when another program changes the run directory while `start` holds its lock | **False** (`BREAKS.md`, B-013, open). The lock keeps out only programs that take it. A program that exchanges the stream or the images between the checks and the run gets past them, and no suite does this. Before every push to a sink and before every commit `start` finds a sink of another length, so no image counts a part of a sink that had been lengthened or shortened, and no run fills up a shortened one, also when it is killed later. One moment is left: a sink that is cut below the count of the last image between the comparison and the write of one push, under a run that dies before its next commit. The comparison at the end of `run` (§2.2, step 5) finds a changed ingress, manifest or directory, a sink of another length and an export of another state than the last commit, when they are still there as it is made. A run that found one leaves a mark, and the next one refuses. It finds nothing that was put back in time, nothing that is changed later, and no changed byte in a sink of the right length, at a commit, at the end or at the next start. An ingress that is changed under a run which is then killed, and put back before the next start, leaves images of a state that no stream has, and nothing finds it. Tests of the leaf hold it; no suite changes a file under a run |
| — | A run directory that is moved away while its run is alive, with another put in its place, is safe | **False**. The run reaches its files by their path and goes on in the directory that took the place; it refuses at its end, and by then it may have overwritten the files there |
| — | A lock file that is removed by hand still keeps the second command out | **False** for `command.lock` before and after the pipeline runs: a second command is let in while the first writes its results, and the digest of the first can then be wrong without a word |
| — | A run directory holds only what this program put there | Not attacked. No suite gives `run` a FIFO, a link or a foreign file, or lists the files after a refusal; tests of the leaf do. The kind of a file is judged before it is opened, so one that is exchanged in between is not noticed. The rule holds for `run`, and for `epochs.tsv` in every command that reads it. A FIFO at the name of a savepoint file or a kept image can still hold `export`, `check`, `report` or `compare` for ever, and one at the name of a sink `compare` |
| — | The order of due test and cycle close within one day | No stream shows it, since no due day is a cycle day. The two settlement halves are tested directly on tables that no stream produces |
| — | Metamorphic relations: reordering unrelated accounts, scaling every amount | The generator keeps existing accounts' purchases when accounts are added, but no suite uses the relation |
| — | The late fee and the owed payment numbers under storage faults, lost writes, failed calls, exhaustive kills, the engine attacks and kills from outside | `sim`, `power`, `errors`, `barriers`, `engine` and `external` run no version-3 stream, and `matrix` and `determinism` run one from the scale `release` on, so none in the merge gate. A commit does not look at what a slot means, but these suites do not show it for the fee fields and for `payments_owed`. `matrix` and `determinism` run `fees`, in which `payments_owed` is 0 throughout. `kills` runs F0, which has no payment, so no kill meets a set bit either |
| — | `Settlement` allocates no heap memory while it charges a late fee | **Not attacked** at versions 3 and 4: the streams of §11.4 have the rules versions 1, 2, 5 to 16, 20 and 21. In those from version 5 on no check asks that a measured step charged one |
| — | Seeded kills over a stream with `rules_version = 3` | None. `F0-aimed` and the fixed plans over the stream of F0 are the only kills at version 3, and that stream has one account that is charged. Late fees meet seeded kills in the version-4 stream `expiry` alone, from the scale `release` on |
| — | Late fees over a full-size year | `fees` is small, and `year` is a version-2 stream |
| — | The invariants notice a wrong mark together with the fee that belongs to it | **False** where V20 is silent (§8): V24 and V25 take the mark as given. The comparison with the oracle finds it, and F13 states the values for one such case |
| — | The expiry under storage faults, lost writes, failed calls, exhaustive kills, the engine attacks and kills from outside | `sim`, `power`, `errors`, `barriers`, `engine` and `external` run no version-4 stream, and `matrix` and `determinism` run one from the scale `release` on, so none in the merge gate. A commit does not look at what a slot means, but these suites do not show it for an expired approval |
| — | `Settlement` allocates no heap memory while it looks for holds at their end | **Not attacked** at version 4: the streams of §11.4 have the rules versions 1, 2, 5 to 16, 20 and 21. In those from version 5 on no check asks that a measured step ended one |
| — | The cost of looking at every approval once a day, over a full-size year | **Not measured**. `expiry` is small, and `year` is a version-2 stream |
| — | The invariants notice every wrong expiry | **False**, shown by the test of §8 for eight kinds: a hold that ends at a step that closes no day, an expiry before the posting, the end of the closed day in the place of the step's second, one hold per account and step at a step off midnight, a wrong `settled_s` at the expiry and at a late clearing, and a late clearing without `OVER_CLEARED` or without its count. The comparison with the oracle finds each, and the expiry cases state the values |
| — | A generated stream has a step off midnight that closes a day | **Not claimed**. `expiry` has a TICK at every midnight, and `hostile-expiry` loses one only where a mutation damages or drops it. That the second of the step decides, and that one such step ends several holds of an account, is attacked by L31 alone |
| — | A look for expiries that remembers a bounded number of holds is found | **Not attacked**. No version-4 stream has more than 24 × 256 approvals |
| — | A well-formed stream shows anything about a clearing after an expiry | **False**: the world leaf refuses a term shorter than the longest lag. Only mutated streams and streams written by hand hold one |
| — | A change of version under storage faults, lost writes, failed calls, exhaustive kills and kills from outside | **Not attacked**. `sim`, `power`, `errors`, `barriers`, `engine` and `external` run no version-5 stream. The kills of `change` fall while a life reads, in the commit of `E`, in the restore of `E` and after a later commit, once each over a stream |
| — | A changed run in other topologies | **Not attacked**. Every life of a comparison has the default topology, because its arguments have to be equal. `matrix` runs `limits` with version 5 throughout |
| — | The invariants notice every wrong request limit | **False**, shown by the test of §8 for six kinds. The comparison with the oracle finds each, and the limit cases state the values |
| — | A table alone shows that the limit was in force at the right time | **False**. A run that goes back to version 4 after a limit was set keeps the limit in its table and enforces none (run N5). Judged by version 5, such a table violates none of VL1 to VL4. In a run directory it is judged by the version of the life that committed it, and V13 reports the bytes of the limit |
| — | A request limit agrees with the rules of a card network or an issuer | Not claimed. It is a house rule (`../rules/mid-year-rule-design.md` §11) |
| — | The cost of the fourth operator | **Not measured**. P1 to P5 run over `slice` and `year`, which have three. P6 runs with four, over another stream, and is compared with nothing that has three |
| — | A well-formed run shows that the network's counters survive a stop | **False** at version 6. Every CHECKPOINT of a well-formed stream follows the reset at midnight, so every image has counters of 0. At version 17 the block of an outage goes on over midnight, and the images hold it (§27). The claim rests on S41 and S64. `standin-noon` adds little to it (§3) |
| — | Both the issuer and the network answer one request | **Excluded by construction below version 17, not attacked there**; at version 17 it is attacked (§27). A request has one answer time, and one comparison decides who answers. No clock runs, and no message is under way. A copy of the request with another answer time is a repeat and tests that (`../rules/stand-in-design.md` §10) |
| — | A lost advice is noticed | **False** until a clearing comes. Until then, and without one to the end, the approval looks like one whose advice is on its way. The line `advices` counts both, as items that are open and that somebody would have to look for |
| — | The invariants notice every wrong answer of the network | **False**, shown by the test of §8. The comparison with the oracle finds each, and the stand-in cases state the values |
| — | Legs of an approval by the network that disagree, or a record leg that never comes, are counted | **False**. `recon_breaks` covers the issuer's own approvals |
| — | Stand-in under storage faults, lost writes, failed calls, exhaustive kills and kills from outside | **Not attacked**. `sim`, `power`, `errors`, `barriers`, `engine` and `external` run no version-6 stream |
| — | A program that puts back the bytes in which two versions differ is found | **False**. Its tables are those of the older version, and nothing but its source tells them apart (`../rules/year-change-design.md` §10) |
| — | A program that levels the network's numbers at every TICK is found | **False** as long as it loses nothing: its bytes are the right ones. A program that levels so and loses the number at a restart is found over J24's kind of stream only while a barrier stands before the next TICK (§9.9) |
| — | A generated year shows what the levelling is for | **False**. No well-formed stream repeats a request, so an account that is never levelled answers every request rightly. The wrong number stands in the table, where the comparison finds it. The wrong answer is shown by J02, J03 and J12 |
| — | A changed year under storage faults, lost writes, failed calls, exhaustive kills and kills from outside | **Not attacked**. `sim`, `power`, `errors`, `barriers`, `engine` and `external` run none. The command that makes the second directory is killed at each of its calls (§9.9) |
| — | Timer, limits and advice agree with the rules of a card network | Not claimed. They are house rules (`../rules/stand-in-design.md` §13, §14) |
| — | The term agrees with the rules of a card network | Not claimed. It is a house rule (`../rules/approval-life-design.md` §8) |
| — | The year-to-date total on every statement line | Attacked only where §10.3 of the rules leaf states a total. No slot holds it, so neither the oracle nor an invariant judges it elsewhere |

A row leaves this table in the change that adds its attack. No other document or summary states one of these claims as holding.

## 14. How a pass could mean nothing, and what prevents it

| Id | The empty pass | Prevention |
|---|---|---|
| X1 | Recovery ignored the savepoint and replayed from record 0; the digests agree | Resume offset and first epoch checked after every kill (§5.5), also for kills from outside (§5.7); `last_seek` in the sweeps (§6); a mutant that deletes the savepoint (§11.2) |
| X2 | A planned kill never happened, or a class always turned into another | Planned and landed counts must be equal; signal 9 and the evidence file are required for each; landed kills are summed per actual class (§5.5) |
| X3 | "Survives a crash" is read as "survives power loss" | Claims say `kill -9`; lost unsynced writes are attacked in a model and named as such (§6.4, §13.2) |
| X4 | Only a first run is ever killed, never a recovery | Up to `M` kills per run, a `restore` class, and a second kill in every exhaustive case (§5.3, §5.6) |
| X5 | Kills land only inside a commit, at a few epochs, in one topology | Six classes over every seam and a drawn topology per life in the seeded schedule (§5.3); every commit call in the exhaustive kills, which run in the default topology (§5.6) |
| X6 | Outputs are empty, or lack the interesting cases | The coverage floor, for payments the cases of §9.3, and `hostile` streams in every suite that touches the DLQ; `dense` where size matters (§3) |
| X7 | The engine is compared only with itself | Committed goldens, an oracle without shared code, invariants (§7 to §9) |
| X8 | Records after the last CHECKPOINT are in egress but not in the export | `start` refuses such a stream, and `run` checks the export's cursors (§2.2) |
| X9 | Planned faults did not land | Landed counts per kind are compared with the plan and must not be zero (§1.3); in `attack barriers` the file is read after each killed write (§5.6) |
| X10 | The garbage tail always has one shape | Seeded lengths and content, partial records included (§5.3) |
| X11 | A check is made only under a condition that never holds, and reports no failure | Evaluated counts per assertion with a floor (§1.3) |
| X12 | Most planned kills come after the process has finished | Not landed is counted apart; in §5 it fails the run, in §5.7 the kill is drawn again up to a bound |
| X13 | No allocation is counted because the counter is blind, an operator ran outside it, or something other than the card year's pipeline ran | The counter's check at the start of every run of cases, the defective subjects, record and TICK counts, and outputs equal to those of `assemble` (§11.4) |
| X14 | "Every barrier" of a long stream was only some of them, or the images compared came from another run than the outputs | A required number of savepoints written down for each world set; the header of every image must be the one of the run whose outputs are compared (§9.2) |
| X15 | An injected error never reached the run, or the run ended because of another error | An error lands only when the wrapper returned it; the run must end with that error's text; counts for each pair of call and error, in one stage and in several (§6.6). Runs that swallow a failed sync, or commit after a failed write, are handed to the suite and must fail it by the name of the assertion |
| X16 | A changed run never changed: both parts applied version 5, or the second began again at record 0 | The version in a life record is read from the constants the operators were built with; the record names the restored epoch, the table and the first position; N4 has to dead-letter the limit; the test on the assembled chain (§9.7). A program that lies in its record is not found (§13.2) |
| X17 | The runs are equal because nothing in the stream depended on the state carried over, or because a check cannot fail | The floors of `../rules/mid-year-rule-specs.md`, without which the result is *incomplete*, and the runs N1 to N5, each of which must differ in a decision |
| X18 | A kill of a comparison was an orderly stop, or fell where nothing was at stake | It counts only when it cut a life short by the evidence of the life, its parent and the next restore; the last kill falls after a barrier with a count above 0 (§9.7) |
| X19 | A kill between an approval and its advice, or at a counter, fell where both books were empty | The image the next life begins with is read: it must hold a counter above 0 and a waiting approval in the aimed runs, and each of the two must occur over the seeded ones (§9.8, §3) |
| X20 | A changed year never changed, or changed where nothing was at stake: the first part applied the newer version, the levelling had nothing to level, or the program that loses the number was repaired by the next TICK | A stream with a witness for each pair, over which the planted program that applies the newer version throughout is found at `E`; an account without a request after `E`; a planted program that loses the number, found at a barrier after a restart; the floors of `SWITCH-091`, without which the result is *incomplete* (§9.9) |

## 15. Tiers

| Tier | Runs | Build | Time limit on the reference machine |
|---|---|---|---|
| Fast | `cargo test -p nc-gym-card -p nc-gym-card-oracle`, the gate line of `AGENTS.md`: every suite but `external` and `mutants` at scale `fast`, the self-tests of §8, §9 and §11.1, and the test binaries of §11.3 and §11.4 | debug | 5 minutes |
| Release | `cargo run --release -p nc-gym-card -- attack all`, then the world leaf's tests of scale `release` and the cases of §11.4: `cargo test --release -p nc-gym-card scale_release -- --ignored` | release | 15 minutes |
| Long | `cargo run --release -p nc-gym-card -- attack all external --scale long`, then `attack mutants` | release | 2 hours |

- **Each suite runs its cases on a pool of threads**, one per available core, because Cargo runs test binaries one after another. A case has its own directory or its own in-memory world, so cases share nothing. Kills from outside run one at a time, since their landing depends on load. Mutants are tried one after another in their one copy, and the schedule over `year` and the cases of N11 run alone.
- The limits are budgets for the suite's size, not measurements and not requirements with a test. A tier that exceeds its limit is reduced in scale or work moves to the next tier; no suite is dropped, and the coverage counts of §5.5 and §6.5 still have to be met.
- A test that belongs to the scale `release` and to no suite, such as those on the world set `year`, is marked `ignore` and has `scale_release` in its name. So the fast tier passes over it and the release tier selects it, without the tests that are ignored for another reason.
- The fast tier is the merge gate. The release and long tiers run before a line is recorded in `RESULTS.md`.
- The tests of the suites are in the files `gym/card-year/tests/proof-*.rs`, each for one suite or a few related ones, and beside the modules in `src/proof/`. Those that need a process start the binary through `CARGO_BIN_EXE_card-year`. Scratch is under `CARGO_TARGET_TMPDIR`.
- A life of `kills` or `barriers` may take as long as it needs: it is stopped only when nothing in its run directory changes for the quiet limit of §5.1.
- The other processes that a suite starts, those of `matrix`, `determinism`, `sim`, `engine`, `external`, `mutants` and the payment cases of `oracle`, have a limit on their whole duration, and those of `invariants` have none. The limit bounds hangs, but a machine that is slow enough makes a sound process exceed it, and the suite then fails without a defect. Delays decide where a kill lands only in `external`.
- One test of the fast tier needs a bind mount: `export_knows_a_directory_again_at_another_path` (§2.1). It makes the mount in a user and mount namespace of its own, for which the host needs the programs `unshare` and `mount` and a kernel that lets an ordinary user make such a namespace. The test first tries a mount without `card-year`. Where that fails, it prints `mount test unavailable: <reason>` to standard error, past the capture of test output, and checks nothing. Cargo still prints `ok` for the test and counts it as passed, so a run of the gate shows what §2.1 holds of bind mounts only if that line is absent.
- The numbers of kill schedules and of kills in each, the step between torn header lengths, the number of mixed power cuts and the floors of conditional assertions are in the tables of `src/proof/scale.rs`. The streams, the epochs and the bit flips of a scale stand in the module of the suite.

## Decisions & Alternatives

| Decision | Chosen | Rejected | Why |
|---|---|---|---|
| **How a seeded kill is delivered** | The process kills itself with `SIGKILL` at a planned call of a public seam | Kills from outside after a seeded delay; the `fault-inject` points of `nanocrick-core` | A delay is seeded but its landing depends on the machine, so nobody can replay it. The named points need a special build and cover only the savepoint commit. A wrapper reaches every storage, source, sink and tick call in the normal binary. |
| **How the real sync calls are seen** | A test binary that defines `fdatasync` and `fsync` itself (§11.3), with `unsafe` in that one test file | A cargo feature that compiles an interposer into the library | A feature that is off by default is not in the merge gate, and one that is on would put the interposer into the product. |
| **A host that allows no bind mount to the tests** | The test prints that it is unavailable, with the reason, where Cargo does not capture it, and checks nothing (§15) | Failing; `#[ignore]` with a named command; a test target with a harness of its own | Many containers and some distributions refuse user namespaces to an ordinary user, and a failure there would keep every branch from passing its gate. An ignored test would not run in the gate of a host that does allow the mount. Cargo's harness has no result between `ok` and `FAILED` that a running test can choose; a harness of its own could count the test as unavailable, but it is a second test runner to keep for one test. |
| **How allocations are seen** | A test binary with a counting global allocator (§11.4), and `unsafe` in that one test file | Repairing the text scan of the engine leaf alone; a suite of `card-year attack` | A scan knows only the ways to allocate that somebody listed, and does not look into functions of the standard library. A suite would put the counting allocator into the product, and every measurement of §12.3 would run on it. |
| **Where allocations are counted** | Inside each call, on the calling thread | On every stage thread from its first operator call on, as the engine's own test does | The threads also run the engine, whose buffers grow at first and which may allocate at a commit. A count over the thread needs a warm-up, and the first calls would go unmeasured. |
| **Pipeline of the allocation test** | The builder calls made a second time in the test, held to the outputs of `assemble` | A parameter of `assemble` that wraps operators | A seam for operators in `assemble` would let any caller change the rules. Equal outputs show that the copy computes the same; a wrapper in `assemble` that only allocates leaves no trace in them (§13.2). |
| **When the counter is checked** | At the start of every run of cases, in either build | A test of its own | `--ignored` would pass over such a test at the scale `release`, where the optimiser may remove an allocation and the counter would be trusted unseen. |
| **Number of allocations in a finding** | The operator's or the handler's total over the case | Those of the first call that allocated | The total tells an allocation per record from a single one. |
| **Where a finding places the first allocation** | Ingress position, or the TICK's id | The ordinal of the call | The same record is in another call at another partition or with verification. A position is found again in the stream. |
| **Reference run of an allocation case** | `assemble` in the case's own topology | One run per stream in the default topology | That the output does not depend on the topology is what §7 attacks. Here the question is only whether the test built the same pipeline. |
| **What a defective subject of §11.4 must give** | Exactly the findings of its row | At least those | A subject that also upsets something else would not show which assertion caught it. |
| **Releases of memory in the allocation test** | Not counted | Counted like requests | The requirements speak of allocating. An operator that releases what it allocated has been counted already. |
| **The first commit after a restart** | A commit kind of its own, `replacement`, counted and attacked apart from a creation | One kind for both, since they make the same calls | It is the only commit whose `rename` takes the place of an image. A suite that met only creations over a missing file would not have tried it. |
| **Kill coordinates** | Class, epoch and index within that epoch, all known when the call starts | One global operation index; recognising a commit by the calls that follow its first `sync` | A restarted life has a different operation sequence from the first, so a global index could fall past its end. A kill at the first call of a commit cannot wait for the second. |
| **Index past the end of a commit or restore** | Lands on the next seam call | Knowing the engine's exact call counts; redrawing | Hard-coded counts would break with any engine change, and a redraw would make the schedule depend on them. |
| **What a plan holds** | Resolved values, with the topology and the tails of the life; the kill list prints plans | The raw draws, with class, epoch, index and tear only | A resolved plan replays one break without the schedule around it, and still means the same when the drawing rules change. Topology and tail can be the cause of a break. |
| **Plan whose fields do not fit its class** | A usage error, exit 64 | Accepting the plan and reporting that it did not land | A typing error would look like an engine that survived a kill that never happened. |
| **Limits of a plan** | Refused with exit 64 when the command line is read | Leaving them to the life, which refuses a topology it cannot run | A life refuses only after the reference run, and the parent would report a kill that did not land. A tail length is used by the parent itself, which cannot allocate 2^64 bytes. |
| **Whose garbage tail** | The tail before a start is drawn by, and listed with, the life about to start | The life just killed | It is an input of the life that must survive it, so that life's plan is complete. |
| **Epoch installed but not closed at a kill** | The next life writes its line, copies its image and checks its invariants at the end of its restore, from the restored header | No line; a line written before the installing call | Without it, the barrier most worth checking would be skipped, or a correct run would fail the comparison of epochs. A line written before would claim a commit that may not happen. |
| **Epoch numbers** | The ordinal in the list of CHECKPOINTs that pass host validation; the oracle gives the list for a stream that is not well formed | The `sequence_id`; the manifest's count less the mutations known to spoil a CHECKPOINT | In a mutated stream the ids have gaps, and what a mutation does to a record is a matter of the rules, not of the manifest. |
| **Barriers an edited stream must deliver** | As many as its manifest's `records_checkpoint`, when that is the count of a well-formed base | Taking the oracle's list for every stream that is not well formed | The oracle predicts correctly that a forged CHECKPOINT silences all later ones. Agreement with it would let N3 pass. In a stream derived from a mutated one the loss of a barrier is intended, so its count promises nothing. |
| **Values `start` is told to expect** | From the manifest for a well-formed stream, from the oracle otherwise; the last epoch of a stream edited with a well-formed base's counts from the manifest | The oracle for every stream | A plain run then needs no second model. The generator took the manifest's number of approvals from the oracle, so the evidence is the same. |
| **TICKs a kill can aim at** | Those that pass host validation | Every TICK record | A rejected TICK never reaches the handler, so a kill aimed at it would not land. |
| **Stream that disagrees with its manifest or with the parameters given** | `run` refuses with 65 | `run` generates the stream again | A run in progress must not lose its input, and no command replaces a finished stream. |
| **Locks** | `lock` for the process that runs a pipeline, `command.lock` for the command the user started | One file for both; `command.lock` alone | One file would make a command refuse its own `start`. `command.lock` alone would leave a run started by other code unprotected. |
| **Unfinished stream files without a manifest** | Replaced by the world the flags name, the default world included | Refusing until the user names a world | The manifest is written last, so without it nothing finished is lost. A refusal would need a rule for guessing which world was meant. |
| **Base of a mutated fixture** | Generated into `base/` of the target and kept | The default directory of the base fixture; a scratch directory removed afterwards | Two commands on different directories would meet in a shared base, at its lock or in its files. Kept, the base shows what was mutated and need not be made twice. |
| **What `mutate` locks** | Its target | Base and target | It changes nothing in the base, and a base changed meanwhile fails its hash. |
| **Which state `export`, `check` and `report` take** | The newest valid image, if `epochs.tsv` records it last with the same header; else a refusal, or for `check` and `report` of an older image their text and exit 1 | The newest valid image with a warning; the image of the last recorded epoch when a later one exists | A script reads the exit code and the file, not a warning. An export that replaces a right one with an older state cannot be told from a right one afterwards. |
| **Image installed, line not yet written** | Refused; the message names `run` | Taking such an image when the other savepoint file is the last epoch recorded | A kill leaves this state only between two calls, and the next `run` ends it. The same picture results from an `epochs.tsv` that lost its last lines. |
| **`check` and `report` beside a run that is alive** | `epochs.tsv` read before and after the images, five tries, then 75 | Taking `command.lock`; one reading | A lock would keep `run` out while somebody looks. One reading calls a sound run broken whenever a commit falls between two reads. |
| **A line that disagrees with its header** | Malformed for every reader | Trusting the header alone; comparing only in `export` and `check` | The fields and the header are written from one value, so a difference is damage. Which of the two is right cannot be told. |
| **Order of refusals** | `epochs.tsv` before the sinks; the header against the manifest before memory is asked for | The order in which files happen to be read | A directory with two faults gets one answer, and the cheaper question comes first. |
| **An older state on request** | `--epoch ID` | A flag that means "the older of the two files" | The user names what is wanted and the output repeats it. Which file is the older one depends on restarts and damage. |
| **Temporary name of an export** | Its own name, made with "must not exist" | `FILE.tmp`; the engine's `savepoint::export`, which uses that name | `FILE.tmp` can be a file of the user, a link to the stream, or the temporary file of another export. |
| **What `--out` may not replace** | Every name that a run directory reaches (§2.1): one search over names, through links and directories alike | Following the names at the top of the run directory alone; following links but not listing the directories they lead to; comparing paths | A kept image that a link leads to is still the only copy of that image, however many links and linked directories lie between. An export replaces one name in one directory, so the search collects the names that the run is read through. It does not find a run that nothing leads to (§13.2). The search reads directories only, a few hundred entries for a year with every image kept. |
| **Mounts and links of `/proc` in the search of `--out`** | The search goes by the text of paths; where a mount gives a second path, or the text leads elsewhere than the system goes, nothing is promised (§2.1) | Reading the mount table and searching each directory from all of its paths; listing a directory once for each path that the search meets; ending with 74 where the directory found for `DIR` is not the one the system opens | The mount table would make this one command follow mounts as the system does: other namespaces, the layers of an overlay and mounts of single files included, and it can change during the search. The two smaller checks each close a part: the first, runs that go through both mounts, but not a mount that nothing in the search names; the second, `DIR` itself, but not a link in it. The limit would have to be stated all the same, and with exceptions it is harder to apply than without. |
| **A link from a run directory to a directory that holds the run** | Listed like any other, so all of it is reached | Protecting the directory without listing it; leaving such links out | A link in that directory can lead to the only copy of a file as well as any other. A link to a very large directory makes the search long; `export` without `--out` makes none. |
| **`DIR` inside another run directory** | The names in `DIR` are excepted for that run only where it finds `DIR` as an entry of a directory it lists | Excepting them wherever `DIR` lies in the other run; no exception | A kill run keeps whole runs in `reference/` and `killed/`, and each has to be able to take an export of its own under a free name. A run directory that stands in the place of another run's `images/` holds that run's kept images, the only copies, and an export under the name of one would pass for its epoch. Of these places a command leaves an image only in `compare.tmp/`, when `compare` is killed, and that is scratch. A refusal costs no more than the choice of another `FILE`. |
| **A place the search cannot read** | The command ends with 74 | Going on with what can be read; a warning | What cannot be read may lead to `FILE`, and a kept image that was replaced cannot be made good by a warning. |
| **`--out` into another run directory** | Refused by name, that run's `export.bin` included | Taking that directory's `command.lock` and writing | The file would belong to neither run. |
| **Image without a run tag in `report`, `check` and `compare`** | Accepted, with a line that says so | Refused, as `start` does | Nothing is continued from it here, so no stream can be mixed with another, and the first barriers of some streams could not be examined otherwise. |
| **Evidence the probe cannot write** | The process exits with 74 inside the seam call | An error returned through the seam; a flag read when the run has ended | An error would pass for one of the engine's files and be handled by the engine. A flag lets the run commit epochs that nobody recorded. |
| **Standard output that cannot be written** | Found by a write of zero bytes to a duplicate, before the work | The result of the first real write; the access mode in `/proc/self/fdinfo` | Rust's standard output reports success when the descriptor refuses a write as not open for writing, so the first real write shows nothing. A write of zero bytes asks the kernel itself and leaves no trace in a file or a pipe. |
| **Standard output that was closed** | Treated as `/dev/null` | Refusing `/dev/null` when it is open for reading and writing; a function that runs before Rust's runtime | The refusal would hit every caller that discards output through such a descriptor, as Python's `subprocess.DEVNULL` does. The function needs an attribute that the compiler counts as unsafe code. |
| **Starting over** | An explicit `--fresh`, which removes results and evidence and keeps the stream and past kill runs | Telling the user which files to delete; starting over when the guard fires | A list of files is easy to get half right, and half right is what the guard refuses. Doing it unasked would delete complete outputs. |
| **Something foreign in `images/`, `compare.tmp/` or the directory of a kill run that a command would remove** | Refused, with its name | Leaving it and removing the rest; removing the directories with all they hold | A name such as `images/` is common, and `--dir` may point at a directory that never held a run. Leaving it would keep a directory the run then writes into beside files nobody expected there. |
| **World that cannot be made** | Found before the directory is created, by the same pre-pass that the generator makes again | Left to the generator; removing the directory and lock file after the refusal | A refusal of the command line should leave no trace, and removing a lock file that another command may have opened breaks the lock. Given up: the pre-pass runs twice for a new stream. |
| **A directory whose files were changed under a run** | A line `changed` in `epochs.tsv`, refused by every command that reads the file, by `export`, `check` and `report` once they have an image to speak of (§2) | A message that advises `--fresh`; a file of its own | The next plain `run` would resume over the damage and print a wrong digest with exit 0. `epochs.tsv` is the record of what happened in the directory, and `--fresh` removes it anyway. |
| **When the files are compared with what the run wrote** | After the digest's text is made, before it is printed | When `start` returns | What is changed while the export is written and the files are read would enter the digest unseen. |
| **Whose counts an edited manifest carries** | Decided by `records_checkpoint = D + 1` and a well-formed base | Trusting the count of every edited stream; a further line in the manifest | A count of the file is no epoch id once a CHECKPOINT is missing, and a correct run would fail. A further line would change the manifest's text form for a question the dates already answer. |
| **Counts in the manifest of an altered stream** | The base's; only length, hash and kind are new | Those of the altered file | The old counts are what shows that a barrier is missing. |
| **Small stream for suites with many runs** | `short`, generated with its own parameters, and mutated like `golden` | A cut of `golden` and of `hostile` after an early CHECKPOINT | A cut holds a statement only as early as the drawn cycle days allow, keeps the full table size, and has a manifest of kind `edited`. Eight days with early cycle days give a small well-formed stream that ends as every other does. |
| **What R2 covers** | The savepoint pair, and "resumes from the newest valid image" | All storage, and "never loses a committed epoch" | Damage to a committed sink passes unnoticed at resume, so the wider claim is false. An epoch whose image was damaged is recomputed, not kept. |
| **What a kill run compares with** | A reference run made by the same command, plus every epoch line | A digest stored by an earlier run | The stored digest might come from another build. The reference also supplies the record offsets the plan needs. The cost is a second run. |
| **Bit flips in a kill run** | None; bit flips are attacked separately | Mixing flips into the kill schedule | With one valid image left, a flip must make the engine refuse. That is correct behavior and would end the run without a digest. |
| **Digest contents** | Egress, DLQ and export, each preceded by its length, under a version line | Hashing the three hashes; adding the ingress; hashing the image files | One pass over bytes is easy to reproduce with other tools. The input has its own hash, and the run tag ties the export to it. Which of the two files holds which epoch depends on restart history, so the pair is not comparable. |
| **Seeds of streams on the command line** | 16 hexadecimal digits, as in the manifest | Decimal, like `--kill-seed` | A seed can be copied from a manifest into a command and back. A kill seed stands in no manifest. |
| **Name of the default directory** | World or fixture name and a hash of the parameters | The stream identity | The identity is known only after generation, so a second `run` could not find the first. |
| **Where invariants are evaluated** | On the committed image, read back after the commit closes | In the settlement handler on the live table; in the operators | It checks what a restart would load, and it works on any exported file without the engine. |
| **Checks that hold for well-formed streams only, on another stream** | Named as skipped | Saying nothing about them | A check that was not made would be invisible. |
| **What happens at a violation** | The run goes on and exits 1 at its end | Stopping at once | The first violating epoch is recorded either way, and a complete run can still be compared with the oracle. |
| **Large windows** | A fixture of their own, `dense` | Larger default worlds; a claim limited to small windows | Three days with one step a day fill the largest batch and ring at a small fraction of the records a default world would need. |
| **Where a stall starts** | At the push that carries a chosen record | At the n-th push | The number of pushes varies between topologies, and a push may be empty. |
| **Lost unsynced writes** | A small model in this leaf, over the public seams | Leaving it out; a lossy mode in `nanocrick-dst` | It is the one class of crash that neither `SIGKILL` nor `SimStorage` can show. `nanocrick-dst` belongs to another segment; the model can move there later. |
| **Where an error is injected** | At the seams, over files in memory, with two small groups on real files | A FUSE or device-mapper file system; an interposed `libc`; `SimWorld` | The seam reaches every call of both sinks and both images, replays from a number and needs no privileges. The first two need root or `unsafe`. `SimWorld` does not know what was synced, so it could not show a savepoint that counts unsynced records. |
| **Files in memory of `errors`** | A model of its own | The model of `power` behind a wrapper | A failed sync has to mark effects as clean, and a wrapper cannot reach them. |
| **What a failed sync leaves** | Pending effects count as clean for good, in every later process too; later writes sync normally | They stay dirty, so that a second sync makes them durable; nothing written to that file is ever durable again | Linux reports the error once and marks the pages clean. The first alternative hides an engine that merely tries again, the second would condemn one that writes the data again. |
| **Epoch after a failed sync of a sink** | `g - 1` | `g - 1` or `g` | The commit of `g` rests on that sync. An engine that commits `g` nevertheless has counted output that may be lost. |
| **How a short write appears** | Half of the bytes and then an error at the seam; a real short count from the kernel under `ulimit -f` | A seam call that writes half and reports success | The seams promise all bytes or an error, so a silent half would be a broken adapter and no storage error. |
| **What the failed run is held to** | No storage call at all after the failed one, and a look at the durable content | Only that no newer image appears | `NC-CORE-STATE-067` forbids further calls within the commit, and a run that ends needs none. The files are looked at as well because the calls alone do not show a record that was lost and counted. |
| **Kinds of call in `errors`** | Egress and DLQ apart, `open` by its mode | One kind for each method | Every barrier syncs egress and then the DLQ. Numbered together, one of the two would never fail in one stage. |
| **Counts of landed errors** | Two splits, by stages and by continuation | Their product | A stream has three renames, so at `fast` the product has a count that no plan can fill. |
| **Outputs in `errors`** | Equal to the run without errors, which the oracle judges once for each stream | The oracle in every case | Equal bytes have the same verdict. |
| **Version-2 streams of `errors`** | Made by the suite from the parameters of `short` | `payments` and `hostile-payments`; new fixtures | `payments` has many times the epochs, so a sweep of every call would not fit the fast tier. A fixture is a promise to users of the command line, which nobody needs here. |
| **The unsynced image** | Three cases, each judged alone. Two require survival; the third requires exactly the loss that the engine's decision accepts, and its line says so | The engine's assumption about directory syncs built into the files; a third case that requires survival; no third case | With the assumption in the files the loss would not be seen, and that of B-095, which rests on the same rule, would not either. A case that is always red hides the next failure. Without the case nobody would notice that the loss grew, or that the engine had closed it. |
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
| **What a kill at call `n` means** | The call, or the planned prefix of a write, takes effect and the process dies before it returns | Dying before the call | Dying before call `n` is dying after call `n - 1`. One form covers every state between two calls, and the `tick` class needs no second one. |
| **How a `source` kill stops the engine** | Inside a pull that starts at the position, after its records are read | A pull that returns no records; an error | The engine takes an empty pull as the end of the input and would finish the stream. |
| **Where the predicted survivor comes from** | The plan, the reference run's headers and the name of the call the life reports | The disk; the call's number alone | A prediction read from the disk agrees with any engine. How many writes a commit in place makes depends on which pages are dirty, so a number does not tell which call installs. |
| **Cut of a seeded torn write** | The drawn value goes to the life, which resolves it; the kill list prints the bytes | Resolving it in the parent | The parent does not know which call the index meets, nor its length. |
| **Calls of a restore** | Every seam call the engine makes, `len_records` and `restore_sidecar` included | Only those that change something | The probe needs no judgement about which calls matter. |
| **Epoch in the evidence of a `restore` kill** | 0, since this life has restored nothing yet; the parent compares the plan's epoch with the survivor predicted before | The epoch being restored | The probe cannot know it before the image is read, so it could only copy it from the plan, and the check would compare the plan with itself. |
| **Evidence that names a call the planned commit cannot make** | A failed check, counted neither as landed nor as not landed | Counting the kill as not landed | A changed call sequence of the engine would silently thin out the kills. |
| **First life of a schedule** | Planned like any other | Epoch 1 always survives it | Recovery with no savepoint at all is a case of its own, and the engine has one more path for it. |
| **`epochs.tsv` holds the header bytes** | The first 128 bytes, in hexadecimal | Offsets and `state_root` only | The result of a torn header can be computed only from the bytes of the old and the new one. |
| **Directory of a kill run** | Named by seed and number of kills, or by a hash of the plans | One name for all explicit plans | Two replays do not remove each other's evidence. |
| **Topology flags in a kill run** | A usage error | Applying them to the reference or to every life | Each plan carries a topology, and a flag that is silently overruled misleads. |
| **`command.lock`** | Locked by this leaf's own code | `lock_dir` of the engine leaf | `lock_dir` takes the locks that belong to `start`, on the file `lock` and on the directory itself. A command that held them would make its own `start` refuse. |
| **Epoch to compare without evidence of a commit** | Refused with exit 2 | Making the image in a new run and comparing that | The comparison would pass for an epoch the run never reached. |
| **Offsets in the run's `epoch` lines** | Compared with the oracle's own counts at every compared barrier | Trusting the run's offsets | A run that lost its last committed record and counted accordingly would pass. |
| **Bytes after the last complete record** | Not given to the oracle; reported by `compare`, and checked through the engine's outputs | A model method for them | The rules give them no effect, so the model has nothing to answer. |
| **What a crash in the simulator means** | The operation takes effect, then the world stops; the survivor follows the rules of §5.3 | A prediction read from the images | One rule for kills and crashes, and no use of the engine's own validation to judge the engine. |
| **Stream of the lost-name control** | `short` without its first CHECKPOINT | `short`; two power cuts in one case | In a well-formed stream the first commit counts no sink records, so a lost sink cannot be noticed. One edit is simpler than a second cut. |
| **Power cut at a sink sync before a commit** | Counts as before the commit of `g`: the restart must resume from `g-1` | Allowing `g-1` or `g`, since the kill schedule numbers the egress sync as call 0 of the commit | Until its first storage call a commit has written nothing, so `g` cannot be there. The stricter reading finds an engine that installs an epoch too early. |
| **Which restarted runs lose power** | From epoch 1 and from the middle epoch, to the end of the stream, at every scale | Only first runs; restarted runs up to their second commit; every epoch; a second cut after a first | These two starts have one image and two, as in §6.1. That a restarted run does after its first commit what a first run does is for the suite to show, not to assume: an engine that syncs less in every later commit of a restored run passes when the cuts stop early. A second cut after a first multiplies the cases for the one state these starts lack, a half-written image. |
| **Partition of a run that loses power** | The four in turn, by the number of the call | One stage only; every cut in every partition | One stage never takes the path on which several stages commit, so an engine that syncs less there would pass. Every cut in every partition makes four times the cases. |
| **When a torn write has landed** | When the file differs from the one after the whole write and from the one before it; a tear without a trace is run and judged, and counted as a kind of its own; at least an eighth of the torn writes and a third of the torn headers have to show | The bytes match what a tear would leave, whether or not anything shows; tears without a trace are dropped from the plan | Where old and new bytes are equal a tear leaves a file that was not torn, and a count of such cases says nothing about recovery from a torn file. They still exercise a restart, so they are run. The two shares are ours, set below what the fixtures show. |
| **The only image in the flip table** | The newer image at the middle epoch, the older one removed | The image of epoch 1 | On a well-formed stream the first commit counts no sink record, so a refusal that changes the sinks could not be noticed. |
| **When two processes met** | One was refused by the lock | Their lifetimes overlapped | A process that arrives just after the lock is free runs rightly. On a loaded machine the other rule reports failures that are none. |
| **A kill from outside that comes too late** | The directory is emptied and the run goes on | Another life on the finished directory | A finished directory leaves nothing to kill. |
| **Lock held or load too high in `measure`** | Wait up to a limit, then exit 2 | Giving up at once; waiting without limit | The runs themselves raise the load average. An unlimited wait hangs an unattended run. |
| **Runs behind a number over the year** | One is accepted, three are the default, and the count stands beside each number | At least three, as over the slice | Five kinds of run over the year at three runs each take hours. One run shows how the figures grow with the stream; it shows no spread, and the section says so. |
| **Stale build output before a measurement** | One directory of the script's own, removed whole before each build | Removing Cargo's records of the release profile; `cargo clean --release`; a list of the packages to remove; a new directory for each measurement | Where Cargo keeps its records changes between its releases, and removing a path that does not exist looks like success. `cargo clean` removes the workspace's other release programs as well, and one that finds nothing ends like one that worked. A list goes stale when a crate is added. New directories pile up on the disk. The cost is one release build of the dependency tree and the space for it. |
| **A build for each mutant** | Remove the copy's target directory, whole | `cargo clean -p` of the two packages; removing Cargo's records of them; dating each source written later than the last build; requiring Cargo's output to say that it compiled the packages | `cargo clean -p` would keep the built dependencies and save their compile time, but it removes what that Cargo takes for the packages' output and ends the same way when it finds none, so a step without effect would pass for one that worked. It is also a list of packages, which goes stale when a mutant is planted in another one. Cargo's records lie elsewhere in another release. A source dated ahead is newer than every later build as well, so each call would build again. Cargo's output is text for people. |
| **Program and working tree at different commits** | The section says so and names both | Refuse to measure; print the working tree's commit | A program built by `cargo test` carries no revision and has to work. A line that names both misleads nobody; the working tree's commit alone would name sources that were not measured. |
| **Where the year's measurements stand** | A section of their own, which the command over the slice keeps | One section with both worlds; a second file | The two are made at different times and under different loads, and each states its own conditions. One file keeps the evidence together. |
| **A mutant another test kills** | Listed as killed elsewhere, exit 1 | Counted as killed | The entry says which test guards the rule, and that is what turned out wrong. |
| **Order of stall settings** | The full product of sink, length and record | One record per length | 18 runs per partition are cheap in memory. |
| **Latency instants** | Read at the source and sink seams | Timing each operator by itself | It would add a call and a clock read around every operator. With one stage and a batch of one, the next pull marks the end of the record's work. |
| **Text of a version-1 run** | Lines and columns about payments appear from version 2 on, those about the late fee from version 3 on | Printing them everywhere with zeros; a new form of the text for every version | A version-1 text keeps its bytes, so runs of a program that knows version 2 and of one that does not can be compared with `diff`. Zeros would suggest that payments were possible. |
| **V19 to V23 at rules version 1** | Not named at all | Reported as evaluated, or as skipped | V13 requires the payment fields to be 0. "Skipped" would announce a gap that does not exist and change the text of version 1. |
| **Text of the digest's first line at version 2** | The same as at version 1 | `digest 2` | The digest is computed in the same way. The rules version is in the manifest, whose hash is the run tag in the export. |
| **Rules version in the name of the default directory** | Its own line in the hashed text, from version 2 on | No line; a line at every version | The payment settings among the parameter lines tell the versions apart as well, but only as long as version 2 has settings of its own. A line for version 1 would rename every existing directory. |
| **What the summary counts as missed** | The marks on statements and ledgers | Statements whose payments stayed below the minimum | A minimum paid too late is missed as well, and only the mark records it. |
| **What the generator learns about a statement** | `last_statement` of the oracle, a method that reads | Decoding `slots`; a further field of `Outcome` | `slots` copies the whole table for each question. A statement is cut for many accounts by one TICK, and an outcome belongs to one record. |
| **Acceptance of a PAYMENT in V22** | Written out in the checker | The operators' own test; the oracle's outcome | A shared test would hide a payment wrongly refused, and the checker must stay independent of the oracle. |
| **Expected values of the payment cases** | Written by hand in §9.3 and asserted for each program by itself | Comparing the two programs only | Both are written from the same text. A misreading they share is visible only to a third reading. |
| **Every cycle day** | `calendar`, a stream the attack writes | Relying on the drawn cycle days of `payments` or `year` | A draw promises neither every cycle day nor a payment in the window that matters. |
| **Origin of the version-1 texts** | A program that knows version 1 alone, at a named revision; no command renews them | Written by `--write-golden` with the goldens; made by the first program that has payments | A changed word would be written into the file that should reveal it. |
| **What runs the payment cases** | `card-year run`, stopped by `--stop-at-epoch` | `assemble` in memory; a kill | The start checks belong to what a user runs. A kill at a chosen call is the business of §5. |
| **`payments_owed` in V22** | A part of V22, derived from the numbers of the stream | An invariant of its own | It is one statement about one set of records: which payments were taken, and which numbers are missing. The field that a violation names tells the parts apart. |
| **One name for a difference in LEDGER 32 to 37** | `payments_window` when its bits differ, else `payments_owed` | Both names in one report; the 48 bits as one number | The report names one field of the first differing slot, as it does everywhere. The 48 bits as a number would show an owed number as `2^43` cents or more. |
| **Host checks in V22** | The engine's validation | Written out a second time | The clean barriers rest on it already. The oracle, which has its own, covers an error in it. |
| **`year` against the oracle** | An unkilled run in memory in the suite `oracle`, every barrier; of the killed run, the last barrier | The killed run at every barrier; a run of explicit plans over `year` whose reference is compared, as over every other stream | The killed run ends with the digest and the `epoch` lines of its reference, so one comparison of its end ties it to the oracle, and the barriers between need no kill. A run of explicit plans would add a reference and a killed run of its own to the longest case of `kills`. |
| **Where the images of a world set come from** | A second run that hands them over one at a time | Keeping every image, as for the fixtures; one run, with the oracle stepped while its `epoch` lines still come in | The images of a year exceed any memory at hand. With one run the header of an image could be compared only with itself, and the comparison would need a second form that knows the commits only as they happen. With two it is the one `compare` uses, and a run that does not repeat itself is noticed. The cost is a second run. |
| **`year` over files at every barrier** | Left to `card-year compare DIR --epochs all`, by hand | A case of the suite that runs the binary over `year` and compares its directory | The payment cases and `calendar` compare runs over files at every barrier, and the file adapters do not know how long a stream is. The case would write every image of the year twice for that. |
| **Savepoints a world set must have** | A number in the suite | The CHECKPOINT count of the manifest; the days of the parameters | Both shrink with a stream that is made too short. |
| **Required number after a difference** | Not checked | Reported beside the difference | A comparison ends at its first difference, so the number is short by design and says nothing. |
| **Images of a world set in existence** | One beside the pipeline's savepoint pair, the one being compared included; the pipeline stands still meanwhile | One being compared and the next one waiting | One more table for each case of `year`, to save some of the time of a comparison. |
| **Epoch that only one of the two runs committed** | A header that differs: the case names the epoch | Left to the required number | Two numbers do not say where the runs part, and with the missing epoch in the first run the number could be right. |
| **Error of a run of a world set** | Reported alone, without an epoch or a number of savepoints | The number compared so far beside the error; the first epoch the run did not reach as one that only the other committed | The case fails in every reading. A run that ended has no result to count, and the epoch it did not reach follows from the error and is no finding of its own. |
| **Savepoints a case of two runs prints** | One number for each run, as `2 x 61` | The sum | A sum reads as the length of a stream that does not exist. |
| **Epoch that neither run of a world set committed** | A missing savepoint, reported by the two numbers with the epoch beside them | A difference of its own | Nothing was compared there, so nothing differed. `compare` treats an epoch that a run did not commit in the same way. |
| **How the bound on images is shown** | A count kept by the one function that copies an image | The memory of the process alone | The count is exact and runs in the fast tier. It does not see a copy made past that function, which the reader of the module has to. |
| **Which cases print how many savepoints they compared** | Every case of the suite | Those of fixtures and world sets | A reader who looks for a comparison that shrank should not have to know which cases print it. |
| **Where the comparison of world sets is shown to fail** | A short stream through the same function, in the fast tier | `slice` or `year` at `release` or `long` | The merge gate has to notice when the suite can no longer fail. The function does not know how long its stream is. |
| **Seeds that `release` adds** | Of `slice` and `payments`, at every barrier | Of `golden`; the last barrier only, as for the set's own seed | `golden` is `slice` with few accounts, and `long` has ten seeds of it. With images handed over one at a time, every barrier needs no more memory than the last one. |
| **A killed run that failed another check** | Compared with the oracle all the same, where it reached its end, and its outputs stay | Compared only when everything else passed | The comparison tells whether the outputs are wrong or only the course of the run, and after a run that long that is worth knowing at once. |
| **Where kills land at rules version 2** | Counted in lines of the report | A floor for each rules version at every scale | The commit does not know what the bytes mean, so a kill inside it is the same attack at every version. Floors of their own would need many more kills at every scale. The one instant that is special to payments has an aimed kill, `P2-uncredited`. |
| **Manifest with an unknown rules version that the reader refuses first** | The commands look for the version in the text and name it, with `CARD-E-MANIFEST` | The reader's own message | The reader stops at a payment line that it does not expect at that version. Its message would send the user after a wrong line, when the program is too old for the stream. |
| **Invariants skipped in `sim`, `power` and `invariants`** | Not named; the suites count what was evaluated | A line and a failure for each skip, as the commands have | These suites hand the checker everything a run directory offers, so only a barrier that is not clean, a first image or a stream that is not well formed makes it skip. `invariants` has a floor for each invariant. §13.2 says what this leaves open. |
| **What counts as the statement before a cut in the floor of `payments`** | The account's statement directly before the one cut | Any earlier statement that asked for a minimum | Only the one directly before can still be waiting for its payment, so only there does it matter on which side of the cut a payment falls. |
| **Killer of a payment mutant** | The cheapest payment case whose stated values the mutant breaks | The comparison of pipeline and oracle over a whole stream | A case fails with the name of the rule and in a short run. A long stream meets the situation only by chance. |
| **Mutant of the mark that moves to the next statement** | Both halves in one mutant: not set on the statement, not cleared on the ledger | One half alone | The defect meant is a cut that forgets the mark. One half alone is another defect, a mark that is doubled or lost. |
| **Goldens for version-2 streams** | None | Goldens for `payments` and `hostile-payments` | They would guard only a change made alike in both programs, which the cases of §9.3 cover for the payment rules, and would be rewritten with each change of the generator. |
| **`year` under kills** | One schedule of 100 kills at the scale `long`, with only the last barrier compared | 300 kills as over `slice`; every barrier | Each restart reads the whole table of a year. The barriers between are compared in the suite `oracle`, without kills. |
| **Suites without the pool** | `external` and `mutants` | `external` alone | Every mutant is built in the one shared copy of the workspace, so two at a time would overwrite each other. |
| **Life of `external` that ended before its kill** | Another draw only after exit status 0; any other end fails the run and keeps its directory | Another draw after any end | A life that failed by itself is a finding, and another draw would delete its traces. |
| **What a larger scale keeps of a smaller one** | Every stream and every topology | Every case id | The full product of `matrix` holds the topologies of the default cells under explicit values, so running them again under their old ids would add nothing. |
| **When a life counts as hung** | No file of its run directory changed for the quiet limit | A limit on its whole duration; CPU time as progress | A sound life on a loaded machine exceeds any duration one would wait for a hang. A life that spins uses CPU time and gets nowhere. |
| **300 seconds of quiet for a life at `fast`** | Only lives that `kills` and `barriers` start | The limit of the command at every scale; one minute | The merge gate should not wait a quarter of an hour for each life that hangs. On a starved disk a single sync can take minutes. |
| **How a life learns that its parent is gone** | End of file on its standard input | `PR_SET_PDEATHSIG`; asking for the parent's process id again and again | The signal needs a foreign call, and it is sent when the thread that started the life ends. A process id can be given to another process. |
| **How a life ends without its parent** | `SIGKILL` to itself | An orderly exit | The directory is then left as after a kill, which every later start is tested against. An orderly end would be one more way to stop. |
| **What shows that a life is still there** | A lock taken before it starts and inherited by it | The lock of `start` alone; a file with process ids | A life takes the lock of `start` some time after it began, and in between a second parent would find the directory free. A process id says nothing once it is used again. |
| **A directory of the same kill run in use** | Wait up to 60 seconds, then refuse | Refusing at once; a new name for each run | A life that lost its parent is gone in moments, and the user who repeats the command should not see it. With a new name each time, killed runs would pile up. |
| **What shows that a suite's processes are gone** | One lock that each of them inherits | The locks they take themselves; ending them with their parent | A raw life and `cargo` take none, and any process is without one for a moment after its start. |
| **Two lock files for a suite** | One of the command, one of its processes | One for both | A second command of the suite is told at once that a first one runs. With one file it could not tell that from a process about to end, and would wait. |
| **Scratch of a suite under `--case`** | Set aside, and put back when no case has run | Asking each suite for its ids first; a scratch directory for each case | Some suites know their ids only once their streams are made. Directories for each case would have to be cleaned up by hand. |
| **Lock for `RESULTS.md`** | On its directory, waited for | On the file; on a lock file beside it | The file is replaced by a rename, so its lock would be on the old one. A lock file would be untracked in the working tree and mark every revision as changed. |
| **Floor of an assertion without a condition** | The number of times the suite has to make it: the cases for most, the streams for `cell-count` and `ingress-equal` of `matrix` (for the latter those with committed goldens), the barriers for `invariants`, one for the unmutated copy of `mutants` | The number of cases for every assertion | An assertion that is made once for a stream, a barrier or a suite could never reach a floor of all cases, and one made several times for a case would be allowed to be skipped. |
| **Lines in which a resumed run may differ** | `start`, `checked`, `skipped` and `kept` | The same without `skipped` | A resumed run checks only the epochs of its own process, so the number of epochs at which an invariant was evaluated can differ too. |
| **Internal names kept out of the usage text** | `life`, `timed-life` and `--pause-at` | `life` and `--pause-at` alone | `timed-life` is started only by `measure` and is no more meant for a user than `life`. |
| **A panic while a suite prepares a stream** | It belongs to no case: the command ends with exit status 101 and no report (§13.2) | The cases of that stream fail, as they do after an error at the same place | A case is what has a result, and a panic counts as a failed case only inside one. Turning a panic of the preparation into failed cases takes a guard around every preparation and a test for each. |
| **Expected values of the fee cases** | Those of `../rules/rules-design.md` §10.3, by reference | A table here, as for payments in §9.3 | The rules leaf already states them by hand for each case. A copy would be a second place to correct. |
| **Texts of version 2** | Committed, from a program without version 3 | None, as long as no version came after it; the wording of single lines in a test | A later version can change a separator or an order without naming a fee, and only the whole text shows it. |
| **Fixtures of rules version 3** | `fees` and `hostile-fees` | One for each mutation kind; `payments` at version 3 | Version 3 has no mutation kind of its own. `payments` closes three cycles at most, too few for the look back. |
| **Every due day for the late fee** | The records of `calendar` under a second manifest | A stream of its own whose payers follow the higher minimum | The same records give the same marks, so the fees are the only difference, and they can be worked out by hand. |
| **Kills at version 3** | One aimed run over a fee case, beside the fixed plans that every stream of `kills` gets | Seeded schedules over `fees` | The two sides of a charge are what the late fee adds, and a seed meets them only by chance. A kill inside a commit is the same attack at every version. |
| **`fees` in `matrix` and `determinism`** | From the scale `release` on | At `fast` as well | The late fee adds no operator and no record; it is computed in the settlement handler, which `matrix` runs over `hostile-payments` and `determinism` over `payments` at `fast` already. |
| **Year-to-date total** | On each line of `report statements` | In the summary of `run`; in a slot | It belongs to one statement. The rules derive it and store it nowhere. |
| **Place of the possible late fee** | Behind the fees of the year, before the mark | Directly behind the minimum or the due date | The first `late fee` on a line stays the one that was charged, and what a statement says of the past stays together. The mark stays the last word of the line. |
| **What holds the possible late fee** | The text of whole lines in a test over the worked examples | A committed text of a version-3 run | No version-3 stream has committed texts. The figure depends on the manifest alone, so a few lines with unequal amounts, either one the greater, show all of it. |
| **Expected values of the expiry cases** | Those of `../rules/approval-life-examples.md`, by reference | A table here | As for the fee cases: a copy would be a second place to correct. |
| **Fixtures of rules version 4** | `expiry`, `hostile-expiry` and one for the new mutation kind | One for each of the 46 kinds; `payments` at version 4 | The other kinds act on version 4 as on the versions before it. In `payments` at version 4 the few purchases never cleared would end beside a term of 7 days, and a program that has 7 built in would pass. |
| **Kills at version 4** | An aimed run and, from `release` on, seeded schedules over `expiry` | An aimed run alone, as at version 3 | A charge falls into one step, while a hold stands through days. A seeded kill lands between an approval and its expiry nearly every time, and with many holds at once. |
| **Holds that expired in the output of `run`** | Counted as a state and a flag on the lines that exist | A line of their own with the cents released | The counts show that a stream reached the rule. What was released is no money that was owed, and no balance is explained by it. |
| **Expected values of the limit cases** | Those of `../rules/mid-year-rule-examples.md`, by reference | A table here | A copy would be a second place to correct. |
| **Fixtures of rules version 5** | `limits`, `hostile-limits` and one for each of the seven new mutation kinds | One for each of the 53 kinds | The other kinds act on version 5 as on the versions before it, and `hostile-limits` holds each of them once. |
| **Partitions at version 5** | All eight in the full matrix; `4`, `3,1` and `1,1,1,1` where three are chosen | The four of the lower versions with `card.limit` in the stage of a neighbour | `3,1` puts the boundary between the operator that writes the count and the one that reads its verdict. That is the hand-over version 5 adds. |
| **Where the comparison of changed runs is made** | A suite of its own, `change` | Cases of `oracle` or of `kills` | It has a result of three values and a report that a second party can repeat, and it starts every life itself. |
| **Streams of the comparison** | Y1 and `Z` at every scale, the generated year from `release` on | The year alone | The generated stream has no barrier inside a window and no overtaken payment, so over it alone the result is *incomplete* by rule. |
| **How a life says which version it applied** | From the constants handed to the operators | The flag it was given; a new line in the savepoint header | A flag shows what was asked. The header belongs to the engine core, and a program that writes a wrong record would write a wrong header as well. |
| **The note of a version in `epochs.tsv`** | A line only for a life that applies another version than the manifest's | A field in every `life` line | The files of every run without a change stay as they are, to the byte. |
| **A request limit in the output of `run`** | The response code on the line `responses` | A line with the number of limits and refusals | The code is what the rule does to a request. The number of limits is in the manifest. |
| **Fixtures of rules version 6** | `standin`, `standin-noon`, `hostile-standin` and one for each of the eleven new mutation kinds | CHECKPOINTs inside the day in `standin` itself | A well-formed stream has its CHECKPOINTs at midnight, for every version. An exception in the world leaf would change what the word means for all. |
| **Changed years in the suites** | Two directories made by the functions of the command, inside the suite `change` | Fixtures with a name on the command line; a suite of their own | A name stands for one directory and one stream. `change` has the result of three words that the claim needs, and its report names both forms side by side. |
| **What a changed year is compared with** | Its first run and the oracle; the whole year where the rules say so | The whole year alone, as for a changed run | The whole year has another tag and, from 5 to 6, another table at `E`. The mask would hide the very bytes that show the older version. |
| **A witness** | Asked of the comparison as a whole, once for each pair | Asked of every stream | No generated year from 4 to 5 can have one, and each would fail. The report says which streams have none. |
| **`--fresh` and kill runs over a second directory** | Refused | Beginning again from the image of `E` | Both begin at record 0 by what they are. The first directory still stands, and `succeed` makes the second again in one step. |
| **CHECKPOINTs of the stand-in cases** | One after each TICK, at each row of state and at the end | One at each midnight | The counters are above 0 only between midnights, so the values that matter would stand in no image. |
| **An advice in the output of `run`** | One line with the approvals by the network and those without an advice | A list of those without one; a failure when there is one at the end | A well-formed run may end with some, whose advice lies beyond the range, so they cannot fail the run. They are open items all the same, and the number is there for whoever has to look for them. |

## 16. Open questions and requests to other segments

Requests that arise from the attack suite. Those of the pipeline itself are in `../engine/engine-design.md` §8, among them a digest of the committed sinks (N2), a bound on or report of an epoch that jumps (N3), and a lock (N11).

1. **`NC-CORE-STATE`**: distinguish "no savepoint yet" from "savepoint files missing while the sinks hold records" (N4).
2. **`NC-DST-CONF`**: check the resume offset after each recovery in `nc-conformance crash` (X1), and fail its random loop when fewer kills land before exit than planned (X2). Its named fault points already fail when they do not kill.
3. **`NC-CORE-STATE`**: sync the directory entry of a file sink before the first commit counts its records (§6.4).
4. **`NC-CORE-STATE`**: make the second commit after a restart go through a temporary file as well, so that the restored image is written anew under a name that is synced. It would close the way into B-072 that is open, a failed directory sync that no later one covers (§6.6). The state segment weighs it against one more whole image written at each restart and accepts the limit (`../../../core/state/decisions/first-commit-after-restore.md`, *Limits*); it changes no format and can be added at any time.
5. **`NC-DST-SIM`**: accept layout, profile and arbitrary partitions in `scenario::run_once`; offer the model of §6.4 as a mode of `SimStorage`.

Open:

1. Whether the full product of commit and restore kills (§5.6) fits the long tier for more than one epoch.
2. Whether 100 kills over `year` fit the long tier beside the rest.

## 17. Rules Version 7: Reversal and Clearing in Parts

Version 7 is version 6 with clearing in parts and reversals. What this document says of a version-6 stream or image holds for one of version 7 as well, with the same exceptions and with what this section adds. What it says of changed years does not: none changes to or from version 7.

### 17.1 Commands

- `--rules-version 7` makes a stream of version 7 (`NC-GYM-CARD-PROOF-1451`). A set of a lower version gets the world leaf's defaults for what it lacks (`NC-GYM-CARD-PROOF-1453`). The four settings of `../world/world-design.md` §15.1 have flags from `--split-permille` to `--reversal-permille`, which are usage errors at every version but 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 20 and 21 (`NC-GYM-CARD-PROOF-1452`); those of version 6 are accepted as well. The set `year` needs `--approvals-per-account 1024` beside it, since version 7 has at most 2,047 (`NC-GYM-CARD-PROOF-1454`).
- `run` prints `REVERSED` as the last name on the line `states` (`NC-GYM-CARD-PROOF-1455`). Below version 7 no text names it or one of the invariants VP1 to VP8 (`NC-GYM-CARD-PROOF-1456`).
- A statement line is that of version 6 (`NC-GYM-CARD-PROOF-1457`). It has the postings of the cycle, so the parts of one purchase can stand on two lines.
- Version 7 is a version for a whole run. `--apply-rules` with another version is refused over a version-7 stream, and 7 over any other (`NC-GYM-CARD-PROOF-1458`). `card-year succeed` refuses every pair of versions with 7 in it (§2.4).

### 17.2 Streams in the suites

| Name | Stream |
|---|---|
| `parts` | The world leaf's set `parts`, its small world of rules version 7. Well formed; 70 days, with purchases cleared in up to six parts, closed in each way or left open, and taken back (`NC-GYM-CARD-PROOF-1459`) |
| `standin-parts` | The world leaf's set `standin-parts`: silent issuers, and purchases approved by the network that are cleared in parts and taken back before and after the advice. Well formed; 75 days (`NC-GYM-CARD-PROOF-1508`) |
| `hostile-parts` | `parts` with the mutation kinds of version 7 (`mutation_kinds(7)`) applied once each, but for the nine that aim at an advice or at a late request, 54 to 61 and 63, which have no target in `parts` (`NC-GYM-CARD-PROOF-1460`) |
| `hostile-parts-<kind>` | `parts` with one of the fifteen kinds that version 6 does not have, applied three times (`NC-GYM-CARD-PROOF-1461`) |

What `parts` has to hold is required by the world leaf. `hostile-parts` has a floor of its own (`NC-GYM-CARD-PROOF-1462`, `NC-GYM-CARD-PROOF-1463`), because no well-formed stream has a repeat, a part after the end or a second final part.

| Suite | `fast` | `release` adds |
|---|---|---|
| `oracle` | `parts`, `hostile-parts`, every barrier (`NC-GYM-CARD-PROOF-1464`); `standin-parts`, every barrier (`NC-GYM-CARD-PROOF-1509`); the parts cases and the comparisons of versions 6 and 7 (§17.3) | each `hostile-parts-<kind>`, every barrier (`NC-GYM-CARD-PROOF-1465`) |
| `invariants` | `parts`, `hostile-parts` (`NC-GYM-CARD-PROOF-1466`), `standin-parts` (`NC-GYM-CARD-PROOF-1510`) | each `hostile-parts-<kind>` |
| `kills` | the stream of the parts case P21: the fixed plans and `P21-aimed` (§17.6) | `parts`: 3 seeds with 25 kills each (`NC-GYM-CARD-PROOF-1467`) |
| `matrix` | — | `parts` in full (`NC-GYM-CARD-PROOF-1468`) |
| `determinism` | — | `parts` (`NC-GYM-CARD-PROOF-1469`) |

`long` adds nothing, and the other suites run no version-7 stream. `matrix` and `determinism` are shown able to fail with one other `parts` (`NC-GYM-CARD-PROOF-1470`). No version-7 stream has goldens or texts.

### 17.3 Parts cases

The worked examples of `../rules/approval-parts-examples.md` are cases of `attack oracle`, at every scale. X4 is a table of run parameters and is asked of the two programs directly (`NC-GYM-CARD-PROOF-1492`). The others are one stream each, so the suite has **48 parts streams** and fails when it ran another number (`NC-GYM-CARD-PROOF-1485`). X2 and X6 run at rules version 5, all others at version 7. In P24 and B19 the network answers for the issuer, and a part or a reversal comes before the advice. In the others no request is late.

**Examples where versions meet.** `../rules/versions-together-examples.md` has the cases that need the rules of more than one version, each at the version it names. M1 to M7, T1 to T14, U1, X1, X2, X4, X5, CD1 to CD13, PB1 to PB14 and RO1 to RO8 are run from that version on (`NC-GYM-CARD-PROOF-1511`), W01 to W11, M8 and X3 with version 20 (`NC-GYM-CARD-PROOF-2439`). M1 to M8 are there because a program with one sentence misread passed every example of its own version. The two models that give their values have every rules version up to 21 (`gym/card-year/third-model/joined/`). They were compared on the worked examples, on the generators of the versions and on streams of their own. *Open:* no generated world has the rules of versions 10 to 21 beside silent issuers, parts and refunds, and few of the streams charge interest in a cycle in which the rule of another version acts. What either would show is not known.

- **Streams.** The attack writes each stream itself, as for the expiry cases of §9.5, with a manifest of kind `edited` that states the example's `hold_days` and an `uncleared_permille` of 0. At version 7 it states the four stand-in parameters of the example as well, those that the example does not name at their defaults. The other settings of limits, stand-in and parts that its version has stand there at the defaults of the world leaf.
- **Pipeline and oracle** must agree on both sinks and, at every barrier, on every slot (`NC-GYM-CARD-PROOF-1486`), and no invariant may be violated (`NC-GYM-CARD-PROOF-1487`).
- **The stated values.** Pipeline (`NC-GYM-CARD-PROOF-1488`) and oracle (`NC-GYM-CARD-PROOF-1489`) are each held by themselves to the values of the example, at the barriers that §9.4 gives. The check is shown able to fail for each value (`NC-GYM-CARD-PROOF-1490`).
- **Stopped and resumed.** Each stream of version 7 is also run in two lives (`NC-GYM-CARD-PROOF-1491`).
- **A run that changes its version.** X6 is also run with version 4 up to its third epoch (`NC-GYM-CARD-PROOF-1493`), and its table of refusals is asked of the command (`NC-GYM-CARD-PROOF-1494`).
- **The oracle** accepts `R = 7` (`NC-GYM-CARD-PROOF-1483`) with at most 2,047 approvals an account (`NC-GYM-CARD-PROOF-1484`). It is written from the rules leaf alone, as for every version.

**Versions 6 and 7.** On a stream without a reversal whose clearings are all single and final, the two versions give one table but for the marks of the clearing (`NC-GYM-CARD-RULES-LIFE-039`). The suite runs the records of `limits` and of Y1 at both, with the same other parameters (`NC-GYM-CARD-PROOF-1495`) and requires the marks where they belong (`NC-GYM-CARD-PROOF-1496`). The records of P1 show the check able to fail (`NC-GYM-CARD-PROOF-1497`).

**`card.issuer` writes one slot.** For a clearing or a reversal a test hands the operator the record alone and looks at the whole table afterwards (`NC-GYM-CARD-PROOF-1498`). An operator that lowers `hold` itself must fail it (`NC-GYM-CARD-PROOF-1499`).

### 17.4 Invariants

| Invariants | Need | Evaluated |
|---|---|---|
| VP1, VP2, VP3 | one image | at every barrier of any version-7 stream, clean or not (`NC-GYM-CARD-PROOF-1471`) |
| VP4, VP5, VP6 | one image, and the ingress to know that the barrier is clean | where V14 to V16 are (`NC-GYM-CARD-PROOF-1472`) |
| VP7 | two images | wherever V18 is (`NC-GYM-CARD-PROOF-1473`) |
| VP8 | an image and the ingress | at every barrier, clean or not, for a run directory (`NC-GYM-CARD-PROOF-1474`) |

VS1 to VS6 are evaluated as at version 6, and V10, V16, V17 and V28 have the form they have there (§8). V8, V9, V11, V18 and V27 have another form at version 7, that of `../rules/approval-parts-design.md` §8, and V13 leaves out the bytes 24 to 31 of an APPROVAL slot as well (`NC-GYM-CARD-PROOF-1475`). Every other invariant is that of the versions before. What cannot be judged is named as skipped (`NC-GYM-CARD-PROOF-1476`). A report names the slot and a field (`NC-GYM-CARD-PROOF-1477`). Below version 7 the checker names none of the eight (`NC-GYM-CARD-PROOF-1478`), and the bytes 24 to 31 of an APPROVAL slot are reserved bytes, for `check` (`NC-GYM-CARD-PROOF-1479`) and for `compare` (`NC-GYM-CARD-PROOF-1480`).

For VP8 the checker notes for each approval its accepted clearings and reversals, with part number, amount, `more` and time. Which of two records with one number is the first follows from the ingress alone, never from `parts` in the image.

In each image below one field is another one than the example states, and every other byte is right, but for VP4, where `confirmed_holds` and `open_to_buy` of the account follow the planted hold. The checker must report the invariant of the row and nothing else (`NC-GYM-CARD-PROOF-1481`):

| Image | Judged with | Slot 7 | Right | Planted | Reported | The wrong rule behind it |
|---|---|---|---|---|---|---|
| P10, epoch 4 | — | `legs` | 11 | 27 | VP1 | one final part counts as two |
| B1, epoch 3 | — | `reversed_amount` | 30,000 | 29,999 | VP2 | an approval is `REVERSED` with something left |
| P7, epoch 6 | — | `legs` | 11 | 3 | VP3 | a part that is not final ends the approval |
| P4, epoch 5 | clean barrier | `hold` | 18,000 | 17,999 | VP4 | the release is not what the part used |
| P4, epoch 5 | clean barrier | `clearing_amount` | 12,000 | 12,001 | VP5 | a claim is not posted in full |
| B7, epoch 6 | clean barrier | `flags` | 2 | 0 | VP6 | a reversal after the last posting raises no flag |
| B12, epoch 12 | epoch 11 | `reversed_amount` | 30,000 | 29,999 | VP7 | the reversed total falls |
| B12, epoch 12 | its ingress | `reversed_amount` | 30,000 | 29,999 | VP8 | the total is not the greatest that a record named |
| P4, epoch 5 | — | reserved byte 32 | 0 | 1 | V13 | a field that no rule defines |
| P4, epoch 5 | — | reserved byte 51 | 0 | 1 | V13 | the same |
| X2, epoch 5 | — | reserved byte 24 | 0 | 1 | V13 | version 5 notes a part |

Twelve wrong programs satisfy every invariant. The table in `../rules/approval-parts-design.md` §9 lists them, and the checker is run on them and expected to miss them (`NC-GYM-CARD-PROOF-1482`).

### 17.5 Claims

| Id | Claim | Attacks |
|---|---|---|
| R7, in part | At rules version 7 an approval is cleared in up to 32 parts, each posted once by the step that ends its window; what a merchant takes back is released once, by the step that ends the window of the reversal, or by the step that confirms the approval where that is later; and neither prolongs the term. This holds also when a message is repeated, comes out of order or comes late, and when the run was killed between two of them | the parts cases of §17.3, stopped and resumed as well; `parts` and `hostile-parts`; VP1 to VP8 and V26 to V30; `P21-aimed` and, from the scale `release` on, seeded kills over `parts` |

Not attacked, or known to be false:

| Id | Claim | Why not |
|---|---|---|
| — | Parts and reversals under storage faults, lost writes, failed calls, exhaustive kills, the engine attacks and kills from outside | **Not attacked**. `sim`, `power`, `errors`, `barriers`, `engine` and `external` run no version-7 stream, and `matrix` and `determinism` run one from the scale `release` on |
| — | The invariants notice every wrong part or reversal | **False**, shown by the test of §17.4 for twelve kinds. The comparison with the oracle finds each, and the parts cases state the values |
| — | A repeated part number with another amount leaves a trace | **False**. The record is accepted and changes no byte (`../rules/approval-parts-design.md` §9). Only the ingress has it |
| — | A run or a year that changes to or from version 7 | Not claimed: refused (§17.1) |
| R6, in part | Stand-in together with parts and reversals | Attacked by P24 and B19, stopped and resumed as well, and by `standin-parts` in `oracle` and `invariants`. No request of `parts` is late, so no kill of the suites falls between a part or a reversal and the advice but those over the two examples. The suites run `standin` and its mutated streams at version 6 |
| — | No operator and no step allocates at version 7 while the network answers | **Not attacked**. The allocation test runs `parts`, where nothing is late, and `standin` at version 6 |
| — | A merchant sends the reversals that a card network requires of it | Not claimed. The rules take what comes and ask for nothing |
| — | A part above `MAX_AMOUNT`, or parts whose sum overflows a field | The first is dead-lettered. The second cannot happen: X5 has the greatest sum |
| — | Parts over a full-size year | **Not attacked**. `parts` is small, and `year` is a version-2 stream |

### 17.6 Kills between parts: `P21-aimed`

At every scale `attack kills` makes one run of explicit plans over the stream of P21 (`NC-GYM-CARD-PROOF-1500`). Part 0 stands on 3 January, in interval 4, the same part again on 5 January, in interval 6, and the final part on 6 January, in interval 7. Four lives are killed, in this order:

| Kill | Survivor | What the next life must do |
|---|---|---|
| when the handler returns from the TICK of 3 January 13:00 | 3 | take part 0 and post it: both were in memory only |
| right after the commit of epoch 4 | 4 | know the record of 5 January as a repeat of a part it has not seen |
| when the handler returns from the TICK of 6 January 13:00 | 6 | take and post the final part, and end the approval, once |
| right after the commit of epoch 7 | 7 | leave the approval as it is |

Sinks and last barrier are compared with the oracle, and slot 7 with the values of the example (`NC-GYM-CARD-PROOF-1501`); the checks are shown able to fail (`NC-GYM-CARD-PROOF-1502`). Kills over version-7 streams are counted on lines of their own (`NC-GYM-CARD-PROOF-1503`).

### 17.7 Mutants and allocations

The mutants of reversal and parts are made in `card.edge`, in `card.issuer` and in settlement (`NC-GYM-CARD-PROOF-1504`). "P", "B" and "X" name a parts case:

| Mutant | Caught by |
|---|---|
| The term runs again from a step that posts a part | P4 |
| The term runs again from a step that releases a reversed part | B11 |
| The term is counted from `clearing_s` once a part is taken | P4 |
| An approval with something posted does not expire | P4 |
| The step looks for expiries before it posts | P6. The invariant checker misses it |
| A number used twice adds its amount | P9 |
| A repeat with `more` 0 marks the approval as final | P9 |
| A second final part sets no bit | P10 |
| A part after the final one is not taken | P2 |
| A part after the end is not posted | P2 |
| A second reversal is added to the first | B3 |
| The last reversal counts and not the greatest | B3 |
| A reversal names the amount that stays approved | B2 |
| A reversal is cut to the requested amount | B4 |
| A reversal before its request is lost | B8 |
| A reversal lowers `posted_balance` | B6 |
| A reversal after a part releases nothing | B5 |
| The next request sees the credit of a reversal before the step | B14. The invariant checker misses it |
| A final part below the rest leaves the rest held | P7 |
| Every part ends the approval | P1 |
| An approval that parts have used up stays `OPEN` | P8 |
| A part does not lower the hold | P4 |
| An approval that a reversal ends is `REVERSED` also with something posted | B6 |
| An approval with nothing left and nothing posted is `CLEARED` | B1 |
| `OVER_CLEARED` compares with the requested amount | B4 |
| `OVER_CLEARED` is judged only when the step posts | B7 |
| `OVER_CLEARED` also beside `NO_APPROVAL` | P12 |
| A part after the final one has no `AFTER_END` | P2. The invariant checker misses it |
| A part after the end leaves `settled_s` | P2. The invariant checker misses it |
| A posting to a `PENDING` approval leaves `settled_s` | P12. The invariant checker misses it |
| A posting to a `DECLINED` approval leaves `settled_s` | P17. The invariant checker misses it |
| A request that is declined leaves `settled_s` | P17. The invariant checker misses it |
| `AFTER_END` also on a declined approval | P17 |
| A further part without an approval has no `AFTER_END` | P12. The invariant checker misses it |
| Each part of a step counts as a purchase | P3. The invariant checker misses it |
| A posting to a declined approval is no purchase | P17. The invariant checker misses it |
| An approval counts as one purchase however many steps post to it | P1. The invariant checker misses it |
| `cycle_purchases` rises by the whole `posted` of the approval | P14 |
| A part that is not final leaves an approval without a request `PENDING` | P12 |
| A part before the advice opens an approval by the network and holds the rest | P24 |
| A part before the advice is posted and leaves an approval by the network `PENDING`, so that the advice opens it with the rest held | P24 |
| A reversal before the advice ends an approval by the network as `REVERSED` at once | B19 |
| A `part` above 15 is rejected | P13 |
| A `part` of 32 is taken as 0 | X1 |
| A `more` of 2 is accepted | X1 |
| The timestamp of a reversal is not judged | X1 |
| A part stamped `END_NS` is accepted | X1 |
| A part or a reversal stamped before the first day of the range is refused | X1 |
| A clearing with `more` 1 is accepted at version 5 | X2 |
| A part uses up a place of the request limit | P20 |
| A reversal gives a place of the request limit back | P20 |
| `card.issuer` keeps the numbers of the parts in its own memory | `P21-aimed` of the suite `kills`. P21 without a stop is run on it as well and is expected to pass (`NC-GYM-CARD-PROOF-1505`) |
| `card.issuer` lowers `hold` when it takes a reversal | the test of single steps in §17.3 |

The allocation test of §11.4 also runs `parts`, in the partitions `4` and `1,1,1,1` with verification on and off (`NC-GYM-CARD-PROOF-1506`). A step that visits every approval and one that visits noted approvals are both required of it, an ignored TICK is not.

### 17.8 Decisions & Alternatives

| Decision | Chosen | Alternatives | Reason |
|---|---|---|---|
| **Expected values of the parts cases** | Those of `../rules/approval-parts-examples.md`, by reference | A table here | A copy would be a second place to correct. |
| **Fixtures** | `parts`, `hostile-parts` and one for each new mutation kind | One for each of the 79 kinds | The other kinds act on version 7 as on the versions before it. |
| **`parts` in `matrix`** | From the scale `release` on | At `fast` as well | Version 7 adds no operator. `matrix` runs `limits` at `fast`, with the same chain. |
| **The aimed run** | Over the case with a repeat after a restart | Over an expiry after a part | The set of the parts is the state that version 7 adds. The term is attacked by `L26-aimed`. |
| **Reversals in the output of `run`** | The state on the line `states` | A line with the cents taken back | No balance is explained by a reversal, since it returns no money. |

## 18. Rules Version 8: Interest

Version 8 is version 7 with interest. What this document says of a version-7 stream or image holds for one of version 8 as well, with the same exceptions and with what this section adds. What it says of changed years does not: none changes to or from version 8.

### 18.1 Commands

- `--rules-version 8` makes a stream of version 8 (`NC-GYM-CARD-PROOF-1531`). A set of a lower version gets the world leaf's defaults for what it lacks (`NC-GYM-CARD-PROOF-1533`). The three settings of `../world/world-design.md` §16.1 have the flags `--rate-bands`, `--full-lapse-permille` and `--full-cent-permille`, which are usage errors at every version but 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 20 and 21 (`NC-GYM-CARD-PROOF-1532`); those of versions 6 and 7 are accepted as well. The set `year` needs `--approvals-per-account 1024` beside it, as at version 7 (`NC-GYM-CARD-PROOF-1454`).
- `run` prints the line `interest <cents> on <n> statements` after the line `fees` (`NC-GYM-CARD-PROOF-1537`). Below version 8 no text names interest or one of VI1 to VI6 (`NC-GYM-CARD-PROOF-1538`).
- Version 8 is a version for a whole run. `--apply-rules` with another version is refused over a version-8 stream, and 8 over any other (`NC-GYM-CARD-PROOF-1539`). `card-year succeed` refuses every pair of versions with 8 in it (§2.4).

**A statement line** has, after the late fee that can be charged at most, `, rate <r>%, sum of daily balances <q>, interest <i>, interest this year <y>` (`NC-GYM-CARD-PROOF-1534`). The rate has two decimals, the sum is in cent-days, and the two amounts are plain numbers of cents. Then comes `, pay in full by <YYYY-MM-DD> to avoid interest` or `, interest accrues until paid`, or neither (`NC-GYM-CARD-PROOF-1535`), and at the end `PAST_DUE` where the statement has it (`NC-GYM-CARD-PROOF-1536`). The first statement of E54 ends in

```
, rate 36.50%, sum of daily balances 0, interest 0, interest this year 0, pay in full by 2028-01-24 to avoid interest
```

and the second in

```
, rate 36.50%, sum of daily balances 1122000, interest 1122, interest this year 1122, interest accrues until paid PAST_DUE
```

### 18.2 Streams in the suites

| Name | Stream |
|---|---|
| `interest` | The world leaf's set `interest`, its small world of rules version 8. Well formed; fourteen months, with accounts that keep grace, lose it and regain it, purchases in parts and late fees (`NC-GYM-CARD-PROOF-1540`) |
| `hostile-interest` | `interest` with the mutation kinds of version 8 (`mutation_kinds(8)`) applied once each, but for the nine that aim at an advice or at a late request, 54 to 61 and 63, which have no target in `interest` (`NC-GYM-CARD-PROOF-1541`) |
| `hostile-interest-<kind>` | `interest` with one of the four kinds that version 7 does not have, applied three times (`NC-GYM-CARD-PROOF-1542`) |

What `interest` has to hold is required by the world leaf. `hostile-interest` has a floor of its own (`NC-GYM-CARD-PROOF-1543`).

| Suite | `fast` | `release` adds |
|---|---|---|
| `oracle` | `interest`, `hostile-interest`, every barrier (`NC-GYM-CARD-PROOF-1544`); the interest cases, the sums as fractions and the comparison of versions 7 and 8 (§18.3) | each `hostile-interest-<kind>`, every barrier (`NC-GYM-CARD-PROOF-1545`) |
| `invariants` | `interest`, `hostile-interest` (`NC-GYM-CARD-PROOF-1546`) | each `hostile-interest-<kind>` |
| `kills` | the stream of E54: the fixed plans and `E54-aimed` (§18.6) | `interest`: 3 seeds with 25 kills each (`NC-GYM-CARD-PROOF-1547`), some of them in a charged cycle (`NC-GYM-CARD-PROOF-1548`) |
| `matrix` | — | `interest` in full (`NC-GYM-CARD-PROOF-1549`) |
| `determinism` | — | `interest` (`NC-GYM-CARD-PROOF-1550`) |

`long` adds nothing, and the other suites run no version-8 stream. `matrix` and `determinism` are shown able to fail with one other `interest_sum` (`NC-GYM-CARD-PROOF-1551`). No version-8 stream has goldens or texts.

### 18.3 Interest cases

The worked examples of `../rules/interest-examples.md` are cases of `attack oracle`, at every scale. Those with a line "Run" are one stream each, so the suite has **58 interest streams** and fails when it ran another number (`NC-GYM-CARD-PROOF-1564`). The others are tables, asked of the two programs directly (`NC-GYM-CARD-PROOF-1571`), or statements as text (`NC-GYM-CARD-PROOF-1572`).

- **Streams.** The attack writes each stream itself, as for the expiry cases of §9.5, with a manifest of kind `edited` that states the example's late fees and the default settings of the world leaf for limits, stand-in, parts and interest. The four stand-in parameters of the examples are these defaults, and no request of theirs is late.
- **Pipeline and oracle** must agree on both sinks and, at every barrier, on every slot (`NC-GYM-CARD-PROOF-1565`), and no invariant may be violated (`NC-GYM-CARD-PROOF-1566`).
- **The stated values.** Pipeline (`NC-GYM-CARD-PROOF-1567`) and oracle (`NC-GYM-CARD-PROOF-1568`) are each held by themselves to the values of the example. The check is shown able to fail for each value (`NC-GYM-CARD-PROOF-1569`).
- **Stopped and resumed.** Each stream is also run in two lives, the first of which ends in the middle of a cycle that has lost its grace, where the example has one (`NC-GYM-CARD-PROOF-1570`).
- **The oracle** accepts `R = 8` (`NC-GYM-CARD-PROOF-1563`). It is written from the rules leaf alone, as for every version.

**The sum as fractions.** The check that carries this area has no running sum and no tolerance (`NC-GYM-CARD-PROOF-1573`). It reads the ingress and the statements, never `LEDGER`:

1. Each taken part of a clearing is an item with an amount and a posting day: that of the last instant of its window, which the TICK after it ends. Each late fee and each interest of an earlier statement is an item with the day after its due day or closing day.
2. Each payment is an item with a minus sign and the day of the first instant of its window, that of the TICK before it. The two rules differ only where TICKs are missing (`../rules/interest-design.md` §8.1).
3. The balance of a day is the sum of the items that count on it, and 0 when that is negative. Whether a cycle is charged, and from which part, follows from the statement before it and the payments up to its due day.
4. The interest is an exact fraction, `sum × rate / (365 × 10,000)`, in a type with numerator and denominator.

The sum on the statement must be *equal* to that sum of whole cents over whole days, and the interest is the fraction rounded down. One cent-day of difference fails (`NC-GYM-CARD-PROOF-1574`). A comparison of interest in cents would not do: a day too many on $10 at 20% is about half a cent, and the truncation often swallows it.

**Versions 7 and 8.** With every rate at 0 the two versions give one table but for the bytes that version 8 claims. The suite runs the records of `parts` at both (`NC-GYM-CARD-PROOF-1575`). The records of E1 show the check able to fail (`NC-GYM-CARD-PROOF-1576`).

### 18.4 Invariants

| Invariants | Need | Evaluated |
|---|---|---|
| VI1, VI2, VI3, VI4 | one image | at every barrier of any version-8 stream, clean or not (`NC-GYM-CARD-PROOF-1552`) |
| VI5 | an image and the ingress, TICKs included | at every barrier, clean or not, for a run directory (`NC-GYM-CARD-PROOF-1553`) |
| VI6 | two images | wherever V18 is (`NC-GYM-CARD-PROOF-1554`) |

VS1 to VS6 and VP1 to VP8 are evaluated as at version 7, and V8 to V11, V16 to V18, V27 and V28 have the form they have there (§17.4). V2, V3, V13, V19 and V20 have another form at version 8, that of `../rules/interest-design.md` §8 (`NC-GYM-CARD-PROOF-1555`). §19.4 says which form they have at version 9. What cannot be judged is named as skipped (`NC-GYM-CARD-PROOF-1556`). A report names the slot and a field (`NC-GYM-CARD-PROOF-1557`). Below version 8 the checker names none of the six (`NC-GYM-CARD-PROOF-1558`), and `compare` calls their bytes reserved (`NC-GYM-CARD-PROOF-1559`).

VI5 is a second program for the sum, not a second call of the first one (`NC-GYM-CARD-PROOF-1560`). It takes the posting day of a part from the TICK that ended its window. `APPROVAL.clearing_s` has the time of the last part only.

In each image below the named fields are other ones than the example has, and every other byte is right. The checker must report the invariant of the row and nothing else (`NC-GYM-CARD-PROOF-1561`):

| Image | Judged with | Planted | Reported |
|---|---|---|---|
| E1, 26 Jan | its ingress | slot 3 `interest_sum` 720,001 for 720,000 | VI5 |
| E1, 26 Jan | — | the same | none |
| E48, 2 Feb | its ingress | slot 6 `interest_sum` 926,000, with `new_balance`, `posted_balance` and `open_to_buy` that agree with it | VI5 |
| E48, 2 Feb | — | the same | none |
| E1, 26 Jan | — | slot 3 `interest_sum` −1 | VI1 |
| E2, 2 Feb | — | slot 6 `interest_sum` 1 on a free statement | VI1 |
| E5, 26 Jan | — | slot 3 `grace` 0 for 2 | VI2 |
| E5, 3 Feb | — | slot 3 `grace` 0 for 1 | VI2 |
| E2, 26 Jan | — | slot 3 `grace` 2 for 0, a day after the due day was closed | none |
| E2, 25 Jan | — | slot 3 `grace` 2 for 0, by the step that closed the due day | VI2 |
| E3, 26 Jan | — | slot 3 `grace` 0 beside `past_due` 1 | VI3 |
| E1, 26 Jan | — | slot 2 `rate` 1 on an account that is not open | VI4 |
| E1, 26 Jan | — | slot 1 `rate` 10,001 | VI4 |
| E53, 27 Jan | 26 Jan | slot 3 `grace` 0 for 2 | VI6 |
| E53, 27 Jan | — | the same | none |
| E24, 3 Feb | — | slot 6 `minimum_due` one cent too low, 3,783 | V19 |
| E1, 26 Jan | — | slot 3 `grace` 6 for 2 | VI2 |
| E1, 3 Feb | — | slot 5 `flags` 4 for 0 | VI2 |
| E1, 1 Jan | — | slot 3 `grace` 2 for 0, with no statement cut | VI2 |
| E1, 3 Feb | — | slot 5 `flags` 2 for 0, on the first statement | VI2 |
| E2, 20 Jan | — | slot 3 `grace` 2 for 0, before the due day | VI2 |
| E9, 26 Jan | — | slot 3 `grace` 2 for 0, after a statement in credit | VI2 |
| E32, 3 Feb | — | slot 6 `flags` 2 for 0 and slot 3 `grace` 1 for 0, after a statement that was not tested | VI2 |
| E9, 3 Feb | — | slot 6 `flags` 2 for 0 and slot 3 `grace` 1 for 0, after a statement in credit | VI2 |
| E5, 3 Feb | — | slot 6 `flags` 0 for 2, as after a free cycle: its `interest_sum` 0, with `new_balance` 20,000 and with `posted_balance`, `open_to_buy` and `grace` that agree with it | VI2 |
| E2, 3 Feb | — | slot 6 `flags` 1 for 0 | VI3 |
| E48, 2 Feb | — | slot 6 `interest_sum` −1, with `new_balance` 29,000 and with `posted_balance` and `open_to_buy` that agree with it | VI1 |

Each condition of VI1 to VI6, and that of V19, is one that some row needs: a checker without it misses the row (`interest_check.py conditions` in `gym/card-year/third-model/interest/`).

The wrong programs that satisfy every invariant are in `../rules/interest-design.md` §9. The checker is run on those that show in a text and expected to miss them (`NC-GYM-CARD-PROOF-1562`).

### 18.5 Claims

| Id | Claim | Attacks |
|---|---|---|
| R12, in part | At rules version 8 the interest of every statement is the exact fraction of the sum of daily balances, rounded down once. An account that pays in full pays none, and one that misses pays for no day of an earlier cycle and for nothing that it repaid in time. This holds also when a purchase is cleared in parts, when TICKs are missing, and when the run was killed between any two days of a cycle | the interest cases of §18.3, stopped and resumed as well; the sums as fractions; `interest` and `hostile-interest`; VI1 to VI6; `E54-aimed` and, from the scale `release` on, seeded kills over `interest` |

Not attacked, or known to be false:

| Id | Claim | Why not |
|---|---|---|
| — | The order of payments among rates (12 CFR 1026.53) | **Not exercised**. An account without an offer has one rate, so there is nothing to order. What a run with offers claims is in §26.5. No text of a run without them may say that the section is met (`NC-GYM-CARD-RULES-INTEREST-064`) |
| — | A statement carries all that 12 CFR 1026.7(b) asks for | **False**. `../rules/interest-design.md` §7 lists what is left out |
| — | Interest is adjusted after a dispute or a returned payment | Not claimed. At version 8 neither exists. Disputes are rules version 11 (§21.5) |
| — | Interest under storage faults, lost writes, failed calls, exhaustive kills, the engine attacks and kills from outside | **Not attacked**. `sim`, `power`, `errors`, `barriers`, `engine` and `external` run no version-8 stream |
| — | The invariants notice every wrong sum from one table | **False**, shown by the rows of §18.4 that report none. With the ingress VI5 finds them |
| — | Balances near the 64-bit limit | In a run they cannot arise from the records of a test: the last rows of E45 and E46 ask the two divisions directly |
| — | A run or a year that changes to or from version 8 | Not claimed: refused (§18.1) |
| R6, in part | Interest on what the network approved | **Not attacked**. No request of `interest` or of an interest case is late, so in no generated stream of the suites, and in no case, does an approval by the network bear interest. The rules make no difference: what is posted bears interest whoever approved it |
| — | No operator and no step allocates at version 8 while the network answers | **Not attacked**. The allocation test runs `interest`, where nothing is late, and `standin` at version 6 |
| — | Interest over a full-size year | **Not attacked**. `interest` is small, and `year` is a version-2 stream |

### 18.6 Kills in a charged cycle: `E54-aimed`

At every scale `attack kills` makes one run of explicit plans over the stream of E54 (`NC-GYM-CARD-PROOF-1577`). The purchase of 30,000 cents is not paid, its due day is 24 January, and the two parts of the second purchase were posted before. Four lives are killed, in this order:

| Kill | Survivor | What the next life must do |
|---|---|---|
| when the handler returns from the TICK of 25 January 00:00 | 24 | make the full-balance test again: the sum goes from 102,000 to 802,000 once |
| right after the commit of epoch 28 | 28 | go on from 922,000 and a mark that only the slot has |
| when the handler returns from the TICK of 2 February 00:00 | 32 | close the cycle again and charge 1,122 once |
| right after the commit of epoch 33 | 33 | charge the new cycle from its first day |

Every kill before the close leaves an image whose sum has to live to the end of the cycle, so a day that is lost or added twice stands on the statement. Sinks and last barrier are compared with the oracle, and slot 6 with the values of the example (`NC-GYM-CARD-PROOF-1578`); the checks are shown able to fail (`NC-GYM-CARD-PROOF-1579`). Kills over version-8 streams are counted on lines of their own (`NC-GYM-CARD-PROOF-1580`).

### 18.7 Mutants and allocations

The mutants of interest are made in `card.edge`, in `card.issuer`, in settlement and in the report (`NC-GYM-CARD-PROOF-1581`). "E" names an interest case; where several fail, the first is named:

| Mutant | Caught by |
|---|---|
| A rate above 100% is accepted | E39 |
| A rate of 100% is refused | E13 |
| Byte 65 of an opening is not checked | E39 |
| A repeated opening changes the rate | E40 |
| Purchases are owed on every day their step closes | E28 |
| Purchases are never owed on the last closed day | E26 |
| Purchases are always owed on the last closed day | E29 |
| Of a second part the whole posted amount is left out | E58 |
| Only an approval's first posting is left out of the closed days | E58 |
| A second part is owed from the day of the first | E54 |
| A part of an expired approval costs nothing | E56 |
| A reversal pays back what is posted | E57 |
| A hold bears interest | E54 |
| A day in credit lowers the sum | E12 |
| A free cycle adds the whole balance | E1 |
| A charged cycle adds its purchases only | E1 |
| In a free cycle payments lower the day's purchases | E7 |
| An account that is not open adds its purchases | E49 |
| The due day is added after its tests | E1 |
| A late fee bears interest from the due day | E22 |
| A late fee bears no interest | E22 |
| Interest that is not paid bears no interest | E10 |
| The unpaid part counts from the closing day | E1 |
| The unpaid part counts to the day before the due day | E1 |
| The whole statement is charged when a part is unpaid | E4 |
| Nothing is charged for the days before grace ended | E1 |
| The unpaid part is added in a charged cycle too | E11 |
| A balance paid to the cent loses grace | E2 |
| An unpaid late fee does not cost grace | E69 |
| The minimum in time keeps grace | E4 |
| Grace lasts to the end of the cycle in which it is lost | E1 |
| A payment after the due day gives grace back | E3 |
| Grace comes back with the statement that is paid | E1 |
| Grace never comes back | E10 |
| The interest of a free cycle is charged | E1 |
| The sum of a free cycle is carried on | E1 |
| Interest is rounded to the nearest cent | E11 |
| A part of a cent is rounded up | E4 |
| The average is formed first and truncated | E3 |
| The daily rate is truncated first | E7 |
| A leap year has 366 days | E1 |
| A year has 360 days | E1 |
| The statement shows the balance before interest | E1 |
| Interest is a purchase of the cycle | E1 |
| The minimum leaves the interest out | E13 |
| The interest comes on top of the 2,500 | E1 |
| The flag shows how the cycle began | E1 |
| The flag shows that interest was charged | E10 |
| A rate of 0 keeps no sum and no mark | E19 |
| The sum is kept beside the table | `E54-aimed` of the suite `kills`. E54 without a stop is run on it as well and is expected to pass (`NC-GYM-CARD-PROOF-1582`) |
| The marks of grace are kept beside the table | `E54-aimed` of the suite `kills`. E54 without a stop is run on it as well and is expected to pass (`NC-GYM-CARD-PROOF-1582`) |
| The year to date goes by the cut day | E67, by the line of the statement (`NC-GYM-CARD-PROOF-1572`). The invariant checker misses it |
| The year to date is divided once | E67, by the line of the statement (`NC-GYM-CARD-PROOF-1572`). The invariant checker misses it |
| The year to date never starts again | E25, by the line of the statement (`NC-GYM-CARD-PROOF-1572`). The invariant checker misses it |
| The date to avoid interest is on every statement | E47, by the line of the statement (`NC-GYM-CARD-PROOF-1572`). The invariant checker misses it |
| A statement at a rate of 0 shows a date | E51, by the line of the statement (`NC-GYM-CARD-PROOF-1572`). The invariant checker misses it |

The allocation test of §11.4 also runs `interest`, in the partitions `4` and `1,1,1,1` with verification on and off (`NC-GYM-CARD-PROOF-1583`). A step that visits every approval and one that visits noted approvals are both required of it, an ignored TICK is not.

### 18.8 Decisions & Alternatives

| Decision | Chosen | Alternatives | Reason |
|---|---|---|---|
| **What is compared** | The sum in cent-days, for equality | The interest in cents; the interest within a cent | Truncation hides a wrong day. The sum is a whole number and needs no tolerance. |
| **Expected values of the interest cases** | Those of `../rules/interest-examples.md`, by reference | A table here | A copy would be a second place to correct. |
| **The aimed run** | Over the case with two parts | Over E1 | The parts are the place where a sum can be wrong by a day although the balance is right. |
| **`interest` in `matrix`** | From the scale `release` on | At `fast` as well | Version 8 adds no operator. `matrix` runs `limits` at `fast`, with the same chain. |
| **The text of a statement** | On the line of `report statements` | A page for each statement | The other parts of a statement are on that line. |

## 19. Rules Version 9: Merchant Refunds

Version 9 is version 8 with refunds. What this document says of a version-8 stream or image holds for one of version 9 as well, with the same exceptions and with what this section adds. What it says of changed years does not: none changes to or from version 9.

### 19.1 Commands

- `--rules-version 9` makes a stream of version 9 (`NC-GYM-CARD-PROOF-1601`). A set of a lower version gets the world leaf's defaults for what it lacks (`NC-GYM-CARD-PROOF-1603`). The seven settings of `../world/world-design.md` §17.1 have flags from `--refunds-per-account` to `--refund-days-max`, which are usage errors at every version but 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 20 and 21 (`NC-GYM-CARD-PROOF-1602`); those of versions 6, 7 and 8 are accepted as well. The set `year` needs `--approvals-per-account 1024` beside it, as at version 7 (`NC-GYM-CARD-PROOF-1454`).
- **Too few places.** Parameters that could give an account more refunds than places are refused before a stream is made (`NC-GYM-CARD-PROOF-1604`). A manifest that states more refunds for an account than places is refused before a record is applied (`NC-GYM-CARD-PROOF-1605`).
- `run` prints a line for refunds after the line `interest` (`NC-GYM-CARD-PROOF-1606`). Its last number is the one to look at: money that a merchant sent and no account received.
- Version 9 is a version for a whole run. `--apply-rules` with another version is refused over a version-9 stream, and 9 over any other (`NC-GYM-CARD-PROOF-1610`). `card-year succeed` refuses every pair of versions with 9 in it (§2.4).
- Below version 9 no text names a refund or one of the invariants VR1 to VR8 (`NC-GYM-CARD-PROOF-1609`).

```
refunds <n> for <cents>, above their purchase <n>, of a purchase never charged <n>, rejected <n>
```

**A statement line** is that of version 8 (§18.1) with the refunds of its cycle after the payments: `, payments <cents>, refunds <cents>, minimum due <cents>` (`NC-GYM-CARD-PROOF-1607`). The statement slot has no byte for them. The report adds up the REFUND slots whose `credited_cycle` is the statement's cycle, and six amounts of the line explain the new balance (`NC-GYM-CARD-PROOF-1635`). Below the line stands one for each of these refunds (`NC-GYM-CARD-PROOF-1608`), as `NC-GYM-CARD-RULES-REFUND-061` asks. The second statement of RF2 ends in the first line here and is followed by the second:

```
payments 0, refunds 60000, minimum due 3125, late fee 2500, fees this year 2500, late fee up to 4100, rate 0.00%, sum of daily balances 2180000, interest 0, interest this year 0 PAST_DUE
refund account 0 cycle 1 number 0 credited 2028-01-10 60000
```

The form is `refund account <a> cycle <c> number <k> credited <date> <cents>`, with ` OVER_REFUNDED`, ` NOT_POSTED` and ` AFTER_TEST` after it where the refund has the mark.

### 19.2 Streams in the suites

| Name | Stream |
|---|---|
| `refunds` | The world leaf's set `refunds`, its small world of rules version 9. Well formed (`NC-GYM-CARD-PROOF-1611`) |
| `hostile-refunds` | `refunds` with every mutation kind of version 9 (`mutation_kinds(9)`) applied once each, but for the nine that aim at an advice or at a late request, 54 to 61 and 63, which have no target in `refunds` (`NC-GYM-CARD-PROOF-1612`) |
| `hostile-refunds-<kind>` | `refunds` with one of the eleven kinds that version 8 does not have, applied three times (`NC-GYM-CARD-PROOF-1613`) |

What `refunds` has to hold is required by the world leaf. `hostile-refunds` has a floor of its own (`NC-GYM-CARD-PROOF-1614`), because no well-formed stream has a repeat or a refund marked `NOT_POSTED`. That a refund waits at a barrier is required of the stream made for it (`NC-GYM-CARD-PROOF-1615`).

| Suite | `fast` | `release` adds |
|---|---|---|
| `oracle` | `refunds`, `hostile-refunds`, every barrier (`NC-GYM-CARD-PROOF-1616`); the refund cases and the comparisons of versions 8 and 9 (§19.3) | each `hostile-refunds-<kind>`, every barrier (`NC-GYM-CARD-PROOF-1617`) |
| `invariants` | `refunds`, `hostile-refunds` (`NC-GYM-CARD-PROOF-1618`) | each `hostile-refunds-<kind>` |
| `kills` | the stream of the refund case RF50: the fixed plans and `RF50-aimed` (§19.6) | `refunds`: 3 seeds with 25 kills each (`NC-GYM-CARD-PROOF-1619`) |
| `matrix` | — | `refunds` in full (`NC-GYM-CARD-PROOF-1620`) |
| `determinism` | — | `refunds` (`NC-GYM-CARD-PROOF-1621`) |

`long` adds nothing, and the other suites run no version-9 stream. `matrix` and `determinism` are shown able to fail with one other `new_part` (`NC-GYM-CARD-PROOF-1622`). No version-9 stream has goldens or texts.

### 19.3 Refund cases

The worked examples of `../rules/refunds-examples.md`, and those with interest of `../rules/refunds-interest-examples.md`, are cases of `attack oracle`, at every scale. RX4 is a table of run parameters and is asked of the two programs directly (`NC-GYM-CARD-PROOF-1633`), and RX6 one of refusals, which is asked of the command (`NC-GYM-CARD-PROOF-1634`). The others are one stream each, 65 of the first file and the 12 of the second, so the suite has **77 refund streams** and fails when it ran another number (`NC-GYM-CARD-PROOF-1626`). RX3 runs at the lower version that it names, all others at version 9.

- **Streams.** The attack writes each stream itself, as for the parts cases of §17.3, with a manifest of kind `edited` that states the example's `refunds_per_account`, a `refund_permille` and a `refunds_most_per_account` of 0 and the default for each other setting. The four stand-in parameters of the examples are these defaults, and no request of theirs is late.
- **Pipeline and oracle** must agree on both sinks and, at every barrier, on every slot (`NC-GYM-CARD-PROOF-1627`), and no invariant may be violated (`NC-GYM-CARD-PROOF-1628`).
- **The stated values.** Pipeline (`NC-GYM-CARD-PROOF-1629`) and oracle (`NC-GYM-CARD-PROOF-1630`) are each held by themselves to the values of the example, the pipeline at the barriers that §9.4 gives. The check is shown able to fail for each value (`NC-GYM-CARD-PROOF-1631`).
- **Stopped and resumed.** Each stream of version 9 is also run in two lives (`NC-GYM-CARD-PROOF-1632`). RF50 and RF51 say where the first ends.
- **The oracle** accepts `R = 9` (`NC-GYM-CARD-PROOF-1623`) and refuses what the rules refuse (`NC-GYM-CARD-PROOF-1624`). Below version 9 it does not read `F` (`NC-GYM-CARD-PROOF-1625`). It is written from the rules leaf alone, as for every version.

**Versions 8 and 9.** On a stream without a refund the two versions give one table but for the two fields of a posting (`NC-GYM-CARD-RULES-REFUND-005`). The suite runs the records of `parts`, of `interest` and of P1 at both (`NC-GYM-CARD-PROOF-1636`). The records of RF1 show the check able to fail (`NC-GYM-CARD-PROOF-1637`).

**`card.issuer` writes one slot.** For a `REFUND` a test hands the operator the record alone and looks at the whole table afterwards (`NC-GYM-CARD-PROOF-1638`). An operator that credits the account itself must fail it (`NC-GYM-CARD-PROOF-1639`).

### 19.4 Invariants

| Invariants | Need | Evaluated |
|---|---|---|
| VR1 to VR5 | one image | at every barrier of any version-9 stream, clean or not (`NC-GYM-CARD-PROOF-1640`) |
| VR6 | one image, and the ingress to know that the barrier is clean | where V14 to V16 are (`NC-GYM-CARD-PROOF-1641`) |
| VR7 | two images | wherever V18 is (`NC-GYM-CARD-PROOF-1642`) |
| VR8 | an image and the ingress | at every barrier, clean or not, for a run directory (`NC-GYM-CARD-PROOF-1643`) |

VS1 to VS6, VP1 to VP8 and VI1 to VI6 are evaluated as at version 8, and V8 to V11, V16 to V19, V27 and V28 have the form they have there (§17.4, §18.4). V2, V3, V4, V13, V20, V24 and V25 have another form at version 9, that of `../rules/refunds-design.md` §8, and VI2 and VI5 that of `NC-GYM-CARD-RULES-REFUND-094` and `NC-GYM-CARD-RULES-REFUND-095` (`NC-GYM-CARD-PROOF-1644`). What cannot be judged is named as skipped (`NC-GYM-CARD-PROOF-1645`). Below version 9 the checker names none of the eight (`NC-GYM-CARD-PROOF-1646`), and `compare` calls the bytes 32 to 35 and 51 of an APPROVAL slot reserved (`NC-GYM-CARD-PROOF-1647`).

In each image below the values of one row are other ones than the example states, and every other byte is right. The checker must report the invariant of the row and nothing else (`NC-GYM-CARD-PROOF-1648`):

| Image | Judged with | Slot | Field | Right | Planted | Reported | The wrong rule behind it |
|---|---|---|---|---|---|---|---|
| RF2, epoch 11 | — | 17 | `credited_day` | 21,193 | 21,194 | VR1 | the day of the TICK |
| RF2, epoch 11 | — | 9 | `last_cycle_posted` | 60,000 | 60,001 | VR2 | the field is not what was posted |
| RF2, epoch 11 | — | 17 | `marks` | 0 | 2 | VR3 | a purchase that is posted counts as never charged |
| RF2, epoch 11 | — | 17 | `marks` | 0 | 4 | VR4 | a refund in time counts as too late |
| RF2, epoch 11 | clean barrier | 18 | `legs`, `refund_amount` | 0, 0 | 1, 1 | VR6 | a refund is forgotten |
| RF2, epoch 12 | epoch 11 | 17 | `new_part` | 60,000 | 59,999 | VR7 | a credited refund changes |
| RF2, epoch 11 | its ingress | 17 | `refund_s` | 901,200 | 901,201 | VR8 | the slot is not what the record said |
| RF2, epoch 11 | — | 17 | reserved byte 20 | 0 | 1 | V13 | a field that no rule defines |
| RF2, epoch 11 | — | 17 | reserved byte 51 | 0 | 1 | V13 | the same |
| RF2, epoch 11 | — | 9 | reserved byte 36 | 0 | 1 | V13 | the same |

**VR5 has no row.** It follows from V4, V20 and VR3, so a table that breaks it breaks one of them as well. It is evaluated because it says the point of the area in one sentence: no late fee for an account that owes nothing.

The table in `../rules/refunds-design.md` §9 lists wrong programs that satisfy every invariant which needs no ingress. The checker is run on them without the ingress and expected to miss them (`NC-GYM-CARD-PROOF-1649`). With the ingress VI5 finds those that change a sum of daily balances (`../rules/refunds-design.md` §8.1). Six of the table do so over the example that it names: RF2, RF17, RF19, RF44, RF47 and RF57. The checker is run on these with the ingress as well and must report VI5 (`NC-GYM-CARD-PROOF-1657`).

### 19.5 Claims

| Id | Claim | Attacks |
|---|---|---|
| R8, in part | At rules version 9 money that a merchant sends back is credited once, in full, by the step that ends its window, whether it fits its purchase, exceeds it or names none; a due test asks for the lesser of the minimum and what earlier cycles' money leaves of the statement; and no late fee exceeds that. The full balance is tested against what is left as well, and a refund lowers the balance that bears interest from the day in which its window ends. This holds also when a refund is repeated or crosses a cycle close, and when the run was killed between its arrival, its credit and the due test | the refund cases of §19.3, stopped and resumed as well; `refunds` and `hostile-refunds`; VR1 to VR8, VI2, VI5 and V2, V3, V4, V20, V24 and V25; `RF50-aimed` and, from the scale `release` on, seeded kills over `refunds` |

Not attacked, or known to be false:

| Id | Claim | Why not |
|---|---|---|
| — | Every refund a merchant sends is credited | **False**. One beyond the last place is dead-lettered. A generated stream has none, and a run counts them |
| — | One refund is credited once also when it comes under two numbers | **False**. Both are credited. The rules know a refund by its number alone |
| — | A refund whose number was used before leaves a trace | **False**. It changes no byte and is not dead-lettered. Only the ingress has it |
| — | The invariants notice every wrong due test | **False** without the ingress, shown by the test of §19.4. With it VI5 finds the wrong programs that change a sum of daily balances, and no others. The comparison with the oracle finds each, and the refund cases state the values |
| — | The mark is fair to the cardholder | Not claimed. It depends on when the merchant sends the record and on the purchase it names (`../rules/refunds-design.md` §9) |
| — | Refunds under storage faults, lost writes, failed calls, exhaustive kills, the engine attacks and kills from outside | **Not attacked**. `sim`, `power`, `errors`, `barriers`, `engine` and `external` run no version-9 stream, and `matrix` and `determinism` run one from the scale `release` on |
| — | A run or a year that changes to or from version 9 | Not claimed: refused (§19.1) |
| R6, in part | A refund of a purchase that the network approved | **Not attacked**. No request of `refunds` or of a refund case is late. The rules make no difference: such a purchase is refunded like any other |
| — | No operator and no step allocates at version 9 while the network answers | **Not attacked**. The allocation test runs `refunds`, where nothing is late, and `standin` at version 6 |
| — | Refunds over a full-size year | **Not attacked**. `refunds` is small, and `year` is a version-2 stream |

### 19.6 Kills around a refund: `RF50-aimed`

At every scale `attack kills` makes one run of explicit plans over the stream of RF50 (`NC-GYM-CARD-PROOF-1650`). The refund arrives on 10 January 10:20, a CHECKPOINT follows at 10:40 with no TICK between them, and the record comes again at 10:50. Four lives are killed, in this order:

| Kill | Survivor | What the next life must do |
|---|---|---|
| right after the commit of epoch 11 | 11 | find the waiting refund in the image and know the record of 10:50 as a repeat |
| when the handler returns from the TICK of 10 January 11:00 | 11 | credit the refund again: the first credit was in memory only |
| right after the commit of epoch 12 | 12 | leave the refund as it is |
| when the handler returns from the TICK of 25 January 00:00 | 25 | ask for 2,000 again, from the refund in the image, and charge the fee once |

Sinks and last barrier are compared with the oracle, and the slots 17 and 6 with the values of the example (`NC-GYM-CARD-PROOF-1651`); the checks are shown able to fail (`NC-GYM-CARD-PROOF-1652`). Kills over version-9 streams are counted on lines of their own (`NC-GYM-CARD-PROOF-1653`).

### 19.7 Mutants and allocations

The mutants of refunds are made in `card.edge`, in `card.issuer` and in settlement (`NC-GYM-CARD-PROOF-1654`). "RF", "RX" and "RI" name a refund case:

| Mutant | Caught by |
|---|---|
| Newest first: a refund gives back what the current cycle posted before what earlier ones did | RF17 |
| A refund is no reason to ask for less | RF1 |
| Every refund counts as old | RF2 |
| What is asked for is bounded by what the account owes | RF4 |
| A refund that names no purchase counts as new | RF8 |
| A refund counts as a payment | RF1 |
| A refund is taken off the purchases of the cycle | RF1 |
| A refund counts as a purchase in the number of them | RF11 |
| The balance does not fall below 0 | RF7 |
| A refund is cut to what was posted | RF5 |
| A refund of a purchase never charged is not credited | RF5 |
| `last_cycle_posted` goes on adding across a cut | RF17 |
| `last_cycle_posted` holds the last posting alone | RF46 |
| `last_cycle` is the cycle of the first posting | RF17 |
| A closed cycle clears `last_cycle` | RF2 |
| Two refunds can take the same new part | RF22 |
| Only the refunds of this cycle count as given back | RF44 |
| Nothing earlier is seen as given back | RF19 |
| A refund above its purchase is new in full | RF6 |
| The excess of a refund counts for nothing | RF6 |
| A refund marked `NOT_POSTED` counts for nothing | RF5 |
| A refund of the last window before the due day comes too late | RF15 |
| Refunds of earlier cycles count again | RF53 |
| The late fee is bounded by the printed minimum | RF3 |
| The statement is rewritten with what is asked for | RF1 |
| `OVER_REFUNDED` looks at one refund alone | RF22 |
| `OVER_REFUNDED` at equality | RF1 |
| A purchase never charged is over-refunded | RF5 |
| `AFTER_TEST` from the day of the refund | RF26 |
| `AFTER_TEST` only when a minimum was missed | RF55 |
| `credited_day` is the day of the TICK | RF12 |
| `credited_day` is the day of the refund | RF56 |
| A refund is credited before the approvals are settled | RF47 |
| The last number is credited first | RF48 |
| A repeated refund is credited again | RF41 |
| A repeated refund adds its amount | RF41 |
| The last record with a number counts while it waits | RF41 |
| A refund needs an open account | RF43 |
| A refund raises the open-to-buy at intake | RF54 |
| A refund ends the hold of its purchase | RF32 |
| A refund lowers what is posted for its purchase | RF1 |
| A refund gives a place of the request limit back | RF49 |
| A refund must name a purchase | RF8 |
| Another account's purchase can be named | RX1 |
| The zero bytes of the payload are not read | RX1 |
| An unnamed refund also uses up what a purchase has left | RF57 |
| An unnamed refund uses up the new part of a purchase | RF43 |
| Refunds are credited after the closed days of the step | RF12 |
| The crediting ends at the first number that was not used | RF60 |
| `OVER_REFUNDED` counts only the refunds of the same cycle | RF61 |
| `OVER_REFUNDED` is set on the earlier refunds as well | RF61 |
| A refund stamped `END_NS` is accepted | RX1 |
| The time of a refund has no lower bound | RX1 |
| A refund of the day before the range is not accepted | RF58 |
| `secondary_value` is not read | RX1 |
| Bit 0 of `record_flags` is not read | RX1 |
| The greatest amount is not accepted | RF59 |
| The issuer of a refund must be that of the account | RF59 |
| A refund beyond the last place takes one of the next account | RX1 |
| Settlement keeps the waiting refunds in its own memory alone | `RF50-aimed` of the suite `kills`. RF50 without a stop is run on it as well and is expected to pass (`NC-GYM-CARD-PROOF-1655`) |
| The full balance that is tested is the printed new balance | RI1 |
| A free cycle does not take the new parts of refunds off its purchases | RI2 |
| Of a purchase that came back in the same late step the whole amount is left out of the closed days | RI11 |
| `card.issuer` lowers `posted_balance` when it takes a refund | the test of single steps in §19.3 |

The allocation test of §11.4 also runs `refunds`, in the partitions `4` and `1,1,1,1` with verification on and off (`NC-GYM-CARD-PROOF-1656`). A step that visits every approval and one that visits noted approvals are both required of it, an ignored TICK is not.

### 19.8 Decisions & Alternatives

| Decision | Chosen | Alternatives | Reason |
|---|---|---|---|
| **Refunds of a statement** | A sum on its line and a line for each | The sum alone; the lines alone | Without the sum the amounts of the line do not explain the balance. 12 CFR 1026.7(b)(3) asks for each credit with its date. |
| **Rejected refunds in the output of `run`** | A number on the line `refunds` | An exit code of its own | The dead letters are right by the rules. The number says that a merchant's money was not credited. |
| **Fixtures** | `refunds`, `hostile-refunds` and one for each new mutation kind | One for each of the 94 kinds | The other kinds act on version 9 as on the versions before it. |
| **The aimed run** | Over a refund that waits at a barrier | Over a restart between a purchase and its refund | The waiting refund is the one state that a program can lose. RF51 is run in two lives by the suite `oracle`. |
| **Expected values of the refund cases** | Those of `../rules/refunds-examples.md` and `../rules/refunds-interest-examples.md`, by reference | A table here | A copy would be a second place to correct. |

## 20. Rules Version 10: How a Card Was Presented

Version 10 is version 9 with a presentation on every request (`../rules/front-of-path-design.md`). What this document says of a version-9 stream or image holds for one of version 10 as well, with the same exceptions and with what this section adds. None changes to or from version 10. *Proven*, *claimed* and *refused* are the words of §1 there.

The new question is whether a request that is not genuine is refused. A suite can only answer it with such requests in the stream, so the floors below count for more than the comparisons they stand beside.

### 20.1 Commands

- `--rules-version 10` makes a stream of version 10 (`NC-GYM-CARD-PROOF-1681`). A set of a lower version gets the world leaf's defaults for what it lacks (`NC-GYM-CARD-PROOF-1683`), and has forged requests among them. The ten settings of `../world/world-design.md` §18.1 have flags from `--online-permille` to `--forged-claim-permille`, which are usage errors at every version below 10 (`NC-GYM-CARD-PROOF-1682`). Those of the versions from 6 to 9 are accepted as well. The set `year` needs `--approvals-per-account 1024` beside it, as at version 7 (`NC-GYM-CARD-PROOF-1454`).
- `run` prints on the line `responses` the names of version 9, which are those of version 6, since no code says "refused" (`NC-GYM-CARD-PROOF-1684`), and directly after the line `advices` one line `presentations` with the number of approvals that are proven and claimed, and the number of requests that were refused, found among the dead letters (`NC-GYM-CARD-PROOF-1685`). `report decisions` prints the entry mode and the result of each approval (`NC-GYM-CARD-PROOF-1686`). Below version 10 no text names any of these or one of the invariants VF1 to VF4 (`NC-GYM-CARD-PROOF-1687`).
- `run` expects dead letters of a well-formed stream here: two for each refused request, a number that the manifest gives (`NC-GYM-CARD-PROOF-050`).
- A statement line is that of version 9. It says nothing of how a purchase was presented.
- Version 10 is a version for a whole run. `--apply-rules` with another version is refused over a version-10 stream, and 10 over any other (`NC-GYM-CARD-PROOF-1688`).

### 20.2 Streams in the suites

| Name | Stream |
|---|---|
| `presented` | The world leaf's set `presented`, its small world of rules version 10. Well formed; `standin` with a presentation on every request, no part, reversal, interest or refund, one request in seven forged, and checkouts that failed (`NC-GYM-CARD-PROOF-1689`) |
| `hostile-presented` | `presented` with the 64 mutation kinds of version 6 and the eleven of version 10 applied once each (`NC-GYM-CARD-PROOF-1690`). The kinds that versions 7 to 9 add are run over the streams of those versions |
| `hostile-presented-<kind>` | `presented` with one of the eleven kinds that version 9 does not have, applied three times (`NC-GYM-CARD-PROOF-1691`) |

What `presented` has to hold is required by the world leaf (`../world/world-design.md` §18.2). `hostile-presented` has a floor of its own, found from the records alone: a malformed leg, a contradiction, a request whose legs differ, and a genuine request behind a refused one with its number (`NC-GYM-CARD-PROOF-1692`).

| Suite | `fast` | `release` adds |
|---|---|---|
| `oracle` | `presented`, `hostile-presented`, every barrier (`NC-GYM-CARD-PROOF-1693`); the front cases and the comparison of versions 9 and 10 (§20.3) | each `hostile-presented-<kind>`, every barrier (`NC-GYM-CARD-PROOF-1694`) |
| `invariants` | `presented`, `hostile-presented` (`NC-GYM-CARD-PROOF-1695`) | each `hostile-presented-<kind>` |
| `kills` | the stream of the front case F27, with the fixed plans and `F27-aimed` (§20.3) | `presented`: 3 seeds with 25 kills each (`NC-GYM-CARD-PROOF-1696`) |
| `matrix` | `presented`, 25 cells: the note of `card.edge` crosses to other threads (`NC-GYM-CARD-PROOF-1697`) | `presented` in full |
| `determinism` | — | `presented` (`NC-GYM-CARD-PROOF-1698`) |

`long` adds nothing, and the other suites run no version-10 stream. `matrix` and `determinism` are shown able to fail with an output in which one approval has another `presentation` (`NC-GYM-CARD-PROOF-1699`). No version-10 stream has goldens or texts.

**The suite counts what it refused.** `attack oracle` counts over its version-10 streams the refused requests that credit or the network would have approved: it gives the same stream to a second oracle whose requests all count as proven. When it finds none in time, or none late, the suite fails, whatever the comparisons say (`NC-GYM-CARD-PROOF-1700`).

**The account must not notice.** Over the same streams the suite takes the refused legs out and runs the rest. Tables at every barrier, egress and the other dead letters must be those of the whole stream, for the pipeline and for the oracle, each by itself (`NC-GYM-CARD-PROOF-1693`).

### 20.3 Front cases

The worked examples of `../rules/front-of-path-examples.md` are cases of `attack oracle`, at every scale. F13, F14, F30 and F31 are tables of legs, bytes and parameters, and are asked of the two programs directly (`NC-GYM-CARD-PROOF-1708`). The others are one stream each, F29 at rules version 6 and all others at 10, so the suite has **31 front cases** and fails when it ran another number (`NC-GYM-CARD-PROOF-1703`).

- **Streams.** The attack writes each stream itself, as for the stand-in cases of §9.8, CHECKPOINTs included, with a manifest of kind `edited`.
- **Pipeline and oracle** must agree on both sinks and, at every barrier, on every slot (`NC-GYM-CARD-PROOF-1704`), and no invariant may be violated (`NC-GYM-CARD-PROOF-1705`).
- **The stated values.** The pipeline and the oracle are each held by themselves to the values of the example (`NC-GYM-CARD-PROOF-1706`). The check is shown able to fail for each value (`NC-GYM-CARD-PROOF-1707`).

**The keyed value.** Two programs compute it, and both could be wrong in the same way. So each is held by itself to something it did not make:

| Held to | What it shows |
|---|---|
| RFC 4231, test cases 1 to 7 (`NC-GYM-CARD-PROOF-1709`) | the hash and the keyed construction, for keys shorter and longer than a block, and for messages of up to 152 bytes. No case has a key of exactly 64 bytes; the key of the card year has 32 |
| the 60 messages and values of `gym/card-year/third-model/front-of-path/vectors.json` (`NC-GYM-CARD-PROOF-1710`) | key and cut to eight bytes, by two further programs |
| the two records of F30 (`NC-GYM-CARD-PROOF-1708`) | which record byte stands where in the message |
| a chip record whose value has each of its 64 bits inverted in turn, as `AUTH_DECIDE` and as `AUTH_RECORD` (`NC-GYM-CARD-PROOF-1711`) | that all eight bytes are compared, on both legs |

**Versions 9 and 10.** A request that is not refused moves no cent (`NC-GYM-CARD-RULES-FRONT-003`). The suite makes `presented` with nothing forged and no authentication that fails, runs it at version 10, and runs the version 9 stream of the same parameters at 9. Pipeline and oracle must each give the same tables but for `presentation` and `RUN_TAG`, the same dead letters, and the same egress but for payload bytes `20..32` and the CRC (`NC-GYM-CARD-PROOF-1712`). The check is shown able to fail with `presented` itself (`NC-GYM-CARD-PROOF-1713`).

**Single steps.** A test hands every record of the front cases and of `hostile-presented` to `card.edge` alone and compares the whole table and the record: nothing may have changed but `op_scratch[0]` of an authorization leg that passed (`NC-GYM-CARD-PROOF-1714`). The three later operators get every authorization leg with `op_scratch[0]` 0, 3, 4 and 255 as well, and must answer it as they do with a right note, and store the result 3 for the record leg (`NC-GYM-CARD-PROOF-1715`).

**A kill between the legs: `F27-aimed`.** At every scale `attack kills` makes a run of explicit plans over the stream of F27, with these lives killed in this order (`NC-GYM-CARD-PROOF-1716`):

| Kill | What the next life must do |
|---|---|
| right after the commit between the two legs | answer the genuine message with the number of a refusal it has not seen, and store the presentation of both record legs |
| when the handler returns from the TICK of 1 January 10:00 | the same again: both were in memory only |
| right after the commit that follows that TICK | keep both approvals, with `presentation` 33 and 34 |

Sinks and every barrier are compared with the oracle. The image that the second life begins with must hold no trace of request 0, a log entry for request 1 and an approval without a record leg, and the DLQ one record, or the kill has shown nothing (`NC-GYM-CARD-PROOF-1717`). The kills over version-10 streams are counted on lines of their own (`NC-GYM-CARD-PROOF-1718`).

### 20.4 Invariants

| Invariants | Need | Evaluated |
|---|---|---|
| VF1 | one image | at every barrier of any version-10 stream (`NC-GYM-CARD-PROOF-1719`) |
| VF2, VF3, VF4 | an image and the ingress | at every barrier, for a run directory (`NC-GYM-CARD-PROOF-1720`, `NC-GYM-CARD-PROOF-1721`) |

V13 has another form at version 10, and every other invariant the one that it has at version 9 (`NC-GYM-CARD-PROOF-1722`). What cannot be judged is named as skipped (`NC-GYM-CARD-PROOF-1723`), and below version 10 none of the four is named (`NC-GYM-CARD-PROOF-1724`). Byte 1 of an approval is a reserved byte there, for `check` (`NC-GYM-CARD-PROOF-1725`) and for `compare` (`NC-GYM-CARD-PROOF-1738`).

For these three the checker finds out itself which legs are accepted, and computes evidence values for it. It uses the function of module `wire`, so an error there is not found by them. The oracle is what finds it.

In each image below one field is another one than the example gives, and every other byte is right. The image is the last of the example. The checker must report the invariants of the row and nothing else (`NC-GYM-CARD-PROOF-1726`):

| Image | Slot and field | Right | Planted | Judged with | Reported | The wrong rule behind it |
|---|---|---|---|---|---|---|
| F27, at the listed CHECKPOINT | 7, `presentation` | 0 | 33 | — | VF1 | the decision leg writes the approval |
| F05 | 7, `presentation` | 67 | 0 | — | VF1 | the record leg does not store it |
| F05 | 7, `presentation` | 67 | 35 | — | VF1 | a swipe is proven |
| F05 | 7, `presentation` | 67 | 195 | — | VF1 | bit 7 is used |
| F05 | 7, `presentation` | 67 | 71 | — | VF1 | a seventh mode |
| F05 | 7, `presentation` | 67 | 99 | — | VF1 | a refused leg is stored |
| F05 | 7, `presentation` | 67 | 68 | its ingress | VF3 | the mode is another one |
| F11 | 7, `response` | 15 | 8 | its ingress | VF2 | a refused request is answered |
| F05 | 1, `network_next` | 2 | 3 | its ingress | VF4, VS1 | the network counts a refused request |

The rows with 68 and with a `response` of 8 are given to the checker without the ingress as well, and it must then report nothing (`NC-GYM-CARD-PROOF-1727`): one table does not show who sent what.

### 20.5 Claims

| Id | Claim | Attacks |
|---|---|---|
| F1 | At rules version 10 a request whose evidence value is wrong or missing, or whose presentation contradicts itself, is never approved, by the issuer or by the network, and changes no byte of the account, so that no number of such requests keeps the cardholder from being answered; a request that proves nothing is approved on credit and recorded as claimed; every approval keeps how it was presented, across a kill as well | the front cases, each stopped and resumed; `presented` and `hostile-presented` with their floors; the refusals counted against an oracle without the check; the same streams without the refused legs; F32 and F33; the vectors and the 64 bits; VF1 to VF4; `F27-aimed` and, from the scale `release` on, seeded kills over `presented` |

Not attacked, or known to be false:

| Id | Claim | Why not |
|---|---|---|
| — | The evidence value protects a payment | **False**. The key is printed in the rules. The value exists so that a request can be wrong |
| — | The evidence value is that of a chip card, or follows EMV | Not claimed. It is made in this house, and its layout with it |
| — | A forged request is found | **False** for one that only claims. It is approved and recorded as claimed, and no program here can tell it from a genuine one (F11) |
| — | A value that is right by accident is noticed | **False**, and not testable: one guess in 2^64 |
| — | A replayed request is found by a counter of the card | Not claimed. The request number and the decision log stop a repeat (`../rules/front-of-path-design.md` §4) |
| — | The check takes the same time for every value | Not claimed. The key is no secret |
| — | A stranger cannot lock a cardholder out | **False** for one who only claims. Sixteen typed requests above the credit silence the account until the next settlement step (F34), one with the last request number does so for the rest of the run (F35), and a request limit can be used up (F20) |
| — | An issuer sees that somebody guesses | Not claimed. Refused requests are counted nowhere. They stand in the dead letters, under the reason of malformed legs |
| — | Version 10 under storage faults, lost writes, failed calls, exhaustive kills, the engine attacks and kills from outside | **Not attacked**. `sim`, `power`, `errors`, `barriers`, `engine` and `external` run no version-10 stream |
| — | A year that changes into version 10 | Not claimed: a program refuses it |
| — | A presentation beside a clearing in parts, a reversal, interest or a refund | **Not attacked**. `presented` has none of the four, and the front cases have none. The rules join them nowhere but in byte 1 of an approval, which no other rule reads |
| — | Version 10 under the mutation kinds 65 to 94, those of versions 7 to 9 | **Not attacked**. No stream of version 10 in the suites has one. Nine of them would find a target in `presented`, which has clearings and openings: 65 to 68, 70 and 71 on a clearing, 80 to 82 on an opening. They are run over the streams of versions 7 and 8, whose checks version 10 leaves as they are, and 80 and 81 would close an account for the whole of `hostile-presented` |
| — | What the evidence value costs | **Not measured** (§20.6) |

**How a pass could mean nothing.** Four ways are new:

| The empty pass | Prevention |
|---|---|
| No request in the stream is forged, so a program that never compares agrees everywhere | the floor of `presented`, the count of refusals that credit or the network would have approved (§20.2), and the mutant *Every value is right* |
| Generator and pipeline share the function that computes the value, so both have one error | the oracle's own hash, the vectors of an RFC, and the bytes of F30 |
| Every request is refused, for a value that is wrong everywhere, and all three programs agree | the floor asks for proven requests that were approved, and F30 for two given records that are emitted |
| A refused request changes a counter, and the next settlement step clears it before a barrier shows it | F02, F19 and F23 state the counters in the open window, and the suites run front cases with a CHECKPOINT at each row of state |

### 20.6 What the evidence value costs: measurement P7

A version-10 authorization asks for two evidence values, four blocks of SHA-256, on top of what version 9 does. How much that is in a run is not known until it is measured, and no document of the card year states a figure for it before.

`card-year measure --evidence` makes the measurement (`NC-GYM-CARD-PROOF-1728`). It takes the set of `--world` at version 10 with `forged_permille` and `authentication_failed_permille` 0, and compares three programs over it:

| | Program | Stream |
|---|---|---|
| a | the pipeline | version 10 |
| b | the pipeline, with a `card.edge` that takes every value present for correct and computes none | the same bytes |
| c | the pipeline | the version 9 stream of the same parameters, which has the same purchases, answers and clearings |

Nothing in the stream is forged, so (a) and (b) must have the same digest. When they do not, the measurement is a failure and nothing is written (`NC-GYM-CARD-PROOF-1729`). The `card.edge` of (b) is part of module `proof` and can be reached by no other command (`NC-GYM-CARD-PROOF-1730`).

- **Numbers.** Authorizations per second as P1 and decision latency as P2(a), for each of the three, the runs taken in turn a, b, c, a, b, c, …, at least three of each, with median, minimum and maximum. The difference of (a) and (b) is the check; that of (a) and (c) is all that version 10 adds.
- **One value.** The time of one evidence value, from a loop over the authorization legs of the stream without a pipeline, with the number of legs beside it.
- **Where it goes.** Into `gym/card-year/RESULTS.md`, as `### P7: the evidence value` in the section of its world, with the platform, the processor's SHA instructions, present or not, the load and the revision like every other measurement there (`NC-GYM-CARD-PROOF-1731`). Until such a section exists, `RESULTS.md` says that P7 is not measured (`NC-GYM-CARD-PROOF-1732`).

A figure from one machine says nothing about another. Whether the processor has SHA instructions is part of the figure, because the hash uses them where they exist.

### 20.7 Mutants and allocations

The mutants of the presentation are made in `card.edge`, in the operators after it and in the function for the value (`NC-GYM-CARD-PROOF-1733`). "F" names a front case:

| Mutant | Caught by |
|---|---|
| Every value is right | F24 |
| The first four bytes are compared | F10 |
| The last bit is not compared | F10 |
| The value is the end of the hash | F20 |
| The value stands in the record the other way round | F20 |
| The label is always CARD | F06 |
| The label is of no matter | F07 |
| The mode is not in the message | F20 |
| The authentication is not in the message | F20 |
| The account is not in the message | F20 |
| The request number is not in the message | F20 |
| The merchant is not in the message | F20 |
| The amount is not in the message | F20 |
| Account and approval slot are exchanged | F20 |
| The amount has its first byte last | F20 |
| The category is in the message | F20 |
| `secondary_value` is left off the end | F20 |
| The key is hashed first | F20 |
| A wrong value is a claim | F24 |
| A missing value is a claim | F05 |
| A swipe with a value is a claim | F14 |
| A value of zero counts as absent | F14 |
| A request without proof is refused | F11 |
| An authentication without a result is refused | F06 |
| A chip with an online authentication is proven | F13 |
| A mode of 0 is a claim | F28 |
| The two kept bytes are not read | F14 |
| A value without its bit is not read | F14 |
| The bytes behind the value are not read | F14 |
| Version 6 reads the presentation | F29. The invariant checker misses it |
| A refused request is answered with 8 and counted | F24 |
| Only a request in time is checked | F24 |
| Only a late request is checked | F25 |
| Only the decision leg is checked | F24 |
| Only the record leg is checked | F24 |
| A leg without a route is not checked | F17 |
| An account that is not open is not checked | F17 |
| A refused leg is dropped without a trace | F24. The invariant checker misses it |
| A refused request raises `network_next` | F32 |
| A refused request raises `window_next` | F24 |
| A refused request takes a log entry | F10 |
| A refused request is counted by the request limit | F19 |
| A refused late request is counted by the network | F21 |
| Beyond the log a refused late request is counted by the network | F23 |
| A refused request is held in the window | F05. The invariant checker misses it |
| A refused request takes the approval | F24 |
| A refused record leg withdraws the approval | F15 |
| A refused request is emitted | F24 |
| The approval keeps no result | F11 |
| Bit 7 says that a value was there | F08 |
| Authentication and result change places | F11 |
| A second record leg is stored | F16 |

The mutant *Only a request in time is checked* is run over `presented` with the clause on late requests of §20.2 taken out as well, to show that the comparison finds it without the count (`NC-GYM-CARD-PROOF-1734`). The rows marked as missed are run on the checker with the ingress at hand, and it is expected to stay silent (`NC-GYM-CARD-PROOF-1735`).

The allocation test of §11.4 also runs `presented`, in the partitions `4` and `1,1,1,1` with verification on and off (`NC-GYM-CARD-PROOF-1736`). One defective subject is added to its table (`NC-GYM-CARD-PROOF-1737`):

| Id | Defect | Finding |
|---|---|---|
| D38 | `card.edge` allocates once, at the first authorization leg whose value it computes, over `presented`; in both partitions, verification on | one allocation, of `card.edge`, at that record |

### 20.8 The oracle

The oracle accepts `R = 10` with the parameters of version 9 (`NC-GYM-CARD-PROOF-1701`). It has the key as a constant of its own and a SHA-256 written from RFC 6234, which restates FIPS 180-4, since it may depend on no crate (`NC-GYM-CARD-PROOF-1702`). `gym/card-year/third-model/front-of-path/evidence_b.py` shows that this is some forty lines. Like every version of it, it is written from the rules leaf alone, without a look at module `wire`.

### 20.9 Decisions & Alternatives

| Decision | Chosen | Alternatives | Reason |
|---|---|---|---|
| **The oracle's hash** | Written by hand, held to RFC 4231 | The crate `sha2` for both | The rule that the oracle shares nothing with the pipeline has no exception for a hash. A shared one would hide an error in how it is called, not in the hash |
| **The count against an oracle without the check** | In `attack oracle`, over all version-10 streams | Only the floor of the set | The floor belongs to one set. The streams of a suite can change without it |
| **`presented` in `matrix`** | At `fast` as well | From `release` on | It is the first note of `card.edge` that another operator reads, and the first well-formed stream with dead letters. An error in handing over a note or a tombstone shows only with more than one thread |
| **Measuring the cost** | Three programs over one course of events | The time of one hash, multiplied | A block in a loop is hot in the cache and says little about a pipeline |
| **`(b)` of P7** | A `card.edge` of module `proof` | A switch on the pipeline | A switch that turns the check off has no place in the program that is attacked |

## 21. Rules Version 11: Disputes

What this document says of a version-10 stream or image holds for one of version 11 as well, with what this section adds. A *version-11 stream* is one whose manifest gives rules version 11 (`../rules/disputes-design.md`).

### 21.1 Commands

- `--rules-version 11` makes a stream of version 11 (`NC-GYM-CARD-PROOF-1761`). A set of a lower version gets the world leaf's defaults for what it lacks. The four settings of `../world/world-design.md` §19.1 have the flags `--disputes-per-account`, `--dispute-permille`, `--missing-payment-permille` and `--verdict-weights`, which are usage errors at a lower version (`NC-GYM-CARD-PROOF-1762`).
- `run` prints the line `disputes <n>, credited <c>, fees <f>, interest <i>` after the line `refunds` (`NC-GYM-CARD-PROOF-1763`). Below version 11 no text names a dispute or one of DV1 to DV11 (`NC-GYM-CARD-PROOF-1764`).
- `--apply-rules` with another version is refused over a version-11 stream, and 11 over any other (`NC-GYM-CARD-PROOF-1765`). The command ends with exit code 64 and the message of `../engine/engine-design.md` §15.4.
- A run whose manifest says that an account has more claims than places is refused with exit code 65 (`NC-GYM-CARD-PROOF-1766`).

**A statement line** has two texts more, after those of §18.1 and before `PAST_DUE` (`NC-GYM-CARD-PROOF-1767`): `, credits <c>` when the balance is lower than its parts say, and on a statement with `IN_DISPUTE` `, amounts in dispute and the fees and interest on them need not be paid while the dispute is open`. In the run of E31 the line of S1 ends in the second text and `PAST_DUE`, and that of S3 has `, credits 115046`.

### 21.2 Streams in the suites

| Name | Stream |
|---|---|
| `disputes` | The world leaf's set `disputes`, its small world of rules version 11 (`NC-GYM-CARD-PROOF-1768`). Well formed; fourteen months, with every ending of a dispute |
| `hostile-disputes` | `disputes` with every mutation kind of version 11 applied once (`NC-GYM-CARD-PROOF-1769`) |
| `hostile-disputes-<kind>` | `disputes` with one of the ten kinds that version 10 does not have, applied three times (`NC-GYM-CARD-PROOF-1770`) |

| Suite | `fast` | `release` adds |
|---|---|---|
| `oracle` | `disputes`, `hostile-disputes`, every barrier; the dispute cases, the accounts without the purchase and the comparison with version 10 (§21.3) | each `hostile-disputes-<kind>`, every barrier (`NC-GYM-CARD-PROOF-1771`) |
| `invariants` | `disputes`, `hostile-disputes` | each `hostile-disputes-<kind>` (`NC-GYM-CARD-PROOF-1772`) |
| `kills` | the stream of E31: the fixed plans and the aimed one (§21.6) | `disputes`: 3 seeds with 25 kills each, some of them while a dispute is open (`NC-GYM-CARD-PROOF-1773`) |
| `matrix`, `determinism` | — | `disputes` (`NC-GYM-CARD-PROOF-1774`) |

`long` adds nothing, and the other suites run no version-11 stream.

### 21.3 Dispute cases

The worked examples of `../rules/disputes-examples.md` are cases of `attack oracle` at every scale. Those with a table of records are one stream each, so the suite has **92 dispute streams** and fails when it ran another number (`NC-GYM-CARD-PROOF-1775`). The other five are tables, asked of the two programs directly (`NC-GYM-CARD-PROOF-1776`). 

The examples of `../rules/disputes-refunds-examples.md` are cases too, **27 streams of a refund beside a dispute** (`NC-GYM-CARD-PROOF-1795` to `NC-GYM-CARD-PROOF-1797`): RD1 with the claim alone, with the refund alone and with both; RD3 with either of the two first; RD4 with the whole and with 40,000 returned; RD8 with and without the refund that arrives; RD9 with each of its two amounts; RD12, RD13 and RD17 with each of their two days of a verdict; RD15 on the statement and in the running cycle; and RD2, RD5, RD6, RD7, RD10, RD11, RD14 and RD16 as they stand.

- **Pipeline and oracle** must agree on both sinks and, at every barrier, on every slot, and no invariant may be violated (`NC-GYM-CARD-PROOF-1777`).
- **The stated values.** Each program is held by itself to the values of the example, and the check is shown able to fail for each value (`NC-GYM-CARD-PROOF-1778`, `NC-GYM-CARD-PROOF-1779`).
- **Stopped and resumed.** Each stream is also run in two lives, the first of which ends while a dispute is open (`NC-GYM-CARD-PROOF-1780`).

**Without the purchase.** The rule for a credit is written as a recursion over statements. The check that carries it knows none of it. In E1, E3, E20, E26, E31, E33, E62, E63, E69, E78, E80, E81, E84, E86 and E89 a whole purchase is credited, in the last nine after earlier claims on the same money, one after another and at once. The same stream without that purchase and its disputes must end with the same `posted_balance` (`NC-GYM-CARD-PROOF-1781`). The rules leaf names the cases in which the two may differ (`../rules/disputes-design.md` §7), all in the cardholder's favour. On `disputes` the check asks for one direction: no account whose disputed parts were all credited in full in the end owes more than its twin. An earlier claim that was denied or withdrawn stays in the stream: two claims on one amount can go wrong where one does not, and three where two do not. The world claims no part twice, so the streams for that are E62 to E69 and E78 to E89, which run at every scale. The late fee settings of `disputes` have a repeat that is not below the first (`NC-GYM-CARD-PROOF-1782`).

**Beside version 10.** The suite runs the records of `presented`, and those of `disputes` without its claims and verdicts, at version 10 and at version 11 and asks for equal sinks and slots, with zeros in the further slots (`NC-GYM-CARD-PROOF-1783`). A stream with one claim shows the check able to fail (`NC-GYM-CARD-PROOF-1784`).

### 21.4 Invariants

| Invariants | Need | Evaluated |
|---|---|---|
| DV1 to DV6 | one image | at every barrier of any version-11 stream, clean or not |
| DV7 | an image and the ingress | at every barrier, for a run directory |
| DV8 | two images | wherever V18 is |
| DV9 | an image at a clean barrier | where V8 is |
| DV10, DV11 | the images of two barriers with one effective TICK between them, and the ingress | wherever V18 is, in a run directory |

V2, V3, V4, V13, V19, V20, V24, V25, VI2, VI3, VI5, VI6 and VR1 have another form at version 11 (`NC-GYM-CARD-PROOF-1786`), and VI1 to VI6 are evaluated where they are at version 10 (`NC-GYM-CARD-PROOF-1785`). What cannot be judged is named as skipped, a report names the slot, and below version 11 the checker names none of the eleven (`NC-GYM-CARD-PROOF-1787`). DV4 and DV5 need the kept fees and the kept interest. The checker computes them with a program of its own (`NC-GYM-CARD-PROOF-1788`).

In each image below the named fields are other ones than the example has, and every other byte is right. The checker must report what the row says and nothing else (`NC-GYM-CARD-PROOF-1789`). "None" marks what one table cannot show, or what no invariant sees:

| Image | Judged with | Planted | Reported |
|---|---|---|---|
| E1, 29 Jan | — | slot 23 `fee_credited` 2,499; slot 3 `posted_balance` 1; slot 1 `open_to_buy` 99,999,998 | DV4 |
| E21, 11 Feb | — | slot 25 `interest_credited` 6,199; slot 3 `posted_balance` 10,621; slot 1 `open_to_buy` 99,989,378 | DV5 |
| E1, 29 Jan | — | slot 23 `state` 3 | DV1 |
| E1, 29 Jan | — | slot 3 `posted_balance` 1; slot 1 `open_to_buy` 99,999,998 | V2, V4 |
| E15, 11 Feb | — | slot 27 `state` 2 | DV1 |
| E15, 12 Jan | — | slot 27 `interest_credited` 1 | DV1 |
| E15, 12 Jan | — | slot 27 `resolve_on` 92 | DV2 |
| E15, 12 Jan | its ingress | slot 27 `opened_on` 10 | DV7 |
| E15, 12 Jan | — | slot 27 `opened_on` 10 | none |
| E15, 12 Jan | its ingress | slot 27 `disputed` 99,999 | none |
| E42, 7 Jan | — | slot 25 `state` 1, `disputed` 60,000, `opened_on` 5, `resolve_on` 91, `marks` 1 | DV3 |
| E22, 3 Feb | — | slot 6 `flags` 0 | DV6 |
| E22, 3 Feb | — | slot 6 `minimum_due` 2,501 | V19 |
| E22, 3 Feb | its ingress | slot 29 `legs` 5 | DV7 |
| E22, 3 Feb | — | slot 29 `legs` 5 | none |
| E15, 12 Feb | 11 Feb | slot 27 `verdict_s` 1 | DV8 |
| E15, 12 Feb | — | slot 27 `verdict_s` 1 | none |
| E15, 11 Jan | — | slot 27 `state` 0, `disputed` 0, `opened_on` 0, `resolve_on` 0, `marks` 0, `turn` 0 | DV9 |
| E27, 5 Feb | its ingress | slot 3 `interest_sum` 326,219 | VI5 |
| E27, 5 Feb | — | slot 3 `interest_sum` 326,219 | none |
| E21, 11 Feb | its ingress | slot 3 `interest_sum` 0 | none |
| E26, 1 Mar | — | slot 3 `grace` 1 | VI2 |
| E1, 27 Jan | 26 Jan and its ingress | slot 23 `marks` 1 | DV10, VI5 |
| E1, 27 Jan | — | slot 23 `marks` 1 | none |
| E34, 4 Mar | 3 Mar and its ingress | slot 28 `state` 9 | DV11 |
| E34, 4 Mar | 3 Mar | slot 28 `state` 9 | none |
| E92, 24 Jan | 23 Jan and its ingress | slot 27 `beside` 0 | DV11 |
| E92, 24 Jan | — | slot 27 `beside` 0 | none |
| E92, 24 Jan | — | slot 27 `turn` 2 | DV3 |
| E94, 4 Feb | its ingress | slot 25 `credited_on` 32 | DV7, VI5 |
| E95, 3 Jan 00:02 | 2 Jan and its ingress | slot 23 `state` 9 | DV11 |
| E96, 3 Jan 00:02 | 2 Jan and its ingress | slot 23 `state` 7 | DV11 |
| E97, 3 Jan | 2 Jan and its ingress | slot 23 `state` 7, `disputed` 0, `opened_on` 0, `resolve_on` 0, `marks` 0, `turn` 0 | DV11, VI5 |
| E97, 3 Jan | 2 Jan and its ingress | slot 23 `state` 8, `disputed` 0, `opened_on` 0, `resolve_on` 0, `marks` 0, `turn` 0 | DV11, VI5 |

The row of E21 with its ingress is a gap that stays: in the cycle of a credit VI5 is a bound and no equality. The oracle finds such a sum.

### 21.5 Claims

| Id | Claim | Attacks |
|---|---|---|
| R13, in part | At rules version 11 a dispute that is found right, or that nobody answers in time, brings back the disputed amount and every late fee and all interest that it caused, once, on the day the rules name, and nothing that was owed without it. While it is open no fee and no loss of grace comes from leaving it unpaid. This holds also when TICKs are missing, when records are repeated, late or out of order, and when the run was killed between the claim and the last day | the dispute cases of §21.3, stopped and resumed as well; the accounts without the purchase; `disputes` and `hostile-disputes`; DV1 to DV11; the aimed kills and, from the scale `release` on, seeded kills over `disputes` |

Not attacked, or known to be false:

| Id | Claim | Why not |
|---|---|---|
| — | The card year does what 12 CFR 1026.13 asks | **False**. `../rules/disputes-design.md` §3 and §15 list what is left out, and no text of a run may claim it (`DISP-110`) |
| — | The issuer gets its money back | Not claimed. No record exists for it |
| — | A credit gives back exactly what an account without the purchase would not owe | **False** in the cases that `../rules/disputes-design.md` §7 lists. There the cardholder gets more |
| — | A dispute beside a refund of a purchase that clears in parts over three cycles or more brings back its charges and no more | **False**. The cardholder can get more (`../rules/disputes-design.md` §13.1), and the invariants of the kept book are not judged there |
| — | The invariants notice every wrong program | **False**, shown by the rows above that report none and by the table in `../rules/disputes-design.md` §12 |
| — | Disputes under storage faults, lost writes, exhaustive kills and the engine attacks | **Not attacked**. `sim`, `power`, `errors`, `barriers`, `engine` and `external` run no version-11 stream |
| — | A run that changes into version 11 | Not claimed. The rules refuse it |

### 21.6 Kills while a dispute is open

At every scale `attack kills` makes one run of explicit plans over the stream of E31 (`NC-GYM-CARD-PROOF-1790`). The purchase of 100,000 cents is claimed on 26 January and nobody answers. Four lives are killed, in this order:

| Kill | Survivor | What the next life must do |
|---|---|---|
| when the handler returns from the TICK of 27 January 00:00 | 25 | take in the claim again, with the same last day |
| right after the commit of epoch 33 | 33 | go on from a dispute that only its slot knows |
| when the handler returns from the TICK of 2 April 00:00 | 91 | let the dispute lapse again and credit 115,046 cents once |
| right after the commit of epoch 92 | 92 | credit nothing more |

Sinks and last barrier are compared with the oracle, and slots 3 and 29 with the values of the example; the checks are shown able to fail (`NC-GYM-CARD-PROOF-1791`, `NC-GYM-CARD-PROOF-1792`).

### 21.7 Mutants and allocations

The mutants of disputes are made in `card.edge`, in `card.issuer`, in settlement and in the report (`NC-GYM-CARD-PROOF-1793`). "E" and "RD" name a dispute case; where several fail, the first is named:

| Mutant | Caught by |
|---|---|
| A credit is the amount alone | E1 |
| Interest does not come back | E20 |
| A fee comes back in full whatever else was owed | E4 |
| A kept fee stays a repeat | E6 |
| A payment after the credit changes nothing | E12 |
| The minimum asked contains the disputed amount | E15 |
| An amount counts only while its dispute is open | E15 |
| The related fee for an earlier statement is still asked for | E17 |
| The interest on what is withheld is still asked for | E26 |
| Every disputed amount is free of interest | E1 |
| After a denial the amount is free until the next cut | E15 |
| The unpaid part contains the disputed amount | E15 |
| A verdict has the first day of its window | E38 |
| 59 days | E34 |
| The 60 days run from the closing day | E34 |
| A payment not credited may be claimed at any time | E54 |
| The 90 days are no bound | E34 |
| A dispute lapses a day early | E31 |
| Silence denies | E31 |
| The whole of a finding is credited | E49 |
| What was credited does not lower what can be disputed | E43 |
| One dispute for a part, whatever the error | E42 |
| A withdrawn claim bars the same error | E44 |
| A second claim replaces the first | E59 |
| The printed minimum contains a fee that came back | E50 |
| The running sum keeps the days of the credited amount | E1 |
| Money that is claimed again is withheld twice | E45 |
| A claimed payment does not count for the statement | E52 |
| Interest on interest that came back stays | E21 |
| A purchase credited in its own cycle still costs | E32 |
| A verdict is looked at after the days of its step | E37 |
| Money claimed again after the due day comes off the statement twice | E62 |
| A day on which part of the money was set aside is left out for all of it | E65 |
| Of claims on the same money only the largest counts | E69 |
| A claim made on the day on which the one before it ended stands beside that one | E89 |
| A payment that was not credited is judged from the statement that shows it | E53 |
| A repeat fee looks five statements back | E70 |
| What a payment brings back goes to the last credited dispute | E73 |
| The day of the claim still costs interest | E32 |
| The mark of a dispute is for every one opened in the cycle | E16 |
| Late fees do not come back | E1 |
| Only the fee for the first statement that shows the amount comes back | E2 |
| A kept fee is not capped by the smaller minimum | E8 |
| A fee that came back counts as a miss before | E6 |
| The past-due mark goes with the fee | E1 |
| Withholding costs grace | E15 |
| A claim after the due day counts for the statement too | E1 |
| A later fee is asked for as a repeat | E18 |
| The disputed amount costs interest while it is in dispute | E15 |
| Interest runs from the denial on | E15 |
| A withdrawn claim has the time of a denied one | E30 |
| A verdict has the last day of its window | E37 |
| A notice is received on the last day of its window | E40 |
| 61 days | E34 |
| Unauthorized use has 60 days as well | E3 |
| Two cycles are counted from the cycle of the receipt | E1 |
| 90 days are always allowed | E1 |
| A dispute lapses on the day after its last | E31 |
| A finding in part credits the whole | E10 |
| The claimed amount is taken as it is | E43 |
| What was denied lowers what can be disputed | E42 |
| One dispute for a purchase and an error | E42 |
| A verdict before its claim is dropped | E58 |
| The mark of a dispute stays on later statements | E15 |
| A credit is a payment | E4 |
| Grace comes back with the cycle after the credit | E1 |
| Money that is claimed again is set aside twice | E45 |
| Interest on a fee that came back stays | E5 |
| A cycle that need not have begun charged stays charged | E51 |
| The day of a credit is the first day of its window | E39 |
| A claim above the places goes to the last place | E58 |
| The days on which money was set aside before are taken off again | E52 |
| Every two claims on the same money give way to each other | E78 |
| Money that was credited is free for the next claim | E69 |
| A withdrawn claim had set nothing aside | E63 |
| A repeat fee looks seven statements back | E71 |
| The days that come back leave out the unpaid part | E72 |
| A claim on the due day does not count | E74 |
| A purchase posted on the cut day is not on the statement | E76 |
| Whoever ended by the day of a claim had ended before it | E92 |
| Claims on the same money are told in the order of their times | E93 |
| A claim was withdrawn on the day that its record names | E94 |
| A refund does not lower what can be disputed of a purchase | RD4 |
| Refund and dispute both come off a statement | RD1 |
| An ending credits the whole amount beside a refund | RD2 |
| The charges on an amount that a refund has returned stay | RD6 |
| A new purchase leaves the sum of a free cycle twice | RD7 |
| A refund after a credit takes nothing back | RD5 |
| A dispute credits a later part in the place of the one that came back | RD12 |
| An amount that came back stays set aside for good | RD12 |
| A refund takes the older money first, in dispute or not | RD14 |
| A refund is asked whether it covers all disputes of its purchase together | RD15 |
| A new claim finds an older one in its way for what a refund has returned of it | RD16 |
| A day before the second of two refunds counts both as returned | RD17 |
| Which disputes are open is kept beside the table | the aimed kills of §21.6. The same stream without a stop is run on it as well and is expected to pass |
| The mark on a statement is not said in its text | E31, by the line of S1 (`NC-GYM-CARD-PROOF-1767`). The invariant checker misses it |

The allocation test of §11.4 also runs `disputes`, in the partitions `4` and `1,1,1,1` with verification on and off (`NC-GYM-CARD-PROOF-1794`).

### 21.8 Decisions & Alternatives

| Decision | Chosen | Alternatives | Reason |
|---|---|---|---|
| **The check beside the recursion** | The same stream without the purchase | The recursion written a second time | A second copy can repeat a misreading. An account that never bought the thing cannot. |
| **On a seeded stream** | One direction only | Equality with a list of excuses | The differences are many and all go one way. A list would be a second set of rules. |
| **The aimed run** | Over a dispute that lapses | Over one with a verdict | A lapse has no record in the window that ends it. Only the slot knows the day. |

## 22. Rules Version 12: Tokens and Virtual Card Numbers

What this document says of a version-11 stream or image holds for one of version 12 as well, with what this section adds. A *version-12 stream* is one whose manifest gives rules version 12 (`../rules/tokens-design.md`). *Number*, *class*, *token*, *virtual card* and *good* are the words of §1 and §5.1 there; a *credential word* is `token_1`, `token_2` or `card_word` of an AUTH slot.

Two questions are new. Does an amount leave the virtual card exactly once, for an approval and for nothing else, across a kill as well? And do the operators, whose masks no longer stop them, leave alone what is not theirs?

### 22.1 Commands

- `--rules-version 12` makes a stream of version 12 (`NC-GYM-CARD-PROOF-1811`), and a set of a lower version gets the world leaf's defaults for what it lacks (`NC-GYM-CARD-PROOF-1813`). The seven settings of `../world/world-design.md` §20.1 have flags from `--wallet-permille` to `--number-misuse-permille`, which are usage errors at every version below 12 (`NC-GYM-CARD-PROOF-1812`). Those of the versions from 6 to 11 are accepted as well. The set `year` needs `--approvals-per-account 1024` beside it, as at version 7 (`NC-GYM-CARD-PROOF-1454`).
- `run` prints `DECLINED_CREDENTIAL` and `DECLINED_CONTROL` on the line `responses`, between `STANDIN_DECLINED` and `UNLOGGED` (`NC-GYM-CARD-PROOF-1814`), and after the line `presentations` one line `credentials` with the number of credential words that are active and ended, and the sum of `card_left` (`NC-GYM-CARD-PROOF-1815`). `report decisions` prints codes 9 and 10 by their names (`NC-GYM-CARD-PROOF-1816`). Below version 12 no text names any of these or one of the invariants VT1 to VT7 (`NC-GYM-CARD-PROOF-1817`).
- No text says which number an approval came under. The table does not hold it (`../rules/tokens-design.md` §9).
- A statement line is that of version 11.
- Version 12 is a version for a whole run. `--apply-rules` with another version is refused over a version-12 stream, and 12 over any other (`NC-GYM-CARD-PROOF-1818`).

### 22.2 Streams in the suites

| Name | Stream |
|---|---|
| `credentialed` | The world leaf's set `credentialed`, its small world of rules version 12. Well formed; `presented` with fewer forgeries, tokens and a virtual card on most accounts, and requests that carry a number that is not good (`NC-GYM-CARD-PROOF-1819`) |
| `hostile-credentialed` | `credentialed` with the mutation kinds 1 to 64, 95 to 105 and 116 to 124 of `../world/world-design.md` applied once each (`NC-GYM-CARD-PROOF-1820`). The kinds 65 to 94 are left out for the reason that §20.5 gives for `hostile-presented` |
| `hostile-credentialed-<kind>` | `credentialed` with one of the nine kinds that version 11 does not have, applied three times (`NC-GYM-CARD-PROOF-1821`) |

What `credentialed` has to hold is required by the world leaf (`../world/world-design.md` §20.2).

| Suite | `fast` | `release` adds |
|---|---|---|
| `oracle` | `credentialed`, `hostile-credentialed`, every barrier (`NC-GYM-CARD-PROOF-1822`); the credential cases and the comparison of versions 11 and 12 (§22.3) | each `hostile-credentialed-<kind>`, every barrier (`NC-GYM-CARD-PROOF-1823`) |
| `invariants` | `credentialed`, `hostile-credentialed` (`NC-GYM-CARD-PROOF-1824`) | each `hostile-credentialed-<kind>` |
| `kills` | the streams of T19 and T20, with the fixed plans and `T19-aimed` (§22.3) | `credentialed`: 3 seeds with 25 kills each (`NC-GYM-CARD-PROOF-1825`) |
| `matrix` | `credentialed`, 25 cells: the note for a bad token crosses to other threads (`NC-GYM-CARD-PROOF-1826`) | `credentialed` in full |
| `determinism` | — | `credentialed` (`NC-GYM-CARD-PROOF-1827`) |

`long` adds nothing, and the other suites run no version-12 stream. No version-12 stream has goldens or texts.

**The suite counts what it refused.** `attack oracle` counts over its version-12 streams the requests that got code 9 or 10 and that the oracle approves when the same request carries no number. When it finds none with 9 in time, none with 9 late or none with 10, the suite fails, whatever the comparisons say (`NC-GYM-CARD-PROOF-1828`).

### 22.3 Credential cases

The worked examples of `../rules/tokens-examples.md` are cases of `attack oracle`, at every scale. T29, T36, T37, T39 and T40 are tables of pairs, legs, records, parameters and bytes, and are asked of the two programs directly (`NC-GYM-CARD-PROOF-1834`). The others are one stream each, T38 at rules version 10 and all others at 12, so the suite has **35 credential cases** and fails when it ran another number (`NC-GYM-CARD-PROOF-1830`).

- **Streams.** The attack writes each stream itself, as for the stand-in cases of §9.8, with a manifest of kind `edited`. At a row that says the process is killed and resumed, the life ends there and the next begins from the last image.
- **Pipeline and oracle** must agree on both sinks and, at every barrier, on every slot, and no invariant may be violated (`NC-GYM-CARD-PROOF-1831`).
- **The stated values.** The pipeline and the oracle are each held by themselves to the values of the example (`NC-GYM-CARD-PROOF-1832`). The check is shown able to fail for each value (`NC-GYM-CARD-PROOF-1833`).

**Known tables.** The streams and tables of `gym/card-year/third-model/tokens/vectors.json`, made by two further programs, are given to the pipeline and to the oracle (`NC-GYM-CARD-PROOF-1835`). The file is made with the two joined models of `gym/card-year/third-model/joined/`, which hold every rules version of this text up to 21, and its `params` name every parameter.

**Versions 11 and 12.** A stream without a number and without a `CREDENTIAL` gives the same at both versions, byte for byte (`NC-GYM-CARD-RULES-TOKEN-004`). The suite runs `presented` and `hostile-presented` with manifests that give version 12, and compares with the runs at version 11 (`NC-GYM-CARD-PROOF-1836`). Kind 13 can give a leg of `hostile-presented` the category code 12, which names no kind at version 11. At version 12 such a record is a `CREDENTIAL` without a number, so it is a dead letter with the same reason at both. The check is shown able to fail with `credentialed` against itself without its numbers (`NC-GYM-CARD-PROOF-1837`).

**Single steps.** From version 12 on the masks let `card.network` write where an approval keeps its state and its hold, and `card.issuer` where a LEDGER slot keeps a late fee (`../engine/engine-design.md` §16.1). Ownership verification is silent about both. So a test hands records to one operator at a time and compares all 64 bytes of the slot:

| Records | Slot before | What may differ after |
|---|---|---|
| every record of the credential cases and of `hostile-credentialed`, to each operator in the state the stream has reached | as the run has it | what the lines of the operator name for that kind (`NC-GYM-CARD-PROOF-1838`) |
| the single records below, to each operator, with the slot of each kind that they may address and each that they may not | each of the three contents below | the same; bytes `48..64` in an AUTH slot alone (`NC-GYM-CARD-PROOF-1839`) |

The second line calls the operator without `card.edge` in front, since a mask is a promise about every record. Its run has `F = 1`, so that there is a REFUND slot as well. Its records and contents are chosen so that an operator which forgets to ask for the kind of its slot is seen:

- **Records.** One of each kind 1 to 8 and 11; the issue and the end of a first token, of a second token and of a reusable virtual card of 10,000 cents; and an `AUTH_DECIDE` over 100 cents, request 0, checkout with the correct value, with the number of the virtual card, once in time and once late.
- **Notes.** Nobody has written `op_scratch` before a single record, so the test writes what the operators in front would have left. For an `AUTH_DECIDE` that is `op_scratch[0]` 1 where it proves itself and 2 where it only claims; for `card.issuer` also `op_scratch[1]` 1 in time and 4 late, and `op_scratch[2]` 1. Both purchases by the virtual card prove themselves. With zeros there `card.issuer` logs code 4 or 5 and approves nothing, and the purchase shows nothing over any content.
- **Contents.** *Full*: 64 bytes of which none is zero. *Open with numbers*: the AUTH slot of an open account with an `open_to_buy` of 1,000,000 and nothing logged, with both tokens and that virtual card active through month 3. *Open without numbers*: the same with `48..64` zero.

The first content alone would show little. An issue does nothing where the state is not 0, and a purchase by a virtual card seldom passes all its tests over bytes without meaning. The third shows an issue that lands in a wrong slot, the second an end and a purchase.

**Four defective operators** have to be found, and ownership verification finds none of them (`NC-GYM-CARD-PROOF-1840`). A `card.network` that also sets byte 48, and a `card.issuer` that also sets byte 56, of the APPROVAL slot that an `AUTH_RECORD` addresses fail the first line of the table. A `card.network` and a `card.issuer` that apply the rules for `48..64` to whatever slot they are handed fail the second, that `card.issuer` by an issue or an end and by the purchase in time as well.

**A kill around the money: `T19-aimed`.** At every scale `attack kills` makes a run of explicit plans over the stream of T19, with these lives killed in this order (`NC-GYM-CARD-PROOF-1841`):

| Kill | What the next life must do |
|---|---|
| right after `card.issuer` returns from request 1 | approve it again and take its 4,000 again, once: both were in memory only |
| inside the second commit, before its header is written | the same |
| right after that commit | decline request 2, since `card_left` is 0 |

Sinks and every barrier are compared with the oracle. The images that the second and the third life begin with must hold a `card_left` of 4,000, and the last one of 0, or the kills have shown nothing (`NC-GYM-CARD-PROOF-1842`). The kills over version-12 streams are counted on lines of their own (`NC-GYM-CARD-PROOF-1843`).

### 22.4 Invariants

| Invariants | Need | Evaluated |
|---|---|---|
| VT1, VT5 | one image | at every barrier of any version-12 stream, VT5 where the barrier is clean (`NC-GYM-CARD-PROOF-1844`) |
| VT6 | two images | wherever V18 is (`NC-GYM-CARD-PROOF-1845`) |
| VT2, VT3, VT4, VT7 | an image, the ingress and the egress | at every barrier, for a run directory (`NC-GYM-CARD-PROOF-1846`) |

V13 and VS5 have another form at version 12 (`NC-GYM-CARD-PROOF-1847`). What cannot be judged is named as skipped (`NC-GYM-CARD-PROOF-1848`), and below version 12 none of the seven is named (`NC-GYM-CARD-PROOF-1849`). Bytes `48..64` of an AUTH slot are reserved there, for `check` and for `compare` (`NC-GYM-CARD-PROOF-1850`).

In each image below one field is another one than the example gives, and every other byte is right. The image is the last of the example. The checker must report the invariant of the row and nothing else (`NC-GYM-CARD-PROOF-1851`):

| Image | Slot and field | Right | Planted | Judged with | Reported | The wrong rule behind it |
|---|---|---|---|---|---|---|
| T01 | 1, `token_1` | `0x69` | `0x61` | — | VT1 | a kind without a state |
| T01 | 1, `token_1` | `0x69` | `0x7c` | — | VT1 | a virtual card in a token's place |
| T10 | 1, `card_word` | `0x6c` | `0x4d06c` | — | VT1 | a merchant on a kind that has none |
| T10 | 1, `card_left` | 0 | 100,000,000 | — | VT1 | the amount falls below zero, or a limit is too large |
| T33 | 1, `card_word` | `0x54` | `0x4c` | — | VT5 | a virtual card has no last month |
| T06 | 1, `token_1` | `0x69` | `0x71` | its ingress | VT2 | a number ends for no reason |
| T15 | 1, `card_word` | `0x4d06e` | `0x4e06e` | its ingress | VT2 | the lock is on another merchant |
| T10 | 1, `card_left` | 0 | 1 | its ingress | VT3 | the last approval took a cent too few |
| T12 | 1, `card_word` | `0x75` | `0x6d` | its ingress | VT3 | a single use does not end |

The rows marked "its ingress" are given to the checker without it as well, and it must then report nothing (`NC-GYM-CARD-PROOF-1852`): one table does not show an amount that is wrong by a cent.

### 22.5 Claims

| Id | Claim | Attacks |
|---|---|---|
| T1 | At rules version 12 a request that carries a number is approved only when the number is good in that place, a virtual card's amount leaves it once for each approval and for nothing else, a single-use card is approved once, a number that has ended is never good again, and all of this holds across a kill; a stream without numbers gives what version 10 gives | the credential cases, those with a kill stopped and resumed; `credentialed` and `hostile-credentialed` with their floors; the refusals counted against the same requests without a number; the pairs of T29; VT1 to VT7; the single steps; `T19-aimed` and, from the scale `release` on, seeded kills over `credentialed` |

Not attacked, or known to be false:

| Id | Claim | Why not |
|---|---|---|
| — | A token hides the card's number | **False** below version 21 (§31.7). Every leg names the account, and the token is computed from it. The pipeline checks a number and replaces nothing |
| — | The controls of a virtual card bind whoever knows its number | **False** below version 21. A request that leaves the number out is one by the card itself (T34) |
| — | The numbers, or the way they are computed, are those of a real token service | Not claimed. They are made in this house |
| — | A lost or late `CREDENTIAL` is noticed | **False**. It carries no counter |
| — | An approval says which number it came under | **False**. The ingress says it |
| — | Two legs with different numbers are noticed | **False** (T35) |
| — | An observer of the answers can tell a late virtual card from the limits of the network | **False** by rule: both are code 7 (T25) |
| — | A charge above the limit of a virtual card is refused | **False** by rule: the limit binds approvals (T23) |
| — | Version 12 under storage faults, lost writes, failed calls, exhaustive kills, the engine attacks and kills from outside | **Not attacked**. `sim`, `power`, `errors`, `barriers`, `engine` and `external` run no version-12 stream |
| — | A number beside a clearing in parts, a reversal, interest or a refund | **Not attacked**. `credentialed` has none of the four, and the credential cases have none. The rules join them nowhere: each of the four leaves AUTH `48..64` alone, and no rule of theirs reads a number |
| — | Version 12 under the mutation kinds 65 to 94, those of versions 7 to 9 | **Not attacked**, as at version 10 (§20.5) |
| — | A year that changes into version 12 or out of it | Not claimed: a program refuses it |
| — | What the numbers cost | **Not measured**. A check digit and a division for each leg |

**How a pass could mean nothing.** Four ways are new:

| The empty pass | Prevention |
|---|---|
| No request with a number is refused for it, or none that would have been approved without it | the floor of `credentialed`, and the count of §22.2 |
| Every number is refused, for a check digit that is wrong everywhere, and all programs agree | the known bytes of T40, and approvals with each of the seven kinds in the floor |
| The generator and the pipeline share the function that makes numbers | the oracle has its own, and T36 and T40 hold both to numbers worked by hand |
| Ownership verification passes because the masks allow the wrong write | the single steps, with two defective operators for each of the two masks |

### 22.6 Mutants and allocations

The mutants are made in `card.edge`, `card.network`, `card.issuer`, `card.limit`, settlement and the function for numbers (`NC-GYM-CARD-PROOF-1853`). "T" names a credential case:

| Mutant | Caught by |
|---|---|
| The check digit is of no matter | T36 |
| The first digit is of no matter | T36 |
| The check digit counts from the other end | T01 |
| The card's own number may stand on a leg | T36 |
| A number of another account is good | T36 |
| Version 10 reads numbers | T38 |
| A second issue replaces the first | T06 |
| An issue revives an ended number | T05 |
| An end before the issue does nothing | T05 |
| An end forgets what the number was | T24 |
| An end takes the amount left | T06 |
| An account that is not open has no numbers | T30 |
| An issue whose month is over does nothing | T32 |
| The amount of a token is of no matter | T37 |
| The amount of an end is of no matter | T37 |
| Every kind fits every class | T37 |
| A merchant on any kind | T37 |
| The greatest merchant is one too low | T37 |
| A token is good at every entry mode | T03 |
| A wallet is good at a chip reader too | T02 |
| A stored token is good at every merchant | T02 |
| Twenty bits of the merchant are compared | T02 |
| A virtual card can be read by a terminal | T26 |
| A virtual card is good online only | T34. The invariant checker misses it |
| The network leaves a bad token to the late issuer | T09 |
| A bad token gets the code of the network's limits when late | T09. The invariant checker misses it |
| The open account comes before the number | T27. The invariant checker misses it |
| A request with a number needs no value | T08 |
| A number that is not good is answered before the value is tested | T09 |
| The number comes before the route | T29 |
| The network answers for a virtual card | T18. The invariant checker misses it |
| The network has a code of its own for a virtual card | T25. The invariant checker misses it |
| The network says that the issuer is out of reach | T25. The invariant checker misses it |
| The network sees that a virtual card has ended | T25. The invariant checker misses it |
| The last cent cannot be spent | T23. The invariant checker misses it |
| The limit holds for each request alone | T23 |
| The amount falls in the settlement step | T11 |
| A declined request uses the card up | T16 |
| A repeat uses the card up again | T16 |
| A request beyond the log uses the card up | T18 |
| A single use ends with the first request, not the first approval | T34 |
| A single use does not end | T12 |
| A single use at one merchant does not end | T15 |
| A single use takes the amount left | T12 |
| A card without money ends | T19 |
| The merchant lock is forgotten | T15 |
| The merchant lock does not hold for a single use | T15 |
| Another merchant is a number that is not good | T15. The invariant checker misses it |
| The controls come before the open account | T29 |
| The controls come before the request limit | T14. The invariant checker misses it |
| The funds come before the controls | T29 |
| A bad number is not counted by the request limit | T28 |
| A virtual card that the network declines is not counted by the request limit | T28. The invariant checker misses it |
| `window_next` stays at a bad number | T35 |
| `network_next` stays at a bad number | T09 |
| A bad number takes no log entry | T03. The invariant checker misses it |
| A bad token uses the limits of the network | T07 |
| A lower charge gives the card the rest back | T21 |
| A hold that ends gives the card its amount back | T22 |
| The number ends when its last month begins | T33 |
| Months are counted from the first day of the run | T33 |
| The number ends only in the step at the turn of the month | T31 |
| An ignored TICK ends numbers too | T32. The invariant checker misses it |
| A virtual card has no last month | T33 |
| The last month takes the amount left | T33 |
| The date of a request ends the number | T31. The invariant checker misses it |
| The pipeline puts the card in the token's place | T40 |
| The number is not in the message | T01 |
| A value made for the card is good for its token | T08 |

The rows marked as missed are run on the checker with the ingress at hand, and it is expected to stay silent (`NC-GYM-CARD-PROOF-1854`). T29 is a table of answers and no stream, so its rows have no mark. Two of them pass every invariant too: the number before the route, and the funds before the controls.

The allocation test of §11.4 also runs `credentialed`, in the partitions `4` and `1,1,1,1` with verification on and off (`NC-GYM-CARD-PROOF-1855`). One defective subject is added to its table (`NC-GYM-CARD-PROOF-1856`):

| Id | Defect | Finding |
|---|---|---|
| D39 | `card.network` allocates once, at the first `CREDENTIAL` it applies, over `credentialed`; in both partitions, verification on | one allocation, of `card.network`, at that record |

### 22.7 The oracle

The oracle accepts `R = 12` with the parameters of version 10 and refuses accounts that need a ninth digit (`NC-GYM-CARD-PROOF-1829`). It makes numbers and check digits with code of its own, written from the rules leaf.

### 22.8 Decisions & Alternatives

| Decision | Chosen | Alternatives | Reason |
|---|---|---|---|
| **What holds the wider masks** | A test of single steps, with two defective operators for each mask | A mask for each slot kind in the engine; nothing beyond the comparison with the oracle | The engine knows no slot kinds. The comparison sees a wrong byte at the next barrier, and only when a stream leads there; the test names the operator and the record, for every kind |
| **The kill inside `card.issuer`** | Aimed at the approval of T19 | Seeded kills alone | Between the approval and the commit lie few storage calls, and a drawn kill seldom lands there |
| **No text about numbers of approvals** | Left out | `report` reads the ingress for it | A report is made from an image. A second source would need the input at hand |
| **No measurement** | None | A P8 beside P7 | The check is a few instructions beside four blocks of SHA-256, and P7 carries the whole of an authorization |

## 23. Rules Version 13: Estimates and Extending Requests

What this document says of a version-12 stream or image holds for one of version 13 as well, with the exceptions that this section names. A *version-13 stream* is one whose manifest gives rules version 13 (`../rules/approval-kinds-design.md`).

### 23.1 Commands

- `--rules-version 13` makes a stream of version 13 (`NC-GYM-CARD-PROOF-1881`). A set of a lower version gets the world leaf's defaults for what it lacks (`NC-GYM-CARD-PROOF-1882`). The eight settings of `../world/world-design.md` §21.1 have flags from `--estimate-days` to `--estimate-less-permille`, which are usage errors at every lower version (`NC-GYM-CARD-PROOF-1883`). The bound on `--approvals-per-account` is that of version 7 (`NC-GYM-CARD-PROOF-1884`).
- `run` prints `SERVED` as the last name on the line `states`, after `REVERSED` (`NC-GYM-CARD-PROOF-1885`), and `UNMATCHED` as the last one on the line `flags` (`NC-GYM-CARD-PROOF-1932`). Below version 13 no text names it, `UNMATCHED` or one of VK1 to VK10 (`NC-GYM-CARD-PROOF-1886`).
- A statement line is that of version 12 (`NC-GYM-CARD-PROOF-1887`).
- Version 13 is a version for a whole run. `--apply-rules` with another version is refused over a version-13 stream, and 13 over any other (`NC-GYM-CARD-PROOF-1888`).

### 23.2 Streams in the suites

| Name | Stream |
|---|---|
| `stays` | The world leaf's set `stays`, its small world of rules version 13. Well formed; 70 days, with estimates that are renewed, raised, ended by their term or their longest life and asked for anew (`NC-GYM-CARD-PROOF-1889`) |
| `hostile-stays` | `stays` with every mutation kind of version 13 (`mutation_kinds(13)`) that has a target in it applied once (`NC-GYM-CARD-PROOF-1890`) |
| `hostile-stays-<kind>` | `stays` with one of the eleven kinds that version 12 does not have, applied three times (`NC-GYM-CARD-PROOF-1891`) |

What `stays` has to hold is required by the world leaf. `hostile-stays` has a floor of its own (`NC-GYM-CARD-PROOF-1892`).

| Suite | `fast` | `release` adds |
|---|---|---|
| `oracle` | `stays`, `hostile-stays`, every barrier (`NC-GYM-CARD-PROOF-1893`); the kinds cases and the comparison of versions 12 and 13 (§23.3) | each `hostile-stays-<kind>`, every barrier (`NC-GYM-CARD-PROOF-1894`) |
| `invariants` | `stays`, `hostile-stays` (`NC-GYM-CARD-PROOF-1895`) | each `hostile-stays-<kind>` |
| `kills` | the stream of the kinds case E1: the fixed plans and `E1-aimed` (§23.6) | `stays`: 3 seeds with 25 kills each (`NC-GYM-CARD-PROOF-1896`) |
| `matrix` | — | `stays` in full (`NC-GYM-CARD-PROOF-1897`) |
| `determinism` | — | `stays` (`NC-GYM-CARD-PROOF-1898`) |

`long` adds nothing, and the other suites run no version-13 stream. No version-13 stream has goldens or texts.

### 23.3 Kinds cases

The worked examples of `../rules/approval-kinds-examples.md` are cases of `attack oracle`, at every scale. X4 is a table of run parameters and is asked of the two programs directly (`NC-GYM-CARD-PROOF-1899`). The others are one stream each, so the suite has **84 kinds streams** and fails when it ran another number (`NC-GYM-CARD-PROOF-1900`). X2 runs at rules version 7, X5 at version 5, J2 and J3 at version 20, all others at version 13.

- **Streams.** The attack writes each stream itself, with a manifest of kind `edited` that states the example's `hold_days`, `estimate_days` and `estimate_life_days`, an `uncleared_permille` of 0 and the default settings of the world leaf for everything else.
- **Pipeline and oracle** must agree on both sinks and, at every barrier, on every slot, and no invariant may be violated (`NC-GYM-CARD-PROOF-1901`).
- **The stated values.** Pipeline and oracle are each held by themselves to the values of the example, at the barriers that §9.4 gives (`NC-GYM-CARD-PROOF-1902`). The check is shown able to fail for each value (`NC-GYM-CARD-PROOF-1903`).
- **Stopped and resumed.** Each stream of version 13 is also run in two lives (`NC-GYM-CARD-PROOF-1904`).
- **A run that changes its version.** X5 is also run with version 4 up to its third epoch, and its table of refusals is asked of the command (`NC-GYM-CARD-PROOF-1905`).
- **The oracle** accepts `R = 13` with the two terms, within the bounds of X4 (`NC-GYM-CARD-PROOF-1906`). It is written from the rules leaf alone, as for every version.

**Versions 12 and 13.** On a stream without a mark the two versions give one table (`NC-GYM-CARD-RULES-LIFE-138`). The suite runs the records of `credentialed` and of `hostile-credentialed` at both (`NC-GYM-CARD-PROOF-1907`). The records of E1 show the check able to fail (`NC-GYM-CARD-PROOF-1908`).

**The index and the full scan.** The suite runs `stays` and `hostile-stays` also with a settlement that visits every approval at every TICK, and requires equal tables (`NC-GYM-CARD-PROOF-1909`). At version 13 an approval can change through a record of another number, which is what an index misses first.

**Intake writes one slot.** For an `AUTH_RECORD` a test hands `card.limit` and `card.issuer` the record alone and looks at the whole table afterwards (`NC-GYM-CARD-PROOF-1910`). An operator that raises the first approval itself must fail it (`NC-GYM-CARD-PROOF-1911`).

### 23.4 Invariants

| Invariants | Need | Evaluated |
|---|---|---|
| VK1 to VK5 | one image | at every barrier of any version-13 stream, clean or not (`NC-GYM-CARD-PROOF-1912`) |
| VK6, VK7 | one image, and the ingress to know that the barrier is clean | where V14 to V16 are (`NC-GYM-CARD-PROOF-1913`) |
| VK8 | two images | wherever V18 is (`NC-GYM-CARD-PROOF-1914`) |
| VK9, VK10 | an image and the ingress | at every barrier, clean or not, for a run directory (`NC-GYM-CARD-PROOF-1915`) |

V11, V18, V26, V27, V29, V30, VS2, VS4, VP2 and VP6 have another form at version 13 (`NC-GYM-CARD-PROOF-1916`). What cannot be judged is named as skipped: VK8 without an earlier image (`NC-GYM-CARD-PROOF-1917`), and VK9 and VK10 without the ingress, each whatever else is given (`NC-GYM-CARD-PROOF-1933`). A report names the slot and a field (`NC-GYM-CARD-PROOF-1918`). Below version 13 the checker names none of the ten (`NC-GYM-CARD-PROOF-1919`), and the bytes 44 to 47 of an APPROVAL slot are reserved bytes, for `check` (`NC-GYM-CARD-PROOF-1920`) and for `compare` (`NC-GYM-CARD-PROOF-1931`).

For VK9 and VK10 the checker notes for each approval its accepted `AUTH_RECORD` records with kind, number and amount. Which of them is the first follows from the ingress alone, never from `legs` in the image.

In each image below one field is another one than the rules give, and every other byte is right. The run of an example goes on without records after its last table where the epoch asks for it. The checker must report the invariant of the row and nothing else (`NC-GYM-CARD-PROOF-1921`):

| Image | Judged with | Slot | Field | Right | Planted | Reported | The wrong rule behind it |
|---|---|---|---|---|---|---|---|
| X3, epoch 9 | — | 9 | `flags` | 0 | 2 | V11 | a flag on an approval on which nothing is over |
| E1, epoch 21 | — | 9 | reserved byte 40 | 0 | 1 | V13 | a field that no rule defines |
| E12, epoch 10 | epoch 9 | 9 | `state` | 4 | 6 | V18 | an approval that is finished changes its state |
| D1, epoch 31 | — | 11 | `settled_s` | 172,800 | 86,400 | V26 | a hold is open although its term is over |
| N5, epoch 93 | — | 13 | `flags` | 0 | 4 | V27 | a late mark without a late claim |
| D1, epoch 32 | epoch 31 | 11 | `settled_s` | 2,764,800 | 2,678,400 | V29 | an estimate that ends a day early |
| D1, epoch 6 | epoch 5 | 11 | `settled_s` | 172,800 | 122,401 | V30 | an open hold whose term moves without an extension |
| R1, epoch 11 | — | 9 | `reversed_amount` | 40,000 | 39,999 | VP2 | an approval is `REVERSED` with something left |
| W26, epoch 24 | clean barrier | 10 | `flags` | 2 | 0 | VP6 | a claim above what is left raises no flag |
| E1, epoch 21 | — | 10 | `legs` | 193 | 129 | VK1 | an extending request does not count as an estimate |
| X3, epoch 9 | — | 9 | `state` | 4 | 6 | VK2 | a request that no other one extends is finished |
| E11, epoch 9 | — | 9 | `flags` | 0 | 8 | VK3 | the mark stands on the request that was to be extended |
| D1, epoch 6 | — | 11 | `first_day` | 0 | 2 | VK4 | a day of confirmation on an estimate that nothing extended |
| X3, epoch 9 | — | 9 | `request_amount` | 30,000 | 100,000,000 | VK5 | an amount that no request and no claim gives |
| W3, epoch 36 | clean barrier | 9 | `legs` | 67 | 75 | VK6 | a final part leaves the hold of another number |
| R2, epoch 25 | clean barrier | 10 | `request_amount` | 10,000 | 9,999 | VK7 | an excess that is not taken from the hold |
| E1, epoch 22 | epoch 21 | 9 | `first_day` | 2 | 1 | VK8 | the day of the first confirmation is moved |
| E1, epoch 3 | its ingress | 9 | `legs` | 65 | 1 | VK9 | an estimate that is not marked as one |
| E1, epoch 21 | its ingress | 10 | `request_amount` | 0 | 1 | VK10 | an amount that joined and stays |

Twenty-one wrong programs satisfy every invariant. The table in `../rules/approval-kinds-design.md` §11 lists them, and the checker is run on them and expected to miss them (`NC-GYM-CARD-PROOF-1922`).

### 23.5 Claims

| Id | Claim | Attacks |
|---|---|---|
| R13, in part | At rules version 13 an extending request joins the open approval of its purchase in the step that confirms it, once; it raises the hold by its amount and starts the term of an estimate again; no estimate is held beyond its longest life; and at a clean barrier no hold stands beside a claim that uses it, whichever number of the purchase the claim names. This holds also when a message is repeated, comes out of order or comes late, and when the run was killed between two of them | the kinds cases of §23.3, stopped and resumed as well; `stays` and `hostile-stays`; VK1 to VK10, V26, V29 and V30; `E1-aimed` and, from the scale `release` on, seeded kills over `stays` |

Not attacked, or known to be false:

| Id | Claim | Why not |
|---|---|---|
| — | No hold ever stands beside its posting | **False** for a claim under an extension's number whose record has not come. W24 states the two days |
| — | Estimates under storage faults, lost writes, failed calls, exhaustive kills, the engine attacks and kills from outside | **Not attacked**. `sim`, `power`, `errors`, `barriers`, `engine` and `external` run no version-13 stream, and `matrix` and `determinism` run one from the scale `release` on |
| — | The invariants notice every wrong join or settlement | **False**, shown by the test of §23.4 |
| — | A flagged claim was late or uncovered by the network's rules | **False** in the cases that `../rules/approval-kinds-design.md` §13 names under disputes |
| — | A run that changes from another version to 13 | Not claimed. The program refuses it |
| — | Estimates over a full-size year | **Not attacked**. `stays` is small, and `year` is a version-2 stream |

### 23.6 Kills around a join: `E1-aimed`

At every scale `attack kills` makes one run of explicit plans over the stream of E1 (`NC-GYM-CARD-PROOF-1923`). The estimate stands on 1 January, the extending request on 20 January, in interval 21, and the claim on 22 January, in interval 23. Four lives are killed, in this order:

| Kill | Survivor | What the next life must do |
|---|---|---|
| when the handler returns from the TICK of 20 January 10:00 | 20 | take the request and join it: both were in memory only |
| right after the commit of epoch 21 | 21 | find the request joined, and not add its amount again |
| when the handler returns from the TICK of 22 January 13:00 | 22 | take and post the claim, and release the rest, once |
| right after the commit of epoch 23 | 23 | leave both approvals as they are |

Sinks and last barrier are compared with the oracle, and slots 9 and 10 with the values of the example (`NC-GYM-CARD-PROOF-1924`); the checks are shown able to fail (`NC-GYM-CARD-PROOF-1925`). Kills over version-13 streams are counted on lines of their own (`NC-GYM-CARD-PROOF-1926`).

### 23.7 Mutants and allocations

The mutants of estimates and extending requests are made in `card.edge`, `card.limit`, `card.issuer` and in settlement (`NC-GYM-CARD-PROOF-1927`). "E", "W", "R", "D", "N", "Q" and "X" name a kinds case:

| Mutant | Caught by |
|---|---|
| An estimate has the short term | E1, E2 |
| A final request has the long term | E11, E12 |
| The mark is read from the AUTH_DECIDE leg and the record's is ignored | E14 |
| A second record marks the slot | E14 |
| A second record's number replaces the first | E16 |
| The number is stored without the plus one | E6, W28 |
| A request that names itself is accepted | X1 |
| A kind above 2 is a final request | X1. The invariant checker misses it |
| An estimate may name a first approval | X1 |
| An estimate may have the amount 0 | X1 |
| An extension for 0 is tested against the credit | E8. The invariant checker misses it |
| An extension for 0 passes the request limit too | Q1, Q3. The invariant checker misses it |
| An extension does not count against the request limit | Q1, Q2 |
| An extension joins but does not renew the term | E1, E2. The invariant checker misses it |
| An extension that adds an amount renews nothing | E1, E6. The invariant checker misses it |
| An extension for 0 renews nothing | E2, E3. The invariant checker misses it |
| An extension renews a final request | E10, E11 |
| A final request is not raised | E10, E11. The invariant checker misses it |
| The added amount is held on both slots | E1, E6 |
| An extension joins only its first approval | W6, W20. The invariant checker misses it |
| An extension joins the approval it names, not that of the purchase | E6 |
| An extension joins an approval that ends in this step | E12, W36. The invariant checker misses it |
| An extension in the last window of the term finds it over | E3, E18. The invariant checker misses it |
| An extension that has waited does not join its first approval | W5, N7. The invariant checker misses it |
| The amounts together may pass the greatest one | E13, W35 |
| The greatest amount itself does not fit | E13, E19. The invariant checker misses it |
| No longest life | N1, N3 |
| The longest life counts from the last extension | E1, E2 |
| The longest life counts from the second of the confirmation | E1, E2 |
| The longest life holds only for an extended estimate | N6, N7 |
| An extension that stands holds nothing | E12, E13 |
| The numbers of a purchase know nothing of each other | E12, W1 |
| A claim takes nothing from another number until the final part | W3, W11 |
| A reversal takes nothing from another number | W11, W12 |
| The moved amount stays on the other number | E12, W1 |
| The moved amount is not kept, so the next step takes it again | E12, W1 |
| A final part ends only the hold of its own number | W1, W3 |
| A claim without a record leaves the purchase open | W32 |
| The full amount comes on top of what is posted | W18, W32. The invariant checker misses it |
| What was reversed before the full amount takes it away again | W32, W34. The invariant checker misses it |
| A reversal after the end puts a claim made in time over | R6. The invariant checker misses it |
| Every extension that stands is for the full amount | W10, W12 |
| An ended estimate stands at what was asked | E3, E5 |
| An ended estimate stands at 0, also when parts were claimed in time | W18, W35 |
| A declined estimate stands at what was asked | E5, W7 |
| An approval that ends in the step of its extension is never converted | W36 |
| An ended final request never counts as an estimate | W15, W30 |
| A claim under an ended number is late although another is open | E12, W1. The invariant checker misses it |
| A claim after the end is never late | E17, W8 |
| A claim that another number covers is over | W1, W3. The invariant checker misses it |
| An extension that found nothing carries no mark | E11, W8. The invariant checker misses it |
| Every extension for 0 is UNMATCHED | E3, E6. The invariant checker misses it |
| An extension for 0 of a final request counts as joined | E11. The invariant checker misses it |
| An approval used up under another number is REVERSED | E12, W2 |
| An approval closed by another number is CLEARED or REVERSED | E12, W1 |
| A hold lowered by another number renews its term | W3, W15 |
| The step posts before it joins | W24. The invariant checker misses it |

Two more are made in the engine alone:

| Mutant | Caught by |
|---|---|
| A step visits only the approvals of its own window and the noted ones | W1: the claim under the first number does not reach the hold of the second. The comparison of §23.3 finds it on `stays` as well (`NC-GYM-CARD-PROOF-1928`) |
| `card.issuer` keeps the numbers of joined requests in its own memory | `E1-aimed` of the suite `kills`. E1 without a stop is run on it as well and is expected to pass (`NC-GYM-CARD-PROOF-1929`) |

The allocation test of §11.4 also runs `stays`, in the partitions `4` and `1,1,1,1` with verification on and off (`NC-GYM-CARD-PROOF-1930`).

### 23.8 Decisions & Alternatives

| Decision | Chosen | Alternatives | Reason |
|---|---|---|---|
| **Expected values of the kinds cases** | Those of `../rules/approval-kinds-examples.md`, by reference | A table here | A copy would be a second place to correct. |
| **Planted images** | From examples, continued where needed | Images made by hand | An image of a run is right in every other byte, so one report is one cause. |
| **A run with a full scan** | In the suite `oracle` | A mutant alone | The index is where version 13 differs most from the versions before it, and a mutant shows one way to be wrong. |
| **The aimed run** | Over a join and its claim | Over the end of the longest life | The join is the one act that would show twice in a sum. The end of a hold is attacked by `L26-aimed`. |
| **`stays` in `matrix`** | From the scale `release` on | At `fast` as well | Version 13 adds no operator. |

## 24. Rules Version 14: Payouts and Take-Backs

What this document says of a version-13 stream or image holds for one of version 14 as well, with the same exceptions and with what this section adds. A *version-14 stream* is one whose manifest gives rules version 14 (`../rules/credit-balance-design.md`).

### 24.1 Commands

- `--rules-version 14` makes a stream of version 14 (`NC-GYM-CARD-PROOF-1961`). A set of a lower version gets the world leaf's defaults for what it lacks (`NC-GYM-CARD-PROOF-1963`). The six settings of `../world/world-design.md` §22.1 have flags from `--payout-days` to `--refund-take-back-permille`, which are usage errors at every lower version (`NC-GYM-CARD-PROOF-1962`).
- `run` prints two lines after the line `refunds` (`NC-GYM-CARD-PROOF-1964`, `NC-GYM-CARD-PROOF-2017`). The number to look at is the last of the second: take-backs that never reached a slot.
- Version 14 is a version for a whole run. `--apply-rules` with another version is refused over a version-14 stream, and 14 over any other (`NC-GYM-CARD-PROOF-1968`).
- Below version 14 no text names a payout, a take-back or one of the invariants VC1 to VC12 (`NC-GYM-CARD-PROOF-1967`).

```
payouts <n> for <cents>, without a request <n>, held back <n>, requests ended <n>, rejected <n>
take-backs <n> for <cents>, refused <n>, rejected <n>
```

**A statement line** has two amounts more after the refunds, before the minimum payment and the texts of interest and disputes: `, refunds <cents>, taken back <cents>, payouts <cents>, minimum due <cents>` (`NC-GYM-CARD-PROOF-1965`, `NC-GYM-CARD-PROOF-2018`, `NC-GYM-CARD-PROOF-2019`, `NC-GYM-CARD-PROOF-2020`). The refunds are all that were credited in the cycle, those taken back later among them. With the late fee and the interest the amounts of the line explain the new balance (`NC-GYM-CARD-PROOF-1991`), and where a dispute was credited the text `, credits` of §21.1 gives the rest. Below the line stand the refunds of the statement as at version 13, then its take-backs, then its payouts, each on a line of its own (`NC-GYM-CARD-PROOF-1966`, `NC-GYM-CARD-PROOF-2021`, `NC-GYM-CARD-PROOF-2022`), as `NC-GYM-CARD-RULES-PAYOUT-068` asks:

```
refund account 0 cycle 1 number 1 credited 2028-01-10 30000 TAKEN_BACK
take-back account 0 cycle 1 number 1 of 2028-01-11 30000
payout account 0 cycle 1 of 2028-01-08 10000
```

A refund has ` TAKEN_BACK`, ` TAKE_BACK_REFUSED` and ` PAID_SINCE` after the names of version 9. A payout with `HELD_BACK` ends in ` HELD_BACK, a part of the credit is kept for open purchases`, and one that nobody asked for in ` WITHOUT_REQUEST`.

### 24.2 Streams in the suites

| Name | Stream |
|---|---|
| `credits` | The world leaf's set `credits`, its small world of rules version 14. Well formed (`NC-GYM-CARD-PROOF-1969`) |
| `hostile-credits` | `credits` with every mutation kind of version 14 (`mutation_kinds(14)`) applied once (`NC-GYM-CARD-PROOF-1970`) |
| `hostile-credits-<kind>` | `credits` with one of the thirteen kinds that version 13 does not have, applied three times (`NC-GYM-CARD-PROOF-1971`) |

What `credits` has to hold is required by the world leaf. `hostile-credits` has a floor of its own (`NC-GYM-CARD-PROOF-1972`), because no well-formed stream has a repeat or a wrong amount. That a request and a take-back wait unjudged at a barrier is required of the streams made for it (`NC-GYM-CARD-PROOF-1973`).

| Suite | `fast` | `release` adds |
|---|---|---|
| `oracle` | `credits`, `hostile-credits`, every barrier (`NC-GYM-CARD-PROOF-1974`); the credit cases and the comparisons of versions 13 and 14 (§24.3) | each `hostile-credits-<kind>`, every barrier (`NC-GYM-CARD-PROOF-1975`) |
| `invariants` | `credits`, `hostile-credits` (`NC-GYM-CARD-PROOF-1976`) | each `hostile-credits-<kind>` |
| `kills` | the stream of the credit case CB23: the fixed plans and `CB23-aimed` (§24.7); the payer over it (§24.6) | `credits`: 3 seeds with 25 kills each, with the payer (`NC-GYM-CARD-PROOF-1977`) |
| `matrix` | — | `credits` in full (`NC-GYM-CARD-PROOF-1978`) |
| `determinism` | — | `credits` (`NC-GYM-CARD-PROOF-1979`) |

`long` adds nothing, and the other suites run no version-14 stream. `matrix` and `determinism` are shown able to fail with one other `PAYOUT.amount` (`NC-GYM-CARD-PROOF-1980`). No version-14 stream has goldens or texts.

### 24.3 Credit cases

The worked examples of `../rules/credit-balance-examples.md` are cases of `attack oracle`, at every scale. CB1 to CB72, CX2 and CX3 are one stream each, so the suite has **74 credit streams** and fails when it ran another number (`NC-GYM-CARD-PROOF-1984`). CX3 runs at rules version 13, all others at version 14. CX1 is a table of run parameters and is asked of the two programs directly (`NC-GYM-CARD-PROOF-1992`), CX5 a refusal, which is asked of the command (`NC-GYM-CARD-PROOF-1993`), and CX4 a comparison (below).

- **Streams.** The attack writes each stream itself, as for the refund cases of §19.3, with a manifest of kind `edited` that states the `payout_days` and `payout_cycles` of the example, 0 for every other setting of `../world/world-design.md` §22.1 that may be 0 and the default for the rest. It has no places for disputes and no rate, and every request reads the chip.
- **Pipeline and oracle** must agree on both sinks and, at every barrier, on every slot (`NC-GYM-CARD-PROOF-1985`), and no invariant may be violated (`NC-GYM-CARD-PROOF-1986`).
- **The stated values.** Pipeline (`NC-GYM-CARD-PROOF-1987`) and oracle (`NC-GYM-CARD-PROOF-1988`) are each held by themselves to the values of the example, the pipeline at the barriers that §9.4 gives. The check is shown able to fail for each value (`NC-GYM-CARD-PROOF-1989`).
- **Stopped and resumed.** Each stream of version 14 is also run in two lives (`NC-GYM-CARD-PROOF-1990`). CB23, CB54 and CB67 say where the first ends.
- **The oracle** accepts `R = 14` (`NC-GYM-CARD-PROOF-1981`) and refuses what the rules refuse (`NC-GYM-CARD-PROOF-1982`). Below version 14 it does not read the two parameters (`NC-GYM-CARD-PROOF-1983`). It is written from the rules leaf alone, as for every version.

**Versions 13 and 14.** Where nothing of version 14 happens the two versions give one table and one output (`NC-GYM-CARD-RULES-PAYOUT-005`). The suite runs the records of `refunds` and of every refund case at both (`NC-GYM-CARD-PROOF-1994`, `NC-GYM-CARD-PROOF-2023`, `NC-GYM-CARD-PROOF-2024`). RX2 and RX5 are the exception that CX4 states, and are held to it. The records of CB58, whose credit is paid out without a request, show the check able to fail (`NC-GYM-CARD-PROOF-1995`).

**`card.issuer` writes one slot.** For a request and a take-back a test hands the operator the record alone and looks at the whole table afterwards (`NC-GYM-CARD-PROOF-1996`). An operator that adds a take-back to the balance itself must fail it (`NC-GYM-CARD-PROOF-1997`).

### 24.4 Invariants

| Invariants | Need | Evaluated |
|---|---|---|
| VC1 to VC3, VC5 to VC9, VC12, and of VC4 that no request waits beyond its pay day | one image | at every barrier of any version-14 stream, clean or not (`NC-GYM-CARD-PROOF-1998`) |
| of VC4 that nothing is unjudged | one image, and the ingress to know that the barrier is clean | where V14 to V16 are (`NC-GYM-CARD-PROOF-1999`) |
| VC10 | two images | wherever V18 is (`NC-GYM-CARD-PROOF-2000`) |
| VC11 | an image and the ingress | at every barrier, clean or not, for a run directory (`NC-GYM-CARD-PROOF-2001`) |

V2, V3, V4, V13, V20, V24, V25, VI5, VR1, VR7 and VR8 have another form at version 14 (`NC-GYM-CARD-PROOF-2002`). What cannot be judged is named as skipped (`NC-GYM-CARD-PROOF-2003`, `NC-GYM-CARD-PROOF-2025`, `NC-GYM-CARD-PROOF-2026`). Below version 14 the checker names none of the twelve (`NC-GYM-CARD-PROOF-2004`), and `compare` calls the bytes that version 14 gives a REFUND slot reserved (`NC-GYM-CARD-PROOF-2005`).

In each image below the values of one row are other ones than the example states, and every other byte is right. The checker must report the invariant of the row and nothing else (`NC-GYM-CARD-PROOF-2006`):

| Image | Judged with | Slot | Field | Right | Planted | Reported | The wrong rule behind it |
|---|---|---|---|---|---|---|---|
| CB1, epoch 9 | — | 27 | `state` | 1 | 2 | VC1 | a state that no rule defines |
| CB1, epoch 9 | — | 27 | reserved byte 8 | 0 | 1 | VC1 | a field that no rule defines |
| CB1, epoch 9 | — | 27 | `day` | 21,191 | 21,189 | VC2 | a payout has the day of another place |
| CB58, epoch 65 | — | 52, 7, 3, 1 | `amount`, `new_balance`, `posted_balance`, `open_to_buy` | 10,000, 0, 0, 100,000 | 9,999, −1, −1, 100,001 | VC3 | an aged payout leaves a cent |
| CB1, epoch 6 | — | 25 | `received_day` | 21,186 | 21,183 | VC4 | a request waits beyond its pay day |
| CB10, epoch 9 | — | 27 | `marks` | 1 | 0 | VC5 | a part is kept back and not said |
| CB62, epoch 62 | — | 1 | `credit_limit`, `open_to_buy` | 100,000, 9,999 | 100,001, 10,000 | VC6 | holds of exactly the limit put a payout off |
| CB18, epoch 12 | — | 18 | `taken_back_day` | 21,194 | 21,195 | VC7 | taken back on the second day |
| CB18, epoch 12 | — | 18 | `reason` | 2 | 4 | VC7 | the reason is not looked at |
| CB22, epoch 9 | — | 17 | `marks` | 16 | 0 | VC8 | a payout leaves no mark |
| CB10, epoch 20 | — | 1 | `credit_limit`, `open_to_buy` | 100,000, 0 | 99,999, −1 | VC9 | more is owed than the limit and nothing says why |
| CB1, epoch 12 | epoch 9 | 25 | `ended` | 1 | 0 | VC10 | a request that ended is forgotten |
| CB1, epoch 6 | its ingress | 25 | `request_s` | 303,600 | 303,601 | VC11 | the slot is not what the record said |
| CB20, epoch 13 | its ingress | 17 | `reason` | 2 | 3 | VC11 | the same |
| CB18, epoch 12 | its ingress | 18 | `take_back_s` | 987,600 | 987,601 | VC11 | the same |
| CB1, epoch 12 | — | 27, 3, 1 | `amount`, `posted_balance`, `open_to_buy` | 10,000, 0, 100,000 | 10,001, 1, 99,999 | VC12 | more is paid out than came in |
| CB1, epoch 9 | — | 17 | reserved byte 32 | 0 | 1 | V13 | a field that no rule defines |
| CB1, epoch 9 | — | 17 | reserved byte 2 | 0 | 1 | V13 | the same |

The table in `../rules/credit-balance-design.md` §11 lists wrong programs that satisfy every invariant on the example named. The checker is run on them and expected to miss them (`NC-GYM-CARD-PROOF-2007`).

### 24.5 Claims

| Id | Claim | Attacks |
|---|---|---|
| R8, in part | At rules version 14 a credit is paid out once: on request by the step that ends the fifth day after the one it was received on, without a request at the sixth statement in credit, and never more than the credit or the room. A refund that a payout followed cannot be taken back, and no take-back leaves an account over its limit. This holds also when records are repeated, late, too early or for another amount, and when the run was killed between a request, its payout and a take-back | the credit cases of §24.3, stopped and resumed as well; `credits` and `hostile-credits`; VC1 to VC12 and V2, V3, V4, V20, V24, V25, VR1, VR7 and VR8; `CB23-aimed` and, from the scale `release` on, seeded kills over `credits` |
| R1, in part | A payer that reads committed images and keeps its numbers sends each payout of a run once, whatever kills the run had | the payer of §24.6 |

Not attacked, or known to be false:

| Id | Claim | Why not |
|---|---|---|
| — | An account never owes more than its limit after a payout | **False**. A purchase charged after its hold has ended, was reversed or was too small is posted in full (CB16, CB17). VC9 says that nothing else brings it about |
| — | The regulation's seven business days are kept for every credit | **False** for one that arises after the pay day (CB44), and for a stream without TICKs (CB46) |
| — | The money arrives | Not claimed. The card year decides a payout and does not send it |
| — | The invariants notice every wrong payout and take-back | **False**, shown by the test of §24.4. The comparison with the oracle finds each, and the credit cases state the values |
| — | A take-back answers the refund it means | Not claimed. The rules know a refund by its number alone |
| — | Payouts under storage faults, lost writes, failed calls, exhaustive kills, the engine attacks and kills from outside | **Not attacked**. `sim`, `power`, `errors`, `barriers`, `engine` and `external` run no version-14 stream, and `matrix` and `determinism` run one from the scale `release` on |
| — | A run that changes to version 14 | Not claimed. The rules refuse it |
| — | Payouts over a full-size year | **Not attacked**. `credits` is small, CB68 is a year of one account, and `year` is a version-2 stream |

### 24.6 The payer

A *payer* stands for the program that sends the money (`../rules/credit-balance-design.md` §8). It lives in the proof leaf alone and sends nothing: it keeps a list of numbers, `run_tag` with the slot id, and the amounts it would have sent. It is given the newest valid image of the run directory after each life of a kill run and after the last, and its list is kept through all of them.

At the end the list must hold each payout of the last image once, with its amount, and nothing else (`NC-GYM-CARD-PROOF-2008`). The check runs over the stream of CB23 and, from the scale `release` on, over `credits`, each played under two seeds and so under two tags with one list.

Three wrong payers must fail it (`NC-GYM-CARD-PROOF-2009`):

| Payer | What it sends |
|---|---|
| reads the table at the return of the settlement handler | a payout of a life that was killed before the commit, in a directory whose run is not resumed |
| forgets its list after each life | the payout of CB23 again |
| keeps the slot id without the tag | nothing for the second run |

### 24.7 Kills around a payout: `CB23-aimed`

At every scale `attack kills` makes one run of explicit plans over the stream of CB23 (`NC-GYM-CARD-PROOF-2010`). The request arrives on 3 January 12:20, the refund on 8 January 10:20, the payout is made at 9 January 00:00, and the take-back arrives at 10:20 of that day. Four lives are killed, in this order:

| Kill | Survivor | What the next life must do |
|---|---|---|
| right after the commit of epoch 4 | 4 | find the waiting request and its day in the image |
| when the handler returns from the TICK of 9 January 00:00 | 8 | credit the refund and pay again, into the same place: the first payout was in memory only |
| right after the commit of epoch 9 | 9 | leave the payout as it is |
| when the handler returns from the TICK of 9 January 11:00 | 9 | refuse the take-back again, by the mark in the image |

Sinks and last barrier are compared with the oracle, and the slots 17, 25, 27 and 3 with the values of the example (`NC-GYM-CARD-PROOF-2011`); the checks are shown able to fail (`NC-GYM-CARD-PROOF-2012`). Kills over version-14 streams are counted on lines of their own (`NC-GYM-CARD-PROOF-2013`).

### 24.8 Mutants and allocations

The mutants of payouts and take-backs are made in `card.edge`, in `card.issuer` and in settlement (`NC-GYM-CARD-PROOF-2014`). "CB" and "CX" name a credit case:

| Mutant | Caught by |
|---|---|
| The day received is that of the stamp | CB3 |
| The pay day is one day too early | CB1 |
| The pay day is one day too late | CB1 |
| A request is paid on its pay day alone, never on a later one | CB56 |
| The amount is the credit of the day of the request | CB7 |
| Open purchases keep nothing back | CB10 |
| Every open purchase keeps its amount back | CB10 |
| A request is paid in full or not at all | CB10 |
| A payout below 100 cents is not made | CB49 |
| A request waits until there is something to pay | CB6 |
| An account that is not open is paid | CB48 |
| Another request starts the waiting again | CB42 |
| Only a request that was paid is counted | CB6 |
| `HELD_BACK` stands on every payout with an open purchase | CB11 |
| Payouts take the next free place | CB1 |
| An aged payout after one statement less | CB58 |
| An aged payout after one statement more | CB58 |
| A statement of exactly 0 counts as one in credit | CB58 |
| An aged payout pays a part | CB62 |
| An aged payout is made after the statement is written | CB58 |
| Nothing is paid without a request | CB58 |
| A payout is taken off the payments | CB1 |
| A payout counts as a purchase | CB1 |
| The amount of a payout is cut to four bytes | CB50 |
| A take-back is accepted on the second day after the credit | CB20 |
| A take-back is accepted on the day of the credit alone | CB17 |
| The day of a take-back is that of its stamp | CB20 |
| A take-back may name another amount | CB29 |
| The reason of a take-back is not looked at | CB31 |
| A take-back waits for its refund | CB32 |
| A take-back is accepted after a payout | CB22 |
| A payout marks only refunds of its own day and before | CB47 |
| A take-back may leave the account over its limit | CB25 |
| A take-back does not look at open purchases | CB26 |
| A take-back may not end on the limit exactly | CB27 |
| A take-back counts as a purchase | CB18 |
| A take-back is taken off the payments | CB36 |
| A refund that was taken back asks for nothing less in the due test | CB18 |
| A refund that was taken back still uses up its purchase | CB38 |
| A payout does not mark a refund whose take-back was refused before | CB71 |
| A refusal is final | CB20 |
| A refusal leaves no mark | CB20 |
| A take-back that waits is replaced by the next one | CB30 |
| An accepted take-back is applied again when it comes again | CB34 |
| A refund that was taken back frees its number | CB17 |
| A take-back is judged before the refund of its window is credited | CB33 |
| Another account's refund can be taken back | CX2 |
| The zero bytes of the two payloads are not read | CX2 |
| A request may name any amount | CX2 |
| Settlement keeps the waiting requests in its own memory alone | CB54 in two lives |
| Settlement keeps the mark `PAID_SINCE` in its own memory alone | CB23 in two lives, and `CB23-aimed` of the suite `kills` |
| Settlement counts the statements in credit in its own memory alone | CB67 in two lives |
| `card.issuer` raises `posted_balance` when it takes a take-back | the test of single steps in §24.3 |

CB54 and CB67 without a stop are run on the mutants that keep things in memory as well, and are expected to pass (`NC-GYM-CARD-PROOF-2015`).

The allocation test of §11.4 also runs `credits`, in the partitions `4` and `1,1,1,1` with verification on and off (`NC-GYM-CARD-PROOF-2016`).

### 24.9 Decisions & Alternatives

| Decision | Chosen | Alternatives | Reason |
|---|---|---|---|
| **Payouts of a statement** | A sum on its line and a line for each | The sum alone; the lines alone | As for refunds (§19.8): without the sums the amounts of the line do not explain the balance, and 12 CFR 1026.7(b) asks for each entry with its date. |
| **A refund that was taken back, on its statement** | Shown as a credit and as a debit | Left out; the two set against each other | They can stand on two statements, and the first is cut already. |
| **The payer** | A list in the attack, over the images that kills leave | A program of its own; a model in Python alone | The rule binds a program that the card year does not have. What can be tried is that images and numbers are enough to keep it. |
| **Fixtures** | `credits`, `hostile-credits` and one for each new mutation kind | One for each of the 148 kinds | The other kinds act on version 14 as on the versions before it. |
| **The aimed run** | Over CB23 | Over CB54 | CB23 has all that a restart can lose: a waiting request, a refund, a payout and the mark that forbids the take-back. |
| **Expected values of the credit cases** | Those of `../rules/credit-balance-examples.md`, by reference | A table here | A copy would be a second place to correct. |

## 25. Rules Version 15: A Place for Each Payment, and Payments That Come Back

What this document says of a version-14 stream or image holds for one of version 15 as well, with what this section adds. Version 15 is that of `../rules/payments-design.md`, and a *payment-place stream* is one whose manifest gives this version.

### 25.1 Commands

- `--rules-version 15` makes a stream of this version (`NC-GYM-CARD-PROOF-2041`). A set of a lower version gets the world leaf's defaults for what it lacks (`NC-GYM-CARD-PROOF-2043`). The settings of `../world/world-design.md` §23.1 have flags of their names, with `-` for `_`, which are usage errors at every lower version (`NC-GYM-CARD-PROOF-2042`).
- Version 15 is a version for a whole run. `--apply-rules` with another version is refused over a stream of it, and `--apply-rules` with version 15 over any other (`NC-GYM-CARD-PROOF-2044`). Two versions have two tables of different size, so nothing could be carried over.
- `run` prints on the line `payments` what was credited and what came back, and directly after it the line `refused` (`NC-GYM-CARD-PROOF-2045`):

```
payments <n> credited, <cents>; <n> returned, <cents>
refused <n> payments, <cents>; <n> returns; <n> too late, <cents>; <n> waiting
```

  A number other than 0 on the second line says that money arrived and was not credited, or that a return had no effect. The cents behind *too late* are what the issuer has lost by returns after the 60th day. In every other run no text names a returned or refused payment or one of VY1 to VY10 (`NC-GYM-CARD-PROOF-2046`).

- Two older lines say less than one might read into them. `interest` is the interest of the periods and leaves out what returns added, which is on the PAYMENT slots. `minimums` counts the marks of statements and ledgers. A minimum that a return shows as missed one close after the credit has its mark on the payment alone and is not in that count.

**A statement line** of a payment-place stream has, after the text of the late fee, `, for the minimum due <YYYY-MM-DD>` where a return brought the fee (`NC-GYM-CARD-PROOF-2049`). Directly after the interest of the period follows for each payment that came back in the cycle, in ascending number, `, payment of <YYYY-MM-DD> returned <YYYY-MM-DD> <x>`, and where it added interest `, interest added for it <i>` (`NC-GYM-CARD-PROOF-2047`). `interest this period <t>` stands before `interest this year` when interest was added, and the total of the year contains it (`NC-GYM-CARD-PROOF-2048`). The line of S2 of P8 contains

```
, sum of daily balances 126970, interest 126, payment of 2028-01-03 returned 2028-02-03 30000, interest added for it 930, interest this period 1056, interest this year 1056
```

### 25.2 Streams in the suites

| Name | Stream |
|---|---|
| `returns` | The world leaf's set `returns`, its small world of this version. Well formed; fourteen months in which two payments of five come back, up to 62 days later (`NC-GYM-CARD-PROOF-2050`) |
| `hostile-returns` | `returns` with every mutation kind that the world leaf has for this version applied once (`NC-GYM-CARD-PROOF-2051`) |
| `hostile-returns-<kind>` | `returns` with one of the ten kinds that version 14 does not have, or with `payment_number_unusable` or `payment_flood`, applied three times (`NC-GYM-CARD-PROOF-2052`) |

What `returns` has to hold is required by the world leaf. `hostile-returns` has a floor of its own (`NC-GYM-CARD-PROOF-2053`).

| Suite | `fast` | `release` adds |
|---|---|---|
| `oracle` | `returns`, `hostile-returns`, every barrier (`NC-GYM-CARD-PROOF-2054`); the payment-place cases, the account without its bad payments and the count of payments (§25.3) | each `hostile-returns-<kind>`, every barrier (`NC-GYM-CARD-PROOF-2055`) |
| `invariants` | `returns`, `hostile-returns` (`NC-GYM-CARD-PROOF-2056`) | each `hostile-returns-<kind>` |
| `kills` | the stream of P5: the fixed plans and `P5-aimed` (§25.6) | `returns`: 3 seeds with 25 kills each (`NC-GYM-CARD-PROOF-2057`), some of them between a credit and its return (`NC-GYM-CARD-PROOF-2058`) |
| `matrix` | `returns`, in the partitions `4` and `1,1,1,1` (`NC-GYM-CARD-PROOF-2059`) | `returns` in full (`NC-GYM-CARD-PROOF-2060`) |
| `determinism` | — | `returns` (`NC-GYM-CARD-PROOF-2061`) |

`long` adds nothing, and the other suites run no stream of this version. `matrix` and `determinism` are shown able to fail with one kept figure changed (`NC-GYM-CARD-PROOF-2062`). No stream of this version has goldens or texts.

### 25.3 Payment-place cases

The worked examples of `../rules/payments-examples.md` are cases of `attack oracle`, at every scale. Those with a line "Run" are one stream each, so the suite has **60 payment-place streams** and fails when it ran another number (`NC-GYM-CARD-PROOF-2072`). P44 and P45 are records, asked of the two programs directly (`NC-GYM-CARD-PROOF-2079`).

- **Pipeline and oracle** must agree on both sinks and, at every barrier, on every slot (`NC-GYM-CARD-PROOF-2073`), and no invariant may be violated (`NC-GYM-CARD-PROOF-2074`).
- **The stated values.** Pipeline (`NC-GYM-CARD-PROOF-2075`) and oracle (`NC-GYM-CARD-PROOF-2076`) are each held by themselves to the values of the example. The check is shown able to fail for each value (`NC-GYM-CARD-PROOF-2077`).
- **Stopped and resumed.** Each stream is also run in two lives, the first of which ends while a payment stands that comes back later, where the example has one (`NC-GYM-CARD-PROOF-2078`).
- **The oracle** accepts `R = 15` with its `payment_places` (`NC-GYM-CARD-PROOF-2071`) and refuses one outside its range (`NC-GYM-CARD-PROOF-2094`). It is written from the rules leaf alone. It does not read a HISTORY slot to form interest again: it keeps the day of every amount itself and forms the cycle anew, and writes HISTORY as an output. An oracle that read it would agree with every wrong figure in it.

**The account without its bad payments** (`NC-GYM-CARD-PROOF-2080`). The claim of the area is that a returned payment has repaid nothing, and it can be asked of one program alone:

1. The stream of a case, or of `returns`, is run as it is.
2. At a barrier the suite takes the numbers of the payments that have been returned so far and runs the same records again, the amounts of these payments set to 0 inside the model and every late fee held at the amount and the day of the first run.
3. Balance, sum of daily balances and marks of grace of the two must be *equal*, at the barrier at which a payment has come back and at every later one up to the next return.

The second run is a program of the check and no run of the rules, because a `PAYMENT` of 0 is a dead letter and a fee held from outside is no rule. One cent-day of difference fails (`NC-GYM-CARD-PROOF-2081`).

**No payment vanishes** (`NC-GYM-CARD-PROOF-2082`). For every stream of this version, the check counts from the ingress alone the accepted payments of each account and their sum, and from the last table the places with a payment and the refused ones. Together with the exact copies they must be equal. The check is shown able to fail with one refused payment that is not counted (`NC-GYM-CARD-PROOF-2083`).

**This version and version 14** (`NC-GYM-CARD-PROOF-2084`). The records of `payments` and of `interest` are run at version 14 and, with the addresses of their payments changed, at version 15. Up to the first barrier at which a payment is held, the slots up to the last PAYOUT slot are equal but for `32..40` of LEDGER. The records of P29 show the check able to fail (`NC-GYM-CARD-PROOF-2085`).

### 25.4 Invariants

| Invariants | Need | Evaluated |
|---|---|---|
| VY2 to VY6 and what one image shows of VY1 | one image; VY4 and the last part of VY2 a clean barrier | at every barrier of any payment-place stream (`NC-GYM-CARD-PROOF-2063`) |
| VY1 in full, VY7, VY8, VY9 | an image and the ingress, TICKs included | at every barrier, clean or not, for a run directory (`NC-GYM-CARD-PROOF-2064`) |
| VY10 | two images | wherever V18 is (`NC-GYM-CARD-PROOF-2065`) |

V2, V3, V4, V13 and V19 have another form, and V14, V20, V21, V22, V24, V25, VI1, VI2 and VI5 are neither evaluated nor named for an account without a dispute (`NC-GYM-CARD-PROOF-2066`); what is judged on one with a dispute, `NC-GYM-CARD-RULES-PAY-194` says. What cannot be judged is named as skipped (`NC-GYM-CARD-PROOF-2067`). A report names the slot and a field (`NC-GYM-CARD-PROOF-2068`).

VY9, which VY7 and the interest of VY8 share, is a second program for the interest, not a second call of the first one, and reads no HISTORY slot (`NC-GYM-CARD-PROOF-2069`).

In each image below the named fields are other ones than the example has, by the amount given, and every other byte is right. The checker must report the invariants of the row and no other (`NC-GYM-CARD-PROOF-2070`). A day is the barrier at its 00:00, and "payment", "LEDGER", "AUTH" and "HISTORY" are slots of account 0:

| Case | Day | Given | Field changed | Reported |
|---|---|---|---|---|
| P35 | 14 Jan | the ingress | payment 0 `refused_count` −1; payment 0 `refused_sum` −4,000 | VY1, VY8 |
| P35 | 14 Jan | the image alone | payment 0 `refused_count` −1; payment 0 `refused_sum` −4,000 | nothing |
| P7 | 22 Mar | the image alone | payment 0 `marks` −1 | VY2 |
| P1 | 23 Jan | the image alone | payment 0 `returned_day` +61 | VY2 |
| P17 | 28 Jan | the image alone | LEDGER `cycle_payments` −1 | V2, V4, VY3 |
| P1 | 23 Jan | the image alone | LEDGER `posted_balance` −1; AUTH `open_to_buy` +1 | V2, V4 |
| P29 | 4 Jan | the image alone | AUTH `open_to_buy` +80,000 | VY4 |
| P18 | 28 Jan | the image alone | LEDGER `past_due` +1 | VY5 |
| P22 | 27 Feb | the image alone | payment 0 `fee_charged` +400; LEDGER `cycle_late_fee` +400; LEDGER `posted_balance` +400; AUTH `open_to_buy` −400 | VY5 |
| P3 | 6 Feb | the image alone | LEDGER `returned_interest` +1 | VY6 |
| P3 | 6 Feb | the image alone | LEDGER `returned_interest` +1; payment 0 `interest_added` +1; LEDGER `posted_balance` +1; AUTH `open_to_buy` −1 | nothing |
| P3 | 6 Feb | the ingress | LEDGER `returned_interest` +1; payment 0 `interest_added` +1; LEDGER `posted_balance` +1; AUTH `open_to_buy` −1 | VY8, VY9 |
| P3 | 6 Feb | the ingress | payment 0 `sum0` +1 | VY8 |
| P56 | 6 Mar | the ingress | payment 0 `interest_added` −637; payment 1 `interest_added` +637 | VY8 |
| P56 | 6 Mar | the image alone | payment 0 `interest_added` −637; payment 1 `interest_added` +637 | nothing |
| P20 | 28 Jan | the ingress | payment 0 `marks` −2; payment 1 `marks` +2; payment 0 `fee_charged` −2,500; payment 1 `fee_charged` +2,500 | VY8 |
| P3 | 26 Jan | the ingress | history 8, balance of the day +1 | VY7 |
| P3 | 26 Jan | the image alone | history 8, balance of the day +1 | nothing |
| P36 | 13 Jan | the ingress | payment 0 `paid_ns` +1 | VY8 |
| P3 | 6 Feb | the ingress | LEDGER `interest_sum` +309,300 | VY9 |
| P3 | 6 Feb | the image alone | LEDGER `interest_sum` +309,300 | nothing |
| P1 | 25 Jan | the image of 23 Jan | payment 0 `returned_day` +1 | VY10 |

Rows that report nothing show what one image cannot tell. The checker is also run on the wrong programs of `../rules/payments-design.md` §13 and expected to miss them (`NC-GYM-CARD-PROOF-2093`).

### 25.5 Claims

| Id | Claim | Attacks |
|---|---|---|
| R7, in part | At version 15 every accepted payment of an account is credited, or is counted and summed in a slot of that account, whatever its number and whatever came before it, also in a stream that repeats, exchanges and invents payment numbers and in a run that was killed | the count of payments of §25.3 over `returns`, `hostile-returns` and each `hostile-returns-<kind>`; VY1 and VY8 |
| R12, in part | A payment that comes back within 60 days has repaid nothing: balance, sum of daily balances and marks of grace equal, to the cent and the cent-day, those of an account that was never credited with it, with the late fees held as charged. This holds after one, two and three closes, for several payments, when TICKs are missing across a close, and when the run was killed on any day between the credit and the return | the payment-place cases of §25.3, stopped and resumed as well; the account without its bad payments; `returns` and `hostile-returns`; VY7 and VY9; `P5-aimed` and, from the scale `release` on, seeded kills over `returns` |
| R8, in part | Money beyond what an account owed opens no room for 60 days, and an account whose payments come back owes at most one credit limit more for each of them, fees and interest apart | the cases P29 to P33; VY4 |

Not attacked, or known to be false:

| Id | Claim | Why not |
|---|---|---|
| — | Every payment is credited as of its receipt (12 CFR 1026.10) | **False** for a payment under a used number or one without a place. It is counted, and `../rules/payments-design.md` §16.1 states the departure |
| — | An account whose payments come back pays the late fees of one that never paid | **False**. `../rules/payments-design.md` §7.3 has the figures |
| — | A payment comes back after more than 60 days | Not taken back. The slot is marked, and the line `refused` counts it |
| — | A payment that comes back to an account with a dispute leaves the interest, the grace and the fees of the account without it | **In part**. PB9 to PB12 of `../rules/versions-together-examples.md` state values, and pipeline and oracle are compared on them (§17.3). `returns` has no disputes, so no generated stream of this section has both. A world whose settings give disputes and returns has both; of its images the checker names V19, V20, V24, V25, VI1, VI2, VI5, VY5, VY7 and VY9 as skipped for such an account (`NC-GYM-CARD-RULES-PAY-194`) |
| — | Returns under storage faults, lost writes, failed calls, exhaustive kills, the engine attacks and kills from outside | **Not attacked**. `sim`, `power`, `errors`, `barriers`, `engine` and `external` run no stream of this version |
| — | A run that changes to this version or from it | Not claimed. The rules refuse it |
| — | Returned payments over a full-size year | **Not attacked**. `returns` is small |

### 25.6 Kills between a credit and its return: `P5-aimed`

At every scale `attack kills` makes one run of explicit plans over the stream of P5 (`NC-GYM-CARD-PROOF-2086`). It has 150 barriers, the first at the start of 1 December 2028. The payment of 28 January is credited by the TICK of 29 January and comes back on 29 March, after three closes. Three lives are killed, in this order:

| Kill | Survivor | What the next life must do |
|---|---|---|
| when the handler returns from the TICK of 29 January 00:00 | 59 | credit the 30,000 again, once, and close cycle 1 with 900 |
| right after the commit of epoch 93 | 93 | go on with the day figures of 58 days and what was missing on three statements, which only the HISTORY slots have |
| when the handler returns from the TICK of 30 March 00:00 | 119 | take the payment back again, form three closed cycles anew and add 1,828 once |

A figure that is lost at the second kill leaves every balance and every statement right until the payment comes back, four weeks later. Sinks and last barrier are compared with the oracle, and slot 9, the statement of 28 April, and slot 23, the payment, with the values of the example (`NC-GYM-CARD-PROOF-2087`); the checks are shown able to fail (`NC-GYM-CARD-PROOF-2088`). Kills over streams of this version are counted on lines of their own (`NC-GYM-CARD-PROOF-2089`).

### 25.7 Mutants and allocations

The mutants of this area are made in `card.edge`, in `card.issuer` and in settlement (`NC-GYM-CARD-PROOF-2090`). "P" names a payment-place case; where several fail, the first is named. A mutant that keeps a figure in its own memory passes every case that runs without a stop, and must be seen to do so (`NC-GYM-CARD-PROOF-2091`):

| Mutant | Caught by |
|---|---|
| A return on the 61st day is accepted | P7 |
| A return on the 60th day is refused | P5 |
| The 60 days count from the time stamp of the payment | P6 |
| A return that is too late leaves no mark | P7 |
| A return only raises the balance | P1 |
| A return lifts the days from the return on | P2 |
| A return lifts the days after the credit, not the day itself | P5 |
| The added interest is not in the balance of the later days | P3 |
| The added interest is not missing on the statements cut since | P8 |
| The closed cycles are divided together | P5 |
| Only the cycle of the credit is judged again | P3 |
| A cycle that began charged is judged by its own statement | P3 |
| Only the returned payment is missing on a statement | P51 |
| New purchases bear nothing before the due day | P12 |
| A payment after the due day is missing on the statement too | P5 |
| The interest of a closed cycle is charged again in full | P5 |
| The marks of grace stay as they were | P2 |
| The test of the minimum is never made again | P2 |
| The test is made again in the cycle of the credit alone | P3 |
| A payment after the due day helps the remade test | P19 |
| Exactly the minimum is not enough | P18 |
| A test that was never made is made at the return | P11 |
| The fee of the month before is capped by its own minimum alone | P22 |
| The cap is the last minimum, due or not | P8 |
| A second fee in one cycle | P24 |
| The fee is owed and stands on no slot | P2 |
| The highest number carries the mark | P20 |
| The due test counts payments that came back | P1 |
| What came back leaves the payments of the cycle | P1 |
| Nothing is held | P16 |
| The whole payment is held | P1 |
| An open hold is not owed | P31 |
| Held money is released a day early | P29 |
| Money is still held when its payment has come back | P16 |
| The room is capped at the limit instead | P31 |
| New money is credited before the old is taken back | P8 |
| A used number with another amount is dropped | P35 |
| A used number with the same amount is a copy | P36 |
| A second payment under a number takes the place | P35 |
| A return is matched by its amount alone | P36 |
| A return is matched by its number alone | P36 |
| A return that waits for another payment keeps the place | P41 |
| A payment in the last place is credited | P38 |
| A number behind the last place is a dead letter | P38 |
| The day figure is lifted to 0 before it is kept | P52 |
| The day figure holds what the step itself posted | P53 |
| A payment lowers what is missing only before the due day | P54 |
| The interest added is not in the minimum | P3 |
| The interest added is not on the slot | P3 |
| The interest added stands on the lowest number, whenever it was credited | P55 |
| The interest added stands on the payment credited first | P56 |
| The interest of a second return takes the place of the first | P62 |
| A return lifts the days from the time stamp on | P58 |
| A long first cycle is read beyond the kept days | P57 |
| A late fee counts for the higher amount for five statements | P59 |
| A late fee counts for the higher amount for seven statements | P59 |
| The sum of refused payments has 32 bits | P61 |
| The interest added is kept over the close | P47 |
| A return that waits is forgotten at a restart | P40, stopped and resumed, and `P5-aimed` |
| The kept figures are forgotten at a restart | P40, stopped and resumed, and `P5-aimed` |

The allocation test of §11.4 also runs `returns`, in the partitions `4` and `1,1,1,1` with verification on and off (`NC-GYM-CARD-PROOF-2092`).

### 25.8 Decisions & Alternatives

| Decision | Chosen | Alternatives | Reason |
|---|---|---|---|
| **What a return is compared with** | The same records without the payment, run by one program | A formula for what is added | The formula is what is being tested. The comparison has none and no tolerance. |
| **The late fees in that comparison** | Held as they were charged | Those of the other account | The rules give up fees (`../rules/payments-design.md` §7.3), so the other account's would differ by design and hide a wrong cent. |
| **The aimed run** | Over P5, with three closes between | Over the plain case P3 | P5 reads all four kept statements and the oldest kept day. |
| **`returns` in `matrix`** | In two partitions at `fast` | From the scale `release` on, as for `interest` | A payment has another operator than before, so the chain has to be looked at early. |
| **What `run` says of refused payments** | A line of its own, also when all is 0 | A line where there is one | The absence of a line proves nothing. A 0 does. |

## 26. Rules Version 16: A Second Rate and the Division of Payments

What this document says of a version-15 stream or image holds for one of version 16 as well, with what this section adds. Version 16 is that of `../rules/second-rate-design.md`, and an *offer stream* is one whose manifest gives this version and `offers_per_account = 1`.

### 26.1 Commands

- `--rules-version` with the number 16 makes a stream of this version (`NC-GYM-CARD-PROOF-2121`). A set of a lower version gets the world leaf's defaults for what it lacks (`NC-GYM-CARD-PROOF-2123`). The settings of `../world/world-design.md` §24.1 have flags of their names, with `-` for `_`, which are usage errors at every version but 16, 17, 18, 20 and 21 (`NC-GYM-CARD-PROOF-2122`).
- `run` prints for an offer stream, after the line `interest`, the line `offers <n>, offer interest <cents>, accrued interest charged <cents>` (`NC-GYM-CARD-PROOF-2127`). The amount on the line `interest` is the whole interest of the statements, both of these included. In every other run no text names an offer or one of VA1 to VA7 (`NC-GYM-CARD-PROOF-2128`).
- Version 16 is a version for a whole run. `--apply-rules` with another version is refused over a stream of it, and `--apply-rules` with version 16 over any other (`NC-GYM-CARD-PROOF-2129`). Two versions have two tables of different size, so nothing could be carried over.

**A statement line** of an offer stream speaks of the standard balance where one of version 15 speaks of the balance. In place of `, pay in full by <YYYY-MM-DD> to avoid interest` it has `, pay <x> by <YYYY-MM-DD> to keep purchases free of interest` (`NC-GYM-CARD-PROOF-2124`). Where the statement has an offer, there follows (`NC-GYM-CARD-PROOF-2125`):

- for a promotional offer `, offer promotional <r>%, balance <b>, purchases <p>, paid <q>, sum of daily balances <s>, interest <i>`, then where it applies `, pay in full by <YYYY-MM-DD> to avoid interest on the offer`;
- for deferred interest `, offer deferred, balance <b>, purchases <p>, paid <q>, interest accrued and not charged <x>, accrued interest charged <y>`, then where it applies `, anything left on the last day brings the accrued interest into the next minimum`;
- for both `, last day <YYYY-MM-DD>`, before `PAST_DUE` (`NC-GYM-CARD-PROOF-2126`).

The line of S1 of T1 ends in

```
, rate 36.50%, sum of daily balances 0, interest 0, interest this year 0, pay 11500 by 2028-02-24 to keep purchases free of interest, offer promotional 7.30%, balance 60000, purchases 60000, paid 0, sum of daily balances 0, interest 0, pay in full by 2028-02-24 to avoid interest on the offer, last day 2028-08-01
```

and that of S6 of T21 in

```
, rate 36.50%, sum of daily balances 600000, interest 600, interest this year 600, interest accrues until paid, offer deferred, balance 67500, purchases 0, paid 22500, interest accrued and not charged 16247, accrued interest charged 0, anything left on the last day brings the accrued interest into the next minimum, last day 2028-08-01
```

### 26.2 Streams in the suites

| Name | Stream |
|---|---|
| `offers` | The world leaf's set `offers`, its small world of this version. Well formed; ten months, with offers of both kinds that end, and accounts that pay the least amount that is enough, one cent less, an offer to the cent, and more than the statement (`NC-GYM-CARD-PROOF-2130`) |
| `hostile-offers` | `offers` with every mutation kind that the world leaf has for this version applied once (`NC-GYM-CARD-PROOF-2131`) |
| `hostile-offers-<kind>` | `offers` with one of the five kinds that version 15 does not have, applied three times (`NC-GYM-CARD-PROOF-2132`) |

What `offers` has to hold is required by the world leaf. `hostile-offers` has a floor of its own (`NC-GYM-CARD-PROOF-2133`).

| Suite | `fast` | `release` adds |
|---|---|---|
| `oracle` | `offers`, `hostile-offers`, every barrier (`NC-GYM-CARD-PROOF-2134`); the offer cases, the division cent by cent and the comparisons with version 15 (§26.3) | each `hostile-offers-<kind>`, every barrier (`NC-GYM-CARD-PROOF-2135`) |
| `invariants` | `offers`, `hostile-offers` (`NC-GYM-CARD-PROOF-2136`) | each `hostile-offers-<kind>` |
| `kills` | the stream of T17: the fixed plans and `T17-aimed` (§26.6) | `offers`: 3 seeds with 25 kills each (`NC-GYM-CARD-PROOF-2137`), some of them while interest accrues (`NC-GYM-CARD-PROOF-2138`) |
| `matrix` | — | `offers` in full (`NC-GYM-CARD-PROOF-2139`) |
| `determinism` | — | `offers` (`NC-GYM-CARD-PROOF-2140`) |

`long` adds nothing, and the other suites run no stream of this version. `matrix` and `determinism` are shown able to fail with one cent moved between two balances (`NC-GYM-CARD-PROOF-2141`). In the bytes that is one field, `offer_balance`, one cent up or down: the standard balance is what `posted_balance` has beyond it. No stream of this version has goldens or texts.

### 26.3 Offer cases

The worked examples of `../rules/second-rate-examples.md` are cases of `attack oracle`, at every scale. Those with a line "Run" are one stream each, so the suite has **33 offer streams** and fails when it ran another number (`NC-GYM-CARD-PROOF-2151`). The others are tables, asked of the two programs directly (`NC-GYM-CARD-PROOF-2158`), or statements as text (`NC-GYM-CARD-PROOF-2159`).

- **Pipeline and oracle** must agree on both sinks and, at every barrier, on every slot (`NC-GYM-CARD-PROOF-2152`), and no invariant may be violated (`NC-GYM-CARD-PROOF-2153`).
- **The stated values.** Pipeline (`NC-GYM-CARD-PROOF-2154`) and oracle (`NC-GYM-CARD-PROOF-2155`) are each held by themselves to the values of the example. The check is shown able to fail for each value (`NC-GYM-CARD-PROOF-2156`).
- **Stopped and resumed.** Each stream is also run in two lives, the first of which ends while the offer has a balance (`NC-GYM-CARD-PROOF-2157`). An example whose line "Run" names the CHECKPOINTs after which the process ends is also run in these lives (`NC-GYM-CARD-PROOF-2172`): T27 ends at a barrier of a charged cycle, T28 while interest accrues.
- **The oracle** accepts `R = 16` with both values of `OFFERS` (`NC-GYM-CARD-PROOF-2150`). It is written from the rules leaf alone. It keeps debits, not balances, for the division, and never reads `IN_OFFER` to learn where an approval belongs. An oracle that took either from the table would agree with every error.

**Beside refunds, estimates and a silent issuer.** The examples RO1 to RO8 of `../rules/versions-together-examples.md` are run like the other cases in which versions meet (§17.3; `NC-GYM-CARD-PROOF-1511`), RO8 once version 17 is there.

**The division cent by cent** (`NC-GYM-CARD-PROOF-2160`). A cent on the wrong balance changes no total, so no comparison of sums finds it. The check reads the ingress and the statements:

1. Each posted part, late fee and interest is a list of cents with a day and a balance; the balance of a part follows from its request, or without a confirmed approval from its first clearing.
2. Each payment places its cents one at a time: while the payments of the cycle are below the minimum on a cent of the offer part of the last statement, else on the standard part; above it on the balance with the higher rate, and in the last two cycles of deferred interest on the offer; beyond the statement on the newer debits in the same order.
3. A refund takes off cents of its balance, first those of the last statement as its `new_part` says, and the cents that payments had placed there go on to what is open.
4. What is left on each balance at a cut must *equal* the pair on the two statement slots. One cent moved from one to the other fails (`NC-GYM-CARD-PROOF-2161`).

**This version and version 15.** The suite runs the records of `interest` at version 15, as §25.3 makes them, and at version 16, once with each value of `OFFERS`. With 0 the two tables are equal, with 1 up to the last HISTORY slot, and behind it every slot is zero (`NC-GYM-CARD-PROOF-2162`). The records of T1 show the check able to fail (`NC-GYM-CARD-PROOF-2163`).

### 26.4 Invariants

| Invariants | Need | Evaluated |
|---|---|---|
| VA1, VA3, VA4, VA6 and what one image shows of VA2 and VA7 | one image | at every barrier of any offer stream, clean or not (`NC-GYM-CARD-PROOF-2142`) |
| VA2, VA5 and VA7 in full | an image and the ingress, TICKs included | at every barrier, clean or not, for a run directory; VI5 and VY9 are not evaluated for an account with an offer (`NC-GYM-CARD-PROOF-2143`) |
| VI6, and that `IN_OFFER` never changes | two images | wherever V18 is (`NC-GYM-CARD-PROOF-2144`) |

V2, V3, V8, V13, V18, V19, VP2, VP8, VI2 and VY7 have another form (`NC-GYM-CARD-PROOF-2145`). What cannot be judged is named as skipped (`NC-GYM-CARD-PROOF-2146`), and so is an account whose offer has run beside a dispute or a payment that came back (`NC-GYM-CARD-PROOF-2175`). A report names the slot and a field (`NC-GYM-CARD-PROOF-2147`).

VA5 is a second program for the division and for both sums, not a second call of the first one (`NC-GYM-CARD-PROOF-2148`).

In each image below the named fields are other ones than the example has, by the amount given, and every other byte is right. The checker must report the invariant of the row and nothing else (`NC-GYM-CARD-PROOF-2149`). A day is the barrier at its 00:00:

| Image | Judged with | Planted | Reported |
|---|---|---|---|
| T1, 2 Mar | — | slot 187 `offer_paid` +1, slot 187 `offer_balance` −1, slot 183 `offer_balance` −1 | VA1 |
| T1, 2 Mar | — | slot 187 `offer_paid` −1, slot 187 `offer_balance` +1, slot 183 `offer_balance` +1 | VA1 |
| T1, 26 Feb | — | slot 183 `offer_balance` −1 | VA1 |
| T23, 2 Jul | — | slot 215 `offer_paid` −1, slot 215 `offer_balance` +1, slot 207 `offer_balance` +1 | VA1 |
| T9, 2 Mar | its ingress | slot 187 `offer_paid` +1, slot 187 `offer_balance` −1, slot 183 `offer_balance` −1 | VA5 |
| T9, 2 Mar | — | the same | none |
| T15, 2 Mar | — | slot 11 `flags` +16 | VA2 |
| T15, 2 Mar | — | slot 12 `flags` −16 | VA2 |
| T15, 2 Mar | — | slot 19 `flags` −16 | VA2 |
| T3, 2 Mar | — | slot 187 `offer_balance` +1, slot 183 `offer_balance` +1 | VA3 |
| T5, 26 Feb | — | slot 3 `grace` −2 | VA4 |
| T5, 26 Feb | — | slot 183 `grace` −2 | VA4 |
| T1, 26 Feb | its ingress | slot 183 `offer_interest_sum` +1 | VA5 |
| T1, 26 Feb | — | the same | none |
| T28, 20 Jan | its ingress | slot 177 `accrued_sum` −20,000 | VA5 |
| T28, 20 Jan | — | the same | none |
| T21, 2 Apr | — | slot 217 `accrued_sum` −3,000,000 | VA6 |
| T1, 26 Feb | — | slot 183 `end_day` +1 | VA7 |
| T1, 26 Feb | — | slot 183 `accrued_sum` +1 | VA7 |
| T29, 2 Feb | — | slot 183 `least_amount` +1 | VA7 |
| T17, 2 Aug | — | slot 213 `grace` +1 | VA7 |
| T1, 2 Mar | — | slot 7 `minimum_due` +1 | V19 |

The first four rows and the row of T9 move one cent and change no total. V2, V3 and V19 hold in all of them. Rows that report nothing show what one image cannot tell. The checker is also run on the wrong programs of `../rules/second-rate-design.md` §10 and expected to miss them (`NC-GYM-CARD-PROOF-2171`).

### 26.5 Claims

| Id | Claim | Attacks |
|---|---|---|
| R12, in part | An account with an offer owes two balances, and every payment is divided between them by `../rules/second-rate-design.md` §6.3, to the cent, in every cycle of a run; in a well-formed stream that is the order of 12 CFR 1026.53 (§14.1 there has the cases of missing TICKs in which it is not). Each balance bears the exact interest of its own days, grace is kept or lost for each by itself, and deferred interest is charged in full when one cent is left on the last day and not at all when none is. This holds also when payments come out of turn, when purchases post in parts, when TICKs are missing, and when the run was killed on any day of the offer | the offer cases of §26.3, stopped and resumed as well; the division cent by cent; `offers` and `hostile-offers`; VA1 to VA7; `T17-aimed` and, from the scale `release` on, seeded kills over `offers` |

A text may say that a run exercises the order of payments among rates only where `NC-GYM-CARD-RULES-OFFER-006` allows it: `offers` does, and a stream without offers does not.

Not attacked, or known to be false:

| Id | Claim | Why not |
|---|---|---|
| — | Protected balances, and an increase of a rate by notice (12 CFR 1026.55(b)(3) and (c)) | **Not exercised**. No rate changes by notice, and none may in an account's first year (`NC-GYM-CARD-RULES-OFFER-007`) |
| — | The two billing cycles of 1026.53(b)(1)(i) are met in every stream | **False** where TICKs are missing: `../rules/second-rate-design.md` §14.1 has the cases |
| — | One image shows every cent that lies on the wrong balance | **False** beyond the statement: where a surplus went is known from the ingress alone |
| — | What an account with an offer owes after a dispute or a payment that comes back | **No rule says it** (`../rules/second-rate-design.md` §12). No generated stream has such an account |
| — | The division where a refund has taken goods of an offer back | **In part**: the examples RO1 to RO6. `offers` has no refund |
| — | Offers that are redrawn, extended or cancelled; a second offer | Not claimed. An account has one |
| — | An offer under storage faults, lost writes, failed calls, exhaustive kills, the engine attacks and kills from outside | **Not attacked**. `sim`, `power`, `errors`, `barriers`, `engine` and `external` run no stream of this version |
| — | A run that changes to this version or from it | Not claimed. The rules refuse it |
| — | An offer over a full-size year | **Not attacked**. `offers` is small |

### 26.6 Kills while interest accrues: `T17-aimed`

At every scale `attack kills` makes one run of explicit plans over the stream of T17 (`NC-GYM-CARD-PROOF-2164`). It has 215 barriers, the first at the start of 1 January. Interest accrues from 10 January to 1 August and is on no bill until then. Three lives are killed, in this order:

| Kill | Survivor | What the next life must do |
|---|---|---|
| when the handler returns from the TICK of 21 February 00:00 | 51 | credit and divide 20,000 again, once: `offer_balance` goes from 120,000 to 100,000 |
| right after the commit of epoch 100 | 100 | go on from `offer_balance` 80,000 and `accrued_sum` 9,420,000, which only the slot has |
| when the handler returns from the TICK of 2 August 00:00 | 214 | close the last day again, find one cent left, and charge 13,940 once |

A sum that is lost at the second kill leaves every balance and every statement right for four months more. Sinks and last barrier are compared with the oracle, and slots 12 and 222, the statement of 1 August and its offer part, with the values of the example (`NC-GYM-CARD-PROOF-2165`); the checks are shown able to fail (`NC-GYM-CARD-PROOF-2166`). Kills over streams of this version are counted on lines of their own (`NC-GYM-CARD-PROOF-2167`).

### 26.7 Mutants and allocations

The mutants of the second rate are made in `card.edge`, in `card.issuer`, in settlement and in the report (`NC-GYM-CARD-PROOF-2168`). "T" names an offer case; where several fail, the first is named:

| Mutant | Caught by |
|---|---|
| A purchase belongs by the day it is posted | T11 |
| A purchase belongs by the day of its clearing | T11 |
| The least amount is asked of the clearing | T15 |
| A purchase of exactly the least amount does not belong | T10 |
| The window ends before its last day | T15 |
| The window begins when the offer is received | T11 |
| A purchase without an approval never belongs | T11 |
| A declined request decides like an approved one | T38 |
| The amount of a declined request decides | T38 |
| Every part of a purchase is judged anew | T15 |
| A part posted after the window is standard | T15 |
| The minimum goes to the dearer balance | T2 |
| The whole payment goes to the dearer balance | T2 |
| What is above the minimum goes to the offer first | T1 |
| Deferred interest has no turn | T21 |
| The turn is the last cycle alone | T21 |
| The turn is the last three cycles | T22 |
| A promotional rate has the turn too | T24 |
| Every payment is divided by itself | T1 |
| A payment is divided in proportion | T5 |
| What is over goes to the offer first | T9 |
| A credit goes to the offer first | T35 |
| A credit goes to the standard debits first in the last two cycles | T36 |
| A debit of the offer is not lowered by what is over | T10 |
| One cent lies on the standard balance while a day is added | T1 |
| The offer is charged at the standard rate | T1 |
| Both sums are divided at once | T3 |
| The offer balance bears the standard rate as well | T2 |
| Accrued interest is charged though nothing is left | T18 |
| One cent left is forgiven | T17 |
| The accrued interest is charged on what is left | T17 |
| The accrued interest is charged at the end of every cycle | T17 |
| Nothing accrues on the last day | T17 |
| Nothing accrues while grace is kept | T17 |
| The accrued interest is left out of the minimum | T17 |
| The offer's interest is left out of the minimum | T12 |
| The offer's interest is charged in grace | T1 |
| Grace on the standard balance needs the whole statement | T1 |
| Grace on the offer goes with the standard balance | T1 |
| The offer's unpaid part costs nothing for the days before | T1 |
| The offer's unpaid part counts at the standard rate | T1 |
| Grace on the offer comes back with the next statement | T8 |
| Purchases of the offer cost from the day of the step | T26 |
| Each balance has its own floor | T25 |
| The offer ends a cycle early | T1 |
| The offer ends its cycles after its first day | T1 |
| The window is one cycle longer | T1 |
| The offer is taken in on the day of the TICK | T1 |
| An offer at the standard rate runs | T31 |
| A second offer replaces the first | T31 |
| An offer waits for its account | T31 |
| Five further cycles are accepted | T32 |
| A deferred offer may name a rate | T32 |
| What the step of the end posted costs from its first day | T26 |
| The statement of the end still shows the offer | T17 |
| The first statement of an offer is that of its first day | T1 |
| The accrued sum is kept beside the table | `T17-aimed` of the suite `kills`. T17 without a stop is run on it as well and is expected to pass (`NC-GYM-CARD-PROOF-2169`) |
| The offer's grace is kept beside the table | T27, stopped (`NC-GYM-CARD-PROOF-2172`). T27 without a stop is run on it as well and is expected to pass (`NC-GYM-CARD-PROOF-2173`) |
| The text names the whole statement as the interest-free amount | T33, by the line of the statement (`NC-GYM-CARD-PROOF-2159`). The invariant checker misses it |
| The text warns on the last statement alone | T33, by the line of the statement (`NC-GYM-CARD-PROOF-2159`). The invariant checker misses it |
| The text leaves the offer out of the year's total | T33, by the line of the statement (`NC-GYM-CARD-PROOF-2159`). The invariant checker misses it |
| The text gives the last notice though nothing is left | T33, by the line of the statement (`NC-GYM-CARD-PROOF-2159`). The invariant checker misses it |
| The text counts the interest of a year by the day of the cut | T33, by the line of the statement (`NC-GYM-CARD-PROOF-2159`). The invariant checker misses it |
| Byte 73 of an offer is not checked | T32 |
| The OFFER slot of another account is accepted | T32 |
| A window of 13 cycles is accepted | T32 |

The allocation test of §11.4 also runs `offers`, in the partitions `4` and `1,1,1,1` with verification on and off (`NC-GYM-CARD-PROOF-2170`).

### 26.8 Decisions & Alternatives

| Decision | Chosen | Alternatives | Reason |
|---|---|---|---|
| **How the division is checked** | Cent by cent on a list of debits | The formula of the rules, written again | Two programs with one formula share its mistakes. A cent that is placed by itself follows the words of the regulation. |
| **The aimed run** | Over T17, with one cent left | Over a promotional offer | A lost sum of a promotional rate shows on the next statement. An accrued one shows months later or never. |
| **The marks of grace** | T27, stopped where its line "Run" says | A second aimed run of `kills` | A deferred-interest offer has no such mark, so `T17-aimed` does not show its loss. T27 has one, and names a barrier at which only the slot has it. |
| **`offers` in `matrix`** | From the scale `release` on | At `fast` as well | No operator is added. |
| **The amount on the line `interest`** | All interest | That of the standard balance | The line says what the accounts were charged. The line `offers` says how much of it comes from offers. |

## 27. Stand-In Completed (Rules Version 17)

A *version-17 stream* is one whose manifest gives rules version 17, with the rules of `../rules/stand-in-complete-design.md`. What this document says of a version-13 stream or image holds for it as well, except as this section says and as the lines of `proof-specs.md` that end at 16 say.

### 27.1 Commands

- `--rules-version 17` makes such a stream (`NC-GYM-CARD-PROOF-2191`), and a set of a lower version gets the world leaf's defaults for what it lacks (`NC-GYM-CARD-PROOF-2233`). The eight settings of `../world/world-design.md` §25.1 are flags that need it (`NC-GYM-CARD-PROOF-2192`).
- `run` prints `STANDIN_CONFIRMED` on the line `responses` directly after `DECLINED_CONTROL` (`NC-GYM-CARD-PROOF-2193`), as `report decisions` does by name (`NC-GYM-CARD-PROOF-2194`), and one more line after `credentials` (`NC-GYM-CARD-PROOF-2195`):

```
blocks     <count> open, <count> ended with a difference, <count> approvals marked, <count> of them reported since
```

- The first number after "ended" is `WORLD.standin_breaks`. It is not zero in an ordinary year, and `run` exits 0 with it: a break is no failure of the run (`NC-GYM-CARD-PROOF-2196`).
- An image or a report of a lower version names none of this (`NC-GYM-CARD-PROOF-2197`).
- `--apply-rules 17` over any other stream, and another value over a version-17 stream, end with `CARD-E-VERSION` (`NC-GYM-CARD-PROOF-2198`).

### 27.2 Streams

| Name | Stream |
|---|---|
| `standin-days` | The world leaf's set `standin-days`. Well formed; four months, silences of up to five days (`NC-GYM-CARD-PROOF-2199`) |
| `standin-answers` | `standin-days` with a CHECKPOINT directly before and directly after each `LATE_ANSWER`, stamped like the record before it, all CHECKPOINTs numbered anew; kind `edited` (`NC-GYM-CARD-PROOF-2200`) |
| `hostile-standin-days` | `standin-days` with the mutation kinds 1 to 64 and 164 to 173 once each, under mutation seed 1 (`NC-GYM-CARD-PROOF-2202`). The kinds 65 to 135 are left out: most of them need a part, a reversal, a refund, a forgery, a number or an estimate, and this set has none |
| `hostile-standin-days-<kind>` | `standin-days` with one of the kinds 164 to 173 three times (`NC-GYM-CARD-PROOF-2203`) |

`standin-answers` exists because a well-formed stream never has a barrier between the two answers (`../rules/stand-in-complete-design.md` §14). It must hold barriers with a log entry 6 whose late answer is still to come and then becomes 12, and barriers with an entry 12 (`NC-GYM-CARD-PROOF-2201`).

| Suite | At every scale | From `release` on |
|---|---|---|
| `oracle` | `standin-days`, `standin-answers`, `hostile-standin-days`, every barrier (`NC-GYM-CARD-PROOF-2204`); the cases of §27.3 | each `hostile-standin-days-<kind>` |
| `invariants` | the same three (`NC-GYM-CARD-PROOF-2205`) | each `hostile-standin-days-<kind>` |
| `kills` | the aimed plans of §27.3 | `standin-answers` and `standin-days`: 3 seeds with 25 kills each (`NC-GYM-CARD-PROOF-2206`) |
| `matrix` | `standin-days`, 25 cells (`NC-GYM-CARD-PROOF-2208`) | in full |
| `determinism` | — | `standin-days` (`NC-GYM-CARD-PROOF-2209`) |

**The kills must hit what they are for.** The suite counts the lives that were resumed from an image with an entry 6 whose late answer came afterwards and was taken, with an entry 12, and with a block on day 2 or later. When one of the three counts is 0 it fails (`NC-GYM-CARD-PROOF-2207`). It prints its counts of version 17 on lines of their own (`NC-GYM-CARD-PROOF-2232`).

### 27.3 The cases

The examples S73 to S127 of `../rules/stand-in-complete-examples.md` are *day cases*, run like the stand-in cases of §9.8 (`NC-GYM-CARD-PROOF-2210`). S119, S120 and S121 are about parameters, bytes and a manifest and belong to unit tests (`NC-GYM-CARD-PROOF-2211`). The other **52** are one stream each, S118 at rules version 6 and all others at version 17, and the suite fails when it ran another number (`NC-GYM-CARD-PROOF-2212`). Pipeline and oracle agree on sinks and slots at every barrier, no invariant is violated, and each of the two is held by itself to every value that the example states (`NC-GYM-CARD-PROOF-2213`). Each stated value raised by one must be noticed (`NC-GYM-CARD-PROOF-2214`).

**The older examples at version 17.** The 68 examples of `../rules/stand-in-examples.md` that play a stream at version 6 run at version 17 too, against the values printed there with the changes of the two tables at the end of `stand-in-complete-examples.md` (`NC-GYM-CARD-PROOF-2215`). Each request there reads the chip, since version 10 takes no request that says nothing of the card.

**Versions 15, 16 and 17.** Without a late request, a late answer and a report the two versions give one table and the same sinks, byte for byte but for the run tag. The suite makes `limits` at version 15, without silences and slow answers and with the parts, refunds, forgeries, numbers, estimates and payouts of the defaults, and runs its records at both (`NC-GYM-CARD-PROOF-2216`), and the check is shown able to fail with the records of S73 (`NC-GYM-CARD-PROOF-2217`).

**Aimed kills**, at every scale, each right after the commit of the CHECKPOINT that the example lists (`NC-GYM-CARD-PROOF-2218`):

| Case | What the next life must do |
|---|---|
| S86, between the network's answer and the issuer's | find the entry 6, reserve the credit once, and refuse the next request for it |
| S87, between a late answer that came first and its request | answer as if the first record had never been |
| S88, after the late yes | drop the repeat, and refuse one cent more than what is left |
| S102, at midnight on the third day of a block | judge by the limits of day 3, and find the block's first request when it ends |

The image the second life began with must hold the entry, or the day, that the row names, or the kill has shown nothing (`NC-GYM-CARD-PROOF-2219`).

### 27.4 Invariants

`proof::check` evaluates VS1, VS5 and VS7 to VS15 and the version 17 forms of the older ones (`NC-GYM-CARD-PROOF-2220`), and names what it skipped (`NC-GYM-CARD-PROOF-2221`). It judges the flags of a well-formed stream by `STANDIN-169` (`NC-GYM-CARD-PROOF-2222`). Below version 17 it names none of VS7 to VS15 (`NC-GYM-CARD-PROOF-2223`).

The checker must report exactly this for an image in which one field is another one than the example states (`NC-GYM-CARD-PROOF-2224`). The image is that of S86, S88 or S102 at its CHECKPOINT, or that of S103 behind the TICK of 2 January 00:00:

| Image | Field | Right | Planted | Judged with ingress and egress | Reported | The wrong rule behind it |
|---|---|---|---|---|---|---|
| S102 | byte 38 of AUTH slot 1 | day 3, 3 | day 1, 3 | no | VS7 | the day is lost |
| S102 | the same | day 3, 3 | day 3, 2 | no | VS7 | an approval raises the sum and not the number |
| S102 | the same | day 3, 3 | day 4, 3 | yes | VS9 | a step moves the block by two days |
| S102 | the same | day 3, 3 | day 3 marked, 3 | yes | VS9 | something else than an answer in time marks |
| S102 | `standin_sum` | 60,000 | 59,999 | yes | VS9 | an amount is not the request's |
| S102 | `block_first` of LEDGER slot 3 | 1 | 0 | yes | VS8 and VS10 | the first request is not noted |
| S102 | the same | 1 | 2 | no | VS10 | the block begins one request late |
| S102 | `standin_breaks` | 0 | 1 | yes | VS11 | a break is counted before the block ends |
| S102 | byte 30 of LEDGER slot 3 | 0 | 1 | no | V13 | |
| S102 | byte 36 of the WORLD slot | 0 | 1 | no | V13 | |
| S88 | `decision_log` of AUTH slot 1 | 12 | 6 | yes | VS12 | a late yes reserves and is not remembered |
| S88 | `holds_window` of AUTH slot 1 | 20,000 | 0 | yes | VS12 | a late yes reserves nothing |
| S88 | the same | 20,000 | 50,001 | no | VS13 | the credit left is not looked at |
| S88 | `status` of AUTH slot 1 | 1 | 0 | no | VS14 | a late yes needs no open account |
| S86 | `decision_log` of AUTH slot 1 | 6 | 12 | yes | VS12 and VS15 | an approval by the network is logged as known |
| S103 | `flags` of APPROVAL slot 27 | 32 | 0 | no | VS10 | a missing report is not marked |
| S103 | `flags` of APPROVAL slot 29 | 0 | 32 | no | VS10 | an approval by the issuer is marked |
| S103 | `standin_breaks` | 1 | 2 | yes | VS11 | a break for each side |

One planting passes, and the comparison with the oracle alone finds it (`NC-GYM-CARD-PROOF-2225`): in S103 the mark on APPROVAL slot 7, whose report came in time.

### 27.5 Mutants

`mutants.txt` holds each of these, with the case that must fail (`NC-GYM-CARD-PROOF-2226`):

| Mutant | Caught by |
|---|---|
| A late yes counts after a refusal | S78 |
| A late no takes the network's approval away | S75 |
| A second late yes reserves twice | S80 |
| A late yes reserves nothing | S73. The invariant checker sees it too: VS12 at a barrier inside the window, `INV-023` after the step |
| A late yes reserves the amount and leaves the entry 6 | S80 |
| A late answer of another issuer counts | S83 |
| A late answer is taken on an account that is not open | S81 |
| A late answer does not look at the request limit | S112 |
| A late answer is counted for the request limit | S112 |
| A late yes for exactly what is left is refused | S80 |
| The credit left is read without its sign for a late answer | S122 |
| The sixteenth log entry is out of a late answer's reach | S123 |
| The place in the log is taken modulo 16 for a late answer | S123 |
| `answer_ms` of a late answer is read | S124 |
| A late answer stamped before the last step is passed over | S125 |
| A late yes for more than the request is refused | S126 |
| A late yes above `STANDIN_MAX_AMOUNT` is refused | S126 |
| `card.issuer` compares with `open_to_buy` alone | S88 |
| The hold of a late yes waits for the report | S73 |
| The late answer marks the block | S73 |
| The limits of day 1 hold on every day | S89 |
| An answer in time ends the count at once | S91 |
| An answer in time marks nothing | S92 |
| A repeat in time marks | S94 |
| The mark is lost at a refusal by the issuer | S94 |
| A block ends after three days | S89 |
| A block does not end after day 4 | S89 |
| A step over two days moves the block by one | S98 |
| The first request of a block is taken from each window anew | S89 |
| The comparison leaves out an approval that the same step changed | S113 |
| The mark takes the place of `NO_APPROVAL` | S109 |
| The comparison looks at the number alone | S106 |
| A break is counted for each approval | S89 |
| A cleared approval counts as reported | S109 |
| A late yes is no part of the comparison | S105 |
| A clearing overwrites the mark | S104 |
| A report takes the mark back | S104 |
| The amount of a report is not compared | S110 |
| `card.limit` writes its scratch byte for an `AUTH_DECIDE` leg alone | S73 |
| `card.network` forgets the day of a block in each process | the aimed kill over S102. S102 without a stop passes on it (`NC-GYM-CARD-PROOF-2227`) |
| `card.issuer` remembers a late yes in its own memory | the aimed kill over S88. S88 without a stop passes on it (`NC-GYM-CARD-PROOF-2227`) |

### 27.6 Claims

Attacked: two parties answer one request inside one window, in either order and with a kill between them, and the network's answer stands; the limits of the network hold over a block of four days and a stop; a difference between the two books is counted at the end of a block, once.

| Claim | State |
|---|---|
| A break means that a report is lost | **False**. A report that comes after the end of the block makes one too (`../rules/stand-in-complete-design.md` §10) |
| A lost report and one that is on its way can be told apart at a barrier | **False** |
| The invariants notice every wrong late answer | **False**. A program that refuses a late yes for exactly what is left passes them all (S80, §27.5): no record says which late answers are a yes |
| A late answer that arrives after the next settlement step is right to have no effect | Not claimed of any payment system. It follows from the hourly step |
| A year generated by the world leaf attacks two answers with a stop between them | **False**. `standin-answers` and the aimed kills do |
| A year that changes into version 17 | Not claimed: a program refuses it. `../rules/stand-in-complete-design.md` §16 says at which barrier it could |
| The comparison at the end of a block is right for approvals that were cleared in parts, taken back or refunded, and for blocks between requests with numbers | **Not attacked**. No case and no fixture of this section has one, and the run of `limits` at version 17, which has them, has no block |
| `card.network` writes nothing for a `LATE_ANSWER` beside `op_scratch[1]`, and `card.issuer` nothing in bytes `56..64` | **Not attacked** by single steps: the records of §22.3 are those of version 12 |
| The limits, their four days and the messages agree with the rules of a card network | Not claimed. They are house rules (§18 and §19 there) |

The oracle takes the six new parameters (`NC-GYM-CARD-PROOF-2228`), which `compare` reads from the manifest (`NC-GYM-CARD-PROOF-2229`), refuses what the rules do not accept (`NC-GYM-CARD-PROOF-2230`), and below version 17 depends on none of them (`NC-GYM-CARD-PROOF-2231`).

## 28. Rules Version 18

What this document says of a version-17 stream or image holds for one of version 18 as well, with the same exceptions and with what this section adds. A *version-18 stream* is one whose manifest gives rules version 18 (`../rules/account-openings-design.md`).

### 28.1 Commands

- `--rules-version 18` makes a stream of version 18 (`NC-GYM-CARD-PROOF-2251`). A set of a lower version gets the world leaf's defaults for what it lacks (`NC-GYM-CARD-PROOF-2253`). The two settings of `../world/world-design.md` §26.1 have the flags `--opening-permille` and `--opening-edge-permille`, which are usage errors at every version but 18, 20 and 21 (`NC-GYM-CARD-PROOF-2252`). The set `year` needs `--approvals-per-account 1024` beside it, as at version 7 (`NC-GYM-CARD-PROOF-1454`).
- `run` prints what it prints at version 17. No text names an opening day or a stated day but those of `compare`, `check` and the invariant checker. Below version 18 none names one of VO1 to VO7 (`NC-GYM-CARD-PROOF-2254`).
- Version 18 is a version for a whole run. `--apply-rules` with another version is refused over a version-18 stream, and 18 over any other (`NC-GYM-CARD-PROOF-2255`).

### 28.2 Streams in the suites

| Name | Stream |
|---|---|
| `openings` | The world leaf's set `openings`, its small world of rules version 18. Well formed; 70 days and 48 accounts, most of which open during the range, many on a hard day (`NC-GYM-CARD-PROOF-2256`) |
| `hostile-openings` | `openings` with every mutation kind of version 18 (`mutation_kinds(18)`) applied once (`NC-GYM-CARD-PROOF-2257`) |
| `hostile-openings-<kind>` | `openings` with one of the four kinds that version 17 does not have, applied three times (`NC-GYM-CARD-PROOF-2258`) |

What `openings` has to hold is required by the world leaf. `hostile-openings-opening_ticks_damaged` has a floor of its own (`NC-GYM-CARD-PROOF-2259`), because in no well-formed stream does the step that finds an account close a cycle of it.

| Suite | `fast` | `release` adds |
|---|---|---|
| `oracle` | `openings`, `hostile-openings`, every barrier (`NC-GYM-CARD-PROOF-2260`); the openings cases and the comparison of versions 17 and 18 (§28.3) | each `hostile-openings-<kind>`, every barrier (`NC-GYM-CARD-PROOF-2261`) |
| `invariants` | `openings`, `hostile-openings` (`NC-GYM-CARD-PROOF-2262`) | each `hostile-openings-<kind>` |
| `kills` | the stream of the openings case R5: the fixed plans and `R5-aimed` (§28.6) | `openings`: 3 seeds with 25 kills each (`NC-GYM-CARD-PROOF-2263`) |
| `matrix` | — | `openings` in full (`NC-GYM-CARD-PROOF-2264`) |
| `determinism` | — | `openings` (`NC-GYM-CARD-PROOF-2265`) |

`long` adds nothing, and the other suites run no version-18 stream. No version-18 stream has goldens or texts.

### 28.3 Openings cases

The worked examples of `../rules/account-openings-examples.md` are cases of `attack oracle`, at every scale. X1 is a table of run parameters and is asked of the two programs directly (`NC-GYM-CARD-PROOF-2266`). X2 is a run that every program refuses, and its refusal is asked of the command (`NC-GYM-CARD-PROOF-2267`). The others are one stream each, so the suite has **44 openings streams** and fails when it ran another number (`NC-GYM-CARD-PROOF-2268`). F1, F3, F5 and C15 run at rules version 17 and P3 at version 5, all others at version 18.

- **Streams.** The attack writes each stream itself, as for the parts cases of §17.3, with the default settings of the world leaf for openings. A stretch without TICKs has neither TICK nor CHECKPOINT.
- **Pipeline and oracle** must agree on both sinks and, at every barrier, on every slot, and no invariant may be violated (`NC-GYM-CARD-PROOF-2269`).
- **The stated values.** Pipeline and oracle are each held by themselves to the values of the example, at the barriers that §9.4 gives (`NC-GYM-CARD-PROOF-2270`). The check is shown able to fail for each value (`NC-GYM-CARD-PROOF-2271`).
- **Stopped and resumed.** R5 and R6 are also run in two lives, with the stop at the CHECKPOINT that the example names (`NC-GYM-CARD-PROOF-2272`), and P3 also with version 4 up to its eighth epoch (`NC-GYM-CARD-PROOF-2273`).
- **The oracle** accepts `R = 18` with the bounds of version 17 (`NC-GYM-CARD-PROOF-2274`). It is written from the rules leaf alone, as for every version.

**Interest, estimates, returns, payouts, offers and disputes.** The examples OA1 to OA6 of `../rules/versions-together-examples.md` are cases of `attack oracle` as well, run and judged as openings cases and counted apart from the 44 (`NC-GYM-CARD-PROOF-2296`). No example of `account-openings-examples.md` has a rate above 0.

**The fault of the earlier versions is a case.** F1, F3 and F5 state what version 17 does when TICKs are missing around an opening: a statement for a day before it, with a late fee where nobody pays. The suite requires these values of a version 17 run. A program that closes no such cycle at version 17 fails them, because streams of version 17 keep their results.

**Versions 17 and 18.** On a stream whose accounts all open before a first TICK at `START_NS`, the two versions give one table but for the opening day and the stated day (`NC-GYM-CARD-RULES-OPEN-015`). The suite runs the records of `parts` at both and requires `opening_day` 1 in every LEDGER slot at version 18 (`NC-GYM-CARD-PROOF-2275`). The records of F1 show the check able to fail (`NC-GYM-CARD-PROOF-2276`).

### 28.4 Invariants

| Invariants | Need | Evaluated |
|---|---|---|
| VO1, VO2, VO6 | one image | at every barrier of any version-18 stream, clean or not (`NC-GYM-CARD-PROOF-2277`) |
| VO3 | one image, and the ingress to know that the barrier is clean | where V14 to V16 are (`NC-GYM-CARD-PROOF-2278`) |
| VO4 | two images | wherever V18 is (`NC-GYM-CARD-PROOF-2279`) |
| VO5, VO7 | an image and the ingress | at every barrier, clean or not, for a run directory (`NC-GYM-CARD-PROOF-2280`) |

The invariants of version 17 hold in the form they have there, but V13 leaves out the bytes 30 and 31 of LEDGER and 46 and 47 of AUTH (`NC-GYM-CARD-PROOF-2281`). What cannot be judged is named as skipped (`NC-GYM-CARD-PROOF-2282`). For VO1 to VO5 a report names the LEDGER slot, and `opening_day` as the field, or `cycles_closed` for VO2 (`NC-GYM-CARD-PROOF-2283`); for VO6 and VO7 the AUTH slot and `stated_day` (`NC-GYM-CARD-PROOF-2295`). Below version 18 the checker names none of the seven, and the bytes 30 and 31 of a LEDGER slot and 46 and 47 of an AUTH slot are reserved bytes, for `check` (`NC-GYM-CARD-PROOF-2284`) and for `compare` (`NC-GYM-CARD-PROOF-2285`).

In each image below one field is another one than the example states, and every other byte is right. The checker must report the invariant of the row and nothing else (`NC-GYM-CARD-PROOF-2286`):

| Image | Judged with | Field | Right | Planted | Reported | The wrong rule behind it |
|---|---|---|---|---|---|---|
| C5, epoch 12 | — | slot 3, `opening_day` | 12 | 14 | VO1 | an account opens on a day after the window |
| C5, epoch 12 | — | slot 4, `opening_day` | 0 | 5 | VO1 | an account that is not open has an opening day |
| C4, epoch 12 | — | slot 3, `opening_day` | 10 | 11 | VO2 | a cycle closes on the opening day |
| C1, epoch 12 | clean barrier | slot 3, `opening_day` | 11 | 0 | VO3 | a step does not find an open account |
| C5, epoch 13 | epoch 12 | slot 3, `opening_day` | 12 | 11 | VO4 | the opening day changes |
| C5, epoch 13 | its ingress | slot 3, `opening_day` | 12 | 11 | VO5 | the opening day is another day than the message and the window give |
| C5, epoch 13 | — | slot 1, `stated_day` | 12 | 0 | VO6 | an opening does not keep its day |
| C5, epoch 13 | — | slot 2, `stated_day` | 0 | 5 | VO6 | an account that is not open has a stated day |
| C5, epoch 13 | its ingress | slot 1, `stated_day` | 12 | 11 | VO7 | the stated day is another one than that of the message |
| C5, epoch 13 | — | slot 3, reserved byte 60 | 0 | 1 | V13 | a field that no rule defines |
| F1, epoch 10 | — | slot 3, reserved bytes 30 and 31 | 0 | 12 | V13 | version 17 stores an opening day |
| F1, epoch 13 | — | slot 1, reserved bytes 46 and 47 | 0 | 12 | V13 | version 17 keeps the day of the message |

Some wrong programs satisfy every invariant. The table in `../rules/account-openings-design.md` §11 names some, and the checker is run on these and expected to miss them (`NC-GYM-CARD-PROOF-2287`).

### 28.5 Claims

| Id | Claim | Attacks |
|---|---|---|
| R8, in part | At rules version 18 an account that opens on any day of the run has its first cycle closed on the first of its cycle days after the opening day, once, and no statement, minimum or late fee for a day before. The opening day is the day of the message, held inside the window in which it is read. This holds also when TICKs are missing around the opening, when the opening is repeated, and when the run was killed between the opening and the step that finds it | the openings cases of §28.3, R5 and R6 stopped and resumed as well; `openings` and `hostile-openings`; VO1 to VO7; `R5-aimed` and, from the scale `release` on, seeded kills over `openings` |

Not attacked, or known to be false:

| Id | Claim | Why not |
|---|---|---|
| — | The opening day is the day that the account holder opened the account | **False** where the message states another day than the true one (C18, C19), and where it is read after a midnight TICK that its timestamp lies before (C8, C17) |
| — | Openings under storage faults, lost writes, failed calls, exhaustive kills, the engine attacks and kills from outside | **Not attacked**. `sim`, `power`, `errors`, `barriers`, `engine` and `external` run no version-18 stream, and `matrix` and `determinism` run one from the scale `release` on |
| — | The invariants notice every wrong opening | **False**, shown by the test of §28.4. The comparison with the oracle finds each, and the openings cases state the values |
| — | A run that changes to version 18 | Not claimed. The rules refuse it |
| — | An account that is closed | Not claimed. No rule closes one |
| — | Openings over a full-size year | **Not attacked**. `openings` has 70 days. C12 has a year of one account |

### 28.6 Kills around an opening: `R5-aimed`

At every scale `attack kills` makes one run of explicit plans over the stream of R5 (`NC-GYM-CARD-PROOF-2288`). The account opens on 10 January at 14:00, its cycle day; a CHECKPOINT stands at 14:30 and is epoch 11. Four lives are killed, in this order:

| Kill | Survivor | What the next life must do |
|---|---|---|
| right after the commit of epoch 11 | 11 | find an account that opened before it began |
| when the handler returns from the TICK of 10 January 15:00 | 11 | find it again, with the same day: the first finding was in memory only |
| right after the commit of epoch 12 | 12 | keep the day |
| when the handler returns from the TICK of 11 February 00:00 | 42 | close the first cycle, once |

Sinks and last barrier are compared with the oracle, and slot 3 with the values of the example (`NC-GYM-CARD-PROOF-2289`); the checks are shown able to fail (`NC-GYM-CARD-PROOF-2290`). Kills over version-18 streams are counted on lines of their own (`NC-GYM-CARD-PROOF-2291`).

### 28.7 Mutants and allocations

The mutants of the opening day are made in settlement and those of the day of the message in `card.limit` and, for a repeated opening, in `card.edge` (`NC-GYM-CARD-PROOF-2292`). The names are those of openings cases:

| Mutant | Caught by |
|---|---|
| The step writes the opening day of every open account anew | C1 |
| The day of the message is the opening day, wherever the window lies | C8 |
| The last day of the window is the opening day | C16 |
| The first day of the window is the opening day | F2 |
| A day before the window counts | C17 |
| A day after the window counts | C18 |
| The step closes no cycle of an account that it finds | C14 |
| The step closes one cycle at most of an account that it finds | C20 |
| The step closes the cycles of an account that it finds from the first day of the window on | F2 |
| A window that begins at 00:00 begins on the day before | C17 |
| The first window begins on the first day of the range | C14 |
| A close in the finding step leaves the count of requests | R13 |
| A cycle can close on the opening day | C3 |
| The last day of the window is `S / DAY_NS`, one too late at midnight | C18 |
| Only the step at midnight finds accounts | R1 |
| Only a step that closes a day finds accounts | R1 |
| The account counts as open from its first posting | C5 |
| The close reads 0 as open before the range | F2 |
| An ignored TICK finds accounts | R8 |
| An account is found by the second step after its opening | C6 |
| An account that is not open is found | R7 |
| A repeated opening sets the opening day back to 0 | R3 |
| A repeated opening writes the day of the message anew | R12 |
| The earliest of the repeated openings gives the day of the message | R12 |
| The finding step sets the day of the message back to 0 | C8 |
| The finding step writes the opening day over the day of the message | C8 |
| A message from before the range counts as one of the first day | C14 |
| The day of the message is the one after its timestamp | C8 |
| The day of the message is written with one byte | C12 |
| A repeated opening changes the cycle day | R3 |
| A repeated opening changes the credit limit | R6. The invariant checker misses it |
| The first cycle has a least length | C4 |
| The first cycle never closes in the month of the opening | C1 |
| The first statement asks for no minimum payment | C1 |
| The first statement can cost no late fee | C1 |
| The first statement is written to the slot of its month | C12 |
| The opening clears the purchases of the cycle | R2 |
| The opening clears the payments of the cycle | R2 |
| The opening sets the open-to-buy to the limit instead of adding it | R2. The invariant checker misses it |
| A request declined before the opening is decided again | R1. The invariant checker misses it |
| No request is approved until the account is found | R5. The invariant checker misses it |
| The issuer of a request is not looked at until the account is found | R10. The invariant checker misses it |
| A request may pass the credit limit until the account is found | R2. The invariant checker misses it |
| A repeated opening adds its limit to the open-to-buy | R11. The invariant checker misses it |
| A repeated opening gives the holds of the window back | R11. The invariant checker misses it |
| The opening clears the request limit | R9 |
| The finding step sets the count of requests to 0 | R9 |
| The opening day is written with one byte | C12 |
| The opening day stands at byte 28, over `block_first` | C1 |
| A day before the opening day bears interest | OA1 of `../rules/versions-together-examples.md` |
| Version 17 stores and reads the days | F1 |
| Settlement notes the openings of a window in its own memory and finds the accounts that the note names | `R5-aimed` of the suite `kills`. R5 without a stop is run on it as well and is expected to pass (`NC-GYM-CARD-PROOF-2293`) |

The allocation test of §11.4 also runs `openings`, in the partitions `4` and `1,1,1,1` with verification on and off (`NC-GYM-CARD-PROOF-2294`).

### 28.8 Decisions & Alternatives

| Decision | Chosen | Alternatives | Reason |
|---|---|---|---|
| **Expected values of the openings cases** | Those of `../rules/account-openings-examples.md`, by reference | A table here | A copy would be a second place to correct. |
| **The fault of version 17** | Cases of the suite | Left to the oracle comparison | Pipeline and oracle would agree if both were changed at version 17. |
| **Fixtures** | `openings`, `hostile-openings` and one for each new mutation kind | One for each of the 177 kinds | The other kinds act on version 18 as on the versions before it. |
| **The aimed run** | Over the case with a CHECKPOINT between opening and step | Over a cycle close alone | The field that is still 0 in a committed image is the state that version 18 adds. |

## 30. Rules Version 20: Limits by Entry Method, and Giving Back

What this document says of a version-18 stream or image holds for one of version 20 as well, with what this section adds. A *version-20 stream* is one whose manifest gives rules version 20 (`../rules/entry-limits-design.md`). *Limited*, *ceiling*, *points*, *cost*, *marked* and *amount left* are the words of §1 there.

Three questions are new. Is a claimed request refused by a limit that nothing else would have refused? Do the points survive a kill, and are they paid once? And does a virtual card get back exactly what was not used, once, whatever comes in which order?

### 30.1 Commands

- `--rules-version 20` makes a stream of version 20 (`NC-GYM-CARD-PROOF-2391`), and a set of a lower version gets the world leaf's defaults for what it lacks (`NC-GYM-CARD-PROOF-2393`). The ten parameters of `../world/world-design.md` §28.1 have flags from `--entry-max-swiped` to `--reusable-limit-factor`, which are usage errors at every other version (`NC-GYM-CARD-PROOF-2392`).
- `run` prints `DECLINED_ENTRY` on the line `responses`, between `DECLINED_CONTROL` and `STANDIN_CONFIRMED` (`NC-GYM-CARD-PROOF-2394`), and after the line `blocks` one line `entry` with the sum of `entry_points` and the number of marked approvals (`NC-GYM-CARD-PROOF-2395`). The sum `left` of the line `credentials` can be negative. `report decisions` prints code 11 by its name (`NC-GYM-CARD-PROOF-2396`). Below version 20 no text names any of these or one of the invariants VE1 to VE9 (`NC-GYM-CARD-PROOF-2397`).
- No text says which of the three causes a code 11 has. The table does not hold it (`../rules/entry-limits-design.md` §4).
- A statement line is that of version 18.
- Version 20 is a version for a whole run. `--apply-rules` with another version is refused over a version-20 stream, and 20 over any other (`NC-GYM-CARD-PROOF-2398`).

### 30.2 Streams in the suites

| Name | Stream |
|---|---|
| `limited` | The world leaf's set `limited`, its small world of rules version 20. Well formed; `credentialed` with low limits and thieves (`NC-GYM-CARD-PROOF-2399`) |
| `hostile-limited` | `limited` with the mutation kinds 1 to 64, 95 to 105, 116 to 124, 164 to 173 and 188 to 193 once each (`NC-GYM-CARD-PROOF-2400`). The others need a part, a reversal, a refund or interest, and this set has none |
| `hostile-limited-<kind>` | `limited` with one kind alone: each of the six that version 18 does not have, applied three times, kind 46 applied 150 times, and kind 18 applied 12 times (`NC-GYM-CARD-PROOF-2401`) |

What `limited` has to hold is required by the world leaf (`../world/world-design.md` §28.2).

| Suite | `fast` | `release` adds |
|---|---|---|
| `oracle` | `limited`, `hostile-limited`, every barrier (`NC-GYM-CARD-PROOF-2402`); the entry cases and the comparisons of versions 18 and 20 (§30.3) | each `hostile-limited-<kind>`, every barrier (`NC-GYM-CARD-PROOF-2403`) |
| `invariants` | `limited`, `hostile-limited` (`NC-GYM-CARD-PROOF-2404`) | each `hostile-limited-<kind>` |
| `kills` | the streams of E18 and E33, with the fixed plans and the aimed ones (§30.3) | `limited`: 3 seeds with 25 kills each (`NC-GYM-CARD-PROOF-2405`) |
| `matrix` | `limited`, 25 cells: the note of a failed entry test crosses to other threads (`NC-GYM-CARD-PROOF-2406`) | `limited` in full |
| `determinism` | — | `limited` (`NC-GYM-CARD-PROOF-2407`) |

`long` adds nothing, and the other suites run no version-20 stream. No version-20 stream has goldens or texts.

**The suite counts what it refused.** `attack oracle` counts over its version-20 streams the requests with code 11 that a second oracle in the same state approves when one limit alone is taken away: the ceilings, or the points. When it finds none for either, the suite fails, whatever the comparisons say (`NC-GYM-CARD-PROOF-2408`).

### 30.3 Entry cases

The worked examples of `../rules/entry-limits-examples.md` are cases of `attack oracle`, at every scale. E13 and E35 are tables of pairs and of parameters and are asked of the two programs directly (`NC-GYM-CARD-PROOF-2414`). The others are one stream each, E34 at rules version 12 and all others at 20, so the suite has **44 entry cases** and fails when it ran another number (`NC-GYM-CARD-PROOF-2410`).

**Reversals and parts.** The examples W01 to W11 and M8 of `../rules/versions-together-examples.md` are cases of `attack oracle` as well, run and judged as entry cases and counted apart from the 44 (`NC-GYM-CARD-PROOF-2439`). Version 20 is not built without them: a program that gives a virtual card too much back after a reversal passes all 44, and the card can then be spent twice.

- **Streams.** The attack writes each stream itself, as for the credential cases of §22.3. At a row that says the process is killed and resumed, the life ends there and the next begins from the last image.
- **Pipeline and oracle** must agree on both sinks and, at every barrier, on every slot, and no invariant may be violated (`NC-GYM-CARD-PROOF-2411`).
- **The stated values.** The pipeline and the oracle are each held by themselves to the values of the example (`NC-GYM-CARD-PROOF-2412`). The check is shown able to fail for each value (`NC-GYM-CARD-PROOF-2413`).

**Known tables.** The streams and tables of `gym/card-year/third-model/entry-limits/vectors.json`, made by two further programs, are given to the pipeline and to the oracle (`NC-GYM-CARD-PROOF-2415`). The file is made with the two joined models of `gym/card-year/third-model/joined/`, which hold every rules version of this text up to 21, and its `params` name every parameter.

**Versions 18 and 20.** Two comparisons, each byte for byte:

| Stream | Run parameters at 20 | Line |
|---|---|---|
| `presented` and `hostile-presented`, without the requests that are out of reach | the five of the limits at 0 | `NC-GYM-CARD-PROOF-2416` |
| `presented` without claims: `swipe_permille`, `keyed_permille`, `on_file_permille`, `authentication_no_result_permille` and `forged_claim_permille` 0, `authentication_permille` 1000 | the defaults | `NC-GYM-CARD-PROOF-2417` |

The first shows that a run without the limits is a run of version 18, the second that a year in which every purchase proves itself, or is a dead letter, does not notice them. Both checks are shown able to fail with `presented` as it is and the defaults (`NC-GYM-CARD-PROOF-2418`).

**Single steps.** The two tests of §22.3 also run over the entry cases and `hostile-limited`, with what the lines of version 20 let each operator change (`NC-GYM-CARD-PROOF-2419`). They have the slots before and after each record, and so they also evaluate VE7, VE8 and VE9 for a data record, and VE7 for a TICK on every account (`NC-GYM-CARD-PROOF-2437`). `card.network` may now change byte 39, and `card.issuer` bit 7 of byte 1 of an approval.

**Kills around the points and around what comes back.** At every scale `attack kills` makes two runs of explicit plans, with these lives killed in this order (`NC-GYM-CARD-PROOF-2420`):

| Run | Kill | What the next life must do |
|---|---|---|
| `E18-aimed` | right after `card.network` returns from request 0 | approve it again and use its 2 points again, once: they were in memory only |
| | inside the commit behind request 0, before its header is written | the same |
| | right after that commit | decline request 1, since the points are used |
| `E33-aimed` | when the settlement handler returns from the TICK of 10:00 | give the 2,000 back again, once |
| | inside the commit behind that TICK, before its header is written | the same |
| | right after that commit | give nothing back a second time |

Sinks and every barrier are compared with the oracle. The images that the lives begin with must hold what the table implies, or the kills have shown nothing: for `E18-aimed` no points, no points and 2, for `E33-aimed` an amount left of 2,000, 2,000 and 4,000 (`NC-GYM-CARD-PROOF-2421`). The kills over version-20 streams are counted on lines of their own (`NC-GYM-CARD-PROOF-2422`).

### 30.4 Invariants

| Invariants | Need | Evaluated |
|---|---|---|
| VE1 | one image | at every barrier of any version-20 stream (`NC-GYM-CARD-PROOF-2423`) |
| VE6 | two images | wherever V18 is (`NC-GYM-CARD-PROOF-2424`) |
| VE2, VE3, VE4 | an image, the ingress and the egress | at every barrier, for a run directory (`NC-GYM-CARD-PROOF-2425`) |
| VE5 | an image and the ingress | the same, where the manifest is of kind `well-formed` and the barrier is clean (`NC-GYM-CARD-PROOF-2426`) |
| VE7, VE8, VE9 | the slots of an account before and after a record | in the single steps of §30.3 (`NC-GYM-CARD-PROOF-2437`) |

**The Python checker asks VE5 of more.** `entry_invariants.py` evaluates it at every barrier, clean or not, and on any stream, of each account whose legs agree. A checker written from these lines is the weaker of the two.

V13, VF1, VF3, VT1, VT3 and VT6 have another form at version 20, and all others that of version 18 (`NC-GYM-CARD-PROOF-2427`). What cannot be judged is named as skipped (`NC-GYM-CARD-PROOF-2428`), and below version 20 none of the nine is named (`NC-GYM-CARD-PROOF-2429`). Byte 39 of an AUTH slot is reserved there, for `check` and for `compare` (`NC-GYM-CARD-PROOF-2430`).

In each image below one field is another one than the example gives, and every other byte is right. The image is the last of the example, whose ingress counts as well formed here. The checker must report the invariant of the row and nothing else (`NC-GYM-CARD-PROOF-2431`):

| Image | Slot and field | Right | Planted | Judged with | Reported | The wrong rule behind it |
|---|---|---|---|---|---|---|
| E03 | 1, `entry_points` | 10 | 11 | — | VE1 | the last test counts one point too few |
| E01 | 1, `card_left` | 0 | 500 | — | VE1 | an account without a virtual card gets something back |
| E02 | 14, `presentation` | 0 | 128 | — | VE1 | the mark is set by the request and not by the record leg |
| E02 | 1, `entry_points` | 29 | 28 | its ingress | VE3 | a begun request costs one point too few |
| E30 | 7, `presentation` | 198 | 70 | its ingress | VE2 | the mark is set only for a card that was issued |
| E24 | 7, `presentation` | 70 | 198 | its ingress | VE2 | the mark stands although the charge was posted first |
| E21 | 1, `card_left` | 2,000 | 2,001 | its ingress | VE5 | a cent too many comes back |
| E20 | 2, `card_left` | −500 | 0 | its ingress | VE5 | the amount stops at 0 |
| E25 | 8, `response` | 7 | 11 | its ingress | VE4 | the limits bind the network for a late issuer |

The rows marked "its ingress" are given to the checker without it as well, and it must then report nothing (`NC-GYM-CARD-PROOF-2432`): one table does not show a point or a cent that is missing.

### 30.5 Claims

| Id | Claim | Attacks |
|---|---|---|
| E1 | At rules version 20 no claimed request in time is approved above the ceiling of its entry method, those approved in a cycle cost no more than the points, a proven request meets neither, a request without a proof whose number leaps over sixteen numbers changes nothing, a virtual card has left what its limit leaves after the use of its approvals, and all of this holds across a kill; a stream without a virtual card gives what version 18 gives when the limits are off or nothing is only claimed | the entry cases, those with a kill stopped and resumed; `limited` with its floor, `hostile-limited` and its variants for one kind; the refusals counted against a run without the one limit; the pairs of E13; VE1 to VE9; both comparisons with version 18; the single steps; `E18-aimed`, `E33-aimed` and, from the scale `release` on, seeded kills over `limited` |

Not attacked, or known to be false:

| Id | Claim | Why not |
|---|---|---|
| — | A thief with a stolen number cannot get more than the points are worth | **False** across a close and while an issuer is silent. `../rules/entry-limits-design.md` §3 has the figures |
| — | The limits do not hinder the cardholder | **False**: a hundred requests of one cent lock out every claimed purchase of the cycle (E04) |
| — | A stranger without the key cannot take an account out of service | **False**: one request for every sixteen numbers that are left does it for the rest of the run, one an hour for as long as he goes on (E38) |
| — | A request that was dropped as out of reach can be seen | **False** in every image. The stream shows it, and a single step |
| — | A virtual card is a cap on what a merchant can charge | **False** by rule: E21, and one charge above an approval at any version |
| — | A copied chip is detected | **False**. No use of a card is counted |
| — | The amount left is right when the legs of a request contradict each other | **False** (E27). The outcome is defined and compared |
| — | A record leg that is missing is made good | **False** (E29) |
| — | An observer of the answers can tell why a request got 11 | **False** by rule (E08, E03) |
| — | The amounts and the count are an issuer's | Not claimed. They are made in this house |
| — | A virtual card gets the right amount back for a part and for a reversal | **Not attacked by a named set**: none has a virtual card beside one of the two. The cases W01 to W11 are what there is (`NC-GYM-CARD-PROOF-2439`) |
| — | A block of stand-in goes on and ends as at version 18 when the entry limits refuse a request in it | **Not attacked** by a case of its own. `limited` has blocks and refusals, and nothing counts where they meet |
| — | Version 20 under storage faults, lost writes, failed calls, exhaustive kills, the engine attacks and kills from outside | **Not attacked**. `sim`, `power`, `errors`, `barriers`, `engine` and `external` run no version-20 stream |
| — | A year that changes into version 20 or out of it | Not claimed: a program refuses it |
| — | What the limits cost | **Not measured**. A comparison and a division for each claimed request |

**How a pass could mean nothing.** Five ways are new:

| The empty pass | Prevention |
|---|---|
| Every code 11 stands where another test would have refused as well | the floor of `limited`, and the count of §30.2 |
| The points are lost at a restart, and nothing after it needs them | `E18-aimed`: request 1 is refused by the points alone |
| The amount left is right because no approval ever got anything back, or took more | the floor of `limited` for what comes back, 15 purchases that needed it; for what is taken `hostile-limited-clearing_after_expiry` and E19, E20, E21 and E31 |
| No request was ever out of reach | `hostile-limited-request_number_beyond_log`, and E36 to E39. No well-formed stream has one |
| Both programs give an approval's amount back twice, or a confirmation takes it twice | VE5, which adds up the approvals and does not follow the amount |

### 30.6 Mutants and allocations

The mutants are made in `card.network`, `card.issuer` and settlement (`NC-GYM-CARD-PROOF-2433`). "E" names an entry case:

| Mutant | Caught by |
|---|---|
| An amount at the ceiling is refused | E32 |
| A ceiling of 0 lets nothing pass | E45. The invariant checker misses it |
| There is no ceiling | E09 |
| The ceilings of keyed and on file are exchanged | E09 |
| A swiped card has no ceiling | E01 |
| An online purchase has the ceiling although it was confirmed | E01 |
| A proven request uses points | E17 |
| A late request uses points | E07. The invariant checker misses it |
| The limits bind the network when the issuer is late | E12 |
| Only an approved request uses points | E17. The invariant checker misses it |
| A request above its ceiling uses points | E14. The invariant checker misses it |
| A request that does not fit uses the points up | E08. The invariant checker misses it |
| A request with a number that was passed uses points | E08. The invariant checker misses it |
| The last point cannot be used | E18. The invariant checker misses it |
| A begun 100 dollars counts in full | E12. The invariant checker misses it |
| A request costs only its full 100 dollars | E18 |
| Every request costs one point | E18 |
| The cost is kept in one byte | E16 |
| A number that was passed is no reason | E08. The invariant checker misses it |
| A number that was passed is refused although points have no limit | E09. The invariant checker misses it |
| 0 points means that none may be used | E09. The invariant checker misses it |
| The points come back at midnight | E10 |
| The points come back in every settlement step | E19 |
| The points never come back | E10. The invariant checker misses it |
| The points of all accounts come back when one cycle closes | E10 |
| The entry limits come before the request limit | E14. The invariant checker misses it |
| The entry limits come before the open account | E13 |
| The entry limits come before the number of the virtual card | E13 |
| The entry limits come after the controls of the virtual card | E32. The invariant checker misses it |
| The entry limits come after the credit | E13 |
| A request refused by the entry limits is not counted by the request limit | E14. The invariant checker misses it |
| A request beyond the log uses no points | E11. The invariant checker misses it |
| A request to an account that is not open uses no points | E17. The invariant checker misses it |
| A virtual card that is not good uses no points | E06. The invariant checker misses it |
| A token that is not good uses points | E15. The invariant checker misses it |
| A request without a route uses points | E07. The invariant checker misses it |
| A request refused by the entry limits uses the virtual card | E32 |
| A request refused by the entry limits holds credit | E32. The invariant checker misses it |
| The mark says that the request carried any number | E15 |
| The mark comes from the request and not from the record leg | E29 |
| The mark stands also when a charge was posted first | E29 |
| A charge that has only arrived prevents the mark | E44 |
| Confirming takes the amount a second time | E33 |
| The amount left stops at 0 | E20 |
| The amount left wraps at the lowest value | E26 |
| The amount left has no upper stop | E28 |
| The amount left is read without a sign | E20 |
| Nothing comes back when the hold ends | E21 |
| Nothing comes back after a lower charge | E33 |
| A charge above the approval takes nothing more | E44 |
| A charge after the end of the hold takes nothing | E21 |
| A charge for a declined request takes nothing | E25 |
| An approval that finds its charge posted gives nothing back | E23 |
| An ended card gets nothing back | E22 |
| A single-use card is active again when it gets something back | E22 |
| An account without a virtual card is charged as well | E30 |
| A request without a proof may have any number | E37 |
| A leap of sixteen numbers and one is within reach | E45 |
| A leap of sixteen numbers is out of reach | E36 |
| A late request may have any number | E36 |
| A proven request may not have any number | E36 |
| The reach is counted from the start of the window | E36 |
| The reach is bounded only where points are limited | E45 |
| A request out of reach is counted by the request limit | E36 |
| A request out of reach uses its points | E37. The invariant checker misses it |
| A request with 11 does not raise the number that the network keeps | E40 |
| A later record leg sets the mark | E41 |
| The hold and the charge meet the stops one after the other | E42. The invariant checker misses it |
| Nothing moves for an approval that the network gave | E43. The invariant checker misses it |
| The card gets its amount back at midnight only | E25 |

The rows marked as missed are run on the checker with the ingress at hand, and it is expected to stay silent (`NC-GYM-CARD-PROOF-2434`). Nearly all share a trait: they refuse too much, use points for other requests than the rules do, or test in another order, and so stay inside every limit. VE7, VE8 and VE9 find all but four of them in single steps (`NC-GYM-CARD-PROOF-2438`). The four are about the count of the request limit, a hold, and the amount left of an account with contradicting messages or an answer by the network; they need a second program or the worked example. E13 is a table of answers and no stream, so its rows have no mark.

The allocation test of §11.4 also runs `limited`, in the partitions `4` and `1,1,1,1` with verification on and off (`NC-GYM-CARD-PROOF-2435`). One defective subject is added to its table (`NC-GYM-CARD-PROOF-2436`):

| Id | Defect | Finding |
|---|---|---|
| D40 | `Settlement` allocates once, at the first amount that it gives back to a virtual card, over `limited`; in both partitions, verification on | one allocation, of the settlement handler, at that TICK |

### 30.7 The oracle

The oracle accepts `R = 20` with the parameters of version 18 and the five of the limits (`NC-GYM-CARD-PROOF-2409`). It takes the rule for the amount left from `../rules/entry-limits-design.md` §5.2 and not from the pipeline's.

### 30.8 Decisions & Alternatives

| Decision | Chosen | Alternatives | Reason |
|---|---|---|---|
| **What VE5 compares** | The limit less the amount left, with the use of the marked approvals | Follow every change of the amount | A checker that follows the changes repeats the rule and its mistakes. A sum over the approvals at one barrier does not |
| **VE3 asks for enough points, not for exactly enough** | Yes | Compute the points of every request | A request that used points and was then declined is no egress record. VE7 asks for exactly enough, one record at a time |
| **The second comparison with version 18** | A stream made without claims | Take the claims out of `presented` | A stream that a generator can write is one that a year can be |
| **VE7 to VE9 in single steps alone** | Yes | At every barrier, from the ingress | Between two barriers only their sum could be judged, and the checker would have to play the stream |
| **No cause of code 11 in a text** | Left out | `run` counts the causes as it goes | A count that the table does not hold ends with the process |

## 31. Rules Version 21: Card Numbers Resolved in Front of the Engine

What this document says of a version-20 stream or image holds for one of version 21 as well, on resolved records, with what this section adds. A *version-21 stream* is one whose manifest gives rules version 21 (`../rules/card-numbers-design.md`). *Number*, *creation*, *bound*, *entry*, *tail* and *resolved record* are the words of §1 there, *the number file* is `numbers.bin`, and the *numbers cases* are the worked examples of `../rules/card-numbers-examples.md`.

One question is new: **does a run bring back what stands beside the table, in step with it?** The list of numbers is the first such thing. A run whose file is never cut, or never read, gives right results on almost every stream. So the streams, the kills and the floors here are made for the few places where it does not.

### 31.1 Commands and files

- `--rules-version 21` makes a stream of version 21 (`NC-GYM-CARD-PROOF-2471`). `--early-number-permille` is a usage error at every other version (`NC-GYM-CARD-PROOF-2472`).
- `run` prints after the line `entry` one line `numbers` with the entries that the last commit counts, those of them without a number, and the requests that found no account (`NC-GYM-CARD-PROOF-2473`). A well-formed stream has dead letters here, two for each request that finds no account and two for each that is refused for its presentation. The manifest says how many there are of each, and `start` is given the sum (`NC-GYM-CARD-PROOF-2529`). Below version 21 no text has this line, the name of the file or one of VN1 to VN6 (`NC-GYM-CARD-PROOF-2474`).
- `numbers.bin` belongs to the run directory (§2.1) and is treated there as `dlq.bin` is (`NC-GYM-CARD-PROOF-2526`): `--fresh` removes it, a `compare.tmp/`, `reference/` or `killed/` that an earlier command left may hold it, and it has to be a plain file. Without a manifest nobody knows the version, so there its name alone tells of a lost stream. `check` wants it as it wants the sinks (`NC-GYM-CARD-PROOF-2527`).
- The digest of a run (§4) has one line more, `numbers`: length and SHA-256 of the committed part (`NC-GYM-CARD-PROOF-2475`). An epoch line of `epochs.tsv` has the committed length and the hash of the file up to it as further fields (`NC-GYM-CARD-PROOF-2476`), so two lives that commit the same epoch are compared in it.
- `compare` compares the file with the oracle's, entry by entry, and names the first that differs with its account, class and record index (`NC-GYM-CARD-PROOF-2477`).
- `--apply-rules` with another version is refused over a version-21 stream, and 21 over any other (`NC-GYM-CARD-PROOF-2478`).

### 31.2 Streams in the suites

| Name | Stream |
|---|---|
| `resolved` | The world leaf's set `resolved`, its small world of rules version 21. Well formed (`NC-GYM-CARD-PROOF-2479`) |
| `hostile-resolved` | `resolved` with each of the kinds 1 to 64, 95 to 105, 116 to 124, 164 to 173 and 190 to 202 applied once (`NC-GYM-CARD-PROOF-2480`) |
| `hostile-resolved-<kind>` | `resolved` with one of the nine kinds that only version 21 has, applied three times (`NC-GYM-CARD-PROOF-2481`) |
| `numbers-aimed` | The stream `aimed` of `gym/card-year/third-model/card-numbers/vectors.json`: 30 records and five CHECKPOINTs. In its second and in its third interval a number is used before it is created, and used again in the interval after that (`NC-GYM-CARD-PROOF-2482`). The file is made with the two joined models, as that of `tokens` is (§22), and a test holds the pipeline and the oracle to its tables (`NC-GYM-CARD-PROOF-2497`) |
| `numbers-flood` | `resolved`, and behind each of its requests ten more by numbers that nobody has, each number another one (`NC-GYM-CARD-PROOF-2483`) |

| Suite | `fast` | `release` adds |
|---|---|---|
| `oracle` | `resolved`, `hostile-resolved`, `numbers-aimed`, every barrier; the numbers cases; the comparison of versions 20 and 21 (§31.3) (`NC-GYM-CARD-PROOF-2484`) | `numbers-flood` and each `hostile-resolved-<kind>` |
| `invariants` | `resolved`, `hostile-resolved` (`NC-GYM-CARD-PROOF-2485`) | each `hostile-resolved-<kind>` |
| `kills` | `numbers-aimed`: 3 seeds with 12 kills each, and the plans of §31.4 | `resolved`: 3 seeds with 25 kills each (`NC-GYM-CARD-PROOF-2486`) |
| `barriers` | `numbers-aimed`: every call of every commit, restore and write of the number file (`NC-GYM-CARD-PROOF-2487`) | — |
| `matrix` | `resolved`, 25 cells (`NC-GYM-CARD-PROOF-2488`) | `resolved` in full |
| `power` | `numbers-aimed` (§31.5) | — |
| `errors` | `numbers-aimed` (§31.5) | — |
| `determinism` | — | `resolved` (`NC-GYM-CARD-PROOF-2489`) |

**The flood.** At the end of `numbers-flood` the file must have the entries that it has at the end of `resolved`, but for the record indexes, which ten more requests move, and the checksums over them; and every barrier must have its table (`NC-GYM-CARD-PROOF-2490`). The dead letters are what grows, by two for each request, as for any rejected record.

**What the suites count.** Each count is over the version-21 streams of the suite, and one that is 0 fails it:

| Suite | Count |
|---|---|
| `oracle` | requests that find no account and would find one if the list of the end of the stream were asked; approved requests without an evidence value, by class (`NC-GYM-CARD-PROOF-2491`) |
| `kills`, `barriers` | restarts that found a tail, by whole entries and torn; restarts after which a request came whose number a committed entry had brought; restarts after which a request came, found no account, and used a number that stood in the tail (`NC-GYM-CARD-PROOF-2492`) |

The third count of `kills` is the one that matters: without it no kill has shown that a file is cut.

### 31.3 Numbers cases

Each of N01 to N16, N20 and N23 is one stream, N20 at rules version 12 and all others at 21, so the suite has **18 numbers cases** and fails when it ran another number (`NC-GYM-CARD-PROOF-2493`). They are run and judged as the credential cases are (§22.3), with the number file beside the slots (`NC-GYM-CARD-PROOF-2494`, `NC-GYM-CARD-PROOF-2495`). N17, N18, N19, N21 and N22 are tables of files, legs, records, parameters and bytes, and are asked of the two programs directly; N17 of the pipeline alone, since the oracle has no file (`NC-GYM-CARD-PROOF-2496`). The streams, tables and files of `vectors.json` are given to both (`NC-GYM-CARD-PROOF-2497`).

**Versions 20 and 21.** For `resolved` and `hostile-resolved` the suite writes the twin stream (`../rules/card-numbers-design.md` §7.1) with a function of its own, runs it at version 20, and requires equal tables at every barrier (`NC-GYM-CARD-PROOF-2498`). Everything that was shown for version 20 is held against version 21 that way. The check is shown able to fail with one number of the twin stream exchanged for that of another account (`NC-GYM-CARD-PROOF-2499`).

**The resolver alone.** Tests call it with a source and a storage of their own, without an engine. They hold it to one order of calls for every batch size from 1 to the length of `numbers-aimed` (`NC-GYM-CARD-PROOF-2500`): nothing behind a `0xFF` record, the write and the sync before the return, no call on the file before `restore_sidecar`, the inner source's `restore_sidecar` last.

**One test for two.** For every `ACCOUNT_OPEN` and `CREDENTIAL` of the version-21 streams a test asks the resolver whether it entered the record and `card.edge` whether it let it pass, and requires the same answer (`NC-GYM-CARD-PROOF-2501`).

### 31.4 Kills around the file

**The probe** sees the number file through the second storage that `Wrappers::storage` gives (`../engine/engine-design.md` §25.4). It has to tell the two apart by the path, because a read at offset 0 and a write at offset 0 mean a savepoint header on one file and an entry on the other (`NC-GYM-CARD-PROOF-2502`). Calls on the number file during a restore belong to the restore, and stand between the cut of the sinks and the last call (`NC-GYM-CARD-PROOF-2528`): `open` and `len`; `read_at` when the committed length is not 0; `set_len` and `sync_data` when the file is longer. During the run they are in no phase that §5.2 knows, so there is a new kill class.

For a version-21 stream (`NC-GYM-CARD-PROOF-2503`, `NC-GYM-CARD-PROOF-2504`):

| `d0 mod 16` | Class |
|---|---|
| 0 to 4 | `commit` |
| 5 to 7 | `restore`, with the index `d2 mod 24`, since a restore can have five calls more, 22 in all |
| 8, 9 | `source` |
| 10, 11 | `numbers` |
| 12 | `egress` |
| 13 | `dlq` |
| 14, 15 | `tick` |

A `numbers` kill lands on the first write of the target interval when `d2` is even and on the first sync when it is odd. An interval has one of each at most, but for one with a CHECKPOINT that the engine rejects, which ends a pull too. A write is whole when `d3` is even and torn after `(d3 >> 1) mod length` bytes when `d3` is odd. An interval without a new entry has no such call, and the kill becomes a `source` kill.

Below version 21 the schedule is what it was, number for number.

**`N15-aimed`.** At every scale `attack kills` makes a run of explicit plans over the stream of N15, with these lives killed in this order (`NC-GYM-CARD-PROOF-2505`):

| Kill | On disk | What the next life must do |
|---|---|---|
| inside the write of the token's entry, after 17 bytes | half an entry in the tail | cut it, and dead-letter the request that stands before the issue |
| right after the sync of that entry | a whole entry in the tail | the same |
| inside the second commit, before its header is written | the same | the same |
| right after that commit | the entry, counted | approve the request that stands behind it |

Each life that is to find a tail must have found it, by the length of the file before the restore, or the kills have shown nothing (`NC-GYM-CARD-PROOF-2506`). The kills over version-21 streams are counted on lines of their own (`NC-GYM-CARD-PROOF-2507`).

### 31.5 Storage that loses, tears and fails

The number file goes through the engine's `Storage`, like the savepoint. So everything that §6 does to one it can do to the other. What each part has to learn:

| Part | What it does to the number file | What has to be added |
|---|---|---|
| `proof::power` | forgets writes and names that were not synced | a file of its own in the model, created with the sinks and its directory synced. The order of calls is compared between partitions for each file by itself: the first stage writes the number file while a later stage may still write to a sink (`NC-GYM-CARD-PROOF-2508`) |
| `proof::errors` | lets each call fail, without effect, after it, or half done | its calls are counted as kinds of their own. The requirement is that of the savepoint: the run ends with the error, no later commit follows, the next run on working storage gives the right result (`NC-GYM-CARD-PROOF-2509`) |
| `attack barriers` | a kill at every call | the calls of §31.4 |
| `attack sim` | — | nothing: its crashes are kills between calls of the savepoint, and those of this file are in `barriers` |

**A sync that is missing** shows only in `power`: a kill leaves what was written, with or without a sync. After a power cut that loses it, the savepoint counts entries that are not there, and the start refuses with `CARD-E-NUMBERS`. A control run with a resolver that does not sync must end that way at least once (`NC-GYM-CARD-PROOF-2510`).

**A file that somebody changed.** Over the run directory of a stopped run a test puts each file of N17 in the place of `numbers.bin`, and a symbolic link, a second name and a file of a run with another `RUN_TAG`. It requires the refusal of `../engine/engine-design.md` §25.5, before any other file changes (`NC-GYM-CARD-PROOF-2511`). One bit at a time, every bit of a committed file of three entries is changed as well: 768 starts, each refused (`NC-GYM-CARD-PROOF-2512`).

### 31.6 Invariants

| Invariants | Need | Evaluated |
|---|---|---|
| VN1, VN2 | the number file and one image | at every barrier of any version-21 stream (`NC-GYM-CARD-PROOF-2513`) |
| VN6 | two of them | wherever V18 is (`NC-GYM-CARD-PROOF-2514`) |
| VN3, VN4, VN5 | the file, the ingress and both sinks | at every barrier, for a run directory (`NC-GYM-CARD-PROOF-2515`) |

The invariants of the lower versions read resolved records, which the checker makes from the ingress with the committed file (`NC-GYM-CARD-PROOF-2516`). What cannot be judged is named as skipped, and below version 21 none of the six is named (`NC-GYM-CARD-PROOF-2517`).

Each row below takes the run directory at the end of N16 and changes one thing. A changed entry gets the checksum that belongs to it, as a wrong program would write it, but for the first row. The checker must report the invariants of the row and no other (`NC-GYM-CARD-PROOF-2518`):

| Planted | Judged with | Reported | The wrong rule behind it |
|---|---|---|---|
| Byte 40 of the file, which is in the second entry, is one more | egress | VN1, VN2, VN4 | a damaged entry is taken as it is |
| The second entry stands there twice | egress | VN1, VN2 | a repeated issue makes an entry |
| The last entry is missing | egress | VN2, VN4 | the length is taken too early |
| An entry for a token of account 1 that nobody issued | egress | VN2 | a rejected creation is entered |
| `token_2` of account 0 was never issued | egress | VN2 | table and file are of two barriers |
| The entry of the second token binds its number | egress | VN2 | an end binds |
| The same | egress, ingress | VN2, VN3 | |
| The first token has other digits | egress | VN4 | a second issue replaces the first |
| The entry of account 1 names another record | egress | nothing | records are counted otherwise |
| The same | egress, ingress | VN3 | |
| The virtual card has other digits | egress, the image before | VN4, VN6 | an entry is written over |

### 31.7 Claims

| Id | Claim | Attacks |
|---|---|---|
| N1 | At rules version 21 every request is charged to the account that the records before it gave its number to, or to none; the list of numbers survives a kill at any point and a power cut in step with the slot table; the number file never has more than four entries for an account; and behind the resolver a year is what version 20 makes of its twin | the numbers cases; `resolved`, `hostile-resolved` with their floors; `numbers-aimed` under kills at every call, power cuts and failed calls; `N15-aimed`; `numbers-flood`; the twin streams; VN1 to VN6 |

Not attacked, or known to be false:

| Id | Claim | Why not |
|---|---|---|
| — | A number that nobody has is answered | **False** by rule: it is a dead letter |
| — | Numbers are secret, or cannot be guessed | **False**. The input holds them beside their accounts, and eight digits can be tried |
| — | A clearing, a payment, an advice or a late answer under a wrong account is noticed | **False**. They name the account by slot |
| — | Trying numbers is limited | **False**. No counter belongs to a number |
| — | A cardholder is served after any number of failed requests of his own | **False**. Sixteen in a row that find no account, or are refused for their value, put his next one without a proof out of reach (`../rules/card-numbers-design.md` §5.3). What a stranger can do is in §30.5: his tries make such a gap only where the stream gives them the cardholder's request numbers |
| — | A number given to two accounts is reported | **False**. The entry without a number shows it to whoever looks |
| — | A number file of another input with the same `RUN_TAG` is refused | **False**, as for the images: `RUN_TAG` is all that is compared |
| — | A year that changes into version 21 or out of it | Not claimed: a program refuses it |
| — | What the resolver costs | **Not measured**. What there is to measure is in `../rules/card-numbers-design.md` §12 |
| — | Version 21 under kills from outside, and in the engine attacks | **Not attacked**. `external` and `engine` run no version-21 stream |

**How a pass could mean nothing.** Six ways are new:

| The empty pass | Prevention |
|---|---|
| The file is never cut. The replay writes the same entries again, and nothing shows | requests before the creation of their number, in the interval of a kill, and the count of §31.2 |
| The list is lost, and no number is used again | the count of requests after a restart whose number an earlier life committed |
| A wrong account is hidden by the evidence value: the request is a dead letter, as a forged one would be | the floor of approved requests without a value |
| Resolver and `card.edge` share a wrong test | the oracle, which has it written again, and N08 and N19 |
| Pipeline and oracle hold back alike | the oracle has no batches |
| The file is compared with itself | the oracle makes its bytes from the input |

### 31.8 Mutants and allocations

The mutants are made in the resolver, the number file, the function for numbers and `card.edge` (`NC-GYM-CARD-PROOF-2519`). "N" names a numbers case:

| Mutant | Caught by |
|---|---|
| A later issue replaces the first | N04 |
| A place is never settled | N05 |
| A place is settled by a number and not by an end | N05 |
| An account has one place | N10 |
| An end binds its number | N05 |
| An end takes the number out of the list | N04 |
| A number goes to the last account that had it | N07 |
| A number that is bound elsewhere does not settle the place | N07 |
| An opening does not bind its number | N12 |
| A rejected record settles its place | N08 |
| A creation outside the year settles its place | N19 |
| The places of two accounts seven apart are one | N23 |
| Where there are more than nine accounts, an opening settles the place of the next | N23 |
| An account that is not open has no numbers | N03 |
| A request may name its account beside the number | N18 |
| The account slot of a request is not looked at | N18 |
| An unknown number leads to the first account | N13 |
| A request number equal to N has a place | N18 |
| The last request number has no place | N14 |
| A request without an account keeps the slot that it named | N18 |
| The record leg goes to the account's own slot | N10. VN1 to VN6 miss it |
| Two numbers are one when their low 32 bits agree | N18 |
| The CRC is not computed again | N18 |
| A request without a CRC is resolved | N18 |
| A damaged request is resolved | N18 |
| The value is judged on the record as it came | N01. VN1 to VN6 miss it |
| A request with a wrong value is answered with 8 | N09. VN1 to VN6 miss it |
| A refused request is a dead letter only while the issuer answers | N09. VN1 to VN6 miss it |
| A refused request shows no account in its dead letter | N18 |
| Egress carries the request as it came | N22 |
| Egress carries the account and no number | N22 |
| A dead letter shows the record as it came | N18 |
| A dead letter shows version 12's number | N18 |
| The check digit is of no matter | N19 |
| The issuer of a number is of no matter | N19 |
| The issuer in a number is read without its hundreds | N19 |
| A number has to be the one that version 12 computes | N10 |
| An opening may carry any class | N19 |
| A CREDENTIAL may carry the card's own number | N19 |
| An opening needs no number | N19 |
| The card's own number is a token | N12. VN1 to VN6 miss it |
| The file is not cut | N15 |
| The last entry is not read | N15 |
| A restart begins with an empty list | N15 |
| A place without a number is free after a restart | N16 |
| An entry without a number binds it after a restart | N16 |
| Records are counted from 0 again after a restart | N16 |
| A short file is taken as it is | N17 |
| A missing file is an empty one | N17 |
| The checksum is not looked at | N17 |
| The last four bytes of an entry are not looked at | N17 |
| The checksum does not know its run | N17 |
| The checksum does not know its place | N01 |
| An entry names the message and not the record | N16 |
| Records are counted from 1 | N16 |
| A number that binds nothing leaves no entry | N07 |
| A repeated issue leaves an entry of its own | N05 |
| A request leaves an entry | N13 |
| Version 12 reads drawn numbers | N20 |

These need a kill or a batch, and are caught by `attack kills`, `barriers` or `power` over `numbers-aimed` (`NC-GYM-CARD-PROOF-2520`):

| Mutant | Shows after |
|---|---|
| The list is read from the whole file, which is cut afterwards | a kill between write and commit |
| Nothing is held back behind a CHECKPOINT | no kill: the committed length is another |
| The length is taken after the next pull | no kill: the same |
| The entries are written with the next pull | no kill: the same |
| The entries are synced after the commit, or never | a power cut |
| At length 0 the file stays as it is | a kill before the first commit |
| The list learns a number one pull later | no kill, with a batch of one record |

The rows marked as missed are run on the checker with ingress and file at hand, and it is expected to stay silent (`NC-GYM-CARD-PROOF-2521`).

The allocation test of §11.4 also runs `resolved` (`NC-GYM-CARD-PROOF-2522`). The resolver allocates when a creation comes, for its entry and for the list, and at no request. One defective subject is added to its table (`NC-GYM-CARD-PROOF-2523`):

| Id | Defect | Finding |
|---|---|---|
| D41 | The resolver allocates once, at the first request that finds no account, over `resolved`; in both partitions, verification on | one allocation, of the resolver, at that record |

### 31.9 The oracle

The oracle accepts `R = 21` with the parameters of version 20 (`NC-GYM-CARD-PROOF-2524`). It keeps a list of its own and no file. Beside the slots it gives the bytes that the number file must have (`NC-GYM-CARD-PROOF-2525`):

```rust
impl Model { /// The committed number file: empty below version 21, and before the first accepted CHECKPOINT.
    pub fn numbers(&self) -> Vec<u8>; }
```

It judges a creation, makes check digits, checksums and the evidence value with code of its own.

### 31.10 Decisions & Alternatives

| Decision | Chosen | Alternatives | Reason |
|---|---|---|---|
| **The kill class** | One of its own from version 21 on | `source` with a higher index | A drawn `source` kill lands behind the write of the file only by luck, and never between write and sync |
| **The schedule of lower versions** | Unchanged | One schedule for all | Every recorded kill list would change |
| **The stream for power cuts and failed calls** | `numbers-aimed` | `resolved` | These suites run a stream once for every call. `resolved` has 76 barriers |
| **The twin** | Written by the test | Written by the resolver under a switch | A mistake of the resolver would be in both |
| **What the digest covers** | The committed part | The whole file | Entries behind the last commit belong to no commit |

## References

- `docs/intent/gym/card-year/card-year-design.md`: architecture, landing order, vocabulary
- `../rules/rules-design.md` §2 to §4, §7, §9; `../engine/engine-design.md` §5; `../world/world-design.md` §6 to §8
- `docs/intent/core/state/state-design.md` §4 to §7, §9: image format, commit, restore, export, storage seam
- `docs/intent/core/runtime/runtime-design.md` §2 to §5: stages, determinism, barriers and ticks, sources and sinks
- `docs/intent/dst/sim/sim-design.md` §4 to §6: `SimWorld`, operation log, faults
- `docs/intent/dst/conformance/conformance-design.md` §6: matrix runner and crash harness of the reference chain
