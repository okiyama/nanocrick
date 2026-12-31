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
- 30 Dec 18:00: engine §13, world §17, proof §19 written in `parts/`; shared edits by `shared_edits.py` + `edits.py` from the base commit, so they can be run again.
- `number_given_twice` first gave the number to an account whose place was settled: nothing changed in half of the cases. The model of the generator and world §17.6 now ask for a free place.
- Three misreadings about creations and two about the form of a request showed on no stream: stream `forms` in `numbers_kills.py`.
- "14 among the values in rule 2.7.1" in the draft is right (I had doubted it); the nearer place is the section on declined purchases without a card.
- 30 Dec 18:53: all runs of `FOR-INSPECTOR.md` finished; no suspend since 15:12.
- 30 Dec 19:30 to 21:43 and 31 Dec from 13:48: fix round, see `FOR-INSPECTOR.md`. Stopped once by a usage limit; nothing was lost.
- The rule of the front page changed under this text: a refused leg is a dead letter. `Closed` in `numbers_a.py` is version 12 with that rule, until the base has it.
- `PROOF-050` promised 0 dead letters for a good stream; at 21 there are some. Found while the front rule was carried over (`PROOF-1538`).
