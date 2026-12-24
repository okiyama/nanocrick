---
node: state
---

# Decision: No run resumes from an image of epoch 0

## Context

A savepoint image names a place in its ingress (`ingress_record_offset`) and the CHECKPOINT that stands directly before that place (`epoch_id`). Restore reads that one record and refuses when it is not the CHECKPOINT of that epoch. This is the only check that ties an image to its ingress, and it comes before the sinks are truncated.

Epoch 0 has no CHECKPOINT. The last committed epoch of a fresh run is 0 and a CHECKPOINT must exceed it (`NC-CORE-ABI-026`), so the first commit of any run is epoch 1 or later. An image of epoch 0 can still pass validation. A host can build one with `savepoint::image` or `Store::commit`, for example to start a run from prepared state, and a header can be altered and its CRC recomputed. Without a rule of its own, such an image resumes at whatever record it names. Records before that place are never processed, the sinks are cut to the image's offsets, and the run ends with success and wrong output.

That is one of four ways in which a savepoint and its ingress can come apart:

1. An image of epoch 0 names any record.
2. An ingress with a CHECKPOINT of the same epoch at the same place, but other records, is accepted.
3. An application that writes a stream identity into its slots has none in an image committed before it wrote the first one.
4. With neither image present, a run starts over and empties the sinks, whatever they held.

This decision answers the first. *What the other three need* states why they are separate.

**What the engine can know.** At restore it has the header, the slots, the length of each sink, and any ingress record it seeks to. It does not have the consumed prefix without reading all of it, and a live source may no longer hold it.

## Decision Elements

**Gates**

- **G1, no silent loss.** No image of epoch 0 makes a run skip ingress records and end with success.

**Weighted criteria**

- **C1, cost to take back**: major. A refusal can be relaxed later and breaks nobody. An acceptance is a promise, and tightening it breaks the host that relied on it. A byte written into images stays in them.
- **C2, callers keep working**: major. `nc-rust`, `conformance/`, `gym/fraud-velocity`, `gym/card-year`, `zoo/ants`, `zoo/petri` and the two repositories that pin this one (`murmuration`, `quantum-bio`) see no change in a correct run.
- **C3, prepared state stays possible**: moderate. A host may start a stream from state it computed elsewhere.
- **C4, a rule a reader can predict**: moderate. It follows from what epoch 0 means.

## Options in the Domain

### A. The engine stays as it is; the design states the host's duty

Restore keeps skipping the barrier check for epoch 0, and the design says that a host must not present an image of epoch 0 with a later offset. The case for it: no run of the engine writes such an image, so it takes a host's mistake or a deliberate edit, and an editor who can recompute a CRC can also alter slots and recompute the Merkle root. The engine does not claim to resist forgery.

- **G1: eliminated.** The run skips records and reports success.
- **C1: strong.** Nothing changes.
- **C2: strong.** Nothing changes.
- **C3: strong.** Prepared state restores.
- **C4: weak.** Every host has to read the header itself, before a run, to keep a rule the engine could check in one comparison.

### B. Epoch 0 is checked like every other epoch

The condition `epoch_id > 0` is dropped: the record before the offset must be a CHECKPOINT with `sequence_id = 0`.

- **G1: eliminated.** An ingress may hold a CHECKPOINT with `sequence_id = 0`. A run dead-letters it (`BARRIER_REGRESSION`) and commits nothing there, yet restore, which does not repeat that check, would take it for the barrier of epoch 0.
- **C1: strong.** One condition.
- **C2: strong.** No caller restores an image of epoch 0.
- **C3: weak.** An image at offset 0 has no record before it and is refused.
- **C4: partial.** One rule for all epochs, but it looks for a barrier that no run accepts.

### C. Every image of epoch 0 is refused

Restore fails with `NC-E-INPUT-MISMATCH` before it reads the ingress or touches a sink, whatever the image's offsets are. An image that belongs to another profile or slot count fails earlier, with `NC-E-SAVEPOINT-CONFIG`, as at any epoch.

- **G1: passes.** No such image resumes.
- **C1: strong.** One condition, no byte of the ABI, no public item; accepting some of these images later breaks nobody.
- **C2: strong.** No caller restores an image of epoch 0, except attack N13 of `gym/card-year`, which forges one to show the behaviour (*What it obliges*). `nc-rust`, `conformance/`, `gym/fraud-velocity` and the two zoo exhibits restore only what a run committed. `gym/card-year` refuses epoch 0 before the engine sees it. `murmuration` calls `check_ingress` with images it commits at accepted CHECKPOINTs, so from epoch 1 on. `quantum-bio` writes archives of epoch 1 and later and restores none into a run. `savepoint verify`, `inspect`, `export` and `validate_bytes` accept the same files as without the rule.
- **C3: weak.** An image of epoch 0 no longer carries prepared state. Another way remains, for a host that controls the head of its ingress (*Selection*).
- **C4: strong.** No run commits epoch 0, so no run resumes from it.

