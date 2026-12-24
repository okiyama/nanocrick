# Inspection A, lane io-errors (`cc/m-io-errors`, 2d10ee5): NC-GYM-CARD-PROOF-935..954, reworded 269, 412
## Counts
- Lines read: 20 new, 2 reworded. Ids in range, unique, house form, no brand names, no measured number in a line.
- BLOCKING 11. NON-BLOCKING 15. FORKS 5.
- Line 954 (known defect): the scenario is real by `state-design.md` §5 and §6, and §13.2 states it correctly as **False**.
  The line does not yet say what the dispatch asks: B1 to B4.
## BLOCKING
- **B1. Nothing makes the output or `BREAKS.md` say that the case shows a defect (954).** §6.6 says "Like the raw column of §10 it
requires what the engine does". §10 does three things more: a line `shows B-nnn` / `does not show B-nnn` (827, for `attack engine`
only), a `BREAKS.md` entry of class `engine` (§10 last paragraph and 407, whose lists lack this defect), a `Reproduce` field tied to
a case (825, 826, `attack engine` only). Without them `short:unsynced-image` is one more passed case of `errors`, and a reader of
the output takes the defect for a claim that held.
Fix: a line that `attack errors` prints this case apart from the sweep and its passes, with `shows B-nnn` when the refusal occurred
and `does not show B-nnn` when not; a line that `BREAKS.md` holds the entry, class `engine`, status `open`; add it to §10's list.
- **B2. 954 does not fix the case.** Missing from the line: the stream (`short`), the scale, which closing sync (design: "the first"),
that the sync failed *without effect* (after `late` the image is durable and nothing breaks), that later calls work again, and the
partitions of both runs. The scale is open in the design too: at `fast` the suite does not run `short` (936, §3 table), so one team
runs the case under `cargo test` and another only at `release`.
Fix: name all of these in 954; add the case to the `errors` row of §3.
- **B3. Whether the case turns red on repair depends on a rule the documents leave open, and the requested repair contradicts §6.6.**
940: after a failed sync, later syncs "of the same file **in that run**" report success and make nothing durable. §6.6 on the case:
the second run goes on "over the same model, in which the effects stay unsynced". If the false success lasts into the second run, an
engine that syncs the image it restores gets "success", nothing becomes durable, the refusal still occurs, and the case **stays green
after the repair**. If it ends with the first run, the case turns red as §6.6 promises. §6.6 also says of Linux "the error is reported
once, and the pages count as clean". By that sentence a second process's sync writes nothing either, so §16 request 4 ("sync the
selected image") would not close the window after a failed sync, only the one after a kill.
Fix: state in 940 and 954 what a sync in the second run does; in §6.6 and §16 name a repair that works under that rule (for example
writing the image again before the other is overwritten), or say that request 4 closes the kill window only.
- **B4. 954 can pass for a wrong reason, and other outcomes are not judged.**
(a) It needs "at least one such cut". A cut that ends in *success with wrong outputs* passes beside it; the control of `power` rules
this out with a second line (356). Fix: every other cut must end with the outputs of a run without errors.
(b) It opens "When ... a second run has resumed from that image". If the engine is changed so that the second run does not resume from
it, the condition never holds and the line asks nothing. Fix: the suite fails when the second run does not resume from that image.
(c) A model that loses *synced* content would keep the case green after a repair. Fix: a test with an engine or storage double that
makes the image durable, for which the case must fail (see B5). The refusing cuts can also be stated exactly: with nothing kept they
lie after the first `sync_data` of the second run's first commit and before its closing sync takes effect. Before that sync the other
image is still durable, so §6.6's "a power cut during that commit leaves no valid image" says too much for the modelled case.
- **B5. No line requires any assertion to be shown able to fail.** Only §14 X13 says that runs that "swallow a failed sync, or commit
after a failed write, are handed to the suite and must fail it by the name of the assertion". No id carries it, and it covers two
defects. Without a line for a defective subject: 942 (error swallowed; wrong code; wrong text), 943, 944, 945, 946, 947, 948, 949, 950,
951, 952, 953, 954. Fix: a line for the two doubles of X13, and one that names, for each other assertion, the defective subject.
- **B6. 942 cannot tell the first error from a later one when the storage keeps failing.** §6.6: "the text of a later error is a
failure". But 939 has every later call fail "with the same error". Defect that passes: the engine ignores a failed egress `push` and
stops at the next failing sink sync. Same text, so 942 passes; no storage-seam call followed, so 944 passes; no commit, so 945 passes;
the next run is right. At `fast` each call has one continuation only, so for about half the calls nothing else looks.
Fix: the text holds the number of the failed call and later failures carry their own; 939 says "an error of the same kind".
- **B7. 949 admits two counts, and one of them always fails at `fast`.** "apart for one stage and for several stages and apart for
storage that works again and storage that keeps failing": two separate splits, or their product of four? `short` has two creation
commits, so the three runs of a stream make 3 renames (2, 1, 0). By 939 and 941: n=0 is `3`/works, n=1 is `2,1`/fails, n=2 is
`1,1,1`/works. As two splits every count is above 0; as a product "one stage, keeps failing" is 0 for `rename` and the suite can never
pass. Also open: per stream or over all streams. Fix: say "in two separate splits, summed over the streams", or list the product.
- **B8. "Kind of call" is not defined (937, 939, 941, 949), and the pooled reading leaves a hole no floor sees.** Is `open` one kind or
three modes? Is `sync` one kind or one for each sink? Partition and continuation of every case hang on it. If `sync` pools both sinks:
each barrier and the end of the stream sync egress, then the DLQ (`NC-CORE-RT-022`, `-025`), so egress always has even `n` and the DLQ
odd `n`. The DLQ's failed sync then runs only in `2,1` and `1,2`, never in one stage, and egress never in those two, at `fast` and at
`release`. An engine that drops the DLQ's sync error in its one-stage path passes both scales with all counts above 0. `truncate` has
the same pattern if restore cuts egress before the DLQ (not verified).
Fix: a list of kinds in the lines, egress and DLQ apart, `open` by mode.
- **B9. `short-v2` and `hostile-short-v2` cannot be built from the text (935, 936).** §6.6 gives "half of the payments split" and "a lead
that puts nearly every payment 21 days before its due day". The parameter is `payment_lead_weights`, a list of up to 22 weights, and
"nearly" fixes no list. The other settings of `world-design.md` §2.4 are not said to be at their defaults. Two teams get two streams.
Fix: the parameter names with their values in §6.6.
- **B10. The guard against empty streams has no line.** §6.6: "The suite requires accepted payments in both and dead letters in both
hostile streams." Without a line, `hostile-short-v2` may hold no accepted payment while §13.1 claims "at both rules versions". The same
goes for the restarted runs: §6.6 gives them "a tail in both sinks"; 937 leaves it out (349 has it for `power`). Without a tail a
failed `truncate` without effect loses nothing. Fix: one line for each.
- **B11. The file-size-limit case does not show what it says (951).** §6.6: egress "must have grown up to the limit, which shows that a
part of a write was taken". No line requires it, and the inference fails: if a `push` ends exactly at the limit, egress stands at the
limit and the next write is refused whole. A `FileSink` that takes a short count for a full write then goes unnoticed. The limit is a
multiple of 512 bytes, 4 records, so this can happen. Fix: a line that requires the limit to lie inside a `push` of the run without a
limit (or a partial count to be observed) and egress to end at the limit.
## NON-BLOCKING
1. **946 against §6.6.** Design: "when the failed call *belongs to a commit*"; line: "a *storage* call of the commit". See fork F3.
2. **946 is loose.** The next run sees the files as the program left them, so the survivor is predictable, as in §6.1. As written, a
   restart that always falls back to `g-1` passes. The line also does not say that epoch 0 is a start at record 0 (352 does).
