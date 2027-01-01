---
parent: rules
prefix: NC-GYM-CARD-RULES-NUMBER
---

# rules — Card Numbers Resolved in Front of the Engine (rules version 21)

Parent: `rules-design.md`, which this document extends and whose terms it uses
Stands on: `entry-limits-design.md` (rules version 20) and the versions under it, most of all `tokens-design.md` (12)
Specs: `card-numbers-specs.md` (`NC-GYM-CARD-RULES-NUMBER`)
Examples: `card-numbers-examples.md`
Decision: `../decisions/card-numbers.md`
Models, streams and test vectors: `gym/card-year/third-model/card-numbers/`

## 1. Context

A shop does not know a cardholder's account. It sends the number that it was shown, and somebody finds the account behind it. In version 21 a request names a number and no account, and the card year finds the account in a list that grows while the stream runs: an opening brings the card's own number, an issue the number of a token or a virtual card.

The engine takes a slot by the id that a record carries, before any operator sees the record. So the account has to be found earlier, in the card year's own wrapper around its source. That wrapper is the **resolver**. Its list is the first thing that a run must bring back after a kill and that is not in the slot table. It is kept in a file, `numbers.bin`, and the savepoint says how much of the file counts.

Version 21 contains the versions before it. It adds one file to the run directory. It adds no record kind, slot, slot byte, response code or run parameter. "Version 21" as a mark means every run with `R >= 21`; below it neither list nor file exists.

| Word | Meaning |
|---|---|
| Number | 16 digits as in §3: the card's own, a token's or a virtual card's |
| Class | The second digit: 0 the card's own number, 1 and 2 its tokens, 3 its virtual card |
| Place | An account and a class. An account has four |
| Creation | An accepted `ACCOUNT_OPEN` or `CREDENTIAL`, an end included |
| Settled | Of a place: a creation for it has come. The first one decides for the whole run |
| Bound | Of a number: it leads to an account. It leads there for the whole run |
| Entry | The 32 bytes in `numbers.bin` for one settled place |
| Resolved record | What the engine is given for a record of the input |
| Tail | What `numbers.bin` holds beyond the committed length |

## 2. What the Engine Offers

Everything here can be done without a change to the engine. These are the places it rests on, under `crates/nanocrick-core/src/`:

| Question | Answer | Where |
|---|---|---|
| Where can a wrapper resolve a number before the slot is looked up? | In `Source::pull`. The first stage calls it, validates what it gets, and only then does an operator stage take the slot of `domain_id`. `Source` is a public trait, and the card year wraps its source already (`gym/card-year/src/run/assemble/addressed.rs`) | `pipeline/exec.rs:333` the pull, `:355` the validation; `pipeline/mod.rs:331-347` the slot; `:377` the trait |
| How is a second file durable before the pull that ends with a CHECKPOINT returns? | The wrapper writes and syncs inside `pull`, and returns nothing behind the CHECKPOINT in that call. The engine asks for no more; its ingress adapter does the same | `NC-CORE-RT-074`; `crates/nanocrick-ingress/src/engine.rs:310-325` |
| Where in the savepoint is the committed length? | In the header field `slab_write_offset`, bytes 104 to 111. The engine reads `sidecar_offset()` once for each valid CHECKPOINT, before its next pull, and the commit of that CHECKPOINT writes the value | `pipeline/exec.rs:380`, `:512`; `savepoint.rs:326` |
| What does a restart do to cut the file? | It selects an image, looks at the record before its offset, cuts both sinks and calls `restore_sidecar(slab_write_offset)`, or 0 without an image. The first pull comes after that. The wrapper cuts | `pipeline/exec.rs:699-701`; `pipeline/mod.rs:396` |

The card year's source commits the length 0 at every version below 21.

**Three habits of the engine that the resolver has to know.**

- The file source does not stop at a CHECKPOINT. The resolver therefore *holds back* what the inner source gave it behind one, and hands it on in the next pull.
- Before `restore_sidecar` the engine seeks to the record in front of the offset, pulls it to compare it with the image, and seeks to the offset (`restore.rs:23`). The resolver gives that record as it comes and touches neither list nor file until `restore_sidecar`. The target of the last `seek` is the index of the first record that counts.
- A source is never told whether a commit succeeded. The resolver writes ahead of the commit, and a kill between the two leaves a tail.

