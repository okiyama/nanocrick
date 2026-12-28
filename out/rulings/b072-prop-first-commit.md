# Ruling: the repair of B-072 (`origin/claude/prop-first-commit`, `c2087f2`)

27 December 2026. Written from the code, the documents and the recorded logs. Nothing was built or run except `b072-model.py` (beside this file), a small model of the commit protocol, not the engine. Paths are on the proposal branch unless marked **[next]** (`origin/claude/card-year-next`) or **[main]**. `D` = `docs/intent/core/state/decisions/first-commit-after-restore.md`, `S` = `docs/intent/core/state/state-design.md`.

## Recommendation: take, with conditions

The repair is right for the two ways into B-072 that a journalled file system allows, and it is small. It should not be merged as it stands, and the handover leaves out one thing Julian must decide:

**The card year's own suite says the proposal repairs only two of the three B-072 cases.** The proposal and the card year assume opposite things about a failed directory sync, and each branch has a passing test for its own assumption. Accepting point 2 of the handover is therefore a choice between the two, not a footnote.

Conditions, in order:

1. Julian rules on the failed directory sync (the fork below).
2. The gates in "Before a merge into `main`" pass on this machine.
3. The CHANGELOG, the `Store::open` documentation and the merge commit message say what a consumer must know (list below).
4. The card-year follow-up is done when `main` is merged into the card-year line, before that merge is called green.

## What B-072 is

1. A commit writes the older of the two images, header last, then syncs. It is safe because the newer image is already on the disk to fall back on.
2. After a restart the engine trusts the newest image it can *read*. If the last run was killed, or its sync failed, just before the end of a commit, that image may exist only in the kernel's memory and not on the disk.
3. The first commit of the new run then cuts the older image to 0 bytes and rewrites it in place (**[main]** `savepoint.rs:924`, `:982`). That was the only image on the disk, so a power cut during this commit leaves none, and the next start refuses with `NC-E-SAVEPOINT-INVALID`.

**The repair.** When the store does not know what the target file holds, which is always so for the first commit after a restart, it writes the whole new image to `B.x.tmp`, syncs it, renames it over the target and syncs the directory (`crates/nanocrick-core/src/savepoint.rs:920-927`, `:940-970`). The old image stays whole until the new one is on the disk. The engine change is one branch in `commit` and the removal of the "cut and rewrite" path. No byte of the file format changes.

I traced the later commits as well. The second commit writes the restored file in place, dirty pages only. That is sound: a header is written only after a sync that covered every other page, so only the header page or the file's name can be missing, and an in-place commit always rewrites the header.

## The two things the handover says he accepts

### 1. Room for three images: accurate, but it understates when it bites

- Stated in the design (`S:106`), the decision (`D:116`) and the CHANGELOG (`:51`). The inspector showed it on a real 3 MiB tmpfs (`evidence/inspect/full-disk.log`): the restart fails with `NC-E-IO`, both images unchanged, and the old engine restarts on the same disk.
- **A run that has never restarted needs only two images** (unless a commit fails and the same store is used again). A disk sized for two works until the first restart, so the shortage first shows during recovery from a crash.
- **Who hits it:** a host whose free space is below one image while two exist. An image is about 64 bytes per slot: 64 MiB for 1M slots, 256 GiB at the 2^32-slot maximum. For the card year and the exhibits this is negligible. It matters for large tables on tight volumes or quotas.
- A failed attempt leaves a partial `.tmp` that can fill the disk until the next `run` deletes it. Sinks on the same disk have no room meanwhile.
- A migrating restore needs the room for its first two commits, not one.
- The error names the target file, not `.tmp`, and does not mention a third image.

### 2. "A later directory sync covers a failed one": accurate as far as it goes, and incomplete

**Where it is stated.** The design states the assumption (`S:117`) and says it holds "on a journaling file system"; the decision says what is lost otherwise (`D:128`). **The names of file systems (ext4, XFS, btrfs, F2FS; not ext2, FAT, FUSE, 9p) are only in the inspector's report.** The CHANGELOG (`:50`) promises that a power loss "leaves a savepoint" with no condition at all. The list is reasoning from kernel knowledge; nobody measured it. I agree with it for ext4: a journal that cannot be written is aborted and later syncs fail. I am less sure of the detail for btrfs.

**What 9p means for `/mnt/c`.** Under WSL2, `/mnt/c` is the Windows drive over 9p. His rule already forbids committing, building and testing there, so development is unaffected. But the engine does not check where a savepoint lives: `nc-rust` with a savepoint under `/mnt/c` runs normally and has no power-loss guarantee, before or after this proposal. `kill -9` safety is not affected by this assumption. This laptop's root is ext4 (`findmnt`).

**What the handover leaves out: two branches contradict each other.**

