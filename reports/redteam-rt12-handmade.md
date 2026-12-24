# Red team rt12-handmade: streams written record by record

Target: `~/projects/card-year-run/redteam/bin/card-year`. Scratch and scripts: `~/projects/card-year-run/redteam/rt12-handmade/`.
Time: 07:37 to 08:13 CST.

## Result

No disagreement in any byte between pipeline and oracle, no panic, no hang, no death by a signal, no false invariant violation.
One finding, a variant of a known break (B-009, status "mitigated").

## Finding: a finished run (exit 0, digest) is refused by the same command afterwards

When an accepted CHECKPOINT stands before the first accepted TICK, `run` completes, exits 0 and prints a digest. While the image
of that CHECKPOINT is still one of the two savepoint files, the same `run` command then exits 65, `CARD-E-IMAGE-UNTAGGED`. B-009
and engine attack N12 describe the case after a kill. Here nothing was killed, and in stream B the newest image carries the tag.

    cd ~/projects/card-year-run/redteam/rt12-handmade && python3 repro_untagged.py     # each stream twice from an empty directory
    A = [CHECKPOINT 1, END_OF_STREAM]                          A=1 N=1, 2028-01-01..31, version 1, manifest of kind edited
        run --dir D    exit 0   digest ec5c28af5482bd47...
        run --dir D    exit 65  CARD-E-IMAGE-UNTAGGED          expected: exit 0 and the same digest
    B = [CHECKPOINT 1, TICK at START_NS, CHECKPOINT 2, END_OF_STREAM]
        run --dir D    exit 0   digest 548f73d70e3f4f7d...
        run --dir D    exit 65  CARD-E-IMAGE-UNTAGGED
    C = B with a CHECKPOINT 3 before the end: both exit 0 (the untagged image has been replaced)

`compare --epochs all` and `check` exit 0 on A and B; `run --fresh` gives the digest again.
Killed runs of such streams end the same way: `run --kill-seed` with 8 kills exited 1 on 5 of the 6 hand-written streams of
this kind that the program accepts (the sixth, stream A, reached its digest) and on 1 fuzz stream.
Weight: low. `engine-design.md` §5.4 ("An untagged image is refused") states the consequence, also "beside a newer one that carries
the tag". No generated stream has a CHECKPOINT before its first TICK. The README does not mention it; the message names `--fresh`.

## Observation, not counted as a break

