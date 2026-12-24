# Blind reading: `engine-specs.md` (`NC-GYM-CARD-ENGINE`)

Only this one specs file was read. Line ids are shortened (`RUN-045` = `NC-GYM-CARD-ENGINE-RUN-045`).

## Counts
- Requirement lines read: 142 (32 OPS, 13 TICK, 97 RUN).
- Forks: 21. Exit code or run/refuse differs: 1-10. Disk or seam effects differ: 11-13. Returned outcome or message differs: 14-18. Operators and Settlement: 19-21.
- "Noticed?" is my guess at whether an implementer would see the choice while coding.

## Forks: which exit code, or whether it runs at all

**1. RUN-023, RUN-021: "another process holds the lock"; the kind of lock is not named.**
- Build 1: `flock` (per open file). Build 2: `fcntl` record lock (per process).
- Input A: two threads of one process call `start` on one directory. Build 1 refuses the second with 75; build 2 lets both run on the same `sp`, `egress.bin` and `dlq.bin`.
- Input B: a test holds the lock with the other mechanism. On local Linux file systems the two do not see each other, so `start` runs instead of returning 75.
- Noticed? Probably not; each build passes its own two-process test.

**2. RUN-020 against RUN-029..032 and RUN-045: a missing directory is not in the order list.**
- Build 1: directory test first, 66. Build 2: options are validated before touching the disk, 64. RUN-021 forbids that only for an *existing* directory.
- Input: missing directory, `stop_at_epoch = 0`.
- Noticed? Perhaps half would.

**3. RUN-033, 034, 044, 045: "presence of `ingress.manifest` and `ingress.bin`".**
- Build 1: presence by `stat`; read errors surface later, at the content step. Build 2: presence by opening each file in turn, so an open error is 74 at once.
- Input A: `ingress.manifest` unreadable (mode 000), `ingress.bin` absent. Build 1 gives 66, build 2 gives 74.
- Input B: malformed manifest, `ingress.bin` unreadable. Build 1 gives 65, build 2 gives 74.
- RUN-045 has no place for 74 in its order. Noticed? Unlikely.

**4. RUN-062 against RUN-050..055: one image is bad, the other cannot be read.**
- Build 1: load both images, then judge: 74. Build 2: load and judge `sp.a`, then `sp.b`: 65.
- Input: `sp.a` valid with a foreign `run_tag`; reading `sp.b` returns EIO.
- Noticed? Unlikely.

**5. RUN-074 against RUN-050..055 and RUN-045: two valid images of equal epoch, one also failing a check.**
- Build 1: `check_images` runs first: 65. Build 2: reads RUN-074 as unconditional and tests epochs first: 70.
- Input: `sp.a` and `sp.b` both valid at epoch 4, `sp.b` with a foreign `run_tag`.
- RUN-057 speaks only of a "lower" and a "higher" epoch. Noticed? Some would.

**6. RUN-071 against RUN-056: images gone, "the record of commits" still there.**
- Build 1: no image, so run from the first record (RUN-071 literally). Build 2: treat the leftover commit record as lost savepoints and refuse, or let the engine refuse; RUN-056 implies it matters by telling the user to remove it too.
- Input: finished directory, delete only `sp.a` and `sp.b`, call `start`.
- Noticed? Yes if the engine refuses, otherwise no.

**7. RUN-066 with existing images: a sink file is missing or too short for the image.**
- Build 1: create an empty `egress.bin` and let the restore set its length; if that is a plain truncate-to-length, the file is extended with zero records and the count check RUN-087 can still pass. Build 2: refuse with 65 because the committed output is gone.
- Input: valid image recording 100 egress records, `egress.bin` deleted. The same applies to a 0-byte `egress.bin`.
- No line covers it. Noticed? Unlikely, and the harm is silent.

**8. RUN-066, 067, 024: failures between the last check and the engine.**
- Creating `dlq.bin` fails, or the directory sync fails. Build 1: 74. Build 2: some other code, or the raw I/O error. No line gives a code (RUN-044 is limited to "reading a file during the start checks").
- Also: `egress.bin` was just created and `dlq.bin` fails. Remove `egress.bin` or leave it? RUN-047 covers only refusals "at any check".
- Input: `dlq.bin` exists as a directory. Noticed? The code yes, the leftover no.

