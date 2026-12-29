---
node: state
---

# Decision: How the first commit after a restore writes its image

## Context

The savepoint is a pair of images, `B.a` and `B.b`. A commit in place overwrites the older one: slots and leaves, `fdatasync`, header, `fdatasync`. This is safe while the newer image is on the device, because a commit that is cut short then leaves the newer one to fall back on.

After a restore that is not known. Restore reads the images through the page cache, and an image that is complete there may be incomplete on the device. Call the image restore selects X and the other one Y. X can be whole in the page cache and not on the device in four ways:

| How the run that wrote X ended | What the device may lack |
|---|---|
| Killed between the header write of a commit in place and the closing `fdatasync` | X's header page |
| That closing `fdatasync` failed, and the run ended with `NC-E-IO` | X's header page |
| Killed between the `rename` of a creation commit and the directory sync | X's name |
| That directory sync failed, and the run ended with `NC-E-IO` | X's name |

If the first commit of the next run overwrites Y in place, it destroys the only image known to be on the device. A power cut during that commit can leave no valid image. The next start fails with `NC-E-SAVEPOINT-INVALID` and all committed work is lost.

**A failed `fdatasync` cannot be repeated.** After a failed `fsync` or `fdatasync`, Linux counts the pages it could not write as clean. A later sync, by any process, has nothing to write and returns success. This is known behaviour of the kernel. The repository holds no measurement of it; the storage model of the power-cut tests encodes it (state LLD §5.1). Only writing the bytes again makes the pages dirty again.

**What can be missing is only the header page or the name.** A commit in place writes X's header after an `fdatasync` that covered every other page of X. A creation commit renames X after an `fdatasync` that covered all of it. This bounds what a repair has to write.

## Decision Elements

**Gates**

- **G1, both failures.** The repair holds after a kill and after a failed sync. One that only syncs again fails this gate.
- **G2, no byte of the ABI changes.** Images stay valid for every reader, the two downstream repositories included.

**Weighted criteria**

- **C1, the newest image is never written**: major. It is the rule the crash windows rest on, and for a host whose other image is damaged the newest image is the only one.
- **C2, few shapes of commit**: major. The simulator, the crash harness and the card year name the calls of a commit, and each further shape is one that all of them must know.
- **C3, bytes and syncs per restart**: moderate.
- **C4, disk space**: moderate.
- **C5, cheap to take back**: moderate.

## Options

### A. Leave the engine as it is and state the host's duty

The design would say that a host which restarts after a kill or an `NC-E-IO` makes both images durable before it runs the pipeline. After a kill, `sync` does this. After a failed sync it does not: the host has to copy the image, sync the copy and rename it.

- **G1**: met only by a host that does the copy. **G2**: met.
- **C1** to **C5**: strong. Nothing changes.
- The case for it: two rare events must meet, an interrupted commit and a power cut within one commit of the next run, and a fresh run from the start of the ingress rebuilds the state where the ingress is still there. Against it: `nc-rust` is itself a host and would need the step, a host sees no sign that it is needed, and the savepoint exists so that this replay is not.

### B. Sync the restored image

Restore, or the first commit, calls `fdatasync` on X and syncs the directory.

- **G1**: **fails.** It repairs the kill. After a failed sync it returns success and writes nothing.
- **C3**: strong, two syncs per restart.

### C. Rewrite the restored image through a temporary file

Before the first commit, X is written to a temporary file, synced, renamed over X, and the directory is synced. The first commit then overwrites Y in place as usual.

- **G1**, **G2**: met. **C1**: strong, X is replaced and never written.
- **C2**: weak. A new sequence that is no commit.
- **C3**: weak. One whole image more per restart. **C4**: one more image of space for a moment.

### D. Write the restored image's header page again, in place

The first commit first writes X's header page with the bytes it was read with, syncs X and the directory, and then overwrites Y in place as usual. Writing the page makes it dirty again, so the sync is a real one.

