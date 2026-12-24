---
parent: card-year
prefix: NC-GYM-CARD-ENGINE
---

# engine — The Card Year on nanocrick (`NC-GYM-CARD-ENGINE`)

Parent: `docs/intent/gym/card-year/card-year-design.md`
Depends on: `NC-GYM-CARD-RULES` (records, slots, rules), `NC-GYM-CARD-WORLD` (stream and manifest), `NC-CORE-ABI`, `NC-CORE-STATE`, `NC-CORE-RT`
Specs: `engine-specs.md`
Targets: `gym/card-year/src/ops/`, `gym/card-year/src/settle/`, `gym/card-year/src/run/` (modules `ops`, `settle`, `run` of package `nc-gym-card`)

## 1. Context and Design Philosophy

This leaf runs the rules of `../rules/rules-design.md` as one nanocrick pipeline. It decides which operator performs which part of intake, which slot bytes each one owns, how settlement runs inside the engine's tick handler, how the pipeline is assembled, how a run is tied to its stream so that a savepoint is never resumed over another one, and what a finished run must show. What a record means is the rules leaf's; when this document and the rules differ, the rules hold.

- **Public API only.** The card year uses the published interface of the nanocrick crates and changes nothing in `crates/`. What it lacks is listed in §8.
- **The contract, not the implementation.** The engine lets a release build reach other slots through `apply_batch(&StateTable)`, read bytes an operator does not own and rewrite a record. The operators do none of these (`NC-CORE-RT-013`, `NC-CORE-RT-038`; purity contract, `abi-design.md` §9).
- **Nothing outside the table matters.** Operators and the handler hold run constants. Any other memory is scratch that a restart may lose.

## 2. Pipeline

```
FileSource ─► host validation ─► card.edge ─► card.network ─► card.issuer ─► egress.bin
 ingress.bin        │                │                             │
                    └── dlq.bin ◄────┘                        slot table ◄──► settlement (TickHandler)
                                                                   │
                                                              CHECKPOINT ─► sp.a / sp.b
```

| Builder call | Value |
|---|---|
| `layout`, `profile` | `0xA0`, `0x8020` |
| `slot_count` | the id plan's (`rules-design.md` §2.4) |
| `operators` | `[card.edge, card.network, card.issuer]` |
| `partition` | any composition of 3: `3`, `2,1`, `1,2`, `1,1,1`; default `3` |
| `batch_size`, `ring_capacity`, `verify_ownership` | the caller's; the engine's defaults otherwise |
| `tick_handler` | `Settlement` (§4) |
| `source`, `sink`, `dlq`, `storage` | the caller's (§5.1) |
| `savepoint` | the caller's base path; `<dir>/sp` in a run directory (§5.3) |
| `stop_at_epoch` | the caller's; none otherwise |

## 3. Operators

Each operator declares ABI version 1, layout `0xA0` and profile `0x8020`. It holds only read-only run constants.

| Index | Operator | Owned slot bytes | Mask | Scratch | Verdicts |
|---|---|---|---|---|---|
| 0 | `card.edge` | none | `0x0000_0000_0000_0000` | none | `REJECT`, `PASS` |
| 1 | `card.network` | `32..40` | `0x0000_00FF_0000_0000` | byte 1 | `PASS` |
| 2 | `card.issuer` | `0..32` | `0x0000_0000_FFFF_FFFF` | none | `EMIT`, `DROP` |

A mask holds for every slot of the table, whatever the slot's kind, so the masks follow the zoning that AUTH and APPROVAL share (`rules-design.md` §4.1). They are pairwise disjoint, which pipeline construction checks (`NC-CORE-RT-001`). Bytes `40..64` belong to no operator: `40..48` are slack for an operator added later, `48..64` are settlement's in APPROVAL and held in AUTH. Ownership verification therefore reports any operator that writes there.

### 3.1 `card.edge`

Applies the application checks of `rules-design.md` §3.4 and nothing else. It returns `REJECT` when one fails and `PASS` otherwise. It reads the record and the run constants, never a slot, and writes nothing. That satisfies the rule that a rejection precedes every write (`NC-CORE-ABI-053`), and it means the later operators see only well addressed legs.

