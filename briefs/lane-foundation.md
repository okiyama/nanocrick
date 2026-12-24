# Lane 0: the interface skeleton of `gym/card-year`, then the `wire` module

Read `~/projects/card-year-run/briefs/lane-rules.md` first; its rules hold for you, with the two
differences stated here. You work directly in `~/projects/nanocrick-card-year` on the branch
`cc/card-year` (not in a worktree of your own), you never commit (the coordinator does), and your
first job is an exception to "tests first": it writes signatures only, no behaviour.

About a dozen engineers will each build one module of this crate tonight, in parallel, in separate
git worktrees, tests first. They meet only at the public items your skeleton names. Whatever you
leave vague, each of them will invent differently, and the parts will not join. So the skeleton must
(a) compile, (b) name every item that crosses a module boundary with its exact Rust signature, and
(c) say in a doc comment what the item is and which design section and requirement lines define it.

## Read (all of it; this is the whole design)
In `~/projects/nanocrick-card-year/docs/intent/gym/card-year/`:
- `card-year-design.md` (parent; the package table in §3)
- `rules/rules-design.md` and `rules/rules-specs.md` (time, money, id plan, record and slot bytes)
- `engine/engine-design.md` and `engine/engine-specs.md` (operators, `Settlement`, `assemble`,
  `check_images`, `start`, the outcome, exit codes)
- `world/world-design.md` and `world/world-specs.md` (parameters, manifest, `generate`, `check`,
  `mutate`, `manifest_for_edited`, the reference-model trait; the design has an interface section)
