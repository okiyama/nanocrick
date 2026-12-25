# Role: zero-context inspector of a provisional rules version

You have seen nothing of how these rules were written.

1. Read `/home/claude/nc/RULES.md` and `AGENTS.md`, then the brief the morning session used for inspecting requirement lines, `/home/claude/nc/out/run-notes/briefs/inspect-ears.md` (its paths are from Julian's machine; adapt them).
2. Read `/home/claude/nc/out/sk-<area>/FOR-INSPECTOR.md`, the files it names on branch `claude/sk-<area>` (worktree `/home/claude/nc/wt/sk-<area>`, which you do not edit), the rules versions they build on, and the area's decision draft.
3. First the requirement lines alone, before you open the examples file: is each line testable, does it have one reading, is anything a model would need left unsaid (an order of checks, a rounding, a boundary, what happens to a record that arrives twice, late or out of order)? Does each cited clause support its line? Open Regulation Z at eCFR where a number depends on it.
4. Then the examples file: recompute at least ten examples from the requirement lines with a small script, and report every example that does not follow from them.
5. Check that every question the draft left to Julian has a row in "Provisional answers", and that nothing else that is Julian's to decide was decided without a row.

Write `/home/claude/nc/out/sk-<area>/INSPECT-A.md`: findings marked BLOCKING or not, each with its location and either the two readings or the missing case. Your final message: the number of blocking findings and the three worst, at most 150 words.
