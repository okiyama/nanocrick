FIT TO BUILD ON

# Inspection of the version 3 text, `cc/v3-text` at 17de83e3

## Phase 1 (written before engine, world, proof and the other leaves were opened)

Read: `rules-design.md` §1, §1.1, §2, §3, §4, §5.6, §6, §7, §9, §10.3, §10.4, HR-30, HR-37, §13; `rules-specs.md`; `proof-design.md` §2.

### Values reproduced

`model/stated.py`: 2,956 of 2,956 stated values, at the first complete run, with no change of the model afterwards.

| Source | Values |
|---|---|
| 72 requirement lines with `R = 3` (AUTH-058 to 072, SETTLE-077 to 090, STMT-065 to 102 and 104 to 108), read by a parser from the lines themselves; plus STMT-039 and STMT-060 | 1,646 |
| design §10.4: first table 255 (numbers in parentheses and the word in "Outcome" included), second 114, third 180, sentences 66 | 615 |
| design §10.3: tables and sentences 487, end of each run 150, the `open_to_buy` rule 26 | 663 |
| the text lines of F0 and F22, character for character (4 in §10.3, 1 in proof §2; the 6 of STMT-106 to 108 are counted above) | 5 |
| §5.6 sentences 6, WIRE-138 and WIRE-148 2 | 8 |
| `R = 2` on the same payments | 19 |

Also what the text says of eight wrong programs (F2, F14 to F19, F21): each gives the number the text gives for it.
Invariants V1 to V25 at every CHECKPOINT of every example: 100 runs, 7,642 barriers, no violation. V22 is computed from the ingress and not from the slot. V19 shares its formula with the model, so it proves nothing about the formula; STMT-060 does.
The comparison can fail: a reach of 4 instead of 5 gives 91 disagreements, a highest number wrongly owed 30, a bit not cleared 121, a look back of 5 cycles 31, a minimum without the fee 78.

### Choices, silences

None that changes a byte of a slot, of egress or of the dead letters. What I had to settle myself:

1. §5.6 gives the meaning of the bits after a taken payment and no formula. The meaning decides every bit. My formula, for bit `k` and `q = m − 1 − k`: 0 if `q < 0`; 1 if `q >= payment_next`; 0 if `q = payment_next − 1`; else the old bit `payment_next − 2 − q`.
2. The page for the inspector does not list design §5.1 to §5.5. The model needs an opening, a decision and the two other legs; I took them from AUTH-001 to AUTH-047. (A gap of the page, not of the text.)

### Worked by hand

`own` = `payments_owed`; purchase 600,000, S0 minimum 6,000, due 24 January.

**T5, gaps of different age.** 0 taken: nothing below, owed none, next 1. 2 taken: below it 1 (never came: owed), 0 (had) → bit 0 = 1; next 3. 5 taken: below it 4, 3 (passed over: owed), 2 (highest until now: had), 1 (owed before: stays), 0 (had) → bits 0, 1, 3 = 1 + 2 + 8 = 11; next 6; window 1,000 + 2,000 + 4,000 = 7,000. 1: `6 − 2 − 1 = 3`, bit 3 is 1 → taken, 11 − 8 = 3, window 15,000. 4: bit 0 → 2, window 31,000. 3: bit 1 → 0, window 63,000. Balance 537,000; S1 minimum 5,370; not paid by 24 February: no earlier fee, lesser of 3,000 and 5,370 → 540,000. Text: the same.

**T3b, a payment lost.** 9 taken: 8, 7, 6, 5, 4 never came → 31, next 10, window 1,000. 16 taken: 15, 14, 13, 12, 11 → 31, next 17, window 3,000. 10 is six below 16 → lost, nothing changes. 13:00: balance 597,000. 25 January: 3,000 < 6,000, no earlier fee → 3,000, balance 600,000. S1: payments 3,000, fee 3,000, balance 600,000, minimum 6,000 + 3,000 = 9,000, flag 1. 25 February: 0 < 9,000, S1 has a fee → 4,100, balance 604,100. Text: the same.

**T6b, a late credit after the fee.** 1 taken: owed 1 (number 0), next 2; 13:00: balance 599,000. 25 January 00:00: 1,000 < 6,000 → mark, 3,000, balance 602,000; bit stays 1. 00:00:01: 0 is one below 1 → taken, window 6,000, owed 0. 01:00: balance 596,000, `cycle_payments` 7,000, mark and fee stay. S1: 7,000, 3,000, 596,000 (= 600,000 − 7,000 + 3,000), minimum 5,960 + 3,000 = 8,960, flag 1. 25 February: 4,100 → 600,100. Text: the same.

**T9b, two owed numbers.** 2 taken: 1 and 0 owed, −1, −2, −3 are no numbers → 3, next 3. 1: bit 0 → 2, window 4,000. 0: bit 1 → 0, window 6,000. T9a clears bit 1 first (value 1) and ends the same. 594,000; S1 minimum 5,940; end 597,000. Text: the same.

