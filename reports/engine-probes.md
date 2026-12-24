# Engine probes: what the suspicions turned out to be

Engine: `~/projects/nanocrick-card-year` at `58b6b62`, unmodified. Run 2026-12-23 on WSL2, ext4. Every experiment below was run.
Probe crate: `~/projects/card-year-run/probes/` (`src/chain.rs` workload and oracle, `src/seams.rs` self-killing seams, `src/lossy.rs` power-cut model, `src/main.rs` experiments). Logs: `probes/logs/`.

Build once: `cd ~/projects/card-year-run/probes && CARGO_BUILD_JOBS=6 cargo build --release`. Then `target/release/probes <name> <seed>`; the seed is 7 unless stated.

**Workload.** Application layout `0xA0`, profile `0x80A0`. Four operators; whether a record is emitted depends on slot state, so wrong state shows up in egress. The tick handler rewrites operator-owned bytes, so order matters. Damaged records are included. An independent oracle (a plain loop with its own validation) predicts egress, DLQ and the committed slot table.
**"Oracle diff []"** means egress and DLQ are byte-equal to the oracle and the slot table is equal. Kill sweeps also compare the whole export with an uninterrupted run.

## Summary

| Id | Question | Verdict |
|---|---|---|
| E1 | Wrong stream accepted on restore | **BREAK**, silent |
| E2 | Altered committed egress or DLQ | **BREAK**, silent |
| E3 | Corrupt CHECKPOINT epoch id | **BREAK** without a CRC or with a CRC computed over the bad id; HOLDS with a stale CRC |
| E4 | CRC optional per record | SURPRISE, as specified |
| E5 | Images deleted or corrupted | SURPRISE when both are deleted; HOLDS for the other combinations |
| E6 | SIGKILL with a tick handler | **HOLDS** |
| E7 | Tick continuity | HOLDS for a counter in a slot; SURPRISE: a counter in memory goes wrong silently |
| E8 | No final CHECKPOINT | SURPRISE, as specified |
| E9a | Two processes on one savepoint | **BREAK**, permanently wrong output |
| E9b | Control-record edge cases, slot counts, topologies | HOLDS |
| E9c | END_OF_STREAM in the middle | SURPRISE, as specified |
| E9d | File-size limit (stand-in for a full disk) | HOLDS |
| E9e | Power cut, modelled | HOLDS with sinks beside the savepoint, except one window the model allows; SURPRISE with sinks in another directory |

## BREAK

### E9a. Two processes on one savepoint: no lock (not in the reconnaissance list)
`probes e9-two 7`

I chose this because a supervisor that restarts a hung process is ordinary operations, and the engine source has no lock.

- **Started together, 100 rounds** (timing not replayable): every round had one process exit 0 and the other exit 74 on `sp.a: No such file or directory`. In **92 of 100** egress and DLQ were wrong, and a third, solitary run exited 0 and left them wrong. In the other 8 the output was right.
- An earlier build of this probe ran 40 rounds and checked output only when both exited 0, which never happened. It therefore reported 0 wrong. That count was a flaw in the probe, not a pass.
- **Replayable overlap.** Process 1 is paused before record 550 (epoch 5 durable). Process 2 resumes from epoch 5 and is SIGKILLed at record 850 (epoch 8 durable). Process 1 wakes, finishes and exits 0. A third run exits 0. Final egress has the right length, 462 records, but only 396 are distinct: **66 duplicated and 66 missing**. The state is correct.
- **Replayable overlap, process 2 allowed to finish.** Both exit 0; egress holds 660 records instead of 462. The next run truncates the excess and heals it.

Cause: `FileSink` appends with `O_APPEND` but commits its own private record count (`pipeline/io.rs`, `push` and `sync`). Nothing in `Store::open_migrating_with` (`savepoint.rs`) or `exec::run` takes a lock.
Spec: no spec covers this. A search of `crates/*/src` and `docs/intent/core` for lock wording found nothing.
**Application mitigation, tested:** take an exclusive non-blocking `flock` on a file beside the savepoint before building the pipeline and hold it until exit. `probes e9-lock 7`: 100 of 100 simultaneous starts gave one exit 0, one refusal, oracle diff [].

