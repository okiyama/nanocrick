---
node: card-year
---

# Decision: A Rule Added Mid-Year

**Status: draft for decision. Nothing described here is built, and no rules version contains it.**

## 1. Context

An issuer adds rules to accounts that are already in use. nanocrick claims that this needs no migration. State belongs to entities and not to operators, so a savepoint written by one chain of operators can be resumed by a chain with one more, which finds its state in slot bytes nobody has used (`docs/intent/core/state/state-design.md` §10, *Claiming slack*). Area 7 of the landing order puts this claim under the card year. In `../proof/proof-design.md` §13.2 it stands as R4, not attacked.

In the parent's table of hops (`../card-year-design.md` §5) one row grows: *Issuer: decision* gets one more test. No hop turns from absent to built. The area is about how a year is run as much as about what it computes.

**What the engine does already.** Restore compares the slot count and the profile, nothing else. It does not know which operators wrote an image and does not look at the bytes a new one claims. A run can be told to stop at the commit of a given barrier. Two programs have changed their rules over a savepoint:

| Program | Change of chain | What it compares | Why that is not enough here |
|---|---|---|---|
| `gym/fraud-velocity` | A fourth operator counts records in slack bytes and passes them all on | The old bytes with a run of the old chain; the new bytes with a new-chain run over the rest of the stream, begun on an empty table | The counter decides nothing. Here the rule declines requests, which changes holds, clearings and balances, and a year's second half cannot be run on an empty table |
| `zoo/ants` | One pipeline ends at a barrier, and a second, whose tick handler has more rules, restores it | The epochs up to the change with a run of the old rules | Nothing predicts the epochs after the change |

**Words.** `E` is the barrier at which the chain changes. The *old chain* is `card.edge`, `card.network`, `card.issuer`. The *new chain* has a fourth operator, called `card.limit` here, between the network and the issuer; `../engine/engine-design.md` §3.3 fixes that place, because only the first operator may reject and only the last may emit. A *switched run* uses the old chain up to `E` and the new chain after it. A *throughout run* uses the new chain from the first record. `V` is the rules version this area becomes, and `V − 1` the one before it. Leg, window, settlement step, approval and hold are the rules leaf's words (`../rules/rules-design.md` §1.1), and so is barrier (§7 there).

**What is at stake.** The comparison named in the landing order can easily be made to pass while it shows nothing. Which rule is added, and how it comes into force, decide whether it can fail.

## 2. Criteria

In this order, which is the project's: resilience before performance before breadth. Performance decides nothing here; every option adds one operator call per leg.

- **C1, resilience.** The result may not depend on where the chain changed or where the process died. The new state must matter after a restart: a rule whose bytes are zero or out of date at every barrier tests nothing.
- **C2, earlier versions keep every byte.** A run of version `V − 1` or older has the manifest, tag, images and sinks it has today.
- **C3, one outcome for every stream.** The rules leaf gives each stream one result under one version. An oracle that knows only parameters and records must be able to predict it.
- **C4, an attack that can fail** lands with the area.
- **C5, thinnest complete slice.**
- **C6, reach.** At intake a record reads and writes one slot, and an operator reads only bytes it owns. Whatever joins slots, or needs the issuer's decision, is settlement's.
- **C7, bounded state.** No new slot kind; the slot count stays that of the run parameters.
- **C8, a rule an issuer would recognise.** Moderate. No document on disk prescribes such a rule, so whichever is taken is a house rule and is labelled as one.

**The room there is.** `../rules/rules-design.md` §12 holds bytes `40..48` of AUTH and APPROVAL for this area. An operator's mask holds for every slot, so a mask of `40..48` also covers LEDGER `40..48`, which is held for interest and which settlement would write. The engine permits that. The rules must say that `card.limit` writes on AUTH only, and a test must hold it, because ownership verification cannot see a write to the wrong kind of slot.

## 3. The Questions

### Q1. Which rule, and what ends its count?

`card.limit` sees an `AUTH_DECIDE` leg before the issuer has decided, and cannot read the issuer's bytes. It can therefore count requests and not approvals, and must recognise a repeated leg by itself.

