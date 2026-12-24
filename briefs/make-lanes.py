#!/usr/bin/env python3
"""Writes one dispatch brief per implementation lane into briefs/lanes/."""
import os, textwrap
D = "docs/intent/gym/card-year"
COMMON_READ = "`AGENTS.md` (sections \"Cross-Cutting Project Invariants\" and \"Linked-Intent Development\"), `%s/card-year-design.md`" % D

LANES = {
 "oracle-intake": dict(
  what="the first half of the independent oracle (package `nc-gym-card-oracle`, `gym/card-year/oracle/`, zero dependencies): the interface, the parameter refusals, and everything a record does on intake: the CRC, the host checks, the application checks and the legs of the facet AUTH. A second agent writes the settlement half (`src/settle.rs`) at the same time",
  specs=["`rules/rules-specs.md`: every line of the facets WIRE and AUTH that binds the oracle (the preamble \"Who is bound\" says which do not)",
         "`proof/proof-specs.md`: the group \"Interface of the oracle\""],
  read=["`rules/rules-design.md` (all of it; this is your source)", "`rules/rules-specs.md`", "`proof/proof-design.md` §9.1 ONLY (the interface you must implement, given as a Rust block)"],
  common="`AGENTS.md`, only the sections \"Cross-Cutting Project Invariants\" (item 4, integer arithmetic) and \"Linked-Intent Development\"",
  skeleton="the skeleton of your own package: `gym/card-year/oracle/Cargo.toml`, `gym/card-year/oracle/src/lib.rs`, `gym/card-year/oracle/tests/`",
  files="`gym/card-year/oracle/src/lib.rs`, new files you add under `gym/card-year/oracle/src/` EXCEPT `settle.rs` (which belongs to the other agent and which you never open), and `gym/card-year/oracle/tests/intake.rs`",
  forbid="You are an independent second reading of the rules. The whole value of your work is that you have NOT seen how the other team reads them. Do not open anything under `gym/card-year/src/`, `gym/card-year/tests/`, `crates/`, `conformance/`, `docs/intent/core/`, `docs/intent/gym/card-year/card-year-design.md`, `docs/intent/gym/card-year/decisions/`, `docs/intent/gym/card-year/engine/`, `docs/intent/gym/card-year/world/`, any other section of the proof documents, any other worktree, or anything under `~/projects/card-year-run/scratch/` (models other readers built). If the rules text is not enough to decide a byte, that is a finding for your reply, not something to look up.",
  notes=["The two halves meet at ONE function, which the other agent implements in `src/settle.rs` and you call from `Model::push` for every accepted TICK (a TICK that passed every host check, whether or not it is effective), and at the type `Params` of §9.1: `pub(crate) fn apply_tick(table: &mut [u8], params: &Params, timestamp_ns: u64)`. `table` is the whole table, `slot_count × 64` bytes. Declare `mod settle;` in `lib.rs`. In your own worktree create `src/settle.rs` containing only that function with a `todo!()` body and never edit it again; at the merge the other agent's file replaces it.",
         "Everything else about a TICK is yours: its host checks, its dead letter, what `push` returns for it. Everything settlement does to slots is NOT yours: do not implement the facets SETTLE or STMT, not even as a helper.",
         "No dependency of any kind: your own CRC-32 (the rules give the polynomial and the known answer), your own little-endian helpers. State is a flat `Vec<u8>` of `slot_count × 64` bytes; `slots()` returns it. The comparison is byte for byte against the engine's savepoint export, so every reserved byte must be zero and every field at its offset.",
         "Tests may be table-driven (one test function walking the rows of a rules table, annotated with all the ids it covers), but every id in scope must be exercised by a row that would fail if that line were implemented wrongly. Test the known-answer record (§3.6), every row of every check and decision table, and above all hostile inputs: repeated, missing, reordered and orphaned legs, request numbers below, inside and beyond the decision log, values at every bound.",
         "A test that needs settlement (the worked example of §10) is written now and marked `#[ignore = \"needs lane oracle-settle\"]`."]),
 "oracle-settle": dict(
  what="the second half of the independent oracle (package `nc-gym-card-oracle`, `gym/card-year/oracle/`, zero dependencies): the settlement step, that is everything an accepted TICK does to the table (facets SETTLE and STMT). Another agent writes the intake half (`src/lib.rs` and the rest) at the same time",
  specs=["`rules/rules-specs.md`: every line of the facets SETTLE and STMT, and the WIRE lines they rest on (time and money, identifiers, slots)"],
  read=["`rules/rules-design.md` (all of it; this is your source)", "`rules/rules-specs.md`", "`proof/proof-design.md` §9.1 ONLY (the type `Params` you are given)"],
  common="`AGENTS.md`, only the sections \"Cross-Cutting Project Invariants\" (item 4, integer arithmetic) and \"Linked-Intent Development\"",
  skeleton="the skeleton of the package: `gym/card-year/oracle/Cargo.toml` and `gym/card-year/oracle/src/lib.rs` (read `Params` there; do not edit the file)",
  files="`gym/card-year/oracle/src/settle.rs` (create it), new files you add under `gym/card-year/oracle/src/settle/` if you need them, and `gym/card-year/oracle/tests/settle.rs` if you want integration tests (unit tests inside `settle.rs` are fine and simpler, since the function is `pub(crate)`)",
  forbid="You are an independent second reading of the rules. The whole value of your work is that you have NOT seen how the other team reads them. Do not open anything under `gym/card-year/src/`, `gym/card-year/tests/`, `crates/`, `conformance/`, `docs/intent/core/`, `docs/intent/gym/card-year/card-year-design.md`, `docs/intent/gym/card-year/decisions/`, `docs/intent/gym/card-year/engine/`, `docs/intent/gym/card-year/world/`, any other section of the proof documents, any other worktree, or anything under `~/projects/card-year-run/scratch/` (models other readers built). If the rules text is not enough to decide a byte, that is a finding for your reply, not something to look up.",
  notes=["The two halves meet at ONE function, which you implement and the other agent calls for every accepted TICK (a TICK that passed every host check, whether or not it is effective): `pub(crate) fn apply_tick(table: &mut [u8], params: &Params, timestamp_ns: u64)` in `src/settle.rs`, with `use crate::Params;`. `table` is the whole table, `slot_count × 64` bytes, slot `s` at bytes `64 × s ..= 64 × s + 63`. To compile and test alone, add the single line `mod settle;` to `src/lib.rs` in your worktree and nothing else there (the other agent adds the same line; the merge is then clean).",
         "The function decides by itself whether the TICK is effective and does what the rules say in either case. Its writes are a function of `table`, `params` and `timestamp_ns` alone: no state outside the table.",
         "Derive privately whatever you need from `Params` (the number of cycles `C`, slot ids, dates): do not wait for helpers from the other half and do not read its files. No dependency of any kind.",
         "Test on hand-built tables: the worked example's settlement steps, every state in the confirm and post rules and their order, several days closed by one TICK, every cycle day, the due date at month ends and in February 2028, TICKs that are not effective, the bytes a step may not touch, values at every bound, wrapping.",
         "Tests may be table-driven (annotated with all the ids they cover), but every id in scope must be exercised by a row that would fail if that line were implemented wrongly.",
         "Keep it simple and obviously right rather than fast, but one step must be one pass over the table, not quadratic: the generator pushes every record of a stream through this model."]),
 "ops": dict(
  what="the three intake operators `card.edge`, `card.network` and `card.issuer` (module `ops` of `nc-gym-card`)",
  specs=["`engine/engine-specs.md`: facet OPS", "`rules/rules-specs.md`: \"WIRE: application checks\" (performed by `card.edge`), facet AUTH (performed by `card.issuer`, with the issuer route computed by `card.network`), and the WIRE lines on what reaches egress and the dead letters as far as an operator's verdict decides it"],
  read=["`rules/rules-design.md` §1 to §5 and §8 to §11, `rules/rules-specs.md`", "`engine/engine-design.md` §1 to §3 and §6, `engine/engine-specs.md`",
        "the engine's operator contract: `crates/nanocrick-core/src/pipeline/mod.rs` (trait `Operator`, verdicts, owned bytes, scratch), `crates/nanocrick-abi/src/lib.rs` (`WireRecord`, `StateSlot`), `docs/intent/core/abi/abi-design.md`, and `~/projects/card-year-run/recon/engine-api.md`"],
  forbid="Do not open anything under `gym/card-year/oracle/` or its worktrees: the oracle is an independent reading of the same rules and must stay one.",
  notes=["Test each operator by calling it directly on hand-built records and slots (through the `wire` module's helpers), row by row of the rules' tables, and with every byte pattern the host can let through: an operator must never panic and must wrap every sum.",
         "Assert ownership in tests: after each call, every slot byte outside the operator's declared mask and every scratch byte it does not own is unchanged.",
         "No allocation per record."]),
 "settle": dict(
  what="`Settlement`, the tick handler that performs the settlement step (module `settle` of `nc-gym-card`)",
  specs=["`engine/engine-specs.md`: facet TICK", "`rules/rules-specs.md`: facets SETTLE and STMT"],
  read=["`rules/rules-design.md` §1, §2, §4, §6 to §11 and its worked example, `rules/rules-specs.md`", "`engine/engine-design.md` §4 and §6, `engine/engine-specs.md`",
        "the engine's tick contract: `crates/nanocrick-core/src/pipeline/mod.rs` (trait `TickHandler` and its doc comment), `crates/nanocrick-core/src/pipeline/exec.rs` around the handler call, requirement `NC-CORE-RT-083` in `docs/intent/core/runtime/runtime-specs.md`, and `~/projects/card-year-run/recon/engine-api.md`"],
  forbid="Do not open anything under `gym/card-year/oracle/` or its worktrees: the oracle is an independent reading of the same rules and must stay one.",
  notes=["The handler's writes must be a function of the TICK's fields and the table's bytes alone: no field of `Settlement` may change between calls (the kill schedule will catch a handler that remembers).",
         "Test on hand-built tables: the worked example, every state in the confirm and post rules and their order, several days closed by one TICK, every cycle day, the due date at month ends and in February 2028, TICKs that are not effective, the bytes a step may not touch, and the asserted bounds.",
         "No allocation per call beyond what the engine leaf's design allows; every sum wraps."]),
 "run-assemble": dict(
  what="`assemble` and `check_images`, with the run constants derived from a manifest (module `run` of `nc-gym-card`)",
  specs=["`engine/engine-specs.md`: the groups \"Assembly: `assemble`\" and \"Start: the image check `check_images`\""],
  read=["`engine/engine-design.md` (all), `engine/engine-specs.md`", "`world/world-design.md` §6 and §11 (the `Manifest` you are given)",
        "the engine: `crates/nanocrick-core/src/pipeline/mod.rs` (`PipelineBuilder`, `Source`, `Sink`, `TickHandler`, `RunReport`), `savepoint.rs` (`Storage`, `validate_bytes`, the header, `Store::open_migrating_with`), `restore.rs`, `crates/nanocrick-dst/src/` (`SimStorage`, `SimSource`, `SimSink`), and `~/projects/card-year-run/recon/engine-api.md`",
        "`~/projects/card-year-run/reports/engine-probes.md`, sections E1 and E5 (what the bare engine does in the cases `check_images` exists for)"],
  files="`gym/card-year/src/run/assemble.rs`, `constants.rs`, `images.rs` (every file whose first line is `// lane: run-assemble`) and `gym/card-year/tests/run-assemble.rs`",
  forbid="Do not open anything under `gym/card-year/oracle/`. The files of lane `run-start` (the rest of `src/run/`) are another agent's: read their signatures, do not edit them.",
  notes=["Test on the simulator's in-memory seams and on hand-built image bytes: one test per refusal of `check_images`, one per pair of adjacent rows of its order, and each of `Absent`, `Invalid`, `Valid`.",
         "Build a `Manifest` in tests with the struct literal (its fields are public); do not wait for the parser.",
         "Tests that need the real operators or `Settlement` (other lanes) are written now and marked ignored."]),
 "run-start": dict(
  what="`lock_dir`, `create_sinks`, `start` with its start checks and end checks, the outcome with its verdict, and the error names (module `run` of `nc-gym-card`)",
  specs=["`engine/engine-specs.md`: the groups \"Start: the lock\", \"Start: checks of options, manifest and stream\", \"Start: running\", \"Outcome: resume point\", \"Outcome: verdict\" and \"Errors of the engine\""],
  read=["`engine/engine-design.md` (all), `engine/engine-specs.md`", "`world/world-design.md` §5.4, §6 and §11 (the manifest you read through the world module)", "`proof/proof-design.md` §2 (how `start` is called)",
        "the engine: `crates/nanocrick-core/src/pipeline/mod.rs` (`Pipeline`, `Source`, `Sink`, `RunReport`, `StopReason`), `pipeline/io.rs` (`FileSource`, `FileSink`), `savepoint.rs` (`Storage`, `FsStorage`), `restore.rs`, and `~/projects/card-year-run/recon/engine-api.md`",
        "`~/projects/card-year-run/reports/engine-probes.md` (what the bare engine does in the cases your guards exist for)"],
  files="every file under `gym/card-year/src/run/` whose first line is `// lane: run-start` and `gym/card-year/tests/run-start.rs`",
  forbid="Do not open anything under `gym/card-year/oracle/`. `assemble.rs`, `constants.rs` and `images.rs` are lane `run-assemble`'s: call them, do not edit them.",
  notes=["Test every refusal in the order table: one test per row, and one per pair of adjacent rows to pin which wins. After each refusal assert that the directory listing and every file's bytes are what they were.",
         "The lock is `std::fs::File::try_lock` (stable in the toolchain here, rustc 1.99); test a second handle in the same process and in a child process.",
         "`start` calls `assemble`, `check_images`, the manifest reader and the pipeline, which other lanes are writing: tests that need them are written now and marked ignored, with the lane named. Test what is yours alone now: the lock, `create_sinks` with a recording `Storage`, the order of the option and file checks that come before any of those calls, the verdict built from a `RunReport` and `Expected` (make that a function of its own that can be tested without a run)."]),
 "world-params": dict(
  what="the generator's data: `WorldParams` with its parameter sets and refusals, the manifest (text form, parser, identity), the error type, and the write discipline of the two files (module `world` of `nc-gym-card`)",
  specs=["`world/world-specs.md`: the groups \"Parameters and refusals\", \"Manifest\" and \"Files and durability\""],
  read=["`world/world-design.md` (all), `world/world-specs.md`", "`rules/rules-design.md` §2 (run parameters and their bounds)"],
  files="every file under `gym/card-year/src/world/` whose first line is `// lane: world-params` and `gym/card-year/tests/world-params.rs`",
  forbid="Do not open anything under `gym/card-year/oracle/`. The other files of `src/world/` belong to the lanes `world-gen`, `world-check` and `world-mutate`.",
  notes=["The manifest printed in world-design.md §6.1 is a known answer: `Manifest::parse` of that text and `to_bytes` back must give the same bytes, and its `identity` is the SHA-256 of them.",
         "The parser accepts exactly the canonical text and refuses everything else with exit code 65: test a missing line, a repeated line, a reordered line, a value out of range, a trailing space, a missing final line feed, CR LF, a count that does not add up, an unknown `kind`.",
         "The write discipline (temporary name, write, sync, rename, directory sync, never overwrite) is tested through the file seam the design names, with a recording implementation."]),
 "world-gen": dict(
  what="the generator itself: keyed draws, accounts and merchants, purchase attempts, authorization requests, the reference model seam with the clearings, stream order with the control records, and `generate` / `generate_with` (module `world` of `nc-gym-card`)",
  specs=["`world/world-specs.md`: the groups \"Keyed draws\", \"Accounts and merchants\", \"Purchase attempts\", \"Authorization requests\", \"Reference model and clearings\" and \"Stream order and control records\""],
  read=["`world/world-design.md` (all), `world/world-specs.md`", "`rules/rules-design.md` §2, §3 and §9 (what a record is and what a well-formed stream is)", "`proof/proof-design.md` §9.1 (the oracle's interface, which the adapter of `generate` calls)", "`crates/nanocrick-datagen/src/lib.rs` (`SplitMix64`, `splitmix64_once`)"],
  files="every file under `gym/card-year/src/world/` whose first line is `// lane: world-gen` and `gym/card-year/tests/world-gen.rs`",
  forbid="Do not open `gym/card-year/oracle/src` beyond the public signatures in its `lib.rs`. The other files of `src/world/` belong to the lanes `world-params`, `world-check` and `world-mutate`.",
  notes=["The stream must be reproducible to the byte. The manifest printed in world-design.md §6.1 is the known answer for the `slice` parameters (two independent throwaway models reproduced it, `ingress_sha256` included); the test that regenerates it needs the finished oracle, so write it now and mark it ignored for lane `oracle-intake`.",
         "Until the oracle is merged, test through `generate_with`, with small stub models (approve everything; decline everything; dead-letter the k-th record) on small parameter sets.",
         "Never hold the whole stream in memory. The file writing itself (temporary name, sync, rename) is lane `world-params`'s: call its functions as the skeleton declares them."]),
 "world-check": dict(
  what="`check`, the stream checker of the properties W1 to W16 (module `world` of `nc-gym-card`)",
  specs=["`world/world-specs.md`: the group \"The stream checker\""],
  read=["`world/world-design.md` §5 to §8 and §11, `world/world-specs.md`", "`rules/rules-design.md` §2, §3 and §9"],
  forbid="Do not open anything under `gym/card-year/oracle/`. The checker calls neither the generator nor any model: it is a function of a file and a manifest.",
  notes=["Build small streams by hand in tests (a handful of accounts and days) through the `wire` helpers, one clean stream and one per property that breaks exactly that property at a known position. Build the `Manifest` with a struct literal.",
         "The checker must survive any file: arbitrary bytes, a partial last record, counts that overflow."]),
 "world-mutate": dict(
  what="`mutate` with its 33 mutation kinds, and `manifest_for_edited` (module `world` of `nc-gym-card`)",
  specs=["`world/world-specs.md`: the groups \"Mutation: request, targets and output\", \"Mutation kinds\" and \"Edited streams\""],
  read=["`world/world-design.md` §5 to §8 and §11, `world/world-specs.md`", "`rules/rules-design.md` §2 and §3 (the record fields each mutation damages and the check it is aimed at)", "`crates/nanocrick-datagen/src/lib.rs`"],
  forbid="Do not open anything under `gym/card-year/oracle/`.",
  notes=["One test per kind on a small hand-built base stream: the exact bytes changed, the `applied` line, and that nothing else moved. One test that all kinds together on one base touch no message twice.",
         "Target choice must be a function of the base, the request and the mutation seed alone; test that two runs give identical bytes and that reordering the request changes nothing.",
         "Tests that need `check`, `generate` or the manifest parser (other lanes) are written now and marked ignored; build manifests with struct literals meanwhile."]),
 "proof-core": dict(
  what="the `card-year` command line, the run directory, the digest, and the commands `generate`, `mutate`, `check-stream`, `run`, `export` and `report` (module `proof` of `nc-gym-card`)",
  specs=["`proof/proof-specs.md`: the groups \"Commands\", \"Run directory\", \"Digest\" and \"What `run` checks\""],
  read=["`proof/proof-design.md` §1 to §4, §12 and the Decisions table, `proof/proof-specs.md` section 1", "`engine/engine-design.md` §5 (the functions you call and their outcome)", "`world/world-design.md` §5.4, §6 and §11",
        "`crates/nanocrick-cli/src/` for how `savepoint export` is produced, and `gym/fraud-velocity/src/` for how a sibling command line in this repository is written and tested"],
  forbid="Do not open anything under `gym/card-year/oracle/` beyond the public signatures in its `lib.rs`.",
  notes=["This lane is what the reader meets first: `card-year run` must print a short summary and one digest line, and say plainly what it did not do.",
         "Argument parsing is by hand and fully tested (every flag, every refusal, nothing touched on a usage error).",
         "The digest must be testable alone on three byte strings; give it a known-answer test.",
         "Tests that run a real pipeline need other lanes; write them now and mark them ignored."]),
 "proof-schedule": dict(
  what="the pure part of the kill schedule: from a seed to the plan of each life, the plan grammar (parse and print), the kill list, and the predicted survivor (module `proof` of `nc-gym-card`). No process is started and no file is touched by anything in this lane",
  specs=["`proof/proof-specs.md`: the groups \"From seed to plan\" and \"Plans and replay\""],
  read=["`proof/proof-design.md` §1, §5 (all of it, closely) and the Decisions table, `proof/proof-specs.md` section 2",
        "`crates/nanocrick-core/src/savepoint.rs` (`Store::commit`, `commit_create`, `commit_in_place`, `open_migrating_with`) and `restore.rs`: the call sequences the design's tables describe",
        "`crates/nanocrick-datagen/src/lib.rs` (`SplitMix64`, `splitmix64_once`)"],
  files="every file under `gym/card-year/src/proof/` whose first line is `// lane: proof-schedule` and `gym/card-year/tests/proof-schedule.rs`",
  forbid="Do not open anything under `gym/card-year/oracle/`. The probe, the parent and the suite are lane `proof-kill`'s.",
  notes=["Everything here is a pure function and is tested with known answers computed by hand or by a few lines of script in the test's comment: seed and life number in, eleven draws out; draws, survivor, epochs left and kills left in, plan out; plan text in, plan out and back; evidence of a life in, predicted survivor out, for every row of the survivor rules including torn headers at every cut.",
         "Two implementers given the same seed must print the same kill list: where the design leaves a draw, a modulus, a clamp or a rounding open, that is a fork for your reply.",
         "The inputs that come from a reference run (barrier positions, records per interval, accepted TICKs per interval, the two headers a torn header mixes) are passed in as plain data: define that input type in your own file if the skeleton has none."]),
 "proof-kill": dict(
  what="the probe (wrappers over the four seams and the handler that keep `epochs.tsv` and carry out one planned SIGKILL or pause), the parent that starts lives and checks every kill, and the suite `kills` with what every suite reports (module `proof` of `nc-gym-card`)",
  specs=["`proof/proof-specs.md`: the groups \"Probe\", \"Kill runs\", \"Checks after a kill\", \"What every suite reports\" and \"Suite `kills`\""],
  read=["`proof/proof-design.md` §1, §2, §5 (all of it, closely) and the Decisions table, `proof/proof-specs.md` sections 1 and 2", "`engine/engine-design.md` §5 (`Wrappers`, `start`)",
        "the engine's commit and restore sequences: `crates/nanocrick-core/src/savepoint.rs`, `restore.rs`, `pipeline/exec.rs`, `pipeline/io.rs`; `conformance/runner/src/crash.rs` and `cell.rs` (the existing kill harness and `run_limited`)",
        "`~/projects/card-year-run/reports/engine-probes.md` and the probe crate it describes, `~/projects/card-year-run/probes/src/seams.rs` and `main.rs`: a working self-killing harness against this engine, written tonight as a throwaway. Learn from it; do not copy its workload."],
  files="every file under `gym/card-year/src/proof/` whose first line is `// lane: proof-kill` and `gym/card-year/tests/proof-kill.rs`",
  forbid="Do not open anything under `gym/card-year/oracle/`. Seed-to-plan derivation, the plan grammar and the survivor prediction are lane `proof-schedule`'s: call them as the skeleton declares them.",
  notes=["A self-directed SIGKILL needs one `unsafe` foreign call to `kill`; it is allowed in `src/proof/probe.rs` and nowhere else.",
         "The harness must not be able to fool itself: a kill that did not land is counted apart and never as passed; every assertion reports how many cases actually evaluated it and fails below its floor; the expected survivor comes from the plan and the life's evidence file, never from the image it is compared with.",
         "Hold the design's tables of commit and restore calls against the real engine in a test of your own: a toy pipeline (a trivial operator and tick handler on a small table), the probe around its seams, and the recorded call names compared with the tables for a creation commit, a rewrite after a restart and a commit from the cache, and for restores with two, one and no image.",
         "Tests that kill a real card-year run need other lanes; write them now against the toy pipeline AND, ignored until the merge, against `start`. Include a deliberately broken subject (a tick handler that keeps a counter in memory) that the kill checks must catch."]),
 "proof-check": dict(
  what="`check`, the evaluation of the invariants V1 to V18 over committed images (module `proof` of `nc-gym-card`)",
  specs=["`proof/proof-specs.md`: the group \"Invariants\"", "`rules/rules-specs.md`: facet INV, the lines on V1 to V18 and their scope (INV-001 to INV-024, INV-029)"],
  read=["`rules/rules-design.md` §2, §4 and §7, `rules/rules-specs.md` (facet INV, and \"WIRE: slots\")", "`proof/proof-design.md` §8, `proof/proof-specs.md`", "`crates/nanocrick-core/src/savepoint.rs` for the image file format (header, where slot 0 starts)"],
  forbid="The checker is the second line of evidence beside the oracle and must not borrow its reading of the rules: do not open anything under `gym/card-year/oracle/`, `gym/card-year/src/ops/` or `gym/card-year/src/settle/`.",
  notes=["Test each invariant twice: on a hand-built table where it holds, and on the same table with one field it reads changed, which must be reported with invariant, slot and field.",
         "Clean barriers are decided from the ingress by structure, as the design says; test the skip count."]),
 "proof-compare": dict(
  what="`compare`, the comparison of a run with the oracle and its disagreement report, and the suite `oracle` (module `proof` of `nc-gym-card`)",
  specs=["`proof/proof-specs.md`: the group \"Comparison with the oracle\""],
  read=["`proof/proof-design.md` §2, §9 and the Decisions table, `proof/proof-specs.md`", "`rules/rules-design.md` §2 to §4 (to render a disagreement as slot kind, account and field)", "`crates/nanocrick-core/src/savepoint.rs` for the image and export formats"],
  forbid="Use the oracle only through its public interface (`proof-design.md` §9.1, `gym/card-year/oracle/src/lib.rs`); do not read the rest of its source.",
  notes=["Test with a fake model behind the same interface (the comparison's core takes the model as a parameter): equal outputs pass; one differing byte in a slot, in egress, in the dead letters, a missing record and an extra record are each reported at the right place.",
         "A comparison that had nothing to compare is not a pass."]),
 "proof-matrix": dict(
  what="the topology matrix, the fixtures table with its coverage floor, and the determinism checks including the source scan (module `proof` of `nc-gym-card`)",
  specs=["`proof/proof-specs.md`: the groups \"Matrix\", \"Determinism\" and \"4. Fixtures and coverage floor\""],
  read=["`proof/proof-design.md` §3, §7, §11.1, §15, `proof/proof-specs.md`", "`engine/engine-design.md` §2 and §5.1 (topologies and `assemble`)", "`world/world-design.md` §2 and §8 (parameters and mutation kinds the fixtures use)", "`conformance/runner/src/matrix.rs` (the existing matrix runner)"],
  forbid="Do not open anything under `gym/card-year/oracle/` beyond the public signatures in its `lib.rs`.",
  notes=["The source scan is testable alone now: write it against a planted sample first.",
         "Most other tests need the generator and the pipeline; write them now and mark them ignored."]),
}

