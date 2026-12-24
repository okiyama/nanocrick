## 7. For you to look at yourself

- **A check I cannot make for you.** The LID skill keeps a list of judgments that some models miss at some
  settings. It has no row for the model and effort this session ran at, and its rule for that case is to tell you
  once: please check the card year's mechanisms against the HLD's tenets and goals yourself, and look for decisions
  that a cold reader would question and that have no record. The three places where I see tension with the HLD are
  written down in `docs/intent/gym/card-year/card-year-design.md` §9: every commit after a settlement step rewrites
  the whole table (B-047), approval slots are allocated in advance for the whole period, and the longest attack
  tier does not fit in `cargo test`. The inspectors ran on the same model family as the authors, so they share
  whatever blind spot there is.
- **A fork in an engine requirement, which is yours.** `NC-CORE-RT-083` says what a tick handler's writes may
  depend on. Read as "for every table" the settlement step that visits only touched approvals breaks it; read as
  "for the tables its stream produces" it holds. The card year took the second reading. The line belongs to the
  engine, not to the card year. Undo with `git revert -m 1 3cd39ef`; a settlement step then visits every approval
  slot again (256,000 in January, 2,048,000 in the year) instead of those a record touched since the last step
  (2,269 on average in January).
- **Eleven engine findings and one engine test gap**, none fixed, because I changed no engine file. Section 3
  gives a command for each. Whether each is a bug or a contract the host must keep is your decision; the card year
  works around ten of them in `gym/card-year/src/run/`.
- **One engine test fails on a busy machine:** `nc-conformance --test crash`,
  `a_crash_run_past_the_time_limit_fails_with_a_timeout_reason`, failed once at a load of 77 to 130 and passes
  alone (3 of 3) and in the final gate. It sets a one-second limit.
- **The clock of this WSL machine.** The adjusted monotonic clock ran 10 % fast all night against the Windows
  clock, and the wall clock was stepped back every 40 seconds or so. `CLOCK_MONOTONIC_RAW` agrees with the host.
  `measure` reads the raw clock and prints both. Every other duration printed tonight (cargo's "finished in",
  suite times) is about 10 % long, time limits fired about 9 % early, and Git and cargo, which compare file times,
  were each fooled at least once (B-017, B-051, B-062).
- **Disk.** The WSL image on C: grew from 134.6 GB to ⟦VHDX⟧ GB tonight, 20 GB of that in half an hour around
  03:00, when five worktrees were built at once; it has not grown since 03:13. C: has ⟦CFREE⟧ GB free (136 at the
  start). The image does not shrink when files are deleted. ⟦WORKTREES⟧ Compacting it is yours to do from Windows (AGENTS.md names
  `C:\Users\Julian\cc.ps1 -Clean`). The only thing I ran on the Windows side was `cmd.exe /c echo %TIME%`,
  to read the host clock.
- **What went to GitHub.** The branches `cc/card-year` and `cc/card-year-pay`, through a remote named `github`
  that I added to `~/projects/nanocrick`. `main` was not pushed. AGENTS.md says nothing is pushed to GitHub without
  you; I read your "push to GitHub regularly" as the instruction for tonight and kept it to the two work branches.
- **Branches of mine.** 77 lane branches (`cc/cy-*`, `cc/pay-*`) are all merged into `cc/card-year`. My logs name
  them, so I left them; every tip is a parent of a merge commit, and this removes the names:
  `cd ~/projects/nanocrick-card-year && git branch --merged cc/card-year --list 'cc/cy-*' 'cc/pay-*' | xargs git branch -d`.
  `cc/spike-tick-dirty` is not merged and should stay as long as B-047 is open: it holds the spike that entry cites.
- **Things of yours that I left alone:** the handoff files and the modified `README.md` in the Windows checkout
  (`BRIEF.md`, `MISSION.md`, `README_OLD.md` and the rest are still untracked there); `RELEASE.md`, whose list of
  gates does not name the card year; a stray directory `gym/fraud-velocity/--out` on `main`; the untracked
  directory `ants-run/` of 5 December in the worktree `~/projects/nanocrick-main`; your other worktrees and
  branches.
- **Sources I could not read:** three fetches returned 403 and were not retried (pages of iso20022.org, one
  Mastercard PDF, iso.org). The Gemini report in the handoff folder was read in part. No member-only document was
  used. The registry is `docs/intent/gym/card-year/card-year-design.md` §8: every source with title, version, link
  and a grade (opened and verified, or only reported), and the SHA-256 of each Regulation Z file. Those files are
  outside the repository in `~/projects/card-year-sources/regz/`. If you download the ISO 20022 and Mastercard
  documents in a browser, that folder is the place for them; `gym/card-year/third-party/` is git-ignored for
  copies inside the tree.
- **A question the work raised:** settlement, statements and the due-date check all run in one TICK handler that
  walks state. That was enough for one month and one year. Interest, disputes and expiry will each want their own
  schedule; whether the engine should offer timers or windows as a library, or whether handlers stay the only
  mechanism, is worth deciding before area 5.
- **The shared scratch folder.** Subagents and I shared `/tmp/claude-1000/s/284837932927/scratchpad/`; I emptied
  it at the end (1.4 GB of inspectors' copies).
