# The card year

A seeded, replayable run of synthetic US credit card accounts through the payment path, in one process, on the `nanocrick` engine: authorization requests are checked at the edge, routed by a network step and decided by the issuer; approvals are held, cleared and posted; every account gets a monthly statement. It exists to be attacked. The engine claims that its state survives `kill -9`, storage faults and a change of pipeline topology without losing or altering a byte, and here an error is a wrong balance. The claim about `kill -9` has held in every recorded run. The claim about storage has not: one break in the engine, B-072, can lose every savepoint when the power fails after a directory sync that failed and that no later one makes good. [Open breaks](#open-breaks) lists it with the others.

It is not a payment product. There are no real banks, no real networks and no real data: a generator makes the accounts, merchants and purchases. Nothing in it is certified or conformant to a network's or a standard's requirements. The network step only checks routing; it never answers in the issuer's place (stand-in processing is designed for later and not built).

## Five minutes

You need Linux and a Rust toolchain. Run everything from the repository root. The first command also builds; Cargo's own lines are left out of the outputs below.

**1. Run it.** January 2028 for 1,000 accounts. This writes the input stream, runs it and prints a summary that ends in a digest.

```console
$ cargo run --release -p nc-gym-card --bin card-year -- run --dir target/card-year/demo
identity   a2da5c64d2e904dbdb296c92de9fc20db6baf87cac294cb31644be7e5d8a37fb
stream     81955 records, 32 epochs, 745 ticks
start      fresh
responses  NONE:0 APPROVED:20734 DECLINED_FUNDS:9336 DECLINED_NOT_OPEN:0 DECLINED_NO_ROUTE:0 UNLOGGED:61
…
digest     fd486ba3d5e1e12f6c7e3750eb740aa0ccbf00f7e0b1a9a6d5596273088d193c
```

The 61 requests under `UNLOGGED` got no decision and count as declined. An account's log holds 16 decisions per hour, and the generator makes bursts of up to 20 requests so that some overflow it.

**2. Run it again and kill it 25 times.** The seed decides where each process dies: inside a commit, inside a restore, during a settlement step or between records. Each death is a `SIGKILL` that the process sends itself at the planned call, so that the schedule can be replayed; only the suite `external` kills from outside, at arbitrary moments. Each restart draws its own pipeline topology. The command first makes an uninterrupted run to compare with, and fails if the digests differ.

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

What a run survives is the death of its process, not a loss of power (B-072, B-095): the same command given again resumes and ends in the same digest. That holds for `kill -9`, and also when the process ends itself or the system ends it. A file-size limit (`ulimit -f`) ends it with the signal SIGXFSZ, which is a kill like any other. Before it begins, a run asks for the threads and for the least memory it will need, and is refused with exit code 74 and the name `CARD-E-THREADS` or `CARD-E-MEMORY` when it cannot have them. Memory that runs out later still aborts the process. A resumed run needs room on the disk for a third savepoint image, as large as `sp.a`, while it makes its first commit; without it the run ends with exit code 74 and `NC-E-IO`, and both savepoints stay as they were. A command whose standard output cannot be written ends with 74 before it works; one started with standard output closed (`>&-`) cannot tell and prints nothing.

**3. Ask whether the result is right.** `check` evaluates the account invariants on the last committed state. `compare` holds the run against the independent oracle: every slot at every savepoint, and both output files. `check` judges one savepoint, the last one that the run recorded, and its last line says which that is. It does not pass when that savepoint is damaged or missing, or when an output file is missing; only when the savepoint is gone together with every line that recorded it does it judge the one before and call it the last.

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

**5. Run the whole year.** The same two commands with `--world year` run all 366 days of 2028 for the same accounts, with payments ([rules version 2](#rules-version-2-payments)), first uninterrupted and then under the 25 kills. Both end in the digest that [`RESULTS.md`](RESULTS.md) states for the year, beside the time that a run over an existing stream took on the reference machine, at the revision named there. The digest shows that the two runs agree, not that the year is right: only `attack oracle --scale long` compares the year with the oracle at every savepoint, in memory, and no suite evaluates the account invariants over the year. These commands take longer and print nothing until they end: the first also generates the stream, and the second lets the oracle walk through the whole year before its first kill.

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
| Operators | `src/ops/` | `card.edge` rejects malformed records, `card.network` checks routing, `card.limit`, a stage of rules version 5 only, counts the requests of an account with a limit, `card.issuer` decides and records |
| Settlement | `src/settle/` | Once per virtual hour: confirms approvals, releases holds, posts clearings, credits payments, closes cycles, cuts statements, charges late fees, ends holds whose term is over |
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
| `power` | the same for power cuts in a model that forgets unsynced writes; a run it restarts always begins from whole files, so it does not meet B-072 |
| `errors` | that a storage or sink call that fails, with a full disk, an input/output error or a short write, ends the run with that error, and that the next run gives the right output. Three further cases cut the power after a restart from an image that never reached the disk: two require that a valid savepoint is left after every cut, and the third passes only while the engine loses its savepoints as B-072 describes |
| `matrix` | that stage partition, batch size, ring size and ownership checks do not change the output |
| `invariants` | that the account invariants hold at every savepoint |
| `oracle` | that ordinary and hostile streams give what the oracle predicts, at the savepoints compared |
| `determinism` | that one seed gives one stream, one output and one kill list |
| `engine` | what the bare engine does with swapped streams, lost images, altered outputs or two processes at once, and what `card-year run` does about it |
| `external` | that kills from outside, at moments that cannot be replayed, are survived (not in `all`) |
| `mutants` | that each listed defect, planted in a copy of the source, is caught by a test (not in `all`) |

The command prints one block per suite, beginning with a line such as `suite kills, scale fast: passed`, with the number of cases and how often each check was evaluated.

`--scale release`, the default, adds seeds, commits, hostile streams and the full topology matrix. `--scale long` adds hundreds of kills over the January stream, more fault cases and more seeds; `external` and `mutants` are named separately. The fast suites also run under `cargo test -p nc-gym-card -p nc-gym-card-oracle`.

**What was run.** The section *Attack runs* of [`RESULTS.md`](RESULTS.md) has one row for each recorded run, with its scale, revision and outcome. A row names no machine and says nothing about a later revision. All rows are passes, and they come from five revisions, each run on one machine:

| Revision | Machine | `fast` | `release` | `long` |
|---|---|---|---|---|
| `6420bf18a47e` | the laptop named for `e95ce4820f36` | none | `kills`, `matrix`, `invariants`, `oracle`, `determinism` | none |
| `78397d16a144` | the laptop named for `e95ce4820f36` | all but `mutants` | all but `mutants` | none |
| `2381b558f7d5` | the laptop named for `e95ce4820f36` | all but `mutants` | all but `mutants` | none |
| `e95ce4820f36` | laptop: 12th Gen Intel Core i7-1255U, 12 logical cores, 16049328 kB of memory, native Linux 7.0.0-56-generic, ext4, rustc 1.101.0 | all twelve suites | all twelve suites | `kills`, `oracle`, `external` |
| `92e99d80f76d` | the reference machine: 12th Gen Intel Core i5-12600K, 16 logical cores, WSL2, ext4, rustc 1.99.1 | all but `errors`, `external`, `mutants` | all but `errors`, `external`, `mutants` | `kills` |

At `long`, `barriers`, `sim`, `power`, `errors`, `matrix`, `invariants`, `determinism`, `engine` and `mutants` have no row; `external` and `mutants` run the same cases at every scale. No row is of the card year's pipeline or of the oracle as they are here: both have since learned rules version 5, and no row has a stream of it. Only the rows of `6420bf18a47e` have streams of rules version 4; the suites without a row there run none. The oracle of `6420bf18a47e` knows the versions 1 to 4, that of `78397d16a144` the versions 1 to 3, the one that the three older revisions share no version 3. The engine of `6420bf18a47e`, `78397d16a144` and `2381b558f7d5` is the one here; that of the two oldest overwrites a savepoint image in place at the first commit after a restart, where the engine here replaces the file (B-072). The list of `mutants` has grown from the 52 of its rows to 114; the 62 new ones were run by themselves, once, in two parts ([*Surviving mutants*](BREAKS.md#surviving-mutants)). A pass means that a suite found nothing beyond what it is written to find: `engine` and `errors` pass while the breaks they show are open. The measurements in that file are of `92e99d80f76d` on the reference machine only. [`rerun.sh`](rerun.sh) makes them again, on the machine it runs on; `attack … --record` adds a row.

## Where the evidence is

- [`BREAKS.md`](BREAKS.md): every break found, in the engine, the rules text, the oracle or the harness itself, with its status and, where there is one, the command that shows it.
- [`RESULTS.md`](RESULTS.md): the measurements, with the platform and revision declared, and the recorded attack runs.
- [The design tree](../../docs/intent/gym/card-year/card-year-design.md): the rules, the engine side, the generator, and [the claims with the attack behind each](../../docs/intent/gym/card-year/proof/proof-design.md#13-claims).

## Open breaks

These entries of [`BREAKS.md`](BREAKS.md) are open, or closed only in part. The entry says how to reproduce each.

**In the engine**

- **B-072: a loss of power can leave no valid savepoint after a directory sync that failed.** The sync that should bring a new savepoint's name to the disk fails and the run ends with an error; the next run trusts the savepoint it finds, and the power fails during that run's third commit or during any second one after it (the fifth, the seventh, and so on), for as long as the run lasts. If that run ends with its newest savepoint in the file whose name is missing, the run after it is exposed in the same way, with no new failure. Every record since the beginning then has to be replayed. The engine relies on a later directory sync to bring the name to the disk after all, and [state design §5.1](../../docs/intent/core/state/state-design.md) names the file systems of which it assumes that; where it holds, nothing is lost. After `kill -9` alone nothing is lost either. Shown on files in memory, not on a machine that lost its power.
- **B-003: altered bytes in committed output are not noticed at resume.** `run` alone exits 0; the digest and `compare` show the damage. Only a file that is too short is refused.
- **B-088: safe Rust can reach undefined behaviour through the state table.** By reading, nothing in this repository does what the examples do.
- **B-047: every commit after a settlement step rewrites the whole table.** A cost, not a wrong result.

The bare engine also accepts a swapped stream, two processes on one directory, lost savepoints and other inputs it should refuse (B-001, B-002, B-004, B-006 to B-010, B-012). `card-year run` guards against these in `src/run/`; the engine is unchanged, and a program that uses it without those checks is not protected.

**In the card year**

- **B-095**: after a `--fresh` whose directory sync failed, a loss of power can bring back an old savepoint. So it can when a `--fresh` was killed before that sync and the directory sync of the next start failed. The restart refuses, and another `--fresh` recovers.
- **B-013, B-074, B-093**: a run directory is safe only while no other program changes it. Most changes are found; an exchange during the start checks, bytes altered without a change of length, and a cut at one particular moment are not, and the digest printed with exit 0 can then be wrong.
- **B-021**: a program that calls `start` without the expected counts gets weaker checks than `card-year run`.
- **B-080, B-081, B-082**: a closed standard output is not reported, and a thread or memory refused after the first check still ends the process with a panic or an abort.
- **B-076**: `export --out` refuses the files of the run directories it knows of, but not in every case. It can still overwrite one where a mount, or a link of `/proc`, makes a path lead elsewhere than its text says, and one of a run directory that neither the exported directory's path nor the file's leads to.
- **B-099, B-100, B-102**: a kill run made by hand inside the `killed/` directory of another one, or the temporary file of an `export` killed there, stops the outer one from being repeated, with exit 65, until it is removed; and a kill run given a time limit it cannot read exits 64 only after it has written files.
- **B-103**: a FIFO in the place of a savepoint file or a kept image makes each of `export`, `check`, `report` and `compare` that reads the file wait for ever, and one in the place of an output file `compare`. `run` refuses such files, and every command that reads `epochs.tsv` refuses one of that name.
- **B-037**: a wrong count of one kind in a manifest, under a recomputed identity, passes `check-stream`.

**In the suites and the oracle**

- **B-033**: `kills` passes with a wrong prediction for a kill at the rename that installs a savepoint; `barriers` covers that call.
- **B-090**: `sim` can fail on a heavily loaded machine without a defect.
- **B-018, B-061, B-063**: the scan for allocations in an operator misses one form of call, which the count of allocations catches; a panic outside the cases of a suite ends the whole `attack` command; and no test in the engine's own crates notices a file sink that syncs nothing, but one of the card year does.
- **B-017, B-062**: on a machine whose clock steps back, a plain `cargo test` can run an older build, and the revision of a row can miss an edit.
- **B-019**: the oracle names the wrong parameters when it refuses a table for its size.

## What was not attacked

The full list is in [proof design §13.2](../../docs/intent/gym/card-year/proof/proof-design.md#132-not-attacked-or-known-to-be-false). The gaps that matter most:

- **Real power loss.** Only a model of lost writes is attacked, and in that model B-072, after a failed directory sync, and B-095 are losses. The claim for real processes is "survives `kill -9`".
- **Storage errors on real files.** `errors` makes calls fail on files in memory. The real file adapters meet only a file-size limit and `/dev/full`. Two errors in one run, and an input that cannot be read, are not attacked.
- **Arbitrary input bytes.** The hostile streams come from a fixed list of mutations; there is no fuzzer.
- **Growth** in accounts and transactions until memory or time runs out.
- **Other machines.** The suites ran on two, both with Intel processors: one under WSL2 and one under native Linux ([which suites where](#the-attack-suites)). Other processors, file systems other than ext4 and other allocators are not covered.
- **Rules that do not exist yet:** stand-in, reversals, partial clearing, interest, fees other than a late fee, disputes, tokens. The program follows the rules versions 1 to 5, version 5 in part; the sections on [payments](#rules-version-2-payments), [the late fee](#rules-version-3-the-late-fee) and [the expiry of a hold](#rules-version-4-the-expiry-of-a-hold) say what each of the versions 2 to 4 adds and which suites run it, and the next item says it of version 5.
- **Rules version 5, in part.** It adds a limit on the number of requests an account makes in a cycle. The generator, `check-stream`, `mutate`, the pipeline, the oracle, `run`, `compare`, `report decisions` and `report summary` follow it; [below](#rules-version-5-in-part) is how a stream is made. `check` and `run --check-invariants` judge its five invariants VL1 to VL5 beside the others, [as said below](#what-check-does-at-version-5). `report statements` prints a statement of version 5 as at version 4, and tests hold its lines against values worked out by hand. The fixtures `limits`, `hostile-limits` and one `hostile-limits-<kind>` for each of the seven new mutation kinds are streams of version 5. Of the attack suites `oracle` and `invariants` run them: the first two at every scale, the others from `release` on. `oracle` also runs 42 worked examples of a limit, at every scale; their results are stated on a page of the rules and required of both programs, and no invariant may be violated at any of their savepoints. Nothing compares the lives of a year that changes its rules, beyond the tests.
- **The invariants alone miss many errors**, such as a wrong decline reason or an exceeded credit limit. Only the oracle finds those, and a misreading of the rules shared by both programs would pass.
- **The fault suites have holes of their own.** `BREAKS.md` B-041 to B-044 and B-069 to B-071 describe defects that `sim`, `power` and `barriers` once let through. Those are fixed; the design lists the limits that remain, such as a second power cut during the recovery from a first.

## Sources and house rules

Statement dates follow Regulation Z (12 CFR Part 1026), which was read at the publisher. The contents of a statement are a part of what it asks for; [the rules](../../docs/intent/gym/card-year/rules/rules-design.md#64-day-boundary-cycle-close-and-statement) say what is missing. Two duties on payments are not kept either: a payment that a higher payment number has overtaken, which no ordinary stream contains, is never credited (the rules of version 3 credit it unless its number is more than five below the highest), and a credit balance is never refunded, however long it stands. [This decision](../../docs/intent/gym/card-year/decisions/regulation-z-gaps.md) lists these gaps and what is to be done about each. ISO 20022 supplies names of messages only. The EMVCo, W3C and Mastercard documents are listed for the areas they would govern. The first two are marked as not opened, the Mastercard rules as read in summary only. Whatever no source settles, such as the credit decision, the hourly settlement step or how a clearing above its approval is treated, is a *house rule*: a value of this project's own, labelled as such. See [the house rules](../../docs/intent/gym/card-year/rules/rules-design.md#11-house-rules) and [the source registry](../../docs/intent/gym/card-year/card-year-design.md#8-source-registry).

## Rules version 2: payments

A stream is made for one version of the rules. Version 1 is everything above but the year. Version 2 adds payments by the cardholder, a minimum payment on each statement and a past-due mark when it is missed. January runs at version 1; `--world payments`, a small world, and `--world year` run at version 2.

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

With `--kill-seed 7` added, the digest is the same. The suites `kills`, `errors`, `matrix`, `invariants`, `oracle` and `determinism` include version 2 streams, and `oracle` adds worked payment cases on both sides of a due date and of a statement cut. At `--scale long` only, `oracle` compares the year with the oracle at each of its 367 savepoints, in memory and for three seeds, and `kills` runs it under kills and compares the last savepoint.

Not attacked: payment fields under `barriers`, `sim`, `power`, `engine` and `external`, which use version 1 streams. Returned, reversed or disputed payments do not exist. The size of the minimum and the end-of-day cut-off are house rules.

## Rules version 3: the late fee

Version 3 is version 2 with a late fee, and it credits most payments that a higher payment number has overtaken. `--world fees` is a small world made for it: 48 accounts over a year from June 2028, many of which pay too little, too late or not at all.

```console
$ cargo run --release -p nc-gym-card --bin card-year -- run --world fees --dir target/card-year/demo-fees
…
rules      3
stream     7301 records, 366 epochs, 366 ticks
…
payments   6764016 credited, 0 waiting
minimums   1629058 due, 210 missed
fees       536832 charged, 5800 not on a statement
…
digest     07d6462a06c58519558a2e6290513d20b6efc29278e55dd01dcb08cc42aa9041
```

With `--kill-seed 7` added, the digest is the same. The line `fees` counts cents: all late fees charged, and those of them that no statement shows yet.

**When a fee is charged, and how much.** An account that has not paid the minimum payment of its last statement by the end of the due day is charged a late fee by the settlement step that closes that day. The fee is the first amount, or the repeat amount when one of the account's last six statements, the unpaid one included, already carries a late fee. It is never more than the minimum payment that was missed, and a missed minimum costs one fee, however long it stays unpaid. The fee is added to the balance, stands on the next statement and counts in its minimum payment: the greater of 2,500 cents and one percent of the balance plus the fee, but never more than the balance. A payment that comes after the due day does not take it back.

**The amounts.** The defaults are 3,000 cents for the first and 4,100 for the repeat; the world `fees` has 2,000 and 2,900. `--late-fee-first` and `--late-fee-repeat` set others, from 0 to 65,535 cents, and at versions 1 and 2 are refused with exit code 64. An amount of 0 charges nothing and does not count as an earlier fee. The defaults were chosen for the card year. They are not stated as the limits that the law sets today: [the rules](../../docs/intent/gym/card-year/rules/rules-design.md#13-sources) say what the sources establish.

`--rules-version 3` beside another world, or beside none for January, runs that world under version 3:

```console
$ cargo run --release -p nc-gym-card --bin card-year -- run --rules-version 3 --dir target/card-year/jan-3
…
rules      3
…
payments   7263060 credited, 0 waiting
minimums   2233282 due, 21 missed
fees       44964 charged, 44964 not on a statement
…
digest     110d6ff54f686d66921d06c84b6638b2b74c3ad98d8e7d02a921985d74adf46d
```

**On a statement.** Amounts are in cents.

```console
$ cargo run --release -p nc-gym-card --bin card-year -- report statements target/card-year/demo-fees --account 0
…
statement account 0 cycle 4 closed 2028-10-06 due 2028-11-01 previous 24940 purchases 16981 in 3 postings, new balance 41421, payments 2500, minimum due 2500, late fee 2000, fees this year 2000, late fee up to 2900 PAST_DUE
…
statement account 0 cycle 7 closed 2029-01-06 due 2029-02-01 previous 54532 purchases 43772 in 2 postings, new balance 95804, payments 2500, minimum due 2500, late fee 0, fees this year 0, late fee up to 2900
statement account 0 cycle 8 closed 2029-02-06 due 2029-03-01 previous 95804 purchases 1292 in 1 postings, new balance 97096, payments 2500, minimum due 3470, late fee 2500, fees this year 2500, late fee up to 2900 PAST_DUE
…
```

`late fee` is the fee charged in the cycle of the statement. `fees this year` adds up the late fees on the account's statements that close in the same calendar year, up to this one. `late fee up to` is the most that a late payment can cost in this run, the greater of the two amounts. It stands on every statement, also on one that asks for no payment, and does not say what this account would be charged. `PAST_DUE` marks a statement whose predecessor's minimum payment was missed. The second fee here was charged at the repeat amount, 2,900 cents, and cut to the 2,500 that were missed.

This is not a complete statement under Regulation Z. It lacks the names of the sellers, the single payments with their dates, an address for billing errors, the heading and the list that belong to the fees, and the repayment warnings.

**Payments that arrive out of turn.** Payments are numbered by account. Version 2 never credits a payment that arrives after one with a higher number. Version 3 credits it when its number is at most five below the highest that arrived, and only once. One further behind is lost without a dead letter, as in version 2, and can leave a minimum payment missed and a fee charged. No ordinary stream holds such payments; the fixture `hostile-fees` does:

```console
$ cargo run --release -p nc-gym-card --bin card-year -- generate --fixture hostile-fees --dir target/card-year/hf
directory  target/card-year/hf
identity   d37547d8853cd5f2fc6ac7dfaea76486d42efc4ba41b3178d04913a6b81c4718
stream     7346 records, 940288 bytes
$ cargo run --release -p nc-gym-card --bin card-year -- run --dir target/card-year/hf
…
rules      3
stream     7346 records, 364 epochs, 366 ticks
…
payments   4306350961 credited, 0 waiting
minimums   1590030 due, 218 missed
fees       561576 charged, 5800 not on a statement
…
digest     8128fbe914ae6bd341bd154fd528cf54f42fd32d5677cee33f24b65e64d2d2a5
$ cargo run --release -p nc-gym-card --bin card-year -- compare target/card-year/hf --epochs all
epochs compared: 364   (1, 2, 3, …, 366)
egress and dead letters are equal over their whole length
```

`check` evaluates two more invariants at version 3: the late fee of every statement, and that of the open cycle, each worked out again from the statements before it. `compare` holds the run against the oracle as at the other versions.

**What is attacked.** `oracle` and `invariants` run streams of version 3 at every scale; `oracle` adds worked fee cases and worked cases of overtaken payments, whose results are stated in the design and required of both programs. `kills` runs one worked case that is charged three late fees, with kills aimed at the first two. `matrix` and `determinism` run `fees` from the scale `release` on. `barriers`, `sim`, `power`, `errors`, `engine` and `external` run no stream of version 3, and no suite runs `--world year` at that version.

**What is left out.** There is no interest, no waiver or refund of a fee, no days of courtesy after the due day and no fee of another kind. The total `fees this year` and the text of a line are compared with stated values only in the worked cases, since no savepoint holds them.

## Rules version 4: the expiry of a hold

Version 4 is version 3 in which a hold ends. Below it, an approval that no clearing ever follows holds its amount, and keeps it from being spent, for the rest of the run. `--world expiry` is a small world made for it: 24 accounts over the 71 days from 1 January to 10 March 2028, a term of 3 days, and one approved purchase in five that is never cleared.

```console
$ cargo run --release -p nc-gym-card --bin card-year -- run --world expiry --dir target/card-year/demo-expiry
…
rules      4
stream     6924 records, 71 epochs, 421 ticks
…
states     PENDING:0 OPEN:28 CLEARED:842 DECLINED:1711 EXPIRED:174
flags      NO_APPROVAL:0 OVER_CLEARED:0 AFTER_END:0
…
digest     1ee4b27c60f50b1c0811bed04e5e153e68eca1b9886ed23a32be16599219aa6f
$ cargo run --release -p nc-gym-card --bin card-year -- report decisions target/card-year/demo-expiry --account 0
…
request account 0 number 1 APPROVED EXPIRED requested 4664 held 0 posted 0
…
```

With `--kill-seed 7` added, the digest is the same. `EXPIRED` counts the approvals that have expired, and `AFTER_END` those of them whose clearing came later and was posted.

**When a hold ends.** The term of a hold runs from the settlement step that confirmed the approval. The hold ends at the first step that stands at or after the end of the term and closes a day, so up to a day late. That step releases the amount and marks the approval as expired; the next decision can use the credit. A clearing that the same step posts comes first, so that hold does not expire.

**A clearing after the expiry** is posted in full, also above the credit limit, and flagged `AFTER_END`. The approval stays `EXPIRED`. The generator makes no such clearing: it refuses a term shorter than the longest time a clearing can take. The mutated fixtures hold some:

```console
$ cargo run --release -p nc-gym-card --bin card-year -- generate --fixture hostile-expiry-clearing_after_expiry --dir target/card-year/late
directory  target/card-year/late
identity   bd96e0edd69fd4b0275a8e2f2181425e3a634116d9ec3c49ee22bf62a881fa83
stream     6924 records, 886272 bytes
$ cargo run --release -p nc-gym-card --bin card-year -- run --dir target/card-year/late
…
states     PENDING:0 OPEN:28 CLEARED:839 DECLINED:1711 EXPIRED:177
flags      NO_APPROVAL:0 OVER_CLEARED:0 AFTER_END:3
…
digest     4f4c0a5d87d378e924f5cdc5b5b8d775b4f9375eb6184a0c595feb5657adc8a4
$ cargo run --release -p nc-gym-card --bin card-year -- report decisions target/card-year/late --account 1
…
request account 1 number 143 APPROVED EXPIRED requested 591 held 0 posted 591 AFTER_END
…
```

**The settings.** `--rules-version 4` beside another world, or beside none for January, runs that world under version 4. `--hold-days` sets the term, from 1 to 3,660 days and 7 by default. `--uncleared-permille` sets the share of approved purchases that are never cleared, 10 in 1,000 by default. Below version 4 both are refused with exit code 64. The term is one for every approval and merchant, and a house rule: [the rules](../../docs/intent/gym/card-year/rules/approval-life-design.md#8-house-rules-and-sources) say what is reported of a card network's own terms, and how this differs.

`check` and `run --check-invariants` evaluate five more invariants at version 4, V26 to V30. `compare` holds the run against the oracle as at the other versions.

**What is attacked.** `oracle` and `invariants` run `expiry` and `hostile-expiry` at every scale, and the fixture above from `release` on. `oracle` also runs 33 worked examples of an approval that expires, is cleared around the end of its term, or does neither; their results are stated on [a page of the rules](../../docs/intent/gym/card-year/rules/approval-life-examples.md) and required of both programs. `kills` runs one of these examples, which has two expiries, with kills on both sides of each, and from `release` on `expiry` under three seeds. `matrix` and `determinism` run `expiry` from `release` on. `barriers`, `sim`, `power`, `errors`, `engine` and `external` run no stream of version 4, and no suite runs `--world year` at that version. [`RESULTS.md`](RESULTS.md#runs-of-rules-version-4) records runs of it by hand, held against the oracle at every savepoint, and what the daily look at every approval costs over the year.

**What is left out.** No message extends a hold, reverses an approval or clears it in parts. The invariants alone miss several kinds of wrong expiry, which only the oracle finds; [proof design §13.2](../../docs/intent/gym/card-year/proof/proof-design.md#132-not-attacked-or-known-to-be-false) lists them.

## Rules version 5, in part

Version 5 is version 4 with a limit on the number of requests an account makes in a cycle. `--world limits` is a small world made for it; `--rules-version 5` makes any other world at this version. What follows it and what does not yet is said [above](#what-was-not-attacked).

```console
$ cargo run --release -p nc-gym-card --bin card-year -- run --world limits --dir target/card-year/demo-limits
…
rules      5
stream     11034 records, 367 epochs, 367 ticks
…
responses  NONE:0 APPROVED:2926 DECLINED_FUNDS:261 DECLINED_NOT_OPEN:0 DECLINED_NO_ROUTE:0 DECLINED_LIMIT:411 UNLOGGED:0
states     PENDING:0 OPEN:9 CLEARED:2770 DECLINED:672 EXPIRED:147
…
digest     a06ff7accc787fac5dc5588ce4ff7da3c2bd6a3d74e33bcce27133aecae73142
```

Version 5 can come into force in the middle of a year. Up to a savepoint that stands before the first record that sets a limit, a process may apply version 4 to the stream; the next one applies version 5, whose fourth operator keeps its state in bytes that no earlier rule uses. The digest is that of the run above.

```console
$ cargo run --release -p nc-gym-card --bin card-year -- generate --world limits --dir target/card-year/demo-change
…
$ cargo run --release -p nc-gym-card --bin card-year -- run --dir target/card-year/demo-change --apply-rules 4 --stop-at-epoch 200
…
rules      5
start      fresh
stopped    at epoch 200, rules 4 applied
$ cargo run --release -p nc-gym-card --bin card-year -- run --dir target/card-year/demo-change
…
rules      5
stream     11034 records, 367 epochs, 367 ticks
start      resumed from epoch 200 at record 6032
…
digest     a06ff7accc787fac5dc5588ce4ff7da3c2bd6a3d74e33bcce27133aecae73142
```

### What `check` does at version 5

`check` evaluates five more invariants, VL1 to VL5: the limit and the count of every account, whether they can stand beside each other and beside the decisions that the limit refused, and whether they are what the accepted records before the savepoint give. VL4 compares two savepoints, so it needs an earlier one. They say nothing about which reason a declined request carries, beyond asking a limit of an account with a refusal by the limit; `compare` holds every decision against the oracle.

A savepoint is judged by the rules of the process that committed it. Given between the two `run` commands above, `check` judges epoch 200 of `demo-change` as a savepoint of version 4, for which the bytes of a limit are reserved and must be 0. The output names none of the five:

```console
$ cargo run --release -p nc-gym-card --bin card-year -- check target/card-year/demo-change
epoch      200
evaluated  V1, V2, V3, V4, V5, V6, V7, V8, V9, V10, V11, V12, V13, V14, V15, V16, V17, V18, V19, V20, V21, V22, V23, V24, V25, V26, V27, V28, V29, V30, INV-029, recon_breaks, ticks_ignored, approval_flags
barriers   367 clean, 0 not
violations 0
…
```

`epochs.tsv` in the run directory says which process committed a savepoint. If that file is missing or does not say it, `check --epoch` takes the version of the manifest and prints a line `version` that says so. An image file given with `--manifest` comes without that record and is judged by the version of that manifest.
