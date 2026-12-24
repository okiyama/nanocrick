# The late fee: rules version 3 of the card year (rules leaf, design and requirement lines)

## Where this stands

The card year (`gym/card-year` in the repository `nanocrick`; read `AGENTS.md` in your worktree first) is a
seeded, synthetic year of US credit card accounts run through one pipeline. Its design is a parent
(`docs/intent/gym/card-year/card-year-design.md`, two pages: read it whole) over four leaves. You write in the
**rules** leaf: `docs/intent/gym/card-year/rules/rules-design.md` and `rules-specs.md`. The rules leaf says what
is computed, byte for byte; an oracle is written from it by people who never see the pipeline, so every
sentence of yours must decide its case alone.

Built and attacked so far: rules version 1 (purchases are approved or declined, held, cleared, posted, and
billed on a monthly statement) and rules version 2 (the cardholder pays; every statement asks for a minimum
payment; a due test on each due day; a past-due mark). The parent's landing order (§6) names the next areas.
You design the first, thinnest part of area 6, "the rest of the account":

**Rules version 3 = version 2 + the late fee under Regulation Z.** When a statement fails its due test, the
account is charged a late fee. The fee is posted to the account, appears on the statement of the cycle in
which it was charged, and that statement carries the totals of fees for the period and for the calendar year
to date. Interest is rules version 4 and is not yours; say in "Planned Areas" (§12) what version 4 will need
from the bytes you leave free, and leave it room.

Nobody can answer questions this morning. Decide, and record each decision with what you turned down.

## Sources (tier 3 of the parent's registry, §8: opened and verified; you verify again what you use)

- `~/projects/card-year-sources/regz/` holds Regulation Z as served by the eCFR for the issue of 2026-12-22
  (XML, one file per section; Supplement I, the official interpretations, in `1026_suppI_ecfr_2026-12-22.xml`
  and `supplement-I-2026-12-22.xml`) and the court order of 15 April 2025 that vacated the 2024 penalty fee
  rule (`1026.52_court-order_..._doc150_2025-04-15.txt`), with the pre-2024 text of 1026.52
  (`1026.52_ecfr_2024-05-01_pre-2024-rule.xml`) and the 2024 rule's Federal Register text.
- Last night's reading notes are `~/projects/card-year-run/recon/regz-a.md` and `regz-b.md`. They are a peer's
  notes: use them to find the paragraphs, then read the paragraphs in the XML and cite what the XML says.
- What to settle from the text, at least: 1026.52(b)(1)(ii) (the safe harbour: one amount for a first
  violation, another when a violation of the same type occurred in the same billing cycle or one of the next
  six); 1026.52(b)(2)(i)(A) (a late fee may not exceed the required minimum periodic payment due immediately
  before the fee is assessed); 1026.52(b)(2)(ii) (no more than one penalty fee for a single event); the
  comments on these in Supplement I (what counts as the same event, what happens when the minimum of the next
  cycle includes the missed one); 1026.7(b)(6) (the statement's totals of fees and of interest for the period
  and for the calendar year to date, and which statements count toward a calendar year); 1026.5(b)(2)(ii)
  (the 21 days between delivery and the due date, already used by version 2); 1026.10 as far as crediting a
  payment bears on lateness (already used by version 2).
- **The fee amounts.** The eCFR text of 1026.52(b)(1)(ii) of this issue still carries the amounts of the
  vacated 2024 rule. The parent says area 6 must choose its amounts with that in mind (§8.2). The amounts are
  therefore run parameters of the card year with defaults that are labelled as the card year's own (a house
  rule, §11): never present a dollar amount as the regulation's current figure unless you read it in a text on
  disk that is in force, and then say which text.
- A question no source settles becomes a house rule: a named value or behaviour labelled as the card year's
  own in §11. No member-only network documents, nothing from memory presented as a source: if you remember a
  rule and cannot find it in the files on disk, it is a house rule or it is out.

## What the design must contain (the existing sections show the grain; match it)

