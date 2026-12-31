---
node: card-year
---

# Decision: Stand-In Completed

## Context

When an issuer is down or slow, the network answers a purchase request in its place, within limits, and reports to the issuer afterwards. Rules version 6 defines that much (`stand-in.md`). It is simpler than what happens in three places:

- The limits begin again at every midnight, however long the issuer is silent.
- An issuer that answers too late has no answer at all. That both parties answered one request cannot occur, so no test attacks it.
- A report that is lost leaves no trace, and one that names a wrong amount passes unnoticed.

**What published text settles.** The issuer is liable for what the service approves. The service answers when the issuer is unavailable, cannot be reached or is too late. The limits of one network are called accumulative; the text for all programmes calls them daily, and the tables for debit cards run over four days. No text that was read says when day 1 begins, what follows day 4, how the issuer learns of the network's answer or that its own came late, or which of two answers holds. `../rules/stand-in-complete-design.md` §19 has the places, the printed figures and how each was read.

**Words.** *Late*, *late yes*, *late no*, *report*, *known*, *block* and *break* are those of `../rules/stand-in-complete-design.md` §2; the others are those of `stand-in.md`. Money is in dollars here, for the reader's sake.

## Decision Elements

**Gates**

- **G1, no change to the engine** (inherited, `intake-and-settlement.md`).
- **G2, earlier versions keep every byte** (inherited).

**Weighted criteria**

- **K1**: major. No cardholder is refused because of a purchase that never took place, for longer than the messages need.
- **K2, an attack that can fail** lands with each part: major.
- **K3, one outcome for every stream**, which the oracle computes from parameters and records alone: major.
- **K4, state bounded by the run parameters**: major. No queue of answers under way.
- **K5, the thinnest complete slice**: moderate.

**The room.** AUTH has one byte that version 6 uses for a count of at most a few approvals, and none that is free beside it. A block has to fit into that byte.

## Options in the Domain

### 1. How do the limits add up over the days?

| Option | Judgement |
|---|---|
| Each day by itself, as in version 6 | A silence of ten days allows $4,000. At every ordinary barrier the counters are 0, so no kill in a generated year tests them (K2) |
| A block of four days, whatever the issuer answers in between | One slow answer on Monday uses up what the outage from Tuesday on would need |
| The last one, two, three and four days, each within its limit | The most exact. It needs the sums of three earlier days, fifteen bytes more than there are |
| A block that an answer in time ends at once, and that otherwise never ends | An issuer that is slow and not down has no limit at all on its worst day |
| **A block of up to four days that an answer in time ends at the next midnight** | Bounds a long silence, and one slow day does not use up the outage after it. Three bits: the day, and for days 1 to 3 whether an answer came in time |

The same requests under each option, with limits of $500 on day 1 and $750 up to day 2, 3 and 4. The network must answer unless the case says that the issuer does.

| Case | Each day | Block, whatever is answered | Last days | Ended at once | **Ended at midnight** |
|---|---|---|---|---|---|
| Four silent days, each $200, $200, $200 | $1,600 | $600 | $600 | $600 | **$600** |
| Ten silent days, the same | $4,000 | $1,800 | $1,800 | $600 | **$1,800** |
| One day, four times $200, an answer in time after each | $400 | $400 | $400 | $800 | **$400** |
| Monday $200, $200, then an answer in time; Tuesday to Thursday silent, each $200, $200, $200 | $1,600 | $600 | $600 | $1,000 | **$1,000** |
| Day 1: $20. Day 4: four times $200. Day 5: three times $200 | $820 | $1,020 | $620 | $620 | **$1,020** |

The last row is what the choice gives up: room left over from quiet days is still there on day 4. Two days that touch can have $1,250 less one cent.

### 2. What are the figures?

| Option | Judgement |
|---|---|
| Rising every day: $500, $1,000, $1,500, $2,000 | A silent four days come to what version 6 allows, so the block would bound nothing |
| **One step up, then level: $500, $750, $750, $750; 5, 8, 8, 8 approvals** | The shape of the printed least numbers for debit cards. The figures are invented and are run parameters |

A limit may not fall from one day to the next. With $500 and then $300, an account that used $500 on day 1 would stand above its limit on day 2 without having done anything. A printed number for one region does fall, from 6 to 5 on day 4.

### 3. Is the late answer a record of its own?

| Option | Judgement |
|---|---|
| None, as in version 6 | Two answers to one request do not exist, and nothing can be claimed about them |
| Inside the request, which already says how late the issuer is | No new record, and nothing that can be lost, moved or stand on the other side of a restart (K2) |
| **A record addressed to the account, without a yes or a no** | The issuer's books decide when it is applied, as they do for a request. It can be lost, repeated, early, late and forged |
| A record addressed to the approval, decided at the next step | It also works after the step. The credit is not reserved in between, which is the one thing a late yes is good for |
| An answer record and a timer record that race | The order would still be fixed by the generator, where no test sees it. It needs a second log for answers under way (K4) |