| | Proposal | Card year **[next]** |
|---|---|---|
| After a failed directory sync, a later successful one | writes the lost names | writes nothing; the names are lost for good |
| Where | `S:117`; `tests/common/lossy.rs:288` | `src/proof/errors/files.rs:512-522` |
| Test that pins it | `power_cut.rs:415`, `a_later_directory_sync_covers_a_failed_one` | `tests/proof-errors/files.rs:261`, `a_power_cut_loses_a_name_whose_directory_was_not_synced_or_whose_sync_failed` |

B-072 has three cases: failed sync, kill, failed directory sync. By the card year's rule the third is not repaired. The first commit after the restart is safe, the second writes an image whose name is not on the disk, and the third overwrites the only image that has a name. The card year's design already says so: such an image needs "the first commit into each of the two files" to go through a temporary file (**[next]** `proof-design.md:1563`).

`b072-model.py` agrees. It interrupts a five-commit run at every step, restarts it, and cuts the power after every step with nothing unsynced kept. The table counts cuts that leave no image after one interruption:

| Engine | Later sync covers a failed one | Failed sync forgets the names |
|---|---|---|
| [main] | 20 | 22 |
| Proposal | **0** | **4**, all after a failed directory sync, all in the third commit |
| Proposal, with the restored image also treated as unknown | 0 | 0 |

With a second interruption the zeros stay zero.

**The fork for Julian:**

- **(a) Accept the assumption. Recommended.** On ext4 the third case should not occur, because after a journal failure no later sync succeeds. Keep the card year's stricter model and its third case, but describe that case as the accepted limit of this decision, with the loss now only in the third commit. Do not mark B-072 plainly "fixed": two cases are fixed, one is an accepted limit. Do not loosen the card year's model to get a green suite; B-095 rests on the same rule.
- **(b) Close it.** Also treat the restored image as unknown, so the first *two* commits after a restart go through a temporary file. The engine change looks like a few lines, and a migrating restore already behaves this way (`commit_form.rs:141`). It needs **no more peak disk space** than the proposal, which the decision (`D:128`) does not say. It costs one more whole-image write per restart, and the requirement lines, the simulator and the card year's kill predictor must be reworked. My model supports it; the engine has not been tried.

(a) is cheaper to reverse: (b) can be added later without a format change.

## What else he would be accepting

1. **An API removal without the required commit message.** `CommitStats::truncated` goes and `created` widens to include replacing a file. The CHANGELOG covers it (`:47-54`), but `AGENTS.md` also requires the commit message to say so with what a consumer must change. The commit that does it, `27c2523`, is titled "WIP: unfinished state … not tested". The merge commit has to carry the text. The crate is `0.1.0 - Unreleased` and no code in this repository outside the state crate's tests reads the field.
2. **Consumers.** `murmuration` and `quantum-bio` are pinned, so nothing reaches them until they move their pin. The decision says neither reads the field (`D:124`). Neither repository is on this laptop, so that is unchecked. No ABI change: no copybook, header or `Pod` struct is in the diff.
3. **The image file is a new file after each restart** (`D:117`; not in the handover, `S` or the CHANGELOG). Mode and owner are reset, a symbolic link at `B.a` or `B.b` is replaced by a plain file, and a hard link keeps the old image. Anyone who symlinks an image to another disk will find it back on the first one. By reasoning only, a container that bind-mounts the single image file would fail at the rename.
4. **An own `Storage` implementation** must let `rename` replace an existing file. This is in the CHANGELOG, and the trait already said so.
5. **Speed.** Only the first commit after a restart changes (also the first two after a migration, and any after a failed commit). It wrote the whole image before too. It now makes one data sync and one directory sync in place of two data syncs, but it no longer overlaps writing with hashing. Not measured. Ordinary commits are unchanged.
6. **`savepoint export`: no change.** Same bytes, same selection. One improvement: a reader of the older image during that first commit keeps a whole file, where today the file is cut under it.
7. **A passenger.** The branch starts from `96926b4`, which rewords `NC-CORE-RT-083`. Its message records it as Julian's ruling of 24 December. It is documents only and already on `cc/card-year`, but not yet on `main`.
8. **Not covered:** the names of the egress and DLQ files after a power cut (`D:130`, `S:119`). A whole savepoint can still fail to start if a sink's name was lost.

## Is the LID arrow intact?

Yes, with small gaps.

| Step | State |
|---|---|
| Decision | `D`: five options, two gates, limits stated |
| Design | `S` §5, §5.1, §5.2; `sim-design.md` §4.3 |
| Requirements | `NC-CORE-STATE-021` and `023` reworded, `137` to `142` new (`state-specs.md:33-41`); `NC-DST-SIM-STOR-078` and `079` new (`sim-specs.md:34-35`). These ids appear on no other branch except the proposal's own earlier one |
| Tests before code | `58adaf3` and `14e7255` precede `27c2523`. The halfway-sync cases (`b6c916b`) came after the code |
| Tests fail on the old engine | Shown by planting the old behaviour: `commit_form`, `storage` and `power_cut` all fail (`evidence/inspect/plants-summary.log`). I found no log of a red run at `14e7255` itself |
| Code | `savepoint.rs:899-970`, annotated |

