---
node: card-year
---

# Decision: Intake Operators and a Settlement Tick

## Context

A card payment touches several entities. An authorization reads and reduces what an account can still spend, and it creates an approval with a life of its own. A clearing ends the approval, releases its hold and adds to the account's balance. A statement gathers a month of these. The rules must keep them consistent: a hold that is released on one side and kept on the other is lost credit.

nanocrick gives a record one slot. An operator sees the record and the 64 bytes its `domain_id` names, and answers with one bit, emit or not. No operator creates records. Only a tick handler sees the whole table, at a point where every stage has drained, and it cannot emit either.

The card year must therefore choose where work that joins entities happens, and what a run's results are. If the choice is wrong, either the state can disagree with itself after a crash, or the per-record decision that a card network needs disappears into a batch job.

## Decision Elements

**Gates**

- **G1, no change to the engine** (inherited). `gym/` builds on the public interface of `crates/`; changes to the engine belong to the `NC-CORE` segments.
- **G2, one commit covers everything** (doc-local). After a crash, all entities resume from one savepoint. An option whose consistency needs a second recovery protocol outside the engine fails, because the exhibit's claim is the engine's crash safety.

**Weighted criteria**

- **C1, immediate decision per record**: major. An authorization is answered when its record is processed, from state at that moment. This is the path whose latency is worth measuring (tenet: mechanical sympathy over schema flexibility).
- **C2, checkable from outside**: major. An independent program can predict every output byte from the input file (tenets: bit-exact determinism over runtime ergonomics; local deterministic proof over cloud-scale evidence).
- **C3, room for the domain**: major. Statements, holds, disputes and tokens fit without distorting ordinary accounts.
- **C4, faithful to how cards work**: moderate. The split between real time and batch should be one a payments engineer recognises.
- **C5, distance to the first attack**: moderate. The less machinery before a complete slice exists, the sooner it can be attacked.
- **C6, rich outputs**: minor. Responses, advices and statement lines as records.
- **C7, commit cost**: moderate. Bytes written per savepoint (tenet: bounded memory and atomic crash safety over in-place convenience, which leans toward incremental commits).

## Options in the Domain

### A. Intake operators and a settlement tick

A message is split into *legs*, one record per slot it concerns. Operators validate each leg and record it in its slot, and they make the one decision that cannot wait: the credit decision, on the account's slot, from fields kept there. TICK records in the stream mark settlement steps. At each, a tick handler does everything that joins slots: it matches decisions with approvals, releases holds, posts clearings, closes cycles and cuts statements. Between steps the account slot holds provisional figures for the current window, and settlement replaces them with figures derived from the approvals. Egress carries the approved legs. Everything else is state, read from the savepoint export.

- **G1**: passes.
- **G2**: passes. One table, one savepoint pair.
- **C1**: strong. The decision reads and writes one slot.
- **C2**: strong. The run is a function of one file, and TICKs are records in it.
- **C3**: strong. Each approval and statement has its own slot.
- **C4**: strong. Card systems separate authorization from posting in the same way.
- **C5**: strong. Three operators and one handler.
- **C6**: weak. One output bit per record; the rest comes from the export.
- **C7**: weak. The engine marks the whole table dirty after a handled TICK, so a commit that follows one writes every slot.

Effects on other slots appear up to one window late, and an authorization costs two records.

### B. Everything about an account in its slot

All balances and a short table of open approvals share the account's 64 bytes. Every message goes to that slot, and no work ever joins two slots.

- **G1, G2**: pass.
- **C1**: strong.
- **C2**: strong.
- **C3**: weak. The figures behind a statement under Regulation Z, such as a balance for each rate, what is needed to compute interest on it, amounts due and cycle dates, fill the slot alone. What is left holds a handful of approvals, and an account with a few purchases waiting to clear is ordinary.
- **C4**: partial. A cap on open approvals is not something a cardholder has.
- **C5**: strong.
- **C6**: weak.
- **C7**: strong. Only touched pages are written.

### C. A closed loop through a log-first source

The tick handler publishes what follows from the state, such as responses, advices, releases and statement lines. A custom source turns this into records, logs and syncs them, and returns them to the pipeline as input. They reach other slots, and they can be emitted.