**One name is new:** `CARD-E-NUMBERS`, the refusal of a start with a `numbers.bin` that is too short or damaged (`../engine/engine-design.md` §25.5).

## 3. The Number

`9 C IIIII AAAAAAAA K`, as in `tokens-design.md` §2, with two differences:

| Digits | Field | Version 12 | Version 21 |
|---|---|---|---|
| 2 | class | 1, 2, 3 | 0, 1, 2, 3: the card's own number exists |
| 8 to 15 | eight digits | the account within its issuer | drawn at random; they mean nothing |

The issuer stays readable, `1 + a mod I`, as the first digits of a real card number are. So does the class. The check digit is computed as before. That a number contains its account is no longer tested, because it does not; what takes the place of that test is the list.

**What is tested of a creation:** the class fits the record, the issuer is that of the account, the check digit is right. The eight digits may be any, and the test does not look at whether the number is new.

**The bound.** The rule that a last account may not need a ninth digit stays (`TOKEN-002`), though nothing here is computed from the account. One class of one issuer has 100,000,000 numbers, and two accounts of one issuer collide when the same eight digits are drawn for the same class. With `m` accounts at an issuer about `m² / 200,000,000` pairs are expected in each class: 0.0003 for 250 accounts, 0.08 for 4,000, 50 for 100,000. The generator therefore draws again until a number is free (`../world/world-design.md` §29.3). The rules do not rely on it: §4 says what the second creation of a number does.

## 4. The List

An account has four places. The first creation for a place settles it, and nothing changes that later.

| The first creation for a place | The number |
|---|---|
| `ACCOUNT_OPEN`, or a `CREDENTIAL` that issues | is bound to the account, unless it is bound already |
| the same, with a number that an earlier creation bound | stays where it is; this place is settled without a number |
| a `CREDENTIAL` that ends | is not bound: an end gives nobody a number |

And what comes later:

| What comes | What it does to the list |
|---|---|
| A second opening, issue or end for a settled place, with the same number or another | nothing |
| An end for a place that has a number | nothing: the number stays bound and leads to the account, which refuses it with 9 |
| A record that is rejected | nothing: the place stays free for a valid one (N08) |
| Anything behind an accepted END_OF_STREAM | nothing |

So the list is a function of the records before the current one, in their order. No slot, no settlement step, no batch and no partition enters into it.

**Why the first and not the last.** The account does the same: a second opening and a second issue change nothing there (`tokens-design.md` §4.2). Were the later number bound, a request with it would find an account whose word says something else.

**An end speaks of the place.** A `CREDENTIAL` that ends a token names the account and a number. Only the class of that number decides which of the three words ends, so an end with other digits ends the token all the same (N06). Up to version 20 there is one number to a place, and the question does not arise.

**One number for two accounts** (N07). The second account's word becomes active and its number leads to the first account. Whoever uses it charges the first. Nothing in the slot table shows it; the entry without a number does, and no real issuer would let it come to that.

### 4.1 One test, asked twice

A `CREDENTIAL` was judged once, by `card.edge`. Now the resolver must know whether a creation will be accepted before the edge has seen it. Both call one function. It reads the record and the run constants and nothing else, so two calls on the same bytes cannot differ. Nor can anything stand between them:

- The resolver changes no byte of an `ACCOUNT_OPEN` or a `CREDENTIAL`.
- The engine's own checks, CRC, status, reserved fields, layout and range of the slot, come first in both. The resolver makes them with the engine's public function (`crates/nanocrick-core/src/validate.rs:51`).
- Of the operators only `card.edge` rejects. What passes it is accepted.
- What a stream says after an accepted END_OF_STREAM is handled by neither.

What one function cannot give is a second opinion: when it is wrong, both are wrong together. That is the oracle's part, which has the rule written a second time, and the part of N08 and N19.

## 5. The Request

### 5.1 The record as it comes

