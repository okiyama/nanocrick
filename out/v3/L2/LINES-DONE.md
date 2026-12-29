# Lines changed and added by L2 (b5b6ad75 to the head of cc/v3-text)

Ids stand after `NC-GYM-CARD-`. All added lines are `[ ]`. No id removed. Eight markers went from `[x]` to `[ ]`: each line is meant for version 3 too, and the program is what is missing. One `[x]` line was narrowed to version 2 (WIRE-138) and one to versions 1 and 2 (PROOF-649); they keep `[x]`.

## Changed (41)

| Family | Line | Marker | What |
|---|---|---|---|
| RULES-WIRE | RULES-WIRE-145 | `[ ]` | condition on payment numbers |
| RULES-WIRE | RULES-WIRE-146 | `[ ]` | condition on payment numbers |
| RULES-WIRE | RULES-WIRE-126 | `[ ]` | speaks of the sum alone |
| RULES-WIRE | RULES-WIRE-104 | `[ ]` | 43 bits at R >= 3 |
| RULES-WIRE | RULES-WIRE-138 | `[x]` | narrowed to R = 2, keeps [x] |
| RULES-AUTH | RULES-AUTH-049 | `[ ]` | owed numbers |
| RULES-AUTH | RULES-AUTH-051 | `[ ]` | narrowed to R = 2 |
| RULES-AUTH | RULES-AUTH-053 | `[ ]` | the clause on 5, 3, 4 for R = 2 |
| RULES-SETTLE | RULES-SETTLE-058 | `[ ]` | payments_window is bits 0 to 42 at R >= 3 |
| RULES-SETTLE | RULES-SETTLE-060 | `[ ]` | payments_window is bits 0 to 42 at R >= 3 |
| RULES-SETTLE | RULES-SETTLE-061 | `[ ]` | payments_window is bits 0 to 42 at R >= 3 |
| RULES-SETTLE | RULES-SETTLE-062 | `[ ]` | payments_window is bits 0 to 42 at R >= 3 |
| RULES-SETTLE | RULES-SETTLE-064 | `[ ]` | payments_window is bits 0 to 42 at R >= 3 |
| RULES-SETTLE | RULES-SETTLE-072 | `[ ]` | inspection N8 |
| RULES-SETTLE | RULES-SETTLE-074 | `[ ]` | inspection N8 |
| RULES-SETTLE | RULES-SETTLE-075 | `[ ]` | payments_window is bits 0 to 42 at R >= 3 |
| RULES-SETTLE | RULES-SETTLE-091 | `[ ]` | inspection N7 |
| RULES-STMT | RULES-STMT-088 | `[ ]` | inspection N1 |
| RULES-INV | RULES-INV-032 | `[ ]` | payments_window is bits 0 to 42 at R >= 3 |
| RULES-INV | RULES-INV-033 | `[ ]` | V22: second way to be taken, owed bits |
| ENGINE-OPS | ENGINE-OPS-045 | `[ ]` | payments_window is bits 0 to 42 at R >= 3 |
| ENGINE-OPS | ENGINE-OPS-050 | `[ ]` | was false with an overtaken payment; exception added |
| ENGINE-OPS | ENGINE-OPS-030 | `[x] to [ ]` | names 48 bits at R = 2 and 43 at R = 3; version 3 missing in the program |
| ENGINE-OPS | ENGINE-OPS-048 | `[ ]` | also payments_owed |
| ENGINE-TICK | ENGINE-TICK-020 | `[ ]` | payments_window is bits 0 to 42 at R >= 3 |
| ENGINE-TICK | ENGINE-TICK-021 | `[ ]` | payments_window is bits 0 to 42 at R >= 3 |
| PROOF | PROOF-583 | `[ ]` | payments_window is bits 0 to 42 at R >= 3 |
| PROOF | PROOF-1054 | `[ ]` | also forbids the phrase below version 3 |
| PROOF | PROOF-1065 | `[ ]` | names of the run parameters (INSPECT-ORACLE N2) |
| PROOF | PROOF-1069 | `[ ]` | 28 streams, F0 to F22 |
| WORLD | WORLD-366 | `[ ]` | clause dropped (inspection N9) |
| PROOF | PROOF-649 | `[x]` | narrowed to a pair of versions 1 and 2, keeps [x] (L1 finding 3) |
| ENGINE-OPS | ENGINE-OPS-007 | `[x] to [ ]` | version 3 missing in the program (L1 8) |
| PROOF | PROOF-174 | `[x] to [ ]` | version 3 missing in the program (L1 8) |
| PROOF | PROOF-188 | `[x] to [ ]` | version 3 missing in the program (L1 8) |
| WORLD | WORLD-052 | `[x] to [ ]` | version 3 missing in the program (L1 8) |
| WORLD | WORLD-109 | `[x] to [ ]` | version 3 missing in the program (L1 8) |
| WORLD | WORLD-199 | `[x] to [ ]` | version 3 missing in the program (L1 8) |
| WORLD | WORLD-232 | `[x] to [ ]` | version 3 missing in the program (L1 8) |
| WORLD | WORLD-273 | `[ ]` | rules version 2 or 3, not 2 or higher (L1 2) |
| WORLD | WORLD-276 | `[ ]` | rules version 2 or 3, not 2 or higher (L1 2) |

