#!/usr/bin/env python3
"""Writes one dispatch file per payments lane into briefs/pay/. Run again after changing the table."""
import pathlib

OUT = pathlib.Path.home() / "projects/card-year-run/briefs/pay"
D = "docs/intent/gym/card-year"

LANES = {
 "ops": dict(
  owner="ops", what="the three intake operators (`card.edge`, `card.network`, `card.issuer`) for rules version 2: `card.edge` applies the application checks of a PAYMENT, `card.network` takes it in (LEDGER bytes 32 to 39), `card.issuer` leaves it alone",
  lines=[("engine", "ENGINE-OPS-006, 007, 014, 030 (reworded); OPS-038 to 047; OPS-049"),
         ("rules", "RULES-AUTH-048 (reworded), AUTH-049 to 054; RULES-WIRE-070 (reworded), WIRE-129 to 134, as far as `card.edge` carries them")],
  design=f"`{D}/engine/engine-design.md` §3 (operators), `{D}/rules/rules-design.md` §3.4 and §5",
  notes=["The address test of a PAYMENT has two conditions in the rules (WIRE-130: `domain_id` is a LEDGER slot; WIRE-131: `account_slot` leads to it), each with its own place in the order of checks and its own dead-letter reason. Keep them two; a mutant removes exactly the first.",
         "ENGINE-OPS-048 (a payment taken in is part of the next commit even when no TICK follows) needs a whole pipeline; lane `run` tests it, not you.",
         "A failing PAYMENT on a direct call must not panic and must not write outside the operator's mask (OPS-047)."]),
 "settle": dict(
  owner="settle", what="the settlement tick handler for rules version 2: crediting the payments of an account's window, the minimum payment at a cycle close, the due test before the close, the past-due mark, the statement bytes",
  lines=[("engine", "ENGINE-TICK-001, 010, 015 (reworded); TICK-018 to 023"),
         ("rules", "RULES-SETTLE-009, 057, 058 (reworded); SETTLE-060 to 068; RULES-STMT-036 to 056")],
  design=f"`{D}/engine/engine-design.md` §4, `{D}/rules/rules-design.md` §6 (§6.1 gives the order of steps at a TICK) and the worked examples of §10",
  notes=["The minimum is the greater of 2,500 cents and 1% of the new balance (truncating), capped at the new balance, and 0 when the balance is 0 or below. Give the tests balances on both sides of every branch (2,499, 2,500, 2,501, 249,999, 250,000, 250,100, a negative one); a set of tests in which every minimum is 2,500 or 0 proves nothing.",
         "On a day that is both a due day and a closing day the due test runs first (TICK-022). One test must fail if the order is reversed.",
         "No comparison in 32 bits (TICK-023). The handler allocates nothing, as before.",
         "At `R = 1` the handler does today's work and writes none of the new bytes."]),
 "run": dict(
  owner="run-assemble and run-start (both are yours in this wave)", what="the rules version of a run: where it is read, who refuses an unknown one and when, and that a version 1 run is assembled exactly as today",
  lines=[("engine", "ENGINE-RUN-143 to 149; RUN-004, 011, 016, 019, 036 (reworded); ENGINE-OPS-048 (a pipeline test: a PAYMENT taken in is part of the next commit even when no TICK follows it)")],
  design=f"`{D}/engine/engine-design.md` §5 (§5.1 interface, §5.4 start and resume)",
  notes=["`assemble` refuses whatever `run_constants` refuses (RUN-019, RUN-149); an unknown version is refused before the image lookup (RUN-148) and before RUN-011's check (RUN-145).",
         "RUN-147: a version 1 manifest and a version 2 manifest of the same parameters differ only in the line `rules_version` and the lines version 2 adds.",
         "The tests of ENGINE-OPS-048 need the operators of lane `ops` and are ignored until it lands (`#[ignore = \"needs lane ops\"]`)."]),
 "world-params": dict(
  owner="world-params", what="the parameters and the manifest for rules version 2: `WorldParams.rules`, the payer classes and the other payment settings, `--rules-version`, the named sets (`slice` stays 1; `year` is re-tuned and is 2; the new set `payments`), the manifest's new lines and its reader",
  lines=[("world", "WORLD-002, 004, 005, 235 (reworded); 238 to 244; 303 to 309; 091, 096, 216, 217, 219 (reworded); 273 to 280; 313; 085, 088 (reworded)")],
  design=f"`{D}/world/world-design.md` §2 (parameters; §2.1 the sets), §6 (manifest; §6.1 the known answer), §11 (interface)",
  notes=["The manifest text, identity and digest of every version 1 set are pinned by existing tests and must not move. `year` changes on purpose (new limits, activity and payer classes, rules version 2): the tests that pin the old `year` are the only pinned values you may renew, and you list each.",
         "WORLD-307 to 309 read the manifest's count lines or draw only; they belong to scale `release`: mark them `#[ignore]` with that reason and put `scale_release` into their names, because the release tier runs `cargo test --release -p nc-gym-card scale_release -- --ignored` (PROOF-667).",
         "A payment setting at version 1 is refused with 64 and never switches the version (WORLD-244)."]),
 "world-gen": dict(
  owner="world-gen", what="the generator for rules version 2: cardholders who pay (seven payer behaviours), what and when each pays, decided from the statement a reference model returns (`ReferenceModel::last_statement`), and where PAYMENT records stand in the stream",
  lines=[("world", "WORLD-206 (reworded), 245 to 247; 249 to 271; 310, 311; 065, 068 (reworded), 272")],
  design=f"`{D}/world/world-design.md` §4 (the payment parts, §4.6), §5 (stream order), §3 (keyed draws)",
  notes=["Every random draw of a version 1 stream is made in the same order with the same concern numbers as today: `ingress.bin` of `slice`, `short`, `golden`, `hostile` and the other version 1 sets keeps every byte. The existing pinned digests are the guard.",
         "The model behind `ReferenceModel` is the oracle crate, whose version 2 bodies are being written by other lanes right now (`todo!()` in your worktree). Test your own logic against a model you build by hand in the test (a struct that implements the trait and returns statements you choose); tests that need the real model are written now and ignored with `needs lane oracle-settle`.",
         "Statements are asked for in ascending account order (WORLD-253); a payment is never above the largest amount a PAYMENT may carry (WORLD-258, 260).",
         "Generating `year` is slow in a debug build: tests over the whole `year` belong to scale `release` (`#[ignore]` with that reason, and `scale_release` in the test's name: the release tier runs `cargo test --release -p nc-gym-card scale_release -- --ignored`); `payments` (32 accounts, 66 days) is the set for debug tests."]),
 "world-check": dict(
  owner="world-check", what="the stream checker for rules version 2: the properties W17 and W18, PAYMENT records in the existing properties, and an unknown rules version",
  lines=[("world", "WORLD-109, 113, 121, 123, 128, 223, 225 (reworded); 281 to 286; 312")],
  design=f"`{D}/world/world-design.md` §7 (the stream checker)",
  notes=["At version 1 a record of kind 5 is what it is today (an unknown kind), and every existing verdict on every existing stream stays the same.",
         "WORLD-312: an unknown rules version is judged by version 1's kinds and slot plan."]),
 "world-mutate": dict(
  owner="world-mutate", what="the mutation tool for rules version 2: the kinds 34 to 45, their targets and what each breaks, and the edited streams",
  lines=[("world", "WORLD-132, 150, 232 (reworded); 287 to 289; 164, 165 (reworded); 290 to 302; 191, 194 (reworded); 248 (the pinned digest of the mutated reference at version 2)")],
  design=f"`{D}/world/world-design.md` §8 (mutation; the table of §8.3)",
  notes=["The 33 kinds of version 1 draw exactly as before, and `unknown_kind` still offers code 5 at version 1: the pinned digest of the mutated version 1 reference stream must not move.",
         "Kind 35: \"later\" means later in the stream, by position; no timestamp decides (WORLD-291).",
         "The base stream `payments` comes from lanes `world-params` and `world-gen`, which are being written now. Build small version 2 streams by hand for your tests; what needs the real set is ignored with `needs lane world-gen`."]),
 "proof-check": dict(
  owner="proof-check", what="the invariant checker for rules version 2: V19 to V23, the changed V2 to V4 and V13, what the checker counts as an accepted PAYMENT, and that at version 1 it names the new bytes as reserved",
  lines=[("proof", "PROOF-174, 188, 201 (reworded); 586 to 596; 643 to 645; 657 to 661"),
         ("rules", "RULES-INV-002, 003, 004, 013, 019, 020, 021 (reworded); INV-030 to 035")],
  design=f"`{D}/proof/proof-design.md` §8, `{D}/rules/rules-design.md` §7",
  notes=["At `R = 1`: V19 to V23 are neither evaluated nor named; V2 to V4 take the payment sums as 0; V13 requires the version 2 bytes to be zero and names them as reserved bytes (PROOF-657 to 659). The committed text `gym/card-year/fixtures/golden/check.txt` must stay byte for byte what `check` prints for `golden`.",
         "An accepted PAYMENT passes the host checks of rules §3.3 and the application checks of §3.4 and stands before an accepted END_OF_STREAM (PROOF-589). The checker may use the engine's own host validation and nothing of the card year's operators or settlement (PROOF-590).",
         "The field named in a violation is the one on the left of the relation as the rules state it."]),
 "proof-compare": dict(
  owner="proof-compare", what="the comparison with the oracle for rules version 2: the oracle's rules version, the names of the new fields, and the payment cases P0 to P21 with their stated values",
  lines=[("proof", "PROOF-206, 211, 216, 566 (reworded); 602; 603 to 616 except 605, which no longer exists; 649, 650, 662")],
  design=f"`{D}/proof/proof-design.md` §9 (§9.2 comparison, §9.3 payments at their edges)",
  notes=["At `R = 1` `compare` names LEDGER bytes 28 to 63 and STATEMENT bytes 41 to 63 as reserved, as today; the committed text `gym/card-year/fixtures/golden/compare.txt` must stay byte for byte what `compare --epochs all` prints for `golden`.",
         "The payment cases run the program a user runs, start checks included, stopped by the kill harness's stopping life; not `assemble` in memory and not a signal.",
         "The cases need the operators, settlement, the oracle and the generator of other lanes, all being written now: build each case's stream by hand from records (the stated values of §9.3 are the expectation, not the oracle's answer), and ignore what cannot run yet with the lane it waits for."]),
 "proof-core": dict(
  owner="proof-core", what="the commands for rules version 2: `--rules-version`, the payment flags of `generate` and `run`, what `run` checks and prints, the digest, `report statements` with the minimum and the mark, the evidence files",
  lines=[("proof", "PROOF-004, 047, 048, 407 (reworded); 575 to 585; 642; 646 to 648; 654, 655; 666, 667")],
  design=f"`{D}/proof/proof-design.md` §2 (commands), §3 (digest), §4",
  notes=["`--rules-version` counts among the flags that name a stream: alone it names `slice` at that version, and a directory holding another stream is refused with 65 (PROOF-575, 646).",
         "A payment flag at version 1 is a usage error, exit 64, before a directory or lock file is made (PROOF-654).",
         "The committed texts `gym/card-year/fixtures/golden/stdout.txt` and `statements.txt` must stay byte for byte what the commands print for `golden`: every new word of output is behind `R = 2`.",
         "An unknown rules version is refused by every command that reads a manifest, with the engine leaf's exit code and code name, before anything is judged or printed."]),
 "proof-fixtures": dict(
  owner="proof-matrix", what="the fixtures and the coverage floor for rules version 2 (`payments`, `hostile-payments`, `calendar`), the matrix and determinism suites over them, and the committed version 1 texts",
  lines=[("proof", "PROOF-250, 251, 252, 257, 268 (reworded); 617 to 619; 624 to 639; 656; 663")],
  design=f"`{D}/proof/proof-design.md` §3 (fixtures table), §7 (matrix), §10 (fixtures and floor), §11.1",
  notes=["No fixture of rules version 2 has committed goldens or committed texts (PROOF-639); `attack matrix --write-golden` writes the five golden files of `golden` and `hostile` and never the four texts or `texts-from.txt` (PROOF-268, 656).",
         "Only a due test whose statement asks for a minimum above 0 counts towards the floor (PROOF-629 to 631); the floor also asks for a statement with a minimum above 2,500 and one whose minimum equals a balance below 2,500 (PROOF-663).",
         "The sets come from the world lanes, which are being written now: write the floor's tests against the fixture interface and ignore what needs the real set with the lane it waits for."]),
 "proof-suites": dict(
  owner="proof-kill, proof-attacks and proof-evidence (the files of these three lanes are yours in this wave)", what="the kill suites, the engine attacks and the mutants for rules version 2",
  lines=[("proof", "PROOF-378 (reworded); 620 to 623; 640, 641; 651 to 653; 664, 665")],
  design=f"`{D}/proof/proof-design.md` §5 (kills), §11.2 (mutants), §12 (engine attacks), §13",
  notes=["The year is compared with the oracle through its killed run (PROOF-623). Never run `compare --epochs all` or `--keep-images all` on `year`: 367 images of 132 MB.",
         "N13 (PROOF-651 to 653) attacks the bare engine with an image whose epoch is 0; the card year's own guard is ENGINE-RUN-155.",
         "The mutant \"a PAYMENT taken at `R = 1`\" sits in `card.edge`; the mutant \"LEDGER slot\" removes the first of the two address conditions.",
         "A life of the year under kills has a limit of 3,600 s (PROOF-665)."]),
}