| Record byte | Field | On an `AUTH_DECIDE` and an `AUTH_RECORD` |
|---|---|---|
| 16 | `domain_id` | 0 |
| 32 | `secondary_value` | the number, also for a request by the card itself |
| 64 | `account_slot` | 0 |
| 68 | `approval_slot` | the request number, 0 to `N − 1` |

All else is as at version 20. The request number is still said by the stream. No merchant knows it; it stands for the place that a real network gives a request by its own trace number.

### 5.2 The swap

For a leg that passes the engine's checks and carries a CRC:

1. When the number is bound, no account is named (`domain_id` and `account_slot` 0) and the request number is below `N`, the resolver writes `domain_id`, `account_slot` and `approval_slot`, and computes the CRC again.
2. Otherwise, when `domain_id` is not 0, it writes 0 there and computes the CRC again.
3. Otherwise it changes nothing.

Slot 0 is WORLD, and `card.edge` rejects a leg that addresses it. So after 2 and 3 the request is a dead letter with reason 11.

*Why `domain_id` is taken away.* `card.edge` sees only what the resolver gives it. A request that named its account in full would look like a resolved one. With 0 it cannot.

A leg that fails one of the engine's checks passes as it is, and the engine dead-letters it with its own reason. A leg without a CRC passes as it is too, and the edge rejects it (`WIRE-068`).

### 5.3 What becomes of a request

| The number | The request |
|---|---|
| nobody's: never created, created later in the stream, a wrong check digit, 0 | dead letter without an account, no answer |
| bound, and the leg is malformed or refused for its presentation | dead letter with its account, no answer |
| bound, ended or used in the wrong place | is answered with 9; a virtual card whose issuer is late with 7, good or not (`TOKEN-040`) |
| bound, of an account that is not open | is answered with 3 in time. Only a token or a virtual card can be such a number: the card's own comes with the opening (N03) |
| bound, and good on its account | is decided as at version 20, and dropped where it is out of reach (`entry-limits-design.md` §2.4) |

The rows stand in the order in which they are asked. **The number comes first, the evidence value second.** The resolver finds the account in front of the engine, and `card.edge` computes the value from the resolved record. Without an account there is nothing to compute it from, so a request whose number is nobody's fails for its number, whatever value it carries. Both end as a dead letter with reason 11 and operator index 0 (`NUMBER-022`, `NUMBER-050`). What tells them apart is `domain_id`: 0 when the number led nowhere, the account or its approval when it did.

**A number that nobody has gets no answer.** There is no account, so there is no approval slot in which an answer could stand, and no request limit that the attempt could use up. It spends no request number either: the number `n` is still free, and `network_next` stays where it is. A request that is refused for its presentation leaves as little on the account that it found. A real issuer answers "invalid card number", and a merchant is then forbidden to send the same purchase with that number again (§13). The card year leaves that out.

**A token or a virtual card that was never issued** is answered at the versions 12 to 20 with 9, a virtual card whose issuer is late with 7, and counted. At version 21 it is one of the numbers that nobody has. 9 now means: ended, or in the wrong place. So a sender without the key learns more by claiming than before: for a device wallet token that was issued he gets 9, and for one that nobody has he gets silence. He sees that the token exists. He still cannot use it. It is the same with every other number: any answer shows that it was issued, for a virtual card also the 7 of a late issuer. What the code shows beyond that is as in `tokens-design.md` §5.3.

**Sixteen in a row.** A request that finds no account, and one that is refused for its presentation, take a number of the stream and never reach `network_next`. When sixteen or more of them stand between two requests that the network sees, a later request without a proof is out of reach and is dropped, until one with a proof comes (`entry-limits-design.md` §2.4). It is the price that sixteen lost requests have there, and here they need not be lost on the way: sixteen tries with a number that is not issued yet do the same. The dead letters of the resolver and of `card.edge` count for nothing in it.

**The two legs are resolved one by one.** When their numbers differ, one can find its account and the other not, or another one. The first case leaves an approval without a record leg, which settlement counts as a break after its window (N11). No well-formed stream has it.

