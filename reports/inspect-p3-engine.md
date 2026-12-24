# Inspection: EARS specs of leaf `engine`

Read 2026-12-23, 22:28 to 22:32 CST. File times at reading: `engine-design.md` 22:27:21, `engine-specs.md` 22:27:38, `world-*` 22:24, `proof-*` 22:29:43 (changed while I read; the later text is used), `rules-design.md` 22:30:08, `rules-specs.md` 22:31:11 (appeared while I read; only its parameter and ignored-TICK lines were compared).
Short ids below omit `NC-GYM-CARD-`; `RUN-`, `OPS-`, `TICK-` are `ENGINE-RUN-` etc.

## Counts

| | |
|---|---|
| Spec lines | 142 (OPS 32, TICK 13, RUN 97) |
| BLOCKING | 11 |
| NON-BLOCKING | 16 |
| FORKS | 8 |
| Design statements without a line | 10 (8 in N1, B7, B8) |
| Spec lines without a basis in the design | 0 |
| Lines asking for something the engine's public API cannot do | 1 (RUN-093, B9) |
| Duplicate ids, bad form, status other than `[ ]`, performance numbers, real brands | 0 |

## BLOCKING

**B1. RUN-094 contradicts the proof leaf's exit code 2.**
"When `start` returns an outcome whose verdict is a pass and no check of the command itself fails, `card-year run` shall exit with code 0."
PROOF-015 and PROOF-195 require exit 2 when no check failed but something asked for could not be done (`--check-invariants` with fewer than `E` epochs checked). Both conditions hold at once, so one test must fail. A failing write of `export.bin` after a pass (74) has the same problem.
Fix: "... and the command itself reports no failed check, no error and nothing it could not do (`proof-design.md` §2)".

**B2. RUN-019 contradicts the rules leaf on run parameters.**
"When `assemble` is given a stream, manifest or savepoint image that `start` would refuse, it shall still return a pipeline, provided the engine's builder accepts the configuration."
`start` refuses out-of-range parameters (RUN-037). RULES-WIRE-001 to 007 and 009 (`rules-design.md` §2.1) say the card year, which includes the nanocrick pipeline, refuses them before it applies any record. `issuers = 0` passes the builder and then divides by zero in `card.network`; `accounts = 0` gives `slot_count = 1`, which the builder accepts (`pipeline/mod.rs:633`).
Fix: except out-of-range parameters from RUN-019 and give `assemble` a refusal with a code, or state in both leaves that only `start` enforces the ranges.

**B3. Source of `C`: RUN-002 against RUN-003.**
RUN-002 takes `slot_count` from "the value `rules-design.md` §2.4 derives from the parameters". RUN-003 takes `C` "from the parsed manifest". The manifest carries `C` as its own line, `statements_per_account`. `assemble` does not check the slot plan (only `start` does, RUN-038).
Input: January 2028 with `statements_per_account = 2`. One reading gives a table for `C = 1` and handlers with `C = 2`, whose last approval blocks lie past the table.
Fix: "`C` is derived from `start_date` and `end_date` as in `rules-design.md` §2.1; the manifest's `statements_per_account` and `slot_count` are only compared, by `start`".

**B4. The kind of lock is not stated, and two leaves take it.**
RUN-021: "try to take an exclusive lock on the file `lock`". PROOF-062 (`--fresh`) takes the same lock from other code, and PROOF-019 relies on a lock belonging to an open file. On Linux `flock` and `fcntl` record locks on a local file do not see each other, so one team using each gives no exclusion. RUN-023 says "another process"; with `flock` a second `start` in the same process is refused too, with `fcntl` it is not.
Fix: name it (`flock(LOCK_EX | LOCK_NB)`, which `std::fs::File::try_lock` uses on Linux), name one public function in `run` that both leaves call, and write "another open handle, in this or another process" in RUN-023.