- `proof/proof-design.md` §1.2, §1.3, §2, §4, §5.1 to §5.4, §8, §9 and `proof/proof-specs.md`
  (modules of `src/proof/`, commands, the digest, the oracle's interface in §9.1)
And the engine's public API that these build on: `crates/nanocrick/src/lib.rs` (the facade),
`crates/nanocrick-core/src/pipeline/mod.rs` (`PipelineBuilder`, `Operator`, `TickHandler`, `Source`,
`Sink`, `RunReport`), `crates/nanocrick-core/src/savepoint.rs` (`Storage`, `validate_bytes`),
`crates/nanocrick-abi/src/lib.rs` (`WireRecord`, `StateSlot`, CRC), and
`~/projects/card-year-run/recon/engine-api.md` (a guide to those files with a working skeleton in §9).

## Job 1: the skeleton (signatures only)
Existing files: `gym/card-year/Cargo.toml`, `src/lib.rs`, `src/main.rs`, `src/{wire,ops,settle,run,world,proof}/mod.rs`
(one comment line each), `gym/card-year/oracle/{Cargo.toml,src/lib.rs}`. You may restructure the
inside of `gym/card-year/` freely; do not touch anything outside it except to read.

Write, with `todo!()` bodies (or trivial constant bodies where a `todo!()` would be silly):
1. `wire`: constants (layout id, profile id, record kinds, decision codes, state and flag values,
   `MAX_AMOUNT`, `DAY_NS`), the id plan and run constants as one type built from the run parameters
   (`slot_count`, `auth(a)`, `ledger(a)`, `statement(a, c)`, `approval(a, n)`, the inverse "which kind
   and which account is slot s", `OPEN_NS`/`START_NS`/`END_NS`, the conversion of a timestamp to stored
   seconds and to a day), record helpers (build a data record of each kind and each control record
   with CRC, read the payload fields), and one typed view per slot kind (WORLD, AUTH, LEDGER,
   STATEMENT, APPROVAL) that reads and writes each field at its offset on a `&[u8; 64]` /
   `&mut [u8; 64]` (or on `StateSlot`), plus date conversion (`YYYY-MM-DD` to day number and back).
   One file per concern (for example `wire/consts.rs`, `plan.rs`, `record.rs`, `slots.rs`, `date.rs`).
2. `ops`: the three operator types with constructors that take the run constants; one file each.
3. `settle`: `Settlement` with its constructor.
4. `run`: `Topology`, the options and wrapper types, `Expected`, `Outcome`, `Verdict`, the error type
   carrying an exit code, and `assemble`, `check_images`, `start`, each in its own file, plus the
   derivation of `RUN_TAG` and of the run constants from a parsed manifest.
5. `world`: `WorldParams` and the two named sets, `Manifest`, the error type, the keyed draw helpers,
   the reference-model trait and the adapter over the oracle, `generate` (and its entry point that
   takes a model), `check` with its property ids and report type, `mutate` with its request type and
   kind enum, `manifest_for_edited`. Files: `params.rs`, `manifest.rs`, `draw.rs`, `generate.rs`
   (split further if the design suggests it), `check.rs`, `mutate.rs`, `edited.rs`.
6. `proof`: one file per module of proof-design.md §1.2, each with its entry function and report
   type, plus the shared types several of those modules need: the run directory and its file names,
   the scale (`fast`, `release`, `long`), the suite report with planned / landed / evaluated counts and
   floors (§1.3), the epoch evidence line, the plan of one kill, the fixtures table. Put shared types
   in `proof/mod.rs` or `proof/common.rs`. Add `proof/cli.rs` for argument parsing and dispatch;
   `src/main.rs` only calls it.
7. `oracle` (`gym/card-year/oracle/src/lib.rs`): exactly the interface of proof-design.md §9.1, with
   `todo!()` bodies. This package keeps zero dependencies and must not mention any type of
   `nc-gym-card` or of a nanocrick crate.
8. `src/lib.rs` and every `mod.rs` declare all submodules and re-export the cross-module items, so
   that no later engineer needs to edit a `mod.rs` or `lib.rs` to add a file. If you foresee a file
   someone will need (for example `tests/` helpers), create it now with a comment.

Rules for the skeleton:
- Take names from the designs. Where a design names an item, use that name; where it gives a Rust
  block, use it verbatim. Where the designs leave a signature open, choose the simplest one that all
  callers named in the designs can use, and list your choice in the reply.
- Where two designs disagree about a shared item, do NOT pick silently: write the stub one way, mark
  it `// FORK: <both readings>`, and put it at the top of your reply.
- Doc comment on every public item: one or two lines, the design section, and the requirement ids it
  serves when the specs file names them. No behaviour beyond what the designs say.
- No `unsafe`, no new dependencies, no behaviour. `cargo build -p nc-gym-card -p nc-gym-card-oracle`
  must succeed with `CARGO_BUILD_JOBS=6`, and `cargo test -p nc-gym-card -p nc-gym-card-oracle --no-run`
  must compile. Warnings for unused items are acceptable; do not silence them crate-wide.
- The FIRST line of every `.rs` file you create is exactly `// lane: <name>`, naming the lane that
  will own the file. Use exactly these lane names and no others:
  `wire`; `oracle`; `ops`; `settle`; `run`;
  `world-core` (params, manifest, draws, generate); `world-check`; `world-mutate` (mutate and edited);
  `proof-core` (cli, shared types, run directory, digest, the `run`, `export` and `report` commands);
  `proof-kill` (probe, schedule, plans, the `kills` suite); `proof-barriers` (exhaustive barrier kills);
  `proof-check` (the invariant checker); `proof-compare` (comparison with the oracle);
  `proof-matrix` (matrix, fixtures, determinism);
  `proof-sim` (sim runner and sweeps, power, engine_attacks);
  `proof-evidence` (external, mutants, measure, the evidence files);
  `coordinator` (`lib.rs`, every `mod.rs`, `main.rs`, `Cargo.toml`: nobody but the coordinator edits these later).
  Give each lane its own files: no file is shared by two lanes. Integration tests go in
  `gym/card-year/tests/<lane>.rs` (create one empty file per lane, first line `// lane: <name>`) and
  `gym/card-year/oracle/tests/oracle.rs`; unit tests stay in the lane's own files.

STOP after Job 1 and reply (max 300 words): FORKS first; then the list of files with their lane; the
signature choices you made that no design fixed; anything in the designs that could not be expressed
as an interface (and why); the build result. Do not start Job 2 until told.

## Job 2 (only when told): implement `wire`, tests first
Scope: every requirement line of `rules/rules-specs.md` in the facet `WIRE` that concerns encoding,
decoding, the id plan, time and money arithmetic and the known-answer record, as far as it is a
property of the `wire` module and not of an operator. Follow lane-rules.md: failing tests with
`// @spec` ids, stop and report, then code.
