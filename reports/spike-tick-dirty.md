# Spike: precise dirty pages for tick handlers

Branch `cc/spike-tick-dirty`, two throwaway commits: the timers, then the change. All builds `--release`; "before" is the timers alone.

**Answer.** The suspicion is wrong: the year's time is the tick handler, not the commits. The change cuts pages written 32 times and commit time by 60 s of 617 s, about a tenth of the run at best; the alternating runs show no wall-time gain above the noise. The digests are equal.

## 1. Where the year's time goes today (mean of the two "before" runs)

| Part | Seconds | Share of wall |
|---|---|---|
| Tick handler, 8,785 calls (38.6 ms each) | 338.7 | 55 % |
| Commits, 367: 6.4 hashing, 18.7 writing, 76.7 `fdatasync` | 101.8 | 16 % |
| Flush and sync of egress and dead letters at the 367 barriers | 32.7 | 5 % |
| Rest of the pipeline (operators 0.3, sink writes, set-up) | 6.9 | 1 % |
| Outside the pipeline, same process: stream generation, checks, export, digest | 137.3 | 22 % |
| Wall | 617.5 | |

By reading, not profiling: `settle_approvals` visits all 2,048,000 approval slots (131 MB) at every effective TICK, which would explain the handler's cost.

## 2. Timed runs (seconds; load = one-minute average at start; order b1 a1 b2 a2)

| Run | Load | Wall | Pipeline | Handler | Commits | Barrier sinks | Slot pages written |
|---|---|---|---|---|---|---|---|
| year before 1 | 65.1 | 626.3 | 502.9 | 362.0 | 102.0 | 31.7 | 11,824,373 |
| year after 1 | 94.7 | 575.7 | 421.3 | 335.3 | 35.5 | 47.8 | 364,162 |
| year before 2 | 87.5 | 608.7 | 457.5 | 315.4 | 101.7 | 33.8 | 11,824,373 |
| year after 2 | 59.4 | 639.1 | 492.1 | 379.9 | 49.1 | 58.6 | 364,162 |
| January before 1 | 71.8 | 14.4 | 12.4 | 3.05 | 3.83 | 5.42 | 129,504 |
| January after 1 | 69.1 | 14.8 | 12.0 | 3.49 | 2.87 | 5.19 | 35,142 |
| January before 2 | 70.1 | 13.3 | 11.0 | 2.96 | 3.39 | 4.28 | 129,504 |
| January after 2 | 68.6 | 13.1 | 11.2 | 2.91 | 3.60 | 4.33 | 35,142 |

- Year commits: 101.8 to 42.3 s (hashing 6.4 to 3.9, writing 18.7 to 4.7, sync 76.7 to 33.6). The two pairs agree in direction.
- A third year pair, run at the same time as each other for the epoch check of section 4 (so under one load, but competing): pipeline 517.3 before, 449.9 after; handler 380.0 and 371.9; commits 111.5 and 34.0; barrier sinks 24.0 and 39.0. Stream generation alone took 160 and 165 s there. Load at start not recorded.
- Year wall, alternating runs: 617.5 to 607.4 s on average, and the pairs disagree in sign (-51, +30). No wall-time gain is shown.
- Barrier sink syncs rose from 32.7 to 53.2 s in both pairs. Cause not established (shared disk, or a wait moved from one sync to another); counted with the commits, the saving is 39 s, not 60.
- Of the 364,162 pages, 64,440 are the two creation images; the other 365 commits write about 820 pages each, of 32,220.

## 3. The change

52 lines added, 4 removed: `crates/nanocrick-core/src/state.rs` (+43 -2), `pipeline/mod.rs` (+6), `pipeline/exec.rs` (+3 -2). The timers are a separate commit (+43 -1, `exec.rs`).
While a handler runs, the table's write accessors (`SlotRef` setters, `store`, `write_slot`) compare the new bytes with the old and set a page bit in the table when they differ. After the call the runtime moves those bits into the terminal stage's private bitmap, which the next barrier merges into `DA` and `DB` as for operators. `SlotRef::as_ptr` marks its page when handed out, and `load` inside a handler still marks everything.

This is way (a), the cheaper one. Way (b), not built: a second 132 MB table, plus a copy and a full comparison at each of 8,785 TICKs, on top of a handler whose cost is already one such pass. A copy per commit interval instead of per TICK would cost 367 of them, but must allow for operator writes.

## 4. Is the result right?

- Year: `1083f38da3d03021d705b8beb230c04eebfd6f9f2bfadfcf8459e773ad1b9321` in all six runs. January: `fd486ba3d5e1e12f6c7e3750eb740aa0ccbf00f7e0b1a9a6d5596273088d193c` in all four timed runs. January with `--kill-seed 7`, after the change: the same digest, exit 0.
- Stronger than the final digest: the `epoch` lines of `epochs.tsv` (sink offsets, state root and header of every commit) are identical before and after for January's 32 epochs and the year's 367.

## 5. The engine's tests

`cargo test -p nanocrick-core`: all pass. `cargo test -p nanocrick-dst`: all pass (40 + 4). No test had to change. That is itself a finding: no test pins the whole-table marking after a TICK, though `NC-CORE-RT-027` requires it, and the simulator's tick handler is a no-op, so it does not exercise the new marking.

## 6. What a real change has to settle

- **Requirements to rewrite.** `NC-CORE-RT-027` ("call `StateTable::mark_all_dirty()` after it returns"). `NC-CORE-STATE-002` to `-004` speak only of per-stage bitmaps set by operator dispatch. `NC-CORE-STATE-006` can stay, for `load` and outside owners. `NC-CORE-RT-083` (handler purity) is untouched.
- **Decisions to reopen.** `state-design.md` ("Writes outside operator dispatch") and `runtime-design.md` ("Dirty tracking of tick-handler writes") both rejected this because "a missed mark yields a savepoint that verifies yet differs from live state". Marking in the accessors answers that for safe code only. `petri-design.md` and `ants-design.md` describe the present behaviour; `engine-design.md` §8 of the card year, request 3, asks for this change.
- **The handler's contract.** A pointer from `as_ptr` must not be kept beyond the call, nor used for a neighbouring slot: such writes would now be lost silently.
- **Cost for operators.** Every setter gains one relaxed atomic load, in the hot path of every pipeline. Not measured here; `gym/fraud-velocity` would show it.
- **Compare or mark every write.** Comparing matters little here (settlement rewrites all 1,000 AUTH slots each TICK, about 16 pages).
- **Priority.** For the year, a handler that does not visit every approval at every TICK has far more to give than this change.

## 7. Not checked

- No quiet machine: loads were 59 to 95 on 16 threads, so all seconds are inflated and noisy. No CPU time was taken.
- The handler's own overhead from tracking (year mean 338.7 before, 357.6 after) cannot be told from noise.
- The year under kills; the card year's own test suites; `zoo/ants` and `zoo/petri`; operator throughput; `miri`.