**A chip that sends another's number.** The evidence value covers the account, and it is judged after the swap. A value made for the holder's own account is wrong for the one that the number led to, so the request is a dead letter, with the account that it found and without a trace on it. A typed number has nothing that could contradict it (N09).

### 5.4 What goes out

Egress and dead letters repeated the input record. For the two kinds of leg they now repeat the resolved record:

| Where it goes | What it carries |
|---|---|
| Egress | the number **and** the account, with the approval slot |
| Dead letter of a leg with a number that nobody has | the number, no account: the record as it came |
| Dead letter of a leg that named an account | the number, `domain_id` 0, and what stood in `account_slot` and `approval_slot` |
| Dead letter of a resolved leg that the edge rejects for its form or its presentation | the number and the account |
| Dead letter of a leg that fails one of the engine's checks | the record as it came |

So a reader of the dead letters sees by `domain_id` whether a request found its account. Where it did, the fault is in the leg, and the evidence value can be computed again from the dead letter. Whether one with `domain_id` 0 named an account is seen in the input, and for `account_slot` in the dead letter too.

## 6. The File and the Restart

### 6.1 An entry

`numbers.bin` holds one entry for each settled place, in the order of the input:

| Bytes | Field |
|---|---|
| `0..8` | the number of the creation |
| `8..12` | the account slot |
| `12` | the class |
| `13` | 1 when the number was bound, 0 when the place was settled without one |
| `14..16` | 0 |
| `16..24` | the index of the creation in the input, counted from 0 over all records |
| `24..28` | CRC-32 over `RUN_TAG`, the place of the entry in the file, and bytes `0..24` |
| `28..32` | 0 |

`RUN_TAG` and the place are in the checksum and not in the entry. A file of another run and two entries that changed places are found that way, and cost no bytes. A file of another input with the *same* `RUN_TAG` is not found: `RUN_TAG` is all that a run knows of its stream inside the savepoint too.

**The file is bounded.** It has at most four entries for each account, `128 × A` bytes. A request adds none, whatever number it carries, so a flood of unknown numbers cannot make it grow (N13).

### 6.2 When it is written

New entries are gathered in memory. In the pull that ends with a CHECKPOINT they are written with one call and synced before the pull returns; when there are none, no call is made. The length that the savepoint commits is the length after them. Memory for them is bounded as the file is.

### 6.3 What a restart does

`restore_sidecar` gives the committed length. The resolver then reads every entry up to that length, compares its checksum, and rebuilds places and numbers. After that it cuts the file to the length and syncs it. At length 0 it begins with an empty file.

It also has to know the index of the next record, which the next entry will hold: the offset of the image, and not 0 (`../engine/engine-design.md` §25.3).

| What it finds | What it does | Why |
|---|---|---|
| The file is longer than the committed length: whole entries, or a torn one | cuts it | they were written for a commit that did not come |
| It is as long as the committed length | goes on | |
| It is shorter, or gone | refuses the start | entries that a commit counted are lost |
| An entry's checksum is wrong | refuses the start | damaged, exchanged, or of another run |
| The length is no multiple of 32 or above `128 × A` | refuses the start | no run writes it |
| The older of the two images was chosen | cuts to its shorter length | the entries behind it come again |

Entries are only appended. So the file that belongs to an older image is always the beginning of the file that belongs to a newer one, and the same file serves both.

### 6.4 Every order of the steps

`E` stands for an entry, between the creation `C` and the CHECKPOINT `P` behind it. Before the kill the last commit was that of an earlier CHECKPOINT.

| The kill falls | On disk | After the restart |
|---|---|---|
| after `C` was handed on, before `E` was written | the old file | `C` comes again and writes `E` |
| while `E` is written | a torn tail | cut; `C` writes `E` again |
| after `E` was written, before it was synced | the whole tail. A kill keeps it, a power cut may not | cut, if it is there |
| after the sync, before the table was committed | the whole tail | cut. **Without the cut the list holds a number whose creation is still to come** |
| while the image is written | the whole tail, and an image that is not valid | the other image is chosen, and its length |
| after the commit | `E`, counted | the list has `E` |
| after the next creation was handed on | `E`, counted | the same |