## Added (60)

| Family | Line | What, or how the line begins |
|---|---|---|
| RULES-WIRE | RULES-WIRE-148 | layout of the six bytes at R >= 3 |
| RULES-WIRE | RULES-WIRE-149 | meaning/range of payments_owed |
| RULES-AUTH | RULES-AUTH-055 | Where the run parameter `R` is 3 or higher, when an accepted `PAYMENT` record (`category_code = 5`, every host and application check passed) has a `pa ... |
| RULES-AUTH | RULES-AUTH-056 | Where the run parameter `R` is 3 or higher, when an accepted `PAYMENT` record (`category_code = 5`, every host and application check passed) has a `pa ... |
| RULES-AUTH | RULES-AUTH-057 | Where the run parameter `R` is 3 or higher, when an accepted `PAYMENT` record (`category_code = 5`, every host and application check passed) has a `pa ... |
| RULES-AUTH | RULES-AUTH-073 | Where the run parameter `R` is 3 or higher, when an accepted `PAYMENT` record (`category_code = 5`, every host and application check passed) has a `pa ... |
| RULES-AUTH | RULES-AUTH-074 | Where the run parameter `R` is 3 or higher, when an accepted `PAYMENT` record (`category_code = 5`, every host and application check passed) has a `pa ... |
| RULES-AUTH | RULES-AUTH-058 | case T1 |
| RULES-AUTH | RULES-AUTH-059 | case T2 |
| RULES-AUTH | RULES-AUTH-060 | case T3a |
| RULES-AUTH | RULES-AUTH-061 | case T3b |
| RULES-AUTH | RULES-AUTH-062 | case T4 |
| RULES-AUTH | RULES-AUTH-063 | case T5 |
| RULES-AUTH | RULES-AUTH-064 | case T6a |
| RULES-AUTH | RULES-AUTH-065 | case T6b |
| RULES-AUTH | RULES-AUTH-066 | case T7 |
| RULES-AUTH | RULES-AUTH-067 | case T8 |
| RULES-AUTH | RULES-AUTH-068 | case T9a |
| RULES-AUTH | RULES-AUTH-069 | case T9b |
| RULES-AUTH | RULES-AUTH-070 | case T10 |
| RULES-AUTH | RULES-AUTH-071 | case T11 |
| RULES-AUTH | RULES-AUTH-072 | case T12 |
| RULES-SETTLE | RULES-SETTLE-092 | owed bits over a step |
| RULES-SETTLE | RULES-SETTLE-093 | credit after a mark or fee |
| RULES-STMT | RULES-STMT-103 | the phrase |
| RULES-STMT | RULES-STMT-102 | F21 |
| RULES-STMT | RULES-STMT-104 | F22 |
| RULES-STMT | RULES-STMT-105 | F22 |
| RULES-STMT | RULES-STMT-106 | F22 |
| RULES-STMT | RULES-STMT-107 | F22 |
| RULES-STMT | RULES-STMT-108 | text lines of F0 |
| ENGINE-OPS | ENGINE-OPS-051 | Where `R` is 3, the slot bytes `card.network` writes for a `PAYMENT` shall be a function of bytes 32 to 39 of the addressed slot and of the record alo ... |
| ENGINE-OPS | ENGINE-OPS-052 | Where `R` is 3, when `card.network` receives a `PAYMENT` with `payment_number` 65,534 for a LEDGER slot that was all zero, it shall return without a p ... |
| ENGINE-OPS | ENGINE-OPS-053 | Where `R` is 3, when `card.network` receives a `PAYMENT` that it takes for a LEDGER slot with `LEDGER.payments_owed` (bits 43 to 47 of the `u48` at by ... |
| ENGINE-OPS | ENGINE-OPS-054 | Where `R` is 3, the slot bytes that `card.network` writes for a `PAYMENT` which finds `LEDGER.payments_owed` (bits 43 to 47 of the `u48` at byte 32) 0 ... |
| ENGINE-TICK | ENGINE-TICK-029 | Where `R` is 3, when `LEDGER.payments_window` (bits 0 to 42 of the `u48` at byte 32) of an account is 1,000 and `LEDGER.payments_owed` (bits 43 to 47  ... |
| ENGINE-TICK | ENGINE-TICK-030 | Where `R` is 3, when a TICK is handled, effective or ignored, `Settlement` shall leave `LEDGER.payments_owed` (bits 43 to 47 of the `u48` at byte 32)  ... |
| PROOF | PROOF-1170 | Where the rules version of the manifest is 3, `card-year report statements` shall print on the line of each cut statement, directly after `fees this y ... |
| PROOF | PROOF-1171 | Where the rules version of the manifest is 3, when the invariant checker evaluates V22 on an image, it shall take as taken also each accepted PAYMENT  ... |
| PROOF | PROOF-1172 | The invariant checker shall derive the payments taken and the numbers owed for V22 from the PAYMENT records of the ingress alone, so that no value of  ... |
| PROOF | PROOF-1173 | When the invariant checker reports a violation of V22 because of a bit of `LEDGER.payments_owed`, the report shall name the LEDGER slot, the field `pa ... |
| PROOF | PROOF-1174 | Where the rules version of the manifest is 3, when the invariant checker evaluates V21 on an image in which a LEDGER slot has `payments_window` 0 and  ... |
| PROOF | PROOF-1175 | When one of the five bits of `LEDGER.payments_owed` is turned over in an image of `hostile-fees` on which every invariant holds, a test shall require, ... |
| PROOF | PROOF-1176 | When an image of rules version 3 is changed as if one payment that was taken out of turn (its number is at most 5 below the highest one before it) had ... |
| PROOF | PROOF-1177 | Where the rules version of the manifest is 3, when `card-year compare` finds the first difference of a LEDGER slot in the bytes 32 to 37, it shall nam ... |
| PROOF | PROOF-1178 | When bit 43 of the `u48` at byte 32 of a LEDGER slot is turned over in a kept image of rules version 3 and the image is resealed, a test shall require ... |
| PROOF | PROOF-1179 | When `card-year attack oracle` runs the worked example F0 or one of the two streams of F22 of `rules-design.md` §10.3, it shall require that `card-yea ... |
| PROOF | PROOF-1180 | When `card-year attack oracle` runs, at every scale, it shall run the 15 streams of the cases of overtaken payments of `rules-design.md` §10.4 through ... |
| PROOF | PROOF-1181 | When `card-year attack oracle` runs a case of overtaken payments of `rules-design.md` §10.4, it shall require of the pipeline and of the oracle, each  ... |
| PROOF | PROOF-1182 | When one of the slot values that NC-GYM-CARD-PROOF-1181 asks for is changed by one in the values read from the pipeline alone, or from the oracle alon ... |
| PROOF | PROOF-1183 | When `card-year attack oracle` runs a case of overtaken payments of `rules-design.md` §10.4, it shall require that the invariant checker reports no vi ... |
| PROOF | PROOF-1184 | When `card-year attack oracle` runs a case of overtaken payments of `rules-design.md` §10.4, it shall also run its stream with `card-year life --stop- ... |
| PROOF | PROOF-1185 | When `card-year attack oracle` has run the case T8 of `rules-design.md` §10.4, it shall require that the bytes 32 to 39 of LEDGER slot 3 in the image  ... |
| PROOF | PROOF-1186 | The fixture `hostile-fees` shall hold at least one accepted PAYMENT whose number no accepted PAYMENT of its account before it has and that is 1 to 5 b ... |
| PROOF | PROOF-1187 | When `hostile-fees` has been run, `LEDGER.payments_owed` shall be other than 0 in at least one LEDGER slot at one barrier at least. ... |
| PROOF | PROOF-1188 | When `fees` has been run, `LEDGER.payments_owed` shall be 0 in every LEDGER slot at every barrier. ... |
| PROOF | PROOF-1189 | The list `mutants.txt` shall hold each mutant of the table of payments out of turn in `proof-design.md` §11.2, with the case or stream named there as  ... |
| PROOF | PROOF-1190 | When `card-year attack mutants` runs the mutant of `card.network` that decides whether a number is owed from a copy in its own memory, it shall fail u ... |
| WORLD | WORLD-367 | exchange of two payment numbers |
| WORLD | WORLD-368 | every command refuses with 65 a version 3 manifest without its payment or fee lines (L1 1) |

The legend on markers is the same sentence in all four spec files.

Changed in meaning after 17de83e3: ENGINE-OPS-030 (width 43 bits at R = 3, now open), PROOF-1176 (narrower condition), RULES-SETTLE-092 (says nothing of `payment_next` any more; SETTLE-063 does).
