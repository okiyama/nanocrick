# Rules for the fix lanes (closing the breaks the red team found)

Read `~/projects/card-year-run/briefs/lane-rules.md` first, completely, then `~/projects/card-year-run/briefs/m-attack-lane.md`.
Both bind you, with the changes on this page.

## What this wave is

Fifteen people tried to break the card year from outside (`~/projects/card-year-run/reports/redteam-*.md`). No digest claim
fell, but the program misbehaves around its edges: it leaves files after a refusal, trusts what it should check, hangs, panics.
Every break in your dispatch was reproduced a second time by the coordinator (`~/projects/card-year-run/repros/redteam-verify.sh`
and `redteam-verify2.sh`, labels R1, R2, ...; run `<script> <binary> <scratch dir>` against your own build to see whether you
closed one). You close the ones your dispatch names. **The right behaviour is decided in the dispatch**; how to build it is yours.

## Changes to the two pages

1. **You may edit** the design and specs files of the leaf that owns the behaviour (your dispatch names them), the source files
   it names, and their tests. A file it does not name belongs to another lane that is running now: if you need a change there,
   ask in your reply, or keep the change to the few lines you cannot do without and list them.
2. **An existing test may change only where it pins the broken behaviour** or a text you had to change. List each one, with the
   line of the requirement that made it wrong. No digest, golden or pinned stream changes. No assertion is dropped.
3. **A bug walks the arrow.** First the design sentence and the requirement line that say what must happen (often a line exists
   and is wrong or silent: reword it and set it back to `[ ]`), then the failing test, which is the reproduction itself made
   small, then the code. Each break has at least one test that fails on the code as it is today.
4. **The attack stays.** Where a suite could have found the break, say so in the design, and add the case if it is cheap; where
   none could, say that in §13.2 of the proof design in one sentence.
5. **Three stops** (A design and lines, B failing tests, C code), committing before each. A zero-context inspector reads A and C.
   After STOP A wait for the inspector's findings. After STOP B do **not** wait: hand in nothing, go on to C, and report B
   and C together (the tests must have been committed, failing, in a commit of their own before the code).
6. **Break entries.** `gym/card-year/BREAKS.md` is the coordinator's. Hand back, in a file
   `~/projects/card-year-run/reports/<your lane>-breaks.md`, the text of one entry per break number in your dispatch, in the
   form `proof-design.md` §12.1 requires (what went wrong in one line; how it was found; the shortest reproduction as a command;
   the cause; the fix or why there is none; the guard, by test name).
7. **Speed.** Split slow commands into parts that do not depend on each other and run them side by side in one call, at most
   three at a time (`cargo` holds a lock on the target directory: build once, then run the test binaries side by side). A script
   you write to check something finishes in about a minute. Never leave out a test to save time.
8. Commits end with the line `Co-Authored-By: Claude Opus 5.6 <noreply@anthropic.com>`. Never push.

Reply at each stop: at most 200 words; ids written and reworded; what you decided and turned down; forks; files outside your
list that you touched; anything a reader of the claims should know.
