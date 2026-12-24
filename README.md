# Card year handoff

A package from Julian's Claude chat session of 23 December 2026 for a fresh Claude Code session in the nanocrick repository. It holds the goal, the sources, a plan of attack and a way to run about ten unattended hours. It holds no code.

## How far to trust it

All of it is peer input from another model's session. Check it before relying on it. `AGENTS.md` and the repository win wherever they disagree with it.

The chat session read a public clone of nanocrick at `58b6b62`. It built and ran nothing. Each file says how its content was obtained, in three grades:

- **Opened:** the page or file was opened at its publisher on the date given.
- **Listing:** read from the publisher's catalogue page or a search listing; the document itself was not opened.
- **Reported:** from a second research report (Gemini) or from general knowledge. A lead, to be verified before an EARS line cites it.

## Read in this order

| # | File | What it is | Who needs it |
|---|---|---|---|
| 1 | `PROMPT.md` | The kickoff message Julian pastes, kept for the record | Coordinator |
| 2 | `MISSION.md` | What is being built and why, Julian's own words, the priorities, the hard constraints | Everyone; quote it in subagent briefs |
| 3 | `FALSIFICATION.md` | The claims to break (R1 to R14, P1 to P6), the oracles, the attack methods, the order | Coordinator, design, attack lanes |
| 4 | `RUNBOOK.md` | Roles, the real limits, lanes, a timeline, how LID runs unattended, brief and report templates, things noticed in the repository | Coordinator |
| 5 | `BRIEF.md` | The design input: source tiers, what the sources say, house rules needed, suggested order, questions for the LLD | Design lanes |
| 6 | `HOUSE-RULES.md` | A proposed starting value for everything no open document settles, each labelled sourced, convention or invented | Design lanes |
| 7 | `sources/sources.yaml` | The source registry: tier, version, link, what it defines, how it was checked | Source and design lanes |

Then, as the work calls for them:

| File | What it is |
|---|---|
| `sources/atica-messages.md` | The 41 ISO 20022 acquirer-to-issuer messages with ids and download ids, and a suggested first cut |
| `sources/fetch_tier0.sh` | Downloads those schemas and writes a SHA-256 manifest. **Untested against the live site:** the chat workspace could not reach iso20022.org |
| `sources/mastercard-rules.md` | Close paraphrase of Mastercard rules 2.2 to 2.11: stand-in, the response deadline, the life of an approval |
| `sources/stand-in.md` | Everything found on stand-in processing, what a specification of it needs, and the seven cases most likely to hide a bug |
| `sources/regulation-z.md` | The Regulation Z sections the account must obey, and properties worth testing. Mostly unverified at source |
| `sources/emvco-and-w3c.md` | Card, terminal, checkout and token specifications for the front of the path, with versions |
| `sources/open-source-references.md` | moov-io and similar projects: what they unlock, what they do not, Rust crates to evaluate |
| `research/swipe-to-decision.md` | The chat session's research report, hop by hop |
| `research/gemini-report.txt` | A second report on the same brief from Gemini Deep Research, as plain text |
| `research/gemini-diff.md` | Where the two reports agree and differ, and which of Gemini's claims were checked |

## Keep it out of git

This folder is working input. It contains a third party's report and paraphrases of a card network's rulebook, and none of it is written as intent. Leave it untracked:

```
echo 'card-year-handoff/' >> "$(git rev-parse --git-common-dir)/info/exclude"
```

What the design needs from here is rewritten into the arrow (HLD, LLD, EARS, decision docs), citing the sources themselves.

## What is not here

- **The ISO 20022 schemas.** Fetch them with `sources/fetch_tier0.sh`.
- **EMVCo's PDFs.** They sit behind a terms click-through. If `curl` cannot get them, list what is missing in the final report so Julian can download them in a browser. Arc 1 does not need them.
- **Any network's member-only specification.** Not a source, by decision.
- **Verified numbers.** Every number in `HOUSE-RULES.md` marked invented is a guess.

## The short version

Build a seeded, replayable year of US credit card accounts on nanocrick as a new gym leaf. Attack the thinnest slice before widening it. Resilience first, then latency and performance, then breadth. Keep every break. Report plainly what was never attacked.
