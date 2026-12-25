# sk-mid-year-rule, for the inspector

Branch `claude/sk-mid-year-rule`, commit `9c153bb`, on `origin/cc/m-a6` with the draft merged in.

Files, all in `docs/intent/gym/card-year/rules/`: `mid-year-rule-design.md`, `mid-year-rule-specs.md` (63 lines), `mid-year-rule-examples.md` (40 examples: L1 to L25, W1 to W15). No existing file was edited. Blind readers must not see the examples file.

## Provisional answers (design §11)
1. Limit on requests, not money. 2. Begins by a record per account. 3. One manifest and RUN_TAG for the year. 4. The rule may touch the decision, the application checks and the cycle close. 5. It stands on version 3, before the other areas.

## Forks settled here
- Separate files, with a table of the version 3 lines that read differently at R = 4, instead of edits to the leaf.
- Numbers: version 4, kind 6, code 5. **The stand-in draft claims code 5 too** (and 6); the interest draft claims version 4; approval-life and stand-in may want kind 6. Requirement ids continue the leaf's numbers, so other sk branches may use the same ids.
- The first leg after a limit is set counts, also when it repeats a request decided before the limit.
- Requests beyond the decision log count and stay UNLOGGED, also when the limit refuses them.
- Requests of an account that is not open count.
- Code 5 comes after route and open account, before funds.
- "Early barrier" is decided by the first accepted LIMIT_SET; the program's refusal looks at any record of kind 6.
- Going back to version 3 after a limit is outside the rules.

## Look hardest at
- Added to the draft: a well-formed stream has only clean barriers, so it never tests provisional figures at the change. SWITCH-015 asks for an E inside a window.
- The claimed bytes are zero at E in both runs, so equality without a later kill says nothing about the new state (design §8.2).
- The table "Lines of rules-specs.md at R = 4": is a line missing?
- SWITCH-012 to 018 and design §8 are proof matter in the rules leaf, as the dispatch asked.
