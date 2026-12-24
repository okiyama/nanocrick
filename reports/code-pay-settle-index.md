Lines in scope 14 (SETTLE-070 to 079, TICK-005, 007, 015, RUN-017): 13 as written, 1 differs (SETTLE-076, see N1), 0 not found. BLOCKING 0, NON-BLOCKING 6, FORK 1. Shown 4 (N1 to N4), by reading 3 (N5, N6, F1), suspected 0.

Part `pay-settle-index`, commit 722b0b4 against adcf4b2. All ids are `NC-GYM-CARD-ENGINE-` unless another leaf is named.
Copy: `~/projects/card-year-run/scratch/code-pay-settle-index`. My tests: `gym/card-year/tests/settle/inspect.rs` (hooked in at the end of
`tests/settle/index.rs`) and `gym/card-year/tests/insp_alloc.rs`; scripts and the planted variants: `insp-tools/`.

**The author's claim held.** I found no reachable state in which an approval is due and not visited.

## 1. Every way an approval comes to need action, from the rules alone

Rules §6.3 knows two rules. Confirm needs `PENDING`, leg bit 0 and a response; post needs leg bit 1 and `posted = 0`. No rule expires an approval or
waits for a clearing window: nothing becomes due by time.

| Way | Path to the visit |
|---|---|
| `AUTH_RECORD` or `CLEARING`, accepted (§5.4, §5.5) | noted at `pull` (`addressed.rs`, `Noting::pull`), before validation |
| the same, dropped as a repeat, or dead-lettered by the host or `card.edge` | noted too, not due, the visit writes nothing |
| the window close gives a response (§6.2), `UNLOGGED` and numbers past the 16 log entries included | the window `base..next`, read before the close (`settlement.rs`, `settle`) |
| log entry at or above `window_next` | gives no response, so nothing becomes due; no stream makes one |
| `AUTH_DECIDE`, `ACCOUNT_OPEN`, `PAYMENT`, an account not open | touch no APPROVAL slot. Late and repeated decisions write nothing |
| a step that closes several days, a statement, a payment credit | touch no APPROVAL slot; approvals are settled once, before the days |
| legs whose TICK is ignored or dead-lettered | stay noted: `take` runs in the effective branch only |
| the step itself leaves one due (a clearing of 0 cents, table made by hand) | `settled.due` makes the next step scan (075) |
| restart: legs before the resume point | first effective TICK of the process scans (`scan_next` starts true) |

## 2. The queue against the read-ahead

Safe in `3`, `2,1`, `1,2` and `1,1,1`. Stage 0 ends its sub-batch at a TICK and waits for the acknowledgement that the terminal stage sends after
`on_tick` (`exec.rs`, `validate_buffered`, `run_stage`, `Terminal::handle`), so at a handler call the newest `pull` is the one that holds the TICK. No record before
the TICK can be noted later, and all of earlier pulls is applied. Records after the TICK in the same pull are noted early; they are not due, cost a visit, and are
kept for the next TICK. Several TICKs in a pull, a TICK first or last in a pull, and batch 1 follow from the same rule; all are in the differential below.
It holds on the engine's lines alone too: RT-027 stops later records from being processed, so a pull ahead of the handler could happen only when the TICK is the
last record of its pull, and then everything of that pull stands before it. The latency measurement uses batch 1 through `assemble`
(`proof/measure/seams.rs`; on the command line `--batch 1`).

## 3. Restart (release binary)

"First step" is the first *effective* one: an ignored TICK does not clear `scan_next`. Nothing I found skips the scan; image of epoch 0 and empty table make no
difference to it, because the mark belongs to the handler object and `assemble` makes a new one for each run.
Kill runs over `short`, `hostile-short`, `golden`, `payments`, `hostile-payments`: 102 runs, 4,516 kills landed, 100 runs passed, 2 were my own bad plans (below). They are 12 seeds
of 20 kills for each fixture and explicit plans in six topologies (`3/b1`, `2,1/b7`, `1,1,1/b64`, `1,2/b13`, `3/b4096`, `1,1,1/b1`). For each epoch, as far as 110 plans reach, these kill twice before the
first TICK after the resume point, then at that TICK, at a random TICK and at a random record.
A kill run requires the reference's `state_root` and offsets at every epoch, and I required its digest to equal that of my own unkilled run. The unkilled
runs of all five fixtures pass `compare --epochs all`. The command removes `killed/` when it passes, so `compare` was not run on killed directories themselves.
Two of my own plan lists failed on `hostile-short` ("the kill did not land"): I had aimed at record 367, a TICK with a non-zero `layout_id`, which the host
dead-letters, so no handler call exists there. With accepted TICKs only, the same topologies pass.
My differential also stops at random CHECKPOINTs, with due approvals in the image, and resumes in another topology: 4,295 stops, no difference.

## 4. Overflow

Through the engine, batch 1: 65,535 and 65,536 noted legs, no scan; 65,537 and 70,536, exactly one scan, the next step visits 1. With larger pulls the scans last
until the first TICK of a later pull, as 074 says, and end. A batch of 70,000 scans at every step, as the design says. Tables and sinks equal the scan's in all 16 cases.

## 5. The check in debug builds

