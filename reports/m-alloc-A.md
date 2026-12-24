# Inspection A of lane `alloc` (design section 11.4, PROOF-955 to 964, PROOF-245)

Worktree `nanocrick-m-alloc`, commit `bda82c3`. Read only, nothing run. "Design" is `proof-design.md`; ids without prefix are `NC-GYM-CARD-PROOF-`.

**Counts.** 11 lines read (10 new, 1 reworded). BLOCKING 7, NON-BLOCKING 12, FORKS 5.
Ids are unique, inside the range and in the house form; 245 keeps its id; no measured number in a line; no real bank or brand.

## BLOCKING

**B1. 962 fails on a correct program for the stream `calendar` (4 of the 24 cases).**
- Quoted: 962 "If, in a case of the allocation test, no settlement step visited every approval slot of the run, **or none visited fewer**, then the allocation test shall fail"; design "at least one step visited all approvals and at least one visited fewer".
- Why: `calendar` has 112 accounts with one approval slot each (`compare/payments/calendar.rs`: `approvals: 1`), and every slot is addressed by an `AUTH_RECORD` and a `CLEARING`. By my count from the source it has about 1,260 records, so at the default batch of 4,096 one `pull` brings the whole stream. Slots noted in the current pull are kept (`engine-design.md` section 4.1; `NC-GYM-CARD-ENGINE-SETTLE-070`). So every effective TICK visits all 112 slots, and none visits fewer.
- Consequence: the test team finds the requirement unsatisfiable, or quietly weakens it for all streams.
- Smallest fix: require "none visited fewer" of the other five streams by name and say why `calendar` is exempt; or make the condition "at least one step was not a full scan", observed by something other than the visit count.

**B2. Five of the assertions have no line that makes a test show they can fail.** Only 957 (an allocation is counted) is such a line. The design's paragraph "Shown able to fail" promises more, and no requirement line carries it. House form for such a line: 201, 202 ("a test shall change ... and require ...").

| Assertion | Defective subject in the design | Requirement line |
|---|---|---|
| 955 first call included | none (see B3) | none |
| 956 a case missing | a list with a case missing | none |
| 959 outputs equal | an operator that changes the output; not said which of egress, dead letters, export | none |
| 960 records and TICKs reached | one operator left unwrapped; **no unwrapped handler** | none |
| 961 threads, batch shape | another partition; verification not as asked | none |
| 962 "none visited fewer" | `Settlement::new` | none |
| 962 "no step visited every slot" | **none** | none |
| 963 the counter's own check | **none** (a blind counter, or one that counts for the process) | none |
| 964 error or panic | **none** | none |

- Fix: one line per row, each naming the subject and the assertion that must be reported.

**B3. "The first call included" can be broken with every line and every planned test green.**
- Quoted: 955 "the first call of each operator and of the handler included"; design: the planted operator allocates "while it handles its hundredth record", the planted handler "at its tenth TICK".
- Why: a harness that skips the first call of each wrapper, which is the warm-up exemption of `NC-CORE-RT-033` that this section says it does not take, passes 957 with those plants. It then misses an operator that allocates once, lazily, on first use. That is the likeliest real defect, and the reason the design gives for counting per call.
- Fix: a line that plants the single allocation in the first measured call of each operator and of the handler.

**B4. 960 can be built so that it fails on the correct pipeline over `hostile`, or so that it proves less.**
- Quoted: 960 "the measured calls of an operator did not **handle** every data record that the host and the operators before it let through"; design: each operator "was **handed**, inside measured calls, every record that reached it".
- Why: after a `REJECT` the engine calls `apply_batch` again from the next record (`exec.rs`, `start += m`), so the records behind the rejected one are handed to `card.edge` twice. In partition `3` the rejected record is also in the slice handed to `card.network`, which skips it. Summing slice lengths gives too many on `hostile` with verification off. An implementer who meets that will relax `==` to `>=`, and an unwrapped stretch can then hide behind double counts.
- Fix: define the count: per call, the first `m` records, `m` being the return value, less those whose incoming verdict is not `PASS` at `op_index > 0`; the sum must *equal* the expected number.

**B5. The delta contradicts principle 5 of the same document.**
- Quoted, design section 1: "every pipeline is built by `assemble` ... so what is attacked is what runs". Quoted, section 11.4: "the binary makes the builder calls of `../engine/engine-design.md` section 2 a second time".
- Why: section 13.1 lists section 11.4 among the attacks. The Decisions row even cites the principle ("Attacks run what `assemble` builds (section 1)") as the reason against changing `assemble`, while the chosen option breaks it.
- Fix: name the exception and its substitute (959 to 962) in principle 5.

**B6. The delta makes a paragraph of the engine leaf false and does not say so.**
- Quoted, `engine-design.md` section 9: the lines on allocation "are tested by a scan of the source as well, **not by measurement** ... a counting allocator would, and it needs unsafe code, which the package allows in **two other files only** (`NC-GYM-CARD-PROOF-245`)".
- Quoted, 245 as reworded: "other than `src/proof/probe.rs`, `tests/sync-calls.rs` **and `tests/alloc.rs`**".
- Fix: change that paragraph in the same landing, or, if the segment boundary forbids it, record the request in design section 16. (`BREAKS.md` B-018, "Status: open ... Guard: none", follows when the code lands.)