def brief(name, L):
    out = []
    out.append(f"# Lane `{name}`\n")
    out.append("Read `~/projects/card-year-run/briefs/lane-rules.md` first and completely. It binds you: where it and this page differ, ask in your reply; do not guess.\n")
    out.append(f"**You build:** {L['what']}.\n")
    out.append(f"**Worktree:** `~/projects/nanocrick-cy-{name}` on branch `cc/cy-{name}` (already created; work only there). All paths below are relative to it.\n")
    files = L.get('files', f"every file whose first line is `// lane: {name}` (find them with `grep -rlx --include='*.rs' '// lane: {name}' gym/card-year`)")
    out.append(f"**Your files:** {files}, and new files you add beside them, each starting with the line `// lane: {name}`.\n")
    out.append("**Requirement lines in scope** (in `%s/`):\n" % D + "\n".join(f"- {s}" for s in L['specs']) + "\n")
    common = L.get('common', COMMON_READ)
    skeleton = L.get('skeleton', "the skeleton itself: your own files and the public signatures of the modules you call (`gym/card-year/src/lib.rs` and each `mod.rs`)")
    out.append("**Read before you write a test:**\n- " + common + "\n" + "\n".join(f"- {r if r.startswith('`~') or r.startswith('the ') or r.startswith('`crates') or r.startswith('`conformance') else '`'+D+'/'+r[1:] if r.startswith('`') and not r.startswith('`'+D) else r}" for r in L['read']) + "\n- " + skeleton + "\n")
    out.append(f"**Do not read:** {L['forbid']}\n")
    out.append("**Particular to this lane:**\n" + "\n".join(f"- {n}" for n in L['notes']) + "\n")
    out.append(textwrap.dedent("""\
    **Sequence:**
    1. Read. 2. Write the failing tests, one or more per requirement line in scope, each annotated `// @spec <ID>`. 3. Run them; see them fail for the right reason. 4. STOP 1: reply as lane-rules.md says and wait.
    5. When told to continue (you may also be told to merge `cc/card-year` first): implement until your tests pass, annotate entry points with `// @spec`, commit on your branch, STOP 2: reply as lane-rules.md says.
    A requirement line with two readings is reported, never silently resolved.
    """))
    return "\n".join(out)

os.makedirs("lanes", exist_ok=True)
for name, L in LANES.items():
    open(f"lanes/{name}.md", "w").write(brief(name, L))
print(len(LANES), "briefs written:", ", ".join(LANES))