It compares the due approvals of the table with the *list*, not tables and not visits (N1). The handler emits nothing, so there is no output to compare.
Variants planted in the indexed path, assertions off, existing tests (`--test settle`, `--lib addressed`):

| Variant | Caught by |
|---|---|
| drop the newest queue entry | 9 tests |
| forget the queue at a TICK that is not effective | 1: `slots_noted_before_ignored_ticks_wait_for_the_next_effective_one` |
| a dead-lettered leg does not note its slot | no settle test; one buffer test, by accident (N3). Results do not change |
| forget the current pull too | 6 |
| a lost slot is not carried to the next pull / an overflow does not scan | 2 / 3 |
| no scan at the first step | 7 |
| no scan after a step that left one due | 2 |
| last approval of each block listed and not visited | 3 |

## 6. Differential, 7. allocation, 8. version 1

- Release, 1,200 streams of my own generator (versions 1 and 2; request leaps, windows wider than the log, legs far from their window, refused legs of ten kinds,
  ignored, damaged and repeated TICKs, CHECKPOINTs anywhere), 12 topologies: the table after each of 106,812 handler calls and both sinks equal the scan's;
  95,260 of the calls visited fewer than all approvals. No difference. `INSP_STREAMS=1200 cargo test --release -p nc-gym-card --test settle insp_`.
- 35 streams of `card-year mutate` over `golden`, `short` and `payments`, release, batches 1, 3, 7, 64: all equal the oracle at every epoch. One more request was refused by `mutate`.
- Counting allocator: 0 allocations in 200 rounds of `pull` and `on_tick`, 134 of them scans, overflows included. By reading the same.
- `golden`: stdout, statements, check, compare and the four hashes equal the committed files.

## BLOCKING

None.

## NON-BLOCKING

**N1. The check looks at the list, not at what is visited** (`settlement.rs:171`, SETTLE-076 "not among those it is about to visit"). The account split, `request_in_block`
and the window filter (`settlement.rs:130-136`) run after it and are not covered. Shown: with the last variant above and assertions on, a due approval is missed at 02:00 and
03:00 without a panic, and the panic comes at 04:00, when the slot has left the list. In a whole-year run with the check compiled in, a miss in the last steps would pass it; the oracle
would still see it. Fix: after the approvals of a step, in the same builds, assert that no approval is due whose `clearing_amount` is not 0.

**N2. Two scans of the handler's source no longer say what their names say.** `the_handler_asserts_nothing_in_debug_builds_only` (`tests/settle.rs:1293`) forbids the word
`debug_assertions` in `src/settle/`; the handler now has such an assertion, and the test passes because the constant stands in `src/run/assemble/addressed.rs:139`.
`the_source_of_the_handler_names_nothing_that_allocates` and the scan for clocks and I/O do not read `addressed.rs` either. Fix: scan that file with its two allocations named as
exceptions, and restate the first test as TICK-011 and 012 only. `tests/insp_alloc.rs` can serve as the counting test.

**N3. No test pins that a dead-lettered leg is noted** (070 counts it: "noted" asks only for kind and slot). Harmless for results. Fix: one refused leg in the exact-count test.

**N4. Mutants.** `M-SETTLE-ORDER` lost its source fragment through this change (0 matches at 722b0b4, 1 at adcf4b2), so `attack mutants` calls it broken. `M-SETTLE-MEMORY` and `M-RUN-STREAM-DIFFERS`
were broken before. `cc/pay-proof-evidence` at 8bbba11 has all fragments matching; the merge closes it. That list has no mutant of the index. Candidate: the ignored-TICK variant, which one test alone catches.

**N5. The narrowing of TICK-005 and 007 is safe but says less than the code does.** "The table is the one its ingress has produced" leaves out a resumed or edited image, which the first step
scans whatever is in it. Callers: `start`, the raw halves of `attack engine`, `sim`, `power`, `measure` all go through `assemble` with a new handler for each run; `ProbeTick` passes calls on
unchanged; nothing in `src/` writes the table between two TICKs. Exact wording: "where since its last effective TICK only the operators, on records of its source, have changed the table".
The tests tagged with the two lines use `Settlement::new` only, the path the binary never takes; tag the wild-stream test too.

**N6. The scan cannot be forced through `assemble` or the binary.** `Settlement::new` with a hand-made builder does it, so a differential is possible, but not over the shipped assembly.
There the oracle is the only second opinion in release.

## FORK

**F1. Does the handler still satisfy `NC-CORE-RT-083`?** That line wants the writes to be a function of the TICK, the table's bytes and the handler's own snapshots, and lets a hint change
only when derived memory is updated, "never what it holds". Reading A: for every table. Then the handler of `assemble` breaks it: with one table and one TICK it writes differently with and without the
noted slot (the author's own test of 076 shows it). Reading B: for the tables its stream produces. Then it holds. The design took B (§4.2) and removed the former conditions of §4.1, which
were stated in the terms of A. The line belongs to another segment, so its owner should say which.

## Where I looked hardest, and what I did not check

Hardest: the order of pull, handler and acknowledgement; the pull boundary with overflow; resume with due approvals. Not checked: the whole year, the cost of the change, a run on real files
that overflows the queue, the January slice (reported by the author), `attack mutants` itself.