The checks need no division: the block of account `a = account_slot − 1` starts at `approval(a, 0)`, and the leg is well addressed when `approval_slot` lies in the `N` slots from there.

### 3.2 `card.network`

On `AUTH_DECIDE` it compares `issuer` with the account's issuer and writes the result to `op_scratch[1]`: 1 when they agree, 2 when they do not. On every other kind it writes nothing. It always returns `PASS`.

It neither reads nor writes its slot bytes in the slice. The mask is declared now so that stand-in counters arrive without changing any operator's ownership.

### 3.3 `card.issuer`

Performs all slot writes of intake.

| Kind | Does | Verdict |
|---|---|---|
| `ACCOUNT_OPEN` | `rules-design.md` §5.1 | `DROP` |
| `AUTH_DECIDE` | §5.2 and §5.3 there, taking test 1 of the decision from `op_scratch[1]` | `EMIT` when approved, else `DROP` |
| `AUTH_RECORD` | §5.4 there | `DROP` |
| `CLEARING` | §5.5 there | `DROP` |

Test 1 passes when `op_scratch[1]` is 1 and fails on any other value. The issuer does not look at the `issuer` field itself.

It reads only bytes `0..32` of the slot. The rules place every input of the credit decision there, including `open_to_buy`, which settlement writes. The issuer never needs a byte of the settlement zone, which is why a repeated leg is recognised from `legs`, `decision_log` and `window_base` alone. `window_base` is needed for a leg repeated in a later window, when the log has already been cleared.

It is the last operator, the only one that may emit. An operator added later goes between the network and the issuer, so that index 0 keeps the right to reject, the last index the right to emit, and the network its scratch byte 1.

### 3.4 Obligations of all three

- **No use of `OpCtx.epoch_id`.** It would make a decision depend on where CHECKPOINTs stand.
- **Record bytes are read-only** except the owned scratch byte. The egress record is the approved leg itself (`rules-design.md` §3.5).
- **`apply` only.** The default `apply_batch` is not overridden.
- **Wrapping arithmetic** (`NC-CORE-RT-030`). The bounds of `rules-design.md` §2.3 keep every sum clear of a wrap. The explicit wrapping operations keep debug and release builds alike if a bound is ever wrong.
- **No allocation** per record (`NC-CORE-RT-033`).

## 4. Settlement

`Settlement` implements `TickHandler`. The runtime calls it once per valid TICK, after every earlier record has passed every operator and before any later one is processed (`NC-CORE-RT-027`). It performs `rules-design.md` §6 in the order written there.

### 4.1 Finding the work

The slice scans. At an effective TICK the handler visits the accounts in ascending order. For each it closes the window, then walks the account's block of `N` approval slots once, applying the confirm and post rules and accumulating into the account's LEDGER slot. Cycle closes and the open-to-buy pass follow. AUTH, LEDGER and the approval block of an account are contiguous ranges, so the scan is three forward walks. An ignored TICK touches slot 0 only.

The scan is the definition of correct work finding. A later index of the approvals that need settlement may replace it, since `NC-CORE-RT-083` permits memory that equals what a rebuild from the table would give. The conditions are:

- its content equals what a scan of the table at the start of the call would give;
- it is rebuilt by a scan at the handler's first call in a process, which covers a restore;
- hints from the source about which slots were addressed may decide only when an entry is refreshed, never what it holds;
- a test runs both and compares every slot after every TICK.

They become requirements in the change that introduces an index.

### 4.2 Determinism and continuity

`NC-CORE-RT-083` requires the handler's writes to be a function of the TICK and the table. `Settlement` meets it this way:

| Input | Where it is |
|---|---|
| `S` | the TICK's `timestamp_ns`. The tick id is not used |
| the previous effective TICK, counters | WORLD slot |
| every other quantity | the slots |
| `A`, `START_DAY`, `DAYS`, `N`, `I`, `C`, `RUN_TAG` | constants taken from the manifest at construction (§5.1) |

