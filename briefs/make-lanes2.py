#!/usr/bin/env python3
"""Second wave: writes the briefs of five more lanes into briefs/lanes/ (does not touch the first sixteen)."""
import os
src = open("make-lanes.py").read().split("os.makedirs(")[0]
ns = {}
exec(src, ns)
brief = ns["brief"]

STATE = ("Merged and green on `cc/card-year` (your worktree starts there): the codecs (`wire`), the operators (`ops`), "
         "settlement (`settle`), `assemble`, `check_images` and `start` (`run`), the generator, manifest, stream checker "
         "(`world`), the whole oracle (`gym/card-year/oracle`), the kill schedule (`proof/schedule.rs`, `plan.rs`), the "
         "invariant checker (`proof/check.rs`), the comparison with the oracle (`proof/compare.rs`), the matrix, fixtures "
         "and source scan. NOT merged yet, still being written in their own worktrees: lane `proof-core` (the binary's "
         "commands `generate`, `run`, `export`, `report`, the digest, the run directory, the dispatcher `attack_cmd.rs`, "
         "`scale.rs`), lane `proof-kill` (`probe.rs`, `life.rs`, `parent.rs`, `suite.rs`, `kills.rs`) and lane "
         "`world-mutate`. Their public signatures are in the skeleton; their bodies are `todo!()` in your worktree. A test "
         "that needs one of them is written now and marked `#[ignore = \"needs lane <name>\"]`; you will be told when to "
         "merge `cc/card-year` again.")
COUNTS = ("Design §1.3 binds every suite: it reports how many cases it planned, how many landed and how many assertions "
          "were actually evaluated, and it fails when a count is below its floor. A case that did not run is never a pass. "
          "An earlier harness tonight counted passes for cases that never ran: for each of your assertions, write the test "
          "that fails when the assertion is skipped.")
SCAN = ("The source scan (`cargo test -p nc-gym-card --lib proof::scan`) fails the build for a clock, a hash map or hash "
        "set, floating point, or `unsafe` outside `src/proof/probe.rs`, in sources and tests alike. Run it before each stop.")
FORBID = "Do not open anything under `gym/card-year/oracle/src/`: call the oracle through `nc_gym_card_oracle`'s public interface only. Do not edit files of another lane; if you need something from one, say so in your report."

