---
node: state
---

# Decision: An image of epoch 0 restores only at the beginning of the stream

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

- **C1, cost to take back**: major. A check can be relaxed in one release. A byte written into images stays in them.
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

- **G1: passes.**
- **C1: strong.** One condition.
- **C2: strong.** No caller restores an image of epoch 0.
- **C3: weak.** A host with prepared state must give it an epoch above 0, and then needs a CHECKPOINT of that epoch at the head of its ingress.
- **C4: strong.** "No run commits epoch 0, so no run resumes from it."

### D. An image of epoch 0 is accepted only with nothing consumed and nothing written

Epoch 0 means that no barrier has been committed. The ingress, egress and DLQ offsets of such an image must therefore all be 0. Any other value fails with `NC-E-INPUT-MISMATCH` before a sink is touched. With all three at 0 the run loads the image's slots and reads the ingress from its first record.

- **G1: passes.** The only accepted place is record 0, where nothing is skipped.
- **C1: strong.** One condition, no byte of the ABI, no public item.
- **C2: strong.** No caller restores an image of epoch 0. `murmuration` calls `check_ingress` with images it commits at accepted CHECKPOINTs, so from epoch 1 on. `quantum-bio` writes archives with all offsets 0 and epochs from 1, and never restores one into a run. `savepoint verify`, `inspect` and `export` and `validate_bytes` accept the same files as without the rule.
- **C3: strong.** Prepared state restores, as it does without the rule.
- **C4: strong.** The offsets say what the epoch says.

## Selection

**D.** A and B leave a way to skip records. C and D both close it. C also takes away prepared state, which works without any rule and harms nothing, and restoring that ability later would be a new promise, while D becomes C by dropping its one exception. The decision turns on the tenet *Bounded memory and atomic crash safety over in-place convenience*: a run that cannot say what it resumes from stops.

**The error.** `NC-E-INPUT-MISMATCH` (exit 65) is what restore reports for the mirror case, an epoch above 0 with offset 0. The file itself is valid, so `NC-E-SAVEPOINT-INVALID`, which `savepoint verify` would have to share, does not fit.

**What it does not do.** It is no defence against forgery: a header altered to an epoch above 0 whose CHECKPOINT stands before the named record is accepted. It also does not look at `slab_write_offset` or `barrier_timestamp_ns`: a prepared state may hold tickets into a slab that already exists, and the time has no effect on a run.

**What it obliges.** `gym/card-year` refuses every image of epoch 0 before the engine sees it and keeps doing so. Its engine attack N13 requires the bare engine to resume from such an image; it must require the refusal instead.

## What the other three need

**Another ingress with the same barriers.** Two steps are possible.

- *Compare `barrier_timestamp_ns` with the barrier record's `timestamp_ns`.* Both are in hand at restore, so this costs one comparison and no byte. It catches an ingress whose barriers carry other times. It does not catch an edited copy that keeps them, nor barriers without a time (`0`). A host that commits through `Store` with a time other than its barrier's and restores through `check_ingress` would be refused; no known host does.
- *A stream identity in the header.* The host gives the pipeline a 64-bit identity, such as a digest of a manifest or of a topic and partition. Every commit writes it and restore compares it. It fits the 12 reserved header bytes, with 0 for "none", so images of hosts that give none keep their bytes. It is a change of the ABI: the copybook, `nanocrick_abi.h`, the `Pod` struct and the layout cross-check change together, `CommitHeader` gains a field that every host building one must set, and a build without the field refuses an image that carries an identity, because it requires those bytes to be zero. The two pinned repositories meet this when they move their pin.

A digest of the consumed records that the engine keeps by itself is not a third way: checking it means reading the whole consumed prefix at every restore, which a live source may not be able to give.

**An image committed before the application marked its state.** Only the stream identity in the header covers it, because the header is complete from the first commit and slots are not.

**Neither image present.** The engine cannot tell the cases apart. Sinks with records and no image is what a kill before the first commit leaves, and that run must start over. It is also what a host leaves that deletes the images to start over, and what a loss of both files leaves. The host knows which it is. A builder option and a CLI flag by which it says "a savepoint must exist", with an error in place of the fresh start, would settle it without a byte of the ABI and without a change for a host that does not use it.

Each of these adds something a host has to say or a byte it has to carry, and each stands on its own. Until they exist, the duties are the host's (`state-design.md` §6, *What restore leaves to the host*).
