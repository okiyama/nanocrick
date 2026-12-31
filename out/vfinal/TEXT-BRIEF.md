# Common brief for the design text of a rules version of the card year

You are the author of the **design text** of one rules version (or area) of the card year in nanocrick (a Rust stream-processing crate) on Julian's laptop. Documents and Python models only; no Rust. A zero-context inspector will judge your text before any code is written. Your own prompt names the area, your worktree, branch and base, the source text you bring onto the tree, and what is ruled for it. This page holds what is common to all text lanes.

## Read first, in this order

1. `/home/julian/Projects/nanocrick-notes/RULES-28-dec.md` (rules for every agent; they bind you: never push, commit only in your worktree, your own scratch directory, final message, docs are read cold).
2. `AGENTS.md` at the root of your worktree and `docs/lid/workflow.md` (LID: design, then EARS requirement lines with markers; the marker rule is in each specs file's header).
3. The rulings page your prompt names. It governs. Julian is not a payments specialist; he proceeds on recommendations and reviews every choice with a specialist at the end (`/home/julian/Projects/nanocrick-notes/out/DECISIONS-FOR-REVIEW.md` is the register; `out/vfinal/PLAN.md` the plan to the final version; `out/vfinal/NEVER.md` what stays out for good).
4. How the same job was done before, and what inspections found: `out/v5/text/FOR-INSPECTOR.md` with `out/v5/text-inspect/INSPECT.md`; `out/v4/text-inspect/INSPECT.md` (a text sent back: a contradiction between an old line and the new lines, a silence, "is 4" where every later version is meant, an uncited line, misreadings that passed every example); `out/v6/text/FOR-INSPECTOR.md` and `out/v7/text/FOR-INSPECTOR.md` (the two most recent texts; yours stands beside or on them). Avoid those faults from the start.
5. Every outside source **as text, yourself**: Regulation Z from the eCFR API (`curl --compressed "https://www.ecfr.gov/api/versioner/v1/full/2026-12-22/title-12.xml?part=1026&section=1026.12"`, `appendix=Supplement%20I%20to%20Part%201026` for the interpretations; generic client name, no personal details); the card-network manual at `/home/julian/Projects/mc-tpr-2026-06-09.txt` (Transaction Processing Rules, edition of 9 June 2026; outside every repository, never copy it into one). Grade each source honestly (opened and read; read in part; read through a summarising tool; not opened). Paraphrase; quote at most a short phrase. Rest a value on a source only where its words carry it; otherwise it is a house rule and says so. Name no card network in a specs file. If your reading differs from the rulings page or from the text you bring over, say so at the top of your page: that is the most valuable thing you can find.

## Texts are written side by side

Several versions are being written at once, each on the text of the one before it as it stands today. Earlier texts will still change (inspection, fix rounds), and their changes reach you later by a merge. So:
- put all you can into the area's own files (its design, specs, examples, decision page, models); keep changes to the shared files of the four leaves as few as you can, and list every one in your page under "shared-file changes to revisit";
- write "N or higher" where a line holds at every later version, and bound an old line ("Where `R` is N−1 or lower") only where your version really changes it;
- claim no number or byte on your own: your prompt gives the version, record kinds, response codes, bits and bytes allotted to you. If you need more room than you were given, say so in your page and carry on with a named placeholder;
- write no text of a later area. Where a later area will need something from yours, say what, in the design, under what later areas need;
- read another branch with `git show <branch>:<path>`; never check a branch out in the canonical clone `/home/julian/Projects/nanocrick`.

## What the text must do

- Stand on the versions before it as your base has them, and say what your version means for everything of those versions, with worked examples for each pair that needs a written rule (your prompt names the pairs known; look for more).
- Bound in place every existing line your version widens or changes. Change the meaning or the marker of no existing line unless it becomes untrue as worded; then it goes to `[ ]` and your page says so. No new line is `[x]`: nothing is built.
- Say what a manifest and `--apply-rules` do when they name your version, and whether a run can change into it in mid-year.
- State plainly, in the design, what no check can see.
- The decision document of the area: current intent only, read cold; no narration of how the design changed, no mention of rulings, briefs or sessions.
- Where the card year departs from a source, say so in one place in the design, with the rule or section number, in words that claim no more than the source says.

## Models and evidence (Python 3, in the worktree; no machine lock needed for Python; keep it light: many agents share twelve cores)

- Two models written in two different ways, on top of the models of the version before (reuse `gym/card-year/third-model/`), and a judge that compares them.
- **Every worked example is worked by hand first** from the text of the rules (show the arithmetic), and only then checked by both models; every number in an example's result is noticed if raised by one.
- Random streams: both models equal, no invariant violated; the version before and yours agree byte for byte on a stream that uses nothing of yours, wherever the text says so; repeated, reordered, late and hostile records of your area; restarts at every barrier.
- Planted misreadings: at least 25, each must show as a difference on the streams AND break at least one worked example; where one passes every example, add the example that catches it. Name those that pass every invariant, and say so in the design. Plant also in the prose facts and write the script that checks them.
- Vectors for the later code lanes, as versions 4 to 7 have them.
- Check by script: every new line is cited by a design document; every cited id exists; ids unique; no marker or wording of an existing line changed except the bounding you list (id, before, after).
- The Rust test programs `proof-core` and `proof-errors` of `nc-gym-card` read some documents. The queue for the machine lock is very long: do not run Rust; say in your page which tests read a file you changed, by a search, and leave the run to the inspector.

## Forks

Where something is Julian's to decide and no ruling covers it: state the fork, your recommendation, what it rests on, and what reversing it later would cost, in a section "Forks taken, for Julian" of your page, and carry on with the cheaper-to-reverse reading. Write each so that a payments specialist who has not seen this project can judge it. Where a fork decides money or a past-due mark, work small cases by hand under each option.

## Output

Commits on your branch in the repository's message style, ending with `Co-Authored-By: Claude Opus 5.6 <noreply@anthropic.com>`. Notes as you go in `NOTES.md` in the notes folder your prompt names; at the end `FOR-INSPECTOR.md` there, in the form of version 6's page: what was run and its results, claims to check, what changed against the source text and why, what reading the outside sources changed, the numbers taken, the bounded lines (id, before, after), the shared-file changes to revisit, the forks, what you did not verify, and for the builders the Rust test places that will need changing. Do not commit in the notes worktree. Remove `__pycache__` and any build directory you made. Final message: at most 250 words.

## Machine load

Many agents share twelve cores, and the Rust test runs under the machine lock are timing-sensitive. Start every long Python run with `nice -n 15` (for example `nice -n 15 python3 check.py streams 1000`), run at most three Python processes at once, and never busy-wait. A Rust test that fails while the load average is above 12 is run again before it is reported as a finding.

## More outside documents, as text

`/home/julian/Projects/nanocrick-notes/out/vfinal/SOURCES.md` lists further documents the owner saved by hand and where their text is (the Mastercard Rules of 1 December 2026, the security rules for merchants, the switch rules, a short overview of the chargeback cycle, three Federal Register notices on the Regulation Z thresholds). Search them for your area before you call a value a house rule; the full Chargeback Guide is not among them.

## Added after the LID check of 31 December (`LID-CHECK.md`)

- **One behaviour per requirement line.** A new line states one behaviour with one "shall". A byte layout, a table or a list of cases goes into the design text, and the line points to it. Do not split old lines unless you change them anyway. (The check found 25% of the new lines of versions 6 and later over 60 words.)
- **Where a line's value is a house choice, the line names its `HR-` id;** where a design sentence states an outside rule, it carries the rule number (by title, edition and rule; no card network is named in a specs file).
- **A source you use gets its row in the register** (`card-year-design.md` §8.1) in the same commit, with edition and grade.
- **High-level design check (LID phase 1).** Before you finish, read `docs/high-level-design.md`, `docs/intent/gym/hld-gym.md` and section 9 of `card-year-design.md` ("where we strain the project's tenets") against your version. Change section 9 if your version strains a tenet, and write in your page either what you changed or "no change", with one sentence of reason. The two project-level pages are not changed on a text branch: list what they should say for the coordinator.