**B5. No signatures for the three functions that other leaves call.**
`engine-design.md` §5.1 gives `assemble`, `check_images` and `start` in prose ("a topology", "wrappers", "options", "expected values", "outcome"). No document gives Rust types, field names, or the form of a failed end check. The proof leaf calls all three, and the world leaf supplies the "parsed manifest", whose type and reader function are also unnamed. Three points cannot be guessed:
- `Storage` has an associated type `File` (`savepoint.rs:690`), and `PipelineBuilder::storage` takes `S: Storage + Send + 'static`, so the storage wrapper has to be a generic.
- `source`, `sink`, `dlq` and `tick_handler` take `impl Trait`, not boxes (`pipeline/mod.rs:548-627`).
- May a wrapper fail? The probe opens `epochs.tsv` when wrappers are applied (`proof-design.md` §2.1), and a bad format line must exit 65 (PROOF-023).
Fix: a Rust interface block in §5.1, as `proof-design.md` §9.1 has for the oracle, covering `Topology`, `Options`, wrappers, `Expected`, `Outcome`, `Verdict`, `FailedCheck`.

**B6. An untagged image cannot be told from any other 65.**
PROOF-057: "If `start` refuses an image without a run tag, then the message of `card-year run` shall name `card-year run --fresh`." RUN-055 gives only exit code 65 and RUN-056 only message text. The command would have to search the message. `NcError` has a `code: &'static str` (`nanocrick-core/src/lib.rs:14`), but no code name is assigned to any refusal of this leaf, including 75, which `exit_code_of` does not know.
Fix: a table of code names for `start` and `check_images` refusals, with one of its own for the untagged image, and a line requiring it.

**B7. When the caller's wrappers are applied has no line.**
Design §5.4: `start` runs step 7 "before the caller's wrappers are applied". RUN-070 only forbids calls on the returned seams. An implementation that applies the wrappers first and then checks satisfies RUN-070, yet the probe has by then created `epochs.tsv` in a directory that `start` refuses. That breaks RUN-047 and the proof leaf's "every file unchanged".
Fix: "`start` shall call no wrapper given by its caller before every start check has passed."

**B8. Order of refusals is incomplete (RUN-045).**
The list starts at "lock". Not placed:
- the missing run directory: a missing directory with partition `4` is 66 by design step 1, but the spec line does not say so;
- inside step 7: `sp.a` fails to read (74, RUN-062) while `sp.b` is foreign (65). No document says which wins.
The other pairs are settled: steps 1 to 7 by RUN-045; all of steps 4, 5 and 6 give 65; both files of step 3 give 66; images refused by `check_images` (65) come before the engine's 65 and 70.
Fix: begin the list with "existence of the run directory", and add "`check_images` examines `sp.a` completely, then `sp.b`, and returns the first failure" (or that 74 wins).

**B9. RUN-093 cannot hold when an operator or the handler panics.**
"`start` shall write nothing to standard output or standard error." TICK-011 and TICK-012 require panics. The engine catches them (`exec.rs:534`, `exec.rs:225`) but does not touch the panic hook, so Rust's default hook prints to stderr first. Meeting the line would need a process-wide panic hook, which nothing asks for.
Fix: add "except what Rust's panic hook prints when an operator or `Settlement` panics".

**B10. RUN-067 has no test the leaf can write.**
"it shall sync the run directory before the engine processes a record." The sync goes through no seam: RUN-070 forbids a call on wrapped storage before restore. PROOF-354 makes the same sync in its own model, so it does not test `start`. Only a system call trace would notice the line missing.
Fix: name the means (for example, a public step function that takes a `Storage`, called by `start` with `FsStorage` and tested with a recording one), or say it is checked by review.

**B11. I/O failure after the engine has returned success.**
The end checks read both images and the lengths of both sinks again (RUN-082, 083, 087, 088). RUN-044 covers "the start checks" only; RUN-092 covers "an end check fails". If `sp.a` cannot be read then, `start` may return error 74, or an outcome with a failed verdict (exit 1), or treat the image as not valid.
Fix: "If reading a file for the end checks fails, then `start` shall return an error with exit code 74."

## NON-BLOCKING

