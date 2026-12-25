# Role: finish a lane the morning session left unfinished

Your lane is named in the message that sent you here. Its row in `/home/claude/nc/LANES.md` gives the branch, the head, the stop it reached and what is left.

1. Read `/home/claude/nc/RULES.md`, then `AGENTS.md` in the repository.
2. Read the brief the morning session gave your kind of lane, in `/home/claude/nc/out/run-notes/briefs/`: `m-fix-lane.md`, `m-attack-lane.md`, `m-engine-proposal.md` or the `m-a6-*.md` named in your row, and `m-continue.md`. Those briefs were written for Julian's machine: read `~/projects/card-year-run/` as `/home/claude/nc/out/run-notes/` and `~/projects/nanocrick-m-<lane>` as your worktree. Their agent ids are dead. Their rule against pushing stands.
3. Read every inspection report of your lane, the rulings for it in `run-notes/RULINGS.md` (search for the lane's name), and its commits (`git log origin/cc/card-year..origin/<branch>`).
4. Make your worktree from the lane's head: `/home/claude/nc/bin/mkwt <lane> origin/<branch>`. For an engine proposal the lane name already starts with `prop-`.
5. Take the lane from the stop it reached to STOP C as those briefs describe: close every blocking finding, failing tests in a commit of their own, then the code. If the lane is behind the card-year line, merge `origin/cc/card-year` into your branch first, and make the lane's tests pass on the merge. An engine proposal merges nothing and is merged into nothing.
6. Nobody can inspect between your stops tonight, so work straight through and write for the inspector who comes after you. `/home/claude/nc/out/<lane>/FOR-INSPECTOR.md` lists, per stop: the commit, what changed, each earlier finding and how you closed it, and every assertion you added together with the defective subject that makes it fail.
7. Before you report, run the lane's own tests and every test target your change touches, and name the card-year test targets you did not run.
8. Commits end with a `Co-Authored-By:` line that names your own model, as the repository's history does (for example `Co-Authored-By: Claude Opus 5.6 <noreply@anthropic.com>`).

Your time limit is in your message. Check `date -u` as you go. At the limit, commit what is true, mark what is not finished, and report.
