## Annex 1: requirement lines

### New on the line, in neither text (8)

| Line | Text |
|---|---|
| `RULES-PAY-190` | Where the run parameter `R` is 15 or higher, when a step credits a refund, `v` is above 0 and the step leaves bit 2 (`AFTER_TEST`) of `REFUND.marks` (`u8` at byte 49) of its slot clear, the card year shall subtract the old part of the refund from `missing(v − 1)`, also below 0. |
| `RULES-PAY-191` | Where the run parameter `R` is 15 or higher, when a step accepts a take-back of a refund whose `REFUND.credited_cycle` (`u8` at byte 50) is `v` and whose bit 2 (`AFTER_TEST`) of `REFUND.marks` (`u8` at byte 49) is clear, and the `REFUND.taken_back_day` (`u32` at byte 60) that it writes is before the `STATEMENT.due_day` (`u32` at byte 32) of `statement(a, v − 1)`, the card year shall add the old part of the refund to `missing(v − 1)`. |
| `RULES-PAY-187` | Where the run parameter `R` is 15 or higher, when a settlement step processes a closed day `d` that is the `STATEMENT.due_day` (`u32` at byte 32) of the last statement `statement(a, m − 1)` of an account that is not disputed and has no returned payment, the card year shall find `missing(m − 1)` equal to `B(m − 1, m)` less the counted payments of the running cycle. |
| `RULES-PAY-188` | Where the run parameter `R` is 15 or higher, the card year shall take `F(i)`, the fee charged for missing `statement(a, i)`, as the sum of `PAYMENT.fee_charged` (`u16` at byte 58) over the account's returned payments whose `PAYMENT.credited_cycle` (`u16` at byte 50) is `i + 1`, plus the `late_fee` of `statement(a, i + 1)`, or `LEDGER.cycle_late_fee` when that is not cut, where no payment of the account with a `PAYMENT.returned_cycle` (`u16` at byte 54) of `i + 1` has a `fee_charged` other than 0. |
| `RULES-PAY-189` | Where the run parameter `R` is 15 or higher, the card year shall take `P(i)`, the payments that count for `statement(a, i)`, as the amount that `DISP-073` gives less the sum of `PAYMENT.amount` (`u32` at byte 4) over the account's returned payments whose `PAYMENT.credited_cycle` (`u16` at byte 50) is `i + 1`. |
| `RULES-PAY-192` | Where the run parameter `R` is 15 or higher, when a rule of a step asks for the *room* of an account (`PAYOUT-037`), the card year shall take the held money of the account on the first day that is still open at that point of the step off it. |
| `RULES-PAY-193` | Where the run parameter `R` is 15 or higher, a checker of the card year's invariants shall evaluate, for a disputed account that has a returned payment, none of V19, V20, V24, V25, VI1, VI2, VI5, DV4, DV5, VY5, VY7 and VY9, nor `PAY-178` of VY8, and name them as skipped. |
| `RULES-PAY-194` | Where the run parameter `R` is 15 or higher, a checker of the card year's invariants shall evaluate, for a disputed account that has no returned payment, none of VY5, VY7 and VY9, and name them as skipped. |

### Version 15's own lines with other words than in the text (92)

