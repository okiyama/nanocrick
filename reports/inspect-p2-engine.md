# Inspection: engine-design.md (`NC-GYM-CARD-ENGINE`), Phase 2

Counts: 4 BLOCKING, 17 NON-BLOCKING, 6 forks. Paths are relative to `~/projects/nanocrick-card-year`. "core" = `crates/nanocrick-core/src`, "engine" = the document under inspection. Nothing was built or run; everything below was read from source and documents.

## A. Findings

### BLOCKING

**B1. §5.4 "An untagged savepoint", §5.2, §1: an untagged image can be resumed over another stream, and is then relabelled as belonging to it.**
Construction: `A = 1000, C = 1, N = 256` gives `slot_count = 1 + 1000 × 259 = 259,001`; `A = 500, C = 1, N = 515` gives `1 + 500 × 518 = 259,001`. (Two streams with the *same* parameters and different openings work as well.) Stream X carries CHECKPOINT 1 before its first accepted TICK. Run X, kill it after that commit. Replace `ingress.bin` and `manifest` by Y's, where Y has a CHECKPOINT with the same epoch, position and timestamp.
- Steps 1 to 4 pass: Y's manifest and ingress agree with each other.
- Step 5 passes: same `slot_count`, profile and barrier timestamp, `run_tag = 0`.
- The engine's own checks pass (`core/restore.rs:23-48`: CRC, CHECKPOINT status, control zeros, epoch).
- X's opened accounts are now used under Y. The first accepted TICK writes Y's `RUN_TAG` (rules §6.1 step 1), so every later start accepts the mixed state as Y's own.

The same path admits different parameters, and a different rules version if manifest and program are both updated. §5.4 admits "the intake of another stream could go unnoticed", but it omits the relabelling and the changed parameters. It also contradicts §1 ("so that a savepoint cannot be resumed over another one") and §5.2 ("A savepoint therefore names its stream itself").
*Smallest fix that closes it:* before the first settlement the table is a pure function of the ingress prefix. For an image with `run_tag = 0`, step 5 therefore either (a) recomputes the prefix `0 .. ingress_record_offset` and requires equal slots, or (b) discards the image and starts from record 0. *Smallest fix that only makes the text true:* qualify §1 and §5.2 with "once a TICK has been accepted", and name both the relabelling and the equal-`slot_count` case in §5.4.

**B2. §5.1, §5.4 (and §4.2): no step ties the run constants given to the assembly function to the manifest.**
§5.1: the function "builds the pipeline from the run constants", which its caller supplies. Step 3 compares the manifest's slot plan with the one derived from the manifest's *own* parameters. Step 5 compares `slot_count`. No step says that the constants in use are the manifest's. A caller that passes `I = 5` where the manifest says 4, another `START_DAY`, or an `(A, N)` pair with equal `slot_count` passes all five steps. The image then carries the correct `RUN_TAG` over wrong decisions. §4.2 asserts "fixed for the run by its manifest (§5.2)", but §5.2 contains no such rule. Step 1 adds to the doubt, because it range-checks "parameters" before step 2 has found a manifest.
*Fix:* state in §5.1 that `A, START_DAY, DAYS, N, I, C, RUN_TAG` are obtained only by parsing the manifest and that no other source is accepted (or add "the constants equal the manifest's, else 64" to step 3). Limit step 1 to topology and command-line values, and give out-of-range manifest parameters exit 65 in step 3.

**B3. §5.1 against §5.4: whether the start checks are inside the assembly function, and through what they read, is not stated. The two readings build different things.**
§5.1 takes `Source`, `Sink` and `Storage` as seams, says simulated ones may be passed, and says there is "no second way to build the pipeline". §5.4 says "a start and a resume are the same call" and that the checks run "before the engine is given anything to write", but its steps are about files (`manifest`, `ingress.bin`, images).
- *Checks inside, on paths:* a run over `SimSource`/`SimStorage` (`crates/nanocrick-dst/src/io.rs:25`, `storage.rs:114`) has no such files. Step 2 fails it, or step 5 looks on the real disk, sees no image and silently skips the check.
- *Checks outside, in a separate function:* the assembly function is an unguarded entry point, and "what is attacked is what runs" does not cover the guards. `proof-design.md` §10 needs exactly this for its raw runs ("assembled without this leaf's guards").