**T11, the last numbers.** 65,534 taken: next 65,535, the five below owed → 31. 65,533: bit 0 → 30. 65,529: `65,535 − 2 − 65,529 = 4`, bit 4 → 14. 65,528: would be bit 5 → lost. Text: the same.

### Own cases (`model/edges.py`)

The text decides each of them; the text's clause in parentheses.

| Case | Outcome in version 3 |
|---|---|
| 8, then 3, then 2 | 3 taken (five below), 2 lost (six below) (§5.6 "Five is a count of numbers") |
| the first payment has number 4 | owed 15: 3, 2, 1, 0; bit 4 would be −1 and is 0 (§4.4) |
| 0, 1, 3, 8, then 2, then 7 | 8 drops 2 from reach; 2 is lost although nothing else is wrong; 7 taken (§5.6 "never owed again") |
| 2; then 1 ten days later; then 0 after the close of 1 February; and the other order | each is credited by its own step; 0 after the close is on no earlier statement and counts for the due day of S1 (§6.5, SETTLE-093). The ledger ends with the same balance, the statements differ, as they should |
| 1 on 10 January, 0 on 26 February | S1 has fee 3,000; 25 February charges 4,100; the late 6,000 lowers the balance to 600,100 and undoes neither |
| 0, 9, then 0 again, 3 twice, 9 again | nothing after 9 changes the slot (AUTH-073, AUTH-074) |
| a lost number again with another amount | still lost |
| 65,529 and 65,534 of 99,999,999, 65,529 again, 65,530 | repeat has no effect, 65,530 taken; balance negative, minimum 0, no fee |
| all 65,535 numbers in one window, blocks of six backwards, 99,999,999 each | all taken, `payments_window` 6,553,499,934,465 < 2^43, the five bits beside it intact (§2.3) |
| payments to an account that is not open | taken and credited, bits kept (AUTH-054) |
| T6b with payment 0 before payment 1 | no fee, as §10.4 says |
| number 65,535; any payment at `R = 1` | dead letter, reason 11 |
| 1,500 random streams at `R` 1, 2, 3 with missing TICKs, late openings, barriers that are not clean, gaps and repeats (1,815 payments taken out of turn, 280 lost) | 403,227 barriers, no invariant violated; `R = 2` and `R = 3` equal in all 265 streams where §1, WIRE-145 or WIRE-146 says so |

## Phase 2 (engine, world, proof, decision, card-year-design, README)

No blocking finding. All line numbers are at 17de83e3; paths are below `docs/intent/gym/card-year/`.

### Blocking

None. No stated value that the model fails to reproduce, no place where I would expect two implementers to write different bytes, no contradiction that changes a byte, no changed meaning for version 1 or 2.

### Other findings, by weight

