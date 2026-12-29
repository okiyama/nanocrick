# The merge commit of `cc/first-commit` into `main`

Merge with `git merge --no-ff cc/first-commit` and this message, from the line after the rule to the end.

---

Merge branch 'cc/first-commit': a savepoint image of unknown content is replaced, never overwritten in place

nanocrick-core. A commit overwrites the older of the two savepoint images, which is safe only while the newer one is on
the device. After a kill or a failed sync the newer one may exist in the page cache alone, so the first commit of the
next run could cut the only image on the device, and a loss of power then left none: the next start refused with
NC-E-SAVEPOINT-INVALID. The store now writes a whole new image to B.x.tmp, syncs it, renames it over B.x and syncs the
directory whenever it does not know what B.x holds: at the first commit after a restore, at the first commit to each
file after a migrating restore, and after a failed commit (NC-CORE-STATE-021, 023, 137 to 142; the simulator checks it,
NC-DST-SIM-STOR-078, 079). Decision: docs/intent/core/state/decisions/first-commit-after-restore.md.

What is claimed for a loss of power is conditional. It covers the two images, under the loss model of state-design.md
5.1, which is assumed of local ext4 with its journal, XFS, btrfs and F2FS and not claimed for ext2, ext4 without a
journal, FAT, exFAT, FUSE, 9p (/mnt/c under WSL2) or network file systems. That a later directory sync covers a failed
one is part of the assumption. The evidence is a test over storage in memory; no power was cut on a device. The names of
the egress and DLQ files are not covered. What holds for kill -9 is unchanged.

The public API of nanocrick-core changes, and what nanocrick-dst observes. No copybook, header, Pod layout,
code space or byte of the savepoint format does. What a consumer must change when it moves its pin:

- Remove every use of CommitStats::truncated, in struct literals and patterns too. The field is gone.
- Expect CommitStats::created to be true also when a commit replaced an existing file, not only when the target was
  absent.
- Leave room for three images on the disk, not two, whenever a run may start from a savepoint. Without it the first
  commit after the restart fails with NC-E-IO, both images stay as they were, nothing is lost, and every restart ends
  the same way until there is room.
- Expect the replaced image to be a new file: mode and owner are those of a newly created file, a symbolic link at B.a
  or B.b becomes a plain file, another hard link keeps the old image. The process must be allowed to create files in
  the directory. An image mounted as a single file cannot be replaced (NC-E-IO): mount its directory.
- A reader that keeps an image open or mapped stays on the old image after the writer restarts, and nothing tells it so:
  it must open the path again. The old image keeps its disk space until the reader closes it.
- An own Storage must let rename replace an existing file, in one step.
- nanocrick-dst: in the first commit of a restarted run aim faults at TmpWritten, TmpSynced, Renamed or DirSynced. The
  in-place points (PayloadPartial, HeaderWritten, Synced) do not occur in it, so a trigger that names one there does not
  fire, and Trigger::Op indices shift from that commit on. order_violations reports a new kind of violation: a commit in
  place that does not follow a completed commit to the other image in the same run.

The kill predictor and schedule of the card year know the new form of the first commit (NC-GYM-CARD-PROOF-147, 283, 486,
783). The branch also carries 96926b4, the wording of NC-CORE-RT-083: documents only.

Co-Authored-By: Claude Opus 5.6 <noreply@anthropic.com>