**A. Requests per statement cycle.** An account may have a limit on the number of authorization requests it can make in one cycle. A request beyond it is declined, whatever its amount. The count starts again when the cycle closes.

- *Bytes.* AUTH `40..48`: the limit, the count, and one more than the highest request number counted, two bytes each; two bytes stay reserved. APPROVAL `40..48` stays held.
- *Stream.* Nothing beyond what Q2 needs. The generator's model is the oracle, which learns the rule with its version.
- *Oracle.* Three fields, one test, one reset.
- *Invariants.* The count never exceeds the limit; without a limit the claimed bytes are zero; §4 has the rest.
- *Attack.* The count lives for a month and a well-formed stream has a barrier each day, so a kill at almost any barrier leaves a count that later decisions depend on.
- *Engine.* Works as it is. Settlement sets the count to 0 in its cycle close, where it visits the account anyway. A field written by an operator and by the handler exists already (`payments_window`).

**B. Requests per UTC day.** The same rule with a shorter memory. Either the operator keeps the day of the last leg and starts again when a leg has another, or settlement clears the count when a day closes.

- *Bytes.* All eight on AUTH in the first form, as in A in the second.
- *Stream, oracle.* As A. The first form compares a leg's timestamp with one kept from an earlier leg, which the rules avoid everywhere (`../rules/rules-design.md` §2.2): one leg stamped far ahead would need an outcome of its own.
- *Invariants.* As A.
- *Attack.* It cannot fail where it should. Every barrier of a well-formed stream stands at 00:00 UTC. In the second form the count is then zero in every image; in the first it is there but belongs to a day that is over. An engine that lost the count on restore would decide every later request correctly.
- *Engine.* Works as it is.

**C. An amount per cycle.** The account may spend at most so many cents in a cycle.

- *Bytes.* Limit and sum take four bytes each and fill AUTH `40..48`. No room is left to recognise a repeated leg, which would count twice.
- *Stream.* As A.
- *Oracle and settlement.* The operator adds amounts the issuer may then decline. For a sum of approved amounts, settlement must replace it at every step with one derived from the approvals, as it does for open-to-buy. No slot says in which cycle an approval was requested, so that needs bytes on APPROVAL or LEDGER as well.
- *Invariants.* The strongest of the three: the sum could be checked against the approvals.
- *Attack.* As strong as A, with more to go wrong that has nothing to do with the change of chain.
- *Engine.* Works as it is.

### Q2. How does the rule come into force, and what does "compared with the new chain throughout" then mean?

A throughout run whose rule counts from January and a switched run whose rule counts from July are not the same year. The first declines requests in spring, so it has other holds, and clearings then arrive for requests it declined. The two are equal byte for byte exactly when the new operator changes nothing before `E` in the throughout run either.

**A. By a record for each account.** A new record kind, `LIMIT_SET`, addressed to the AUTH slot, sets the account's limit. An account without one has the limit 0, which means none: `card.limit` then writes nothing and objects to nothing.

- *Bytes.* The limit in the slot, as in Q1.
- *Stream.* One record kind (the next free code) and generator settings: from which day, for which share of accounts, how high.
- *Oracle.* Told nothing but the version. The epoch `E` is no part of the rules: it is a way to run them, like a partition.
- *Invariants.* A limit of 0 has zero claimed bytes at every barrier of every stream.
- *Attack.* A switched run must equal the throughout run in the whole digest, and in the table of every barrier, for every `E` before the first `LIMIT_SET`. No byte is masked. With a `LIMIT_SET` before `E`, the old chain would dead-letter it and the runs would rightly differ; Q3 says who prevents that.
- *Engine.* Works as it is.

**B. On a date, for all accounts.** The manifest names a day and a limit. The first settlement step after that day writes the limit into every account's slot.

- *Bytes.* As A. The step has to be recognised from the WORLD slot, and an account opened later needs its limit too.
- *Stream.* No new record; two run parameters.
- *Oracle.* Two parameters more in its interface.
- *Invariants.* All accounts have the limit or none does, at every barrier.
- *Attack.* The same full equality, for every `E` before that step. The date must be decided by the position of the TICK and never by a leg's timestamp: a leg stamped ahead of its place would meet the rule in the throughout run and not in the old chain.
- *Engine.* Works as it is. It gives settlement a second part in a rule that is meant to be an operator's.

