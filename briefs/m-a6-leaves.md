# Rules version 3 (the late fee): the other leaves

Read first, completely: `~/projects/card-year-run/briefs/lane-rules.md` (how the project works, house rules), and in your worktree
`docs/intent/gym/card-year/card-year-design.md` and `docs/intent/gym/card-year/rules/rules-design.md` (version 3: §2.1, §3, §4.4,
§4.5, §6.4 to §6.6, §7, §10.3, §12, §15). The rules leaf is written and inspected (0 blocking findings; its author is closing
non-blocking ones in the same minutes, in `~/projects/nanocrick-m-a6`, branch `cc/m-a6`: worked examples, not rules, change).
The other leaves have to say how version 3 is run, generated, checked and attacked.

- **What stays:** every digest, golden and byte of versions 1 and 2. Version 3 is version 2 plus a late fee. A stream of version 3
  has the record kinds of version 2; only the parameters and what settlement computes differ.
- **How to write:** as the fresh author of each document; requirement lines only in `*-specs.md`, `- [ ] **ID** — text`, one
  behaviour each, readable alone, naming the rules version; no measured number; a Decisions row for each choice that a cold reader
  would question. An older line that says "`R = 2`" and holds for version 3 as well is widened to "`R` 2 or higher" and set back to
  `[ ]`; one that must not hold for version 3 is narrowed. Give the list of both.
- **Precedent decides:** version 2 was added to version 1 in the same way (`git log --oneline -- docs/intent/gym/card-year` and the
  diffs of the commits that brought payments). Where the late fee raises a question that payments raised, answer it the same way,
  above all: what a parameter's absence means, what an older version does with a newer parameter, how fixtures and worlds are named.
- **Keep it small.** The aim is a landed, attacked version 3 within ninety minutes. Prefer the shape with the fewest new files and
  lines. Anything that can wait is one sentence in "Open Questions".
- Two forks of the rules text are ruled: a version 3 run with no fee amounts given uses the defaults, as version 2 does for its payment
  settings; a manifest of version 1 or 2 that carries a fee line is treated exactly as a version 1 manifest with a payment line is
  treated today.
- Commit on your branch, `Co-Authored-By: Claude Opus 5.6 <noreply@anthropic.com>` at the end; never push; no cargo.
- Hand back, at most 200 words: ids written, widened, narrowed; decisions with what you turned down; forks; what the implementers of
  each source file will have to do, one line per file.
