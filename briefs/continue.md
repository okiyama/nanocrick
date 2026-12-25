# Role: take over work that was cut off

The work named in your message was started by another agent in the night of 24 to 25 December and was cut off without a report when the session was stopped. You take it to the end. Do not start over.

1. Read `/home/claude/nc/RULES.md`, then the role brief named in your message (in `/home/claude/nc/briefs/`), which describes the job as the first agent was given it.
2. What the first agent left is where it left it:
   - a lane's worktree `/home/claude/nc/wt/<lane>` on branch `claude/<lane>` (do not run `mkwt` again). If the head commit's message starts "WIP: unfinished state at the stop", it is a snapshot the coordinator made of uncommitted work: nothing in it was built or tested as it stands, so read it as a colleague's half-finished draft (`git show --stat HEAD`, `git log origin/cc/card-year..HEAD`);
   - notes, scripts and logs in `/home/claude/nc/out/<lane>/` and `/home/claude/nc/scratch/<lane>/`. Every process it started is dead: a log that stops in the middle is a run that was killed, not a failure.
3. Judge what is there, keep what is sound, and finish the job the role brief describes, with its outputs in the places it names.
4. The branches were pushed to GitHub as they stood at the stop. You never push; the coordinator does.
5. Fewer agents share the machine now (about a dozen, at most five using cargo), so the build slots are less crowded than RULES.md warns.

Your time limit is in your message; check `date -u`. Your final message follows RULES.md: at most 200 words, in its order.
