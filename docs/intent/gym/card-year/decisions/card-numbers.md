---
node: card-year
---

# Decision: Finding the Account from a Card Number

**Status: draft for decision. Nothing described here is built, and no option is chosen until Julian chooses it.**

## 1. Context

A real purchase carries a card number, and somebody has to find the account behind it. In the card year the stream already names the account. With tokens and virtual cards a request carries a number as well, but the number contains the account in plain digits, and the pipeline only checks that the two agree (`tokens-and-virtual-cards.md`). It never finds an account by a number, and there is no list of numbers that could be wrong or lost.

This document asks whether it should. The question is separate from what a number may be used for, which tokens settle.

Words are used as the leaves define them: *leg*, *intake*, *settlement step*, *approval* in `../rules/rules-design.md` §1.1, *barrier* in its §7. These are used besides:

| Word | Meaning |
|---|---|
| Number | The 16 digits a request carries: the card's own number, a token's, or a virtual card's |
| Swap | Finding the account from the number |
| Resolver | The code that makes the swap |
| Number list | What the resolver knows: which number belongs to which account |
| Side file | A file that a source of records writes beside the savepoint |

**What was read**

| Source | State | What it settles |
|---|---|---|
| Transaction Processing Rules (Mastercard), edition of 9 June 2026: Appendix C | searched, the passages on tokens read | The network offers to convert a token into the card number. It gives no format and no rule for the list |
| EMVCo's framework for payment tokenisation | not opened | That a token shows nothing of the account is general knowledge here |
| The engine: `docs/intent/core/abi/abi-design.md` §9, `docs/intent/core/runtime/runtime-design.md` §5, and the code of `nanocrick-core` (`pipeline/mod.rs`, `pipeline/exec.rs`, `validate.rs`) | read; nothing was run | Below |
| The card year's own wrapper around its source (`../engine/engine-design.md` §4.1, `gym/card-year/src/run/assemble/addressed.rs`) and the ingress adapter in `crates/nanocrick-ingress/src/engine.rs` | read; nothing was run | Below |

What the engine does with a record:

- The first stage asks the *source* for records, then validates each, then takes the slot that the record's `domain_id` names. An operator is called after that and is handed this one slot. **An operator therefore comes too late to find the account.**
- The source is a public interface that the application implements. It runs in the process that is killed. The card year already puts a wrapper of its own there, which reads every record and notes which approvals it addresses.
- A source may keep a side file. At every CHECKPOINT the engine asks it for the file's length and commits that length in the savepoint's header. At a restore it hands the length back, before the first record is asked for, so that the source can cut the file. The ingress adapter keeps a list of external keys in this process already.

So the swap needs no change to the engine. It is work in the card year's own code.

## 2. Criteria

In the project's order; the first two are gates.

- **G1, no change to the engine** (inherited, `intake-and-settlement.md`).
- **G2, one commit covers everything** (inherited, the same). State outside the slot table passes only if the engine's own savepoint says how much of it counts.
- **K1, a failure the project can expose and does not have yet.**
- **K2, an independent program can predict every byte from the input.**
- **K3, a wrong swap is seen,** and never only by luck.
- **K4, cost,** and how much that is settled has to be reopened.
- **K5, true to how cards work.**

## 3. The Choices

### Choice A. Where is the swap made?

**A1. Nowhere.** The number is checked against the account that the stream names.
**A2. In front of the engine, in the card year's source.** A resolver follows the records that create numbers, keeps the list, and writes the account into each request before the engine sees it.
**A3. In the engine,** as a stage before the lookup, offered to every application.

| | A1, check | A2, the card year's source | A3, an engine stage |
|---|---|---|---|
| What is shown | a number that does not fit its account is refused | an account is found by a list that grows during the run | the same |
| What a kill can lose | nothing | **the list, or its agreement with the slot table** | the same, inside the savepoint |
| Slots, slot bytes, codes | none | none | none |
| Engine | as it is | as it is | a contract of its own, with a file format, a restore rule and its proofs. The deferred key directory (`NC-CORE-STATE-041`) gives each key a slot of its own; here several numbers lead to one |
| Card year | done with tokens | a resolver and its file; the same rule in the oracle; a generator that draws numbers; the exceptions below | the oracle and the generator as in A2 |
| Settled things reopened | none | four, below | the engine's |

What A2 reopens:

1. *The wrapper returns records unchanged* (`NC-GYM-CARD-ENGINE-SETTLE-078`). The resolver is a second wrapper and changes four fields of a request.
2. *Nothing outside the table matters* (`../engine/engine-design.md` §1). The list does.
3. *Egress and dead letters repeat the input record.* A resolved request leaves with its account filled in.
4. *A `CREDENTIAL` is judged once.* The resolver must judge it by the same test as `card.edge`, or the two disagree about which numbers exist.

