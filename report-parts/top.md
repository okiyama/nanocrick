# The card year: report of the night of 23 to 24 December 2026

Start 21:26:52 CST, end ⟦END⟧ CST (Windows host clock). The work is on the branch `cc/card-year` of
`~/projects/nanocrick` (worktree `~/projects/nanocrick-card-year`, head `⟦HEAD⟧`), pushed to GitHub.
⟦MAIN⟧

## In short

**About a third of the year you described is built, and that third was attacked all night.** One process on
nanocrick takes a seeded stream of 1,000 synthetic US credit card accounts through all of 2028: accounts are
opened, purchases are authorized by an issuer decision, held, cleared and posted, a statement is cut every month,
and cardholders pay, with a minimum due and a past-due mark. An independent oracle, written from the rules text by
agents that never saw the pipeline, predicts every byte of its output, and the same digest comes out when the
process is killed a hundred times on the way.

**Not built:** stand-in processing, reversals and expiry, interest and fees, disputes, tokens and virtual card
numbers, wallets, terminals, checkout and acquirers. The network step only checks routing. Seven of the ten areas
of the landing order have not started.

**Found on the way: 71 breaks**, each in `gym/card-year/BREAKS.md` with its seed or command and its fix.
Twelve are in the engine. None of those is fixed, because I changed no engine file; the card year works around
ten of them, and a command or a test shows each. Forty-nine are in my own attack suites, nine in the card year,
one in the oracle.

- The worst engine finding: **a savepoint image whose header says epoch 0 is resumed at whatever record its header
  names, with no barrier check. The bare engine skipped a record and exited with success** (B-012).
- The most useful finding about my own work: **attack suites that could not fail.** Zero-context inspectors planted
  defects and found, among others, a kill suite that passed with every output record corrupted, a topology matrix
  that could have run one topology in every cell, storage-fault suites that passed with a restart that lost dead
  letters, and a mutants command whose verdict was decided by code its tests never called. Each was fixed, and two
  more zero-context agents then planted the defects again: 36 of 41 findings were closed, all ten blocking ones
  among them; the two that were not got a test in a last round, and three could only be judged by reading
  (section 4).

## 1. What works, and how each sentence was checked

Lines marked *(mine)* I ran myself; the others come from the agent that built or inspected the part, and say so.
The frozen head is `92e99d8` (04:31): every recorded attack run and every measurement is of it. The final head
`18e4c5e` adds the results file, one test that was switched on and one row of a design table; the gate ran there.

- **One command runs the card year and prints a digest; a second runs it under a seeded kill schedule and prints
  the same digest.** *(mine)* From the repository root:
  ```
  cargo run --release -p nc-gym-card --bin card-year -- run --world year --dir target/card-year/year
  cargo run --release -p nc-gym-card --bin card-year -- run --world year --kill-seed 7 --dir target/card-year/year
  ```
  ⟦YEARTIMES⟧ The five-minute path in `gym/card-year/README.md` does the same for January (digest
  `fd486ba3…193c`; the run itself takes a second), then `check`, `compare` and two reports; I followed it as
  written.
- **The year: 2028, 1,000 accounts, with payments.** 766,032 records, 367 savepoints, 8,785 settlement steps.
  252,812 authorization requests: 239,448 approved (94.7 %), 12,671 declined for lack of credit, 693 beyond the
  sixteen answers an account can log in one hour, which count as declined (a house rule). 12,000 statements;
  15.35 million dollars of payments credited; 1,679 minimum payments missed. *(mine: `report summary`)*