### 4. Whose answer stands, and what does a late yes do?

The shop has acted on the network's answer and the issuer is liable for it. **The network's answer stands, always.** What is open is the issuer's credit. An account has $500 left; `P` is the late request, `Q` a later one, answered in time.

| Case | A late yes does nothing | It reserves always | It reserves always, and a reported refusal frees it | **It reserves where the network had approved** |
|---|---|---|---|---|
| `P` $200, yes from both. `Q` $400 before the report | approved, $100 over | refused, $300 left | refused, $300 left | **refused, $300 left** |
| `P` $250: network no, issuer yes. `Q` $400 the next day | approved | **refused** | approved, if the report came | **approved** |
| The same, the report lost | approved | refused for seven days | refused for seven days | **approved** |
| `P` $200, yes from both, the report lost. `Q` $450 on day 2, `P` charged on day 3 | approved, then $150 over | refused, $300 left | refused, $300 left | **refused, $300 left** |

The marked option is the only one without a wrong refusal (K1), and it keeps the gain of the first row. It rests on two facts that no text settles:

| Is the issuer told at once that its answer was late? | And what the network answered? | Then this option fits |
|---|---|---|
| no | — | The third. It believes in its own yes until a report corrects it. That takes a second code, for "network no, issuer yes", and a rule that frees the credit |
| yes | no | The first, or the third. It cannot tell a yes that stands from one that does not |
| yes | yes | **The fourth** |

### 5. Does anybody notice a report that never came?

| Option | Judgement |
|---|---|
| Nobody, as in version 6 | A lost report looks like one on its way, to the end of the run |
| At every midnight | No report can arrive while the issuer is unreachable. Every day of an outage would count, and say nothing new |
| **When a block ends**: number and sum of the network against what the issuer knows | The first moment at which a difference can mean something. For an issuer that answers every day it is every midnight |
| The same, and the issuer then reserves the credit | Bounds the harm. It also repairs the failure that the attack is after, up to four days late, when most purchases are posted |

A difference is counted once for the account and the block, and each approval that was not reported is marked. *Example:* the network approved $200 and $100, the report of the $200 is lost. The network has 2 and $300, the issuer 1 and $100: one break, one mark. When the report comes a day later, the hold opens and the mark stays.

### 6. What if a report names another amount?

| Option | Judgement |
|---|---|
| Its amount is not used, as in version 6 | $150 reported for $200: $200 is held, and nobody notices |
| **It has no effect** | $150 reported for $200: no hold, and the approval is marked when the block ends. The right report still works. The price: a damaged message costs the reservation until then |
| It counts and is marked | The issuer's operator has no bit for it |

### 7. Are refusals reported?

| Option | Judgement |
|---|---|
| No, as in version 6 | An issuer that would have said yes does not learn that the purchase did not take place |
| **Yes, with the same record** | It sets its bit on an approval that is already declined and changes nothing else. No byte. It is what makes the third option of element 4 possible, if the answer about the two facts asks for it |

## Selection

**The marked option of each table is rules version 17.** The rules are in `../rules/stand-in-complete-design.md`.

**Why these belong together.** Each makes a disagreement between two parties visible that version 6 excludes or hides: two answers, two sets of figures, two amounts. The block carries the network's counters over midnight, where ordinary barriers stand, so a program that loses them shows.

**What is given up**

- *The race in time.* Late is a number in the request. Two records never compete for being first.
- *A late answer after the next settlement step.* It has no effect. A mark on the approval could carry it.
- *A trace of a late no, and of a late yes to a refused request.* Neither changes a book.
- *The cause of a silence.* An issuer that is down and a request that was not delivered are one case. No balance could tell them apart.
- *A repair of a lost report.* The mark names what is missing, and nothing sends it again.
- *A block that is open when the range ends.* It is not compared.
- *Limits by kind of purchase*, another provider in the network's place, and a refusal by the network because of fraud on many cards.

**What would reopen the selection**

- *A specialist's answer on the two facts of element 4.* If the issuer is not told of its lateness, the third option takes the place of the fourth: code 13 is unused for it. If it learns only that it was late, the late answer loses its effect, and kind 17 and code 12 with it.
- *A text that gives the limits of a credit card in the United States,* or says that they do not add up over days. The figures are parameters; without a block, the daily limits of version 6 are right.
- *A text on how the two parties reconcile.*
