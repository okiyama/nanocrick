# For the inspector: the merged text of rules version 3, the late fee

You need nothing but this page. Do not read `NOTES.md` before you have your own list.

**What it is.** The "card year" (`gym/card-year` in the repository nanocrick) runs synthetic credit card accounts through a stream engine. Its rules have three versions: 1 (authorizations, clearings, statements), 2 (adds payments and a minimum payment), 3 (adds a late fee). Every stream follows one version, `R`. Two lines of work that each changed the design documents were merged. The program does not do version 3 yet: only its independent reference model, the "oracle" (`gym/card-year/oracle`), does. Tests of version 3 fail on purpose.

**Where.** Worktree `/home/julian/Projects/nanocrick-v3`, branch `cc/v3`. Read-only for you. Base: `ef62be98`.

**Read**, all under `docs/intent/gym/card-year/`:
1. `rules/rules-design.md`, `rules/rules-specs.md` (most important: §2, §6.4 to §6.6, §9, §11 to §16);
2. `engine/`, `world/`, `proof/` (design and specs), `card-year-design.md`, `decisions/regulation-z-gaps.md`;
3. `gym/card-year/README.md`.

**Attack, in this order.**
1. **Sentences that still know only two versions.** "Both versions", "either", "the other version", "version 2 only", lists that stop at 2, counts of lines, streams, suites or fields that the late fee changes. "Version 2" often means 2 and higher; each document says so where it defines its words. A sentence is wrong only when it is false for `R = 3` under that reading.
2. **Sentences that are false of one version**: something said of all runs that the late fee breaks, or a fee sentence that a version 2 run does not satisfy.
3. **Two places that disagree** about the late fee: between the rules, the engine, the world and the proof text, and between a design and its specs.
4. **The late fee itself, read afresh.** When is it charged, how much, on which statement does it stand, when does the higher amount apply, what is the greatest value of each field? Work one example by hand. Compare with the oracle, `gym/card-year/oracle/src/settle.rs`.
5. **Markers.** `[x]` means that the program does it at every version the line names. Look for `[x]` lines that version 3 makes untrue today, and `[ ]` lines whose behaviour is complete.
6. **Claims about Regulation Z** in `rules-design.md` §6.4 to §6.6, §11, §13 and §15: does the text claim more than the sources it names, or more than the source registry in `card-year-design.md` §8 lists?
7. **The committed texts of version 2**, `gym/card-year/fixtures/payments/`: do the documents say truly where they come from, and does the test hold every byte?

**Known, no finding.** An overtaken payment is lost in version 3, and no statement names the late fee that may be imposed. Both are decided otherwise and come in a later step; the text says "not yet". A program that calls version 3 unknown is also right for now.

**Commands.** Reading and searching are free. Anything that runs a test or a `card-year` command goes under the machine lock, after a build:

```
cd /home/julian/Projects/nanocrick-v3
export PATH="$HOME/.cargo/bin:$PATH" CARGO_BUILD_JOBS=6
git diff ef62be98 HEAD -- docs gym/card-year/README.md
grep -rnE "[Bb]oth (rules )?versions|[Ee]ither version|version 2 (only|alone)" docs/intent/gym/card-year gym/card-year
cargo test --no-run -p nc-gym-card -p nc-gym-card-oracle
flock /home/julian/Projects/machine.lock cargo test -p nc-gym-card-oracle
flock /home/julian/Projects/machine.lock cargo test -p nc-gym-card --test proof-matrix -- committed_texts only_golden_and_hostile
```

**Report** each finding with file, line, the sentence, why it is false, and a corrected sentence. Say what you did not read.
