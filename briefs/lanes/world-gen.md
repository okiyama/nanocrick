# Lane `world-gen`

Read `~/projects/card-year-run/briefs/lane-rules.md` first and completely. It binds you: where it and this page differ, ask in your reply; do not guess.

**You build:** the generator itself: keyed draws, accounts and merchants, purchase attempts, authorization requests, the reference model seam with the clearings, stream order with the control records, and `generate` / `generate_with` (module `world` of `nc-gym-card`).

**Worktree:** `~/projects/nanocrick-cy-world-gen` on branch `cc/cy-world-gen` (already created; work only there). All paths below are relative to it.

**Your files:** every file under `gym/card-year/src/world/` whose first line is `// lane: world-gen` and `gym/card-year/tests/world-gen.rs`, and new files you add beside them, each starting with the line `// lane: world-gen`.

**Requirement lines in scope** (in `docs/intent/gym/card-year/`):
- `world/world-specs.md`: the groups "Keyed draws", "Accounts and merchants", "Purchase attempts", "Authorization requests", "Reference model and clearings" and "Stream order and control records"

**Read before you write a test:**
- `AGENTS.md` (sections "Cross-Cutting Project Invariants" and "Linked-Intent Development"), `docs/intent/gym/card-year/card-year-design.md`
- `docs/intent/gym/card-year/world/world-design.md` (all), `world/world-specs.md`
- `docs/intent/gym/card-year/rules/rules-design.md` §2, §3 and §9 (what a record is and what a well-formed stream is)
- `docs/intent/gym/card-year/proof/proof-design.md` §9.1 (the oracle's interface, which the adapter of `generate` calls)
- `crates/nanocrick-datagen/src/lib.rs` (`SplitMix64`, `splitmix64_once`)
- the skeleton itself: your own files and the public signatures of the modules you call (`gym/card-year/src/lib.rs` and each `mod.rs`)

**Do not read:** Do not open `gym/card-year/oracle/src` beyond the public signatures in its `lib.rs`. The other files of `src/world/` belong to the lanes `world-params`, `world-check` and `world-mutate`.

**Particular to this lane:**
- The stream must be reproducible to the byte. The manifest printed in world-design.md §6.1 is the known answer for the `slice` parameters (two independent throwaway models reproduced it, `ingress_sha256` included); the test that regenerates it needs the finished oracle, so write it now and mark it ignored for lane `oracle-intake`.
- Until the oracle is merged, test through `generate_with`, with small stub models (approve everything; decline everything; dead-letter the k-th record) on small parameter sets.
- Never hold the whole stream in memory. The file writing itself (temporary name, sync, rename) is lane `world-params`'s: call its functions as the skeleton declares them.

**Sequence:**
1. Read. 2. Write the failing tests, one or more per requirement line in scope, each annotated `// @spec <ID>`. 3. Run them; see them fail for the right reason. 4. STOP 1: reply as lane-rules.md says and wait.
5. When told to continue (you may also be told to merge `cc/card-year` first): implement until your tests pass, annotate entry points with `// @spec`, commit on your branch, STOP 2: reply as lane-rules.md says.
A requirement line with two readings is reported, never silently resolved.
