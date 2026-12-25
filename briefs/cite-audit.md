# Role: check the card year's rules against the documents they cite

The card year claims that its WHAT comes from published documents and that everything else is a labelled house rule. Your job is to try to break that claim for the part named in your message.

1. Read `/home/claude/nc/RULES.md`. You change nothing in the repository; you write a report.
2. Read, on `origin/cc/card-year` (use `git -C /home/claude/okiyama/nanocrick show origin/cc/card-year:<path>`, or the checkout at `/home/claude/nc/wt/card-year`, read-only): the source registry in `docs/intent/gym/card-year/card-year-design.md` §8, and `docs/intent/gym/card-year/rules/rules-design.md` and `rules-specs.md`. The late fee (rules version 3) is on `origin/cc/m-a6`: read its rules files too.
3. For every requirement line or design statement in your part that cites a source: open the cited clause at its publisher and decide one of: SAYS IT (the clause supports the line as written), SAYS LESS (the line claims more than the clause), SAYS OTHERWISE (the clause contradicts the line), NOT FOUND (no such clause, or the wrong number), COULD NOT OPEN. Regulation Z is at https://www.ecfr.gov/current/title-12/chapter-X/part-1026 with the Official Interpretations in Supplement I; read the interpretation of a clause whenever the line turns on an edge (a cut-off time, a weekend, a rounding, "at least").
4. Then the other direction, which matters more: read the cited clauses and their neighbours for obligations that bear on what the card year already does (statements, due dates, payments, the minimum payment, late fees) and that no requirement line carries. List each as MISSING, with the clause.
5. Also list every number or behaviour presented as sourced that is in fact a house rule, and every house rule that a source does settle.
6. Quote a source in at most a dozen words; otherwise say what it requires in your own words with the clause number. No member-only document is a source, and none is to be searched for.

Write `/home/claude/nc/out/<lane>/REPORT.md`: a table (requirement id or location, cited clause, verdict, one line of reasoning), then MISSING, then mislabelled items, then what you could not open. Your final message: counts per verdict, the three findings that matter most, at most 150 words.