1. **`engine/engine-specs.md:7`, `world/world-specs.md:7`, `proof/proof-specs.md:3`; not in `rules/rules-specs.md:3`.** "A line that names several values of `R`, or none, is `[x]` only when it holds at every one it covers." The words "or none" are new against b5b6ad75. Taken by the letter, no line without a version may be `[x]` until version 3 is built (`decisions/regulation-z-gaps.md:123` says it is not), yet by a rough grep some 230 engine, 250 world and 810 proof lines are. The rules leaf kept the old sentence, so the leaves also differ. Corrected, in all four: "A line that names several rules versions is `[x]` only when it holds at every one of them. One that names none covers every version the program accepts today, and is checked again when a version is added."
2. **`engine/engine-specs.md:71`, ENGINE-OPS-030 `[x]`**: "... at the width of that field ..., which is 48 bits for `LEDGER.payments_window` where `R` is 2". It names no other version for the width, so a reader who greps this line for version 3 finds no width; the 43 bits stand in OPS-053 alone. No byte depends on it, since 65,535 payments cannot reach 2^43. Corrected: "... which for `LEDGER.payments_window` is 48 bits where `R` is 2 and 43 bits where `R` is 3 (`NC-GYM-CARD-ENGINE-OPS-053`) ...", with the marker that follows from finding 1.
3. **`proof/proof-specs.md:1041`, PROOF-1176**: "... its amount gone from the credited sums and the balances and its bit ... still 1, at a barrier before any due test has read that amount, a test shall require that the invariant checker reports V22 and no other invariant." The condition is not enough. T6b at the barrier of 2 February meets it, and there V19 is reported too, because the `minimum_due` of the statement that was cut fits the old balance (`model/proof_checks.py`; at 26 January V22 alone). Corrected: "... at a barrier before any due test has read that amount and before the cycle in which it was credited is closed ...".
4. **`rules/rules-design.md:30`**, row 3: "the credit of a payment that arrives after up to five higher payment numbers". It can be read as a count of payments that came: 10 after 16 alone has one higher number before it and is lost. §5.6 is exact, so no byte is in doubt for a reader of §5.6. Corrected: "the credit of an overtaken payment whose number is at most five below the highest". The same looseness: `world/world-design.md:33` "credits a payment that up to five higher payment numbers have overtaken", and `gym/card-year/README.md:185` "unless more than five numbers have overtaken it" (corrected: "unless its number is more than five below the highest").
5. **`proof/proof-design.md:1184`**: "In T7 and T8 the owed number is then known from the image alone." Also in T6a and T6b: at epoch 11 their image holds owed 1 and the late payment comes afterwards. Corrected: "In T6a, T6b, T7 and T8 ...".
6. **`decisions/regulation-z-gaps.md:131`**: "Versions 2 and 3 give equal tables only where each account's payment numbers come in order with none left out." It leaves out the late fee: a missed minimum with an amount above 0 gives other tables too. And "only" is too strong for a single table: in T4, with number 1 left out, the tables of both versions are equal again by 17 January. Corrected: "Versions 2 and 3 are sure to give equal tables only where each account's payment numbers come in order with none left out and no late fee is charged."
7. **`proof/proof-design.md:1604`** lists the suites that do not show the owed numbers. `kills` runs a version-3 stream, F0, but F0 has no payment, so no kill meets an image with an owed number; the stop and resume of T1 to T12 is no kill. Corrected, at the end of the row: "`kills` runs F0, which has no payment, so no kill meets a set bit either."
8. **`proof/proof-design.md:1345`**: "Owed numbers are forgotten when a payment is taken in turn | T5". "In turn" is nowhere defined. If it means `m = payment_next`, T5 does not see the mutant and T4 does; if it means every payment that is *taken* (§5.6), T5 sees it. Corrected: "Owed numbers are forgotten when a payment with a number at or above `payment_next` is taken".
9. **`decisions/regulation-z-gaps.md:119`**, row 7: "They are left out ... | versions 1 and 2, as they are". The statement of version 3 leaves out the same parts. Corrected: "every version".
10. **`rules/rules-specs.md:362`**, SETTLE-092 repeats what SETTLE-063 (line 359) says of `payment_next`. Harmless; drop it from one.

### The six questions

1. *Same content as the rules?* Yes, but for the findings above. Compared: byte 32 to 37 as one `u48`, 43 and 5 bits, `payment_next` at 38; `card.network` alone writes the bits, settlement keeps them; V21, V22, V24, V25; the fee's look back, cap and place in the step; the equality of versions 2 and 3; the effect of the mutation kinds 34 to 37 and 45.
2. *Does each line stand alone?* The new and changed version 3 lines do: each names field, byte or bits, version and condition, and has `shall` and an EARS opening. Exceptions: findings 2 and 3.
3. *Versions 1 and 2?* No changed meaning found in the diff b5b6ad75..17de83e3. WIRE-138 and AUTH-051 are narrowed to `R = 2`, with new lines for version 3.
4. *Regulation Z?* No sentence found that claims more than §8 of `card-year-design.md` supports. Every section cited is in the registry as opened and verified; the default amounts are called the card year's own everywhere.
5. *Markers and ids?* By script: 2,090 lines in the four files, no duplicate id, none removed; 60 new lines (31 rules, 6 engine, 2 world, 21 proof), all `[ ]`.
6. *The engine's description of the owed bits?* Transcribed from `engine/engine-design.md` §3.2 (`model/engine_formula.py`) and compared with the model after every payment of 62,783 sequences: all 32,768 of five numbers from 0 to 7, 30,000 random ones, some near 65,534, and the 15 cases T1 to T12. None differs.

### Also tried on the model (`model/proof_checks.py`): 12,576 of 12,576 agree

- The seven planted fees of proof §9.4 give V25 and nothing else, the planted statement of F2 V24 and nothing else.
- `wide-minimum` and `wide-amount`: every value of the table. `calendar-fees`: fees, minima and marks of all 112 accounts.
- Each of the five bits turned over, at every barrier of 40 random streams (12,200 images): V22 and nothing else (PROOF-1175).
- Ten of the wrong programs on payments out of turn, those of `card.network` and settlement that T1 to T10 name: the case named sees each at a barrier. My first version of one of them took "in turn" in the narrow sense and T5 missed it (finding 8). Not tried: the copy in the operator's memory, `R = 2` on P11, the two of the report, and the late-fee mutants but for those the rules text describes.

### Not read, not verified

- No Rust source, no test, not the oracle; nothing was built or run but my own Python. Whether today's program meets any `[x]` line is not looked at.
- Not the regulation, the court orders or any other source; only that the text stays within what the registry says was read.
- The parts of engine, world and proof without a mark of version 3 were read only where the diff touches them.
- Not checked by a run: that `fees` meets its fee floor and `hostile-fees` its own (this needs the generator), and the digests.
- `V19` in my checker shares the model's formula.