**B7. No case holds an ignored TICK, so the claim on `Settlement` is measured for effective TICKs only.**
- Quoted: `NC-GYM-CARD-ENGINE-TICK-013` "while handling **a TICK** that does not end in a panic"; design section 13.1 "nor `Settlement` while it handles a TICK".
- Why: an ignored TICK (timestamp out of range, or not after the last one) takes a branch of its own in `on_tick`. No mutation kind of `world-design.md` section 8.3 makes one: kinds 9 and 30 damage a TICK so that it is dead-lettered, and no kind repeats, moves or restamps one. `golden` prints `ticks_ignored:0`, and `calendar` has none by construction. An allocation in that branch passes all 24 cases, and section 13.2 does not list the gap. (Derived from the mutation table, not from a run.)
- Fix: a case with a repeated TICK and a line that requires one ignored TICK to be measured; or a row in section 13.2 and a narrower one in 13.1.

## NON-BLOCKING

1. **955, definition.** A measured call is one "in a pipeline that the allocation test runs". The reference run through `assemble` (959) is such a pipeline too, and its calls cannot be counted. In 957 the replaced operator is not `card.edge`, so its calls are not measured calls by the letter. Say "in a case of the allocation test, or in a pipeline with a planted subject".
2. **955 is compound**: fail, and name five things. A test can half pass. Split the report from the verdict.
3. **956 leaves out "at the engine's default batch size and ring capacity"**, which the design states. Batch 1 is caught by 961; a batch of 2 or 512, or another ring, by nothing.
4. **957 names neither stream, topology nor place**, and "an operator" can be read as any one. The design has all three operators and the handler. Name them.
5. **958 has no failing condition**, and it states no result: "shall run" is met by 24 failing cases. Say "and be held to 955, 956 and 959 to 962".
6. **The gate has no line.** Section 15 puts the test in the fast tier; 958 covers only the ignored release run. Add that `cargo test -p nc-gym-card` runs the 24 cases, unignored.
7. **961 is compound** (threads; one record with verification on; more than one with it off), and "its measured calls" does not say whether each operator or the case as a whole is held to it.
8. **962 does not show that the queue was used.** A step that visits only windows also "visited fewer". A slot list that is empty at every step satisfies it; 959 would notice only where the outputs suffer. Asking for a step that visited a noted slot outside its account's window closes this.
9. **Forgetting slots of an earlier pull runs only in streams longer than one pull.** `short` (1,358 records), `golden` (3,994) and `calendar` fit in one pull of 4,096; `payments` (5,216) does not. The path is covered only through the payment streams (and `hostile` if it exceeds 4,096, not checked). Nothing requires this, so a smaller `payments` would lose it silently.
10. **Section 13.1, honesty.** The row does not say that the gate counts in a debug build and that the build users run is counted only at the scale `release`. Section 13.2 does not say so either. Otherwise the 13.2 rows are exact: resumed runs, partitions `1,2` and `2,1`, other sizes, queue overflow, memory outside Rust's allocator, `pull`.
11. **Section 15, row "Release"** still says "then the world leaf's tests of scale `release`"; the same command now also runs the allocation test.
12. **964 has little basis in section 11.4**, which says only that the switch goes off on a panic. The rule stands in section 1.3 for suites, and the allocation test is not one. Add a sentence. Fresh-author test: otherwise clean; "(`BREAKS.md`, B-018)" in 11.4 leans on an entry whose state will change.

**Against the engine's lines.** The delta measures `NC-GYM-CARD-ENGINE-OPS-031` and `TICK-013` as they are worded, and more strictly than `NC-CORE-RT-033` (no warm-up exemption, TICKs included). It matches "does not allocate" of `abi-design.md` section 9 and the handler's purity rule of `runtime-design.md` section 4, within the limits 13.2 lists. For ignored TICKs it is weaker than `TICK-013` (B7). `SETTLE-079` is covered on the handler's side only, and 13.2 says so.

**Defects the assertions would not notice, as specified.** 955: memory taken from the C library or on another thread (disclosed); a skipped first call (B3). 956: a case run at another batch size. 959: a copy whose builder calls differ in a way that leaves outputs equal (sizes). 960: double counts hiding a gap, if built with `>=`. 961: another ring capacity. 962: a queue never used. 955 on the handler: an allocation at an ignored TICK (B7). Floors: 956 gives one for the cases, 960 for records and TICKs, 962 for both kinds of step; 955 has its floor only through 960.

## FORKS

1. **Does the counter's check (963) guard the release run?** (a) It is a `#[test]` of its own: `scale_release -- --ignored` skips it, and the release cases run unguarded. (b) It is called at the start of every run of cases. Differs on: a release build in which the planted allocation is optimised away or the counter is blind; (a) passes, (b) fails. The same question holds for the plants of 957.
2. **"The number of allocations" (955).** (a) Of that operator over the whole case; (b) of the first call that allocated. Differs on: an operator that allocates once in each of 50 calls: 50 or 1.
3. **"The first call that made one" (955).** (a) The ordinal of the call; (b) the ingress position, or the TICK's id. Differs on: any failure; a call ordinal changes with verification and partition, a position does not.
4. **The reference run (959).** (a) `assemble` in the case's own topology; (b) one run per stream in the default topology. Differs on: a program whose output depends on the partition: (a) passes, (b) fails.
5. **What 957's report must do.** (a) One allocation under the right name, other findings allowed; (b) that and no other finding. Differs on: a planted operator that also disturbs the output.

## Where I looked, and what I did not check

Hardest at: 962 against the handler's visiting rule and the makers of the streams; 960 against the engine's batch loop (`exec.rs`); the plants against "first call included"; every earlier sentence on `unsafe`, `assemble` and allocation in the card-year tree, `abi-design.md` section 9 and `runtime-design.md` section 4.
I read some of the code (engine, handler, noting source, stream makers) to test whether the lines can hold; the findings on the text do not depend on it, B1, B4 and B7 do.
Not checked: anything by running it, so the visit counts of B1 are derived and not observed; the record counts of `hostile` and `hostile-payments`; whether the 24 cases fit the 5 minutes of the fast tier; the rules leaf beyond what the delta leans on.
