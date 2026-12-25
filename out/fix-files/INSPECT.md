MERGE

Inspected: `claude/fix-files` at `5e53c8f`, everything after `e6ccf89`. BLOCKING 0, NON-BLOCKING 3.

Evidence: `/home/claude/nc/scratch/fix-files-inspect/` (`h-*.log` head, `pl/*.log` plants, `jan.trace`). Trees: `wt/fix-files-inspect` (clean head), `wt/fix-files-inspect-plants` (`plants12.patch` plus five plants of mine, never committed).

## Findings

**N1 (shown, NON-BLOCKING). A false refusal after a killed `compare` inside a kill run.** `mkdir -p s/kill-1-3/killed/compare.tmp; card-year run --fixture short --kill-seed 1 --kills 3 --dir s`: exit 65, `CARD-E-FOREIGN-FILE ... no command of card-year makes this`. `compare` does make it. Nothing is lost; the message is wrong and the user has to remove it by hand. The directory was made by hand here, not by killing a `compare`.

**N2 (shown, NON-BLOCKING). `shorten.sh` with its default `PLAN` shows nothing.** The default life is killed with an empty `egress.bin`, and the second run rightly exits 0. The break entry gives the right `PLAN` (`source:5:780:-@3/b16/r4/v0+0,0,0x0000000000000001`); make it the default.

**N3 (by reading, NON-BLOCKING). One window stays open, and the design says so:** a sink cut between the comparison and the write of one push, under a run that dies before its next commit. Bytes changed without a change of length also stay unseen (B-013, B-074).

## The three things asked about

- **Comparison before every push.** January at default options makes 838 looks per sink, 1,676 in all (`strace -f -T -e trace=statx,lstat,newfstatat,write`), digest `fd486ba3...`, as known. One `lstat` of that file takes 3.3 us through Python under load, so about 5 ms for January. That is arithmetic, not a before-and-after timing. No year was run.
- **Refusal without a manifest.** `run` and `run --fresh` tried over nine leftovers each (`sp.a`, `sp.b`, `sp.a.tmp`, `egress.bin`, `dlq.bin`, `export.bin`, `digest.txt`, `images`, `compare.tmp`): all exit 65, `CARD-E-STREAM-LOST`, only `command.lock` added. `epochs.tsv` without an epoch passes, as PROOF-984 says. `--kill-seed` refuses too.
- **Sink cut short, then death.** `shorten.sh` with the plan above and `TO` = -10, -1, -128, -12800, +128, +5: the life exits 65, the file is not filled up, the next `run` exits 65 and prints no digest.

## Plants in history

`git grep -n NC_PLANT` at the head: no hit. `git diff 98ba17e a05ac84`: empty.

## Tests at the head

| Binary | Result |
|---|---|
| `run-start` | 105 passed, 1 failed (root), 1 ignored (a helper process) |
| `proof-core` | 188 passed, 1 failed (root) |
| `limits` | 18 passed |
| `proof-attacks` | 90 passed, exit 0, 1121 s |
| `proof-matrix` | 86 passed, 0 failed, 3424 s (this log records no exit code) |

The two failures are `a_sink_that_cannot_be_written...` and `a_run_that_cannot_copy_an_image...`; both pass under `setpriv --bounding-set -dac_override,-dac_read_search`.

`proof-attacks` and `proof-matrix` are the lane's own runs, still going when I began; I followed them to the end and did not start second ones. Their binaries were built at 06:09; no `.rs` file is newer except `tests/run-start.rs`, and `git diff 45f930f 5e53c8f` touches only that file and two specs files.

## Plants I ran

| Plant | Fails |
|---|---|
| 1, 2. No comparison at a sync, or not for `dlq` | `a_sink_of_another_length_ends_the_run_at_the_very_next_push_or_sync` |
| 12. None before a push | The same, and `a_sink_cut_below_the_last_image...` |
| 13 (mine). Compared after the push instead of before | The same two |
| 14 (mine). Only a shorter file is noticed at a push | The test of row 1 |
| 15 (mine). No comparison before a push of `dlq` | The test of row 1 |
| 16 (mine). No refusal without a manifest under `--fresh` | `no_stream_is_made_beside_anything_a_run_left`, `run_makes_the_stream_beside_evidence...` |
| 17 (mine). Only `sp.*` counts as a leftover | The same two |
| 3 to 11 | The tests that `FOR-INSPECTOR.md` names |

With no plant chosen, `directory::` passes 30 of 30.

## Inspection C

- C1 closed: ten bytes appended to `egress.bin`, and to `dlq.bin`, under a paused `run`: exit 65, next `run` 65 without a digest, `--fresh` gives the clean one. The variant killed after the damage: `no_image_counts_a_damaged_sink...` passes at the head.
- C2 closed: `holiday.jpg` in `kill-1-3/` and in `compare.tmp/` is refused with 65 and still there.
- N1, N3 closed by plants 4, 5, 6; N2 by plants 9 and 10.
- `run-start` lost no test silently: `a_sink_that_vanishes_during_the_run...` became `a_sink_that_vanishes_after_the_last_sync...`, since a sink gone earlier is now `CARD-E-CHANGED`.

## Not checked

A timing with and without the comparison; the year; a release build; power cuts; inspection A's findings beyond C's table; the other test binaries, for which I only read the lane's logs (no failure in them); a repeat of the merge with today's `origin/cc/card-year`, which the head already contains (`71529fc`).