**C. By the presence of the operator.** The limit is a constant, and the rule holds from the first record the new chain reads. This is the most literal reading of "a rule added mid-year".

- *Bytes.* Two fewer than A.
- *Stream.* No new record. The generator must know `E`, since it decides which requests are approved and so which clearings exist.
- *Oracle.* Must be told `E`, which becomes part of the outcome. The rules leaf would describe a chain change.
- *Invariants.* None can say whether a zero count is right without knowing `E`.
- *Attack.* No equality with a throughout run, except on a stream in which no account reaches its limit before its first cycle close after `E`. There everything is equal but the claimed bytes, and those become equal account by account, as cycles close and new requests arrive. The attack must mask bytes, or wait, and must avoid the streams in which the rule bites early.
- *Engine.* Works as it is.

### Q3. Who says that the chain changes at `E`, and what stops and restarts?

In every option the engine does the stopping. The first pipeline is built with `stop_at_epoch(E)`. At that barrier it drains, syncs both sinks, commits `E` and ends. A second pipeline with the other chain restores `E` and reads on from the record after that CHECKPOINT. Its settlement handler is new, so its first effective TICK scans all approvals. The options differ in the identity of the run: `RUN_TAG` is a hash of the manifest, the rules version is a line of it, and an image with another tag is refused (`../engine/engine-design.md` §5.2, §5.4).

**A. The command; one manifest.** The manifest says version `V` from the start and does not mention `E`. `card-year run` gets two options, one that runs the old chain and one that names the epoch to stop at. Without them it runs the new chain. The old chain takes the manifest's tag and the operators and settlement of version `V − 1`. It is refused unless a stop epoch is given and the CHECKPOINT where the run will end stands before every record of kind `LIMIT_SET`.

- *Bytes.* None. A switched and a throughout run have one tag, so their digests can be compared as they are.
- *Stream, oracle.* Nothing.
- *Invariants.* At every barrier up to `E`, the claimed bytes are zero (V13 as version `V − 1` reads it).
- *Attack.* Every life of a killed run may draw its chain as it draws its partition, as long as it ends before the first `LIMIT_SET`. The rule is then added, taken away and added again.
- *Engine.* Works as it is. In the engine leaf, a chain that differs from the manifest's version is a new thing. Its own decision that a version comes from the manifest alone was taken because an option could change the outcome under the same tag. The refusal above is what makes that impossible here.

**B. A line in the manifest.** The manifest names `E`, and the command performs both parts.

- *Bytes.* None, but two values of `E` give two tags. The WORLD slot differs, every digest differs, and the comparison has to mask the tag.
- *Stream, oracle.* The stream is the same; the identity of the run is not.
- *Invariants.* As A.
- *Attack.* One manifest for every `E` tried. A life can not choose its chain.
- *Engine.* Works as it is.

**C. Two manifests, the second naming the first.** The first part is a run of version `V − 1` in its own right, over a shorter file that ends after `E`. The second manifest describes a longer file that begins with the same bytes, and it names its predecessor's tag and `E`. `start` accepts an image with that tag when its epoch is not above `E`; the next TICK writes the new tag.

- *Bytes.* None. Both manifests must have the same dates, since the slot count depends on them, so the first file ends long before its last day and is not well formed.
- *Stream.* The generator writes two files with a common beginning, or cuts one.
- *Oracle.* Nothing for the second part; the first is a run it can judge already.
- *Invariants.* As A.
- *Attack.* The strongest story: when `E` was written, nothing knew that a rule would come, and an older release of the program could have written it. Final digests compare without a mask; images between `E` and the first TICK after it carry the old tag.
- *Engine.* Works as it is. The card year's guard against foreign images gets its first exception, which needs an attack of its own.

A record in the stream that changes the chain is not an option. The chain is fixed when a pipeline is built, and the engine has no such control record.

### Q4. How does the objection of `card.limit` become a decline?

**A. A note to the issuer.** Operator `k` may write scratch byte `k` of the record. `card.limit` stands at index 2 and writes 1 or 2 into byte 2, within the limit or beyond it. The issuer declines on 2 and enters a new code in the decision log.

