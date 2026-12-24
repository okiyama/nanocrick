# Inspection A: proposal `first-commit` (`cc/m-prop-first-commit`, `e45e483`)

**Counts:** 7 lines inspected (2 reworded, 5 new). 5 blocking, 10 non-blocking, 3 forks.

**The repair itself:** on paper, under the loss model of state-design §5.1, I found no sequence that loses both images, and
none that restores an epoch whose sink *bytes* were not durable. The blocking findings are about the lines: a wrong or half
repair passes them, or two readers build different things. One (B4) is a sequence in which the pair survives and restore still fails.

## BLOCKING

**B1. `NC-CORE-STATE-138` has no line that says what its test runs, or that shows it can fail.**
138 is the only line that states the actual guarantee ("after any sequence of process kills, failed `Storage` operations,
restarts and power cuts"). Nothing gives the sequences, a floor, the lossy storage or a defective subject. sim-design §4.3
gives the simulator's check a line of this kind (`STOR-079`); 138 and 139 have none.
- A test of one kill and one cut satisfies the words.
- A lossy storage that forgets one rule of the model, "a later `fdatasync` ... returns success without writing them", passes
  the repair the decision rejects at gate G1 (option B, sync the restored image and overwrite in place).
- Fix, as lines: (a) the test storage implements each bullet of §5.1, the failed-sync bullet with a test of its own; (b) the
  first event (kill, and error) at every storage call of a commit in place and of a creation commit, then a restart, then a
  second event or a cut at every call up to the end of the third commit, with all lost, all kept and mixed subsets, and a
  failure when a planned case did not run; (c) the same check reports a violation for a store that overwrites in place after a
  restore, one that only syncs first, one that skips the directory sync, and one that removes the target before the rename.

**B2. Removing the target before the rename passes 021, 137, 139, `STOR-078` and `STOR-079`.**
A half repair: write `Y.tmp`, sync, `remove(Y)`, `rename(Y.tmp, Y)`.
- 021 forbids only "`open`, `write_at` or `set_len` on the target itself"; 137 and 078 name only `write_at` and `set_len`.
- 139 says each image "shall each be absent or hold the bytes they held before", so an image that vanished is allowed.
- When the restored X is not on the device, a cut between the two calls can leave neither image: B-072 again. Only 138 would see it (B1).
- The design does exclude it ("it stays as it is until the `rename`"), so the lines are weaker than the design.
- Fix: 021 "issuing no `Storage` operation on the target's path other than `exists` and the `rename` onto it"; 139 "then `B.a`
  and `B.b` shall each hold the bytes it held before that commit, or be absent if it was absent before it".

**B3. "Unknown content" is defined twice, and the two differ.**
- Design §5 step 2: unknown "when the committer holds no leaf cache for it". `021` lists four events instead. Only the second
  and fourth end with a later successful commit; "has failed validation at open" and "was left in an older layout by a
  migrating restore" have no end.
- Input: `B.b` fails validation at open, `B.a` holds epoch 5. Commit 6 creates `B.b`, commit 7 writes `B.a` in place. Commit 8
  targets `B.b`: a creation commit by the words of 021, a commit in place by the design. Read as 021 says, a store that once
  met a damaged file, or migrated, never returns to dirty pages for it.
- The list is also open at the other end: a target that exists, was not there at open and was never committed (a file put
  there from outside) is in none of the four, so 023 sends it to the in-place branch with no leaf cache.
- Fix, one positive definition, used by 021 and 023: "The content of a target is known only when this `Store` restored from
  that file without migrating it, or completed a commit to it, and no later commit of this `Store` to it failed. Otherwise it is unknown."

**B4. `138` is false for the restore of §6 when a sink's name is lost; the model of §5.1 covers sinks nowhere.**
- "a restore none of whose own operations fails shall succeed". §6 "Restore protocol" includes step 9: a missing sink counts
  as length 0 and a short one is `NC-E-SINK-SHORT`.
- `FileSink` creates the sink and never syncs its directory. Sequence, sinks in another directory than `B`: fresh run, commits
  1 and 2 succeed with egress records counted, power cut. By the *Names* bullet the egress name may be gone. Both images are
  whole; the run fails with `NC-E-SINK-SHORT` at every start.
- With sinks beside `B` the same happens when the cut falls between the `rename` and the directory sync of the first commit
  and keeps the image's name but not the sink's. No commit has returned success, yet the fresh start 138 promises does not come.
- The repository knows this: card-year engine-design ("`FileSink` never syncs its parent directory ... sinks elsewhere could
  lose their names in a power cut") and `NC-GYM-CARD-PROOF-355`, which *requires* one such failure.
- It predates the proposal; what is new is a line and a sentence ("a valid savepoint always survives, a loss of power
  included") that read as covering it. Smallest fix: 138 speaks of `Store::open` (§6 steps 1 to 7) and §5.1 says that sink
  names are the host's duty. The larger fix, syncing the sinks' directory before the first commit, is a runtime change.

**B5. `137` and `STOR-078` accept an in-place write whose fallback image is stale or torn.**
- Both ask for *a* successful commit to the other file, at any time earlier in the store's life. The safety argument needs the
  *latest* commit attempt before this one to have been to the other file, and to have succeeded.
- Defect 1: after commits 1 (`B.a`) and 2 (`B.b`), a store that writes 3, 4, 5 all to `B.a` in place satisfies 137 and 078.
- Defect 2: commit 3 to `B.a` fails and the store advances its latest file anyway; commit 4 overwrites `B.b` in place while
  `B.a` is torn. Commit 1 satisfies the line. Both images are lost at the next cut or kill.
- 020 speaks against both, but it is not an ordering check, and 078 is presented as the one that needs no lossy storage.
- Fix: "... only when the last commit this `Store` attempted before the current one was to the other file and returned
  success"; 078: "... a completed commit to the other file later in the log than every earlier commit to this file"; 079 gets
  a second log, two commits in place in a row to one file.

## NON-BLOCKING

1. **Disk full: the error is named, its cause is not.** The host gets `NC-E-IO`, which any failed operation gives, and in the
   code as it stands (`Store::commit`) it carries the path of the *target*, not of `target.tmp`. Nothing says that room for a
   third image is missing. The run has by then worked up to its first barrier, and each restart repeats that. No line requires the
   behaviour for a full disk; 067 and 139 cover it only as "an operation fails". Suggest that the message name `target.tmp` and that the design say so.
2. **The partial `target.tmp` stays "until the next `run`"** on a disk that is full, shared with sinks and ingress. A consequence
   of 067 (no further operation), stated in the design, but not weighed in the decision under C4.
3. **An older sentence now contradicts §5 "Disk space".** state-design §12, first row: "The cost is twice the disk space of the state." It is three images during a creation commit over an existing target.
4. **The directory-sync assumption.** §5.1 states it as part of the model with a reason for journaling file systems; only the
   decision's "Limit" says what is lost otherwise. If it fails: X's name is missing after the first commit. The second commit
   goes in place to an inode without a name and returns success, so 138 breaks by itself. During the third, which overwrites
   the only named image, the fallback is an older image, or none when X's name never existed, and then the start fails with
   `NC-E-SAVEPOINT-INVALID`. For ext4 with a journal the assumption looks right to me (an aborted journal refuses further
   changes); that is from knowledge, not checked here. It does not hold for ext4 without a journal or ext2. §5.1 should name the
   condition ("on a journaling file system") and point to the Limit. The decision is right that closing it costs a second whole image: X's cache would have to be dropped at restore.
5. **139, "fails before its `rename` has returned".** See fork F2; the model has no bullet for a failed `rename`.
6. **023 is a compound line** (two sequences, about ten steps), older than the delta. The reworded half could stand alone: "when the content is unknown, a creation commit". A test of either half marks it done.
7. **Card year.** The decision names proof-design §5.3 and §5.6. Also contradicted once the engine changes: §5.2 (`sync_header` "as
   a rewrite"), §5.4 (`drew commit, rewrite`), §5.5, and the lines `NC-GYM-CARD-PROOF-147` and `783`, which name "a rewrite
   after a restart" as a kind of its own; 147 *fails the suite* when no kill lands in that kind. §13.2 says "No case cuts twice".
   This crosses a segment, so it has to land with the engine change or the suite is red.
8. **Lost coverage in the simulator, not mentioned.** The in-place points of sim-design §4.4 (`payload_partial`, `header_written`,
   `synced`) do not occur in the first commit of a restarted run. A plan that aims one there does not fire, and "a trigger whose run ends before it is reached does not fire" passes silently. No floor counts crashes inside a creation commit *over an existing target*, the new case.
9. **The table "What an interruption ... leaves"**: "Y's name leads to the old Y or to N, both whole". The old Y may be absent, or damaged (that is one of the reasons for this path). The conclusion holds, since N is whole and X is on the device in those cases, but the cell is wrong as written.
10. **Fresh-author wording and basis.** Decision, Consequences: "which has no meaning left and goes", "gets the calls", "has nothing left to show", "nothing until they move their pin". These narrate a change. "Each check is shown able to fail by a log that breaks it: tests hand `order_violations` a hand-written log per rule" has a line only for 078; 011 and 012 have none. The HLD promises crash safety for `kill -9`, torn headers and bit flips; survival of a power loss has no sentence there.

## FORKS

- **F1, 138, "a restore".** `Store::open`, or all of §6 with the sinks. Differ on: sinks in another directory, cut after commit 2 (B4).
- **F2, 139, "fails before its `rename` has returned".** (a) Includes the `rename` that itself returns an error; (b) only the
  operations before it. Differ on a test storage whose `rename` applies the change and then returns an error: (a) demands the old bytes and fails, (b) says nothing.
- **F3, 021, a target that failed validation at open and has been committed since.** Creation commit for ever, or in place. Differ on commit 8 of B3.

## WHERE I LOOKED HARDEST

Sequences walked on paper. X is the restored image, Y the other; "cut" is a loss of power.

| First event | Then | Result |
|---|---|---|
| Kill or failed sync at the closing `fdatasync` of X in place | cut at each call of the next run's first, second and third commit | Y, then N, then N or X. Never none |
| Kill or failed sync between `rename` and directory sync of X | the same | the same; X's name is covered by the first commit's directory sync |
| The same, X = epoch 1 and no Y | cut before N's name is durable | X, N or a fresh start; no commit had succeeded |
| Failed first `fdatasync` in place (slots partly lost, counted clean) | restart, or retry on the same store | X fails its root, Y is restored; X is replaced through its temporary file |
| Kill after `rename` in the first commit, repeated over several runs with alternating targets | cut with every pending rename kept or undone on its own | every name leads to a whole image, except that X's may lead to one without its header; Y's never does |
| First commit fails at any call, same store reused | cut during the retry | target still unknown, creation again; X's file untouched |
| Migrating restore, both images in the old layout | kill or cut in the first or second commit | both are creations; the old or the new image is restored |
| Retried commit of the same epoch | restart | same file, so never two valid images of one epoch (`NC-CORE-STATE-033`) |

- **Outputs.** Sinks are synced before the first call of either kind of commit, and restore cuts them to a barrier synced earlier. A page of a sink lost by a failed sync lies past the last committed record and is cut and written again. Only the names are open (B4).
- **Dirty pages again.** Yes. After a plain restore the second commit is in place with X's dirty pages only (035 and 023), the third likewise for the first commit's file. After a migrating restore this begins with the third commit. The claim that only X's header page or name can be missing holds in every row above.
- **Time.** One full image per restart, as the cut-and-rewrite has today; one `fdatasync` and one directory sync in place of two `fdatasync`. The extra cost is space, not bytes.

**Not checked:** no test, build or command of the engine was run; Linux and ext4 behaviour is from knowledge, not from kernel
source; torn 4 KiB pages (the model keeps a page whole); the durability of the ingress log and of `slab.bin`; the claims about
`murmuration`, `quantum-bio` and the zoo; the present code was read only for `Store` and `FileSink`. `BREAKS.md` shows as
deleted in the two-dot diff only because the branch forks before the commit that wrote B-072.
