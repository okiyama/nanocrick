# Bring the proof leaf's text in line with tonight's rulings

You edit two files and nothing else, in the worktree `~/projects/nanocrick-cy-docs` (branch `cc/cy-docs`):
`docs/intent/gym/card-year/proof/proof-design.md` and `docs/intent/gym/card-year/proof/proof-specs.md`.
Another agent edits the engine, rules and world leaves in the same worktree at the same time: do not touch its
files, do not run `git add`, `git commit` or any other git command that writes. Do not build or test anything.

## What this is

The card year (a gym leaf of the repository `nanocrick`) is built under Linked-Intent Development: design
documents and one-line requirements (`*-specs.md`) come first, tests and code follow them. During the test-first
phase, requirement lines were found that admit two readings, or that disagree with their design section. The
coordinator ruled on each. Tests and code on the integration branch already follow the rulings. Your job is to
make the text say what was ruled, so that a reader who knows nothing of tonight reads one meaning.

## Rules of the edit

- Read `AGENTS.md` (section "Linked-Intent Development") first. Documents carry current intent, written as if
  authored fresh today: no "changed", "now", "previously", "ruling", "fork", "tonight", no mention of lanes,
  agents, inspectors or tests that found something. State what is required, plainly.
- Requirement lines live only in `proof-specs.md`, one line each, in the form the file already uses
  (`- [ ] **NC-GYM-CARD-PROOF-NNN** — …`). Ids are stable: reword a line in place, keep its id. A requirement that
  no existing line can carry gets a new line with the next free id (the highest id in the file plus one, counting
  up), placed in the group it belongs to. Never reuse or renumber an id. Never write a compound "shall X and Y"
  where two lines are clearer.
- Change only what an item below names. If the text already says what an item rules, change nothing for it and
  say so in your report. If an item seems to contradict another line you are not asked to change, do not resolve
  it: report it.
- Where a cold reader would ask "why this and not the obvious other thing", add one row to the design's
  "Decisions & Alternatives" table (decision, the alternative turned down, the reason), in the table's own form.
  Items marked (D) want such a row; the alternative is given in square brackets.
- Keep the house style of the files: plain words, defined terms of §1.1, inclusive ranges written `..=` in code
  and "a to b" in prose, no performance numbers.

## Items

Kill schedule (design §5, specs section 2)

1. §5.2, the evidence table and the group "Probe": the field `call` holds the method name of the seam call, with
   two exceptions: the header write is `header`, and the `sync_data` that follows the header write of a commit in
   place (whether the commit wrote from the cache or rewrote its target) is `sync_header`. The `sync_data` of a
   commit that creates its target, which comes before the rename, is `sync_data`. One requirement line in "Probe".
2. §5.4 and PROOF-119: a plan whose fields do not fit its class's row of the table is a usage error, exit 64.
   Name the misfits: a cut on a `restore`, `source` or `tick` plan; no cut on an `egress` or `dlq` plan; a sink
   cut of 128 or more; the index `after` together with a cut (a number or `~n`). (D) [accept the plan and report
   that it did not land: a typing error would then look like an engine that survived a kill that never happened]
3. §5.4 and §5.5: a numeric index that lies past the end of the commit's calls is treated alike for drawn and
   explicit plans: the kill lands in the phase `after`, its cut is not applied, and the resolved plan is listed as
   `after:-`.
4. PROOF-120: every line of the kill list gives the class drawn and the survivor, except that the finishing line
   gives neither and that the line of an explicit plan gives `given` in place of the class drawn (as §5.4 prints).
5. §5.2 and §5.5 (check 1) and a requirement line in "Checks after a kill": the evidence of a kill in the phase
   `restore` carries epoch 0, since no epoch has been restored or committed in that life; the probe never copies a
   plan's field into evidence. A `restore` kill has landed when the child died of signal 9, the evidence has phase
   `restore`, its ordinal equals the plan's index, its epoch is 0, and the plan's epoch equals the survivor
   predicted for the life before. The survivor after a `restore` kill is the plan's epoch. (D) [the probe writes
   the epoch being restored: it cannot know it before the image is read, so it could only copy the plan, and the
   check would compare the plan with itself]
6. "Checks after a kill": when a life's evidence names a call that the planned commit cannot make, the kill run
   fails a check (exit 1); such a kill is neither counted as landed nor as not landed. (D) [count it as not
   landed: a changed engine sequence would then silently thin out the kills]
7. "Kill runs" or "Probe", wherever the `closed` line is specified: a kill at the closing call of a commit dies
   before the `closed` line of `epochs.tsv` is written; the next life writes the line marked `restored`.
8. PROOF-196: a life reports the epochs whose invariants it checked on standard error, in lines the parent
   parses. PROOF-145: "drawn" means the plans of seeded lives; an explicit plan draws nothing. PROOF-459: "each
   of its streams" includes `slice` at the scale `long`. Reword each line only as far as needed to say so.
9. PROOF-094: the schedule counts as `tick` targets only TICK records that pass host validation, and the list of
   TICKs handed to the schedule is built from the stream with rejected TICKs left out (say who filters: the
   parent, when it reads the stream).

Source scan (design §11.1, group "Determinism")