- *Bytes.* None in a slot. Response code 5, `DECLINED_LIMIT`, of the reserved codes. Settlement already treats every code but `APPROVED` as declined.
- *Stream, oracle.* The code is visible in the approval and predicted like any other.
- *Invariants.* Code 5 stands only on approvals of an account that has a limit.
- *Attack.* Counting the approvals with code 5 shows whether the rule ever took effect.
- *Engine.* Works as it is. The issuer gets one test more. In the old chain byte 2 is zero, so one issuer serves both chains. The price is that a missing `card.limit` looks like consent, which §5 has to catch.

**B. `DROP` by `card.limit`.** The record ends there and the issuer never sees it.

- *Bytes.* None, and the issuer is untouched.
- *Stream, oracle.* The request leaves no entry in the log and does not raise `window_next`. Its approval stays `PENDING` until some later request of the account reaches the issuer, and then gets `UNLOGGED`. The last request of a cycle's rush can stay undecided for weeks.
- *Invariants.* None can tell a request declined by the rule from one whose leg was lost.
- *Attack.* The refusals cannot be counted from the table.
- *Engine.* Works as it is.

## 4. Recommended First Slice

**Q1 A, Q2 A, Q3 A, Q4 A**, as one rules version `V` on top of the newest one that has landed.

**The rule.** An account may have a request limit: the greatest number of authorization requests it can make in one statement cycle. It is set once, by a record, on any day. From that record on each request is counted, also one that is then declined for another reason, and a request beyond the limit is declined. The count returns to zero when the account's cycle closes.

| AUTH bytes | Field | By | Meaning |
|---|---|---|---|
| `40..42` | `request_limit` | I | 0: no limit |
| `42..44` | `cycle_requests` | I, S | requests counted since the last cycle close, or since the limit was set |
| `44..46` | `limit_next` | I | one more than the highest request number seen under the limit |
| `46..48` | reserved | — | |

| Record at `card.limit` | Slot | Written | Scratch byte 2 |
|---|---|---|---|
| `LIMIT_SET`, value 1 to 65,535 | `request_limit = 0` | `request_limit` | 0 |
| | otherwise | nothing | 0 |
| `AUTH_DECIDE`, number `n` | `request_limit = 0` | nothing | 0 |
| | `n < limit_next`: repeated or overtaken | nothing | 2 |
| | `cycle_requests < request_limit` | `cycle_requests += 1`, `limit_next = n + 1` | 1 |
| | otherwise | `limit_next = n + 1` | 2 |
| any other | any | nothing | 0 |

- `card.edge` accepts the new kind and rejects a value out of range. `card.limit` passes every record on. The issuer tests byte 2 after "open" and before "funds", and drops a `LIMIT_SET`.
- An overtaken request is declined, so that reversing the order of legs cannot evade the limit. A truly repeated one finds its log entry taken, or its number below `window_base`, and has no effect.
- Settlement sets `cycle_requests = 0` in the cycle close. Requests of the window that ends at that midnight belong to the closing cycle, like its postings.
- Requests of accounts without a limit, and streams without `LIMIT_SET`, have the outcome of version `V − 1` except for `RUN_TAG`.

**What a checker can evaluate**

| Relation | Needs | Holds at |
|---|---|---|
| `request_limit = 0` implies that all claimed bytes are zero | one table | every barrier |
| `cycle_requests <= request_limit` and `limit_next <= window_next` | one table | every barrier |
| `response = DECLINED_LIMIT` only on an account with a limit | one table | every barrier |
| `request_limit` never changes once it is set | two tables | any two barriers |
| `cycle_requests` is what the accepted legs since the last cycle close give | table and ingress | every barrier |

**Why these.** Q1 A is the only one of the three rules whose count survives barriers and still fits the slack bytes with a guard against repeats (C1, C5). Q2 A keeps one outcome for each stream (C3) and lets the comparison cover every byte (C4). Q3 A makes the change of chain a way of running, like a partition, so that kills can fall on both sides of it. Q4 A gives the decline a name.

**What is given up**