What must agree is always the same: the oracle, which has the list from the input and no file, says for every request what its account is. A list that is wrong after a restart shows in three ways:

- **It has too little:** requests become dead letters that should not.
- **It has too much:** a request that stands before the creation of its number, both behind the last commit, is approved and should be a dead letter (N15). Nothing else shows a file that was never cut. The replay creates the same entries once more, and in most streams a request comes long after its creation.
- **It is one entry off:** another account is charged.

An entry for an account whose `ACCOUNT_OPEN` was never committed is the second case. The entry is behind the committed length, because both belong to the same interval, so it is cut with the rest.

## 7. The Versions Under This One

### 7.1 The twin

Every resolved record of version 21 has a *twin* in version 20: the record that says the same there (`NUMBER-027`). It carries the number that version 20 computes for the account and the class, or 0 when the number is the card's own, and an evidence value that is as right or as wrong. What version 21 does with a resolved record is what version 20 does with its twin (`NUMBER-028`). In the slot table nothing tells the two versions apart (`NUMBER-004`).

This one rule carries the versions under it. Limits, stand-in over days, presentation, limits by entry method, tokens, holds, cycles, interest and late fees read a record behind the resolver and find there what they always found. Where the versions 12 to 20 say "carries no number" or "by the card itself", version 21 reads "carries the card's own number".

### 7.2 What changes in tokens

The worked examples of version 12, played again with drawn numbers and with an opening that brings the card's own:

| Example | At version 21 |
|---|---|
| T04, T05, T07, T18, T28, T35 | A request with a number that was never issued, or not yet, becomes a dead letter, where version 12 answered 9. It takes no log entry and no place in the request limit, and its request number stays free. In T28 the good request that the limit refused is approved |
| T09 | The request with a number that was never issued has a wrong value as well. It is a dead letter in both versions, here without an account |
| T27 | The one row with a second token that was never issued; the rest as it is |
| T34 | The virtual card's number no longer gives the account away. The request by the card itself still passes when its sender knows the card's own number. With the virtual card alone he cannot find it (N10) |
| T06, T11 to T17, T19 to T26, T30 to T33, T01 to T03, T08, T10 | as they are |
| T29, T36 to T40 | tables of forms, parameters and bytes: N18, N19, N21 and N22 have their place |

T35, where the two legs carry different numbers, has another end: at the versions 12 to 20 both named the account and only the first number counted. N11 has the two cases that are possible now.

### 7.3 The invariants of the versions under this one

They are judged on resolved records. "Its number" of a token or a virtual card is any number of that class on a leg that was resolved to the account. V13, VT1 to VT7, VE1 to VE9 and the rest hold unchanged.

## 8. Invariants

Beside those of version 20. "The file" is `numbers.bin` up to the committed length.

| | Holds | Needs |
|---|---|---|
| **VN1** | Each entry has its form, its checksum, a number that fits its account and class, and an index above that of the one before. No place stands twice, no bound number twice. The length is a multiple of 32 and at most `128 × A` | the file |
| **VN2** | An account is open exactly when its own number's place has an entry. A word is not "never issued" exactly when its place has one. A word without a kind, which an end settled, has an entry without a number | the file, one table |
| **VN3** | The file is the one that the input gives | the file, ingress |
| **VN4** | Each egress record names the account to which its number is bound, and an approval of that account | the file, egress |
| **VN5** | A leg is a dead letter without an account exactly when its number was not bound by the records before it, or it named an account, or its request number is not below `N`. No opening or `CREDENTIAL` was accepted with a number that does not fit it, and none was refused that has nothing wrong. A leg that the engine's own checks refused is in the dead letters as it came, and any other differs there from the record as it came in the four fields of the resolver alone | ingress, dead letters |
| **VN6** | From one barrier to a later one the file only grows, and its beginning stays | two files |

*What they miss.* VN2 sees an entry too many or too few, but not one with the wrong digits: that takes the input (VN3) or an egress record (VN4). None sees a wrong account when the number has not been used, unless the input is at hand.

## 9. What No Check Can See