The builder also takes `Storage` by value (`core/pipeline/mod.rs:616`), so a check through the same storage must run before it is handed over.
*Fix:* name two functions, for example `check_start(dir | seams) -> Result<StartPoint>` and `assemble(constants, topology, seams) -> Result<Pipeline>`, say which one `run` calls in which order, and say whether step 5 reads through the caller's `Storage` or only the file system.

**B4. §5.1, §2: the assembly interface cannot serve uses the proof leaf describes.** "There is no second way to build the pipeline", yet the listed inputs lack:
- `stop_at_epoch` (`core/pipeline/mod.rs:603`), which `proof-design.md` §5.6 uses to prepare its run directories. §2's table of builder calls omits it too. §5.5 would also count such a run as failed, since it does not stop at END_OF_STREAM;
- a wrapper for operators. `proof-design.md` §1 principle 5 lists `Operator` among the seams, and P2(a) and P4 in §12.3 time from the first operator's entry;
- the savepoint base path. §2 fixes it to `<dir>/sp`, but §5.1 passes no directory.

*Fix:* add an optional `stop_at_epoch`, an optional operator wrapper and the savepoint base to §5.1. Say in §5.5 that a run stopped by `stop_at_epoch` is judged by `StopAtEpoch(e)` instead.

### NON-BLOCKING

**N1. §5.2, first sentence: what restore compares is misstated.** The CHECKPOINT is verified at `ingress_record_offset − 1`, not "at the resume offset" (`core/restore.rs:35-44`, `NC-CORE-STATE-036`). Restore also refuses an ingress shorter than the offset and sinks shorter than their committed counts (`restore.rs:29`, `:57-62`, `NC-CORE-STATE-037`). *Fix:* "at the record before the resume offset", and add the two length checks.

**N2. §5.4 step 5: the record at `ingress_record_offset − 1` may not exist.** An image copied from a longer stream has an offset past this ingress. A crafted valid image can hold offset 0, which underflows. Nothing says which exit applies, so an implementer may produce a panic (70) or a read error (74). *Fix:* "an offset of 0 or beyond the ingress fails this step".

**N3. §5.4 step 5: two valid images with equal epochs.** "The newest valid image" is undefined there. The engine refuses with `NC-E-INVARIANT`, exit 70 (`core/savepoint.rs:530-531`, `NC-CORE-STATE-033`), and the document never mentions it. *Fix:* leave this case to the engine, as already done for "none is valid", and name exit 70.

**N4. §5.4 step 5 checks only the newest image; the engine selects again.** If the newest image becomes unreadable or invalid between the check and the engine's scan, the engine falls back to the older one, whose tag nobody checked. A second process on the same directory has the same effect, and this document requires no lock (`proof-design.md` §2.1 has one). *Fix:* apply the tag check to every valid image, not only the newest, and refer to the lock.

**N5. §5.4 "leaves every file as it was".** `FileSink::open` creates a missing file at once (`core/pipeline/io.rs:102-106`). If the caller builds the sinks before the checks, a refused run leaves empty `egress.bin` and `dlq.bin` behind. *Fix:* require `FileSink::open_lazy` (`io.rs:113`) or sinks built after step 5. Also, on the "none is valid" path the engine deletes stale `sp.a.tmp`/`sp.b.tmp` before refusing (`core/savepoint.rs:827-835`). "Sinks untouched" is right; "every file" is not.

**N6. §5.4, §5.5: the source of the resume point is not given.** `RunReport` has no restored epoch and no resume offset (`core/pipeline/mod.rs:429-446`); `last_epoch` equals the restored epoch only when nothing was committed. If the values are copied from step 5's own reading, the report states what *should* have been resumed. It then cannot do what §5.4 claims, namely tell a replay from record 0 apart from a real resume. *Fix:* say the resume record is observed at the source (the last `seek` before the first processing `pull`), or cross-checked as `total records − records_in`.