**Why it is worth it.** Until now everything a restart must bring back lies in one table and one commit. The side file is the first state that lies beside it, and its agreement with the table is a promise of the engine that the card year has never put to the test. Number X belongs to account 41, and after a restart a typed request of 8,000 cents carries it:

| After the restart | What happens to the request | A1 | A2 |
|---|---|---|---|
| The list is right | account 41 is charged | the same | the same |
| The list is empty | every request becomes a dead letter; 41 is charged 0 | cannot happen | seen |
| The list is one entry off | account 42 is charged 8,000 | cannot happen | seen |
| The list holds a number that is only created later in the stream | a request *before* the creation is approved, which should be a dead letter | cannot happen | seen |

The last row is the failure of a file that was not cut back. It is quiet: the replay creates the same entries again, so nothing else differs.

**Recommended: A2,** as an area of its own after tokens. The cost is moderate, it stays in the card year, and tokens keep their rules. If it is not built, the final version says: *the pipeline checks that a number belongs to the account the stream names, and never finds an account by a number.*

### Choice B. What does a number look like?

**B1. As with tokens:** class digit, issuer, the account within its issuer, check digit.
**B2. The account's eight digits are drawn** and mean nothing. Class, issuer and check digit stay.

Under B1 the account could be computed, so no list would be needed and none could be lost. **Recommended: B2.** The class digit still says which of an account's four numbers it is: its own, two tokens, one virtual card. The issuer stays readable, as the first digits of a real card number are.

### Choice C. How does the list survive a restart?

**C1. It is built again** by reading the input from the start to the restored position.
**C2. It is kept in a side file,** whose committed length stands in the savepoint.
**C3. Both, and compared.**

| | C1 | C2 | C3 |
|---|---|---|---|
| A restart costs | a read of all earlier input | a read of the file, 128 KB for 4,000 numbers | both |
| A kill can expose | a rebuild that is missing or stops early | also a file that is short, not cut, or not written to disk before the commit | the program finds its own fault before the proof does |
| Needs the earlier input | yes | no | yes |

**Recommended: C2.** The comparison that C3 makes belongs into the proof, where the oracle makes it.

### Choice D. A number that nobody has

**D1. A dead letter.** No account means no approval slot, so no place where an answer could be kept.
**D2. A decline** on a slot set aside for unknown numbers.

A real issuer answers "invalid card number" (14, among the values in rule 2.7.1). D2 would mix the requests of strangers in one slot and needs a response code. **Recommended: D1.** A number that existed and has ended is known, reaches its account, and is declined as tokens have it.

## 4. Recommended First Slice

One rules version, the next free number when it lands, made of A2, B2, C2 and D1. It needs tokens before it, and nothing needs it.

**Which records carry a number**

| Record | In this version |
|---|---|
| `ACCOUNT_OPEN` | the card's own number in `secondary_value`, which is 0 today |
| `CREDENTIAL` | its number, as with tokens, and the account |
| `AUTH_DECIDE`, `AUTH_RECORD` | the number in `secondary_value`; `domain_id` 0, `account_slot` 0, and in `approval_slot` the request number. A request that names an account is a dead letter |
| all others | the account or the approval, as before |

**The list.** A number leads to one account for the whole run. An account has four *places*, one for each class.

- The first valid `ACCOUNT_OPEN` or `CREDENTIAL` for a place settles it for good. An opening or an issue binds its number; an *end* that comes first leaves the place without one.
- A number that is bound already is not bound again. The later record settles its place without a number.
- *Valid* means: the host's checks pass and `card.edge` would let the record through. Both follow from the record and the run constants. The resolver and `card.edge` call one function.
- An ended number stays in the list. Whether it is good is decided on the account's slot, as with tokens.

So the list is a function of the records before the current one. It depends on no slot, no settlement step, no batch size and no partition.

**The swap.** For a request that passes the host's checks:

1. When the number is known and the request number is below `N`, the resolver writes `domain_id`, `account_slot` and `approval_slot`, and computes the record's CRC again.
2. Otherwise it sets `domain_id` to 0, if it is not 0, and computes the CRC again. Slot 0 is WORLD, so `card.edge` rejects the request with reason 11. A request with an unknown number thus stands in the dead letters as it came.

Every other record passes unchanged, also a damaged one, which the engine then rejects itself. After the swap a request looks as it does with tokens, and no operator changes, but for the test that a number contains its account. The value of a proven request covers the account; it is checked after the swap, so a chip request led to the wrong account is refused, and a typed one is not.

The wrapper that notes addressed approvals has to stand outside the resolver, because it reads the approval's slot from the record leg.

**The side file.** `numbers.bin` in the run directory, 32 bytes for each settled place, in stream order: number, account slot, place, whether it was bound, the index of its record, and a checksum.

