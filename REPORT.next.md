# The card year: report of the night of 23 to 24 December 2026

Start 21:26:52 CST, end TODO(end) CST (Windows host clock). The work is on the branch `cc/card-year` of
`~/projects/nanocrick` (worktree `~/projects/nanocrick-card-year`, head TODO(head)), pushed to GitHub.
TODO(main sentence).

## In short

**About a third of the year you described is built, and that third was attacked all night.** One process on
nanocrick takes a seeded stream of 1,000 synthetic US credit card accounts through all of 2028: accounts are
opened, purchases are authorized by an issuer decision, held, cleared and posted, a statement is cut every month,
and cardholders pay, with a minimum due and a past-due mark. An independent oracle, written from the rules text by
agents that never saw the pipeline, predicts every byte of it, and the same digest comes out when the process is
killed a hundred times on the way.

**Not built:** stand-in processing, reversals and expiry, interest and fees, disputes, tokens and virtual card
numbers, wallets, terminals, checkout and acquirers. The network step only checks routing. Seven of the ten areas
of the landing order have not started.

**Found on the way: TODO(n) breaks**, each in `gym/card-year/BREAKS.md` with its seed or command and its fix.
Twelve are in the engine: none is fixed, because I changed no engine file; the card year works around ten of them
and one command shows each. Forty-nine are in my own attack suites, nine in the card year, one in the oracle.
The worst engine finding: **an image whose header says epoch 0 is resumed at whatever record its header names,
with no barrier check; the bare engine skipped a record and exited with success** (B-012).
The most useful finding about my own work: **attack suites that could not fail.** Zero-context inspectors planted
defects and found, among others, a kill suite that passed with every output record corrupted, a topology matrix
that could have run one topology sixty times, storage-fault suites that passed with a restart that lost dead
letters, and a mutants command whose pass or fail was decided by code its tests never called. All but the ones
listed in section 2 are closed, and each has a test that fails when the plant is put back.

## 1. What works, and how each sentence was checked

Every line names what was run. Lines marked *(mine)* I ran myself; the others come from the agent that built or
inspected the part, and I say so. Final head for all of it: TODO(head).

- **One command runs the card year and prints a digest; a second runs it under a seeded kill schedule and prints
  the same digest.** *(mine)* From the repository root:
  ```
  cargo run --release -p nc-gym-card --bin card-year -- run --world year --dir target/card-year/year
  cargo run --release -p nc-gym-card --bin card-year -- run --world year --kill-seed 7 --dir target/card-year/year
  ```
  TODO(year: both digests and times at the final head). The five-minute path in `gym/card-year/README.md` does the
  same for January (digest `fd486ba3…193c`, about 15 seconds), then `check`, `compare` and two reports.
- **The year: 2028, 1,000 accounts, with payments.** 766,032 records, 367 savepoints, 8,785 settlement steps;
  252,812 authorization requests, 239,448 approved (94.7 %), 12,671 declined for lack of credit; 12,000
  statements; 15.35 million dollars of payments credited; 1,679 minimum payments missed. *(mine: `report summary`)*
- **The independent oracle agrees.** *(mine)* January: every slot at each of the 32 savepoints and both output
  files over their whole length. The year: every slot at the savepoints of the twelve month ends (epochs 32, 61, 92, 122, 153, 183, 214,
  245, 275, 306, 336 and 367) and both output files over their whole length. 48 small cases at the edges of the payment rules, each
  computed by hand in the design, by the pipeline and by the oracle *(the suite's author; an inspector recomputed
  the hand table)*.
- **Kills.** *(mine)* The year under one seeded schedule of 100 `SIGKILL`s: 100 landed (42 in a commit, 18 in a
  restore, 16 at the source, 12 at the egress sink, 12 in a settlement step), the predicted savepoint survived 100
  times, the digest equals the uninterrupted run's and the killed run equals the oracle. The year killed 4 times
  from outside at moments nobody chose: same digest, invariants hold, equals the oracle.
  TODO(attack table: kills fast/release counts; barriers counts).
- **Storage faults and power loss, on simulated storage.** TODO(sim/power counts after the follow-up; say what
  the suites now cut).
- **Real sync calls.** *(mine)* A test binary that takes the place of `fdatasync` and `fsync` records which file
  each call names: over two lives of a run the sequence is exactly the directory, then for each commit the egress
  file, the dead-letter file and the image, the directory again after each new image name, and both sinks at the
  end. With a file sink that never syncs, that test fails; the engine's own 164 tests still pass.
- **Invariants at every commit.** *(mine)* January 32 of 32, the year 367 of 367, 23 invariants; the output names
  the ones it could not evaluate at a given savepoint.
- **Topology.** TODO(matrix counts). Every cell now also proves which topology it ran with.
- **Rules version 1 kept every byte when payments landed.** *(mine)* The year as it was before the payments work,
  run by the new code, has the same manifest and the same digest (`1083f38d…9321`, 783,880 records).
- **The attack suites were attacked.** 52 planted defects, 52 killed in one run *(the list's author; I did not
  repeat the run)*. Every suite was read by a zero-context inspector who planted defects of their own; ten such
  code inspections ran tonight, after earlier ones of every design, every requirements file and every test file.
- **Tests.** TODO(count) pass from a forced rebuild, 0 fail *(mine)*; each of the TODO(lines) requirement lines
  is cited by a test.