**N7. "Resume point" is used but not defined.** `card-year-design.md` §7 names engine §5 as the owner of the term. §5.5 uses it without a definition. *Fix:* one sentence: the epoch and the index of the first record processed.

**N8. §5.4 step 1 and §5.6: exit code of a bad partition.** Step 1 gives 64 for a topology out of range. The engine gives 78 for a partition that does not sum to 3 (`mod.rs:668-669`) and 64 for bad batch or ring sizes (`:636-641`). *Fix:* say whether step 1 checks the partition (64) or leaves it to `build()` (78).

**N9. §3.3 "a repeated leg is recognised from `legs` and `decision_log` alone" is incomplete.** Rules §5.2 row 1 recognises an `AUTH_DECIDE` repeated in a later window by `n < window_base`, because the log has been cleared by then. An implementer who follows the sentence literally would give a second answer. The byte (`2..4`) lies in the issuer's mask, so ownership is unaffected. *Fix:* add `window_base`.

**N10. §3.1 "reads the record and the id plan".** Check 2 of rules §3.4 also needs `OPEN_NS` and `END_NS`. *Fix:* "the record and the run constants".

**N11. §4.3 "all of WORLD, LEDGER and STATEMENT".** Taken literally this includes WORLD `32..64`, LEDGER `28..64` and STATEMENT `41..64`, which are reserved and zero at all times (rules §4, V13). The same holds for APPROVAL byte 51 and AUTH `6..8` (the latter correctly not listed). *Fix:* "every non-reserved byte of".

**N12. §4.3: only one of two table bounds is asserted.** The reason given for asserting `cycles_closed < C` ("not write into the next account's slot") applies equally to window close, which writes `response` for request numbers `window_base .. window_next − 1`. A `window_next > N` would write into the next account's block. *Fix:* also assert `window_base <= window_next <= N`.

**N13. §4: behaviour when the table and the constants disagree at a TICK is unstated.** If WORLD already holds a non-zero tag other than `RUN_TAG`, rules §6.1 step 1 overwrites it silently. *Fix:* one sentence: step 5 is the only guard and the handler does not compare, or the handler asserts.

**N14. §4.2 "It keeps no variable between calls" against §4.1's later index.** The index is memory kept between calls. The conditions in §4.1 agree with `NC-CORE-RT-083`, which allows derived memory equal to a rebuild. The rustdoc of `TickHandler` is stricter ("rebuilds from the table on every call", `mod.rs:350-356`). *Fix:* "The slice's handler keeps no variable", and cite `NC-CORE-RT-083` in §4.1 as what permits the index.

**N15. §5.4 step 5: how the image is read is not described.** The engine's selection (`scan`, `select`) is private (`savepoint.rs:505`, `:518`), and `verify` and `validate_bytes` return only the header (`:236`, `:399`). Slot 0 is file bytes `4096..4160`. *Fix:* name the route: read each file once, `savepoint::validate_bytes`, greatest `epoch_id`, slot 0 at byte 4096. A second read of the file for slot 0 would be a race.

**N16. The sinks are not bound to the savepoint.** Another run's `egress.bin` of at least the committed length passes every step and is cut and continued. With both images deleted, the engine starts afresh and cuts the sinks to zero (`savepoint.rs:848-850`, `restore.rs:56`). The proof leaf covers both (its N2 and N4), but §5.2 reads as if the directory were bound as a whole. *Fix:* one sentence in §5.2 on what the tag does not cover.

**N17. File name and exit codes against the siblings.** This document names the file `manifest`; world §5.4 and proof §2.1 name it `ingress.manifest` (`NAME.manifest`). §5.6 has no code 2, which proof §2 defines for the same binary. Only the names matter here, since §5.3 is an interface. *Fix:* one name in all three; say in §5.6 that the table covers `run` only.

## B. Forks (both readings, no choice made)

