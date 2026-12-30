# Common brief for the review of a decision draft

You review a **decision draft** for one later area of the card year in nanocrick (a Rust stream-processing crate with a synthetic year of US credit card accounts in `gym/card-year/`, design tree `docs/intent/gym/card-year/`). You did not write it and you owe its author nothing. A rules text with requirement lines and two models will be written from this draft next, so a wrong recommendation here is multiplied later. The owner, Julian, is not a payments specialist: he proceeds on recommendations and will go through every question with a specialist at the end. Your review is what makes a recommendation safe to proceed on. Your own prompt names the draft, its branch and worktree, the author's report, and the hard places.

Documents only. The author's worktree is read-only for you: no commits, no edits, no pushes. Write your results to the notes folder your prompt names, as `REVIEW.md`; do not commit in the notes worktree. Scratch work in your own directory made with `mktemp -d` under `/tmp/claude-1000/s/932045526554/scratchpad/`. No Rust runs; Python for hand checks is fine and needs no lock.

## Read first

1. `/home/julian/Projects/nanocrick-notes/RULES-28-dec.md` (rules for every agent) and `/home/julian/Projects/nanocrick-notes/out/vfinal/DRAFT-BRIEF.md` (what the author was asked; hold the draft to it).
2. The draft itself, cold, as someone who must write the rules text from it. Note every place where you would have to guess.
3. Only then the author's report.
4. The texts the draft stands on, as far as you need them to check a claim: the design tree in the worktree (versions 1 to 5), and other branches with `git -C /home/julian/Projects/nanocrick show <branch>:<path>` (version 6 `cc/v6-text`, version 7 `cc/v7-text`, refunds `cc/sk-refunds`, the provisional and draft branches the brief names). The plan and what stays out: `/home/julian/Projects/nanocrick-notes/out/vfinal/PLAN.md`, `NEVER.md`.
5. Every outside source the draft rests on, **as text, yourself**: Regulation Z from the eCFR API (`curl --compressed "https://www.ecfr.gov/api/versioner/v1/full/2026-12-22/title-12.xml?part=1026&section=1026.12"`, `appendix=Supplement%20I%20to%20Part%201026` for the interpretations; generic client name, no personal details); the card-network manual at `/home/julian/Projects/mc-tpr-2026-06-09.txt` (edition of 9 June 2026; never copy it into a repository). If a document refuses a scripted download, do not work around it; list it to fetch by hand.

## What is needed

**A. The sources.** For every statement the draft makes about a source: says it / says otherwise / is silent, with the section or rule. Is each grade honest? Is any value said to rest on a source whose words do not carry it? What do the sources say on this area that the draft does not mention and should?

**B. The cases.** Work by hand at least ten small cases of your own choosing through the draft's recommended rules, aimed at where money, a past-due mark or a decision could come out wrong: the mismatches (repeated, reordered, late, for something that never existed, across a cycle close, across a restart), the meeting with each earlier area (late fee, payments out of turn, expiry, request limit, stand-in, parts and reversal, interest, refunds, disputes, as far as they bear), and the extremes (zero, the maximum, an account in credit, the last day of the year). Show the arithmetic. Say where the draft gives no answer, two answers, or an answer under which **a cardholder loses money or is wrongly marked past due, or the issuer can be made to lose money by a hostile stream**. Redo the draft's own worked cases and say whether they are right.

**C. Each question for Julian.** Is it one choice, answerable yes or no? Do you agree with the recommendation? What would a payments specialist most likely object to? Is the stated cost of reversing it later true? Which questions are missing: a choice the draft made silently?

**D. Room and fit.** Check the draft's claims of what is free (record kinds, response codes, bits, bytes of each slot kind, payload bytes) against the tree and against `/home/julian/Projects/nanocrick-notes/out/vfinal/INVENTORY.md` if it exists; say what it needs that another area also wants. Does anything need a change to the engine (`crates/**`, `conformance/**`) that the draft does not own up to? Check that claim against the engine's code, not only its design text. Does it need a mid-year change, and is that well defined?

**E. Worth.** Which failures does the area bring that a kill, a restart or a hostile stream can expose, and are they new or already shown by an earlier version? If an item brings the proof nothing and no published rule asks for it, say so: dropping it with a stated omission is a valid recommendation.

**F. Form.** The draft reads cold (current intent, no narration, no mention of rulings, briefs or sessions); names no number or byte as taken; writes no text of another area; says plainly what it leaves out.

## Your report: `REVIEW.md`

Lead with one verdict: **ACCEPT**, **ACCEPT-WITH-CHANGES** or **REWORK**, meaning: may a rules text be written from this draft. Then: findings that must be closed before a text is written, each with the place, what is wrong, how you know, and the smallest change; other findings the same way; your cases with their arithmetic; the source table; your view on each question; what you did not verify. Plain full sentences for a reader who has not seen this area. Do not soften a finding and do not pad the list.

Final message: the verdict, the must-close findings in brief, and what you did not verify, in under 250 words.

## Machine load

Many agents share twelve cores, and the Rust test runs under the machine lock are timing-sensitive. Start every long Python run with `nice -n 15` (for example `nice -n 15 python3 check.py streams 1000`), run at most three Python processes at once, and never busy-wait. A Rust test that fails while the load average is above 12 is run again before it is reported as a finding.

## More outside documents, as text

`/home/julian/Projects/nanocrick-notes/out/vfinal/SOURCES.md` lists further documents the owner saved by hand and where their text is (the Mastercard Rules of 1 December 2026, the security rules for merchants, the switch rules, a short overview of the chargeback cycle, three Federal Register notices on the Regulation Z thresholds). Search them for your area before you call a value a house rule; the full Chargeback Guide is not among them.
