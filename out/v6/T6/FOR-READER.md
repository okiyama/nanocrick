# For the reader of T6

To read: `git -C /home/julian/projects/nanocrick-v6 log e09a6038..2af7f04b`. The merge is `8a3ec1bd`, the markers are `cebabd99`, and `2af7f04b` changes one literal of a test. Work in a clone or read only; the worktree is the lane's.

Three questions.

1. **Is a line lost or altered?** Every id of `e09a6038` and of `6a00c67e` should be in `cebabd99` once, with the line's text, except for 13 lines whose text version 5 changed (`PROOF-466`, `-530`, `-540`, `-642`, `-711`, `-757`, `-956`, `-958`, `-1065`, `-1085`, `-1180`, `-1205`, `-1248`) and the 8 that only it has. Please count with a script of your own before looking at mine.
2. **Are the markers right?** No line may be `[x]` that was not `[x]` at `e09a6038`. `REOPENED.md` has the rule and all 430 lines. Most worth your time are the lines I did **not** open: the two lists under "Reworded and still `[x]`", with the doubtful ones named. Also look for a line that claims a version above 5 in words neither list nor script caught.
3. **Are the hand-settled places right?** `HUNKS.md`, 17 rows. Rows 7 and 8 are sentences of mine and not a union; rows 11 to 17 are counts and coverage claims.

## Not verified

- No run of the whole `nc-gym-card` leg, nor of `cargo test --workspace`. One Rust file differs from `e09a6038`, by one literal of a test, so only tests that read documents could change; I searched for them by the paths in the sources (`named.sh` lists them).
- 74 marked lines defer to a section that the merge lengthened (`cites.txt`). I read about 60 of the lines, not the sections. `ENGINE-RUN-002`, `-038`, `-050` and `-098` are the doubtful ones: the section they derive from was extended for later versions, and they name none.
- Where git joined two paragraphs without a conflict I checked that no line is missing, not that both sides' statements agree. `PROOF-685` against `-1405` is one such pair, found by chance of the hunk beside it.
- The line's own facts about versions 6 to 21 were not examined here, only carried over.
- The list of later lanes in `REOPENED.md` ("Whose work") is by leaf, not line by line.
- Later corrections to `cc/line` after `6a00c67e` are not in.
