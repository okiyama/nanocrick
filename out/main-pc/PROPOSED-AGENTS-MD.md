# Proposed changes to `AGENTS.md`, for Julian

`AGENTS.md` is Julian's page: nothing below is applied. Each item gives the text on `main` at `791b015f`, why it no longer fits, and a proposed replacement.

## 1. Pushing ("Parallel Agent Sessions", fourth bullet, last sentence)

Now: "Nothing is committed there, and nothing is pushed to GitHub without Julian."

Why: on 28 December and again on 1 January Julian told the coordinator to push verified work as normal practice and to keep `main` up to date by fast-forward when a version's gate is green.

Proposed: "Nothing is committed there. A coordinator session pushes lane branches once their work is committed, and fast-forwards and pushes `main` when the gate of every segment the change touches is green on the exact commit; subagents never push. A change to the engine (`crates/`, `conformance/`) or to the published crates' public items is pushed to `main` only on Julian's word."

The last sentence is the coordinator's addition, not Julian's: he said that engine changes were "not covered" by his word on pushing, as the laptop's coordinator read it. Strike it if that reading is wrong.

## 2. The Windows checkout (same bullet, first sentence)

Now: "The Windows checkout `/mnt/c/Users/Julian/Projects/nanocrick` (the folder Julian's launcher opens; its working tree stays on Argon's branch) mirrors the ext4 `main` with `git fetch ~/projects/nanocrick main && git update-ref refs/heads/main FETCH_HEAD <old-main>`, old value checked."

Why: on 1 January 2027 that checkout was on `main` with GitHub as its remote `origin`, and was 433 commits ahead of the ext4 `main`; it had been brought up to date from GitHub, not from the ext4 clone.

Proposed: "The Windows checkout `/mnt/c/Users/Julian/Projects/nanocrick` (the folder Julian's launcher opens) is on `main` and follows GitHub (`git pull --ff-only` there). Sessions read it and never commit, build or test in it."

## 3. The name of the remote ("Parallel Agent Sessions", first bullet)

Now: "`~/projects/nanocrick` holds every branch."

Why: sessions that are told to "fetch `origin`" find no such remote there.

Proposed, added to that bullet: "Its remote for GitHub is named `github` (the Windows checkout calls the same address `origin`)."

## 4. Where the rule documents are ("Environment", a new bullet)

Proposed: "**Rule documents of the card year.** In `~/card-year-docs` (PDFs in `pdf/`, text copies beside them, `SHA256SUMS`), outside every repository. They are other publishers' documents: cite by title, edition and rule, and do not commit them."

## 5. Clock ("Environment", "Restarts and long runs")

Proposed, added: "If `dmesg` shows `Time jumped backwards`, the Windows clock is off and fights WSL's own time service; cargo then runs stale programs. Sync the clock in Windows before building."
