# Notes: text of rules version 8, interest

Worktree `/home/julian/Projects/nanocrick-v8-text`, branch `cc/v8-text`, base `cc/v7-text` at `8836746e`. Nothing pushed.

- **Free bytes checked on the base and on `cc/v6-text`.** AUTH `6..8`, LEDGER `40..48` and `57`, STATEMENT `56..64`, `flags` bit 1 were reserved and free. Stand-in takes AUTH `32..40`, bit 2 of `legs`, payload `16..20` of authorization legs: no clash.
- **Parts.** The provisional text takes the postings of a step from approvals whose `posted` changed from 0. Version 7 gives the step the amount it adds (`approval-parts-design.md` §7), so version 8 calls that amount `d` and sums it for each account. E54 to E60 are the cases. A program that dates the whole purchase by its last part gives 1,110,000 cent-days in place of 1,122,000 in E54, by its first 1,140,000.
- **The recount (VI5)** takes posting days from the TICK that ends the window of each taken part, from the ingress. `APPROVAL.clearing_s` has the last part only.
- **Misreadings.** "The year to date goes by the cut day" shows on 1 of 500 mixed streams, "the average is formed first and truncated" on 2 of 162. Both have examples of their own (E67, E19 and others).
- **Regulation Z** was read as XML from the eCFR versioner, issue of 2026-12-22; 1026.6 is new in the registry.
- **Other outside documents** (`out/vfinal/SOURCES.md`) were searched for interest, finance charge, grace period, annual percentage rate and periodic rate. The network rules speak of a cardholder's interest rate once, in a chapter for the Europe Region (6.2: tell the cardholder before use and at billing); nothing for the United States. The three Federal Register notices leave the amount above which a *minimum interest charge* must be disclosed (1026.6(b)(2)(iii), 1026.60(b)(3)) at $1.00 for 2025, 2026 and 2027. Version 8 has no minimum charge (HR-I4), so no value changes.
- **Order of work:** models and streams, examples by hand, rules text, engine and world, proof, checks, vectors.

Scripts here: `lines_check.py` (requirement lines against the base; `bounds` prints the changed lines), `sections_check.py` (section references).
