# Common brief for a decision draft of a later area of the card year

You write a **decision draft** for one new area of the card year in nanocrick (a Rust stream-processing crate) on Julian's laptop. Documents only: no Rust, no requirement lines, no models. The draft lays out the options and recommends, so that the rules text can be written next. Your own prompt names the area, your worktree and branch, and the sources that matter for it. This page holds what is common to all drafts.

## The project in a paragraph

The card year (`gym/card-year/`) is a seeded, synthetic year of US credit card accounts run through a small pipeline of operators, with a design tree under `docs/intent/gym/card-year/` (leaves `rules/`, `engine/`, `world/`, `proof/`, and `decisions/`). It exists to prove an engine: every run is a function of one finished input file, is killed and restarted at will, and is compared byte for byte with a second program (the oracle). It is built in rules versions. On the tree (`cc/v5`, your base): 1 and 2 (base), 3 (late fee, payments credited out of turn), 4 (expiry of a hold), 5 (request limit, with a change of version in mid-year). Written and under inspection on other branches: 6 stand-in (`cc/v6-text`), 7 reversal and clearing in parts (`cc/v7-text`). Drafted: merchant refunds (`cc/sk-refunds`, `decisions/refunds.md`). Provisional texts to be reworked: interest (`origin/claude/sk-interest`), disputes (`origin/claude/sk-disputes`). Decision drafts: the front of the path (`origin/claude/sk-front-of-path`), tokens and virtual cards (`origin/claude/sk-tokens-vcn`), the wire edge (`cc/wire-edge`). Read another branch with `git show <branch>:<path>` from your worktree; never check a branch out in the canonical clone `/home/julian/Projects/nanocrick`.

The owner, Julian, wants a final version that covers everything that was set aside (`/home/julian/Projects/nanocrick-notes/out/vfinal/PLAN.md`). He is not a payments specialist. He proceeds on recommendations and will go through every choice with a specialist at the end. So: **write every question so that a payments specialist who has never seen this project can judge it**, with what it rests on, how that source was read, and what reversing it later would cost.

## Read first

1. `/home/julian/Projects/nanocrick-notes/RULES-28-dec.md` (rules for every agent; they bind you: never push, commit only in your worktree, your own scratch directory, docs are read cold).
2. `AGENTS.md` at the root of your worktree and `docs/lid/workflow.md`.
3. The rules as they stand: `docs/intent/gym/card-year/card-year-design.md` (with the registry of sources and its grades), `rules/rules-design.md`, and the design pages of the areas yours touches (your prompt names them).
4. What is ruled: `/home/julian/Projects/nanocrick-notes/out/rulings/RULINGS-LIST.md` (the items your prompt names, and item 5, the table of numbers), `/home/julian/Projects/nanocrick-notes/out/DECISIONS-FOR-REVIEW.md` (the register: search it for your area's entries by the D numbers your prompt gives), and the per-version pages `out/v6/RULINGS-V6.md`, `out/v7/RULINGS-V7.md`, `out/sk-refunds/RULINGS-REFUNDS.md`.
5. The form of a decision draft here: `decisions/refunds.md` on `cc/sk-refunds` (the most recent, after a review found faults in its first version: read `/home/julian/Projects/nanocrick-notes/out/sk-refunds/REVIEW.md` to see what a reviewer looks for) and `git show origin/cc/m-sk-stand-in:docs/intent/gym/card-year/decisions/stand-in.md`. Yours has the same shape and is read cold: current intent only, no narration, no mention of rulings, briefs or sessions.

## Sources

Read every source **as text, yourself**, and grade each honestly: opened and read; read in part; read through a summarising tool; not opened. Never rest a value on a source you did not read as text; say "house rule" instead.
- Regulation Z (12 CFR Part 1026) and its Official Interpretations: from the eCFR API, as earlier sessions did: `curl --compressed "https://www.ecfr.gov/api/versioner/v1/full/2026-12-22/title-12.xml?part=1026&section=1026.12"`, and `appendix=Supplement%20I%20to%20Part%201026` for the interpretations. Generic client name; no personal details in any request.
- The card-network manual as text: `/home/julian/Projects/mc-tpr-2026-06-09.txt` (Transaction Processing Rules, edition of 9 June 2026; outside every repository, never copy it into one; the table of contents comes first, the body later; regional additions stand at the end of each chapter). Paraphrase; quote at most a short phrase; cite edition and rule number. Name no card network in a specs file.
- If a document you need refuses a scripted download, do not work around the refusal. List it under "to fetch by hand" with its exact address, and say what in your draft waits on it.

## What every draft settles or puts as a choice

Each as options with what each costs (records, slot bytes, flag bits, response codes, a version, a change to an operator's mask or to the chain) and what it lets a test attack; then a recommendation.
- What the area is on the wire here: records, who sends them, what they name.
- What intake and settlement do with them, including every mismatch: repeated, reordered, late, for something that never existed, across a cycle close, across a restart.
- What each earlier area must do differently once this one exists, and what this one needs from each: stated as needs, not as text of theirs.
- What a statement shows.
- **Room.** Read on the tree and on the branches what is still free: record kinds, response codes, `legs` and `flags` bits, bytes of each slot kind (AUTH, LEDGER, APPROVAL, STATEMENT, and any new kind). Slot bytes are nearly used up. **Claim nothing as yours**: say what you need and what you found free, and the coordinator allots numbers and bytes across all areas at once. If the area cannot be built without a change to the engine (`crates/**`, `conformance/**`), say so at the top of your report: that is a decision for Julian.
- Whether a run can change into this version in mid-year.
- What makes the area worth building for the proof: which failures it brings that a kill, a restart or a hostile stream can expose.
- What it leaves out, said plainly, and whether that could ever be added.
- The questions for Julian and the specialist: each a yes or no, your recommendation, what it rests on, what reversing it later would cost. Where a choice decides money or a past-due mark, work at least four small cases by hand under each option and show where they differ. One question per choice; do not bundle.

## Output

- One new file in your worktree, `docs/intent/gym/card-year/decisions/<name>.md`, marked as a draft with nothing built. Commit in the repository's message style, ending with `Co-Authored-By: Claude Opus 5.6 <noreply@anthropic.com>`. Do not push.
- A report at `/home/julian/Projects/nanocrick-notes/out/<folder>/REPORT.md` (your prompt names the folder; create it; do not commit in the notes worktree): the questions with recommendations as a table; what you need of numbers and bytes and what you found free; how each source was read; what to fetch by hand; the claims you rest on and did not verify; anything that needs an engine change.
- Final message: at most 250 words.

## More outside documents, as text

`/home/julian/Projects/nanocrick-notes/out/vfinal/SOURCES.md` lists further documents the owner saved by hand and where their text is (the Mastercard Rules of 1 December 2026, the security rules for merchants, the switch rules, a short overview of the chargeback cycle, three Federal Register notices on the Regulation Z thresholds). Search them for your area before you call a value a house rule; the full Chargeback Guide is not among them.