- *A pure addition.* The area adds one operator, and it also adds a test to `card.issuer`, a kind to `card.edge` and a reset to settlement. The claim that is then proven: a chain with one more operator, *and the program around it*, resumes the old savepoint without migration.
- *A year that did not know.* Under Q3 A the manifest names version `V` from January, and one program runs both parts.
- *History.* A count starts at zero when the limit is set. What the account did earlier in the cycle is not looked up.
- *Change of a limit.* It is set once and is neither raised nor removed.
- *Room.* AUTH keeps two slack bytes. Another added rule for accounts would need those, or bytes held for another area.

**What would follow it:** the successor manifest of Q3 C; a count that starts from what the approvals already show, which would test whether the state a new rule needs can be derived from the entities; a limit that can be changed; the amount of Q1 C.

**Engine.** None of the requests of `../engine/engine-design.md` §8 is needed.

## 5. The Attack That Lands With It

**The comparison.** One stream in which limits are set in the middle of cycles, some time after the start. A throughout run under the new chain is compared with the oracle at every barrier. For each `E` tried, a switched run must have the throughout run's digest, and the same state root and offsets at every barrier. A seeded kill schedule then runs over the switched runs, with kills before `E`, at its commit, in the restore that follows and after it.

**The cases at the edges**

| Case | Must show |
|---|---|
| `E` is the last barrier before the first `LIMIT_SET`, which is the first record after it | The new operator's first record is the first one the resumed run reads |
| A limit used up by the last request before a barrier, a kill directly after that commit, one more request | The refusal comes from bytes read from the image |
| The same with one request left | The next is approved and the one after it declined |
| A limit used up, then the cycle closes; the last request before that midnight and the first after it | The first counts for the old cycle, the second is approved |
| A repeated `AUTH_DECIDE` in the same window, in a later window, and after a kill | Counted once |
| `LIMIT_SET` repeated, on an account not open, with value 0 or 65,536 | No effect; taken; two dead letters |
| Every partition of three operators before `E` with every partition of four after it | One digest |
| Lives that change chain back and forth before the first `LIMIT_SET` | One digest |
| The old chain asked for with an `E` after the first `LIMIT_SET`, on a new directory and on one whose image holds limits | Refused, no file changed |
| The same through the bare pipeline | The engine resumes without an error and the limit is no longer enforced. This is recorded as a known limit of the claim: restore cannot notice an operator that is gone |

**How it could pass while the feature is wrong**

| The empty pass | Prevention |
|---|---|
| The operator counts in its own memory, writes the bytes and never reads them. Even a switched run is right as long as nothing dies after the limits are set | Kills after the first `LIMIT_SET` and within a cycle; a mutant that does exactly this, which only those kills may catch |
| The image at `E` proves nothing about the claimed bytes: they are zero there by construction | A floor on refusals whose count was built in one life and read in a later one |
| Both runs contain the same wrong operator | The throughout run is compared with the oracle, written from the rules leaf alone |
| No account reaches its limit, or the operator is missing after `E` and byte 2 is always 0 | A floor on `DECLINED_LIMIT`, and one on accounts approved again after a reset; a mutant that leaves the operator out |
| The old chain never ran, or the second part began at record 0 | The chain each life was built with is noted where it is handed to the builder, as the partition is today; the second part must resume from epoch `E` at the record after its CHECKPOINT |

## 6. What Only Julian Can Decide

1. **Is a limit on the number of requests per cycle the rule to show, or should it be one on money?** Recommendation: requests; an amount needs settlement to correct it at every step and hides the point of the area.
2. **Should the rule start by a record for each account, or on one date for all?** Recommendation: a record; the result then does not depend on where the chain changed, and nothing has to be masked.
3. **Is it enough that one manifest covers the year and the command runs its first part with the old chain, or must the first part be a run that knew nothing of the rule?** Recommendation: one manifest for the first slice, and the successor manifest directly after it. Until that lands, claim R4 should be worded without "a rule nobody had foreseen".
4. **May the added rule also touch the issuer, the edge and settlement by a few lines, or must the old operators stay as they are?** Recommendation: allow it and say so; with untouched operators a decline has no name and can stay undecided for weeks.
5. **Does this area keep its place after stand-in, the life of an approval and the rest of the account?** Recommendation: no; it can land on top of whichever version is newest. It needs nothing from those areas; it takes a version number, one record kind and one response code from the common supply.