Gaps: the HLD's crash-safety text (`high-level-design.md:24`, `:132`) says commits are written in place and mentions neither the replacement nor the third image. The comment at `tests/storage.rs:334` is out of date.

**Only reasoned or modelled:** everything about real power loss; which file systems qualify; the kernel's treatment of failed syncs, which `D:22` admits is not measured here; torn pages combined with lost writes. The power-cut test cannot test the directory-sync assumption, because its storage implements it.

## Before a merge into `main`

The branch is a descendant of `main` (`18e4c5e`), so there is no conflict. It touches `crates/nanocrick-core`, `crates/nanocrick-dst` and `gym/card-year`.

| Gate (`AGENTS.md`) | State at `c2087f2` |
|---|---|
| `cargo test --workspace` | Never run as one command. Most parts passed separately at earlier commits on the branch |
| `cargo test -p nc-cli --features fault-inject`, quickstart | Reported pass, not at the head |
| `cargo publish --workspace --dry-run`, needed because public items change | **Never run** |
| `cargo test -p nanocrick-dst`; the long suite with `NC_SIM_CASES=1000 NC_SIM_RESULTS=1` | 41 passed; **no long run is recorded** |
| `cargo test -p nc-conformance -p nc-layout` | Reported pass |
| `cargo test -p nc-gym-card -p nc-gym-card-oracle` | **Never completed.** Eleven targets were not run, nor was the oracle |
| `proof-sim` | **No complete run at the head**, see below |
| `nc-ants` | 3 window tests failed for lack of a graphics adapter: unavailable there |
| `wasm_build` | The wasm target was missing: unavailable there |

**`proof-sim`.** The one complete run, at `a16f3ca`, gave 118 passed, 2 failed, 2 ignored. Both failures were tests that still described the old commit, and both were corrected and pass on their own. At the new head the pieces add up to all but three tests, which passed only in that earlier run. This is good evidence and not a green gate. One complete run took about 70 minutes on the loaded two-core machine.

**The inspector.** The first line of `INSPECT.md` is "DO NOT MERGE", because of those two tests. It says it would merge once they are corrected and `proof-sim` has run to its end. The corrections came afterwards, and **no inspector has read them.** They are test-only commits, `fbdc04a`, `b2429ab` and `c2087f2`; a short fresh inspection is enough.

### Then, on the card-year line

`main` merged into `claude/card-year-next` will not be green by itself:

- One text conflict, in `docs/intent/gym/card-year/proof/proof-design.md` (confirmed with `git merge-tree`).
- **`attack errors` will go red by design.** It passes only while B-072 exists. The first two cases should report "does not show B-072"; the third should report a failure "not as that entry of BREAKS.md has it" (**[next]** `src/proof/errors/unsynced.rs:165-174`). The tests at `tests/proof-errors.rs:103`, `:114` and `tests/proof-errors/unsynced.rs:55`, requirement lines `NC-GYM-CARD-PROOF-954`, `1111`, `1118` and `1119`, the table in `proof-design.md` §6.6 and the B-072 entry all need changing.
- The inspector's trial merge used the older `cc/card-year`, which has no `attack errors`, so this has not been seen before.

## If he says no

B-072 stays open and the engine is as it is today.

- **What a user loses:** the savepoint, not correctness. The next start refuses with a clear error and no wrong output is written. A fresh run over the whole ingress rebuilds the state, if the ingress still exists. If it does not, the state is gone.
- **How likely:** rare. It needs two events: a kill or failed sync in the few milliseconds that end a commit, then a power loss during the first commit of the next run. After a *kill*, the kernel normally writes the page out within about half a minute, so the power loss must follow quickly. After a *failed sync* there is no such limit, but that means a disk already reporting errors. This is an estimate, not a measurement.
- **What would still be owed:** the decision's option A, documentation that a host must make both images durable before restarting after a crash. `nc-rust` is such a host and does not do it. The card year already claims only `kill -9` survival, which holds.
- **If only the disk space is unacceptable:** option D (`D:66-73`) rewrites one header page and needs no third image, but it writes to the newest image. It is not built.

## The case in one paragraph

The defect is real: it was reproduced on the old engine and not on the proposal, and by reading I found no hole in the repair under its stated assumptions. It removes a code path and changes no file format. Refusing it saves nothing except room for a third image and leaves the savepoint, the product's central promise, with a known way to vanish. But the branch has never passed the gate for `main`, its last corrections are uninspected, its CHANGELOG promises more than its design, and by the card year's stricter model it repairs two of three cases. So: take it, accept the directory-sync assumption openly as a limit, and merge only after the gate is green.

## Not verified

- No test was run by me. Every pass and fail above comes from the earlier sessions' logs.
- The predicted `attack errors` results come from reading the code and from my model, not from a merged build.
- Option (b) in the real engine.
- `murmuration` and `quantum-bio`; whether any version is on crates.io (the CHANGELOG says unreleased).
- Any behaviour of a real file system or disk under power loss.