10. PROOF-242: a forbidden identifier counts wherever it stands except in a line comment, so also in a string and
    in a block comment; a floating-point literal and the token `unsafe` count only in code. An attribute such as
    `#[unsafe(no_mangle)]` is code. PROOF-245: `unsafe` is refused in both packages, `nc-gym-card` (outside
    `src/proof/probe.rs`) and `nc-gym-card-oracle`. PROOF-479: the scan follows `#[path = "…"]` on a `mod`
    declaration, resolved against the declaring file's directory, `..` included.

Matrix and fixtures (design §7, §3)

11. PROOF-267: "every cell" is every cell of the matrix at the scale the command runs at (20 at `fast`, 60 at the
    full scale). PROOF-165: the cell of partition `3` carries an explicit ring capacity of 1,024.

Invariants (design §8, group "Invariants")

12. PROOF-186 and PROOF-188: on a stream that is not well formed, the three checks that hold for well-formed
    streams only (`recon_breaks`, `ticks_ignored`, `approval_flags`) are named as skipped, like V14 to V18 when
    their input is missing. (D) [say nothing about them: a check that was not made would be invisible]
13. PROOF-183 and PROOF-185: with `--previous` older than a kept image, V18 is evaluated against both.
    PROOF-180 and PROOF-181: clean barriers are counted over the accepted CHECKPOINTs of the whole ingress; a
    CHECKPOINT that host validation rejects is no barrier. PROOF-187: a violation names the slot and the field on
    the left of the invariant's formula; V17 names the approval's id and `approval_slot`.
14. §13.2 ("Not attacked, or known to be false"): the invariants accept any fitting due day, not only the
    earliest (rules INV-006), so a due date one cycle late passes them and is found only by the comparison with
    the oracle. One line.

Comparison with the oracle (design §9.2, group "Comparison with the oracle")

15. PROOF-474: at every compared barrier, the three offsets the run recorded in its `epoch` line must equal the
    oracle's own: egress and dead letters against the oracle's counts at that barrier, `ingress` against the
    barrier record's position plus one. (D) [trust the run's own offsets: a run that lost its last committed
    record and counted accordingly would pass]
16. PROOF-471 and PROOF-474: when a requested epoch was not committed, the other requested epochs and the sinks
    are still compared; a difference gives exit 1, and without one the command exits 2 (not checked), never 0.
    PROOF-224 or its neighbour: a run without any barrier gives exit 2.
17. PROOF-218 and PROOF-536: an image whose epoch id differs is a difference (exit 1); an image whose slot count
    or profile differs from the model's is a refusal (`CARD-E-IMAGE-FOREIGN`, exit 65).
18. PROOF-223: when `epochs.tsv` holds more than one line for an epoch, every one of them must agree with the
    comparison, and two lines of one epoch that differ from each other are a failed check (exit 1).
19. PROOF-226 and PROOF-230 and the example of §9.2: the slot the report details is the lowest differing slot id;
    correct the example, which details slot 1399 while listing 6, 30 and 1399. For a difference in reserved bytes
    the report names the first differing byte.
20. PROOF-228: a record counts for the slot its `domain_id` names, dead-lettered records included, except a
    control record whose `domain_id` is 0, which counts for no slot.

Commands (design §2, group "Commands", "Run directory", "What `run` checks")

21. §2 and PROOF-001 (or a new line beside it): on the command line `--seed` and `--mutation-seed` are written as
    the manifest writes them, 16 lowercase hexadecimal digits without a prefix; `--kill-seed` and `--kills` are
    decimal. Parameter flags are the manifest's parameter names with hyphens for underscores. A flag that takes
    one value and is given twice is a usage error. `--keep-images` or `--pause-at` together with `--kill-seed` or
    `--kill-at` is a usage error.
22. §2.3, PROOF-422 and PROOF-429: `run --fresh` checks everything before it removes anything, the agreement of
    all flags included; `--keep-images` naming an epoch that is no barrier is refused with 64 and nothing is
    removed. `--fresh` in a directory without a manifest and without results generates the stream and runs.
23. PROOF-009 and PROOF-063: `export DIR --out FILE` is refused with exit 64, nothing written, when FILE lies in
    the run directory.
24. PROOF-023 and the refusal table of §2: any malformed complete line of `epochs.tsv` is `CARD-E-EVIDENCE`, not
    only a wrong first line.
25. PROOF-528: `mutate` whose `--from` and `--dir` name the same path is a usage error, exit 64, judged from the
    flags before the file system is looked at.
26. PROOF-011 and PROOF-042: the approval slots that `report` counts are those with any non-zero byte.
    PROOF-041: the dead-letter reasons printed are 1 to 11 always, and any other reason found.
    PROOF-010 and PROOF-011: `report` prints one line per entry, beginning `statement` or `request`.
    PROOF-427: say in words that `incomplete, exit 2` is printed when it applies (the brackets of the design's
    notation are not printed).
27. PROOF-535: no command reads an ingress file beside a separate manifest; the line binds the function that
    checks an ingress file against a manifest. Reword so that it has something to act on.

## Report

Write `~/projects/card-year-run/reports/doc-debt-proof.md`: for every item, the ids changed, the ids added and the
section edited, or "already so"; then anything you found that contradicts an item and did not resolve. Reply with
ten lines at most: counts (lines reworded, lines added, decision rows added), new highest id, and the open points.