**N1. Coverage: design statements without a line.**
- §1, §3: operators hold only run constants. TICK-007 says it for `Settlement`; nothing says an operator's result is independent of records it handled earlier, which is what makes a resume safe.
- §2: default of `verify_ownership` when not given. RUN-009 names batch size and ring capacity only.
- §5.1: `start` hands topology, `stop_at_epoch`, operator wrapper and tick wrapper on to `assemble`. RUN-068 says only that it calls `assemble`.
- §5.1: a seam without a wrapper is used as it is.
- §5.3: `lock` is empty.
- §5.4: when the engine refuses (no valid image, equal epochs), the sinks' content stays as it was. True in the engine (`exec.rs:689-700`), but no line here.
- §5.4: failure to create a sink or sync the directory after step 7. RUN-044 covers reads during the checks only. Presumably 74.
- §3.4, §4: wrapping arithmetic outside `AUTH_DECIDE` (see N4).

**N2. RUN-077, RUN-078: `start`'s observer must forward every `Source` method.** `sidecar_offset` and `restore_sidecar` have default bodies (`pipeline/mod.rs:389`, `:396`), so forgetting them compiles. The probe takes the `restore_sidecar` call as the end of the restore (`proof-design.md` §5.2), so an outer observer that omits it silently removes every `life` line. Add a line.

**N3. OPS-017 and OPS-018** disagree for an `AUTH_DECIDE` handed directly to `card.issuer` with `op_scratch[1] = 1` and a wrong `issuer`: "exactly as §5.2 and §5.3 prescribe" gives code 4, OPS-018 passes test 1. Add to OPS-017 "with test 1 decided as in OPS-018".

**N4. OPS-030 covers `AUTH_DECIDE` only.** `ACCOUNT_OPEN` computes `open_to_buy + primary_value` on the same slot, and `Settlement` adds and subtracts throughout. The design states the obligation for all three operators, and `NC-CORE-RT-030` for tick handlers.

**N5. RUN-052, RUN-060: `Source::len_records` returns `Option<u64>`** (`pipeline/mod.rs:382`). Behaviour for `None`, and the exit code when the given `Source` fails to `seek` or `pull`, are not stated; RUN-062 covers `Storage` only.

**N6. RUN-082 and RUN-083** both hold when no valid image exists. RUN-090 asks for "every end check that failed": one entry or two? The design has one check. Merge them, and say what "value found" is without an image (RUN-091).

**N7. `stop_at_epoch` not above the restored epoch.** The engine refuses it with `NC-E-USAGE` 64 only after it has truncated the sinks (`exec.rs:708-712`). RUN-096 carries the code, but the design's "leaves every file as it was" is not true here. Worth a sentence.

**N8. RUN-030, RUN-031:** "outside the range the engine accepts" has no numbers. They are `1 ..= 2^20`, and a power of two in `1 ..= 2^20` (`pipeline/mod.rs:636-641`).

**N9. RUN-042:** state the case of fewer than two records (refused, 65).

**N10. Scope of RUN-095 and RUN-097:** "`card-year run`" also means the kill-run parent, which calls no `start` itself. Say "the process that called `start`".

**N11. RUN-056:** "the record of commits beside them" is `epochs.tsv` in the proof leaf. A test needs the literal name. `proof-design.md` §2.3 also calls `--fresh` "the one way to begin again", while this message describes removal by hand.

**N12. Lines without an ordinary failing test:** OPS-029 (needs a source scan), RUN-004 (a property of signatures), TICK-008 and TICK-009 (the source scan of PROOF-243 may cover the clock). Name the scan or mark them as reviewed.

**N13. TICK-013** should exclude a TICK that ends in the panic of TICK-011 or TICK-012; panicking allocates.

**N14. RUN-079:** `RunReport` has no `PartialEq` (`pipeline/mod.rs:428`), so "unchanged" must be tested field by field.

**N15. Compound lines:** OPS-004 and OPS-005 (two masks each), OPS-025 (writes and verdict), RUN-003 (seven constants), RUN-012 (four seams), RUN-076 (three values). A test can half pass; acceptable if each part is asserted.