On a stream that `run` fails (exit 1: records after END_OF_STREAM, two END_OF_STREAMs, a last CHECKPOINT or END_OF_STREAM that is
dead-lettered, a far-forward epoch), `run` still prints a digest and writes `digest.txt`, and `compare --epochs all` ("equal over
their whole length") and `check` ("violations 0") then exit 0 on that directory. The compared bytes are right by the rules. A reader who
looks only at `compare` or `check` does not learn that records were never read or never committed.
Script `more.py`, log `more.log`.

## How each stream was judged

`hm.py` builds the records and a manifest of kind `edited` (parameters, `statements_per_account`, `slot_count`, every `records_...`
line, `ingress_bytes` and `ingress_sha256` recomputed). It also holds a **third model** of the rules in Python. I wrote it from
`rules-design.md`, but I had read the source of the pipeline and of the oracle before, so it is separate code and not a blind reading.
It agrees with the known-answer CRC of §3.6 (the `AUTH_DECIDE` record), and it agrees with the files on the worked example of §10.2.

For each accepted stream:
- `run --check-invariants --keep-images all`, then `compare --epochs all`, `check`, `check-stream` (for crashes only), three `report`s;
- the same `run` again, and a fresh run in 1 to 5 other topologies (batch 1 to 4096, ring 1 to 4096, 1 to 3 stages): same digest;
- the third model against egress, dead letters and the table at **every** kept savepoint;
- from 07:55 on, the third model also against `export.bin`, the digest (recomputed) and every line of the three reports. The 48
  hand-written streams and the first 520 fuzz streams ran before that.

Harness check (`sane.py` and one more by hand): five planted rule changes in the third model were all noticed. A sixth plant had no effect
on the stream first chosen for it and was noticed on another.

## What was tried

| Attack | Count | Outcome |
|---|---|---|
| Hand-written streams, `cases.py` (list below), real syncs | 48 | 38 exit 0 and equal everywhere, but for the finding on 6; 7 exit 1 with named checks; 3 exit 65 |
| The accepted ones under `--kill-seed`, 8 kills each | 38 | reference digest on 33; the other 5 are the finding's streams |
| Largest sums and the settlement index's queue of 65,536 slots, `big.py`, real syncs | 12, of them 3 killed | all equal |
| Structured fuzz of hand-made records, `fuzz.py` | 2,609 streams, 460,829 records | all exit 0 and equal; the finding on 4 at the second `run` |
| Of these, with 8 kills each | 604 | 603 reach the reference digest, 1 is the finding |
| Refused or failing streams under 9 commands, `more.py` | 9 x 9 | every refusal (64, 65, 66) left all files unchanged and printed no digest |
| Partial last record (1, 106, 127 bytes; last byte missing) | 4 | exit 65 |
| Hostile streams labelled `well-formed` | 5 | 4 fail with a named check; the fifth, one TICK and one CHECKPOINT, is consistent and exits 0 |
| `mutate` on hand-made bases labelled `well-formed`, `mut.py`: 48 + 300 bases | 2,088 | 631 exit 0, 179 exit 64, 1,278 exit 65, no crash |
| `check-stream` on the same bases | 348 | exit 1 each, no crash |
| `compare --epochs` and `report --account` with ids 0, unknown, 2^64-1, 2^64, -1 | 12 | right answer or exit 64 |

**The 48 streams** cover every item of the dispatch:
- Clearings before the approval, twice, and with another account in every address field.
- Amounts 0, 1, -1, 99,999,999, 10^8, 2^31-1, 2^31, 2^32-1, 2^32, 2^32+1, 2^53+1, 2^63-1, -2^63, -2^32+5 on all five kinds, in both rules versions.
- Accounts opened late, never, twice, and in a window that closes 40 days.
- Legs reversed, missing, and split by a TICK or a CHECKPOINT.
- 20 requests in one window, numbers 16 and more beyond the log, `N` = 1, 20 and 65,535.
- Payments in the last nanosecond of a due day and the first of the next, a minimum missed by one cent, numbers 65,534 and 65,535, no statement.
- TICKs at 0, 1, 2^63, 2^64-1, backwards, repeated, a year ahead; a single TICK for two years, two TICKs for ten years.
- CHECKPOINT first, twice, repeated, lower, 0, 2^63, 2^64-1. Records after END_OF_STREAM. Streams that are empty or hold control records only.
- Kinds 0, 6, 7, 255, 256, 261, 512, 65,535; every status byte; every layout byte.
- One bit flipped, with a valid CRC, in each byte of seven record types except the CRC bytes; wrong CRCs and cleared CRC flags.
- Every slot id of a small plan under every kind.

**64-bit sums cannot overflow.** Amounts above 99,999,999 are rejected at intake (reason 11), so no hand-made stream reaches a wrap of
a money field. The largest reachable sums (65,535 clearings and 65,535 payments of 99,999,999 on one account) agree.

A sample of 200 fuzz streams (`stat.py 4000000 4000400 2`) held 814 approvals, 2,139 dead letters, 1,854 barriers, 1,891 statements, 247
past-due marks, 1,197 ignored TICKs and 51 reconciliation breaks.

**Guards against known breaks.** B-004, B-007 and B-008 were not passed: a far-forward epoch that stops later commits, a cleared flag on
a data record (a TICK or CHECKPOINT with the flag cleared is accepted by both programs, as B-007 says) and an END_OF_STREAM in the middle end in exit 1, a dead letter with reason 11, and exit 1.

## Limits of this attack

- Most fuzz runs and the `mutate` runs had `fsync` and `fdatasync` replaced by a no-op (`nosync.c`, `LD_PRELOAD`), because the disk was
  loaded. That changes speed, not content; kills there are SIGKILLs of processes, not power cuts.
- Not tried: hand-made streams of a year's size; more than 3 accounts; very large slot counts (memory); storage faults and outside `kill -9` on
  hand-made streams; `--kill-at` plans written by hand; a debug build, in which the index is compared with a full scan at every TICK.
- For moments a third process of mine ran beside two loops. I stopped my first two loops with `pkill -f 'fuzz.py 100000'` and not by process
  id. The pattern was my own seeds'; I did not check beforehand that no other agent's command matched it.
- Run directories are deleted; the scripts make them again.
