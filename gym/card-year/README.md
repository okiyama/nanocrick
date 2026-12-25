# The card year

A seeded, replayable run of synthetic US credit card accounts through the payment path, in one process, on the `nanocrick` engine: authorization requests are checked at the edge, routed by a network step and decided by the issuer; approvals are held, cleared and posted; every account gets a monthly statement. It exists to be attacked. The engine claims that its state survives `kill -9`, storage faults and a change of pipeline topology without losing or altering a byte, and here an error is a wrong balance.

It is not a payment product. There are no real banks, no real networks and no real data: a generator makes the accounts, merchants and purchases. Nothing in it is certified or conformant to a network's or a standard's requirements. The network step only checks routing; it never answers in the issuer's place (stand-in processing is designed for later and not built).

## Five minutes

You need Linux and a Rust toolchain. Run everything from the repository root. The first command also builds; Cargo's own lines are left out of the outputs below.

**1. Run it.** January 2028 for 1,000 accounts. This writes the input stream, runs it and prints a summary that ends in a digest.

```console
$ cargo run --release -p nc-gym-card --bin card-year -- run --dir target/card-year/demo
identity   a2da5c64d2e904dbdb296c92de9fc20db6baf87cac294cb31644be7e5d8a37fb
stream     81955 records, 32 epochs, 745 ticks
start      fresh
responses  NONE:0 APPROVED:20734 DECLINED_FUNDS:9336 …
…
digest     fd486ba3d5e1e12f6c7e3750eb740aa0ccbf00f7e0b1a9a6d5596273088d193c
```

**2. Run it again and kill it 25 times.** The seed decides where each process dies: inside a commit, inside a restore, during a settlement step or between records. Each death is a `SIGKILL`, and each restart draws its own pipeline topology. The command first makes an uninterrupted run to compare with, and fails if the digests differ.

```console
$ cargo run --release -p nc-gym-card --bin card-year -- run --kill-seed 7 --dir target/card-year/demo
--kill-at restore:0:9:-@1,2/b333/r4/v0+456,0,0x3748e7a14375dd52  # life 0: drew restore, restore_sidecar, survivor 0
--kill-at egress:2:416:98@3/b3/r16/v1+256,144,0x31af580956479177  # life 1: drew egress, survivor 1
…
--kill-at finish@1,1,1/b333/r2/v1+324,333,0x2f217bd4b83a6928  # life 25: finish
…
start      resumed from epoch 23 at record 59649
…
digest     fd486ba3d5e1e12f6c7e3750eb740aa0ccbf00f7e0b1a9a6d5596273088d193c
```

The digest is the same. The survivor is the savepoint epoch the next process resumes from. The `--kill-at` arguments, given together and in order, replay the schedule without the seed.

What a run survives is the death of its process: the same command given again resumes and ends in the same digest. That holds for `kill -9`, and also when the process ends itself or the system ends it. A file-size limit (`ulimit -f`) ends it with the signal SIGXFSZ, which is a kill like any other. Before it begins, a run asks for the threads and for the least memory it will need, and is refused with exit code 74 and the name `CARD-E-THREADS` or `CARD-E-MEMORY` when it cannot have them. Memory that runs out later still aborts the process. A command whose standard output cannot be written ends with 74 before it works; one started with standard output closed (`>&-`) cannot tell and prints nothing.

**3. Ask whether the result is right.** `check` evaluates the account invariants on the last committed state. `compare` holds the run against the independent oracle: every slot at every savepoint, and both output files.

```console
$ cargo run --release -p nc-gym-card --bin card-year -- check target/card-year/demo
…
barriers   32 clean, 0 not
violations 0
judged     the state at epoch 32, the last that epochs.tsv records; the contents of egress.bin and dlq.bin are for compare to judge
$ cargo run --release -p nc-gym-card --bin card-year -- compare target/card-year/demo --epochs all
epochs compared: 32   (1, 2, 3, …, 32)
egress and dead letters are equal over their whole length
```

**4. Look at one account.** Amounts are in cents.