The slice's handler keeps no variable between calls. After a restore the WORLD slot says which TICK was last, so replayed TICKs repeat the interrupted run exactly. A TICK already contained in the savepoint is never replayed, because the resume offset lies after it.

The handler writes `RUN_TAG` without comparing it with the tag it finds. Whether the table belongs to the run is settled before the pipeline starts (§5.4), when a refusal still changes nothing.

### 4.3 What the handler may touch

It reads and writes any slot through `StateTable`; operator masks do not apply to it. By the rules it writes these bytes: every non-reserved byte of WORLD, LEDGER and STATEMENT; AUTH `2..4` (`window_base`) and `8..32` except `credit_limit`; the non-reserved bytes of APPROVAL `48..64`. It allocates nothing, reads no clock and performs no I/O.

A panic ends the run with exit 70 and no commit (`NC-CORE-RT-028`). The handler asserts two bounds in every build: `window_base <= window_next <= N` before it writes a response, and `cycles_closed < C` before it writes a statement. A broken bound must stop the run, not write into the next account's slots.

### 4.4 Cost that follows from the design

After every handler call the runtime marks the whole table dirty, whatever the handler wrote. In a well-formed stream every CHECKPOINT follows a TICK, so every commit writes and hashes the full table. This is measured in `gym/card-year/RESULTS.md` and is the subject of request 3 in §8.

## 5. Running

### 5.1 Assembly

Three library functions, each usable alone:

| Function | Takes | Does |
|---|---|---|
| `assemble` | a parsed manifest, a topology, the savepoint base, the seams, options | Builds the pipeline and returns it. It opens no file, checks no file and takes no lock |
| `check_images` | a `Storage`, the savepoint base, a parsed manifest, a `Source` over the ingress | The image check of §5.4, step 7 |
| `start` | a run directory, a topology, wrappers, options, expected values (§5.5) | Runs a run directory: lock, start checks, file seams, the caller's wrappers, `assemble`, the run, the end checks. Returns the outcome |

- **Topology**: partition, batch size, ring capacity, ownership verification.
- **Seams**: `Source`, two `Sink`s (egress and dead letters) and `Storage`. `start` makes `FileSource`, two `FileSink`s and `FsStorage`, and a wrapper is a function from one of them to a seam of the same kind. A seam without a wrapper is used as it is.
- **Options**, all absent by default: `stop_at_epoch`; an operator wrapper, a function from a chain index and its operator to an operator; a tick wrapper, a function from `Settlement` to a `TickHandler`. `assemble` applies the wrappers itself. A caller can therefore observe settlement and has no way to hand over a finished handler in its place.

**The run constants have one source.** `A`, `START_DAY`, `DAYS`, `N`, `I`, `C` and `RUN_TAG` are obtained only from the parsed manifest. No function takes them separately, so a run cannot decide under constants its manifest does not name.

**Which one to call.** `start` is the only way a run directory is run. Simulated runs, attacks on the bare engine and tests call `assemble` with seams of their own, and `check_images` first when they want the same guard. Every pipeline is built by `assemble`, so what is attacked is what runs.

### 5.2 Binding a run to its stream

Restore compares `slot_count` and `profile_id`. It checks that the record before the resume offset is the CHECKPOINT of the image's epoch, that the ingress reaches the offset, and that each sink holds at least its committed number of records. Another stream with the same barriers passes. The card year closes the gap in three links:

1. **Stream to manifest.** The manifest holds the length and SHA-256 of the ingress file and every run parameter (`../world/world-design.md` §6).
2. **Manifest to run.** `RUN_TAG` is the first 8 bytes of the SHA-256 of the manifest file, read as a little-endian `u64`; the value 0 is replaced by 1. A manifest has one text form, so a parsed manifest determines the bytes that are hashed.
3. **Run to savepoint.** Settlement writes `RUN_TAG` into the WORLD slot at every accepted TICK. The tag is part of the slot region, so the savepoint's Merkle root covers it.

From the first accepted TICK on, a savepoint names its stream itself, wherever its files are copied. An image committed before that holds the tag 0 and is never resumed (§5.4).

Control records carry CRCs, but the host accepts one without. A CHECKPOINT damaged after the manifest was written cannot get past link 1, whether or not it still has its CRC flag.