- **G1**, **G2**: met.
- **C1**: weak. It writes to the newest image. The bytes are the ones already there, so a write that is cut short changes nothing on a device that keeps or replaces a sector whole. Where Y is damaged, X is the only valid image, and the savepoint then rests on that property of the device.
- **C2**: weak. A write at offset 0 of an image is the mark by which the simulator and the card year recognise a commit in place; here it would install nothing.
- **C3**: strong, one page and two syncs per restart. **C4**: strong, no extra space.

### E. A target of unknown content is written through its temporary file

The commit writes the new image to `Y.tmp`, syncs it, renames it over Y and syncs the directory: the creation commit that already makes `B.a` and `B.b`. The rule covers every commit whose target's content the store does not know, and a commit that completes makes the content known. The first commit after a restore always is one. So are the first commit to each image after a migrating restore and the commit after a failed one.

- **G1**: met. Y stays whole until the new image is on the device. The directory sync also covers X's name.
- **G2**: met.
- **C1**: strong.
- **C2**: strong. Without the rule there are three shapes, the third being a target of unknown content that is cut to 0 bytes and rewritten in place. With it there are two.
- **C3**: strong. Such a commit writes every page in either form. It makes one `fdatasync` and one directory sync where the rewrite in place made two `fdatasync` calls.
- **C4**: weak. For the length of the commit there are three images on disk instead of two. A commit that fails leaves its partial `Y.tmp` until the next run starts, on a disk that may be full.
- **C5**: strong. No format, option or signature carries it.

Limiting E to the first commit after a restore would keep the rewrite in place for the two other cases, where it is safe. It would save them the space and keep the third shape of commit in the code for them alone.

## Decision

**E.** It is the only option that meets both gates, never writes the newest image and adds no shape of commit. **D** is the alternative if the space for a third image must not be asked for: it costs less, and it gives up C1.

## Why the later commits are safe

- **The second commit** writes X in place. The image it falls back on is the first commit's, whose `fdatasync`, `rename` and directory sync have all returned success.
- **The second commit writes only X's dirty pages,** relying on the rest of X being on the device. That holds: only X's header page can be missing, and every commit in place writes the header page. X's name is covered by the first commit's directory sync.
- **The third commit** writes the first commit's image in place and falls back on X, whose second `fdatasync` has returned success. From here on every commit is of this kind.
- **A first commit that fails** leaves the store without knowledge of its target, so another commit of the same store is a creation commit again.

In general, the store writes an image in place only when its last commit was to the other image and succeeded (`NC-CORE-STATE-137`).

## What an interruption of the new sequence leaves

X is the restored image, Y the other, N the new one.

| Interrupted | Next start after a kill | Next start after a power cut |
|---|---|---|
| Before the `rename` | X and Y as they were. `Y.tmp` is deleted and X is restored | X if it reached the device, else Y, else a fresh start when X was epoch 1 and there is no Y. `Y.tmp` may be there in any state and is deleted |
| After the `rename`, before the directory sync | N is restored | Y's name leads to N, which is whole, or to what it led to before. The newest valid image is restored, X if N's name is gone |
| After the directory sync | N is restored | N is restored |

A `Y.tmp` that is left over is never read. The next run deletes it before it looks at the images (`NC-CORE-STATE-030`); until then it occupies up to one image of space.

## Consequences