### E1. Wrong stream accepted on restore
`probes e1 7` (stream A seed 7, stream B seed 8, 1,001 records each, CHECKPOINT every 100)

- A was run to epoch 5 (offset 500), then restarted on B: **exit 0**, 501 records, 5 epochs. The result differs from oracle(A) and oracle(B) in egress, DLQ and state, and equals oracle(first half of A + second half of B) exactly.
- The savepoint held `barrier_timestamp_ns` 499007 and B's barrier had 499008. The engine had the evidence and did not compare it.
- A with one amount in the committed prefix changed: also exit 0; the change is ignored.
- Controls: other checkpoint positions, or a stream that is too short, are refused with exit 65.

Cause: `restore.rs`, `is_committed_barrier` and `check_ingress`.
Spec: behaves as NC-CORE-STATE-036 says; no spec requires the stream's identity to be checked.
**Application mitigation (not tested):** a manifest beside the savepoint with seed, parameters and stream digest, checked before `run()`. A cheaper partial check is to compare the header's `barrier_timestamp_ns` with the barrier record; it helps only if the generator makes that field depend on the seed.

### E2. Altered committed sinks
`probes e2 7`

- One bit flipped in committed egress (31,104 bytes), and separately in committed DLQ (6,144 bytes): restart exits 0 and the damage stays in the final file.
- Either file replaced by zeros of the same length: exit 0. Emptied: exit 65, `NC-E-SINK-SHORT`.
- The damaged egress record's own CRC does not match, so a reader can find it.
- **DLQ trap:** 0 of 110 DLQ records pass their own CRC, damaged or not, because bytes 45..47 are rewritten and the CRC is not recomputed (NC-CORE-ABI-031). To check one, zero bytes 45..47 first; that still fails for records dead-lettered because their CRC was already wrong.

Cause: `restore.rs`, `prepare_sinks`, compares lengths only. Spec: as NC-CORE-STATE-037 says; no spec covers sink content.
**Application mitigation (not tested):** put CRCs on all ingress so egress carries them, verify the committed egress prefix at start, and keep a digest per epoch if replaced or reordered records must be detected.

### E3. Corrupt CHECKPOINT
`probes e3 7` (1,001 records; the epoch 5 barrier at record 499 is damaged)

| Epoch id written | CRC | Exit | Epochs committed | Durable offset | Later CHECKPOINTs |
|---|---|---|---|---|---|
| 2^63 | recomputed over the bad id | 0 | 5 of 10 | 500 | 6 to 10 all DLQ reason 9 |
| 2^63 | absent | 0 | 5 of 10 | 500 | same |
| 5 with bit 40 flipped | absent | 0 | 5 of 10 | 500 | same |
| 2^64-1 | absent | 0 | 5 of 10 | 500 | same |
| 2^63 | stale | 0 | 9 of 10 | 1000 | the bad one is DLQ reason 4; epoch 6 onward commits |

- The first four are permanent. After 1,000 more records with epochs 11 to 20 the durable offset is **still 500**. Each restart redoes everything after it and exits 0.
- Outputs are correct in every row. What is lost is durability. The signs are `epochs_committed`, a huge `last_epoch`, and reason 9 in the DLQ.

Cause: `validate.rs`, the only epoch check is `sequence_id <= last_committed_epoch`. Spec: as NC-CORE-ABI-026 says; no spec limits a forward jump.
**Application mitigation:** CRC on every control record (the stale-CRC row shows it works against corruption, not against a producer that writes a wrong id). Also compare `epochs_committed` and `last_epoch` with the expected values and fail the process on a mismatch (not tested).

## SURPRISE

### E4. CRC is optional per record
`probes e4 7`

