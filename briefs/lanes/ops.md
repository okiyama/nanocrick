# Lane `ops`

Read `~/projects/card-year-run/briefs/lane-rules.md` first and completely. It binds you: where it and this page differ, ask in your reply; do not guess.

**You build:** the three intake operators `card.edge`, `card.network` and `card.issuer` (module `ops` of `nc-gym-card`).

**Worktree:** `~/projects/nanocrick-cy-ops` on branch `cc/cy-ops` (already created; work only there). All paths below are relative to it.

**Your files:** every file whose first line is `// lane: ops` (find them with `grep -rlx --include='*.rs' '// lane: ops' gym/card-year`), and new files you add beside them, each starting with the line `// lane: ops`.

**Requirement lines in scope** (in `docs/intent/gym/card-year/`):
- `engine/engine-specs.md`: facet OPS
- `rules/rules-specs.md`: "WIRE: application checks" (performed by `card.edge`), facet AUTH (performed by `card.issuer`, with the issuer route computed by `card.network`), and the WIRE lines on what reaches egress and the dead letters as far as an operator's verdict decides it

**Read before you write a test:**
- `AGENTS.md` (sections "Cross-Cutting Project Invariants" and "Linked-Intent Development"), `docs/intent/gym/card-year/card-year-design.md`
- `docs/intent/gym/card-year/rules/rules-design.md` §1 to §5 and §8 to §11, `rules/rules-specs.md`
- `docs/intent/gym/card-year/engine/engine-design.md` §1 to §3 and §6, `engine/engine-specs.md`
- the engine's operator contract: `crates/nanocrick-core/src/pipeline/mod.rs` (trait `Operator`, verdicts, owned bytes, scratch), `crates/nanocrick-abi/src/lib.rs` (`WireRecord`, `StateSlot`), `docs/intent/core/abi/abi-design.md`, and `~/projects/card-year-run/recon/engine-api.md`
- the skeleton itself: your own files and the public signatures of the modules you call (`gym/card-year/src/lib.rs` and each `mod.rs`)

**Do not read:** Do not open anything under `gym/card-year/oracle/` or its worktrees: the oracle is an independent reading of the same rules and must stay one.

**Particular to this lane:**
- Test each operator by calling it directly on hand-built records and slots (through the `wire` module's helpers), row by row of the rules' tables, and with every byte pattern the host can let through: an operator must never panic and must wrap every sum.
- Assert ownership in tests: after each call, every slot byte outside the operator's declared mask and every scratch byte it does not own is unchanged.
- No allocation per record.

**Sequence:**
1. Read. 2. Write the failing tests, one or more per requirement line in scope, each annotated `// @spec <ID>`. 3. Run them; see them fail for the right reason. 4. STOP 1: reply as lane-rules.md says and wait.
5. When told to continue (you may also be told to merge `cc/card-year` first): implement until your tests pass, annotate entry points with `// @spec`, commit on your branch, STOP 2: reply as lane-rules.md says.
A requirement line with two readings is reported, never silently resolved.