- **What still names the account.** Clearings, reversals, refunds, advices, late answers, payments, openings, issues and limits name it by slot. A clearing under a wrong slot is posted to that account, as in every version, and no number contradicts it (N12).
- **The numbers are not secret.** The input holds each beside its account, on the record that creates it, and so do egress and the file. What the version tests is that the account is found, not that it is hidden.
- **Who typed the number.** A typed or stored number charges whoever it leads to.
- **How often a number was tried.** There is no counter and no limit for one number, and none for unknown ones. An operator is given one slot, that of the account (`docs/intent/core/abi/abi-design.md` §9).
- **A creation that is missing.** Its number is one that nobody has. The dead letters show that a number led nowhere, not whether it should have.
- **One number for two accounts.** The entry without a number shows it to whoever looks. No record is dead-lettered and no code is given.
- **A file and an image exchanged together** for those of another run with the same `RUN_TAG`.

## 10. Well-Formed Streams

Beside what version 20 asks:

- Every account is opened with its own number. A number is created once, for one place, and the end of a place carries the number of its issue.
- No leg names an account, and every number on one has its form.
- A request may carry a number that nobody has, or that is created later. A year has such requests, and the manifest says how many (`../world/world-design.md` §29.4).

A stream may hold sixteen or more requests in a row that never reach `network_next` (§5.3), and the next one without a proof is then out of reach. That is no fault of the stream.

No line, example or invariant depends on any of this.

## 11. The Version of a Run

A manifest names 21 like any other version. A run with `R = 21` takes the parameters of version 20. No version has one of the numbers 14 to 16, 18 and 19, and a manifest that names one is refused, as is one that names 22.

**No year changes into version 21, or out of it,** though `slot_count` would allow it. `--apply-rules` with 21 for the image of a run at another version is refused with `CARD-E-VERSION`, and so is any other version for an image of version 21.

- *Into it:* an account that was opened before the change has no number, and its opening does not come again. Every request with its card would be a dead letter. Requests that stand in the input behind the change name their account, and are dead letters too.
- *The rule that would allow it:* at the change every open account is given the number that version 20 would compute, `d = a div I` and class 0, and every word that is not "never issued" its own of that kind. The list could then be built from the table alone. The entries would need an index that no creation has, and those numbers would show their account. Nothing asks for it; this is what it would cost.
- *Out of it:* the lower version tests that a number contains its account, and no drawn one does.

## 12. Cost

No figure is stated here, because none was measured. What there is to measure:

- *Each leg:* one look into the list, one CRC to compare, one to compute, and four fields to write. A request has two legs. The comparison repeats one that the engine makes again.
- *Each barrier with a creation before it:* one write and one sync more. A barrier without one costs nothing more.
- *A restart:* one read of the file, one checksum for each entry, one insertion for each number.
- *Memory:* the list, at most four numbers and four places to an account, and the held-back rest of one batch.

The runs to compare are the same year at version 20 and its twin at 21: once with every creation before the first request, once with creations in every interval.

## 13. Sources and Departures

One text, read as text; the tree keeps no copy. It speaks of programs that members join, and this document takes none of its numbers.

| Text | How it was read | What it carries | Used for |
|---|---|---|---|
| Transaction Processing Rules of one card network, 9 June 2026: section "Card-Not-Present Transaction Declines and Resubmissions", and rule 2.7.1 | both read | The answer "invalid card number" exists, and forbids the merchant to send that purchase with that number again | §5.3 |
| The same, Appendix C | searched, the passages on tokens read | The network's service turns a token into the card number and validates its cryptogram | That a party in the middle keeps the list |
| The framework in which the card networks describe tokens | not opened | — | — |

**Where this version departs from life.** All in one place:

| In life | Here |
|---|---|
| A number that nobody has is answered with "invalid card number", value 14 in the section on declined purchases without a card | it is a dead letter without an answer (HR-N5) |
| The network keeps tokens, the issuer its own card numbers | one list keeps both, in front of either |
| The first digits belong to a network | 9, which belongs to none (HR-T1) |
| A lost card gets another number | a number is never replaced (HR-N3) |
| A request carries no number of its own that says which one it is on its account | it carries the request number |
| Two accounts with one number cannot exist | the first keeps it, and nobody is told (HR-N4) |