| # | Where | Reading 1 | Reading 2 |
|---|---|---|---|
| F1 | §5.1/§5.4 (B3) | The assembly function performs the five checks | The checks are a separate step and the function builds an unguarded pipeline |
| F2 | §5.1 "a wrapper for the tick handler can be passed" | A function from `Settlement` to some `TickHandler`, applied inside | A finished handler that replaces `Settlement`, which would let a caller drop settlement |
| F3 | §5.1 "builds the pipeline" | Returns a `Pipeline`; the caller runs it and applies §5.5 | Builds, runs, applies §5.5 and returns a result |
| F4 | §5.4 "The run reports whether it started fresh or resumed" | A value returned to the caller | A line printed by the command (proof §4 prints `start …`) |
| F5 | §5.5 "the run counts as failed" | The library returns an error that carries code 1 | The library returns success plus a verdict and the binary maps it to 1 |
| F6 | §5.4 step 1 "Parameters" (B2) | Command-line or caller values, exit 64 | The manifest's parameters, although the manifest is read only in steps 2 and 3 |

## C. Rules walked through the design

| Rule | Result |
|---|---|
| §3.4 checks 1 to 9 | All computable at index 0 from the record and run constants. `card.edge` needs no slot. `REJECT` never has to come from index 1 or 2 |
| §3.5 output forms | Dead letters are built from the untouched original (`exec.rs:290`). Egress zeroes `op_scratch` before the CRC (`forms.rs`), so the network's byte 1 does not leak and the rules' "byte for byte" holds |
| §5.1 ACCOUNT_OPEN | Bytes 0, 1, 8..16, 24..28: inside the issuer mask |
| §5.2, §5.3 AUTH_DECIDE | Reads 0, 2..4, 4..6, 8..16, 16..24, 28..32 and `op_scratch[1]`; writes 4..6, 16..24, 28..32: inside the mask. Every input of the credit decision is in the issuer zone |
| §5.4, §5.5 legs on APPROVAL | Bytes 0, 2..24: inside the mask |
| Test order (route, open, funds) | Preserved: the network only records its result, the issuer applies it first |
| §6.1 to §6.4 through the handler | `StateTable::slot` gives a ref that owns every byte, so every write is reachable. AUTH `2..4` and `8..32` without `credit_limit`, APPROVAL `48..64`: complete. Overstated only as in N11 |
| Slot 0 written by a record | Not possible: `domain_id = 0` fails check 4 at the edge, so only the handler writes `run_tag` |

## D. Attempts to pass the five steps with the wrong run

| Attempt | Result |
|---|---|
| Tagged image, other stream | Refused by the tag |
| Tagged image, ingress edited, manifest rewritten to match | Refused: the tag is a hash of the manifest |
| Tagged image, manifest edited only (parameters, rules version, white space) | Refused by step 3 or the tag |
| Tagged image, old manifest, program with another rules version | Refused by step 3 |
| Tagged image, caller's constants differ from the manifest | **Passes** (B2) |
| Untagged image, other stream, parameters or rules version | **Passes** when `slot_count` and the CHECKPOINT agree (B1) |
| Images of two runs, newest is this run's | Passes correctly; the other is overwritten by the next commit. Unsafe only in the race of N4 |
| Images of two runs, newest is the other run's | Refused |
| Crash between the checks and the engine's restore | Harmless: the checks write nothing, and the next start repeats them |
| Other run's sinks beside a right image | **Passes** (N16) |

## E. Engine claims