**What the tag does not cover.** It says nothing about the sinks. Restore compares only their lengths, so a changed byte in the committed part of `egress.bin` or `dlq.bin`, or another run's file of sufficient length, is continued without an error. `start` does not look for this. The proof leaf's verification of a finished run, by its digest against a clean run and by comparison with the oracle, is what detects it.

### 5.3 The run directory

| File | Content |
|---|---|
| `ingress.bin`, `ingress.manifest` | the stream and its manifest, complete before a run starts |
| `sp.a`, `sp.b` | the savepoint pair |
| `egress.bin`, `dlq.bin` | the sinks |
| `lock` | empty; locked while a run is in progress (§5.4) |

The sinks stay beside the savepoint. `FileSink` never syncs its parent directory, and the engine syncs the savepoint's directory only when it creates an image, so sinks elsewhere could lose their names in a power cut after a savepoint has counted their records.

`../proof/proof-design.md` adds its own files to the directory and owns the command line.

### 5.4 Start and resume

A start and a resume are the same call. `start` performs these steps in order. A failure at any of them ends the run before the engine is given anything to write and leaves every file as it was; the one file a refused start may add is an empty `lock`.

| Step | Check | Exit on failure |
|---|---|---|
| 1 | The run directory exists | 66 |
| | An exclusive, non-blocking lock on `lock`, created if missing, is obtained | 75 when another holder has it, 74 on any other failure |
| 2 | The topology and options are in range: a partition of the three operators, a batch size and ring capacity the engine accepts, a `stop_at_epoch` other than 0 | 64 |
| 3 | `ingress.manifest` and `ingress.bin` exist | 66 |
| 4 | The manifest parses, its rules version is this program's, its parameters are ones `rules-design.md` §2 accepts, and its slot plan equals the one §2.4 there derives from them | 65 |
| 5 | The length and SHA-256 of `ingress.bin` equal the manifest's | 65 |
| 6 | `ingress.bin` is a whole number of records, and the `status_flag`s of the last two are CHECKPOINT and END_OF_STREAM | 65 |
| 7 | Every valid savepoint image belongs to this run (below) | 65 |

A read that fails for another reason than a missing file ends the start with 74.

**The lock.** The engine takes none. Two processes on one directory each append to the sinks and count only their own records, and the damage can outlast both. `start` holds the lock from step 1 until it returns. The kernel releases it when the process dies, so a kill leaves nothing to clean up, and the file is never removed.

**The end of the stream (step 6).** The engine never commits at the end of the input. Records after the last CHECKPOINT would reach egress and no savepoint. The rules define the outcome of such a stream, and `assemble` runs it; `start` refuses it, because its export would not cover its egress. The step looks at `status_flag` alone. A last CHECKPOINT that the host rejects is found at the end of the run (§5.5).

**The images (step 7).** `check_images` reads each image file once through the `Storage` it is given, validates those bytes with `savepoint::validate_bytes`, and takes slot 0 from the same bytes. For every valid image, the older one included, these must hold:

- `slot_count` and profile are this run's;
- `ingress_record_offset` lies in `1 ..=` the number of ingress records, and the record before it has the header's `barrier_timestamp_ns` as its `timestamp_ns`;
- `WORLD.run_tag` is `RUN_TAG`.

Checking both images leaves nothing unchecked for the engine to fall back on. No image, or none that is valid, passes the step: with no image file the run starts fresh, and when files exist and none is valid the engine refuses (`NC-E-SAVEPOINT-INVALID`, exit 65). It also refuses two valid images of one epoch (`NC-E-INVARIANT`, exit 70). In both refusals the engine leaves the sinks' content as it was. `start` runs the step on the plain file seams, before the caller's wrappers are applied, so a wrapper sees only what the engine does.

**An untagged image is refused.** `run_tag` is 0 in an image committed before the first accepted TICK. Nothing in it shows which stream it came from: another stream, even one with other parameters and the same `slot_count`, could be continued on it, and the next TICK would label the mixture as this run's. The message names the recovery: remove `sp.a` and `sp.b`, together with the record of commits that the proof leaf keeps beside them, and the run starts from the first record. The consequence is that a stream that commits before its first accepted TICK cannot be resumed while an image from before that TICK exists. No well-formed stream does this.

