# Cold read of the handover, 1 January 2027

Read from a fresh clone of `cc/notes-27-dec` at `1169e65a`. Other branches were then fetched from the same public repository, to open the pages named. Nothing was built or run. Long pages (the register, BACKLOG notes, BREAKS, RESULTS, the design pages) were searched or read in part.

## Missing

Named, and not on the remote:

1. `out/v4/whole/INSPECT.md` (HANDOVER 1.3, RETEST 1.1). The folder `out/v4/whole/` is absent.
2. `out/v5/P5c/STATE.md` (HANDOVER 1.3; RETEST 2, 3). The folder `out/v5/P5c/` is absent.
3. `out/v5/m2/INSPECT.md` (RETEST 1.1).
4. `out/v4/step4/gate-0aee7e50/summary.txt` (RETEST 1.1, 1.4, 6).
5. `out/vfinal/join/steps/14-15-FIXES.md` (HANDOVER 7, item 3; also CALLS-IN-MESSAGES call 41).
6. Commit `49c2c437` of `cc/v5-change` (BRANCHES table; RETEST 1.1 says to push it). The remote is at `067ea2fa`.

Also: no `STATE.md` is on the remote for the suites lane or the `attack change` lane (HANDOVER 6.3). The `join/<branch>` commits of `MERGE-ORDER.md` are not on the remote; `ID-PLAN.md` says they can be made again.

Expected, written later today: `out/handoff/AT-THE-CUT.md`, `out/vfinal/join/STATE.md`, `out/v5/P5d/STATE.md`.

Heads in HANDOVER 3: all match `git ls-remote` (`v3`, `v4`, `v4-close`, `v5`, `v5-m2`, `card-year`, `main`, and `cc/line` at `215c190d`). No head is given for `cc/v5-suites` (`783cfbc5`) or `cc/v5-change` (`067ea2fa`).

## Could not work out

1. May I push? HANDOVER 2 says lane branches are pushed. `AGENTS.md` says nothing goes to GitHub without Julian, and HANDOVER says `AGENTS.md` wins. `RULES-28-dec.md` rule 2 says never push.
2. Where to clone, and into what folder names. HANDOVER says `~` nowhere. `AGENTS.md` says a canonical `~/projects/nanocrick` already exists there. The notes use `/home/julian/Projects` (capital P). RETEST uses both.
3. To resume version 5 I need where `cc/v5-suites` and `cc/v5-change` stopped. Only the missing pages would say.
4. To resume version 4 I need the gate result and what the inspection found so far. Both pages are missing.
5. To resume the join I need STATE (expected). It must say how to remake `join/*` for step 19, and where the next agent starts.
6. Which test counts as "inspected" for `cc/v5-m2`: RETEST says its inspection is a draft, and the draft is missing.
7. What the "three Federal Register texts" and rule files are needed for first. No page says which next step is blocked without them.
8. What "the gate" includes. `AGENTS.md` on `main` lists the legs without the release settlement run. `gate.sh` adds it, by Julian's word of 30 December. HANDOVER 2 does not list that rule.
9. Models and effort for the agents are given. What a "lane" brief should contain is not; `vfinal/*-BRIEF.md` exist but HANDOVER does not point to them.
10. Whether the "first hour" is an hour: RETEST 1 asks for heads, tools, digests and the whole gate, which alone is about 40 minutes or more.

Terms:

| Term | Explained on the pages I was sent to? |
|---|---|
| the line | Yes, HANDOVER, top |
| the lock | Yes, HANDOVER 8 and RULES-28 |
| lane | No definition. Used from HANDOVER 2 on |
| leg | In part. RETEST 1.4 shows the numbered table; never defined |
| plant | In part. HANDOVER 5 says "planted its own defects" |
| call 41, calls 39 to 40 | Yes, via CALLS-IN-MESSAGES, which HANDOVER 2 names |
| ruling L6 | No. It is in `out/rulings/RULINGS-LIST.md`; HANDOVER does not point there |
| step, as in "step 19" | Implied only: a join step has the number of its version (`MERGE-ORDER.md`) |
| closing C5 | Only if `v5/P5.md` is read (it is) |
| LID | Yes, `AGENTS.md` and `workflow.md` |

## Contradictions

1. Pushing: HANDOVER 2 against `AGENTS.md` ("Parallel Agent Sessions") and `RULES-28-dec.md` rule 2. HANDOVER 1.4 says to rewrite RULES-28 for paths, lock, cores and suspends, not for the push rule.
2. HANDOVER 8 says the BRANCHES table counts, for each branch, the commits not on the remote. The table has no counts. Its text says the count is zero for every local-only branch.
3. `branches.sh` would write a different page from the `BRANCHES.md` beside it (other header, a count column text). The page looks older than the script.
4. BRANCHES says every commit of local-only branches is on the remote. `cc/v5-change` has commits that are not (`49c2c437`). It is not marked local only, and no count is given.
5. BRANCHES gives `cc/notes-27-dec` as `18e1b9c1`; the remote is at `1169e65a`.
6. Build jobs: HANDOVER 8 says `CARGO_BUILD_JOBS=4`; `RULES-28-dec.md` and `v5/P5.md` say 6.
7. RETEST 1.1 says to push `cc/v5-change` before the move. It is not pushed at the time of this read.
8. HANDOVER 3 says all 2,228 lines of version 4 are held and sends the reader to section 4 for the gate. Section 4 only points to a page not yet written, and RETEST says legs 7 to 9 were open.

## What I would do first

1. Clone into ext4, add the notes worktree, read `AGENTS.md`, `workflow.md`, HANDOVER, RETEST, BRANCHES and the register's two owner lists.
2. Push nothing; ask Julian to confirm the push rule and the other go-aheads of section 2.
3. Rewrite `RULES-28-dec.md` for the WSL machine: paths, lock, scratch, cores, push rule.
4. Run RETEST section 1: heads, tools, digests, then the gate alone.
5. Then close version 4 from AT-THE-CUT and the gate result, before version 5 or the line.

## Should not be on a public branch

Nothing found in HANDOVER or `out/handoff/`: no email address, password, token, long licensed extract, or personal detail beyond a first name and paths. HANDOVER 2 and 9 quote or describe messages to and from Julian; this is outside the listed kinds.