**N16. Build order.** Lines whose tests need a sibling:
- RUN-094, 095, 097: the proof leaf's `card-year run`.
- RUN-002, 003, 005, 006, 019, 029 to 057, and every test through `start`: the world leaf's manifest type and reader. A hand-written manifest file serves as fixture, but the reader itself is needed.
- OPS-006 to 026, TICK-001 to 005: the codecs and id plan of module `wire` (rules leaf).
- No line needs the oracle or the generator. RUN-023 and RUN-028 need a helper process, which the leaf can supply itself.

## FORKS (no choice made)

| # | Place | Reading 1 | Reading 2 | Input on which they differ |
|---|---|---|---|---|
| F1 | RUN-003, `C` | derived from the dates | `statements_per_account` | January 2028 with `statements_per_account = 2`, through `assemble` |
| F2 | RUN-019, parameters | `assemble` returns a pipeline | it refuses, as RULES-WIRE-001 to 009 | `issuers = 0` |
| F3 | RUN-021, lock | `flock` | `fcntl` record lock | two `start` calls in one process; or `--fresh` written with the other kind |
| F4 | RUN-045 and RUN-062 | the read failure wins, 74 | the foreign image wins, 65 | `sp.a` unreadable, `sp.b` of another run |
| F5 | end checks, I/O failure | error 74 | failed verdict, exit 1 | image read fails after END_OF_STREAM |
| F6 | RUN-069 and RUN-077, `start`'s observer | inside the caller's wrapper, so the engine uses exactly "the seam that wrapper returns" | outside it, seeing "the last `seek` the engine made" | a wrapper that seeks by itself or shifts a `seek` |
| F7 | RUN-083 and RUN-090 | one failed check listed | two | a run that ends without any valid image |
| F8 | RUN-023, "another process" | any second holder is refused | only one in another process | two threads calling `start` on one directory |

## Checked and found right

- **Operators against the engine.** The masks are disjoint and match the byte ranges given. `op_scratch[1]` is the bit operator 1 may claim. `0xA0` and `0x8020` are in the application ranges. `REJECT` at index 0 becomes reason 11 with operator index 0. `egress_record` clears `op_scratch`, so the route byte does not reach egress and `rules-design.md` §3.5 holds.
- **OPS-022 to 024** cover every row of `rules-design.md` §5.1 to §5.5.
- **TICK-010** agrees with the slot layouts of `rules-design.md` §4.2 to §4.6 and with design §4.3 (`8..32` except `credit_limit` is `8..24` and `28..32`).
- **TICK-002, 003** agree with RULES-SETTLE-001, 004, 005.
- **Builder calls** for everything in design §2 exist. The defaults (4096, 1024, one stage, verification off) are the engine's. A bad partition gives `NC-E-PARTITION`, 78.
- **RUN-049 to 055:** `validate_bytes` is public and returns the header with every field used. Slot 0 is at byte 4,096 of the image. It does not compare `slot_count` or profile with the run, so RUN-050 and RUN-051 are needed.
- **RUN-073, 074:** `select` returns exactly these two errors.
- **RUN-075 to 078:** observable at a `Source`. Restore does `seek(off-1)`, a pull of one record, `seek(off)`; a fresh start does `seek(0)` only.
- **RUN-081, 082:** the arithmetic is right. `ingress_record_offset` is the CHECKPOINT's index plus 1, hence records less one. `records_in` counts control records and dead letters.
- **RUN-086:** `last_epoch` is the restored epoch when nothing was committed.
- **Names shared with siblings:** `ingress.bin`, `ingress.manifest`, `sp.a`, `sp.b`, `egress.bin`, `dlq.bin`, `lock` agree. `command.lock` is a separate file of the proof leaf. Codes 64, 65, 66, 70, 74, 75 agree; code 2 is B1.
- **Form:** all ids unique, house form kept.

## Where I looked hardest, and what I did not check

Hardest: the start and outcome lines against `exec.rs`, `restore.rs`, `savepoint.rs` and `io.rs`; order of refusals; what the proof leaf expects of `start`.

Not checked: `rules-specs.md` beyond the lines named; `proof-design.md` §7 to §16 except §10; the core leaves' designs; whether the allocation lines are met by any particular code. Nothing was compiled or run. The statements on `flock`, `fcntl` and the panic hook are from general knowledge of Linux and Rust, not from a test here.
