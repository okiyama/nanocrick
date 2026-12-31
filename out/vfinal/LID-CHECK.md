# Has the card year followed LID?

Audit of 31 December 2026. Read only: nothing was built or run, and no repository file was changed except this page.
Heads read: `cc/v4-check` `7cd0ed91` (versions 1 to 4), `cc/v5-join` `cad10849` (version 5), `cc/line` `19c16cfe` (versions 6 to 10, 12, 17, 20, 21).

**In short.** Yes, LID has been used, and the lower half of the chain (requirement line, test, code) is in good shape. The weak parts are the top (the project's high-level design is not looked at), the "edge audit" step, which has no step of its own, and requirement lines that are often paragraphs.

## The six phases

| Phase | What it is | Built versions 1 to 5 | Text-only versions 6 to 24 |
|---|---|---|---|
| 1. High-level design check | Does the big picture still hold, and is it updated? | **Followed in part** | **Followed in part** |
| 2. Low-level design | Is each area designed before its requirements? | **Followed** | **Followed** (v7: see gap 6) |
| 3. Requirement lines (EARS: one "the system shall ..." sentence each) | | **Followed in part** | **Followed in part** |
| 4. Edge audit | Before tests, hunt for lines that could be read two ways | **Followed in part** | **Followed in part** |
| 5. Tests first | | **Followed in part** (tests exist and name their lines; the order is mostly not visible) | Not started (no tests yet) |
| 6. Code | | **Followed** | Not started (no code yet) |

"Every phase is inspected before the next": followed in a consolidated form. There is one inspection of the text (phases 2 to 4 together) and one of the code (5 and 6 together), by a fresh AI session, not by you. Your go-ahead of 30 December to proceed on recommendations and record them covers the design calls; it does not say in words that the per-phase stops are merged.

The final "coherence check": the mechanical half holds (below). The judgement half ("does the low-level design still match the high-level one?") has no named step.

## What holds well

- **Every done line has a tag in the code.** On `cc/v4-check`, all 2,145 lines marked `[x]` are named by an `@spec` comment, and no `@spec` comment names a line that does not exist (same on `cc/v5-join`, 2,223 lines). This was a full count, not a sample.
- **Sample of 42 `[x]` lines:** all 42 have a unique, well-formed id, contain one "shall", and are named by an `@spec` on a test. 37 of 42 also have one on the implementing code. For 8 of them I looked for the design sentence by hand: 7 found, 1 partly (`WORLD-224`; the design states the rule for a missing record but does not name W1 and W16).
  How chosen: on `cc/v4-check`, sort the `[x]` ids of each of `rules-specs`, `engine-specs`, `world-specs`, `proof-specs` and take 8 evenly spaced (32). From `[x]` lines that are new on `cc/v5-join`, 2 per file from engine, world, proof (6) and 4 from `mid-year-rule-specs` (4). `approval-life-specs` was not sampled.
- **Tests are checked harder than LID asks.** `out/v4/L4.md` requires a deliberately planted defect to turn a test red before a line is marked.
- **Design changes and lines move together** in the last 10 commits of `cc/v4-check`. `7e39528e` (design and README, no line) and `53ecd062` (design only) change no behaviour. Markers are committed apart from code, after evidence.

## Gaps, most important first

### 1. The project's high-level design is left behind (phase 1)
- `docs/high-level-design.md` line 48 and the card-year row of `docs/intent/gym/hld-gym.md` still say that only areas 1 and 2 are implemented and areas 4 to 10 are gaps. Versions 3, 4 and 5 are built on branches. The card-year wording of both pages dates from commit `dd599f6e`.
- `docs/high-level-design.md` line 20 and `docs/intent/core/core-design.md` line 14 say a chain runs in one to three stages; version 5 runs four operators. The version 5 inspector reported this (`out/v5/text-inspect/INSPECT.md`, finding 9), and `cc/v5-join` still says three.
- The card year's own design (`card-year-design.md`) is updated for every joined version. Its section 9 ("where we strain the project's tenets") still has its three early rows, although version 20 lets a stranger lock a cardholder out and version 21 adds the first state outside the slot table. I did not judge whether either breaks a tenet; nobody appears to have asked.
- No brief names a high-level design check.
- **Size:** 2 project-level pages, all versions from 3 on.
- **Smallest fix:** one step at each join: "read `high-level-design.md`, `hld-gym.md` and section 9 against this version; change them or write 'no change'."

### 2. Requirement lines are often paragraphs (phase 3)
- Built (`cc/v4-check`): 385 of 2,225 lines are over 60 words (17%), the longest 405; 42 contain more than one "shall".
- Text-only: 554 of 2,175 new lines are over 60 words (25%), 71 over 100, the longest 235; 7 have more than one "shall".
- Examples: `RULES-STMT-005` (123 words), `RULES-FRONT-039` (a whole byte layout in one line), `WORLD-1005` ("there shall be a request ... one whose ... and one ...", which is a list of test cases, not one behaviour).
- Why it matters: an `[x]` on such a line says several things are done, and one test naming it can cover only some. LID asks for one behaviour per line and no compound "shall X and Y".
- Sample of 30 text-only lines (evenly spaced over the sorted ids that are new on `cc/line` compared with `cc/v5-join`): ids well-formed and unique, all `[ ]`, one "shall" each, 8 of 30 over 60 words.
- **Smallest fix:** a rule in `TEXT-BRIEF.md` and the inspection brief: a new line states one behaviour; a layout or table goes in the design and the line points to it. Split old lines only when you touch them anyway.

### 3. The edge audit has no step of its own (phase 4)
- A search of the notes finds no file that says "edge audit", "divergence probe" or "coherence".
- The nearest thing is part A of `out/vfinal/TEXT-INSPECT-BRIEF.md`: a fresh session builds its own model from the design text alone and reports every place where the text did not say what to do. That is a good probe, arguably stronger than LID's. But it is aimed at the design and worked examples, not at each requirement line alone, and it is not what a builder of one line would see.
- LID wants open readings brought to you before tests. Here they are decided by the coordinator and recorded in `DECISIONS-FOR-REVIEW.md` for later, which your go-ahead allows.
- For versions 1 and 2 I did not check what was done.
- **Size:** every version.
- **Smallest fix:** add to the inspection brief: "take each new line alone and write two different things a builder could do; report every real fork." Name it "edge audit".

### 4. Tests and code are committed together (phase 5, the known deviation)
- Confirmed. In the current version 4 lane both code commits, `cbe140a9` and `b194458d`, carry tests and code. The red run is only in `out/v4/L4a/logs/red.log` in the notes repository (tracked there).
- The same page is candid: one test was green before the code (`PROOF-577`), one was first red for the wrong reason (`WIRE-013`).
- **Size over history:** of 247 non-merge commits on `cc/v4-check` that change card-year source, 189 carry tests in the same commit and 58 carry source only; 126 others change tests only. History therefore cannot show the order for most code. I did not check how many have a red log.
- **Smallest fix:** commit the failing tests alone first. If that is unwanted, have the code inspector confirm from the log that each new test failed for its stated reason.

### 5. Two sources in use are missing from the source register
- `card-year-design.md` section 8.1 on `cc/line` has no row for the *Mastercard Rules* of 1 December 2026 (used in `rules/tokens-design.md`) or the *Security Rules and Procedures, Merchant Edition* of 4 August 2026 (used in `rules/entry-limits-design.md`). Both are listed in `out/vfinal/SOURCES.md`.
- **Smallest fix:** add the two rows with edition, grade and SHA-256.

### 6. One joined version has no written passing verdict
- `out/v7/text-inspect/INSPECT.md` says DO NOT MERGE and has no "Second look" section. `RESUME-31-DEC.md` lists version 7 as final, so the check may have been reported only in a message. Versions 9, 12, 20, 21 and the year change do have a second look ending in MERGE; 17 passes once one phrase is changed; 6, 8 and 10 passed first time.
- **Smallest fix:** append the second-look verdict for version 7, or run one.

### 7. Smaller points
- **Code tags:** 5 of the 42 sampled lines are tagged on tests only (`RULES-WIRE-066`, `WIRE-122`, `ENGINE-RUN-206`, `PROOF-667`, `WORLD-419`). Some bind the whole program and have no one entry point.
- **`[ ]` does not mean "nothing built".** Of 15 open lines sampled on `cc/v4-check` (evenly spaced over the sorted ids), 6 are already named by code or tests (`PROOF-184`, `586`, `591`, `1067`, `INV-013`, `032`). All 6 are lines that `out/v4/L4.md` lists as waiting for version 4 evidence, and the specs files' headers define the marker that way ("done at every version the program follows"). So none is a false claim. A reader who knows only the LID page would misread them: 37 of the 80 open lines have a code tag.
- **Design does not point to lines in the built versions.** None of 12 sampled ids is named in a design page. LID does not require it; it makes "which sentence does this line come from?" a search.
- **Line format:** lines read `**ID** — text`, the LID page shows `**ID**: text`. This is so across the repository. Only a tool written to the page's pattern would care.
- **Decision pages** (13 on `cc/line`, all under the card year): they have the owner field, Context, Decision Elements, Options and Selection, and no status field, as the page asks. Most use few or none of its verdict words (strong, weak, eliminated) and no "gates"; `year-change.md` uses different headings. LID says such pages should be rare; 13 in one node is many.

## From published sources to design

This link is better than LID asks (LID has no "source document" level at all). There is a register with title, edition, link, grade and, for Regulation Z, SHA-256 (`card-year-design.md` section 8), each area's design has a Sources table, house choices have `HR-` ids, and no specs line names a card network (checked by search for the main network names).

**Source to design, 15 sentences that rest on a source** (chosen by topic words and rule words from the design pages on `cc/line`; my own judgement of which rest on a source):

| Result | Count | Which |
|---|---|---|
| Citation with section or rule number in the sentence, or the paragraph beside it | 11 of 15 | `interest-design.md` 6.5 and 11 (1026.52(b)(2)(i)(A), 1026.54(b)(1), 1026.13(e)(1)); `rules-design.md` 1, 6.4, 6.5, 16 (1026.52(b)(2), 1026.7(b)(11)(i)(B), (b)(13), 1026.11(a)(1) and (a)(3), 1026.5(b)(2)(ii), 1026.7(b)(11)(i)(A)); `stand-in-complete-design.md` table (rule 2.2.2) |
| Found only by going to the page's source or house-rule table | 4 of 15 | one presentment per approval (`rules-design.md` 6.3, via HR-11, rule 2.10.1.1); a stripe code must be checked (`front-of-path-design.md`, rule 2.2.2); the term of a hold (`approval-life-design.md`, TPR rules 2.7 and 2.8); the token duties (`tokens-design.md`, Mastercard Rules 6.1.4, which the register lacks) |
| Not traceable | 0 of 15 | |

This is a friendly sample. It does not measure sentences that state something network-like with no mark at all, which a reader cannot tell from an invented rule. And I did **not** open any source to see that it says what is claimed.

**Citation to design:** the three Regulation Z citations I looked up backwards (1026.5(b)(2)(ii)(A)(1), 1026.7(b)(11)(i)(A), 1026.10(a)) each led to a design sentence by searching. The Sources tables mostly say in words what a source is "used for", without a section number.

**Design to requirement line:** on `cc/line`, 1 requirement line names a regulation section and none names an `HR-` id. So from a line you cannot see whether it rests on law, a network rule or a house choice.

**Through the notes:** `DECISIONS-FOR-REVIEW.md` gives each call a "Rests on" and a "Detail in", which is the right shape for your specialist. It says itself that it stops at 19:45 on 30 December.

**On your "PDF as source of truth":** the network manuals are PDFs you saved (in `/home/julian/Documents/`, text in `/home/julian/Projects/mc-docs/`), Regulation Z is read from the eCFR's web service, and several standards (ISO, most EMVCo) are listed as not opened.

**What would make the chain checkable for a reviewer:**
1. At each design sentence that states an outside rule, the rule number or `HR-` id.
2. In each Sources table, a column "used in section".
3. The two missing register rows (gap 5).
4. For new requirement lines, the `HR-` id when the value is a house choice.

## Where `AGENTS.md` and the LID page differ

`AGENTS.md` wins. The differences are additions, not conflicts:
- The inspector at each phase may be "the user or an inspector they name".
- No unmeasured speed or timing numbers in requirement lines.
- A change needed in another lane's area is written down and left to that lane (stricter than "ask, then cascade").
- Project intent goes into the design documents, not into an agent's private memory.
- The design of the card year is a sub-design under `gym`, with four leaves.

Two local practices are in neither `AGENTS.md` nor the LID page and live in the specs files' headers or the design: the version-aware meaning of `[x]`, and the source register.

## Not checked

- No test, build or program was run. "Tests pass" rests on the lanes' logs, which I did not re-verify.
- Whether any test really tests what its line says. I checked that the tag exists, not the test's body.
- Whether any source says what the design says it says.
- Whether every behaviour in a design has a line (LID's coverage check), and contradictions between lines.
- How versions 1 and 2 were inspected, and what was actually put to you at any stop.
- Versions 11, 13 to 16, 18, 19 and 22 to 24, which are not on `cc/line`.
- The `RULINGS-*.md` pages beyond the parts found by search.
- The core, ingress, dst and zoo parts of the project.
