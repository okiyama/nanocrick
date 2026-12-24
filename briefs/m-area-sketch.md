# A decision sketch for one area of the card year that is not built yet

## Where this stands

The card year (`gym/card-year` in the repository `nanocrick`; read `AGENTS.md` in your worktree first) is a
seeded, synthetic year of US credit card accounts run through one pipeline on a small stream engine. Three of
its ten areas are built and attacked. The parent design `docs/intent/gym/card-year/card-year-design.md` (two
pages: read it whole; §5 says what each hop of the payment path is today, §6 is the landing order with the
attack that lands with each area) names the rest. Each area starts with choices that shape everything after
them, and the person who makes them, Julian, is not here this morning. You prepare the page he will decide
from: a **decision document** for the area your dispatch names. Nothing of it is built today.

## What to read

- The parent design, whole. `docs/intent/gym/card-year/decisions/intake-and-settlement.md`: the one decision
  document the card year has; take its grain as your model. The template idea is in
  `/home/julian/.claude/plugins/cache/jszmajda-lid/linked-intent-dev/1.4.0/skills/linked-intent-dev/references/decision-doc-template.md`.
- `docs/intent/gym/card-year/rules/rules-design.md`, whole: what is computed today, every byte of every record
  and slot (§3, §4: note which bytes are still reserved; they are few), intake (§5), settlement (§6),
  invariants (§7), house rules (§11), planned areas (§12), open questions (§16).
- `engine/engine-design.md` §1 to §4 and §8 (how it runs on the engine: three operators at intake that each
  own disjoint bytes of a slot and see one slot per record; one handler at each TICK that may read and write
  every slot; what the card year asks of the engine and does without). `world/world-design.md` §1 to §5 (the
  generator writes the whole stream before the run, with a model of the rules in its loop).
  `proof/proof-design.md` §13 (what is attacked and what is not).
- `docs/intent/core/runtime/runtime-design.md` and `docs/intent/core/state/state-design.md` as far as your area
  leans on the engine (slack bytes that an operator added later can claim on restore; partitions; barriers).
- Sources: Regulation Z as served by the eCFR is on disk in `~/projects/card-year-sources/regz/` (XML per
  section, with Supplement I); reading notes of last night in `~/projects/card-year-run/recon/regz-a.md` and
  `regz-b.md` (a peer's notes: verify in the XML what you use). The network operating rules and the EMVCo
  documents could **not** be opened (the parent's registry, §8, grades them "reported, not opened"): for
  anything they would govern, your options are house rules, labelled as the card year's own. Never present
  something you remember as a source; no member-only documents; no real bank, network or brand as a party.

## What the document contains (at most about 250 lines)

File: `docs/intent/gym/card-year/decisions/<name>.md` (your dispatch gives the name), opening with a status
line that says it is a draft for decision and that nothing of it is built.

1. **Context.** What the area adds to the path (which row of the parent's §5 changes from absent or simplified
   to built), in the card year's own words (leg, intake, window, settlement step, approval, hold: the parent's
   §7 says who defines each).
2. **Criteria**, in the project's order: resilience before performance before breadth; every earlier rules
   version keeps every byte; the thinnest complete slice first; an attack that can fail lands with it; state
   bounded by the run parameters; what a record can reach (one slot) and what only settlement can do.
3. **The questions that shape the area**, two to four of them, each with two or three real options and, for
   each option, what it does to: the bytes (name the reserved bytes it would claim, or the new slot kind it
   needs), the stream (record kinds, legs, what the generator must model), the oracle, the invariants a checker
   could evaluate at a barrier, the attack named for the area in the landing order, and the engine (does it
   work on the engine as it is; which request of `engine-design.md` §8 would it need).
4. **A recommended first slice**: the thinnest part of the area that is complete in itself, as one rules
   version, with the options you would take and why, what is given up, and what would follow it.
5. **The attack that lands with it**: the cases at its edges, and one or two ways in which that attack could
   pass while the feature is wrong, with what would prevent it.
6. **What only Julian can decide**, as plain questions, each with your recommendation in one line.

Write it as its fresh author would: no history, nothing about this morning, readable cold. No requirement
lines (they belong to a leaf's specs file once the area is designed). No measured number.

## Rules

Your worktree and branch are in your dispatch (`~/projects/nanocrick-m-sk-<name>`, `cc/m-sk-<name>`). Write
only the one file; commit it on your branch (message ends with your harness's `Co-Authored-By:` line); never
push. Nothing under `/mnt/c`. No cargo. Do not read `gym/card-year/src/` to learn what the rules are: the
designs say it; read source only to check whether an option is feasible on the engine. The time of day:
`~/projects/card-year-run/tools/now.sh`.

Reply, at most 200 words: the questions, the option you recommend for each in one line, the first slice, the
questions for Julian.
