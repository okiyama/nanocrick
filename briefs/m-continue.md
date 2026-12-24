# After your STOP A was inspected: what holds for every lane

1. **Read your inspection report whole** (your message names it). Fix every BLOCKING finding in the documents before you write a
   test. Take the non-blocking ones you agree with; list the ones you leave, one reason each.
2. **The finding all inspections share:** no requirement line says that the new assertions are shown able to fail. Write that line
   (or lines): name every assertion your attack adds, and for each the defective subject that a test hands the suite, and require
   that the suite fails and names the assertion. A table of defective subjects in the design with one line requiring every row is
   fine. More ids for this and for splitting compound lines:

   | Lane | More ids (`NC-GYM-CARD-PROOF-`) |
   |---|---|
   | `alloc` | 1040 to 1044 |
   | `oracle-year` | 1045 to 1049 |
   | `kills-v2` | 914, 1100 to 1104 |
   | `barriers-v2` | 1105 to 1109 |
   | `io-errors` | 1110 to 1119 |
   | `sim-v2` | 1120 to 1124 |
   | `attacks-v2` | 1125 to 1134 |

3. **The rulings in your message are the coordinator's.** Each gets a row in Decisions & Alternatives, written as a design
   decision with its reason, never as a ruling.
4. **Then go on to STOP B** (failing tests, committed in a commit of their own) without waiting, and hand back there. A
   zero-context inspector reads your tests. After its findings you write the code and hand back at STOP C.
5. **Speed.** Split slow commands into parts that do not depend on each other and run them side by side in one call, at most three
   at a time (`cargo` locks the target directory: build once, then run the built test binaries side by side). A script you write to
   check something finishes in about a minute. Never leave out a test to save time.
6. Commits end with the line `Co-Authored-By: Claude Opus 5.6 <noreply@anthropic.com>`. Never push.
7. Other lanes work beside you: `fix-life` (`parent.rs`, `life.rs`, `rundir.rs`, the time limit of a life, the lock on
   `RESULTS.md`), `fix-files` (`src/run/`, the command `run`), `fix-export` (`export`, `check`, `report`), `fix-limits` (`main.rs`),
   `fix-manifest` (the manifest). Do not change what they own; tell me if you need it.

Your STOP B reply, at most 200 words: one line per blocking finding saying how you closed it; tests by id; how they fail; forks.
