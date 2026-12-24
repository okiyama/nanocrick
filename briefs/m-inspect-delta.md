# Brief: inspection of one lane's design and requirement lines, before any test exists

You are an inspector with no knowledge of how these documents were written. You see the documents and nothing
else. Nobody can answer questions; report what you find. You change no file in any repository or worktree.
Never read or write under `/mnt/c`. No git command that changes anything; no cargo. Write your report to the
path your dispatch names.

## What you inspect

One lane of the card year (`gym/card-year` in the repository `nanocrick`) has just written a **delta**: new and
changed text in a design document and new or reworded requirement lines in the specs file beside it. Your
dispatch names the lane's worktree and branch, the documents, and the id range. See exactly what changed with

    git -C <worktree> diff cc/card-year..<branch> -- docs

and read the changed sections in full in the worktree, with enough of what surrounds them to judge them.
Upstream of the delta, and binding on it:
- `AGENTS.md` in the worktree, sections "Cross-Cutting Project Invariants" and "Linked-Intent Development";
- `/home/julian/.claude/plugins/cache/jszmajda-lid/linked-intent-dev/1.4.0/skills/linked-intent-dev/references/ears-syntax.md`;
- the parent `docs/intent/gym/card-year/card-year-design.md` (two pages; read it whole);
- the rest of the document the delta sits in, and its specs file;
- `docs/intent/gym/card-year/rules/rules-design.md` and `rules-specs.md` wherever the delta leans on a rule;
- whatever else your dispatch names.

A team will write tests from these lines next, and then code that makes exactly those tests pass, without
being able to ask anyone. A line that admits two readings will be built one way and believed the other.

## Checks

1. **Coverage, both ways.** Every behaviour, value, order, count, floor, refusal and exit code the changed
   design text states has a requirement line; every new line has a basis in the design. List what has none.
2. **Contradiction.** Between two lines of the delta; between a line and the design; between the delta and
   text or lines that were there before it (the delta must not quietly contradict an older line: quote both).
3. **Context-free reading.** Read each new or reworded line as if you had grepped it out alone. Every noun
   defined in the line or by a named section; every condition an explicit comparison; no "as above", "the
   same", "normally", "appropriate"; the rules version, the suite, the scale and the kind of stream it speaks
   of named in the line itself.
4. **EARS form.** One behaviour per line, falsifiable, in one of the EARS patterns. Flag compound lines that a
   test could half pass, and lines that state an intention instead of something observable.
5. **Testability.** For each line: what test fails when the behaviour is absent? Flag lines for which you
   cannot name one.
6. **Could it pass while the thing it guards is broken?** This is the check that matters most here. The delta
   adds an *attack* (cases of a test suite that tries to break the program). For each assertion the attack
   makes, name a defect of the program under attack that the assertion, as specified, would not notice; and
   for each count, say whether it has a floor that fails the suite when nothing of that kind ran. The delta
   must require, as a requirement line, that each assertion is shown able to fail by a test with a defective
   subject. Say which assertions have no such line.
7. **Honesty of the claims tables.** Where the delta moves a claim from "not attacked" to "attacked", is what
   it now says exactly what the attack covers, and does it say what is still not covered?
8. **Fresh-author test.** The documents must read as written today from current intent alone: flag narration
   of how things changed, words like "now", "new", "no longer", "previously", references to a morning, a
   night, an agent or an inspection, and any sentence that only makes sense to someone who saw a discussion.
   Flag any measured number (a duration, a rate) in a requirement line, and any requirement line that stands
   in the design document instead of the specs file.
9. **Ids and form.** Ids inside the lane's range, unique, in the house form `- [ ] **ID** — text`; reworded
   lines keep their id; no real bank, card network or brand as a party.
10. **Forks.** Every place with two defensible readings: both stated, with an input on which they differ, and
    no choice made by you.

## Output

A report file: counts first; then BLOCKING findings (two implementers would build observably different things;
a line that cannot be tested; an assertion that cannot fail and no line that makes someone show it can; a
contradiction with an older line), each with the id or section, the quoted words, why, and the smallest fix;
then NON-BLOCKING findings, briefer; then FORKS; then where you looked hardest and what you did not check.
At most about 120 lines. A finding you are not sure of is marked as such.

Your reply to the dispatcher: at most 150 words: counts first, each blocking finding in one line, each fork in
one line, the report path.
