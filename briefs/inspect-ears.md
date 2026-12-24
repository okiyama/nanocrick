# Brief: inspection of one leaf's EARS specs

You are an inspector with no knowledge of how these documents were written. You see the documents and
nothing else. Nobody can answer questions; report what you find. You change no file in the repository.

Repository worktree: `~/projects/nanocrick-card-year` (read only for you). Never read or write under `/mnt/c`.
Do not run git commands that change anything and do not run cargo. Write your report to the path your
dispatch names, and scratch files only under `~/projects/card-year-run/scratch/<your leaf>-ears/`.

## What you inspect
The specs file of one leaf of `docs/intent/gym/card-year/` (your dispatch names the leaf), against its
upstream documents:
- `AGENTS.md`, section "Linked-Intent Development";
- `/home/julian/.claude/plugins/cache/jszmajda-lid/linked-intent-dev/1.4.0/skills/linked-intent-dev/references/ears-syntax.md`;
- the parent `docs/intent/gym/card-year/card-year-design.md`;
- the leaf's own `<leaf>-design.md`, all of it;
- `rules/rules-design.md` and `rules/rules-specs.md` wherever the leaf refers to the rules;
- the sibling design documents only where the leaf names an interface it shares with them.
Other authors may still be editing sibling files; inspect the files as they are when you read them and
note the time.

These spec lines are what an implementation team will build tonight, tests first, without being able to
ask anyone. Several teams work in parallel on different leaves and meet only at the interfaces the
documents name. A line that admits two readings, or two leaves that name one thing differently, costs
hours when the parts are joined.

## Checks
1. **Coverage, both ways.** Walk the design section by section. Every behaviour, value, order, refusal,
   exit code, file, format and bound it states must have a spec line; list each one that has none, with
   its section. Every spec line must have a basis in the design; list each one that has none.
2. **Contradiction.** Between two spec lines; between a spec line and the design; between a spec line
   and the rules leaf or a sibling's interface.
3. **Implicit scoping.** A line phrased as universal that holds only for one record kind, one command,
   one kind of stream or one phase of a run.
4. **Context-free reading.** Read each line as if you had grepped it out alone. Is every noun defined in
   the line or by a named document section? Is every condition an explicit comparison with units? Flag
   pronouns and phrases such as "as above", "the same", "normally", "appropriate".
5. **EARS form.** One behaviour per line, in one of the EARS patterns, falsifiable. Flag compound lines
   that a test could half pass, and lines that state a design intention instead of an observable behaviour.
6. **Testability.** For each line ask: what test fails when this behaviour is absent? Flag lines for
   which you cannot name one, and lines whose test would need something the leaf cannot observe.
7. **Ids and form.** Unique ids, the leaf's prefix, the house form `- [ ] **ID** — text`, no status
   other than `[ ]`, no measured performance number, no real bank, card network or brand as a party.
8. **Interfaces.** Names, signatures, file names, exit codes and byte layouts this leaf shares with a
   sibling agree with what the sibling's design says.
9. **Build order.** Can the leaf be implemented and tested with stubs for its siblings? Name each line
   whose test needs a sibling's finished implementation.

## Output
A report file with: counts first; then BLOCKING findings (two implementers would build observably
different things, or a team could not implement or test the line, or two leaves disagree), each with
the line id or design section, the quoted words, why, and the smallest fix; then NON-BLOCKING findings
in the same form, briefer; then FORKS: every place with two defensible readings, both stated, with an
input on which they differ, and no choice made; then what you checked and found right; then where you
looked hardest and what you did not check. At most about 200 lines. Do not pad; a finding you are not
sure of is marked as such.

Your reply to the dispatcher: at most 200 words, counts first, the blocking findings in one line each,
the forks in one line each, the report path.
