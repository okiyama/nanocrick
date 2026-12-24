# Lane `oracle-intake`

Read `~/projects/card-year-run/briefs/lane-rules.md` first and completely. It binds you: where it and this page differ, ask in your reply; do not guess.

**You build:** the first half of the independent oracle (package `nc-gym-card-oracle`, `gym/card-year/oracle/`, zero dependencies): the interface, the parameter refusals, and everything a record does on intake: the CRC, the host checks, the application checks and the legs of the facet AUTH. A second agent writes the settlement half (`src/settle.rs`) at the same time.

**Worktree:** `~/projects/nanocrick-cy-oracle-intake` on branch `cc/cy-oracle-intake` (already created; work only there). All paths below are relative to it.

**Your files:** `gym/card-year/oracle/src/lib.rs`, new files you add under `gym/card-year/oracle/src/` EXCEPT `settle.rs` (which belongs to the other agent and which you never open), and `gym/card-year/oracle/tests/intake.rs`, and new files you add beside them, each starting with the line `// lane: oracle-intake`.

**Requirement lines in scope** (in `docs/intent/gym/card-year/`):
- `rules/rules-specs.md`: every line of the facets WIRE and AUTH that binds the oracle (the preamble "Who is bound" says which do not)
- `proof/proof-specs.md`: the group "Interface of the oracle"

**Read before you write a test:**
- `AGENTS.md`, only the sections "Cross-Cutting Project Invariants" (item 4, integer arithmetic) and "Linked-Intent Development"
- `docs/intent/gym/card-year/rules/rules-design.md` (all of it; this is your source)
- `docs/intent/gym/card-year/rules/rules-specs.md`
- `docs/intent/gym/card-year/proof/proof-design.md` §9.1 ONLY (the interface you must implement, given as a Rust block)
- the skeleton of your own package: `gym/card-year/oracle/Cargo.toml`, `gym/card-year/oracle/src/lib.rs`, `gym/card-year/oracle/tests/`

**Do not read:** You are an independent second reading of the rules. The whole value of your work is that you have NOT seen how the other team reads them. Do not open anything under `gym/card-year/src/`, `gym/card-year/tests/`, `crates/`, `conformance/`, `docs/intent/core/`, `docs/intent/gym/card-year/card-year-design.md`, `docs/intent/gym/card-year/decisions/`, `docs/intent/gym/card-year/engine/`, `docs/intent/gym/card-year/world/`, any other section of the proof documents, any other worktree, or anything under `~/projects/card-year-run/scratch/` (models other readers built). If the rules text is not enough to decide a byte, that is a finding for your reply, not something to look up.

**Particular to this lane:**
- The two halves meet at ONE function, which the other agent implements in `src/settle.rs` and you call from `Model::push` for every accepted TICK (a TICK that passed every host check, whether or not it is effective), and at the type `Params` of §9.1: `pub(crate) fn apply_tick(table: &mut [u8], params: &Params, timestamp_ns: u64)`. `table` is the whole table, `slot_count × 64` bytes. Declare `mod settle;` in `lib.rs`. In your own worktree create `src/settle.rs` containing only that function with a `todo!()` body and never edit it again; at the merge the other agent's file replaces it.
- Everything else about a TICK is yours: its host checks, its dead letter, what `push` returns for it. Everything settlement does to slots is NOT yours: do not implement the facets SETTLE or STMT, not even as a helper.
- No dependency of any kind: your own CRC-32 (the rules give the polynomial and the known answer), your own little-endian helpers. State is a flat `Vec<u8>` of `slot_count × 64` bytes; `slots()` returns it. The comparison is byte for byte against the engine's savepoint export, so every reserved byte must be zero and every field at its offset.
- Tests may be table-driven (one test function walking the rows of a rules table, annotated with all the ids it covers), but every id in scope must be exercised by a row that would fail if that line were implemented wrongly. Test the known-answer record (§3.6), every row of every check and decision table, and above all hostile inputs: repeated, missing, reordered and orphaned legs, request numbers below, inside and beyond the decision log, values at every bound.
- A test that needs settlement (the worked example of §10) is written now and marked `#[ignore = "needs lane oracle-settle"]`.

**Sequence:**
1. Read. 2. Write the failing tests, one or more per requirement line in scope, each annotated `// @spec <ID>`. 3. Run them; see them fail for the right reason. 4. STOP 1: reply as lane-rules.md says and wait.
5. When told to continue (you may also be told to merge `cc/card-year` first): implement until your tests pass, annotate entry points with `// @spec`, commit on your branch, STOP 2: reply as lane-rules.md says.
A requirement line with two readings is reported, never silently resolved.
