# Lane `oracle-settle`

Read `~/projects/card-year-run/briefs/lane-rules.md` first and completely. It binds you: where it and this page differ, ask in your reply; do not guess.

**You build:** the second half of the independent oracle (package `nc-gym-card-oracle`, `gym/card-year/oracle/`, zero dependencies): the settlement step, that is everything an accepted TICK does to the table (facets SETTLE and STMT). Another agent writes the intake half (`src/lib.rs` and the rest) at the same time.

**Worktree:** `~/projects/nanocrick-cy-oracle-settle` on branch `cc/cy-oracle-settle` (already created; work only there). All paths below are relative to it.

**Your files:** `gym/card-year/oracle/src/settle.rs` (create it), new files you add under `gym/card-year/oracle/src/settle/` if you need them, and `gym/card-year/oracle/tests/settle.rs` if you want integration tests (unit tests inside `settle.rs` are fine and simpler, since the function is `pub(crate)`), and new files you add beside them, each starting with the line `// lane: oracle-settle`.

**Requirement lines in scope** (in `docs/intent/gym/card-year/`):
- `rules/rules-specs.md`: every line of the facets SETTLE and STMT, and the WIRE lines they rest on (time and money, identifiers, slots)

**Read before you write a test:**
- `AGENTS.md`, only the sections "Cross-Cutting Project Invariants" (item 4, integer arithmetic) and "Linked-Intent Development"
- `docs/intent/gym/card-year/rules/rules-design.md` (all of it; this is your source)
- `docs/intent/gym/card-year/rules/rules-specs.md`
- `docs/intent/gym/card-year/proof/proof-design.md` §9.1 ONLY (the type `Params` you are given)
- the skeleton of the package: `gym/card-year/oracle/Cargo.toml` and `gym/card-year/oracle/src/lib.rs` (read `Params` there; do not edit the file)

**Do not read:** You are an independent second reading of the rules. The whole value of your work is that you have NOT seen how the other team reads them. Do not open anything under `gym/card-year/src/`, `gym/card-year/tests/`, `crates/`, `conformance/`, `docs/intent/core/`, `docs/intent/gym/card-year/card-year-design.md`, `docs/intent/gym/card-year/decisions/`, `docs/intent/gym/card-year/engine/`, `docs/intent/gym/card-year/world/`, any other section of the proof documents, any other worktree, or anything under `~/projects/card-year-run/scratch/` (models other readers built). If the rules text is not enough to decide a byte, that is a finding for your reply, not something to look up.

**Particular to this lane:**
- The two halves meet at ONE function, which you implement and the other agent calls for every accepted TICK (a TICK that passed every host check, whether or not it is effective): `pub(crate) fn apply_tick(table: &mut [u8], params: &Params, timestamp_ns: u64)` in `src/settle.rs`, with `use crate::Params;`. `table` is the whole table, `slot_count × 64` bytes, slot `s` at bytes `64 × s ..= 64 × s + 63`. To compile and test alone, add the single line `mod settle;` to `src/lib.rs` in your worktree and nothing else there (the other agent adds the same line; the merge is then clean).
- The function decides by itself whether the TICK is effective and does what the rules say in either case. Its writes are a function of `table`, `params` and `timestamp_ns` alone: no state outside the table.
- Derive privately whatever you need from `Params` (the number of cycles `C`, slot ids, dates): do not wait for helpers from the other half and do not read its files. No dependency of any kind.
- Test on hand-built tables: the worked example's settlement steps, every state in the confirm and post rules and their order, several days closed by one TICK, every cycle day, the due date at month ends and in February 2028, TICKs that are not effective, the bytes a step may not touch, values at every bound, wrapping.
- Tests may be table-driven (annotated with all the ids they cover), but every id in scope must be exercised by a row that would fail if that line were implemented wrongly.
- Keep it simple and obviously right rather than fast, but one step must be one pass over the table, not quadratic: the generator pushes every record of a stream through this model.

**Sequence:**
1. Read. 2. Write the failing tests, one or more per requirement line in scope, each annotated `// @spec <ID>`. 3. Run them; see them fail for the right reason. 4. STOP 1: reply as lane-rules.md says and wait.
5. When told to continue (you may also be told to merge `cc/card-year` first): implement until your tests pass, annotate entry points with `// @spec`, commit on your branch, STOP 2: reply as lane-rules.md says.
A requirement line with two readings is reported, never silently resolved.
