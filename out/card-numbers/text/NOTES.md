# Notes, text of rules version 21 (card numbers resolved in front of the engine)

Worktree `/home/julian/Projects/nanocrick-numbers-text`, branch `cc/numbers-text`, base `ace46660`.

## Found by reading the engine (nothing run)

- Resolve before the lookup: `crates/nanocrick-core/src/pipeline/exec.rs` `Ingress::next` (326-352) calls `source.pull` (333); the slot is taken later in `Operator::apply_batch` (`pipeline/mod.rs` 331-347). `Source` is public (`pipeline/mod.rs` 372-405, NC-CORE-RT-069). The card year already wraps it (`gym/card-year/src/run/assemble/addressed.rs`).
- Durable before the pull returns: precedent `crates/nanocrick-ingress/src/engine.rs` `pull`; contract NC-CORE-RT-074.
- Committed length: `exec.rs` 377-381 (read once per valid CHECKPOINT), 499-513, `savepoint.rs` 326, 641-643, header bytes 104..111.
- Restart: `exec.rs` 677 on: selection, `check_ingress`, `prepare_sinks`, `restore_sidecar` (701), first pull.
- So all four can be done outside the engine.

## Traps found

1. `FileSource` does not stop at a CHECKPOINT. The resolver holds back what is behind one.
2. `check_ingress` seeks and pulls one record before `restore_sidecar`: the resolver touches nothing until then; `seek` drops what is held.
3. `card.edge` cannot tell a resolved request from one that named an account: hence `domain_id` 0.
4. The probe calls every Storage call outside restore and commit "after"; no kill class reaches a write of `numbers.bin` during the run. Needs a class.
5. The probe takes a read at offset 0 of 128 bytes or more in a restore for a savepoint header: tell files apart by path.
6. The power model wants one call order in every partition; calls of stage 0 interleave with those of the sinks. Count per file.
7. Seams.storage is moved and not Clone: a fifth seam.

## Log

- 30 Dec 17:30: reading finished but for the last pages; nothing written before this file.
