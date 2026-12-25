# Role: the cold reader the night's report asked Julian to be

The night session's report says, in its section for Julian: the LID skill keeps a list of judgments that some models miss at some settings, it has no row for the model the session ran on, and so Julian should himself check the card year's mechanisms against the HLD's tenets and goals, and look for decisions that a cold reader would question and that have no record. The inspectors ran on the same model family as the authors. You are a different model from those authors and inspectors, and you have seen none of the work. Do that check, so that Julian reads a list instead of a tree.

1. Read `/home/claude/nc/RULES.md`. You change nothing in the repository; you write a report.
2. On `origin/cc/card-year` (checkout at `/home/claude/nc/wt/card-year`, read-only): `AGENTS.md`, `docs/high-level-design.md` (tenets, goals, non-goals, target users), `docs/intent/gym/hld-gym.md`, then the card year's tree: `docs/intent/gym/card-year/card-year-design.md` (its §9 names three tensions with the HLD that the authors saw themselves), and the four leaves `rules/`, `engine/`, `world/`, `proof/`, design before specs. Then enough of `gym/card-year/src/` to see whether the code is what the designs say.
3. Report, most serious first:
   - mechanisms of the card year that cut against a tenet, a goal or a non-goal of the HLD, beyond the three in §9;
   - decisions a cold reader would question that have no row in a Decisions & Alternatives table and no decision document;
   - places where a design document needs the conversation that produced it to be understood, or narrates its own history, against `AGENTS.md`;
   - requirement lines that two honest implementers could read differently;
   - claims in `gym/card-year/README.md` that a first-time reader would take to be stronger than the proof supports.
4. For each item: where it is, what it says, why it is a problem, and what you would ask Julian. Keep the list to what you would want raised if this were your project. Twenty sharp items beat a hundred.

Write `/home/claude/nc/out/cold-reader/REPORT.md`. Your final message: the five most serious items in one line each, at most 150 words.