LANES = {
 "proof-barriers": dict(
  what="the suite `attack barriers`: for every target epoch a kill at every call of that epoch's commit, then every `write_at` torn at 1 byte, at half its length and one byte short, and every header write torn at the series of cuts of design §5.6 (module `proof` of `nc-gym-card`)",
  specs=["`proof/proof-specs.md`: the group \"Exhaustive barrier kills\""],
  read=["`proof/proof-design.md` §1, §5 (all of it, closely) and §14, `proof/proof-specs.md` section 2",
        "`gym/card-year/src/proof/schedule.rs` and `plan.rs` (merged: plans, `commit_kind`, `predicted_survivor`, `resolved`)",
        "the kill harness you drive, read only, in `~/projects/nanocrick-cy-proof-kill/gym/card-year/src/proof/` (`parent.rs`, `probe.rs`, `suite.rs`): its signatures are the skeleton's, its bodies are being written",
        "the engine's commit sequences: `crates/nanocrick-core/src/savepoint.rs` (`Store::commit`, `commit_create`, `commit_in_place`)"],
  files="`gym/card-year/src/proof/barriers.rs` and `gym/card-year/tests/proof-barriers.rs`",
  forbid=FORBID,
  notes=[STATE, COUNTS, SCAN,
         "A header write is one `write_at` of 4,096 bytes, so its half and one-byte-short cuts are 2,048 and 4,095; a header cut of 128 or more counts as the header installed. The number of kills planned is fixed once the lengths are known from the evidence of the whole-call kills, and the suite fails unless that many landed.",
         "Rulings that bind you: the `sync_data` after the header write of a commit in place is named `sync_header` in evidence (`schedule::CLOSING_SYNC`); a numeric index past the end of the commit's calls lands in the phase `after`; evidence that names a call the planned commit cannot make is a failed check, never a kill that \"did not land\"."]),
 "proof-sim": dict(
  what="the suites `attack sim` and `attack power`: seeded sweeps of the card year's pipeline over the engine's in-memory fault-injecting storage, with crashes and torn writes at every storage operation, bit flips, stalled sinks and lost unsynced writes, each judged by what a restart then does (module `proof` of `nc-gym-card`)",
  specs=["`proof/proof-specs.md`: the groups \"Runner\", \"Crashes, tears, flips and stalls\" and \"Lost unsynced writes\""],
  read=["`proof/proof-design.md` §1, §6 (all of it, closely), §9, §14 and the Decisions table, `proof/proof-specs.md` sections 5 and 6",
        "`engine/engine-design.md` §5 (`assemble`, `Seams`, `check_images`, `start`, `Wrappers`)",
        "the engine's simulator: `crates/nanocrick-dst/src/` (`storage.rs`, `io.rs`, `world.rs`, `seeds.rs`) and how its own suite uses it (`crates/nanocrick-dst/tests/`)",
        "`gym/card-year/src/proof/compare.rs`, `check.rs`, `suite.rs` (what a sweep judges with, and the report it fills)"],
  files="`gym/card-year/src/proof/sim.rs`, `power.rs` and `gym/card-year/tests/proof-sim.rs`",
  forbid=FORBID,
  notes=[STATE, COUNTS, SCAN,
         "The claim under attack: after any injected fault, a restart either refuses loudly with a named error, or resumes and ends with the state, egress and dead letters of an unfaulted run (judged against the oracle and the unfaulted digest). A restart that succeeds silently on damaged data is a break of the engine or of the card year's guards: record it exactly (seed, operation index, what was damaged, what the restart did) and report it under \"Engine findings\"; do not weaken the assertion to make the sweep pass.",
         "Tonight's probes of the bare engine found that damage to committed sink bytes is not noticed on restart (reported as B-003 in `gym/card-year/BREAKS.md`). Expect your sweeps to meet it. `start` has guards (sinks must exist when an image is valid; the end checks compare counts); say plainly which damage the guards catch and which they do not.",
         "Sweeps run in process on the simulator, with no child process and no real file: keep one case cheap, and make the number of cases a function of the scale (`scale.rs`), not a constant in the suite."]),
 "proof-attacks": dict(
  what="the suite `attack engine`: the attacks N1 to N12 of design §10, which need no payment rule: each attack is carried out against the bare engine, to show what the engine does, and against the card year's `start`, to show whether the guard holds (module `proof` of `nc-gym-card`)",
  specs=["`proof/proof-specs.md`: the group \"Engine attacks\""],
  read=["`proof/proof-design.md` §1, §10 (closely), §12.1, §13 and §14, `proof/proof-specs.md` section 5",
        "`engine/engine-design.md` §5 (the start checks 1 to 8, `lock_dir`, `check_images`, the end checks)",
        "`gym/card-year/BREAKS.md` (B-001 to B-004: what the bare engine did tonight) and `~/projects/card-year-run/reports/engine-probes.md` with the throwaway probe crate it describes, `~/projects/card-year-run/probes/src/` (learn the scenarios from it; do not copy its workload, and do not add it to the repository)",
        "the engine: `crates/nanocrick-core/src/savepoint.rs`, `restore.rs`, `pipeline/mod.rs`, `pipeline/exec.rs`"],
  files="`gym/card-year/src/proof/engine_attacks.rs` and `gym/card-year/tests/proof-attacks.rs` (create it)",
  forbid=FORBID,
  notes=[STATE, COUNTS, SCAN,
         "Each attack has two halves and two verdicts. Against the bare engine the suite records what happens; where the design says the engine is known to fail (two processes on one savepoint, a resume on another stream, damaged committed sinks, a forged far-forward epoch), the suite must SHOW the failure (the duplicated or missing records, the accepted foreign image), not assume it: if the bare engine no longer fails, the suite says so and that half fails, because the documented break would be stale. Against `start` the suite requires the refusal with its exact error code, and that nothing in the run directory changed.",
         "These attacks are the in-repository reproduction of B-001 to B-004, which today are described in words only. Say in your STOP 2 report, for each of the four, the attack's name, the command that reproduces it and what a reader should see, so that `BREAKS.md` can point at it.",
         "Two processes on one directory need real child processes; everything else should run in process. A child is the test binary itself or the `card-year` binary of lane proof-core (ignored until merged); no shell scripts."]),
 "proof-evidence": dict(
  what="the suite `attack external` (kills that come from outside the process), the suite `attack mutants` (deliberately broken variants of the card year that the suites must catch), the evidence files `BREAKS.md` and `RESULTS.md` as the suites write and check them, and the tiers (module `proof` of `nc-gym-card`)",
  specs=["`proof/proof-specs.md`: the groups \"Kills from outside\", \"Mutants\", \"Evidence files\" and \"Tiers\""],
  read=["`proof/proof-design.md` §1, §5.7, §11.2, §12, §13, §14 and §15, `proof/proof-specs.md` section 6",
        "`gym/card-year/BREAKS.md` (the file as it stands; its form is specified in §12.1)",
        "`gym/card-year/src/proof/suite.rs`, `scale.rs`, `attack_cmd.rs` (skeleton signatures; the bodies come from lanes proof-kill and proof-core)",
        "`conformance/runner/src/crash.rs` (the engine's own outside-kill harness)"],
  files="`gym/card-year/src/proof/external.rs`, `mutants.rs`, `evidence.rs` and `gym/card-year/tests/proof-evidence.rs`",
  forbid=FORBID,
  notes=[STATE, COUNTS, SCAN,
         "A mutant is a small wrong version of something the card year does (an operator, the settlement step, a guard of `start`, the digest), switched on for one run. The suite passes only when every mutant is caught by the suite the design names for it; a mutant that survives is written down by name in `BREAKS.md` under \"Surviving mutants\" and fails the suite. Mutants must not be reachable in a normal build path without the switch the design names, and the switch must not slow the unmutated run: say in your report how you ensured both.",
         "Kills from outside have no clock to aim with (the source scan forbids one): follow the design's way of choosing the moment, and count a kill that arrived after the child had finished as not landed.",
         "Lines of the group \"Tiers\" whose code belongs in `attack_cmd.rs` or `scale.rs` (lane proof-core): write their tests, ignored for that lane, and list them at STOP 1; you will be told whether to implement them there after that lane is merged."]),
 "proof-measure": dict(
  what="the measurements of design §12.3 and the lines of `RESULTS.md` they produce: what one run of the card year costs in time and memory, measured by the program itself and reported with the platform declared (module `proof` of `nc-gym-card`)",
  specs=["`proof/proof-specs.md`: the group \"Measurements\""],
  read=["`proof/proof-design.md` §1, §12.2, §12.3 and §15, `proof/proof-specs.md` section 6",
        "`AGENTS.md`, invariant 7 (no unmeasured performance numbers in requirements; measurements belong in a `RESULTS.md` with the platform declared)",
        "`gym/fraud-velocity/RESULTS.md` (how the sibling gym leaf reports its measurements) and `gym/card-year/src/proof/scale.rs`, `suite.rs`, `evidence.rs` (skeleton)"],
  files="`gym/card-year/src/proof/measure.rs` and `gym/card-year/tests/proof-measure.rs` (create it)",
  forbid=FORBID,
  notes=[STATE, SCAN,
         "The source scan forbids a clock and floating point everywhere in the package. Read in the design how a measurement is taken under that rule (where the one permitted time source lives, and how rates are written with integers), and follow it exactly; if the design and the scan cannot both be satisfied, that is a contradiction to report at STOP 1, not to resolve.",
         "A measurement is only as honest as its conditions. Every line written carries the build profile, the stream, the topology, the number of repetitions and the spread, and the platform line; a number measured in a debug build or on a busy machine must say so or be refused. Tests assert the form and the arithmetic of what is written, never a speed.",
         "The real measuring happens once, at the end of the night, on a quiet machine. Your code must make that one command."]),
}
for name, L in LANES.items():
    open(f"lanes/{name}.md", "w").write(brief(name, L))
print(len(LANES), "briefs written:", ", ".join(LANES))
