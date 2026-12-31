---
node: card-year
---

# Decision: A Year That Changes Its Rules Version

## Context

An issuer changes its rules in the middle of a year and keeps its accounts. In the card year a first process stops at a savepoint, and a second goes on from it under a newer rules version, without converting the savepoint. One form of this exists for one pair of versions, 4 and 5: a single manifest names version 5 from January, and a command may run the first part with version 4 (`mid-year-rule.md`). It leaves three things open:

- **That the older rules ran is only said.** The program attests it, and no byte shows it.
- **No other pair is defined.** In version 6 the network keeps a request number of its own, and version 5 leaves it 0.
- **The change is no part of the input.** The manifest does not mention it, so a savepoint does not say to which part it belongs.

This page settles how a changed year is described, which versions it may change between, how the network begins, and what is claimed. The rules are in `../rules/year-change-design.md`.

**Sources.** It is a matter of the project alone. No payment rule speaks to it.

## Criteria

The first two are gates.

- **G1, no change to the engine** (inherited, `intake-and-settlement.md`).
- **G2, existing runs keep every byte.** A year without a change, and a changed run under one manifest, have the manifest, images and outputs that they have without this page.
- **K1, attested is not observed.** What rests on the word of a program or a person is called attested.
- **K2, one outcome for every stream,** computed from run parameters and records alone.
- **K3, an attack that can fail** lands with it.
- **K4, no lasting error in the cardholder's disfavour,** and no approval beyond a limit of the newer version, the account's or the network's.

## Choices

The marked option is chosen.

### A. Which changes may a year make?

| Option | Assessment |
|---|---|
| Only from 4 to 5 | Shows one kind of change, one that needs no rule |
| **From a version to the next, where a table of the older one is already a table of the newer one, and a comparison looks at the pair** | Two pairs: 4 to 5 and 5 to 6. The second needs one rule |
| Any pair, by converting the savepoint | Bridges every pair and gives up what a change of version is there to show: that a savepoint survives a new program as it is |

### B. How does the network begin in the middle of a year?

| Option | Assessment |
|---|---|
| At 0, and never corrected | An account that makes no more requests keeps a wrong number to the end, and a late repeat uses up the network's limit at any time |
| At the first settlement step | An ignored TICK before it takes away the mark by which the step knows that it is the first |
| **At the first accepted TICK, effective or not; the change is offered only while no request waits for settlement** | The mark and the number are written together. What remains is a late repeat before that TICK. It can cost a purchase of the same day, and a later one may be approved in its place. Every limit is kept (K4) |
| At every TICK | The same bytes in a right program. It would repair a program that loses the number at a restart before anyone sees it |
| By converting the savepoint | As in A |

### C. How is a changed year described?

| Option | Assessment |
|---|---|
| One manifest and a command | Exists for 4 to 5. The change is not part of the input, both parts have one tag |
| One manifest with lines that name the change | The first part's manifest would already know of it |
| **Two manifests, the second naming the first** | The first part is a year of the older version in its own right. Each savepoint says to which part it belongs. The guard against foreign savepoints gets one exception |

### D. Which savepoint of the first part does the second accept?

| Option | Assessment |
|---|---|
| Every one with the first part's tag, from the change on | A savepoint of a later epoch can carry that tag when no TICK stood between, and hold records that the older version applied |
| **Exactly the one whose epoch and state root the second manifest names** | Needs a TICK between the change and the next CHECKPOINT. Every well-formed stream has one |

### E. What must a comparison show about the older version?

| Option | Assessment |
|---|---|
| That every stream has a byte that only the older version leaves | No generated year from 4 to 5 has one, and all would fail |
| **That for each pair one stream has such a byte, and that a program that applies the newer version throughout is caught there** | The report names the streams without one |

## Later areas

A version cannot be changed into when it adds a kind of slot, when a value that stands at the change means something else in it, or when what it adds says something false where it is 0. These are the conditions of `../rules/year-change-design.md` §3, and the table applies them to what each area is planned to keep. *Possible* means that the conditions hold. An area offers the change only when its own text says so, with streams and a comparison of its own.

| Area | A year may change into it | Reason |
|---|---|---|
| Reversal, and clearing in parts (rules version 7) | no | A purchase charged before the change has no note of which parts were charged, so a repeated clearing would be charged again. Its request numbers have a lower limit |
| Interest (rules version 8) | no | Accounts, statements and sums of days before the change lack what the first charge is computed from |
| Merchant refunds (rules version 9) | no | The table has further slots, so a savepoint of another version does not fit it, and an approval lacks the cycle in which it was last posted |
| How a card was presented (rules version 10) | no | An approval from before the change has a record leg and no presentation, which no rule of version 10 gives a meaning |
| How the card was read | no | Approvals of the first part say nothing of it, and "nothing" has no meaning there |
| Accounts opened during the year | no | No kind of slot is planned. A 0 for the day of opening says "not yet known" on an account that has been open for weeks, and the first step after the change would take its own day for it |
| Tokens and virtual card numbers | possible, not offered | No kind of slot is planned, and 0 says that no token was ever issued, which is true of every account at the change |
| Kinds of authorization | possible, not offered | No kind of slot is planned, and only requests that carry a mark are treated differently. One that came before the change was rejected and stays so |
| Stand-in, completed | only with a rule for an outage that spans the change; not offered | A byte in use, the network's count of a day, gets another layout. It is 0 on every account at a barrier directly after a step that closed a day, and as a count 0 means the same in both. The newer version also reads from it that no block of silent days is running, and in an outage that spans the change that is false. A rule would have to say that such an outage starts again on day 1, and that approvals from before the change belong to no block |
| Limits on how a card is entered | no | Approvals of the first part lack the mark that the count of a cycle is judged by, so what they take back later would not be given back. A rule could accept that; none is planned |
| Card numbers | no | Accounts opened before the change have none |
| Refunds; disputes; a credit balance that is paid out; payments that come back; a second rate; changes to an account; acquirers; statements with every line; chargebacks | no | Each adds a kind of slot, so the table has another size |

So two pairs are offered, two later areas could be as they are planned, and a third with a rule of its own. The machinery is worth having once and not worth making more general.

## Selection

**The claim.** *A year that began under a manifest naming the older version goes on under the next one from an unconverted savepoint, and its result is the one that the rules define for that change. In a change from version 5 to 6 the bytes at the change show that the older version ran, as soon as the accepted decision leg of one request stands before it, unless a program puts the older bytes back. In a change from 4 to 5 they show it only in a stream with a limit that the older version rejected, and no generated year has one.*

**What is given up**

- *A way back.* A higher version leaves state that a lower one does not know. The savepoints of the second part carry its tag, and the first manifest refuses them.
- *A second change in one year.*
- *A change inside a window, from 5 to 6.* A request that a whole year declines as overtaken would reach the merchant.
- *Another value of a parameter that both versions have.* Each would need a rule for what is open at the change.
- *A fresh start of the second part.* It begins from the one savepoint or not at all.
- *Evidence of the order.* That the first manifest was written before anybody thought of the second is attested.

**What would reopen it**

- *An area that needs its accounts to live through its introduction.* If one is to come into a running year and adds a kind of slot, conversion is the only way, and its claim is another one.
- *A field in the engine's savepoint header that names the program or the version that wrote it.* The exception in the guard could then rest on more than a root.