3. **944** says "the call that failed"; restore also meets natural not-found results. Say "the call that was made to fail". Calls to a
   *sink* after the failure are not looked at; say so in §13.2 or add them.
4. **943**: the engine catches panics and reports `NC-E-INVARIANT`; a panic in one stage beside an I/O error in another may show only
   in a panic hook. Say how a panic is observed.
5. **945**: "a valid image it leaves": as the program sees the file, or by its synced content? The sinks are judged by synced content.
   Print how many cases had an image.
6. **947** has no time limit for the second run (942 has one) and does not say that "outputs" are egress, DLQ and export (271 does).
7. **948** does not name slots: "agree at every barrier, in egress and in dead letters". Say "on every slot at every barrier".
8. **951, 952** name neither the streams nor the rules versions; 952 reads "in the directory of such a run", undefined alone. "Fresh
   directory" must hold a finished ingress, or `card-year run` generates it and meets the limit in `ingress.bin`.
9. **953** asks only for "no success". Any error passes, also a failure to open the device. §6.6 names `ENOSPC` for the writes; the line
   should too, and should require that the device was opened.
10. **Compound lines** a test can half pass: 938, 939 (continuation and schedule), 949, 950 (three conditions), 951 (four outcomes).
11. **No line** for "An error has landed when the wrapper returned it", which 949 leans on, nor for the case ids that 416 prints.
12. **§13.2, `FileSink` and `FsStorage`**: "`FsStorage` ignores a failed `sync_file_range` by design (`state-design.md` §9)". §9 does not
    say so; it says a failed operation ends the commit. The row should state it as observed or cite another place.