### D. An image of epoch 0 is accepted when its ingress, egress and DLQ offsets are all 0

Epoch 0 then means that nothing was consumed and nothing written. The run loads the image's slots and reads the ingress from record 0. A host starts a stream from prepared state with one call to `savepoint::image` and an ingress it need not change.

- **G1: passes.** The only accepted place is record 0, where nothing is skipped.
- **C1: weak.** It promises a way to start from prepared state that cannot be withdrawn without breaking its users.
- **C2: strong.** As C.
- **C3: strong.** Prepared state restores directly.
- **C4: partial.** The offsets agree with the epoch, but nothing in the image tells prepared state from the image of a later epoch whose epoch and offsets were set to 0. That one is accepted too: its slots already hold the records, the run applies them a second time, and it ends with success.

## Selection

**C.** A and B leave a way to skip records. D closes that and leaves a way to apply records twice, for a use that no caller has. C closes both, and it is the choice that can be relaxed later. No tenet of the project decides this; the gate and the cost of taking it back do.

**What it takes from a host.** A host that computed its first state elsewhere cannot hand it to a run as an image of epoch 0. It can do this instead: give the image an epoch `E` of 1 or more, `ingress_record_offset = 1` and egress and DLQ offsets of 0, and put a CHECKPOINT with `sequence_id = E` at the head of the ingress. Restore then finds the barrier it asks for, and the run starts at record 1 on the prepared slots. The epochs of the later CHECKPOINTs must be above `E`. This way out has limits:

- *The stream is numbered to fit.* `E` is at least 1, so a stream whose own CHECKPOINTs start at 1 has its CHECKPOINT 1 dead-lettered (`BARRIER_REGRESSION`). Nothing is committed there, and the run still ends with success.
- *The host controls record 0.* A host written in Rust can wrap its `Source` and present the CHECKPOINT itself. A host that gives `nc-rust` a file or a pipe it cannot change has no such place.
- *The JSONL and Parquet adapters of `nanocrick-ingress` cannot take it.* They make a CHECKPOINT only after an accepted data record and number epochs from 1, so their record 0 is never one. A host on these adapters has no way to start from prepared state.

**Where the rule lives.** In `restore::check_ingress`, which `Pipeline::run` calls and which a host with a loop of its own calls as well, so both are protected.

**The error.** `NC-E-INPUT-MISMATCH` (exit 65) is what restore reports for the mirror case, an epoch above 0 with offset 0. The file itself is valid, so `NC-E-SAVEPOINT-INVALID`, which `savepoint verify` would have to share, does not fit.

**What it does not do.** It is no defence against forgery. A header altered to an epoch above 0 whose CHECKPOINT stands before the record it names is accepted, and so are altered slots under a recomputed Merkle root.

**What it obliges.** `gym/card-year` attacks the bare engine with images of epoch 0 (attack N13) and requires it to resume from them. That attack, its requirement lines and the texts that describe the engine's behaviour must state the refusal.

## What the other three need

**Another ingress with the same barriers.** Two steps are possible.

- *Compare `barrier_timestamp_ns` with the barrier record's `timestamp_ns`.* Both are in hand at restore, so this costs one comparison, no byte, and a change of `NC-CORE-STATE-036`. It catches an ingress whose barriers carry other times. It does not catch an ingress that keeps the times: an edited copy with other amounts (engine attack N1 of `gym/card-year`), two generated streams whose barrier times follow from the record index alone, or barriers without a time (`0`). It says nothing about epoch 0. A host that commits through `Store` with a time other than its barrier's and restores through `check_ingress` would be refused; no known host does.
- *A stream identity in the header.* The host gives the pipeline a 64-bit identity, such as a digest of a manifest or of a topic and partition. Every commit writes it and restore compares it. It fits the 12 reserved header bytes, with 0 for "none", so images of hosts that give none keep their bytes. It is a change of the ABI: the copybook, `nanocrick_abi.h`, the `Pod` struct and the layout cross-check change together, `CommitHeader` gains a field that every host building one must set, and a build without the field refuses an image that carries an identity, because it requires those bytes to be zero. The two pinned repositories meet this when they move their pin.

A digest of the consumed records that the engine keeps by itself is not a third way: checking it means reading the whole consumed prefix at every restore, which a live source may not be able to give.

**An image committed before the application marked its state.** Only the stream identity in the header covers it, because the header is complete from the first commit and slots are not.

**Neither image present.** The engine cannot tell the cases apart. Sinks with records and no image is what a kill before the first commit leaves, and that run must start over. It is also what a host leaves that deletes the images to start over, and what a loss of both files leaves. The host knows which it is. A builder option and a CLI flag by which it says "a savepoint must exist", with an error in place of the fresh start, would settle it without a byte of the ABI and without a change for a host that does not use it.

Each of these adds something a host has to say or a byte it has to carry, and each stands on its own. Until they exist, the duties are the host's (`state-design.md` §6, *What restore leaves to the host*).