**9. RUN-053, 060, 062: a failed ingress read inside `check_images`.**
- RUN-062 gives 74 only for images read through `Storage`; RUN-044 binds only `start`. Build 1: 74. Build 2: pass the `Source` error through with its own code, or 65 ("record not found").
- Input: direct call of `check_images` with a `Source` that fails at `ingress_record_offset - 1`. Noticed? About half.

**10. RUN-082, 087, 088 against RUN-092: an end check that cannot be carried out.**
- The engine succeeded, then reading `sp.a` or the length of `egress.bin` fails. Build 1: `start` returns error 74. Build 2: an outcome with a failed verdict, exit 1 (RUN-092: "not an error").
- Input: storage error on the first read after the engine returns. Noticed? About half.

## Forks: disk and seams

**11. RUN-066 against RUN-068: sinks created before or after `assemble`.**
- Build 1: create the sinks, sync, assemble. Build 2: assemble, then create the sinks.
- Input: a manifest that passes all checks but whose configuration the engine's builder rejects (for instance `slot_count` above an engine limit). Build 1 leaves two new empty files, build 2 leaves only `lock`. RUN-047 does not decide, since a builder error is not one of the listed checks.
- Noticed? Unlikely.

**12. RUN-070, 082, 087: do the end checks read through the caller's wrapped seams or the plain files?**
- RUN-070 forbids calls only *before* the restore. Build 1: end checks use the wrapped `Storage`. Build 2: they open the files directly.
- Input: a storage wrapper that counts reads, or fails the third read. Call counts differ, and so can the verdict.
- Noticed? Unlikely until a fault-injection test breaks.

**13. RUN-069, 077, 078: where the observer that records `seek` and the CHECKPOINT sits.**
- `start` must watch the source. Build 1: observer outside the caller's wrapper (sees what the engine asked; but the engine then uses the observer, not "the seam that wrapper returns"). Build 2: observer inside (sees what the wrapper forwards).
- Input: a source wrapper that buffers, or that serves `seek` itself. Build 2 reports a wrong or missing first record, and RUN-081 then fails a good run.
- Noticed? Unlikely.

## Forks: outcome and messages

**14. RUN-077: "the target of the last `seek`" against the first record actually processed.**
- If the engine seeks to `offset - 1`, reads the CHECKPOINT and carries on without a second seek, build 1 (literal) reports `offset - 1` and build 2 (the meaning of "first record") reports `offset`. RUN-081 then differs by one.
- Input: any resume, if the engine behaves so. Noticed? Yes, through RUN-081.

**15. RUN-082, 083, 090: how many failures are listed.**
- No valid image after the run. Build 1: lists RUN-083 only. Build 2: also lists RUN-082 with "found: none", since "every end check that failed" must be listed.
- Input: a fresh run whose only CHECKPOINT the host rejects (allowed by RUN-043). Noticed? Unlikely.

**16. RUN-056 against RUN-050..053: the recovery message when two faults apply.**
- Build 1: stops at the first fault (`slot_count`) and does not name the recovery. Build 2: names it whenever the refused image has `run_tag` 0, whatever the first fault was.
- Input: valid image with a wrong `slot_count` and `run_tag` 0. The same split occurs when `sp.a` has a foreign tag and `sp.b` has tag 0.
- Noticed? Unlikely.

**17. RUN-010, RUN-032 (OPS): ownership verification when not given.**
- RUN-008 and RUN-009 give defaults for partition, batch size and ring capacity; none is given for this setting. Build 1: engine default. Build 2: on (or off) by the author's choice. It is also unstated whether `start` offers the option.
- Input: an operator wrapper that writes a foreign byte, setting not given. One build reports a violation, the other completes.
- Noticed? Some would.