## 14. What Later Areas Take from Here

| Area | What it finds, and what it needs |
|---|---|
| Accounts opened during the year | An opening brings the card's own number wherever it stands in the stream. The list, the file and the restart do not ask when |
| An account that changes | **A number is never replaced.** A lost or stolen card that goes on under another number would need a fifth place, or a place that can be settled again, and with it an entry that ends an earlier one. That is left out for good. A block that stops an account works on the account and needs nothing here |
| Limits by the way a card was presented | They are those of version 20 (`entry-limits-design.md`). Their counters stand on the account's slot, and they read resolved records |
| A second party before the network (acquirers) | It has to say whether it stands in front of the resolver or behind it. In front, it knows a number and no account |
| Kinds of authorization | Clearings, reversals and late answers name the approval. Any that name a request by its number need the rule of §5.2 for their kind |
| A converter from real message formats, outside the versions | The natural place for the layouts of real card numbers: it would turn such a layout into a number of this one. Real card numbers are never used, there or here |

## 15. House Rules

No public text that was read gives a value for any of these.

| | Rule | Value |
|---|---|---|
| HR-N1 | Eight drawn digits, readable issuer and class | §3 |
| HR-N2 | The opening brings the card's own number, in `secondary_value` | §4 |
| HR-N3 | The first creation settles a place for the whole run | §4 |
| HR-N4 | A number that is bound stays with its account; the second creation settles its place without one | §4 |
| HR-N5 | A request with a number that nobody has is a dead letter | §5.3 |
| HR-N6 | A request that names an account is a dead letter | §5.2 |
| HR-N7 | An end speaks of the place, whatever digits it carries | §4 |
| HR-N8 | The entry, its checksum and the bound of four to an account | §6.1 |

## 16. Decisions & Alternatives

The main choices are in `../decisions/card-numbers.md`. This table has those made here.

| Decision | Chosen | Rejected | Why |
|---|---|---|---|
| **The entry of an end** | An entry without a number | No entry | A restart would find the place free, and an issue that comes after it would bind a number which the account does not know (N05) |
| **A creation with a bound number** | Its place is settled, with an entry | It leaves no trace | The account's word becomes active by it. VN2 could not compare list and table |
| **A creation with a bound number, 2** | Accepted | A dead letter | `card.edge` reads one record. It would need the list, or the resolver a way to reject |
| **A request that names an account** | `domain_id` becomes 0 | The account that it names is used | The list would then be optional, and a run without one would pass |
| **`account_slot` on a request that names one** | Stays in the dead letter | Becomes 0 as well | One field is enough to make it a dead letter, and the rest says what its sender wrote |
| **When entries are written** | At a CHECKPOINT | With each creation | One sync for a barrier instead of one for a number. A tail is then left only between the write and the commit; the attack aims there |
| **A file that is too short** | Refused | Rebuilt from the input | A damaged run should say so. The input is at hand here, but a source that cannot be read twice has none |
| **A count of the accounts against the length of the file, at a start** | Left to VN2 | One pass over the table before every start | A program that miscounts is found at every barrier by VN2. A file that was damaged, cut or exchanged fails its length or a checksum. What would be left is a file and an image of two inputs with one `RUN_TAG`, and nothing else in a start looks for that (§9) |
| **The checksum** | With `RUN_TAG` and place | Over the entry alone | Exchanged entries and a file of another run would pass |
| **The index of the creation** | In the entry | Left out | It ties an entry to one record, which lets a checker without the oracle look it up |
| **The class of an own number** | 0, and no longer another way to write "none" | `secondary_value` 0 stays the card itself | A request without a number has no account |

## 17. Forks Taken, for Julian

For a reader who does not know the project: the card year is a simulation of US credit card accounts with invented data, banks and cards. Two independent programs compute the same year, one of them is killed at random, and the results are compared byte for byte. Rules come in numbered versions, and an old version never changes. Reversing a choice means another version. The four main questions are in `../decisions/card-numbers.md`; these are the smaller ones where the text could have gone another way.