- Flag cleared with a wrong CRC field: accepted. Amount raised by 5,000,000, or a payload bit changed, with the flag cleared: accepted, exit 0. The same amount change with the flag kept: DLQ reason 4.
- Every single-bit flip, checked through `validate`: with a CRC, 1 of 1,024 accepted, for a data record and for a CHECKPOINT. It is the flag bit itself, so the content is unchanged. Without a CRC, 828 of 1,024 accepted (data) and 159 of 1,024 (CHECKPOINT).

So one flipped bit cannot alter a CRC'd record unnoticed; clearing the flag and altering the content can.
Code: `validate.rs`, `crc_ok`. Spec: NC-CORE-ABI-020 checks only flagged records; abi-design says the field is "Meaningful only when `record_flags` bit 0 is set".
Mitigation (not tested): the operator at index 0 returns REJECT when `record_flags` bit 0 is clear. That covers data records only; check control records in the `Source`.

### E5. Savepoint images missing or corrupted
`probes e5 7` (SIGKILL at record 770; epoch 7 durable at offset 700; 342 egress records committed)

| Damage | Result |
|---|---|
| Both deleted | Exit 0, no message; sinks cut to 0; replay from record 0; oracle diff [] |
| Both moved away (a mistyped base path) | Same |
| Both deleted, ingress already trimmed to records 700 onward | **Exit 0; 342 committed egress records gone**, 132 left, state wrong |
| Newer deleted | Resumes at 600, diff [] |
| Newer corrupted | Resumes at 600, diff []; the fallback is not reported anywhere |
| Newer deleted and older corrupted | Exit 65, egress untouched |
| Older deleted and newer corrupted | Exit 65 |

Code: `savepoint.rs`, `select`; `restore.rs`, `prepare_sinks`. Spec: NC-CORE-STATE-030 requires the fresh start and the truncation.
Mitigation (not tested): refuse to start when neither image exists but egress or DLQ is non-empty, unless a fresh start was asked for.

### E7. Tick handler memory
`probes e7 7` (10 ticks, SIGKILL at record 660)

Counter in a slot: 10 after restore, artifacts equal. Counter in the handler's memory: 4 after restore, exit 0, export differs. NC-CORE-RT-083 forbids the second; nothing detects it. Mitigation: keep continuity in slot bytes, and run a kill sweep, which catches it (E6 control).

### E8. No CHECKPOINT after the last data
`probes e8 7`

- END_OF_STREAM 50 records after the last barrier: exit 0; egress holds 441 records, 417 committed; the exported state lacks the tail. A restart redoes those 50 records and gives identical files. Replacing the tail with the full stream also ends correct.
- No CHECKPOINT at all: exit 0, no savepoint, and every restart starts from 0.

Spec: NC-CORE-STATE-024 and AGENTS.md rule 6. Mitigation: end with CHECKPOINT then END_OF_STREAM, and check that the durable ingress offset equals the record count minus 1.

### E9c. END_OF_STREAM in the middle
`probes e9-eos 7`

END_OF_STREAM at record 500 of 1,002: exit 0 after 501 records; the other 501 are never read, on restart either. runtime-design §4 documents it; the report's `records_in` is the only sign. Mitigation: compare the resume offset plus `records_in` with the file's record count.

### E9e. Power cut (a model, not a real power cut)
`probes e9-power 7`

In-memory files where unsynced sectors, lengths and names are lost, kept or half kept, by seed. 12 cases per operation index, up to three cuts per case.

| Setup | Cases | Cuts | Failures |
|---|---|---|---|
| Sinks beside the savepoint, control-heavy stream | 2,748 | 5,711 | 0 |
| Sinks beside the savepoint, plain stream | 2,136 | 5,270 | 3, `NC-E-SINK-SHORT` |
| Sinks in another directory, both streams | 4,884 | 9,419 | 1,919, `NC-E-SINK-SHORT` |
| Control: every `fdatasync` ignored | 4,884 | 8,295 | 2,742, `NC-E-SAVEPOINT-INVALID` |

