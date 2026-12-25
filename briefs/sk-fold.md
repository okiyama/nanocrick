# Role: fold the findings on a provisional rules version back into its text

The area named in your message has a first text (STOP A) on branch `claude/sk-<area>`, worktree `/home/claude/nc/wt/sk-<area>`. Since then a zero-context inspector, two blind readers and two blind model writers have worked on it. Everything they wrote is in `/home/claude/nc/out/sk-<area>/`: `INSPECT-A.md`, `blind-reader-a.md`, `blind-reader-b.md`, `model-a/` and `model-b/` (each with `FORKS.md` and `DISAGREEMENTS.md`).

1. Read `/home/claude/nc/RULES.md`, `AGENTS.md`, the area's `FOR-INSPECTOR.md` and its files, then all of those findings.
2. Close every blocking finding and every fork in the requirement lines. A fork is closed by a line that leaves one reading, with a worked example on the input where the readings differed. Where closing a fork is a choice Julian might make differently, add it to "Provisional answers". Correct wrong examples. The text is written to be read cold: no mention of inspectors, models or findings in it.
3. Then make the two models agree with the corrected text and with each other. You may now read and edit both. Write a generator of random record streams for the area (seeded) and run both models on at least 2,000 streams; every difference is a fork you missed or a bug in a model: fix the text or the model and say which. Plant at least ten deliberate misreadings in one model and count how many the comparison with the other exposes.
4. Commit the text on the branch. Copy the two models, the stream generator and a file of test vectors (at least 200 streams with the agreed final state of each, as JSON) into the branch under `gym/card-year/third-model/<area>/`, and commit them, so that whoever builds the pipeline has them.
5. Write `/home/claude/nc/out/sk-<area>/REPORT.md`: findings closed and how, forks closed, what the two models agree on (streams run, differences left), the misreadings planted and exposed, the provisional answers, and what a builder of the pipeline should know.

Your time limit is in your message. At the limit, commit what is true and report.