**1. A second issue for the same token, with another number: which number counts?**
The first, for the whole year. *Case:* a phone token …8346 is issued on 31 December. On 1 January the issuer sends the issue again, now with …2128. A tap with …8346 is approved, one with …2128 is set aside unanswered. *Rests on:* `tokens-design.md`, where the second issue changes nothing on the account. *The other answer:* the newer number replaces the older. *Cost to reverse:* moderate, a new version: the file then needs entries that cancel earlier ones.

**2. The end of a token names another number than the issue did: does it end the token?**
Yes. *Case:* …8346 is issued, and an end comes for account 0, first token, with …2128. The token is ended. *Rests on:* the end names the account and which of its tokens is meant; to compare the digits as well would need the list where the account is decided. *The other answer:* the end is ignored. *Between the two:* the end counts, and the summary of a run says how many ends named another number than the issue. *Cost to reverse:* small, one test in the resolver, but then an end may be lost without anybody noticing.

**3. The same number is given to two accounts: who keeps it?**
The first. *Case:* …4955 belongs to account 0, and an issue gives it to account 4 too. A purchase of 20.00 by the holder of account 4 is charged to account 0 (N07). *Rests on:* a house rule; a real issuer never gives out one number twice. The generator never does it, so only an attack shows it, and it is to be read as one. *The other answer:* the second issue is rejected. *Cost to reverse:* moderate: the program that rejects records does not see the list today.

**4. A request with an unknown number: does it use up anything?**
No. *Case:* a cardholder allows 2 requests a month. A stranger tries 50 numbers that do not exist. The cardholder still has 2. At the versions 12 to 20 a try with a token that was never issued counts against the account it named. *Rests on:* there is no account to count on. *What an answer would need:* a place that remembers it, since a repeated request has to get the same answer; an operator that owns that place, since `card.edge` can only reject and owns no byte; the response code 14; and an exception to V17, which counts egress against approvals. A request with a wrong evidence value ends in the same way, as a dead letter that uses up nothing. A declined request leaves no egress either, but its account remembers it; of the stranger's tries only the dead letters are left, and nothing counts them by number. *Cost to reverse:* large.

**5. A `numbers.bin` that is too short: refuse, or build it again from the input?**
Refuse. *Rests on:* the way the run treats an output file that is too short. *Cost to reverse:* small, and no result of a year changes.

## 18. Specification Map

| Section | Lines of `NUMBER` |
|---|---|
| §3, §11, parameters and versions | 001 accepted parameters, 002 refused ones, 003 slots, 036 below version 21 |
| §3, the number | 005 its form, 006 known numbers, 007 a malformed opening, 008 a known opening, 009 an opening accepted, 010 a malformed `CREDENTIAL`, 011 every other kind |
| §4, the list | 012 a place is settled, 013 a number is bound, 014 one that is bound already, 015 an end, 016 what changes nothing, 017 only the records before |
| §5.1, §5.2, the swap | 018 resolved, 019 an account named, 020 as it came, 021 after the end of the stream, 026 a known request |
| §5.3, what becomes of it | 022 a dead letter for its number, 050 for its presentation, 023 accepted, 025 the evidence value |
| §5.4, what goes out | 024 egress |
| §6, the file | 030 the entry, 031 the checksum, 032 one for each settled place, 033 the bound, 034 a known entry, 035 rebuilt from the file |
| §7, the versions under this one | 004 the twin stream, 027 the twin, 028 what a record does, 029 a creation that comes too late |
| §8, invariants | 037 VN1, 038 VN2, 039 VN3, 040 VN4, 041 and 042 and 048 and 049 VN5, 043 VN6 |
| §8, the checker | 044 what it needs, 045 below version 21, 046 what it reports, 047 the older invariants |

What the resolver does with files and calls is in `../engine/engine-design.md` §25.

## 19. Open Questions

1. Whether a number that nobody has should be answered (§5.3). It would take a response code and a slot for the answers to strangers.
2. Whether a second creation of a bound number should be reported at the end of a run. It is a fault of the issuer's program, and today only the file shows it.