- **A first look at growth** *(mine; a probe on a loaded machine, not a measurement)*: January with 10,000
  accounts and with 100,000 accounts (6.5 million records, a 1.66 GB state table) each ran once, held the
  invariants, equalled the oracle at the last savepoint, and kept its digest under 12 seeded kills.

## 2. What does not work, was not built, or is weaker than it sounds

- **Seven of ten areas are not started** (landing order, `docs/intent/gym/card-year/card-year-design.md` §6):
  stand-in, the life of an approval (reversal, clearing in parts, expiry), interest and fees under Regulation Z,
  a rule added mid-year, disputes, tokens and virtual card numbers, the front of the path (wallet, terminal,
  checkout, acquirer). Area 3 is half done: the year runs for 1,000 accounts; growth was only probed.
- **Sources.** Regulation Z was read at the publisher and governs statement dates, the due date and what a
  payment does. ISO 20022 supplies message names only. The EMVCo, W3C and network documents are registered and
  unused, because their areas are not built. Three fetches failed with 403 and were not retried. Everything else
  is a house rule, labelled as ours in `rules-design.md` §11.
- **Performance is modest and I know why.** TODO(RESULTS one-liner). The engine rewrites and rehashes the whole
  state table at every commit that follows a tick handler (B-047, open): TODO(share).
- **Open breaks:** TODO(list of open entries with one clause each).
- **Storage faults were never tried on a table with payments in it**, and section 4 lists the rest of what
  nobody attacked.
- **`main`:** TODO.

## 3. What broke (all of it is in `gym/card-year/BREAKS.md`)

### In the engine (not fixed; no engine file was changed tonight)

Each of the first nine can be shown with
`cargo run --release -p nc-gym-card --bin card-year -- attack engine --case <case>`.

| Break | Case | What the card year does about it |
|---|---|---|
| B-012 An image with epoch 0 resumes at any record without a barrier check: a record is skipped, exit 0 | `n13-moved` | refuses such an image |
| B-001 Two processes on one savepoint base corrupt both outputs, and both can exit 0 | `n11-overlap-raw` | a lock on the run directory |
| B-002 A run resumed on a different stream is accepted | `n1` | binds stream and images to a manifest |
| B-003 Damage to committed output is not noticed at resume | `n2-flip-egress` | **open**: only the digest and the oracle show it |
| B-004 One CHECKPOINT with a far-forward epoch stops every later commit, exit 0 | `n3-middle-resealed` | checks the last committed epoch |
| B-006 With both images gone a run starts over and empties committed output, exit 0 | `n4-whole` | harmless for a bound stream |
| B-007 A record whose CRC flag is cleared is accepted with any content | `n9-amount` | generated records all carry a CRC |
| B-008 An END_OF_STREAM in the middle ends the run with exit 0 | `n10` | checks where the run stopped |
| B-009 An image committed before the first TICK carries nothing that ties it to its stream | `n12` | refuses an untagged image |
| B-010 After a power cut a sink's directory entry can be lost while the image survives | suite `power` | creates and syncs both sinks first |
| B-047 Any tick handler makes the next commit rewrite the whole table; no engine test pins the rule | a spike, in the entry | **open**: a cost, not a wrong result |
| B-063 A file sink whose `sync` does nothing passes every engine test | `tests/sync-calls.rs` | a test of its own that watches the system calls |

### In my own attack suites (49), the card year (9) and the oracle (1)

The pattern that matters: a suite that passes is worth nothing until someone has shown that it can fail.

- **B-032** The kill suite passed with every egress record corrupted. **B-026** The first commit after a restart
  was not compared with the image the run resumed from.
- **B-041 to B-044** The storage-fault suites could not see a lost dead letter (their stream had none), never cut
  the power in a run that was recovering from a cut, passed with their list of cases cut short, and counted a
  fault as landed when the injector had merely decided on it.
- **B-054** The topology matrix could pass having run one topology in every cell.
- **B-058** The pass or fail of `attack mutants` was decided by code that no test called: planted "a broken mutant
  counts as killed" passed 85 tests and made the command exit 0.
- **B-025, B-027, B-028** `--check-invariants` counted savepoints as checked that it had skipped; `check` silently
  used the older savepoint when the newer one was damaged; an image that names no barrier lost three invariants
  and still passed.
- **B-051, B-052** The measurement script could publish numbers of an engine built from older sources than the
  revision printed beside them.
- **B-067** Cases of `attack oracle` passed without having compared a table.
- In the card year itself: `start` aborted on an oversized image and panicked on a source that claims too many
  records (B-020, fixed); a run started without expected values passes with forged sink offsets (B-021, open).
- TODO(B-069 to B-071 after the follow-up).

Counts: TODO(fixed/mitigated/open/not reproduced).

TODO(SECTION 4 from report-parts/never-attacked.md)

## 5. Numbers

TODO(from RESULTS.md: platform line; January; the year; where the time goes; cost of 1,000 transactions beside the
$2 yardstick, with my price assumption labelled; the probe table; the clock).

## 6. Decisions I made for you

All TODO(n) are in `~/projects/card-year-run/DECISIONS.md`, grouped, each with what was turned down and where it
is recorded. TODO(n) of them settled a requirement line that could be read two ways; those are marked
`[reading]` there and also stand in the Decisions tables of the design documents. In every such case I took the
reading that is cheaper to take back. The 25 you are most likely to want to reverse:

TODO(shortlist)

TODO(SECTION 7 from report-parts/for-you.md)

TODO(SECTION 8 from report-parts/where.md)