**The sinks.** After step 7, `start` creates `egress.bin` and `dlq.bin` where they are missing and syncs the run directory once, before the engine processes a record. Their names are then durable before a savepoint counts their records. What a power cut can still do is listed as not closed in `../proof/proof-design.md` §13.2.

**The resume point** is the epoch a run starts from and the index of the first record it processes: epoch 0 and record 0 for a fresh start. `start` observes it at the source, as the engine uses it and not as step 7 would predict it. The first record is the target of the last `seek` before the first pull of processing. The epoch is the `sequence_id` of the CHECKPOINT that restore read just before that `seek`, or 0 when it read none. A run that recovered by replaying from the first record produces the same outputs as one that used its savepoint; the resume point tells them apart.

### 5.5 End of a run

`start` returns an outcome: the engine's `RunReport`, whether the run started fresh or resumed, the resume point, and a verdict. The verdict is a pass, or the list of the end checks that failed, each with the value required and the value found. A failed check is not an error of the call, since the engine did finish; the command turns it into exit 1. Printing is the proof leaf's.

**Checks that need no expectation**, for a run without `stop_at_epoch`:

- the run stopped at END_OF_STREAM;
- the first record processed plus `records_in` equals the number of records in `ingress.bin`. An accepted END_OF_STREAM in the middle of a stream fails this; the engine alone returns success and never reads the rest;
- `ingress_record_offset` of the newest valid image equals the number of records less one, so the last commit covers everything before the final END_OF_STREAM. A run directory without a valid image fails this check.

A run given `stop_at_epoch` `e` is judged instead by its stop reason, which must be `StopAtEpoch(g)` with `g >= e`. In a well-formed stream `g = e`.

**Checks against expected values.** The caller may pass the last epoch, the number of egress records and the number of dead letters it expects. Each value given is compared with `last_epoch` of the report or with the number of records the sink holds at the end; a value not given is not checked. Which values to expect, and from what source, is the proof leaf's decision.

**An epoch number that jumps ahead.** The host accepts a CHECKPOINT with any `sequence_id` above the last one, provided its CRC is valid or absent. After a jump, to 2^63 for example, every later CHECKPOINT is dead-lettered with reason 9 (`rules-design.md` §3.3) and nothing is committed again, while the engine returns success. The outputs stay right; what is lost is durability for the rest of the stream, on every restart. This leaf does not prevent it. The check on the newest image's offset fails when a CHECKPOINT follows the jump, and the expected last epoch exposes the jump in every case.

### 5.6 Exit codes

The codes of a run. `../proof/proof-design.md` §2 adds code 2 for its attack suites.

| Code | Meaning |
|---|---|
| 0 | the run completed and its verdict is a pass |
| 1 | the engine returned success and a check on its result failed |
| 64 | usage: topology or options |
| 65 | manifest, ingress or savepoint invalid, or not of this run; engine data errors |
| 66 | input missing |
| 70 | invariant or operator protocol violated, or a panic |
| 74 | I/O |
| 75 | another process holds the run directory |
| 78 | configuration refused by the engine |

An engine error ends the process with the code the engine assigns to it. A bad partition is 64 from `start` and the engine's 78 from `assemble`, which leaves it to the pipeline builder.

## 6. Engine Contract Relied On

| Contract point | Used for |
|---|---|
| Host validation order and dead-letter form (`NC-CORE-ABI-020` to `031`) | `rules-design.md` §3.3 and §3.5 are met by the host |
| Application layouts are opaque and carried unchanged (`NC-CORE-ABI-072`, `073`) | payload fields in egress |
| `REJECT` at index 0 before any write (`NC-CORE-ABI-053`) | `card.edge` |
| Disjoint masks checked at construction (`NC-CORE-RT-001`) | §3 |
| Egress and dead letters in ingress order from one stage (`NC-CORE-RT-012`) | both files are predictable record by record |
| Drain before and exclusive run during a handled TICK (`NC-CORE-RT-027`) | settlement sees whole windows |
| Handler purity (`NC-CORE-RT-083`) | §4.2 |
| End of input never commits (`NC-CORE-STATE-024`) | the check on the stream's end (§5.4) |
| No valid image is refused with the sinks untouched (`NC-CORE-STATE-032`, `NC-CORE-STATE-076`) | step 7 leaves that refusal to the engine |
| Restore under any partition, batch size and ring capacity (`NC-CORE-RT-070`, `NC-CORE-STATE-069`) | a killed run may resume in another topology |
| Restore accepts unclaimed bytes as they are (`NC-CORE-STATE-070`) | an operator can later claim `40..48` |