13. **§13.1, R2 in part** is accurate for one error, but should point to the exception: the next run gives the right output, yet a power
    cut during it can lose both images (§13.2).
14. **Fresh-author test**: Decisions row "The unsynced image" says "today's loss"; write "the loss". "Would be fooled by it" is loose.
15. **269, 412**: rewording is sound and complete; 410, 413, 138 to 144 cover `errors` as they stand.
## FORKS
- **F1 (940).** After a failed sync, do later syncs skip only the effects pending at the failure, or also those issued afterwards? §6.6:
  "none of *its* unsynced effects ... the pages count as clean" (the first); 940: "make no unsynced effect durable" (the second).
  Input: an engine that writes the page again and syncs: durable under the first, lost under the second.
- **F2 (940, 954).** Does the false success of later syncs last into the second run? Input: an engine that syncs the restored image:
  red under "no", green under "yes" (B3).
- **F3 (946).** Egress or DLQ sync that opens the commit of `g` fails: must the next run resume from `g-1` (line), or may it be `g`
  (design, since §12.3 lets that sync open the commit)? Input: an engine that commits `g` after the failed sync.
- **F4 (949).** Two splits or a product of four. Input: `rename` at `fast` (B7).
- **F5 (937, 941).** Kinds pooled over sinks and `open` modes, or apart. Input: a DLQ sync, at `fast` in one stage never or sometimes (B8).
## For each assertion, a defect it would not notice
| Line | Not noticed | Floor if nothing ran |
|---|---|---|
| 942 | swallowed error, later one with equal text (B6) | yes, 949, per kind and error |
| 943 | panic caught in another stage | general floors only (142, 458) |
| 944 | sink calls after the failure | as 943 |
| 945 | nothing to judge when no image is valid | as 943; conditional, 143 applies |
| 946 | restart that always takes `g-1` in a commit case | as 943 |
| 951, 952 | short count taken as whole, limit at a `push` boundary (B11) | none of its own |
| 953 | wrong error, device never opened | none of its own |
| 954 | wrong outputs at other cuts; model that loses too much (B4) | "at least one cut" |
## Where I looked hardest, and what I did not check
Hardest: 954 with §6.6, §10, §13, §16 against the commit and restore protocol; the arithmetic of 939, 941 and 949 on `short` (9 epochs, 2
creation commits); the Linux sync rule. Not checked: any code of the engine or of `gym/card-year` (documents only, plus `BREAKS.md`);
nothing was run; whether `hostile-short-v2` fits the fast tier; the behaviour of `/dev/full` on this kernel; the call counts beyond
what the documents imply.