for lane, d in LANES.items():
    lines = "\n".join(f"- {leaf} leaf (`{D}/{leaf}/{leaf}-specs.md`): {ids}" for leaf, ids in d["lines"])
    notes = "\n".join(f"- {n}" for n in d["notes"])
    text = f"""# Dispatch: payments lane `{lane}`

Read `~/projects/card-year-run/briefs/pay-lane.md` first (it sends you to `lane-rules.md`), then
`~/projects/card-year-run/briefs/pay/tests-affected.md`. Both bind you.

**Worktree** `~/projects/nanocrick-pay-{lane}`, **branch** `cc/pay-{lane}`. It starts at the skeleton commit of
rules version 2: every signature the designs declare exists; version 1 behaves as before; the version 2 bodies of
other lanes are `todo!()`.

**Your files:** those whose first line says `// lane: {d['owner'].split(' ')[0] if ' ' not in d['owner'] else '...'}` — precisely: the files of {d['owner']}, plus new files in your own module directories and test files.

**What you build:** {d['what']}.

**Requirement lines** (ids are written `NC-GYM-CARD-<leaf>-...`; "reworded" lines exist since version 1 and their
tests exist: adapt those tests to the new wording with the smallest change):
{lines}

**Design behind them:** {d['design']}. The parent `{D}/card-year-design.md` gives the whole picture in two pages.

**Particular to this lane:**
{notes}

**Order of work:** tests first for every line (failing on an assertion or a `todo!()`, never on a compile error),
then **STOP 1** with the reply the lane rules ask for (at most 250 words). A zero-context inspector reads your
tests before you write code. After my go: the code, a commit on your branch, **STOP 2**.
"""
    (OUT / f"{lane}.md").write_text(text)
print("wrote", len(LANES), "dispatch files")