## 7. Decisions & Alternatives

| Decision | Chosen | Rejected | Why |
|---|---|---|---|
| **Where cross-slot work runs** | The tick handler | Operators reaching other slots through `apply_batch` and marking the table dirty | See `../decisions/intake-and-settlement.md`. That route breaks the purity contract, and ownership verification cannot see it. |
| **Number of operators in the slice** | Three | One operator for all of intake | Rejecting, routing and deciding have different rights and will change separately. Three stages also give the topology attacks something to split. Given up: two more calls per leg. |
| **Slot ownership of `card.edge`** | None | A share of the slot for a leg counter | The first operator then cannot write before it rejects, by construction. |
| **`card.network` mask in the slice** | Declared, unused | Declared when stand-in arrives | Ownership stays the same when the first stand-in byte is written. |
| **Route result** | `op_scratch[1]` | The issuer repeating the check | It is the engine's channel between operators, and stand-in will use it the same way. |
| **Work finding** | A scan of all accounts and approval blocks | An index from the start | The scan is short, evidently right, and the reference an index is tested against. |
| **Run constants** | Taken by `assemble` from the parsed manifest, held by operators and handler | Passed by the caller beside the manifest; stored in the WORLD slot by a first record | Constants from a second source could differ from the manifest's while the tag still matched. An operator cannot read the WORLD slot, so it needs them at construction anyway. |
| **Parameters out of range** | A manifest that holds them is refused with 65 | Exit 64, as for a caller's value | The caller passes no parameter. What is wrong is a file. |
| **Functions** | `assemble` builds and checks no file; `start` checks and runs; `check_images` stands alone | One function that builds and checks | A simulated run has no run directory, and an attack on the bare engine must be able to leave the guards out. Both still use the one place where a pipeline is built. |
| **What `start` returns** | The outcome of a finished run | A pipeline for the caller to run and judge | The lock, the resume point and the end checks then cannot be forgotten. |
| **Tick wrapper** | A function from `Settlement` to a handler, applied inside `assemble` | A finished handler passed by the caller | A finished handler could leave settlement out without anyone noticing. |
| **Report of a run** | Values in the outcome | Lines printed by `start` | Attack suites compare values. Printing belongs to the command. |
| **Failed end check** | A verdict in the outcome | An error of the call | The engine finished and its files are complete. The caller needs the report to say what is wrong with them. |
| **Expected values** | Passed in by the caller, each optional | Read from the manifest or the oracle by this leaf | Where an expectation comes from depends on the stream, which the proof leaf knows. This leaf stays free of the oracle. |
| **Binding tag** | 8 bytes in the WORLD slot | The manifest hash in a file beside the savepoint; the full 32-byte hash in the slot | A file beside the savepoint can be paired with the wrong images. Eight bytes are ample against accident, and forgery is not a threat here. |
| **Hashing the ingress at every start** | Yes | Only at the first start; trusting its length | A changed ingress is exactly what restore does not notice. The cost is one sequential read, counted in the measured recovery time. |
| **Untagged image** | Refused; the message names the recovery | Accepted on the other checks; verified by replaying the ingress prefix and comparing the state root; discarded automatically | Accepting it allows a stream to continue on another's accounts and be relabelled as its own. The replay is the strongest check and needs a second pipeline inside the start path; it is the candidate if streams that commit before their first TICK come to matter. Discarding deletes files on a guess. |
| **Images checked** | Every valid one | The newest only | If the newest becomes unreadable between the check and the restore, the engine falls back to the older one. |
| **Reading the images twice at start** | `check_images` reads them, then the engine | A check inside the handler at its first TICK | By then the engine has truncated the sinks. A refusal must come before any change. |
| **A stream that does not end CHECKPOINT, END_OF_STREAM** | `start` refuses it; `assemble` runs it | Accepting it and reporting the uncovered tail | Its export would not cover its egress, so its digest would describe two different points of the stream. |
| **How step 6 recognises the last CHECKPOINT** | By `status_flag` alone | The full host validation of the last two records | Whether a CHECKPOINT commits depends on all that precede it, so no look at the end settles it. The check on the newest image's offset does. |
| **Lock** | An exclusive lock on a file in the run directory, held by `start` | No lock and a warning in the README; a file holding the process id | Overlapping runs leave the outputs wrong for good while one of them exits 0, and restarting a process that only seems dead is ordinary operation. A process id outlives a kill and can be reused. |
| **Exit code when the lock is held** | 75 | 74 | Nothing is broken, and trying again later can succeed. A caller can tell the two apart. |
| **Creating the sinks** | After the start checks, followed by one directory sync | Opening them first; leaving creation to the engine's first use | Opened first, a refused start leaves empty files. Left to the engine, a savepoint may be durable before the sinks' names are. |
| **Epoch of the resume point** | From the CHECKPOINT record restore read | From the image step 7 read; `last_epoch` less `epochs_committed` | The first reports what should have been resumed. The second is wrong when epoch numbers have gaps. |