- §1: what rules version 3 is, in the manner of the paragraph on version 2. **Version 1 and version 2 keep
  every byte**: at `R <= 2` every byte you claim stays reserved and zero, every output is what it is today.
- §2.1 the run parameters you add (the two fee amounts at least), their ranges, how they reach a run (the
  manifest; `world/` owns its format, you name the parameters).
- §4 the bytes: LEDGER has reserved bytes `28..32`, `40..48`, `57..64`; STATEMENT has `42..44` and `56..64`;
  WORLD has `32..64`. Version 4 (interest) will want room on LEDGER and STATEMENT too: plan both and say so.
  If a total can be derived from other slots, weigh storing it against deriving it, and decide.
- §6 settlement: exactly when the fee is assessed (the due test already runs on the due day, before a cycle
  close on the same day), what it is (first or repeat amount; capped by the minimum that was missed; nothing
  when no minimum was asked), where it is posted, what it does to the posted balance, to open-to-buy, to the
  next statement's new balance and minimum payment, to a credit balance; what "the same type of violation in
  one of the next six billing cycles" is in terms of cycle indices; the order of steps in a settlement step
  with the fee in it; arithmetic widths and what happens at their limits (the rules use wrapping integer
  arithmetic and say so wherever a sum could exceed its field).
- §7 the invariants a checker can evaluate at a barrier from the slots alone (for example: the fees on an
  account's statements sum to what its ledger says; a fee never exceeds the minimum it was charged for; at
  most one fee per statement that failed), numbered on from V23, each with the fields it reads and the
  barriers at which it holds.
- §10 worked examples with every number: one for each branch of the fee (first, repeat inside six cycles,
  the seventh cycle, capped by a small minimum, no fee because the minimum was 0, a payment one second before
  and one second after the cut-off of the due day, a due day at a month end and at the year end, the
  year-to-date total across 31 December). The proof leaf will turn these into cases; give each a short name
  (`F0`, `F1`, ...) and state every input and every resulting field.
- §11 house rules, §13 sources (which paragraph governs which rule), §15 Decisions & Alternatives (a row for
  every choice a cold reader would question, with what was rejected and why), §16 open questions.
- `rules-specs.md`: one requirement line per behaviour, `- [ ] **NC-GYM-CARD-RULES-<FACET>-<n>** — text` in
  EARS form, next free numbers (SETTLE from 069, STMT from 057, INV from 036, WIRE from 141, AUTH from 055),
  each readable alone (it names its rules version: "where the rules version is 3 or higher"), no compound
  "shall X and Y", no measured number. Lines of version 2 that the fee changes are reworded, keep their ids,
  and are listed in your reply. Requirement lines stand only in `rules-specs.md`, never in the design.

Write both documents as their fresh author would today, from current intent alone: no history, no "now", no
"new", nothing about this morning; a reader who never saw this brief must be able to follow them cold.

## Rules of work

- Your worktree: `~/projects/nanocrick-m-a6`, branch `cc/m-a6`. Edit only the two files of the rules leaf.
  Nothing under `/mnt/c`. No cargo. Commit on your branch when you stop (message ends with your harness's
  `Co-Authored-By:` line); never push.
- Do not read `gym/card-year/src/` or `gym/card-year/oracle/`: the rules are written from sources and intent,
  and what the code happens to do is no argument.
- The time of day: `~/projects/card-year-run/tools/now.sh` (this machine's clocks run fast).

## What you hand back (STOP, by the time your dispatch names)

A reply of at most 350 words: (1) rules version 3 in ten lines; (2) the bytes you claimed and the room left
for interest; (3) the ids you wrote and the ids you reworded; (4) every decision you made for Julian, one line
each with what you turned down; (5) forks you could not settle from the sources; (6) what the three sibling
leaves must now design: `engine/` (how it runs), `world/` (parameters, manifest, what the generator's
cardholders do about a fee), `proof/` (cases, invariants in the checker, what `report statements` prints,
mutants, fixtures). A zero-context inspector reads your delta next.