| Line | Old → new |
|---|---|
| `ENGINE-OPS-305` | [15 or higher,] → [15 or 16,]; [`domain_id` below `1 + A × (2 + C + N)`] → [`domain_id` below the `slot_count` of `RULES-PAYOUT-008`]; [`R` = 8] → [`R` = 14] |
| `ENGINE-TICK-181` | [15 or higher,] → [15 or 16,]; [sections that `NC-GYM-CARD-ENGINE-TICK-071`] → [sections that `NC-GYM-CARD-ENGINE-TICK-161`] |
| `ENGINE-TICK-182` | [15 or higher,] → [15 or 16,]; [`R` = 8 (`NC-GYM-CARD-ENGINE-TICK-072`),] → [`R` = 14 (`NC-GYM-CARD-ENGINE-TICK-162`),] |
| `ENGINE-TICK-187` | [last statement,] → [last statement, the account is not disputed,] |
| `ENGINE-TICK-188` | [an account] → [an account without a refund or a dispute] |
| `ENGINE-SETTLE-234` | [an account] → [an account without a dispute] |
| `ENGINE-RUN-401` | [rules version 15,] → [rules version 15 or higher,] |
| `ENGINE-RUN-402` | [`R` 15] → [`R` 15 or higher] |
| `ENGINE-RUN-408` | [with `R` 15,] → [with `R` 15 or higher,]; [C + N)] → [C + N + F + D + Y)] |
| `ENGINE-RUN-403` | [version 15] → [version 15 and higher]; [rules version 8] → [rules version 14] |
| `ENGINE-RUN-404` | [rules version 8.] → [rules version 14.] |
| `ENGINE-RUN-405` | [rules version 8.] → [rules version 14.] |
| `PROOF-2042` | [names have another] → [names have a lower] |
| `PROOF-2043` | [of `world-design.md` §2.5] → [of `world-design.md` §2.4]; [§2.5 to §2.7,] → [§2.4 to §2.8,]; [§2.7, §15.1, §16.1] → [§2.8, §15.1, §16.1, §17.1, §18.1, §19.1, §20.1, §21.1, §22.1] |
| `PROOF-2071` | [`R = 8`,] → [`R = 14`, and a table that fits,] |
| `PROOF-2084` | [rules version 8] → [rules version 14, without places for refunds and disputes and with every request reading the chip,]; [the last APPROVAL] → [the last PAYOUT] |
| `RULES-PAY-001` | [range that `INTEREST-001`] → [range that `PAYOUT-004`]; [`R = 8`] → [`R = 14`]; [8` and `1 + A × (2 + C + N)] → [14` and `BASE] |
| `RULES-PAY-003` | [higher and `1 + A × (2 + C + N)] → [higher and `BASE] |
| `RULES-PAY-006` | [`R = 8`] → [`R = 14`]; [equal slots `0 ..= A × (2 + C + N)`,] → [equal slots below `BASE`,] |
| `RULES-PAY-008` | [`slot_count = 1 + A × (2 + C + N)] → [`slot_count = BASE] |
| `RULES-PAY-009` | [m) = 1 + A × (2 + C + N)] → [m) = BASE] |
| `RULES-PAY-010` | [k) = 1 + A × (2 + C + N)] → [k) = BASE] |
| `RULES-PAY-017` | [`R` is 15,] → [`R` is 15 or 16,]; [byte 20) that is neither 5 nor 20 nor a kind of a version before 15,] → [byte 20) other than 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 14, 15 and 20,] |
| `RULES-PAY-031` | [those that the versions before name] → [those that `LIFE-162`, or `STANDIN-138` for 17 to 19 or `ENTRY-039` for 20 and higher, names] |
| `RULES-PAY-108` | [shall produce equal slots, equal egress and equal dead letters] → [shall produce]; [letters for both, except the bytes that `WIRE-017` excepts.] → [produce for both what `DISP-148` says.] |
| `RULES-PAY-037` | [as `INTEREST-014` does.] → [as `INTEREST-014` does, or `STANDIN-114` where `R` is 17 or higher.] |
| `RULES-PAY-039` | [results from this order: for every account] → [results from]; [account the window close, then the rules of each of its approvals] → [from the order that `PAYOUT-036` gives, with these]; [in the order] → [in the place]; [order of version 8, then] → [place of the credit of an account's payments:]; [of its payments,] → [of its payments with `DISP-093`,]; [made again; then, for every closed day in ascending order, first] → [made again; and with]; [day's figures] → [day's figures of `PAY-049`]; [figures and additions of every account, after them] → [`PAY-049` and `PAY-133` beside]; [the day's due tests, and after them the day's cycle closes; then the open-to-buy of every account.] → [the day's addition.] |
| `RULES-PAY-047` | [those that `INTEREST-039`] → [those that `PAYOUT-062`]; [only as a line of a version up] → [only as the lines that `PAYOUT-062` refers]; [up to 8 that holds at version 15] → [refers to] |
| `RULES-PAY-048` | [a step closes no day, confirms no approval of an account, posts no amount to one, lowers no `APPROVAL.hold` (`u32` at byte 52) of one, credits] → [a step takes]; [payment of] → [payment of an account back and accepts no take-back of it, and]; [of the account and takes none back,] → [and the conditions of `DISP-045` hold for the account,]; [byte of the account's LEDGER and] → [byte of its] |
| `RULES-PAY-049` | [`balance(d)` to `LEDGER.posted_balance − u` (`i64` at byte 0),] → [`balance(d)` to the figure that `DISP-097` compares with 0 for the day, with the take-backs of the step as `PAYOUT-135` counts them,]; [also below 0, with the `u` of `INTEREST-020`.] → [also below 0.] |
| `RULES-PAY-133` | [0 and `LEDGER.cycle_purchases − u` (`i64` at byte 16),] → [0 and the figure that `DISP-098` compares with 0 for the day,]; [with the `u`] → [with the take-backs]; [`u` of `INTEREST-020`.] → [take-backs of the step as `PAYOUT-135` counts them.] |
| `RULES-PAY-051` | [last statement `z = statement(a,] → [last statement `statement(a,]; [1)`, and `LEDGER.cycle_payments` (`i64` at byte 48) less] → [1)`, and]; [less the sum] → [and the counted payments]; [sum of `PAYMENT.amount` (`u32` at byte 4) over] → [payments of]; [over the account's returned payments with `PAYMENT.credited_cycle` (`u16` at byte 50) `m` is] → [of the running cycle are]; [less than `STATEMENT.minimum_due` (`u32` at byte 44) of `z`,] → [less than `Q(m − 1, m)`,] |
| `RULES-PAY-052` | [last statement] → [last statement `statement(a, m − 1)`]; [and the amount that `PAY-051` compares is] → [and the counted payments of the running cycle are]; [at least its `STATEMENT.minimum_due` (`u32` at byte 44),] → [at least `Q(m − 1, m)`,] |
| `RULES-PAY-053` | [fails for `z`] → [fails for `statement(a, m − 1)`]; [lesser of `z.minimum_due`] → [lesser of `U(m − 1, m)`]; [`z.minimum_due` and the amount that] → [m)` and `V(m − 1, m)`, which]; [`LATE_FEE_REPEAT` when] → [`LATE_FEE_REPEAT` when of the]; [six statements] → [six statements anything]; [statements is not 0] → [anything is left that no dispute has given back,] |
| `RULES-PAY-055` | [last statement `z = statement(a,] → [last statement `statement(a,]; [− 1)` and] → [− 1)` and, for an account that is not disputed,]; [greater than 0,] → [greater than 0 or, for a disputed one, the counted payments of the running cycle are less than `B(m − 1, m)`,] |
| `RULES-PAY-136` | [`d`, add `missing(m − 1) × (z.due_day + 1 − z.cut_day)`] → [`d`, add]; [at byte 40).] → [at byte 40), for an account that is not disputed, `missing(m − 1) × (d + 1 − cut_day)`, with the `STATEMENT.cut_day` (`u32` at byte 28) of `statement(a, m − 1)`, less what `PAYOUT-136` takes off with `missing(m − 1)` as the amount that is multiplied, or, for a disputed one, what `DISP-102` and `PAYOUT-136` give with the counted payments in the place of `cycle_payments`.] |
| `RULES-PAY-056` | [− 1)` and] → [− 1)` and, for an account that is not disputed,]; [0 or less,] → [0 or less or, for a disputed one, the counted payments of the running cycle are at least `B(m − 1, m)`,] |
| `RULES-PAY-057` | [at byte 42),] → [at byte 42) less what disputes have given back of it,] |
| `RULES-PAY-060` | [less than its `STATEMENT.minimum_due` (`u32` at byte 44),] → [less than `Q(c − 1, v)`,] |
| `RULES-PAY-062` | [`LATE_FEE_REPEAT` when] → [`LATE_FEE_REPEAT` when of the]; [`statement(a, j)`] → [`statement(a, j)` anything]; [j)` is not 0] → [anything is left that no dispute has given back,]; [v − 1`] → [v − 1`,] |
| `RULES-PAY-063` | [its limit the `STATEMENT.minimum_due` (`u32` at byte 44) of that statement] → [its limit `U(c − 1, v)`]; [this and the `minimum_due` of `statement(a, v] → [this and `U(v]; [v − 1)`.] → [`U(v − 1, v)`.] |
| `RULES-PAY-142` | [1 − z.cut_day)`,] → [1 − z.cut_day)` less what `PAYOUT-136` takes off for `z` with `missing(k − 1)` as the amount that is multiplied,] |
| `RULES-PAY-086` | [amount that `INTEREST-066`] → [amount that `PAYOUT-073`] |
| `RULES-PAY-087` | [shall satisfy `INTEREST-067`] → [shall satisfy `PAYOUT-074`] |
| `RULES-PAY-088` | [amount that `INV-004`] → [amount that `PAYOUT-075`]; [gives for it at version 8,] → [gives for it,] |
| `RULES-PAY-089` | [bytes that `INTEREST-068` names,] → [bytes that `PAYOUT-076` names and]; [PAYMENT slot and bits 2 to 7 of `LEDGER.grace` and of `STATEMENT.flags`] → [PAYMENT slot] |
| `RULES-PAY-091` | [of V14,] → [of V14, V21 and V22 for any account and none of]; [V14, V20, V21, V22,] → [of V20,]; [and VI5] → [and VI5 for an account that is not disputed,]; [up to 8] → [up to 14] |
| `RULES-PAY-158` | [shall name none of those that `PAY-091` lists,] → [shall name V14, V21 and V22] |
| `RULES-PAY-169` | [less than `z.minimum_due`] → [less than `Q(c − 1, c)`] |
| `RULES-PAY-171` | [less than `z.minimum_due`] → [less than `Q(c − 1, c)`] |
| `RULES-PAY-100` | [paragraph *The recount*] → [paragraph *The recount with take-backs*]; [recount* of `interest-specs.md`] → [take-backs* of `credit-balance-specs.md`] |
| `RULES-PAY-102` | [every invariant] → [every invariant that `PAYOUT-093` names for the version]; [of the versions up to 8 that is evaluated from one table there] → [of the run]; [and that `PAY-091` does not list.] → [and that none of `PAY-091`, `PAY-193` and `PAY-194` leaves out.] |
| `WORLD-1242` | [§2.4 to §2.7, §15.1] → [§2.4 to §2.8, §15.1, §16.1, §17.1, §18.1, §19.1, §20.1, §21.1]; [§15.1 and §16.1] → [§21.1 and §22.1] |
| `WORLD-1244` | [called with 1, 2, 3, 4, 5, 7 or 8] → [called with a number from 1 to 14]; [§2.4 to §2.7, §15.1] → [§2.4 to §2.8, §15.1, §16.1, §17.1, §18.1, §19.1, §20.1, §21.1]; [§15.1 and §16.1] → [§21.1 and §22.1] |
| `WORLD-1245` | [than 15,] → [than 15, 17, 20 and 21,] |
| `WORLD-1246` | [rules version 15] → [rules version 15, 17, 20 or 21] |
| `WORLD-1247` | [rules version 15] → [rules version 15, 17, 20 or 21] |
| `WORLD-1248` | [rules version 15] → [rules version 15, 17, 20 or 21] |
| `WORLD-1249` | [15 a `Places`] → [15 a `V15`]; [that its `V8`] → [that its `V14`]; [`V8` for 8] → [`V14` for 14] |
| `WORLD-1250` | [give a `slot_count = 1 + accounts × (2 + C + approvals_per_account) + accounts × (payment_places + 25)`,] → [give a `slot_count` of `NC-GYM-CARD-RULES-PAY-008`,] |
| `WORLD-1251` | [is 15,] → [is 15, 17, 20 or 21,] |
| `WORLD-1252` | [is 15,] → [is 15, 17, 20 or 21,] |
| `WORLD-1309` | [is 15,] → [is 15, 17, 20 or 21,] |
| `WORLD-1310` | [is 15,] → [is 15, 17, 20 or 21,] |
| `WORLD-1311` | [is 15,] → [is 15, 17, 20 or 21,] |
| `WORLD-1312` | [is 15,] → [is 15, 17, 20 or 21,] |
| `WORLD-1253` | [is 15,] → [is 15, 17, 20 or 21,] |
| `WORLD-1254` | [rules version 8] → [rules version 14]; [account, time, merchant,] → [account, time, merchant and]; [merchant, amount and request number] → [and amount]; [every purchase attempt,] → [every purchase attempt and, where `estimate_permille` is 0, its request number,] |
| `WORLD-1255` | [parameters that `WorldParams::set_rules_version(8)`] → [parameters that `WorldParams::set_rules_version(14)`]; [rules version 8] → [rules version 14]; [at version 15.] → [at version 15, or the first payout that it makes smaller there.] |
| `WORLD-1256` | [is 15,] → [is 15, 17, 20 or 21,]; [model the rules version 15, the late fee amounts, the `hold_days` and the] → [model the]; [of its parameters.] → [of its parameters beside what it gives it at rules version 14.] |
| `WORLD-1268` | [is 15,] → [is 15, 17, 20 or 21,]; [the line `full_cent_permille`.] → [the line `refund_take_back_permille`, before those of `WORLD-884`.] |
| `WORLD-1269` | [is 15,] → [is 15, 17, 20 or 21,]; [the line `records_reversal`,] → [the line `records_refund_take_back`, before those of `WORLD-956`,] |
| `WORLD-1313` | [is 15,] → [is 15, 17, 20 or 21,] |
| `WORLD-1270` | [`rules_version` is not 15] → [`rules_version` is none of 15, 17, 20 and 21] |
| `WORLD-1271` | [`rules_version` is 15] → [`rules_version` is 15, 17, 20 or 21] |
| `WORLD-1314` | [`rules_version` is 15] → [`rules_version` is 15, 17, 20 or 21] |
| `WORLD-1272` | [is 15,] → [is 15, 17, 20 or 21,]; [`slot_count` as `1 + accounts × (2 + statements_per_account + approvals_per_account) + accounts × (payment_places + 25)`.] → [`slot_count` as that of `NC-GYM-CARD-RULES-PAY-008`.] |
| `WORLD-1273` | [is 15,] → [is 15, 17, 20 or 21,] |
| `WORLD-1275` | [rules version 8,] → [rules version 14,] |
| `WORLD-1276` | [rules version 8,] → [rules version 14,] |
| `WORLD-1277` | [rules version 8,] → [rules version 14,]; [a number] → [a number directly]; [number after `REVERSAL` and before END_OF_STREAM.] → [directly after `REFUND_TAKE_BACK`.] |
| `WORLD-1278` | [rules version 8,] → [rules version 14,] |
| `WORLD-1279` | [1 to 6, 8] → [1 to 12, 14, 15] |
| `WORLD-1280` | [is 15,] → [is 15, 17, 20 or 21,] |
| `WORLD-1281` | [is 15,] → [is 15, 17, 20 or 21,] |
| `WORLD-1282` | [version is not] → [version is none of]; [not 15,] → [of 15, 17, 20 and 21,] |
| `WORLD-1283` | [the kinds 1 to 83] → [the kinds]; [rules version 8] → [rules version 14] |
| `WORLD-1285` | [version 15,] → [version 15, 17, 20 or 21,] |
| `WORLD-1286` | [version 15,] → [version 15, 17, 20 or 21,] |
| `WORLD-1287` | [version 15,] → [version 15, 17, 20 or 21,] |
| `WORLD-1299` | [rules version 15] → [rules version 15, 17, 20 or 21] |
| `WORLD-1300` | [rules version 8,] → [rules version 14,] |

### Lines of the line (135, of which 68 as the text itself changed them)

| Line | Old → new |
|---|---|
| `ENGINE-OPS-049` (text) | [2 or higher,] → [2 or higher and lower than 15,] |
| `ENGINE-OPS-046` (text) | [2 or higher,] → [2 or higher and lower than 15,] |
| `ENGINE-OPS-039` (text) | [2 or higher,] → [2 or higher and lower than 15,] |
| `ENGINE-OPS-041` (text) | [2 or higher,] → [2 or higher and lower than 15,] |
| `ENGINE-OPS-045` (text) | [2 or higher,] → [2 or higher and lower than 15,] |
| `ENGINE-OPS-047` (text) | [2 or higher,] → [2 or higher and lower than 15,] |
| `ENGINE-OPS-051` (text) | [3 or higher,] → [3 or higher and lower than 15,] |
| `ENGINE-OPS-052` (text) | [3 or higher,] → [3 or higher and lower than 15,] |
| `ENGINE-OPS-053` (text) | [3 or higher,] → [3 or higher and lower than 15,] |
| `ENGINE-OPS-054` (text) | [3 or higher,] → [3 or higher and lower than 15,] |
| `ENGINE-OPS-043` (text) | [at every `R`.] → [at every `R` lower than 15.] |
| `ENGINE-OPS-030` (text) | [or higher] → [or higher and lower than 15] |
| `ENGINE-OPS-048` (text) | [2 or higher,] → [2 or higher and lower than 15,] |
| `ENGINE-TICK-020` (text) | [2 or higher,] → [2 or higher and lower than 15,] |
| `ENGINE-TICK-021` (text) | [2 or higher,] → [2 or higher and lower than 15,] |
| `ENGINE-TICK-023` (text) | [2 or higher,] → [2 or higher and lower than 15,] |
| `ENGINE-TICK-029` (text) | [3 or higher,] → [3 or higher and lower than 15,] |
| `ENGINE-TICK-030` (text) | [3 or higher,] → [3 or higher and lower than 15,] |
| `ENGINE-SETTLE-083` (text) | [3 or higher,] → [3 or higher and lower than 15,] |
| `PROOF-583` (text) | [2 or higher,] → [2 or higher and lower than 15,] |
| `PROOF-175` (text) | [invariants V14,] → [invariants V14, where the rules version of the manifest is lower than 15,] |
| `PROOF-586` (text) | [invariants V19 and] → [invariants V19 and, where that version is lower than 15,] |
| `PROOF-587` (text) | [2 or higher,] → [2 or higher and lower than 15,] |
| `PROOF-588` (text) | [2 or higher,] → [2 or higher and lower than 15,] |
| `PROOF-589` (text) | [2 or higher,] → [2 or higher and lower than 15,] |
| `PROOF-591` (text) | [2 or higher,] → [2 or higher and lower than 15,] |
| `PROOF-176` (text) | [report V14,] → [report V14, where the rules version of the manifest is lower than 15,] |
| `PROOF-182` (text) | [report V14,] → [report V14, where the rules version of the manifest is lower than 15,] |
| `PROOF-1056` (text) | [3 or higher,] → [3 or higher and lower than 15,] |
| `PROOF-1171` (text) | [3 or higher,] → [3 or higher and lower than 15,] |
| `PROOF-1174` (text) | [3 or higher,] → [3 or higher and lower than 15,] |
| `PROOF-1177` (text) | [3 or higher,] → [3 or higher and lower than 15,] |
| `PROOF-1454` | [`--rules-version 14`,] → [`--rules-version 14`, `--rules-version 15`,] |
| `PROOF-1511` | [9, 13, 14] → [9, 13, 14, 15]; [X2, X4, X5 or] → [X2, X4, X5,]; [CD1 to CD8] → [CD1 to CD9 or PB1 to PB8] |
| `PROOF-1534` (text) | [`proof-design.md` §18.1,] → [`proof-design.md` §18.1, at version 15 with the additions of §25.1 there,] |
| `PROOF-1552` | [shall evaluate VI1,] → [shall evaluate VI1 and]; [VI1, VI2,] → [and VI2, where that version is lower than 15,] |
| `PROOF-1556` (text) | [skipped, and VI5] → [skipped, and]; [VI5 where] → [and where that version is lower than 15 and]; [has no ingress.] → [has no ingress, VI5 as well.] |
| `RULES-LIFE-162` | [and a `REFUND_TAKE_BACK`;] → [and a `REFUND_TAKE_BACK`, and, where it is 15 or higher, for a `PAYMENT` and a `PAYMENT_RETURN` those that `PAY-031` names and no others;] |
| `RULES-LIFE-020` (text) | [8) that `SETTLE-050`] → [8) that `SETTLE-050`, at version 15 `PAY-077`,] |
| `RULES-PAYOUT-008` | [`R` is 14 or higher,] → [`R` is 14,] |
| `RULES-PAYOUT-037` | [step before left.] → [step before left; where `R` is 15 or higher `PAY-192` takes held money off it.] |
| `RULES-PAYOUT-062` | [aged places,] → [aged places, and, where `R` is 15 or higher, those that `PAY-047` adds,] |
| `RULES-PAYOUT-065` | [`R` is 14 or higher,] → [`R` is 14,] |
| `RULES-PAYOUT-073` | [`R` is 14 or higher,] → [`R` is 14,] |
| `RULES-PAYOUT-074` | [`R` is 14 or higher,] → [`R` is 14,] |
| `RULES-PAYOUT-075` | [`R` is 14 or higher,] → [`R` is 14,] |
| `RULES-PAYOUT-076` | [13`, or] → [13`, or for 17 to 19, or] |
| `RULES-PAYOUT-077` | [late fees] → [late fees of each account (where `R` is 15 or higher of each disputed one without a returned payment)] |
| `RULES-PAYOUT-141` | [for each account,] → [for each account that `DISP-122` speaks of,] |
| `RULES-PAYOUT-085` | [at byte 8),] → [at byte 8) and, where `R` is 15 or higher, less the held money of the account on day `d + 1`,] |
| `RULES-PAYOUT-089` | [of the account] → [of the account, and, where `R` is 15 or higher, plus the `PAYMENT.amount` and the `PAYMENT.interest_added` of its returned payments] |
| `RULES-PAYOUT-093` | [`PAYOUT-073` to `PAYOUT-078`.] → [`PAYOUT-073` to `PAYOUT-078`, or, where `R` is 15 or higher, as `PAY-102` says.] |
| `RULES-DISP-148` | [and no `DISPUTE_VERDICT`;] → [and no `DISPUTE_VERDICT`,]; [`DISPUTE_VERDICT`; and otherwise] → [`DISPUTE_VERDICT`, and where `R` is 15 or higher no `PAYMENT`, for which `PAY-109` speaks; and for a record of a dispute] |
| `RULES-DISP-042` | [payments with `DISP-093`,] → [payments with `DISP-093` (where `R` is 15 or higher with what `PAY-039` puts before and after it),] |
| `RULES-DISP-045` | [or higher,] → [or higher, takes no payment of it back where `R` is 15 or higher,] |
| `RULES-DISP-166` | [DV4 and DV5] → [DV4 and DV5, nor where `R` is 15 or higher of VY5, VY7 and VY9,] |
| `RULES-DISP-073` | [`LEDGER.cycle_late_fee` and `LEDGER.cycle_payments`.] → [`LEDGER.cycle_late_fee` and `LEDGER.cycle_payments`; where `R` is 15 or higher `PAY-188` and `PAY-189` say what a returned payment changes in both.] |
| `RULES-DISP-099` | [is 11 or higher,] → [is 11 to 14,] |
| `RULES-DISP-100` | [is 11 or higher,] → [is 11 to 14,] |
| `RULES-DISP-101` | [is 11 or higher,] → [is 11 to 14,] |
| `RULES-DISP-102` | [is 11 or higher,] → [is 11 to 14,] |
| `RULES-DISP-103` | [is 11 or higher,] → [is 11 to 14,] |
| `RULES-DISP-104` | [is 11 or higher,] → [is 11 to 14,] |
| `RULES-DISP-150` | [is 11 or higher,] → [is 11 to 14,] |
| `RULES-DISP-113` | [is 11 or higher,] → [is 11 to 14,] |
| `RULES-DISP-114` | [is 11 or higher,] → [is 11 to 14,] |
| `RULES-DISP-115` | [is 11 or higher,] → [is 11 to 14,] |
| `RULES-DISP-117` | [is 11 or higher,] → [is 11 to 14,] |
| `RULES-DISP-118` | [each account] → [each account (where `R` is 15 or higher for each disputed one without a returned payment)] |
| `RULES-DISP-119` | [each account] → [each account (where `R` is 15 or higher for each disputed one without a returned payment)] |
| `RULES-DISP-120` | [for each account,] → [for each account (where `R` is 15 or higher for each disputed one without a returned payment),] |
| `RULES-DISP-122` | [for each account,] → [for each account (where `R` is 15 or higher for each disputed one without a returned payment),] |
| `RULES-DISP-127` | [each account] → [each account (where `R` is 15 or higher for each without a returned payment)] |
| `RULES-DISP-128` | [each account] → [each account (where `R` is 15 or higher for each without a returned payment)] |
| `RULES-DISP-134` | [for every account,] → [for every account (where `R` is 15 or higher VI5 for each that `DISP-122` speaks of),] |
| `RULES-ENTRY-039` | [and a `REFUND_TAKE_BACK`;] → [and a `REFUND_TAKE_BACK`, and, where it is 15 or higher, for a `PAYMENT` and a `PAYMENT_RETURN` those that `PAY-031` names and no others;] |
| `RULES-ENTRY-041` | [that `PAYOUT-062`] → [that `PAYOUT-062` names, and, where it is 15 or higher, those that `PAY-047`] |
| `RULES-INTEREST-014` | [63 stay reserved.] → [63 stay reserved, and but for bytes 32 to 39 where `R` is 15 or higher (`PAY-037`).] |
| `RULES-INTEREST-033` | [is 8 or higher,] → [is 8 to 14,] |
| `RULES-INTEREST-034` | [is 8 or higher,] → [is 8 to 14,] |
| `RULES-INTEREST-035` | [is 8 or higher,] → [is 8 to 14,] |
| `RULES-INTEREST-038` | [is 8 or higher,] → [is 8 to 14,] |
| `RULES-INTEREST-058` | [is 8 or higher,] → [is 8 to 14,] |
| `RULES-INTEREST-059` | [is 8 or higher,] → [is 8 to 14,] |
| `RULES-INTEREST-063` | [`INTEREST-058` and `INTEREST-059`] → [`INTEREST-058` and `INTEREST-059`, where `R` is 15 or higher those of `PAY-081` and `PAY-082`,] |
| `RULES-INTEREST-071` | [each account `a`,] → [each account `a` (where `R` is 15 or higher for each disputed one without a returned payment),] |
| `RULES-INTEREST-078` | [for every account,] → [for every account (where `R` is 15 or higher for each that `DISP-122` speaks of),] |
| `RULES-REFUND-049` | [is 9 or higher,] → [is 9 to 14,]; [is 11 or higher,] → [is 11 to 14,] |
| `RULES-WIRE-126` (text) | [2 or higher,] → [2 or higher and lower than 15,] |
| `RULES-WIRE-127` (text) | [2 or higher,] → [2 or higher and lower than 15,] |
| `RULES-WIRE-130` (text) | [2 or higher,] → [2 or higher and lower than 15,] |
| `RULES-WIRE-131` (text) | [2 or higher,] → [2 or higher and lower than 15,] |
| `RULES-WIRE-132` (text) | [2 or higher,] → [2 or higher and lower than 15,] |
| `RULES-WIRE-134` (text) | [2 or higher,] → [2 or higher and lower than 15,] |
| `RULES-WIRE-148` (text) | [3 or higher,] → [3 or higher and lower than 15,] |
| `RULES-WIRE-149` (text) | [3 or higher,] → [3 or higher and lower than 15,] |
| `RULES-AUTH-049` (text) | [`R` >= 2,] → [`R` >= 2 and < 15,] |
| `RULES-AUTH-050` (text) | [`R` >= 2,] → [`R` >= 2 and < 15,] |
| `RULES-AUTH-053` (text) | [2 or higher,] → [2 or higher and lower than 15,] |
| `RULES-AUTH-055` (text) | [3 or higher,] → [3 or higher and lower than 15,] |
| `RULES-AUTH-056` (text) | [3 or higher,] → [3 or higher and lower than 15,] |
| `RULES-AUTH-057` (text) | [3 or higher,] → [3 or higher and lower than 15,] |
| `RULES-AUTH-073` (text) | [3 or higher,] → [3 or higher and lower than 15,] |
| `RULES-AUTH-074` (text) | [3 or higher,] → [3 or higher and lower than 15,] |
| `RULES-SETTLE-060` (text) | [2 or higher,] → [2 or higher and lower than 15,] |
| `RULES-SETTLE-061` (text) | [2 or higher,] → [2 or higher and lower than 15,] |
| `RULES-SETTLE-062` (text) | [2 or higher,] → [2 or higher and lower than 15,] |
| `RULES-SETTLE-063` (text) | [2 or higher,] → [2 or higher and lower than 15,] |
| `RULES-SETTLE-064` (text) | [2 or higher,] → [2 or higher and lower than 15,] |
| `RULES-SETTLE-092` (text) | [3 or higher,] → [3 or higher and lower than 15,] |
| `RULES-SETTLE-093` (text) | [3 or higher,] → [3 or higher and lower than 15,] |
| `RULES-SETTLE-050` (text) | [When] → [Where the run parameter `R` is lower than 15, when] |
| `RULES-SETTLE-066` (text) | [2 or higher,] → [2 or higher and lower than 15,] |
| `RULES-INV-014` (text) | [When] → [Where the run parameter `R` is lower than 15, when] |
| `RULES-INV-032` (text) | [2 or higher,] → [2 or higher and lower than 15,] |
| `RULES-INV-033` (text) | [2 or higher,] → [2 or higher and lower than 15,] |
| `RULES-INV-021` (text) | [3 or higher,] → [3 or higher and lower than 15,]; [`INV-037`); V22 (`INV-033`)] → [`INV-037`); V22 (`INV-033`), which is not evaluated where `R` is 15 or higher,] |
| `RULES-STANDIN-096` | [`R = 14`] → [`R = 15`]; [range that `PAYOUT-004`] → [range that `PAY-001`] |
| `RULES-STANDIN-114` | [30 to 31.] → [30 to 31, and bytes 32 to 39, which are those of `PAY-037`.] |
| `RULES-STANDIN-138` | [and a `REFUND_TAKE_BACK`;] → [and a `REFUND_TAKE_BACK`, and, where it is 15 or higher, for a `PAYMENT` and a `PAYMENT_RETURN` those that `PAY-031` names and no others;] |
| `RULES-STANDIN-157` | [that `PAYOUT-062`] → [that `PAYOUT-062` names, and, where it is 15 or higher, those that `PAY-047`] |
| `RULES-TOKEN-059` | [that `PAYOUT-062`] → [that `PAYOUT-062` names, and, where it is 15 or higher, those that `PAY-047`] |
| `WORLD-005` | [§21.1, §22.1,] → [§21.1, §22.1, §23.1,] |
| `WORLD-007` | [If] → [Where the rules version is lower than 15, if] |
| `WORLD-304` | [1 to 14,] → [1 to 15,]; [and 21] → [and 21 other than 8 and 15] |
| `WORLD-270` (text) | [`domain_id = ledger(a)`,] → [`domain_id = ledger(a)` where the rules version is lower than 15,] |
| `WORLD-216` | [§20.1, §21.1,] → [§20.1, §21.1, §22.1, §23.1,] |
| `WORLD-109` | [13, 14,] → [13, 14, 15,]; [13, 14,] → [13, 14, 15,]; [13, 14,] → [13, 14, 15,]; [13, 14,] → [13, 14, 15,]; [13, 14,] → [13, 14, 15,]; [13, 14,] → [13, 14, 15,]; [13, 14,] → [13, 14, 15,]; [13, 14,] → [13, 14, 15,]; [13, 14,] → [13, 14, 15,]; [is 14,] → [is 14, 15, 17, 20 or 21, W35 where it is 15,] |
| `WORLD-165` (text) | [for a `PAYMENT`)] → [for a `PAYMENT` of a rules version below 15)] |
| `WORLD-295` (text) | [`domain_id` to `ledger(b)`,] → [`domain_id` to `ledger(b)` where the rules version is lower than 15,] |
| `WORLD-301` (text) | [ascending order,] → [ascending order, at rules version 15 in `domain_id`,] |
| `WORLD-1175` | [version is 14 or higher,] → [version is 14,] |
| `WORLD-1673` | [12, 13, 14] → [12, 13, 14, 15]; [§20.1, §21.1, §22.1] → [§20.1, §21.1, §22.1, §23.1] |
| `WORLD-1677` | [`refund_duplicate_permille` 0,] → [`refund_duplicate_permille` 0, the default return settings of §23.1 there but for `payment_return_permille = 0`,] |
| `WORLD-1778` | [`refund_duplicate_permille` 0,] → [`refund_duplicate_permille` 0, the default return settings of §23.1 there but for `payment_return_permille = 0`,] |

### 15 added to a list or a range alone (257)

`ENGINE-RUN-144`, `ENGINE-RUN-145`, `ENGINE-RUN-146`, `ENGINE-RUN-148`, `ENGINE-RUN-036`, `ENGINE-RUN-271`, `ENGINE-RUN-272`, `ENGINE-RUN-274`, `ENGINE-RUN-277`, `ENGINE-OPS-352`, `ENGINE-OPS-360`, `ENGINE-TICK-221`, `ENGINE-TICK-223`, `ENGINE-TICK-224`, `ENGINE-SETTLE-266`, `ENGINE-RUN-449`, `PROOF-575`, `PROOF-577`, `PROOF-646`, `PROOF-666`, `PROOF-597`, `PROOF-1452`, `PROOF-1484`, `PROOF-1532`, `PROOF-1602`, `PROOF-1605`, `PROOF-1762`, `PROOF-1812`, `PROOF-2216`, `RULES-PAYOUT-021`, `RULES-WIRE-124`, `RULES-WIRE-013`, `RULES-STANDIN-100`, `RULES-STANDIN-105`, `WORLD-243`, `WORLD-244`, `WORLD-303`, `WORLD-305`, `WORLD-344`, `WORLD-345`, `WORLD-346`, `WORLD-374`, `WORLD-375`, `WORLD-376`, `WORLD-377`, `WORLD-409`, `WORLD-410`, `WORLD-411`, `WORLD-412`, `WORLD-469`, `WORLD-202`, `WORLD-245`, `WORLD-419`, `WORLD-475`, `WORLD-085`, `WORLD-088`, `WORLD-091`, `WORLD-273`, `WORLD-276`, `WORLD-278`, `WORLD-279`, `WORLD-358`, `WORLD-359`, `WORLD-360`, `WORLD-361`, `WORLD-381`, `WORLD-382`, `WORLD-383`, `WORLD-384`, `WORLD-385`, `WORLD-423`, `WORLD-424`, `WORLD-425`, `WORLD-426`, `WORLD-427`, `WORLD-429`, `WORLD-498`, `WORLD-499`, `WORLD-500`, `WORLD-503`, `WORLD-280`, `WORLD-313`, `WORLD-325`, `WORLD-113`, `WORLD-121`, `WORLD-127`, `WORLD-128`, `WORLD-223`, `WORLD-225`, `WORLD-281`, `WORLD-282`, `WORLD-283`, `WORLD-284`, `WORLD-285`, `WORLD-286`, `WORLD-388`, `WORLD-389`, `WORLD-437`, `WORLD-438`, `WORLD-439`, `WORLD-512`, `WORLD-513`, `WORLD-514`, `WORLD-515`, `WORLD-312`, `WORLD-132`, `WORLD-150`, `WORLD-287`, `WORLD-289`, `WORLD-445`, `WORLD-364`, `WORLD-394`, `WORLD-447`, `WORLD-518`, `WORLD-519`, `WORLD-164`, `WORLD-538`, `WORLD-191`, `WORLD-194`, `WORLD-595`, `WORLD-596`, `WORLD-597`, `WORLD-598`, `WORLD-614`, `WORLD-629`, `WORLD-630`, `WORLD-632`, `WORLD-633`, `WORLD-634`, `WORLD-636`, `WORLD-642`, `WORLD-643`, `WORLD-644`, `WORLD-645`, `WORLD-646`, `WORLD-647`, `WORLD-650`, `WORLD-652`, `WORLD-653`, `WORLD-695`, `WORLD-696`, `WORLD-697`, `WORLD-698`, `WORLD-705`, `WORLD-721`, `WORLD-722`, `WORLD-723`, `WORLD-724`, `WORLD-726`, `WORLD-728`, `WORLD-729`, `WORLD-733`, `WORLD-766`, `WORLD-767`, `WORLD-768`, `WORLD-837`, `WORLD-778`, `WORLD-796`, `WORLD-797`, `WORLD-799`, `WORLD-800`, `WORLD-801`, `WORLD-802`, `WORLD-803`, `WORLD-809`, `WORLD-810`, `WORLD-811`, `WORLD-814`, `WORLD-817`, `WORLD-854`, `WORLD-855`, `WORLD-856`, `WORLD-857`, `WORLD-884`, `WORLD-885`, `WORLD-886`, `WORLD-887`, `WORLD-888`, `WORLD-890`, `WORLD-892`, `WORLD-893`, `WORLD-894`, `WORLD-895`, `WORLD-898`, `WORLD-942`, `WORLD-945`, `WORLD-947`, `WORLD-948`, `WORLD-949`, `WORLD-950`, `WORLD-955`, `WORLD-956`, `WORLD-957`, `WORLD-958`, `WORLD-959`, `WORLD-960`, `WORLD-961`, `WORLD-969`, `WORLD-971`, `WORLD-972`, `WORLD-973`, `WORLD-975`, `WORLD-984`, `WORLD-985`, `WORLD-986`, `WORLD-996`, `WORLD-998`, `WORLD-999`, `WORLD-1000`, `WORLD-1020`, `WORLD-1024`, `WORLD-1002`, `WORLD-1022`, `WORLD-1045`, `WORLD-1046`, `WORLD-1047`, `WORLD-1067`, `WORLD-1068`, `WORLD-1069`, `WORLD-1070`, `WORLD-1071`, `WORLD-1073`, `WORLD-1074`, `WORLD-1075`, `WORLD-1076`, `WORLD-1077`, `WORLD-1094`, `WORLD-1095`, `WORLD-1100`, `WORLD-1146`, `WORLD-1147`, `WORLD-1148`, `WORLD-1176`, `WORLD-1177`, `WORLD-1178`, `WORLD-1179`, `WORLD-1184`, `WORLD-1221`, `WORLD-1215`, `WORLD-1216`, `WORLD-1185`, `WORLD-1186`, `WORLD-1187`, `WORLD-1188`, `WORLD-1191`, `WORLD-1194`, `WORLD-1214`, `WORLD-1421`, `WORLD-1431`, `WORLD-1452`, `WORLD-1458`, `WORLD-1459`, `WORLD-1460`, `WORLD-1461`, `WORLD-1467`, `WORLD-1472`, `WORLD-1773`

## Annex 2: sentences of the design documents, decisions and examples that are in neither parent (176)

Compared with the nearest paragraph of a parent. Pure additions of a number to a list are left out.

| File | Old → new |
|---|---|
| `card-year-design.md` | [past-due mark, and] → [past-due mark,] |
| `card-year-design.md` | [Seven] → [Eight] |
| `decisions/interest.md` | [returned payment, since none exists,] → [returned payment, which rules version 15 brings (`payments.md`),] |
| `engine/engine-design.md` | [engine's check.] → [engine's check. At version 15 no accepted record addresses a LEDGER slot, and `card.issuer` writes `0..32` of a PAYMENT slot (`NC-GYM-CARD-ENGINE-OPS-302`).] |
| `engine/engine-design.md` | [`STANDIN_DAY_SUM`, `STANDIN_DAY_COUNT`,] → [`STANDIN_DAY_SUM`, `STANDIN_DAY_COUNT`, `PLACES`,]; [>= 6`] → [>= 6` only and `PLACES` at `R >= 15`] |
| `engine/engine-design.md` | [bits, as in version 8] → [bits, as at the versions before] |
| `engine/engine-design.md` | [for it] → [for it where the account has no dispute] |
| `proof/proof-design.md` | [(§3). `--rules-version 1\|2\|3\|4\|5\|6\|7\|8\|9\|10\|11\|12\|13\|14\|17\|20\|21`] → [(§3). `--rules-version 1\|2\|3\|4\|5\|6\|7\|8\|9\|10\|11\|12\|13\|14\|15\|17\|20\|21`]; [`--refund-take-back-permille` (§24.1),] → [`--refund-take-back-permille` (§24.1), only version 15 and higher the five of places and returns, from `--payment-places` to `--payment-again-days-max` (§25.1),]; [13, 14,] → [13, 14, 15,] |
| `proof/proof-design.md` | [VC12 (§24.4),] → [VC12 (§24.4), from version 15 on VY1 to VY10 (§25.4),] |
| `proof/proof-design.md` | [4 (§24.8),] → [4 (§24.8), `returns` at rules version 15: another 4 (§25.7),]; [That makes 76.] → [That makes 80.] |
| `proof/proof-design.md` | [X1, X2, X4] → [X1, X2, X4, X5, CD1 to CD9]; [X4 and X5] → [CD9 and PB1 to PB8] |
| `proof/proof-design.md` | [## 25.] → [## 25. Rules Version 15:] |
| `proof/proof-design.md` | [at every other] → [at every lower] |
| `proof/proof-design.md` | [and version 8**] → [and version 14**]; [at version 8] → [at version 14]; [the last APPROVAL] → [the last PAYOUT] |
| `proof/proof-design.md` | [\| VS1] → [\| — \| What a return does]; [VS1 to VS4, VS6, V13] → [does to the interest]; [and the flags] → [and the grace]; [of a well-formed] → [of a disputed account \| **Open** in the rules (`../rules/payments-design.md` §19). No]; [well-formed stream] → [No stream of this version has both]; [stream \| the images below (`NC-GYM-CARD-PROOF-1366`) \|] → [both \|] |
| `rules/card-numbers-examples.md` | [`PAYOUT_DAYS = 5` and] → [`PAYOUT_DAYS = 5`,]; [`PAYOUT_CYCLES = 6`,] → [`PAYOUT_CYCLES = 6` and `PLACES = 53`,]; [table has 63] → [table has 219] |
| `rules/credit-balance-design.md` | [bank \|] → [bank \| up to version 14]; [can come back up to] → [can come back. From]; [to version 14; §14.2 says what] → [From version 15 on it can:]; [what the version that allows it has to do] → [can: the payout stands and the balance rises (`payments-design.md` §9.4)]; [do \| —] → [§9.4) \| PAY-192] |
| `rules/credit-balance-design.md` | [**Payments completed**,] → [**Payments completed** (rules version 15, `payments-design.md`),]; [be refused. This area needs one term from it:] → [be refused. So]; [come back,] → [come back, is]; [§7.5 read it. Then a] → [§7.5 read it (`NC-GYM-CARD-RULES-PAY-192`). A]; [the room. Two sentences] → [the room. One sentence]; [this document hold] → [this document holds]; [up to that] → [up to]; [that version] → [to version 14]; [it paid for; and VC12, since money that] → [it paid for. VC12 holds as it is stated, because the payments of a statement keep what]; [that came in goes out again.] → [what came back.] |
| `rules/disputes-design.md` | [- **Returned payments.**] → [- **Returned payments** (rules version 15). A dispute that ends after the return is judged without the payment (`PAY-188`, `PAY-189`).]; [worked out anew.] → [worked out anew; what that changes is open (`payments-design.md` §19).] |
| `rules/interest-design.md` | [then result.] → [then result. Version 15 does so (`payments-design.md` §8).]; [cycle again, a] → [cycle again,]; [a version has to keep, or be able to work out:] → [again, version 15 keeps:] |
| `rules/interest-design.md` | [exists, and in none a] → [exists, and up to version 14 no]; [in `disputes-design.md` §7] → [in `disputes-design.md` §7, what a returned payment adds from version 15 on in `payments-design.md` §8] |
| `rules/payments-design.md` | [Stands on:] → [Stands on: `credit-balance-design.md` (rules version 14, payout of a credit balance and take-back of a refund) and what it stands on, above all]; [(rules version 8, interest at one rate), `approval-parts-design.md`] → [(rules version 8), `refunds-design.md`]; [(rules version 7, reversal] → [(rules version 9)]; [reversal and clearing in parts), `mid-year-rule-design.md`] → [9) and `disputes-design.md`]; [(rules version 5), `approval-life-design.md` (rules version 4)] → [(rules version 11)] |
| `rules/payments-design.md` | [\| Total Interest] → [Examples: `payments-examples.md`; those with payouts, refunds and disputes: PB1 to PB8]; [Interest of the period: the interest of the cycle and what was added \| `interest_sum` and those slots \|] → [PB8 of `versions-together-examples.md`] |
| `rules/payments-design.md` | [**Beside version 8.**] → [**Beside version 14.**]; [a version 8] → [a version 14]; [of version 8,] → [of version 14,]; [every AUTH, STATEMENT] → [every AUTH, STATEMENT, APPROVAL, REFUND, DISPUTE]; [STATEMENT and APPROVAL] → [DISPUTE and PAYOUT] |
| `rules/payments-design.md` | [from which version 8 forms] → [from which]; [day's addition] → [day's addition is formed (`INTEREST-033`, and `DISP-099` for an amount set aside)] |
| `rules/payments-design.md` | [11(a)-2) \| Nothing is paid out in this version.] → [11(a)-2) \| Version 14 pays it out.] |
| `rules/payments-design.md` | [With `Y] → [With `BASE]; [C + N)`,] → [C + N + F + D + Y)`,]; [N)`, version 8's `slot_count`:] → [Y)`, version 14's `slot_count` (`Y` the PAYOUT slots of an account):] |
| `rules/payments-design.md` | [m) = Y] → [m) = BASE] |
| `rules/payments-design.md` | [k) = Y] → [k) = BASE] |
| `rules/payments-design.md` | [`slot_count = Y] → [`slot_count = BASE] |
| `rules/payments-design.md` | [slots before `Y`] → [slots before `BASE`]; [their ids. The last APPROVAL slot is `Y − 1`, no longer `slot_count − 1`.] → [their ids.] |
| `rules/payments-design.md` | [Then come] → [Then come the refunds, the claims, the take-backs, the payouts and the verdicts, as at version 14, and]; [the due tests] → [the due tests, the disputes that lapse] |
| `rules/payments-design.md` | [An account that] → [**Refunds and take-backs** move what]; [that is not open is credited like any other. A payment counts for a due day] → [what is missing on the last statement]; [day as in `rules-design.md` §6.5:] → [statement as they move the balance,]; [by the] → [by the amount that the due test counts (`PAY-190`, `PAY-191`). The payments of the]; [the step that credits it.] → [the step come before them; the sums do not depend on it, and what a payment holds is weighed against the balance before the step's refunds.] |
| `rules/payments-design.md` | [part that version 8 multiplies] → [part that is multiplied]; [due day.] → [due day. Without returned payments it is what `INTEREST-034` and its successors compare, what the statement asks for less the payments and the refunds since (`PAY-187`). A disputed account is tested by what `DISP-086` asks for.] |
| `rules/payments-design.md` | [- **Merchant refunds.** The day figures are written after] → [**Where a dispute or]; [refund has lowered] → [refund has made what had to be paid smaller**, both]; [lowered the balance,] → [both the test]; [balance, and what is missing] → [test and the limit take that smaller amount, the one that `DISP-087` and `REFUND-049` give]; [missing on a statement falls with a refund of a purchase on it. The remade test takes] → [give on]; [takes the lesser] → [on the day]; [of the minimum and what was left of the statement on its due day, so refunds made since must be told apart by day.] → [of the return.] |
| `rules/payments-design.md` | [`purchases`, as version 8] → [`purchases`, as `LEDGER`]; [keeps it] → [keeps it (`INTEREST-033`)] |
| `rules/payments-design.md` | [shared with version 8] → [shared with `interest-design.md`] |
| `rules/payments-design.md` | [Nothing leaves an account in this version. For the area that pays a credit balance out, the bound above holds when a] → [A]; [room of §9.2.] → [room of §9.2 (`PAY-192`), so the bound above holds.]; [held is then] → [held is]; [credit limit is.] → [credit limit is: 99,999,999 are paid to an account that owes nothing and has a limit of 50,000, a payout is asked for, and 50,000 are paid. When the payment comes back the payout stands, and 50,000 are owed.] |
| `rules/payments-design.md` | [- **A credit balance paid out.**] → []; [payout is] → [payout is decided in the middle of]; [is a purchase to §9.3: it is made up to] → [of a step. It reads]; [to the room, with] → [reads the]; [held money taken off. Three sentences] → [held money]; [sentences of] → [money of the first day]; [of that area then end:] → [day that is still open there, so a payment]; [end: that an account in credit has passed both of its tests, that a payout never brings a fee, and that an account was never paid out more than came in for it. A payment] → [payment that]; [come back after it was paid out; the payout stands and the balance rises.] → [come back tomorrow holds its money today. The same room decides whether a refund can be taken back (`PAYOUT-037`).] |
| `rules/payments-design.md` | [\| A late fee is never more than the required minimum that was due immediately before] → [\| DV4, DV5 \| evaluated for accounts without a returned payment (`DISP-127`, `DISP-128`). On others]; [the fee (1026.52(b)(2)(i)(A)); for] → [the fee and the interest that]; [for a returned payment, before] → [that a return adds are not what]; [before the day] → [what the kept book]; [of the return (comments 52(b)(2)(i)-2.i and -2.ii)] → [of the disputes works out]; [-2.ii) \| The limit of §7.2 \|] → [out \|] |
| `rules/payments-design.md` | [days before it, as in version 8] → [days before it (`LIFE-142`)] |
| `rules/payments-design.md` | [- **Merchant refunds.**] → [\| Merchant refunds \|]; [purchase on it. The remade] → [purchase on it (§6.1). A]; [remade test] → [A test made again]; [test takes] → [again takes what had to be paid as it was on]; [takes the lesser] → [on the due day: a refund that came after the test does not help it (`AFTER_TEST`). PB3, PB5 and PB8]; [lesser of the minimum and what was left of the statement on its due day, so refunds made since must be told apart by day.] → [PB8 of `versions-together-examples.md` \|] |
| `rules/payments-design.md` | [- **Disputes.** The same for an] → [\| Disputes \| An]; [an amount in dispute on the due day. A fee] → [An amount]; [that is given] → [that is set aside is in no day figure and in no test. What a dispute gives]; [given back with a disputed item] → [gives back]; [that came back.] → [that came back (`PAY-188`, `PAY-189`), so a payment that was not honoured earns no fee back (PB6, PB7).]; [a credit for a dispute] → [a credit]; [both stand.] → [both stand. What else a return does to an account with a dispute is open (§19) \|] |
| `rules/payments-design.md` | [- **A] → [\| A]; [balance paid out.**] → [balance paid out \| §9.4.]; [A payout is] → [A payout can now be followed by]; [is a purchase to §9.3:] → [by a failed test, when the payment behind]; [§9.3: it is made up to the room, with held money taken off. Three sentences of that area then end: that] → [behind it comes back, and]; [an account in credit has passed both of its tests, that a payout never brings a fee, and that an account was never] → [an account can have been]; [more than] → [more than it gave for good. `PAYMENT` slots keep what]; [than came in for it. A payment can come back after] → [what came back, so VC12 holds as]; [after it was paid out; the payout stands and the balance rises.] → [as it is stated (PB1) \|] |
| `rules/payments-design.md` | [\| HR-Y6] → []; [\| A] → [\| A merchant takes a refund back \| It joins the missing amount again, unless the refund came after the]; [A test of the minimum made again] → [the test (PB4). Held money leaves it no room (PB2)]; [again \| in the cycle of the credit and the one after it \|] → [(PB2) \|] |
| `rules/payments-design.md` | [\| HR-Y4] → [\| `NC-GYM-CARD-RULES-PAY-187`]; [\| What a return names] → [\| What is missing and the full-balance test]; [names \| number, amount and time stamp; the whole payment] → [test \| 6.4] |
| `rules/payments-design.md` | [\| `NC-GYM-CARD-RULES-PAY-060`] → [\| `NC-GYM-CARD-RULES-PAY-188`]; [`NC-GYM-CARD-RULES-PAY-060` to `NC-GYM-CARD-RULES-PAY-065`, `NC-GYM-CARD-RULES-PAY-139` to `NC-GYM-CARD-RULES-PAY-141`] → [`NC-GYM-CARD-RULES-PAY-188` to `NC-GYM-CARD-RULES-PAY-189`]; [\| The test] → [\| The fee and the payments]; [test of the minimum made again, and its fee] → [payments of a statement, for a dispute that ends]; [fee \| 7] → [ends \| 14] |
| `rules/payments-design.md` | [\| `NC-GYM-CARD-RULES-PAY-011`] → [\| `NC-GYM-CARD-RULES-PAY-190`]; [`NC-GYM-CARD-RULES-PAY-011` to `NC-GYM-CARD-RULES-PAY-020`, `NC-GYM-CARD-RULES-PAY-110` to `NC-GYM-CARD-RULES-PAY-114`] → [`NC-GYM-CARD-RULES-PAY-190` to `NC-GYM-CARD-RULES-PAY-191`]; [`NC-GYM-CARD-RULES-PAY-114` \| The two records] → [`NC-GYM-CARD-RULES-PAY-191` \| Refunds]; [records and] → [Refunds and take-backs in]; [what is tested of them] → [what is missing]; [them \| 4.3] → [missing \| 6.1] |
| `rules/payments-design.md` | [] → [\| `NC-GYM-CARD-RULES-PAY-192`]; [\| The place] → [\| The room inside a step]; [place \| Outcome] → [step \| 9.4] |
| `rules/payments-design.md` | [\| `NC-GYM-CARD-RULES-PAY-108`] → [\| `NC-GYM-CARD-RULES-PAY-193`]; [`NC-GYM-CARD-RULES-PAY-108` to `NC-GYM-CARD-RULES-PAY-109`] → [`NC-GYM-CARD-RULES-PAY-193` to `NC-GYM-CARD-RULES-PAY-194`]; [What a time stamp decides] → [What a checker passes over on a disputed account]; [decides \| 5.4] → [account \| 12, 19] |
| `rules/payments-design.md` | [- **A complete statement.** The PAYMENT slots list] → [5. What becomes of]; [list a statement's payments with their days, and those that came back. A] → [of a]; [late fee can] → [late fee that a dispute gave back, when the payment for which the test had failed or passed then comes back. 30,000]; [stand on] → [stand on a statement with a minimum of 2,500, 28,000 of them are disputed, and]; [on the statement after] → [and the 2,000 that are left are paid a day late. The fee of 2,500 goes back with]; [after the one whose] → [with the dispute (`DISP-089`). Then the 2,000 come back. `PAY-065` charges nothing, because the]; [whose minimum it] → [the minimum]; [it is for;] → [minimum is recorded as missed already. With]; [for; the slot names both cycles. A statement whose late] → [With the kept book worked out anew, as `disputes-design.md` §13 asks, the]; [late fee was corrected because its pa |
| `rules/payments-design.md` | [- **A second rate.**] → [6. What the interest of a disputed account becomes when a payment comes back.]; [rate.** A] → [back. A purchase of 30,000 on 1 January, 28,000 of it disputed on 3 January, 2,000 paid on 20 January and back on 28 January, on an account whose late fees are 0. The account without the]; [A payment that comes back undoes its division. Each balance rises by] → [the payment has 52,000 cent-days after]; [by the difference between] → [after the step: `2,000 × 23` for]; [between the division] → [for the missed statement and `2,000 × 3` since. What is kept in HISTORY as missing was written when the statement was cut,]; [division with it and without] → [cut, with the disputed amount in]; [it, and each has day figures and an amount missing of its own. **Accrued deferred interest follows the same rule and the same 60 days: a payment that comes back has completed no offer.** W |
| `rules/payments-examples.md` | [= 4`,] → [= 4`, `F = 0`, `D = 0`, `PAYOUT_DAYS = 5`, `PAYOUT_CYCLES = 0`,] |
| `rules/payments-examples.md` | [request alone.] → [request alone. Every request reads the chip (`entry_mode` 1), is neither an estimate nor an extending request, and every clearing has `part` 0 and `more` 0.] |
| `rules/payments-examples.md` | [55`, slot 17] → [55`, slot 31]; [and slot 73] → [and slot 87]; [`record_crc32 = 0x5E2CCA07`:] → [`record_crc32 = 0xDAEE7D52`:] |
| `rules/payments-examples.md` | [00000000 00000000 07ca2c5e] → [00000000 00000000 527deeda] |
| `rules/payments-examples.md` | [`record_crc32 = 0x9666C8D9`:] → [`record_crc32 = 0x12A47F8C`:] |
| `rules/payments-examples.md` | [00000000 00000000 07ca2c5e] → [00000000 00000000 8c7fa412] |
| `rules/refunds-design.md` | [a refund.** No version up to this one] → [a refund.** Version 15]; [can return a payment.] → [can return one (`payments-design.md`).]; [REFUND slot would change if] → [REFUND slot changes when]; [if one were] → [when one is]; [it is for the version that brings it.] → [it is in `payments-design.md` §7 and §14.] |
| `rules/rules-design.md` | [a refund),] → [a refund), `payments-design.md` (rules version 15, a place for each payment, and payments that come back),] |
| `rules/rules-design.md` | [sends back, and] → [sends back,]; [and the issuer.] → [and the issuer, and from version 15 on the return of a payment.] |
| `rules/rules-design.md` | [14`, "version] → [14`, "version 15" every run with `R >= 15`, "version]; [>= 21`.] → [>= 21`. What a section says of the window of payment numbers, §5.6 above all, ends before version 15, and each such place says so.] |
| `rules/rules-design.md` | [(`approval-kinds-design.md` §1).] → [(`approval-kinds-design.md` §1). A stream with `R = 15` addresses its payments to other slots, so none has both versions; `payments-design.md` §1 compares the two.] |
| `rules/rules-design.md` | [+ D)`, from] → [+ D)`, in]; [version 14 on] → [version 14]; [+ Y)`,] → [+ Y)`, from version 15 on more by `A × (PLACES + 25)`,] |
| `rules/rules-design.md` | [in version] → [in version 15, 20, or, in version] |
| `rules/rules-design.md` | [are (§4.4).] → [are (§4.4). At version 15 no record addresses a LEDGER slot, and `32..40` is settlement's.] |
| `rules/rules-design.md` | [version 13 and] → [version 13]; [in version 14.] → [in version 14 and `payments-design.md` §6 in version 15.]; [§6 names, and] → [§6 names,]; [`credit-balance-design.md` §6] → [`credit-balance-design.md` §6 names, and in version 15 those that `payments-design.md` §5] |
| `rules/rules-design.md` | [by it,] → [by it, at version 15 once no payment behind it can come back any more,] |
| `rules/rules-design.md` | [(`payments-design.md` §7.2).] → [(`payments-design.md` §7.2). In version 9 it is what refunds have left of that minimum (`refunds-design.md` §7.4).] |
| `rules/rules-design.md` | [of version] → [of version 15 in `payments-examples.md`, those of version] |
| `rules/rules-design.md` | [those of] → [those of payments that come back HR-Y1 to HR-Y10 in `payments-design.md` §15, those of] |
| `rules/rules-design.md` | [13, 14,] → [13, 14, 15,]; [2 to 255] → [2 to 255; in version 15 `PLACES` `2 × C + 51` to 65,535] |
| `rules/rules-design.md` | [in version] → [in version 15 also 20 `PAYMENT_RETURN`, in version] |
| `rules/rules-design.md` | [a refund;] → [a refund; 15, with these, a place for each payment and the return of one;] |
| `rules/rules-design.md` | [back (`disputes-design.md` §10);] → [back (`disputes-design.md` §10), and in version 15 with the interest that returned payments have added in the cycle (`payments-design.md` §8);] |
| `rules/rules-design.md` | [credit limit,] → [credit limit, at version 15 after 60 days,] |
| `rules/stand-in-complete-examples.md` | [`PAYOUT_DAYS = 5` and] → [`PAYOUT_DAYS = 5`,]; [`PAYOUT_CYCLES = 6`.] → [`PAYOUT_CYCLES = 6` and `PLACES = 53`.] |
| `rules/stand-in-complete-examples.md` | [which stay zero,] → [which stay zero; PAYMENT 63 to 116 and 117 to 170, the place of payment number `m` of account 0 being `63 + m`; HISTORY 171 to 218, whose bytes are not stated;]; [`slot_count = 63`.] → [`slot_count = 219`.] |
| `rules/stand-in-complete-examples.md` | [paid to it,] → [paid to it on 1 January, 69 days before. That money is no longer held (`payments-design.md` §9.2),] |
| `rules/stand-in-complete-examples.md` | [that differ: `HOLD_DAYS] → [that differ: `DAYS]; [`HOLD_DAYS = 2`.] → [`DAYS = 80`. So there are three statements for each account, and the APPROVAL slots begin with 11 and 31.] |
| `rules/stand-in-complete-examples.md` | [\| 1 Jan] → [\| 10 Mar] |
| `rules/stand-in-complete-examples.md` | [\| 1 Jan] → [\| 10 Mar] |
| `rules/stand-in-complete-examples.md` | [\| 1 Jan] → [\| 10 Mar] |
| `rules/stand-in-complete-examples.md` | [\| 1 Jan] → [\| 10 Mar] |
| `rules/stand-in-complete-examples.md` | [\| **1 Jan] → [\| **10 Mar] |
| `rules/stand-in-complete-examples.md` | [\| 1 Jan] → [\| 10 Mar] |
| `rules/stand-in-complete-examples.md` | [\| 1 Jan] → [\| 10 Mar] |
| `rules/stand-in-complete-examples.md` | [\| **1 Jan] → [\| **10 Mar] |
| `rules/stand-in-complete-examples.md` | [\| **1 Jan] → [\| **10 Mar]; [\| APPROVAL 7:] → [\| APPROVAL 11:]; [30,000; APPROVAL 27:] → [30,000; APPROVAL 31:] |
| `rules/stand-in-complete-examples.md` | [slot is 63] → [slot is 219]; [63 here.] → [219 here. A `PAYMENT` is addressed to the place of its number.] |
| `rules/stand-in-complete-examples.md` | [The report reaches] → [**What version 15 adds.** A payment stands in]; [reaches the issuer, the record leg does not. The answer in time] → [in the place of its number, and bytes 32 to 39 of LEDGER hold interest that returned payments added, 0 here. So `payments_window`, `payments_owed` and `payment_next` of S63 and S64 are not there, and what was paid is read]; [time at 12:30 marks the block, and the step of midnight ends it. The issuer knows of the approval, and] → [read at]; [and its recorded amount is 0 at that step: one approval on each side, 20,000 and 0, one break. The record leg comes at 01:30 on the next day. It mends the approval, whose hold opens at 02:00, and not the break. A judge of `standin_breaks` has to take the amoun] → [at its places:] |
| `rules/stand-in-complete-examples.md` | [Example \| When] → [Example \| At the end]; [When \| State at version 17 \|] → [end \|] |
| `rules/stand-in-complete-examples.md` | [\| **1 Jan 10:00**] → [\| S63]; [10:00** \| **state** \| APPROVAL 7: `state` 0,] → [S63 \| PAYMENT 63:]; [`legs` 1, `hold` 0; APPROVAL 8:] → [`legs` 1, `amount` 3,000, `held` 0,]; [8: `state` 0,] → [0, `state` 1, `credited_day` 21,184; PAYMENT 64:]; [`legs` 1, `hold` 0; AUTH 1: `open_to_buy` 100,000] → [`legs` 1, `amount` 4,000, `held` 0, `state` 1, `credited_day` 21,184] |
| `rules/stand-in-complete-examples.md` | [\| **1 Jan 10:00**] → [\| S64]; [10:00** \| **state** \| APPROVAL 7: `state` 0,] → [S64 \| PAYMENT 63:]; [`legs` 1, `hold` 0; APPROVAL 8:] → [`legs` 1, `amount` 3,000, `held` 0,]; [8: `state` 0,] → [0, `state` 1, `credited_day` 21,184; PAYMENT 64:]; [`legs` 1, `hold` 0; AUTH 1: `open_to_buy` 100,000] → [`legs` 1, `amount` 4,000, `held` 0, `state` 1, `credited_day` 21,184] |
| `rules/versions-together-examples.md` | [CD1 to CD8] → [CD1 to CD9] |
| `rules/versions-together-examples.md` | [\| CD1] → [\| PB1]; [CD1 to CD8] → [PB1 to PB8]; [CD8 \| payouts] → [PB8 \| payments that come back beside payouts, refunds]; [payouts and take-backs beside interest,] → [refunds and]; [interest, disputes and estimates] → [and disputes]; [estimates \| 14] → [disputes \| 15] |
| `rules/versions-together-examples.md` | [X1 to X5 and] → [X1 to X5,]; [CD1 to CD8] → [CD1 to CD9 and PB1 to PB8] |
| `rules/versions-together-examples.md` | [### CD6.] → [### CD9.]; [CD6. The] → [CD9. The day on which a]; [The refund of] → [a refund stood is not given back]; [of a disputed purchase is taken back while the claim is open] → [back a second time] |
| `rules/versions-together-examples.md` | [5,000 of 20,000] → [5,000]; [20,000 are] → [5,000 are bought on 5 January, refunded on the 13th and the refund is]; [taken back before] → [taken back on]; [before the network's report.] → [on the 14th. Up to the 20th the purchase counts on fifteen days, the 13th left out: 75,000 cent-days. From the day of the claim on it is set aside. When the cardholder wins, those fifteen days go back and nothing is left.]; [report. The step finds both: the report opens the approval with 20,000,] → [left. The 13th brought nothing]; [20,000, and the same step leaves 15,000 held (`LIFE-119`, `LIFE-086`).] → [nothing and gives nothing back (`PAYOUT-138`).]; [that takes a reversal before] → [that takes]; [before the report as the end of the approval holds nothing.] → [takes the refund off that day twice leaves 5,000.] |
| `rules/versions-together-examples.md` | [\| 6 Mar] → [\| 14 Jan]; [refund 0, 100,000,] → [refund 0, 5,000,] |
| `rules/versions-together-examples.md` | [\| **2] → [\| **24]; [**2 Jan 00:30**] → [**24 Jan 00:00**]; [3: `interest_sum`] → [3: `interest_sum` 75,000, `posted_balance`] |
| `rules/versions-together-examples.md` | [**25 Jan 11:00**] → [**25 Jan 00:00**]; [LEDGER 3:] → [LEDGER 3: `interest_sum` 0,]; [3: `posted_balance` 100,000, `confirmed_holds`] → [0, `posted_balance`] |
| `rules/versions-together-examples.md` | [## Payouts] → [## Payments that come back beside payouts, refunds]; [Payouts and take-backs beside interest,] → [refunds and]; [interest, disputes and estimates] → [and disputes] |
| `rules/versions-together-examples.md` | [] → [`PAYMENT_RETURN` names the payment by its number, its amount and its time.]; [The slots] → [time. The place of payment `m`]; [account 0 behind its approvals follow from `DAYS`, `F` and `D`;] → [account 0 is the PAYMENT slot that]; [each example names those] → [each example names. `PLACES` is the least]; [those that it reads.] → [least that is allowed.] |
| `rules/versions-together-examples.md` | [### CD2.] → [### PB1.]; [CD2. A dispute] → [PB1. A payment]; [dispute is credited] → [payment is paid out]; [credited and paid out, and then the merchant returns the money] → [out and comes back] |
| `rules/versions-together-examples.md` | [An estimate of 140,000 is approved against] → [99,999,999 are paid to an account that owes nothing and has]; [limit of 100,000 and a credit] → [limit of 50,000. All]; [credit of 50,000, and its hold lasts thirty days (rules version 13). On 23 January, after an ordinary hold would have ended,] → [All of it is held (`PAY-075`), so]; [the room] → [the room on the pay day]; [room is `100,000] → [day is `50,000 + 99,999,999]; [`100,000 − 140,000] → [99,999,999 − 99,999,999]; [140,000 = −40,000`: 10,000 of the] → [99,999,999 = 50,000` (`PAY-192`), and]; [50,000 go out,] → [50,000 go out with the mark `HELD_BACK`. The payment comes back two days later. The payout stands,]; [out, and the payout is marked as held back. The clearing then ends at the limit.] → [stands, and 50,000 are owed.]; [program that ends] → [program that pays out]; [ends the hold after seven days pays 50,000, and the clearin |
| `rules/versions-together-examples.md` | [payment 0, 50,000] → [payment 0, 99,999,999] |
| `rules/versions-together-examples.md` | [\| **24] → [\| **9]; [**state** \| APPROVAL 7:] → [**state** \| PAYOUT 17:]; [`state` 1, `hold` 140,000; PAYOUT 19:] → [`state` 1,]; [19: `amount` 10,000,] → [1, `amount` 50,000, `day` 21,191,]; [3: `posted_balance` −40,000;] → [3: `posted_balance` −99,949,999;]; [1: `open_to_buy` 0] → [1: `open_to_buy` 0; PAYMENT 31: `state` 1, `held` 99,999,999] |
| `rules/versions-together-examples.md` | [\|] → [\| 10 Jan 10:10 \| `PAYMENT_RETURN` account 0, payment 0, 99,999,999 of]; [10:10 \| `PAYMENT` account 0, payment 0, 50,000 \|] → [10:10 \|] |
| `rules/versions-together-examples.md` | [**state** \| DISPUTE 17:] → [**state** \| PAYMENT 31:]; [17: `state` 1, `refunded` 60,000;] → [31: `state` 2, `returned_day` 21,193;]; [3: `posted_balance`] → [3: `posted_balance` 50,000; AUTH 1: `open_to_buy`] |
| `rules/versions-together-examples.md` | [### CD5. An estimate keeps its] → [### PB2. Held]; [its money back] → [Held money leaves no room]; [back for thirty days] → [room for a take-back] |
| `rules/versions-together-examples.md` | [An estimate] → [A purchase]; [estimate of 140,000] → [purchase of 50,000]; [140,000 is approved against] → [50,000 is refunded, and 30,000 are paid that nobody owes. With]; [against a] → [With a hold of 10,000 the take-back of the refund needs `−30,000 + 10,000 + 50,000 = 30,000` of the]; [limit of 100,000] → [limit of 50,000. But the 30,000 can still come back,]; [100,000 and a credit of 50,000, and its hold lasts thirty days (rules version 13). On 23 January, after an ordinary hold] → [back, and then 60,000]; [hold would have ended,] → [60,000 would be owed:]; [ended, the room] → [owed: the take-back]; [room is `100,000 − 140,000 = −40,000`: 10,000 of the 50,000 go out, and the payout is marked as held back. The clearing then ends at the limit.] → [take-back is refused (`PAY-192`, `PAYOUT-038`).]; [program that ends] → [program that leaves held money out of]; [ends the hold after seve |
| `rules/versions-together-examples.md` | [\| 6 Mar] → [\| 3 Jan]; [refund 0, 100,000,] → [refund 0, 50,000,] |
| `rules/versions-together-examples.md` | [\| **9] → [\| **3]; [`state` 1, `debit` 30,000,] → [`state` 1, `legs` 1,]; [30,000, `marks` 0;] → [1, `marks` 8;]; [3: `posted_balance` 0] → [3: `posted_balance` −30,000; PAYMENT 33: `held` 30,000; AUTH 1: `open_to_buy` 40,000] |
| `rules/versions-together-examples.md` | [### T5. Taken] → [### PB3. A refund and a payment settle a statement, and the payment comes]; [Taken back and charged all the same] → [comes back] |
| `rules/versions-together-examples.md` | [`R = 14`,] → [`R = 15`,]; [`DAYS = 91`.] → [`DAYS = 60`, `LATE_FEE_FIRST = 3,000`.] |
| `rules/versions-together-examples.md` | [Statement 2] → [Statement 0]; [on 1 March] → [on 1 January]; [on 24 March (day 21,267). The] → [on 24 January. 40,000 are refunded and 60,000 paid. On 28 January the 60,000 come back, and they alone are missing, since the]; [The refund stands on 5 March only. Nothing] → [the refund has lowered what]; [Nothing is paid, so interest counts] → [what is kept as missing (`PAY-190`): `60,000 × 23 + 60,000 × 3 = 1,560,000` for the days]; [from the cut: 23 days from 2] → [from the cut]; [to 24 March at 100,000, less] → [to 24 January and]; [less the one day on which the refund stood (`PAYOUT-136`), 2,200,000. Nothing] → [and the three since. The minimum of 2,500]; [Nothing is past due: the minimum is asked only of what a refund never took off.] → [2,500 is missed and its fee charged.]; [program that forgets] → [program that keeps]; [forgets the day shows 2,300,000, and one that leaves the refund |
| `rules/versions-together-examples.md` | [\| **26 Mar] → [\| **25 Jan]; [**state** \| REFUND 19: `state` 2;] → [**state** \|]; [LEDGER 3: `past_due`] → [LEDGER 3: `posted_balance` 0, `interest_sum`]; [`grace` 0, `interest_sum` 0, `posted_balance` 100,000] → [`grace` 0, `past_due` 0] |
| `rules/versions-together-examples.md` | [\| 10] → [\| 28]; [10:10 \| `REFUND`] → [10:10 \| `PAYMENT_RETURN`]; [account 0, refund 0 of request] → [account 0, payment]; [0, 60,000] → [0, 60,000 of 20 Jan 10:10] |
| `rules/versions-together-examples.md` | [\| **9] → [\| **28]; [**state** \| REFUND 15: `state` 1, `debit` 30,000, `marks` 0;] → [**state** \|]; [3: `posted_balance` 0] → [3: `posted_balance` 62,500, `interest_sum` 1,560,000, `grace` 2, `past_due` 1, `cycle_late_fee` 2,500; PAYMENT 43: `state` 2, `marks` 2, `fee_charged` 2,500] |
| `rules/versions-together-examples.md` | [### CD6.] → [### PB4.]; [CD6. The] → [PB4. The same with a]; [The refund of a disputed purchase is] → [a refund that was]; [taken back while the claim is open] → [taken back] |
| `rules/versions-together-examples.md` | [1] → [The refund of 40,000 stands on 10]; [1 January ends with 5,000 posted and adds 5,000. The step of 3 Jan 01:00 posts 3,000, credits 2,000 and closes 2 January. Of its money `u = min(3,000, 8,000 − 2,000) = 3,000` is owed from the end of the step on only (`REFUND-086`), so 2 January adds `8,000 − 2] → [10 January only,]; [and the sum is 8,000. A program that takes] → [and the whole 100,000 are paid on the 20th. When they come back, 100,000 are missing again (`PAY-191`). The day on which]; [the refund] → [the refund stood is taken]; [refund off the money of the step first has `u] → [taken off (`PAY-142`, `PAYOUT-136`): `100,000 × 23 − 40,000 × 1 + 100,000 × 3]; [`u = 1,000` and a sum of 10,000.] → [3 = 2,560,000`.] |
| `rules/versions-together-examples.md` | [\| 2] → [\| 28]; [10:10 \| `PAYMENT`] → [10:10 \| `PAYMENT_RETURN`]; [payment 0, 30,000] → [payment 0, 100,000 of 20 Jan 10:10] |
| `rules/versions-together-examples.md` | [\| **25] → [\| **28]; [`posted_balance` 100,000, `confirmed_holds`] → [`posted_balance` 100,000, `interest_sum` 2,560,000, `grace` 2, `past_due` 1, `cycle_late_fee`] |
| `rules/versions-together-examples.md` | [### W04. Two parts, together] → [### PB5. The fee after a refund that left]; [than the approval] → [than the minimum] |
| `rules/versions-together-examples.md` | [`R = 13`,] → [`R = 15`,]; [= 1`, `D] → [= 1`, `LATE_FEE_FIRST]; [`D = 1`.] → [`LATE_FEE_FIRST = 3,000`.] |
| `rules/versions-together-examples.md` | [Statement 2 closes] → [10,000 stand]; [closes on 1 March] → [stand on statement 0,]; [March with 100,000, due on 24 March (day 21,267). The] → [0, with a minimum of 2,500. A]; [The refund stands on 5 March only. Nothing] → [A refund of 9,000 leaves 1,000 to pay, so 1,000]; [Nothing is paid, so interest counts from] → [1,000 is what]; [from the cut: 23 days from 2] → [what the payment of 2,500 had]; [2 to 24 March at 100,000, less] → [had to cover. When it comes back,]; [less the one day on which the refund stood (`PAYOUT-136`), 2,200,000. Nothing] → [back, the fee]; [Nothing is past due: the minimum is asked only of what a refund never took off.] → [fee is no more than that (`PAY-063`): 1,000.]; [program that forgets the day shows 2,300,000, and one that leaves the refund on the statement shows 0.] → [program that reads `minimum_due` charges 2,500.] |
| `rules/versions-together-examples.md` | [\| 2] → [\| 28]; [10:10 \| `PAYMENT`] → [10:10 \| `PAYMENT_RETURN`]; [payment 0, 30,000] → [payment 0, 2,500 of 20 Jan 10:10] |
| `rules/versions-together-examples.md` | [\| **10] → [\| **28]; [**state** \| DISPUTE 17: `state` 1, `refunded` 60,000;] → [**state** \|]; [3: `posted_balance` 0] → [3: `posted_balance` 2,000, `past_due` 1, `cycle_late_fee` 1,000; PAYMENT 33: `held` 1,500, `fee_charged` 1,000] |
| `rules/versions-together-examples.md` | [### CD7. The] → [### PB6. A]; [The dispute] → [A dispute that]; [dispute is decided before] → [that is won after]; [before the refund is taken] → [after the payment came] |
| `rules/versions-together-examples.md` | [`R = 13`, `F] → [`R = 15`, `D]; [= 1`, `D] → [= 1`, `LATE_FEE_FIRST]; [`D = 1`.] → [`LATE_FEE_FIRST = 3,000`.] |
| `rules/versions-together-examples.md` | [] → [The payment of the whole statement comes back, and the minimum of 2,500 is charged as a fee. Then 28,000 of the 30,000 turn out to be wrong.]; [The statement of 1 February] → [The statement should have asked for 2,000, and nothing that stands was paid on it (`PAY-189`). So the fee]; [is not paid by its due day, so February charges 50,000 for 28 days, 920,] → [is not undone; it may be 2,000 at most,]; [920, and the payment of 60,000 leaves a credit of 9,080 on the statement of 1 March. The purchase of 90,000 on 5 March stands for ten days, on which `90,000 − 9,080` are owed: 809,200 cent-days, 532 of interest. The statement of 1 April would be the second in ] → [most, and 500 go back (`DISP-089`).]; [program that pays before] → [program that counts]; [before the interest sends 9,080 and leaves a statement of 532.] → [counts the 30,000 that came back as paid gives the whole fee back. |
| `rules/versions-together-examples.md` | [\| 2] → [\| 28]; [10:10 \| `PAYMENT`] → [10:10 \| `PAYMENT_RETURN`]; [0, 30,000] → [0, 30,000 of 20 Jan 10:10] |
| `rules/versions-together-examples.md` | [\| **12] → [\| **28]; [**state** \| DISPUTE 17: `state` 2, `credited` 60,000;] → [**state** \|]; [3: `posted_balance` 0] → [3: `posted_balance` 32,500, `cycle_late_fee` 2,500; PAYMENT 33: `state` 2, `fee_charged` 2,500] |
| `rules/versions-together-examples.md` | [\| **12] → [\| **30]; [\| DISPUTE 17:] → [\| DISPUTE 15:]; [2, `credited` 60,000;] → [2, `credited` 28,000, `fee_credited` 500;]; [3: `posted_balance` 0] → [3: `posted_balance` 4,000] |
| `rules/versions-together-examples.md` | [### T11.] → [### PB7.]; [T11. The report comes] → [PB7. The same]; [after the end of the block] → [after the next statement] |
| `rules/versions-together-examples.md` | [`R = 14`, `F = 1`,] → [`R = 15`,]; [`DAYS = 80`.] → [`DAYS = 40`, `LATE_FEE_FIRST = 3,000`.] |
| `rules/versions-together-examples.md` | [The cardholder claims 30,000] → [The payment comes back on 5 February, when statement 1 is cut with a balance]; [30,000 of 1 January, pays] → [balance of 0. The fee is charged in]; [pays the balance] → [in the cycle of statement 2, but it is the fee for missing statement 0,]; [balance and has no credit while] → [0, and]; [while the claim is open. The asked payout] → [and the place]; [of the 10th falls on 15 March, the day on which] → [of the payment says so (`PAY-188`). So]; [the dispute lapses in the cardholder's favour. The disputes come first (`PAYOUT-036`), so the credit] → [the dispute gives 500]; [credit of that day is paid out: 30,000.] → [500 of it back here too.]; [program that pays before] → [program that takes it for]; [before the lapse finds a balance] → [for the fee]; [balance of 0, ends the request and leaves 30,000 on the account.] → [fee of statement 1, which asked for n |
| `rules/versions-together-examples.md` | [\| 2 Jan] → [\| 5 Feb]; [10:10 \| `PAYMENT`] → [10:10 \| `PAYMENT_RETURN`]; [0, 30,000] → [0, 30,000 of 20 Jan 10:10] |
| `rules/versions-together-examples.md` | [\| **9 Jan] → [\| **5 Feb]; [**state** \| REFUND 15: `state` 1, `debit`] → [**state** \| STATEMENT 6: `new_balance` 0, `payments`]; [`debit` 30,000, `marks`] → [`payments` 30,000, `late_fee`]; [3: `posted_balance` 0] → [3: `posted_balance` 32,500, `past_due` 0, `cycle_late_fee` 2,500; PAYMENT 37: `state` 2, `marks` 2, `credited_cycle` 1, `returned_cycle` 2, `fee_charged` 2,500] |
| `rules/versions-together-examples.md` | [\| 1 Jan 13:10] → [\| 6 Feb 10:10]; [request 0, 30,000,] → [request 0, 28,000,] |
| `rules/versions-together-examples.md` | [\| 12 Jan] → [\| 7 Feb]; [the cardholder, 60,000] → [the cardholder, 28,000] |
| `rules/versions-together-examples.md` | [\| **12 Jan] → [\| **7 Feb]; [2, `credited` 60,000;] → [2, `credited` 28,000, `fee_credited` 500;]; [3: `posted_balance` 0] → [3: `posted_balance` 4,000] |
| `rules/versions-together-examples.md` | [### CD4. Taken back] → [### PB8. A refund]; [due day] → [due day does not help the payment that came back] |
| `rules/versions-together-examples.md` | [`R = 13`,] → [`R = 15`,]; [= 1`, `D] → [= 1`, `LATE_FEE_FIRST]; [`D = 1`.] → [`LATE_FEE_FIRST = 3,000`.] |
| `rules/versions-together-examples.md` | [The] → [As PB5, but the]; [The refund stands] → [the refund of 9,000 comes]; [stands on] → [comes on 26 January, two days after]; [the due day, 24 March, so] → [the due day. The test had passed with]; [so the statement counts] → [with the payment alone, and it is made again]; [counts as paid in full (`PAYOUT-137`),] → [again as it stood on that day (`DISP-161`, `AFTER_TEST`): 2,500 were missing]; [(`PAYOUT-137`), and the next day's take-back does not open it again: no interest and nothing past due, and 100,000 owed in the new cycle.] → [missing and 2,500 are charged.]; [program that judges] → [program that counts]; [judges the due day again from the table of the 26th] → [counts the refund]; [26th charges 2,300,000.] → [refund charges 1,000.] |
| `rules/versions-together-examples.md` | [\| 2] → [\| 28]; [10:10 \| `PAYMENT`] → [10:10 \| `PAYMENT_RETURN`]; [payment 0, 30,000] → [payment 0, 2,500 of 20 Jan 10:10] |
| `rules/versions-together-examples.md` | [\| **9] → [\| **28]; [REFUND 15: `state` 1, `debit` 30,000,] → [REFUND 15:]; [30,000, `marks` 0;] → [15: `marks` 4;]; [3: `posted_balance` 0] → [3: `posted_balance` 3,500, `past_due` 1, `cycle_late_fee` 2,500; PAYMENT 33: `held` 0, `fee_charged` 2,500] |
| `world/world-design.md` | [**Seventeen] → [**Eighteen]; [back, version] → [back, version 15, in which each payment has a slot and can come back, version]; [the numbers 15,] → [the numbers] |
| `world/world-design.md` | [more (§21.5), and] → [more (§21.5),]; [thirteen more (§22.5);] → [thirteen more (§22.5), and version 15 ten more (§23.5);] |
| `world/world-design.md` | [Nineteen] → [Twenty] |
| `world/world-design.md` | [§21.1, §22.1,] → [§21.1, §22.1, §23.1,]; [13, 14,] → [13, 14, 15,] |
| `world/world-design.md` | [+ F)` (`NC-GYM-CARD-WORLD-798`).] → [+ F)` (`NC-GYM-CARD-WORLD-798`), and a version 15 world `A · (payment_places + 25)` slots more behind all others (§23.3).] |
| `world/world-design.md` | [a version] → [a version 15 manifest seven more (§23.3), a version] |
| `world/world-design.md` | [§21.1, §22.1,] → [§21.1, §22.1, §23.1,] |
| `world/world-design.md` | [in §22.4,] → [in §22.4, W35, of streams of version 15 and higher only, in §23.4,] |
| `world/world-design.md` | [with `rules_version`] → [with `rules_version` 15 also 5 to 12, 14, 15 and 20, with `rules_version`]; [12, 14, 15] → [12, 14, 15, 17]; [15 and 17] → [17 and 20]; [for version] → [for version 15 §23.4, for version]; [13, 14,] → [13, 14, 15,] |
| `world/world-design.md` | [PAYOUT slots (§22.6).] → [PAYOUT slots (§22.6), version 15 the returns and `A · (payment_places + 25)` slots (§23).] |
| `world/world-design.md` | [(§22.6), from] → [(§22.6), from 15 on those of returns (§23.6), from] |
| `world/world-design.md` | [§21.1, §22.1,] → [§21.1, §22.1, §23.1,] |
| `world/world-design.md` | [those of] → [those of 15, the first 168 those of]; [the first 164] → [the first 174]; [§21.5, §22.5,] → [§21.5, §22.5, §23.5,]; [The numbers 149] → [The numbers 159] |
| `world/world-design.md` | [158 for] → [158 for 15, the first 168 for]; [the first 164] → [the first 174] |
| `world/world-design.md` | [2 to 14,] → [2 to 15,]; [3 to 14,] → [3 to 15,]; [4 to 14,] → [4 to 15,]; [5 to 14,] → [5 to 15,]; [6 to 14,] → [6 to 15,]; [7 to 14,] → [7 to 15,]; [13, 14,] → [13, 14, 15,]; [13, 14,] → [13, 14, 15,]; [13, 14,] → [13, 14, 15,]; [13, 14,] → [13, 14, 15,]; [13, 14,] → [13, 14, 15,]; [13, 14,] → [13, 14, 15,]; [version 14,] → [version 14, 15,]; [of §22.1,] → [of §22.1, one of version 15, 17, 20 or 21 without those of §23.1,] |
| `world/world-design.md` | [13, 14,] → [13, 14, 15,]; [13, 14,] → [13, 14, 15,]; [13, 14,] → [13, 14, 15,]; [13, 14,] → [13, 14, 15,]; [13, 14,] → [13, 14, 15,]; [13, 14,] → [13, 14, 15,]; [13, 14,] → [13, 14, 15,]; [13, 14,] → [13, 14, 15,]; [13, 14,] → [13, 14, 15,]; [13, 14,] → [13, 14, 15,]; [13, 14,] → [13, 14, 15,]; [13, 14,] → [13, 14, 15, 17, 20 or 21, the version 14 additions exactly when it is 14, 15, 17, 20 or 21, the version 15 additions exactly when it is 15,] |
| `world/world-design.md` | [of version 15] → [of version 15, those of versions 17, 20 and 21 among them,]; [§2.4 to §2.7, §15.1] → [§2.4 to §2.8, §15.1, §16.1, §17.1, §18.1, §19.1, §20.1, §21.1]; [§15.1 and §16.1,] → [§21.1 and §22.1,] |
| `world/world-design.md` | [this version,] → [this version, without stand-in, parts, refunds, disputes, credentials, estimates and payouts: 0 for `refunds_per_account`, `disputes_per_account`, `payout_cycles` and each share of §2.8, §15.1, §17.1 and §19.1 to §22.1, every request reading the chip, and the defaults for the rest;] |
| `world/world-design.md` | [stands behind a payment, a limit and a reversal] → [stands behind every message of another kind] |
| `world/world-design.md` | [the version 8] → [the version 14]; [money declines] → [money declines or the first payout that it makes smaller] |
| `world/world-design.md` | [of version 8,] → [of version 14]; [8, and] → [14 and seven more, so that a well-formed one has 164 lines. Five are]; [directly after `full_cent_permille`] → [directly after `refund_take_back_permille`] |
| `world/world-design.md` | [It has two further] → [Two are]; [`records_payment_return` after `records_reversal`] → [`records_payment_return` after `records_refund_take_back`]; [lines at version 15] → [lines at versions 15, 17, 20 and 21] |
| `world/world-design.md` | [a version 8] → [a version 14]; [which stands] → [which stands directly]; [behind the reversals] → [behind the take-backs in the order]; [reversals of its instant,] → [order of W15,]; [at version 8] → [at version 14]; [property more,] → [property more, by]; [which no other] → [which no]; [other stream] → [no stream of a lower version]; [is judged by] → [is judged] |
| `world/world-design.md` | [has the 72] → [has the 148]; [of version 8] → [of version 14]; [and ten more] → [and ten more, 158 in all] |
| `world/world-design.md` | [of version 8] → [of version 14]; [8 */ Places(PaymentParams, LateFeeParams, HoldParams, LimitParams, PartParams, InterestParams,] → [14 */ V15(/* those of V14 */] |
| `world/world-design.md` | [has the default] → [has the]; [settings of every section from §2.4 to §2.7,] → [settings of `Rules::of(14)` and the defaults]; [§2.7, of §15.1, §16.1 and] → [defaults of] |
| `world/world-design.md` | [of §21.1, §22.1] → [of §21.1, §22.1, §23.1]; [`estimate_permille`, `payout_cycles`, `payout_request_permille`] → [`estimate_permille`, `payout_cycles`, `payout_request_permille`, `refund_duplicate_permille`]; [`payout_request_permille` and `refund_duplicate_permille`,] → [`refund_duplicate_permille` and `payment_return_permille`,]; [9, 11, 13, 14] → [9, 11, 13 to 15] |
| `world/world-design.md` | [of §21.1, §22.1] → [of §21.1, §22.1, §23.1]; [`estimate_permille`, `payout_cycles`, `payout_request_permille`] → [`estimate_permille`, `payout_cycles`, `payout_request_permille`, `refund_duplicate_permille`]; [`payout_request_permille` and `refund_duplicate_permille`,] → [`refund_duplicate_permille` and `payment_return_permille`,]; [13, 14,] → [13, 14, 15,] |