- *Writing.* The entries are on disk before the `pull` that ends with a CHECKPOINT returns. The engine's contract requires that nothing follows the CHECKPOINT in that `pull`. The length is then the committed one.
- *Restart.* The resolver gets the length from the restored savepoint. It refuses to run when the file is shorter, or an entry's checksum is wrong. It reads the entries, builds the list, and cuts the rest. At length 0 it starts with an empty file.
- *Two images.* The savepoint alternates between two images, and a restart may choose the older one. Its header names the shorter length, and the file is cut to that.

**The oracle** builds the list from the input by the same rules, written a second time, with no file. It gives the slots, egress and dead letters as before, and in addition the bytes of `numbers.bin` at every barrier.

**Generator.** It draws the eight digits under a concern of its own, without repeating a number. Purchases do not move. A few requests carry a number that nobody has, a wrong check digit, or a number shortly before it is created.

**Invariants**

- At every barrier the committed length is 32 times the number of settled places, and the file up to there equals the oracle's.
- No number stands in it twice as bound, and no account's place twice.
- Every egress record names the account to which its number is bound.

**The statement** shows nothing new.

**No change into this version during a run.** Accounts opened earlier would have no number in the list. `slot_count` does not change.

**What is given up**

- The stream still names the request number, which no merchant knows, and the account on clearings, refunds and payments.
- Numbers are not secret: the input holds them beside the account.
- A number is never replaced.
- A request with an unknown number gets no answer, only a dead letter.
- Limits or counters for each number would need an operator that reads a second slot. The engine's contract forbids that today (`abi-design.md` §9; request 5 in `../engine/engine-design.md` §8).

## 5. The Attack That Lands with It

| Edge | Cases |
|---|---|
| Number | known, unknown, wrong check digit, ended, of another issuer; the same number created for two accounts; two numbers for one place; *end* before *issue* |
| Order | a request directly before and directly after the creation of its number, in one batch and in two |
| Request | naming an account; request number `N − 1` and `N`; damaged CRC |
| Creation | a `CREDENTIAL` that `card.edge` rejects, then a valid one for the same place |
| File | short by one entry and by one byte; longer than committed; one bit changed; missing; from another run |
| Kill | after an entry is written and before the next commit; after the commit that first holds a number and before its first use; during the commit, so that the older image is chosen; between the file's sync and the commit |

A kill of the process does not lose bytes that were written and not yet synced; the operating system still has them. A missing sync shows only in the proof leaf's model of a power cut, which forgets unsynced writes (`../proof/proof-design.md`, `proof::power`), so the side file has to be written through the same storage interface as the savepoint.

**How it could pass while the feature is wrong**

1. **The file is never cut, and nothing shows.** The replay writes the same entries. *Prevention:* a stream that uses a number before it is created, both behind the last commit, and a kill after the creation.
2. **The list is lost, and no number is used again.** *Prevention:* a floor on requests after a restart whose number was created before it.
3. **A wrong account is hidden by the keyed value.** A chip request led astray is refused, as a forged one would be. *Prevention:* a floor on typed and on-file requests, for which nothing but the list is at work.
4. **Resolver and `card.edge` share a wrong test.** *Prevention:* the oracle, and hand-worked cases of rejected creations.

Planted defects to be caught: the file not cut; the length taken after the next `pull`; the file synced after the commit; entries read one short; a later issue that replaces the first; an unknown number led to slot 1; the CRC not computed again; the list held back by one batch.

## 6. What Only Julian Can Decide

For a reader who does not know the project: the card year is a simulation of US credit card accounts with invented data, banks and cards. Two independent programs compute the same year and are compared byte for byte while one of them is killed at random. What is on trial is whether everything comes back after a kill. Rules are added in numbered versions, and an old version never changes. "Reversing later" therefore always means a new version, and what is named below is its extra cost.

1. **Is the account found from the card number, by a list that grows during the run, instead of only checking a number against an account the input already names?** Recommended: yes, as an area of its own after tokens.
   *Rests on:* the engine's code as read; nothing was tried. It is the first state outside the one table, so a kill can lose something new. It costs a moderate piece of work and changes no money rule. The other answer is a sentence in the results. *Reversing later:* cheap, since nothing builds on it. Adding it later costs the same as now.
2. **Is the part of a number that stands for the account drawn at random, so that nobody can read the account from it?** Recommended: yes.
   *Rests on:* general knowledge of tokens. Without it there is no list to lose. *Reversing later:* cheap.
3. **Is the list kept in a file beside the savepoint, instead of being built again from the input at every restart?** Recommended: yes.
   *Rests on:* what the engine offers for such files. *Reversing later:* cheap, the rules do not change.
4. **Is a request with a number that nobody has set aside without an answer, where a real issuer would say "invalid card number"?** Recommended: yes.
   *Rests on:* a house rule; there is no account on which an answer could stand. *Reversing later:* moderate: a response code, of which one is free, and a place for the answer.