- No case gave wrong output with exit 0. The failures are refusals with exit 65.
- Cause: `FileSink` never syncs its parent directory. `strace` of a real run with sinks in `out/` shows 0 `fsync` calls on `out/`; the savepoint directory is synced twice.
- The 3 failures are consistent with a cut between the savepoint's rename and its directory sync, where the model keeps the rename and loses the older sink name. I did not trace them individually.
- **Limit:** POSIX allows this. I expect ext4's journal to make it unlikely, but did not test that.

Spec: no spec covers the sinks' directory entries. Mitigation (not tested): create the sinks and `fsync` their directory before the first run.

## HOLDS

### E6. SIGKILL with a tick handler on an application profile
`probes e6 7` (401 records, 12 epochs, 35 ticks, 3,000 slots; 243 s)

The stream opens TICK, CHECKPOINT, TICK, CHECKPOINT, CHECKPOINT, has TICKs directly before and after CHECKPOINTs, one regressed and one malformed CHECKPOINT. Partition (8), batch {1, 3, 7, 64, 4096} and ring {1, 2, 4, 1024} are drawn anew for each life. Every kill is a real SIGKILL of a real process. After each case: exit 0, resume point equal to the surviving savepoint's offset, `records_in` equal to the remainder, and egress, DLQ and export byte-equal to the uninterrupted run.

| Sweep | Cases | Kills planned | Landed | Failures |
|---|---|---|---|---|
| Every storage operation (112), writes whole and torn at 0, 50, 99.9 % | 448 | 448 | 448 | 0 |
| The same, torn at 50 %, plus a second kill at one of the restore's first 9 operations | 112 | 224 | 224 | 0 |
| Every ingress position | 401 | 401 | 401 | 0 |
| Inside every tick handler call, half the table written | 35 | 35 | 35 | 0 |
| Before, after and inside sink operations | 320 | 320 | 315 | 0 |
| Kill, then a kill around restore's own sink truncation | 316 | 632 | 632 | 0 |
| Random schedules of 2 to 8 kills | 400 | 2,020 | 863 | 0 |

- 5 sink kills and 1,157 random kills did not land: that life finished first. They are not evidence.
- 75 final lives started from record 0 because no savepoint had survived yet (kills before the first commit).
- One slot and 65 slots: `probes e9-slot1 7`, 314 kills planned, 314 landed, 0 failures.
- **The sweep can fail:** `probes e6-control 7` uses a handler that counts in memory; 398 of 401 cases fail, as they should.
- Debug build, seed 8: `target/debug/probes e6 8` (after `cargo build`), 2,056 cases, 4,098 kills planned, 2,935 landed, 0 failures. Release seed 7 in total: 2,032 cases, 4,080 planned, 2,918 landed.

### E9b. Edge matrix
`probes e9-matrix <seed>`

12 streams (CHECKPOINT first, TICK next to it, three in a row, same id twice, epoch 0, only controls, only END_OF_STREAM, empty, gapped epochs and others) x slot counts {1, 2, 63, 64, 65, 1024, 1025} x 8 partitions x batch {1, 2, 7, 64, 4096} x ring {1, 2, 1024} = 10,080 cells. Each is compared with the oracle, with the other topologies, and with a second run of the finished stream.
Seed 7 on real files: 0 failures. In memory: seeds 7 and 100 to 139 (release) and 8 (debug), 0 failures. The current code runs it in memory; the real-file version was replaced because it took 228 s, and its log was overwritten.

### E9d. File-size limit
`probes e9-full 7`

`RLIMIT_FSIZE` cuts a write short and fails it with an error. 496 limits: 403 first lives stopped with exit 74, 93 finished. After the limit was lifted every case resumed at the surviving offset and matched the baseline. It stands in for a full disk; `ENOSPC` itself was not produced.

## What was not attacked
- A real power cut, a real full disk, a failed `fdatasync`, or any filesystem but this ext4.
- Kills at arbitrary instants between seam calls (all kills here are at chosen calls).
- Large tables or long streams: at most 3,000 slots and about 2,000 records.
- The sidecar path, `stop_at_epoch` under kills, C operators.
- Overlapping processes on different streams, or more than two.