- **G1**: passes. `Source` is a public seam.
- **G2**: eliminated. The log must be durable before a barrier names it, be cut or replayed after a crash, and never produce a record twice. That is an exactly-once protocol of the application's own. The log-first source of the zoo (`docs/intent/zoo/zoo-design.md` §2.5) is a different case: it records commands that arrive from outside and that no replay could produce again. Here the log would hold consequences that a replayed TICK derives a second time, and each must be matched with the copy already written.
- **C1**: partial. Consequences still wait for a TICK.
- **C2**: partial. The input is no longer one file fixed in advance.
- **C3**: strong.
- **C4**: strong. Real messages flow in both directions.
- **C5**: weak.
- **C6**: strong.
- **C7**: weak, as A.

### D. A chain of pipelines joined by files

The network, the issuer and the ledger are pipelines with tables of their own, and the egress of one is the ingress of the next.

- **G1**: passes.
- **G2**: eliminated. Each pipeline commits by itself. The issuer's decision needs released holds from the ledger and the ledger needs the issuer's approvals, so the chain is a loop whose parts recover to different points.
- **C1**: partial. The decision is immediate, but on a balance that is one pass old.
- **C2**: partial. Every file between two pipelines is one more artefact to predict.
- **C3**: strong.
- **C4**: strong. Each party has its own system.
- **C5**: weak. Egress is not valid ingress, so an adapter is needed at each joint.
- **C6**: partial.
- **C7**: partial.

### E. All rules in the tick handler

Operators copy messages into slots. At each TICK the handler decides, posts and closes.

- **G1, G2**: pass.
- **C1**: weak. An authorization waits for the next TICK. With a TICK after every record, the drain and the full-table marking become the cost of each decision.
- **C2**: strong.
- **C3**: strong.
- **C4**: weak. Authorization is not a batch job.
- **C5**: strong.
- **C6**: weak. Even the approval bit is lost, because a handler cannot emit.
- **C7**: weak, as A.

### F. An engine that lets operators do more

Operators emit records (the engine's deferred Operator ABI v2), or reach a second slot with dirty tracking.

- **G1**: eliminated. Both change the operator contract, the ownership check and the savepoint's dirty accounting.
- **C1, C3, C6**: strong.
- **C2**: strong.
- **C4**: strong.
- **C5**: weak.
- **C7**: strong.

## Selection

**A.** The gates remove C, D and F. Of the rest, B fails C3 for the ordinary account and E fails C1, the one part of a card payment that is truly per record. A is strong on every major criterion. The decision turns on the tenets *bit-exact determinism over runtime ergonomics* and *local deterministic proof over cloud-scale evidence*: a run that is a pure function of one file, with one savepoint, can be killed anywhere and compared byte for byte.

It is taken against two criteria. Outputs are thin (C6), which the export repairs: the final image holds every response, approval and statement. Commits write the whole table (C7). This is taken against the tenet *bounded memory and atomic crash safety over in-place convenience*, whose commits are incremental; crash safety itself is not weakened. The cost is measured and reported, and marking by written pages is requested from the engine.

**What it obliges**

- The rules state for every message what happens at intake and what at settlement, because the delay is visible: a hold is released and a clearing posted up to one window after the clearing arrives. The default window is 60 virtual minutes, a house rule of the card year. For comparison only: a limit of 60 minutes applies to an issuer that releases a hold after it has matched a reversal (Mastercard, Transaction Processing Rules, rule 2.11.2; read as text).
- Provisional figures are reconciled and cleared at every settlement step, so a repeated or orphaned leg cannot distort an account's provisional holds for longer than one window.
- An account's decisions per window are limited by the log that fits its slot.
- The whole stream, including clearings of approved purchases, exists before the run. The generator therefore carries a model of the rules.

**What it forecloses.** While this holds, nothing outside the process can react to a decision during the run.

**What would reopen it**

- The engine gains record emission or tracked access to a second slot. F then passes G1, and responses and hold releases could leave the tick.
- Full-table commits prove to dominate the run at the scale wanted, and marking by written pages is not available.
- An area needs a reaction to an output inside the run that the generator's model cannot supply in advance.