**18. RUN-050, 052: "the manifest's" `slot_count` and "the number of ingress records" in a direct `check_images` call.**
- Build 1: the plan written in the manifest, and the manifest's length. Build 2: the derived plan (as in RUN-002), and the length of the `Source`.
- Input: direct call with a manifest whose written plan differs from the derived one, or with a `Source` shorter than the manifest says. Through `start` the two agree.
- Noticed? Unlikely.

## Forks: operators and Settlement

**19. OPS-030: wrapping is demanded only for `AUTH_DECIDE`.**
- Build 1: wrapping arithmetic everywhere. Build 2: plain `+` and `-` in the `ACCOUNT_OPEN`, `AUTH_RECORD`, `CLEARING` and TICK paths, which panics in debug and wraps in release.
- Also, only "sums and differences" are named: a product, or an index into the decision log from a garbage `window_next`, may still panic on "any bit pattern".
- Input: a `CLEARING` leg on an APPROVAL slot whose amount field is `i64::MAX`, debug build. Noticed? Unlikely.

**20. TICK-011, TICK-012: how much is written before the panic.**
- Build 1: validates all accounts first, then writes; the table is untouched. Build 2: validates each account as it reaches it; earlier accounts are already posted, and the bad account may have non-`response` changes.
- Within build 2, an account with nothing due may never be looked at, so it does not panic although the words require it.
- Input: two accounts, the second with `window_base > window_next`, effective TICK; compare the table after a caught panic. Noticed? About half.

**21. OPS-010..013, 016..024: a data record that is none of the four legs, given directly to `card.network` or `card.issuer`.**
- In the chain `card.edge` presumably rejects it. In a direct call, build 1 leaves the scratch byte alone and returns `DROP` from `card.issuer`; build 2 clears the byte, or hits `unreachable!`.
- Input: direct call with an unknown record kind. Noticed? Yes, the `match` forces a choice, but a silent one.

## Terms used but not defined, values needed but not stated
- "The record of commits beside them" (RUN-056): no file name, no statement of who writes it or what `start` does with it.
- "WORLD slot" (TICK-004, RUN-054) and "slot 0" (TICK-002): never said to be the same slot.
- "Accepted TICK" (RUN-055) against "effective" (TICK-001): if an ignored first TICK leaves `run_tag` 0, the two readings differ on what the refusal means.
- "Newest" valid image (RUN-082): presumably the highest epoch; not said.
- Not a directory: the run directory path names a regular file. 66 or 74 is not stated (RUN-020 says only "does not exist").
- Fewer than two records in `ingress.bin` (0 or 128 bytes, manifest agreeing): RUN-042 does not say so outright; I would refuse with 65, a careless build underflows.
- A panic in `Settlement` during `start`: the exit code is not stated, nor whether the default panic message on stderr breaks RUN-093.
- `card-year run` when "a check of the command itself" fails (RUN-094): neither the checks nor the exit code are here.
- Existing non-empty `egress.bin` and `dlq.bin` on a fresh run (RUN-071, for example after the recovery of RUN-056): whether the engine or `start` empties them is not stated.
- Needs the engine API: whether `records_in` counts CHECKPOINT and END_OF_STREAM (RUN-081); what `last_epoch` holds when a second `start` on a finished directory commits nothing (RUN-086); what happens when `stop_at_epoch` is at or below the restored epoch (RUN-084).
- Needs `rules-design.md`: OPS-006, 007, 010, 011, 016-023, TICK-001, 002, 005, RUN-002, 037, 038. Needs `world-design.md`: RUN-035.

One consequence that is specified, not a fork, but surprising: by RUN-055 and RUN-057, a run stopped or killed after a commit that precedes the first TICK cannot be resumed, even when a newer valid image carries the right tag.

## What I would have had to ask before starting
1. Which lock call, and must a second `start` in the same process also get 75?
2. Where do a missing directory, unreadable files (74) and equal epochs (70) sit in the RUN-045 order, and what code applies to failures after the checks and during the end checks?
3. What must `start` do when images, sinks and the record of commits disagree (one missing, empty or left over), and do the end checks read through the caller's seams?