## 8. Open Questions & Future Decisions

### Cross-segment requests

Needs this design meets in the engine. None blocks the slice, and each is for the owning segment to decide.

| # | Segment | Need | What the card year does without it |
|---|---|---|---|
| 1 | `NC-CORE-STATE`, `NC-CORE-RT` | Bind a savepoint to its ingress at restore, at least by comparing `barrier_timestamp_ns` | §5.2, §5.4 |
| 2 | `NC-CORE-ABI` | An option that refuses records without a CRC, control records included | `card.edge` for data records; the ingress hash for control records |
| 3 | `NC-CORE-RT` | Dirty marking by the pages a tick handler wrote | Full-table commits, measured |
| 4 | `NC-CORE-ABI` | Record emission (Operator ABI v2, `NC-CORE-ABI-057`) | Results other than approvals are read from the export |
| 5 | `NC-CORE-RT` | Access to a second slot with dirty tracking, or a guard on `apply_batch(&StateTable)`, whose writes to other slots are not marked dirty | Not used |
| 6 | `NC-CORE-ABI` | A reason code chosen by the application on `REJECT` | One reason, 11; the cause is found again from the dead letter |
| 7 | `NC-CORE-STATE` | An exclusive lock on the savepoint base, or a documented statement that the caller must provide one | The lock of §5.4 |
| 8 | `NC-CORE-ABI` | A bound on how far a CHECKPOINT's epoch id may jump ahead, or a report that it did | §5.5 exposes it at the end of the run |
| 9 | `NC-CORE-STATE` | A digest of the committed egress and dead letters per epoch, in the savepoint header, compared at restore | Damage to committed sinks is found by verifying a finished run (§5.2) |

### Deferred

1. When the scan of §4.1 gives way to an index, and whether the source supplies the hints.
2. Whether stand-in stays in `card.network` alone or needs a second operator.

## 9. Specification Facets

| Facet | Owns |
|---|---|
| `OPS` | §3: operators, masks, scratch, verdicts |
| `TICK` | §4: the settlement handler |
| `RUN` | §2, §5: assembly, binding, lock, start and resume, end of run, exit codes |

## 10. References

- `../rules/rules-design.md`; `../decisions/intake-and-settlement.md`; `../world/world-design.md`; `../proof/proof-design.md`
- `docs/intent/core/abi/abi-design.md` §4 to §9; `docs/intent/core/runtime/runtime-design.md` §2 to §7; `docs/intent/core/state/state-design.md` §4 to §6
- `docs/intent/zoo/ants/ants-design.md` §2.3, §5: another tick handler with run constants and mixed slot kinds