- **Disk space.** A host needs room for three images whenever a run may start from a savepoint. Without it the first commit fails with `NC-E-IO`; both images are untouched and nothing is lost, but every restart ends the same way until there is room. The engine does not fall back to writing in place, which would bring the loss back at the moment the disk is full.
- **The file is replaced.** After the first commit of a restarted run, `B.a` or `B.b` is a new file: its mode and owner are those of a newly created file, a symbolic link at that path is replaced by a file, and a hard link keeps the old image. The directory must allow creating files, and an image that is itself a mount point cannot be replaced: the first commit then fails with `NC-E-IO`. A reader that has the old image open or mapped keeps a whole image that never becomes newer; it has to open the path again to see later commits, and the old image keeps its disk space until it closes it.
- **Runs that never restore** issue the operations they issue without this rule, unless a commit fails and the same store is used again.
- **Hosts without a file system.** The `wasm32` build has no `Store`. An implementation of `Storage` in memory sees operations it already has to support, but `rename` onto an existing file becomes a regular case.
- **`nc-rust`**: the disk space above. **`conformance/`**: nothing. Golden digests are of exports, the traced and fault-injected runs start fresh, and the harness sets no fault point in a restarted run.
- **`gym/fraud-velocity`**: nothing. Its upgrade benchmark measures up to the first operator call.
- **`gym/card-year`**: its kill schedule predicts what each call of a commit leaves behind, so it has to know this decision. It calls the first commit of a restarted life a *replacement*, with the calls, the installing call and the torn-write outcome of a creation (`proof-design.md` §5.2 to §5.6, `NC-GYM-CARD-PROOF-147` and `783`, `schedule.rs`, `barriers.rs`). The engine and these parts are merged together, or `attack kills` and `attack barriers` fail. Its cases of a power cut after a restart require accordingly: where X lacks its header page, a valid image after every cut; where X lacks its name, on storage that does not grant the assumption under *Limits*, exactly the loss described there. A case that requires the loss of both images anywhere else fails under this decision.
- **`zoo/ants`, `zoo/petri`**: the disk space above when they resume.
- **`murmuration`, `quantum-bio`**: the disk space above, from the revision they pin onwards. `CommitStats` has no field that says a target was cut, and `created` is true for every creation commit, one that replaces a file included.

## Limits

**A directory sync that failed is assumed to be covered by a later one that succeeds.** The state LLD (§5.1, *Where the model is assumed*) names the file systems this is assumed of and those it is not claimed for; it is not measured here. A journaling file system is expected to stop accepting changes when it cannot write its journal, so that a later success does not occur without the earlier change.

- **Where the assumption holds**, nothing is lost: the first commit's directory sync brings X's name to the device, before the second commit writes X.
- **Where it does not hold**, as on a file system that reports the failure once, forgets the change and goes on, X's name stays missing on the device until a commit replaces X. No later commit of the run does, because each is in place and gives no file a name; a run that migrated the image it restored is the exception below. The first commit is safe when the other image is whole on the device. The second, and every second one after it, writes X, returns success, and is lost at a power cut, which leaves the commit before it. The third, and every second one after it, overwrites the only image with a name. A power cut between the first `fdatasync` of such a commit and its closing one leaves the older image that X's name still leads to on the device, or none when X never had a name there, and then the next start fails with `NC-E-SAVEPOINT-INVALID`. So the danger is not confined to the time after the restart: it returns with every second commit.
- **The danger can outlive the run.** It ends when a commit has replaced X and synced the directory. The first commit of the next run does that if the next run restores the other image, as it does after an odd number of commits; a commit counts here once its header is written. If X is the newest image when the run ends, after an even number of commits or none, the next run restores X and is exposed in the same way, with no new failure. No number of restarts ends this by itself. A power cut that takes X and leaves the other image ends it too, at the price of X's commit: the next start finds no X, and a later commit creates it.
- **A kill can widen it.** A run that is killed, or stopped by an error, between the first `fdatasync` of a commit that overwrites the only image with a name and its closing one leaves neither image whole on the device, although the next start still restores one through the page cache. A power cut then loses both until the first commit of the next run has completed.
- **A migrating restore closes it.** The content of both files is then unknown, so the second commit is a creation too and replaces X.

Closing this would take a second whole image written per restart, and no more disk space than the decision asks for: the store would have to treat the restored image as unknown too. It would change no format, so it can be added later.

**The sinks are not covered.** This decision is about the two images; whether the names of the egress and DLQ files survive a power cut is a question of the runtime's sinks and of a decision of its own.