- **The independent oracle agrees.** *(mine)* January: every slot at each of the 32 savepoints and both output
  files over their whole length. The year: every slot at the savepoints of the twelve month ends and both output
  files over their whole length. 48 small cases at the edges of the payment rules, each computed by hand in the
  design, by the pipeline and by the oracle *(the suite's author; an inspector recomputed the hand table)*.
- **Kills.** *(mine)* ⟦KILLS⟧
- **Storage faults and power loss, on simulated storage.** *(mine for the counts; the plants by an inspector and a
  verifier)* ⟦FAULTS⟧
- **Real sync calls.** *(mine)* A test binary that takes the place of `fdatasync` and `fsync` records which file
  each call names: over two lives of a run the sequence is exactly the directory, then for each commit the egress
  file, the dead-letter file and the image, the directory again after each new image name, and both sinks at the
  end. With a file sink that never syncs, that test fails; the engine's own 164 tests still pass.
- **Invariants at every commit.** *(mine)* January 32 of 32 and the year 367 of 367 savepoints, 23 invariants; the
  output names the ones it could not evaluate at a given savepoint.
- **Topology.** *(mine)* ⟦MATRIX⟧
- **Rules version 1 kept every byte when payments landed.** *(mine)* The year as it was before the payments work,
  run by the new code, has the same manifest and the same digest (`1083f38d…9321`, 783,880 records).
- **The attack suites were attacked.** 52 planted defects in the source, each killed by the test that names it
  *(mine: `attack mutants` at the final head, 25 minutes, after the gate; its author had run it once at an older
  head)*. Twenty zero-context code inspections, each with plants of its own, after
  inspections of every design, every requirements file and every test file (89 reports in all), and at the end the
  two verifiers named above.
- **Tests.** ⟦TESTS⟧ Each of the 1,669 requirement lines is cited by a test.
- **A first look at growth** *(mine; a probe on a loaded machine, outside the repository)*: January with 10,000
  accounts and with 100,000 accounts (6.5 million records, a 1.66 GB state table) each ran once, held the
  invariants, equalled the oracle at the last savepoint and kept its digest under 12 seeded kills.
- **`main` has it, on this machine only.** ⟦MAIN2⟧

## 2. What does not work, was not built, or is weaker than it sounds

- **Seven of ten areas are not started** (landing order, `docs/intent/gym/card-year/card-year-design.md` §6):
  stand-in, the life of an approval (reversal, clearing in parts, expiry), interest and fees under Regulation Z,
  a rule added mid-year, disputes, tokens and virtual card numbers, the front of the path (wallet, terminal,
  checkout, acquirer). Area 3 is half done: the year runs for 1,000 accounts; growth was only probed.
- **Sources.** Regulation Z was read at the publisher and governs statement dates, the due date and what a
  payment does. ISO 20022 supplies message names only. The EMVCo, W3C and network documents are registered and
  unused, because their areas are not built. Three fetches failed with 403 and were not retried. Everything else
  is a house rule, labelled as ours in `rules-design.md` §11.
- **The year runs at an eighth of January's rate, and I know why.** 4,304 authorizations per second for the year
  against 33,405 for January, whole process with files. After any settlement step the engine rewrites and
  rehashes the whole table at the next savepoint (B-047), and the card year's table holds the approval slots of
  the whole period, so the pause for a savepoint grows with the period: 17.6 ms in January, 163 ms in the year,
  whose 367 savepoints are about its whole run of 59 seconds. A decision itself takes 0.2 µs. The numbers are in
  section 5.
- **Eight breaks are open:**
  - B-003 (engine): damage to output that was already committed is not noticed at resume. Only the digest and
    `compare` show it.
  - B-047 (engine): any tick handler makes the next commit rewrite and rehash the whole table. A cost, not a wrong
    result.
  - B-013: a program that swaps the stream or the images while `start` checks them gets past the checks.
  - B-021: `start` called without expected values accepts forged sink offsets (`card-year run` always gives them).
  - B-033: `attack kills` passes with a wrong prediction for a kill at the rename that installs a savepoint;
    `attack barriers` catches it.
  - B-018: the scan that forbids allocation in an operator misses a call with explicit type arguments.
  - B-019: the oracle's refusal of an oversized table names the wrong parameters.
  - B-037: the stream checker does not find every wrong count in a manifest.
- **Storage faults were never tried on a table with payments in it.** Section 4 lists the rest of what nobody
  attacked.

## 3. What broke (all of it is in `gym/card-year/BREAKS.md`)

71 entries: 48 fixed, 13 mitigated (the card year guards against it; the cause stays), 8 open, 2 seen once and
not reproduced.

### In the engine (not fixed; no engine file was changed tonight)

Each of the first nine is shown by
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
- **B-041 to B-044, B-069 to B-071** The storage-fault suites: their stream had no dead letter to lose; power was
  never cut in a run that was recovering; a suite with its list of cases cut short still passed; a fault counted
  as landed when the injector had merely decided on it; power was cut only in one-stage pipelines and only up to
  the first commit after a restart; a lost record, a flipped bit and a torn write were counted without looking at
  the files. All fixed, and all planted again by a verifier.
- **B-054** The topology matrix could pass having run one topology in every cell.
- **B-058** The verdict of `attack mutants` came from code that no test called: planted "a broken mutant counts as
  killed" passed 85 tests and made the command exit 0.
- **B-025, B-027, B-028** `--check-invariants` counted savepoints as checked that it had skipped; `check` silently
  used the older savepoint when the newer one was damaged; an image that names no barrier lost three invariants
  and still passed.
- **B-051, B-052** The measurement script could publish numbers of an engine built from older sources than the
  revision printed beside them.
- **B-067** Cases of `attack oracle` passed without having compared a table.
- In the card year itself: `start` aborted on an oversized image and panicked on a source that claims too many
  records (B-020, fixed); a run started without expected values passes with forged sink offsets (B-021, open).
