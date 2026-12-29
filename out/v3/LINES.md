# Lines, code and tests that the two fold-ins touch

Prefixes are shortened: RULES-, ENGINE-, WORLD-, PROOF- stand after `NC-GYM-CARD-`. Line texts were read at `origin/cc/m-a6` (`cea9fd6d`), code at the line (`0a9ee75c`) and the merged scratch tree.

## A. An overtaken payment is credited

### Requirement lines

| Line | Today | What must happen |
|---|---|---|
| RULES-AUTH-051 | a number below `payment_next` changes nothing, "whether or not that number was ever taken" | narrow to `R = 2`; new lines for `R >= 3` |
| RULES-AUTH-049, 050 | taken when `m >= payment_next` | stay; new line for the shift of the owed bits on a take |
| RULES-AUTH-053 | two numbers in one window, also "5, 3 and 4 add only that of 5" | that clause for `R = 2` only |
| RULES-AUTH-048 | a `PAYMENT` changes bytes 32 to 39 | stays |
| RULES-WIRE-104, 138 | `payments_window` is a `u48` at byte 32 | at `R >= 3` 43 bits, and `payments_owed` in bits 43 to 47; `R = 2` unchanged |
| RULES-WIRE-126 | window within 0 to 65,535 x 99,999,999 | stays, for the 43-bit value; it holds because a number is credited at most once |
| RULES-WIRE-145, 146 | `R` 2 and 3 give equal bytes on any stream without a mark, or with amounts 0 | false once an overtaken payment is credited, and already when a number is left out (the owed bits differ); add "and no payment of the stream has a number other than one more than the payment before it of its account" |
| RULES-WIRE-147 | fee bytes are 0 at `R` 1 and 2 | stays |
| RULES-SETTLE-060, 061, 064 | credit `payments_window` | the 43-bit value at `R >= 3` |
| RULES-SETTLE-062 | window set to 0 after the credit | the 43 bits; new line: `payments_owed` is unchanged by a step |
| RULES-SETTLE-058, 063 | nothing to do when the window is 0; `payment_next` kept | read again; 058 must mean the 43 bits |
| RULES-INV-013 | reserved bytes | stays; bits 43 to 47 at `R = 2` are held at 0 by WIRE-126, not by this line |
| RULES-INV-032 (V21) | window 0 at a clean barrier | the 43 bits |
| RULES-INV-033 (V22) | "taken" is a number above all before it | at `R >= 3` also a number credited late; add that `payments_owed` equals what the stream implies |
| ENGINE-OPS-030, 045, 048 | 48-bit wrapping; 43 payments; a checkpoint keeps the window | 030 for the 43 bits at `R >= 3`; 048 also `payments_owed` |
| ENGINE-TICK-020, 021 | the credit | the 43-bit value; new line for owed bits over a step |
| PROOF-583 | "waiting" is the sum of `payments_window` | the 43 bits |
| PROOF-1081, 1082 | F8 and P0 at versions 2 and 3 | stay: both have payments in order only |
| WORLD-362, 363 | equal streams at versions 2 and 3 | stay: a stream does not depend on the rule |

New lines, estimated: RULES 6 to 8 (shift on a take, late credit, repeat of a credited number, beyond five, before the first number, owed bits over a step), ENGINE 2, PROOF 3 to 4 (V22's new half, mutants, the floor in `hostile-fees`).

### Rules design

`rules-design.md` §1 (versions 2 and 3 equal), §2.3 (width), §4.4 (LEDGER layout), §5.6 (the table and the sentence on 5, 3, 4), §6.5 (credit), §7 (V21, V22), §9 (a well-formed stream leaves the bits 0, by the world's W17), §10.3 (examples), §11 (house rule: five), §13 (12 CFR 1026.10(a)), §15 (rows "Telling payments apart", "Bytes a payment writes", "Width of the window's sum"), §16 item 3. HR-30 says that a lower number has no effect.
Also `world-design.md` §8.3 (text on payment numbers), `engine-design.md` §5 (48-bit field), `proof-design.md` §8, §9.3, §11.2, §13.2, and after the port `decisions/regulation-z-gaps.md`.

### Code

| File | Place | Change |
|---|---|---|
| `gym/card-year/src/wire/layout.rs` | `payments_window`, `set_payments_window`, field table | version-aware 43-bit value and a `payments_owed` accessor. The field table goes by bytes and byte 37 holds bits of both, so `byte_name` cannot tell them apart |
| `gym/card-year/src/ops/network.rs:39` | `take_in` | shift on a take, late credit; needs the rules version, which the operator has |
| `gym/card-year/src/settle/settlement.rs:275` | `credit_payments` | today reads all 48 bits as money and writes 0. At version 3 this would credit 2^43 cents per owed bit and lose the bits |
| `gym/card-year/src/proof/check.rs:266, 419` | V21, V22, `PaymentNote.taken` | the new meaning, written apart from the operator |
| `gym/card-year/src/proof/digest.rs` | "waiting" | 43 bits |
| `gym/card-year/src/proof/compare/` | field names, payment cases | name `payments_owed` |
| `gym/card-year/oracle/src/settle.rs`, `record.rs`, intake | `credit_payments`, `clear_u48` | written from the rules by the oracle's author |

No change: the mask `OWNED_SLOT_BYTES = 0x0000_00FF_0000_0000` of `card.network`, any other operator's mask, the chain, `crates/`, `conformance/`.

### New worked examples

1. Two numbers exchanged (1, then 0): both credited.
2. Overtaken by exactly five numbers: credited. By six: lost.
3. A repeat of a late number that was already credited: nothing.
4. The owed number arrives after a TICK, and after a restart from an image with no TICK between.
5. The first number of an account is above 0.
6. A late credit before the due day avoids the fee; the same payment one step later does not.
7. Number 65,534 taken with 65,533 owed.
8. Two owed numbers arrive in one window, the lower first.

P11 of `proof-design.md` §9.3 (5, 3, 4) gets a version 3 twin: all three credited, and 0, 1 and 2 stay owed.
F0 to F20 have payments in order and do not change. The mutations of kinds 34 to 37 and 45 already make overtaken payments, so `hostile-fees` runs the rule; it needs a floor that says at least one late credit and one lost payment happened.

## B. The statement text names the possible late fee

| Where | Today | Change |
|---|---|---|
| `gym/card-year/src/proof/report_cmd.rs:97-119` | prints the line of a statement | `, late fee up to <cents>` at version 3 |
| `proof-design.md` §2 | states the form of the line | the phrase, its place |
| PROOF-1052 to 1054 | late fee, fees this year, and none below version 3 | one new PROOF line; 1054 also forbids the phrase |
| `rules-design.md` §6.4 "Content", §13 | "the amounts a late payment may cost are the two run parameters and are in no slot" | one new RULES-STMT line: the higher of the two parameters, 12 CFR 1026.7(b)(11)(i)(B) |
| `fixtures/golden/statements.txt`, `fixtures/payments/statements.txt` | versions 1 and 2 | must not change |

No slot byte, digest, engine, oracle or world change. The amount comes from the manifest, which `report` already reads.
