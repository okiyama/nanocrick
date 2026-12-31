---
node: card-year
---

# Decision: A Rule Added Mid-Year

## Context

An issuer adds rules to accounts that are already in use. nanocrick claims that this needs no migration. State belongs to entities and not to operators, so a savepoint written by one chain of operators can be resumed by a chain with one more, which finds its state in slot bytes nobody has used (`docs/intent/core/state/state-design.md` §10, *Claiming slack*). Area 7 of the landing order puts this claim, R4, under the card year.

**What the engine does already.** Restore compares the slot count and the profile, nothing else. It does not know which operators wrote an image and does not look at the bytes a new one claims. A run can be told to stop at the commit of a given barrier. Two programs have changed their rules over a savepoint:

| Program | Change of chain | What it compares | Why that is not enough here |
|---|---|---|---|
| `gym/fraud-velocity` | A fourth operator counts records in slack bytes and passes them all on | The old bytes with a run of the old chain; the new bytes with a new-chain run over the rest of the stream, begun on an empty table | The counter decides nothing. Here the rule declines requests, which changes holds, clearings and balances, and a year's second half cannot be run on an empty table |
| `zoo/ants` | One pipeline ends at a barrier, and a second, whose tick handler has more rules, restores it | The epochs up to the change with a run of the old rules | Nothing predicts the epochs after the change |

**Words.** `E` is the barrier at which the chain changes. The *old chain* is `card.edge`, `card.network`, `card.issuer`, the chain of rules version 4. The *new chain* has a fourth operator, `card.limit`, between the network and the issuer. A *changed run* uses the old chain up to `E` and the new chain after it. A *throughout run* uses the new chain from the first record. Leg, window, settlement step, approval and hold are the words of `../rules/rules-design.md` §1.1, and barrier that of §7 there.

**What is at stake.** A comparison of the two runs can easily be made to pass while it shows nothing. Which rule is added, and how it comes into force, decide whether it can fail.

## Decision Elements

**Gates**

- **G1, no change to the engine** (inherited, `intake-and-settlement.md`).
- **G2, earlier versions keep every byte** (inherited): a run of a lower rules version has the manifest, tag, images and outputs it has without this one.
- **G3, one outcome for every stream.** An oracle that knows only the parameters and the records can predict it.

**Weighted criteria**

- **C1, resilience**: major. The result does not depend on where the chain changed or where the process died, and the new state matters after a restart. A rule whose bytes are zero or out of date at every barrier tests nothing.
- **C2, an attack that can fail** lands with the area: major.
- **C3, the thinnest complete slice**: major.
- **C4, reach**: moderate. At intake a record reads and writes one slot, and an operator reads only bytes it owns. Whatever joins slots, or needs the issuer's decision, is settlement's.
- **C5, a rule an issuer would recognise**: moderate. No document the card year has read prescribes such a rule, so whichever is taken is a house rule and is labelled as one.

**The room there is.** An operator's mask holds for every slot. A mask of bytes `40..48` therefore covers AUTH, APPROVAL and LEDGER alike, and the engine's check of ownership does not see a write to the wrong kind of slot. The rules say that the limit writes on AUTH only, and a test has to hold it.

## Options in the Domain

### 1. Which rule, and what ends its count?

An operator between the network and the issuer sees a request before the issuer has decided, and cannot read the issuer's bytes. It can count requests and not approvals, and must recognise a repeated leg by itself.

| Option | Judgement |
|---|---|
| **Requests per statement cycle** | Limit, count and one more than the highest number counted take two bytes each. The count lives for a month and a well-formed stream has a barrier each day, so a kill at almost any barrier leaves a count that later decisions depend on (C1) |
| Requests per UTC day | The same bytes. Every barrier of a well-formed stream stands at 00:00 UTC, so the count is zero or out of date in every image, and an engine that lost it would decide every later request correctly (C1, C2) |
| An amount per cycle | Limit and sum fill all eight bytes and leave no room to recognise a repeated leg. A sum of approved amounts has to be corrected by settlement at every step, which has nothing to do with the change of chain (C3) |

### 2. How does the rule come into force?

A throughout run whose rule counts from January and a changed run whose rule counts from July are not the same year. The two are equal byte for byte exactly when the new operator changes nothing before `E` in the throughout run either.

| Option | Judgement |
|---|---|
| **By a record for each account** | An account without one has the limit 0, which means none. A changed run then equals the throughout run in every byte for every `E` before the first such record, and nothing is masked (C2). `E` is no part of the rules: it is a way to run them, like a partition (G3) |
| On a date, for all accounts | The same equality. It adds two run parameters, and gives settlement a part in a rule that is meant to be an operator's |
| By the presence of the operator | The oracle must be told `E`, which becomes part of the outcome (G3). The comparison has to mask bytes, or wait until cycles have closed (C2) |

### 3. Who says that the chain changes at `E`?

| Option | Judgement |
|---|---|
| **The command; one manifest** | The manifest names version 5 from the start and does not mention `E`. A run may be asked to apply version 4 up to a barrier, and is refused when a record that sets a limit stands before it. Both runs have one tag, so their digests compare as they are, and a killed run may choose its chain anew in every life (C1) |
| A line in the manifest | Two values of `E` give two tags. The WORLD slot differs, and the comparison has to mask it |
| Two manifests, the second naming the first | The strongest story: when the first part ran, nothing knew that a rule would come. The guard against foreign images gets its first exception, which needs an attack of its own (C3) |

### 4. How does an objection of the new operator become a decline?

| Option | Judgement |
|---|---|
| **A note to the issuer**, in the byte of the record that the operator may write | The issuer declines with a code of its own, and settlement treats it like any other decline. Under version 4 the issuer does not look at the byte; under version 5 only a consent is one, so a chain that lacks the operator declines every request and does not run on unnoticed |
| The new operator drops the record | The old operators stay untouched. The decline has no name, no entry in the log, and can stay undecided for weeks |

### 5. May the added rule touch the old operators?

| Option | Judgement |
|---|---|
| **Yes, by a few lines, and the claim says so** | A kind at the edge, a test at the issuer and a reset at the cycle close. What is claimed is that the *state* needs no conversion |
| No | A decline without a name (question 4), and a count whose reset the operator would have to derive from a cycle it cannot see |

## Selection

**The marked option of each table is rules version 5**: an optional limit on the number of an account's requests in a statement cycle, set once by a record, enforced by one more operator with a note to the issuer, in a year with one manifest whose command may run the first part with the rules of version 4. The rule, the claim and the comparison are in `../rules/mid-year-rule-design.md`.

**What the claim rests on.** That version 4 ran before the change is *attested*: each life records the version it applied. The bytes cannot show it, because before the first limit both versions leave the same ones. R4 is worded so wherever it is claimed.

**What is given up**

- *A pure addition.* What is shown is that a chain with one more operator, and the program around it, resumes the old savepoint without a conversion.
- *A year that did not know.* The manifest names version 5 from January, and one program runs both parts.
- *History.* A count starts at zero when the limit is set. What the account did earlier in the cycle is not looked up.
- *Change of a limit.* It is set once and is neither raised nor removed.
- *Room.* AUTH keeps two bytes of the eight. Another added rule for accounts needs those, or bytes of another kind of slot.

**The successor manifest** (C3) stands beside the command: a first part that is a year of version 4 in its own right, and a second manifest that names it (`year-change.md`). The command keeps two things that it does not have: both runs have one tag, so that every byte of the changed run is that of the throughout run; and a killed run may choose its chain anew in every life.

**What would reopen the choice of the command.** Nobody uses these two any more.