```console
$ cargo run --release -p nc-gym-card --bin card-year -- report statements target/card-year/demo --account 7
statement account 7 cycle 0 closed 2028-01-17 due 2028-02-12 previous 0 purchases 20744 in 3 postings, new balance 20744
$ cargo run --release -p nc-gym-card --bin card-year -- report decisions target/card-year/demo --account 7
request account 7 number 0 APPROVED CLEARED requested 1483 held 0 posted 1483
…
request account 7 number 5 APPROVED OPEN requested 2370 held 2370 posted 0
…
```

**5. Run the whole year.** The same two commands with `--world year` run all 366 days of 2028 for the same accounts, with payments ([rules version 2](#rules-version-2-payments)), first uninterrupted and then under the 25 kills. Both end in the digest that [`RESULTS.md`](RESULTS.md) states for the year, beside the time that a run over an existing stream takes on the reference machine. These commands take longer and print nothing until they end: the first also generates the stream, and the second lets the oracle walk through the whole year before its first kill.

```sh
cargo run --release -p nc-gym-card --bin card-year -- run --world year --dir target/card-year/year
cargo run --release -p nc-gym-card --bin card-year -- run --world year --kill-seed 7 --dir target/card-year/year
```

The first command prints nothing until the year has ended, so silence does not mean that it hangs. It writes the stream before it runs it, and a stream that was killed halfway starts from nothing at the next call: a run that is killed again and again before its stream exists never gets further, while one killed after that resumes from its last savepoint.

`card-year` without arguments prints the full usage.

## What the digest is

One SHA-256 over a fixed first line and three byte strings, each preceded by its length: the egress file (the approved authorization records), the dead-letter file (malformed records) and the export of the final state table. Equal digests mean that two runs wrote the same bytes in all three. They do not mean that the bytes are right; the oracle and the invariants are there for that. Runs of different streams differ in their digests by design, because the state carries a tag of its stream.

## What is in the box

Paths are relative to `gym/card-year/`.

| Part | Where | What it does |
|---|---|---|
| Operators | `src/ops/` | `card.edge` rejects malformed records, `card.network` checks routing, `card.issuer` decides and records |
| Settlement | `src/settle/` | Once per virtual hour: confirms approvals, releases holds, posts clearings, closes cycles, cuts statements |
| Start checks | `src/run/` | Binds a run directory to its stream, locks it, and refuses a foreign or invalid savepoint |
| World generator | `src/world/` | Writes the stream from a seed; also makes hostile streams from a fixed list of mutations |
| Oracle | `oracle/` | A second implementation, written from the rules text alone; it depends on no nanocrick crate |
| Checker | `src/proof/check/` | Evaluates the invariants on committed savepoints |
| Harness | `src/proof/` | The commands, the kill schedule, the attack suites and the measurements |

## The attack suites

```sh
cargo run --release -p nc-gym-card --bin card-year -- attack all --scale fast
```

| Suite | What it checks |
|---|---|
| `kills` | that runs under seeded kill schedules end with the digest of an uninterrupted run, and resume from the predicted savepoint |
| `barriers` | the same for a kill at every storage call of selected commits, each with a second kill during the recovery |
| `sim` | that simulated crashes, torn writes, flipped bits and stalled sinks end in the right output or, with no valid savepoint left, in a refusal |
| `power` | the same for power cuts in a model that forgets unsynced writes |
| `matrix` | that stage partition, batch size, ring size and ownership checks do not change the output |
| `invariants` | that the account invariants hold at every savepoint |
| `oracle` | that ordinary and hostile streams give what the oracle predicts, at the savepoints compared |
| `determinism` | that one seed gives one stream, one output and one kill list |
| `engine` | what the bare engine does with swapped streams, lost images, altered outputs or two processes at once, and what `card-year run` does about it |
| `external` | that kills from outside, at moments that cannot be replayed, are survived (not in `all`) |
| `mutants` | that each listed defect, planted in a copy of the source, is caught by a test (not in `all`) |

The command prints one block per suite, beginning with a line such as `suite kills, scale fast: passed`, with the number of cases and how often each check was evaluated. All nine suites passed in the run made for this README.

`--scale release`, the default, adds seeds, commits, hostile streams and the full topology matrix. `--scale long` adds hundreds of kills over the January stream, more fault cases and more seeds; `external` and `mutants` are named separately. Neither larger scale was run for this README; the section *Attack runs* of [`RESULTS.md`](RESULTS.md) lists the recorded runs of the nine suites in `all` with their scale, revision and outcome. `external` and `mutants` have no row there. [`rerun.sh`](rerun.sh) makes the tables of that file again. The fast suites also run under `cargo test -p nc-gym-card -p nc-gym-card-oracle`.

## Where the evidence is

- [`BREAKS.md`](BREAKS.md): every break found, in the engine, the rules text, the oracle or the harness itself, with its status and, where there is one, the command that shows it.
- [`RESULTS.md`](RESULTS.md): the measurements, with the platform declared.
- [The design tree](../../docs/intent/gym/card-year/card-year-design.md): the rules, the engine side, the generator, and [the claims with the attack behind each](../../docs/intent/gym/card-year/proof/proof-design.md#13-claims).

## What was not attacked

The full list is in [proof design §13.2](../../docs/intent/gym/card-year/proof/proof-design.md#132-not-attacked-or-known-to-be-false). The gaps that matter most:

- **Damage to output already committed is not noticed at resume.** `run` alone exits 0; the digest and `compare` show the damage.
- **Real power loss.** Only a model of lost writes is attacked. The claim for real processes is "survives `kill -9`".
- **Errors from a sink while the process lives on**, such as a full disk or a failed sync.
- **Arbitrary input bytes.** The hostile streams come from a fixed list of mutations; there is no fuzzer.
- **Growth** in accounts and transactions until memory or time runs out.
- **Other machines.** The reference machine is one WSL2 machine; native Linux and other allocators are not covered.
- **Rules that do not exist yet:** stand-in, reversals, partial clearing, expiry, interest, fees, disputes, tokens.
- **The invariants alone miss many errors**, such as a wrong decline reason or an exceeded credit limit. Only the oracle finds those, and a misreading of the rules shared by both programs would pass.
- **The fault suites have holes of their own.** `BREAKS.md` B-041 to B-044 and B-069 to B-071 describe defects that `sim`, `power` and `barriers` let through, each with its status, and the design lists the limits that remain.

## Sources and house rules

Statement dates and contents follow Regulation Z (12 CFR Part 1026), which was read at the publisher. ISO 20022 supplies names of messages only. The EMVCo, W3C and Mastercard documents are listed for the areas they would govern, and are marked as not opened. Whatever no source settles, such as the credit decision, the hourly settlement step or how a clearing above its approval is treated, is a *house rule*: a value of this project's own, labelled as such. See [the house rules](../../docs/intent/gym/card-year/rules/rules-design.md#11-house-rules) and [the source registry](../../docs/intent/gym/card-year/card-year-design.md#8-source-registry).

## Rules version 2: payments

A stream is made for one version of the rules. Version 1 is everything above. Version 2 adds payments by the cardholder, a minimum payment on each statement and a past-due mark when it is missed. January runs at version 1; `--world payments`, a small world, and `--world year` run at version 2.

```console
$ cargo run --release -p nc-gym-card --bin card-year -- run --world payments --dir target/card-year/demo-payments
…
rules      2
stream     5216 records, 67 epochs, 397 ticks
…
payments   2986860 credited, 0 waiting
minimums   195690 due, 36 missed
…
digest     9d2750f6d6bf6d5bd4eb553ee6f964e3e76d6c4eca96d6ed379278951681f962
```

With `--kill-seed 7` added, the digest is the same. The suites `kills`, `matrix`, `invariants`, `oracle` and `determinism` include version 2 streams, and `oracle` adds worked payment cases on both sides of a due date and of a statement cut. `kills` runs the year under kills at `--scale long` only, and compares it with the oracle at its last savepoint only.

Not attacked: payment fields under `barriers`, `sim`, `power`, `engine` and `external`, which use version 1 streams. Returned, reversed or disputed payments do not exist. The size of the minimum and the end-of-day cut-off are house rules.