| Claim | Verdict |
|---|---|
| `0x0000_00FF_0000_0000` is bytes 32..40; `0x0000_0000_FFFF_FFFF` is bytes 0..32 | CONFIRMED, bit i = byte i: `mod.rs:74`, `:157`; `abi-design.md` §9 |
| An operator may own no slot byte and no scratch byte | CONFIRMED: `build()` checks only overlap and scratch position, `mod.rs:689-698`; used in `conformance/runner/tests/chain_index.rs:17` |
| Byte 1 may be owned at index 1 while index 0 owns none | CONFIRMED: `mod.rs:690` permits bit k only at index k and requires none |
| Disjoint masks checked at construction (`RT-001`) | CONFIRMED: `mod.rs:693-697`, exit 78 |
| `REJECT` at index 0 only, `EMIT` at the last only, `DROP` and `PASS` anywhere | CONFIRMED: `mod.rs:28-37`; misuse is exit 70. `PASS` from the last operator counts as dropped, `exec.rs:284` |
| `REJECT` before any write; dead letter with index 0, reason 11 (`ABI-053`) | CONFIRMED: `exec.rs:267`, `:289-292`. The write check runs only under ownership verification |
| Ownership verification reports writes to `40..64` | CONFIRMED for every partition: unowned bytes are always in the check mask, `exec.rs:153`. It sees neither reads nor other slots |
| Operator masks do not apply to the handler | CONFIRMED: `mod.rs:94` gives all bytes; the handler call at `exec.rs:528-540` has no ownership check |
| Handler runs once per valid TICK, after all earlier records and before any later (`RT-027`) | CONFIRMED: `exec.rs:366-369`, `:528-543`, `:621-628` |
| Handler panic: exit 70, no commit (`RT-028`) | CONFIRMED: `exec.rs:534-537`, `NC-E-INVARIANT` |
| Whole table marked dirty after every call; a commit after a TICK writes and hashes all | CONFIRMED: `exec.rs:539`; `savepoint.rs:908-915` marks both files, so the following commit to the other file is full as well (`STATE-006`) |
| `RT-083` requires a function of the TICK and the table | CONFIRMED; it also allows the handler's own snapshots and derived memory equal to a rebuild |
| Restore compares only `slot_count` and `profile_id` of the image | CONFIRMED: `savepoint.rs:852` |
| Restore checks a CHECKPOINT "at the resume offset" | FALSE: at the offset minus 1, plus length checks (N1) |
| `barrier_timestamp_ns` is not compared by the engine | CONFIRMED: `restore.rs:11-13`, `:23-48`. It is written from the CHECKPOINT record, `exec.rs:511` |
| Order: validate, pick greatest epoch, check ingress, truncate sinks | CONFIRMED: `exec.rs:691-701`; `RT-075`, `STATE-076` |
| No valid image: `NC-E-SAVEPOINT-INVALID`, exit 65, sinks untouched | CONFIRMED: `savepoint.rs:526`; `STATE-032`, `STATE-076` |
| A program can find, validate and read an image before building a pipeline | CONFIRMED, through public `savepoint::validate_bytes` or `verify` (header with all fields named) plus its own read of bytes 4096..4160; or `Store::open_with`, which loads a whole table and deletes `.tmp` files. No public function returns "newest valid" without side effects (N15) |
| The host accepts a record without a CRC, control records included | CONFIRMED: `validate.rs`, `crc_ok` |
| End of input never commits (`STATE-024`) | CONFIRMED: `exec.rs:491-495`, `:545-548` |
| Restore under any partition, batch, ring (`RT-070`, `STATE-069`); unclaimed bytes accepted (`STATE-070`) | CONFIRMED |
| Default `apply_batch` need not be overridden | CONFIRMED: `mod.rs:331-347` |
| `apply_batch` lets a release build reach other slots, unmarked as dirty | CONFIRMED: `state.rs:129`; only the record's own page is marked, `exec.rs:187` |
| A release build can read unowned bytes and rewrite a record | CONFIRMED: `RT-038` is debug only; `exec.rs:283`, `:286` carry the operator's copy on |
| Exit codes 64, 65, 66, 70, 74, 78 | CONFIRMED: `core/lib.rs`, `exit_code_of`. Code 1 is not an engine code, as the document says |
| Cited ids `ABI-020..031, 053, 057, 072, 073`; `RT-001, 012, 013, 027, 028, 030, 033, 038, 070, 083`; `STATE-024, 069, 070` | All exist and say what they are cited for. `ABI-057` is `[D]`, consistent with its use as a request. `RT-013` and `RT-038` detect violations and do not forbid them; the prohibition is the purity contract, cited beside them |

## F. Form

Reads cold; no requirement lines with status markers; no measured numbers; decisions carry a rejected alternative and a reason. No finding.

## G. Where I looked hardest, and what I did not check

I looked hardest at the binding (§5.2, §5.4) and at each engine statement against `pipeline/exec.rs`, `savepoint.rs` and `restore.rs`, then at the byte ownership of every intake rule. I did not build or run anything, did not test the `slot_count` collision of B1 on a real pair of streams, and did not read `zoo/petri`, `slack.rs` or the quickstart example (ants only through a search). World and proof were read only where this document is their interface.
