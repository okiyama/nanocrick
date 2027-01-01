## Annex 1: requirement lines

### New on the line, in neither text (25)

| Line | Text |
|---|---|
| `PROOF-1795` | When `card-year attack oracle` runs, at every scale, it shall run each stream that `proof-design.md` §21.3 lists for the examples of `disputes-refunds-examples.md`, with the run parameters given there, and fail if it ran other than 17 streams of a refund beside a dispute. |
| `PROOF-1796` | When `card-year attack oracle` runs a stream of a refund beside a dispute, it shall require of `card-year run` and the oracle equal sinks and, at every barrier, equal slots, of the invariant checker no violation, and of the pipeline and the oracle, each by itself, every slot value that the example states. |
| `PROOF-1797` | When the check of `NC-GYM-CARD-PROOF-1796` is given values read in which one stated value is raised by one, a test shall require, for each stated value in turn, that it fails. |
| `RULES-DISP-155` | Where the run parameter `R` is 11 or higher, the card year shall use bytes 28 to 31 of a REFUND slot as `REFUND.debit` (`u32`), and lay out every other byte of the slot as `REFUND-020` says for `R = 10`. [house rule] |
| `RULES-DISP-160` | Where the run parameter `R` is 11 or higher, the card year shall take as *found wrong* of an ended dispute its `disputed` in the states 2 and 5, in state 3 the credit of `DISP-061` before `DISP-143` has lowered it, which is the lesser of `verdict_amount` and `disputed` where no line of a later version gives more, and 0 in the states 4 and 6, so that the fees and the interest that the amount has caused come back also where a refund has returned it. [13(e)(1)] |
| `RULES-DISP-156` | Where the run parameter `R` is 11 or higher, when a step credits a refund that names an approval, the card year shall set `REFUND.debit` (`u32` at byte 28 of its slot) to the lesser of the *standing credit* of the approval, which is the sum of `credited` over the ended disputes with its number as `approval_slot` less the sum of `debit` over the refunds credited before that name it, and the greater of 0 and `T + refund_amount` plus the standing credit less the approval's `posted`, and add it to `LEDGER.posted_balance` in the same step. [13(c)(2)-2; that the step does it without an order of the issuer is a house rule] |
| `RULES-DISP-157` | Where the run parameter `R` is 11 or higher, the card year shall take as what a credited refund *takes off* a balance, a statement or a day's purchases its `refund_amount − debit`, so that its old part is that less its `new_part`. [house rule] |
| `RULES-DISP-158` | Where the run parameter `R` is 11 or higher, when a step credits an unnamed refund, the card year shall leave its `debit` 0. [house rule] |
| `RULES-DISP-159` | Where the run parameter `R` is 11 or higher, when a step credits a refund, the card year shall change no byte of a DISPUTE slot, so that the late fees and the interest that came back after a dispute stay with the cardholder. [house rule] |
| `RULES-DISP-165` | Where the run parameter `R` is 11 or higher, when a step credits a refund that names an approval, the card year shall set its `new_part` to the greater of 0 and the lesser of two amounts: what the approval has posted in the current cycle, less the `new_part` of the refunds credited before in that cycle that name it, less the `credited` of its ended disputes with `shown_on = v`; and what the refund takes off, less the greater of 0 and `e`, with `e` what the approval has posted earlier, less the rest of what the refunds credited before take off, less the `credited` of its ended disputes with `shown_on < v`. [house rule] |
| `RULES-DISP-166` | Where the run parameter `R` is 11 or higher, when a credited refund names an approval with more than two bits of `APPROVAL.parts` set, a checker of the card year's invariants shall evaluate none of V19, V20, V24, V25, VI2, VI3, VI5, DV4 and DV5 for the account of that approval, and name them as skipped, since `APPROVAL.last_cycle_posted` tells what was posted by an earlier cut only for the last cycle that posted a part. [house rule] |
| `RULES-DISP-161` | Where the run parameter `R` is 11 or higher, the card year shall take as the *refunded part* of a cut `statement(a, i)` the sum of the old parts of the credited refunds of the account, unnamed ones included, whose `credited_cycle` is `i + 1` and whose bit 2 (`AFTER_TEST`) of `REFUND.marks` is clear, the same at every level. [house rule] |
| `RULES-DISP-162` | Where the run parameter `R` is 11 or higher, the card year shall take as the most that `statement(a, i)` leaves out for an approval that a credited refund names, so that a refund comes off first, what was posted to the approval by the cut of the statement, less what the refunds that name it with a `credited_cycle` of at most `i` take off, less their part of `DISP-161`, less the `credited` of its disputes with a `closed_cycle` of at most `i`, and not below 0; posted by the cut is its `posted`, less its `last_cycle_posted` where its `last_cycle` is above `i`. [13(d)(1); the order is a house rule] |
| `RULES-DISP-163` | Where the run parameter `R` is 11 or higher, the card year shall take as the most that the day `q` leaves out for an approval that a credited refund names, in the sum of cycle `j`, the greater of 0 and its `posted` less what the refunds that name it with a `credited_day` of at most `q` take off; but where `DISP-075` applies and `q` is not after the `due_day` it speaks of, the figure of `DISP-162` for `statement(a, j − 1)` without its term for disputes, plus the approval's *new money*, and where a line takes only the disputes with `shown_on = j`, as `DISP-092` and `DISP-098` do for a free cycle, the new money alone; this is what was posted to it in cycle `j` less the `new_part` of the refunds that name it with a `credited_cycle` of `j` and a `credited_day` of at most `q`. [house rule] |
| `RULES-DISP-164` | Where the run parameter `R` is 11 or higher, when a CHECKPOINT is accepted in any stream (a barrier), each REFUND slot shall satisfy `REFUND-068`, have a `debit` of 0 when it is not credited or names no approval, and otherwise `new_part + debit` at most its `refund_amount`; and for each approval the sum of `debit` over the credited refunds that name it be at most the sum of `credited` over its ended disputes (VR1). |
| `WORLD-966` | Where the manifest's rules version is 11, `world::check`, and `world::manifest_for_edited` where the caller chooses file counts, shall count a data record with `category_code` 9 as `records_dispute_claim`, one with 10 as `records_dispute_verdict`, and every other record as at rules version 10. |
| `WORLD-967` | Where the manifest's rules version is 11, `world::check` shall report property W3 for a data record of another kind than 9 and 10 exactly when it would at rules version 10. |
| `WORLD-968` | Where the manifest's rules version is 11, if a message of a stream is neither one that keeps property W9 at rules version 10 nor exactly one `DISPUTE_CLAIM` or one `DISPUTE_VERDICT`, then `world::check` shall report property W9. |
| `WORLD-969` | Where the manifest's rules version is 11, 12, 17, 20 or 21, `world::generate` shall write, and `world::check` judge property W15 by, the `DISPUTE_CLAIM` records behind every other rank of `world-design.md` §5.1 but the END_OF_STREAM, and the `DISPUTE_VERDICT` records behind these, each in ascending `domain_id`. |
| `WORLD-970` | Where the manifest's rules version is 11, `world::check` shall judge the properties W11, W13, W20, W21 and W23 to W28 as at rules version 10, and pass over the records of the kinds 9 and 10 for them. |
| `WORLD-971` | Where the rules version is 11, 12, 17, 20 or 21, `world::generate` shall give the `nc-gym-card-oracle` model the `disputes_per_account` of its parameters. |
| `WORLD-972` | `Manifest::to_bytes` shall write the seven lines of `NC-GYM-CARD-WORLD-955` and `NC-GYM-CARD-WORLD-956` when the rules version is 11, 12, 17, 20 or 21, and none of them when it is any other number, whatever the counts of the value hold. |
| `WORLD-973` | `world::mutate` and `world::manifest_for_edited` shall carry the dispute settings and `disputes_most_per_account` of a rules version 11, 12, 17, 20 or 21 base unchanged into the manifest they write. |
| `WORLD-974` | `WorldParams::lines` shall return at rules version 11 the lines from `seed` to `verdict_weights`, as the manifest of these parameters holds them, each with its LF. |
| `WORLD-975` | Where the base stream has rules version 11, 12, 17, 20 or 21, `world::mutate` shall count claims and verdicts among the messages, and their legs among the data records, from which the kinds described as choosing any message or a data record draw their targets. |

### Version 11's own lines with other words than in the text (81)

| Line | Old → new |
|---|---|
| `ENGINE-OPS-196` | [`R` is 11 or higher,] → [`R` is 11,]; [`R` = 8] → [`R` = 10] |
| `ENGINE-TICK-111` | [`R` is 11 or higher,] → [`R` is 11,]; [exactly as `NC-GYM-CARD-ENGINE-TICK-071`] → [exactly as `NC-GYM-CARD-ENGINE-TICK-091`]; [`R` = 8] → [`R` = 10]; [to §10] → [to §10 and §13.1] |
| `ENGINE-TICK-112` | [`R` is 11 or higher,] → [`R` is 11,]; [those that it may change at] → [those that `NC-GYM-CARD-ENGINE-TICK-092` names for]; [`R` = 8 (`NC-GYM-CARD-ENGINE-TICK-072`)] → [`R` = 10, bytes `28..32` of REFUND slots,] |
| `ENGINE-TICK-115` | [`R` is 11 or higher,] → [`R` is 11,]; [AUTH, LEDGER, STATEMENT] → [AUTH, LEDGER, STATEMENT, APPROVAL]; [STATEMENT and APPROVAL] → [APPROVAL and REFUND]; [`R` = 8] → [`R` = 10] |
| `ENGINE-TICK-116` | [the DISPUTE] → [the DISPUTE and REFUND] |
| `ENGINE-SETTLE-171` | [before `resolve_on`, or] → [before `resolve_on`,]; [a credit,] → [a credit, or between a dispute and a refund of one purchase,] |
| `ENGINE-RUN-331` | [] → [`RecordKind::all(11)` shall return the nine kinds of `RecordKind::all(10)` and after them `DisputeClaim` and `DisputeVerdict`, and]; [`RecordKind::from_code` shall] → [and `RecordKind::from_code`]; [rules version 8,] → [rules version 10,]; [1 to 8.] → [1 to 10.] |
| `ENGINE-RUN-332` | [and for] → [and for a REFUND slot with the field `debit` at offset 28, of width 4, added and the reserved ranges `1..4`, `20..28`, `32..48`, `51..52` and `60..64`, for a STATEMENT slot with bit 2 of `flags` as `IN_DISPUTE`, and for]; [every other kind of slot] → [every other byte]; [rules version 8.] → [rules version 10.] |
| `ENGINE-RUN-333` | [shall accept at] → [shall accept from]; [version 11] → [version 11 on] |
| `ENGINE-RUN-334` | [rules version 11,] → [rules version 11 or higher,]; [C + N)`,] → [C + N + F)`,] |
| `ENGINE-RUN-337` | [is 11] → [is 11 or higher] |
| `PROOF-1762` | [names have another] → [names have a]; [rules version] → [rules version other]; [than 11,] → [than 11, 12, 17, 20 and 21,] |
| `PROOF-1763` | [manifest is 11,] → [manifest is 11 or higher,]; [the line `interest`] → [the line `refunds`] |
| `PROOF-1767` | [manifest is 11,] → [manifest is 11 or higher,] |
| `PROOF-1775` | [other than 89] → [other than 92] |
| `PROOF-1782` | [the disputed parts] → [the disputed parts, of the disputes]; [of the disputes,] → [of the refunds that name a purchase with a disputed part,] |
| `PROOF-1783` | [records of `interest`] → [records of `presented`, and those of `disputes` without its records of kind 9 and 10,]; [rules version 8] → [rules version 10] |
| `PROOF-1785` | [manifest is 11,] → [manifest is 11 or higher,] |
| `PROOF-1786` | [manifest is 11,] → [manifest is 11 or higher,]; [V3, V4, V13,] → [V3, V4,]; [`DISP-123` give them.] → [`DISP-123` give them, VR1 in that of `DISP-164`, and at rules version 11 alone V13 in that of `DISP-116`.] |
| `PROOF-1787` | [to `DISP-137`] → [to `DISP-137` and `DISP-166`] |
| `RULES-DISP-001` | [N +] → [N + F +]; [range that `INTEREST-001`] → [range that `FRONT-001`]; [`R = 8`,] → [`R = 10`,] |
| `RULES-DISP-002` | [N +] → [N + F +] |
| `RULES-DISP-007` | [`R = 8`] → [`R = 10`]; [C + N)`,] → [C + N + F)`,] |
| `RULES-DISP-010` | [C + N)] → [C + N + F)]; [C + N)`] → [C + N + F)`]; [N)` as `WIRE-025` to `WIRE-029` say.] → [F)` as `REFUND-009` says.] |
| `RULES-DISP-011` | [N +] → [N + F +] |
| `RULES-DISP-027` | [`R` is 11 or higher,] → [`R` is 11,]; [5, 6,] → [5, 6, 7,]; [6, 8, 9] → [7, 8, 9, 10]; [9 and 10,] → [10 and 11,] |
| `RULES-DISP-036` | [year shall lay out the] → [year shall use no byte and no bit of an]; [LEDGER, STATEMENT and] → [LEDGER, STATEMENT or]; [and APPROVAL slots as the lines for `R = 8` do, `LIFE-056` included,] → [or APPROVAL slot on behalf of disputes]; [included, but for] → [disputes but]; [bit of `DISP-035`.] → [bit of `DISP-035`, so that at `R = 11` these slots are laid out as at `R = 10` but for that bit.] |
| `RULES-DISP-037` | [`−(65,535 +] → [`−(65,535 + F +] |
| `RULES-DISP-042` | [with `DISP-093`,] → [with `DISP-093`, the credit of its waiting refunds in ascending refund number,] |
| `RULES-DISP-045` | [no payment] → [no payment and no refund]; [LEDGER slot unchanged.] → [LEDGER slot unchanged, its bytes 28 to 29 excepted where `R` is 17 or higher.] |
| `RULES-DISP-046` | [`R` is 11 or higher,] → [`R` is 11,]; [those that `INTEREST-039`] → [those that `REFUND-054`]; [`R = 8`] → [`R = 10`, bytes 28 to 31 of REFUND slots,]; [LIFE, LIMIT, INTEREST] → [LIFE, LIMIT, STANDIN, INTEREST, REFUND] |
| `RULES-DISP-149` | [`R` is 11 or higher,] → [`R` is 11,]; [those that `INTEREST-012`] → [those that `FRONT-043`]; [`R = 10`,] → [`R = 10` and,]; [a DISPUTE slot] → [a DISPUTE slot,]; [as a] → [as a line that `FRONT-043` allows or a] |
| `RULES-DISP-142` | [an approval its `posted`] → [an approval what `REFUND-083` leaves of it after refunds,]; [as `approval_slot`,] → [as `approval_slot`, plus the sum of `REFUND.debit` over the credited refunds that name it,]; [amount that a] → [amount that another]; [run's version other than a dispute] → [run's version]; [0. Such amounts are the credited merchant refunds that name the approval, whatever the cycle of their credit, so that this line starts from what the rules of refunds call *left after refunds*, and] → [0. Such an amount is]; [so that the] → [so that this last] |
| `RULES-DISP-143` | [where no] → [where no refund names the approval and no]; [dispute credits an approval,] → [dispute credits it,] |
| `RULES-DISP-066` | [ends with a `credited` above 0,] → [ends with something found wrong,] |
| `RULES-DISP-067` | [ends with a `credited` above 0,] → [ends with something found wrong,] |
| `RULES-DISP-068` | [and no refund,] → [and no `REFUND` record,] |
| `RULES-DISP-141` | [what was credited,] → [what was found wrong,]; [of `e`, the `credited`] → [of `e`, what was found wrong]; [`d`, and `disputed − credited`] → [`d`, and the rest of its `disputed`] |
| `RULES-DISP-071` | [`given(t)` the ended] → [`given(t)` the credited]; [disputes with a `credited` above 0 and] → [disputes with] |
| `RULES-DISP-139` | [about that purchase;] → [about that purchase, but at most what `DISP-162` gives where a credited refund names the approval;] |
| `RULES-DISP-074` | [shall take the amount of] → [shall take] |
| `RULES-DISP-076` | [− 1)`.] → [− 1)`. For one purchase that a credited refund names, each `H` of a day is at most what `DISP-163` gives.] |
| `RULES-DISP-081` | [`statement(a, i)`] → [`statement(a, i)` less its refunded part (`DISP-161`),] |
| `RULES-DISP-084` | [`statement(a, i)`] → [`statement(a, i)` less its refunded part (`DISP-161`),] |
| `RULES-DISP-087` | [paid, as] → [paid, as the lesser of]; [as `M(T(i, t),] → [of `M(T(i, t) + r,]; [t))`, with] → [t))`, with `r` the refunded part of the statement (`DISP-161`) and]; [is 0,] → [is 0, and the greater of 0 and `T(i, t)`,] |
| `RULES-DISP-144` | [is credited] → [is credited or found wrong] |
| `RULES-DISP-090` | [ends with a `credited` above 0,] → [ends with something found wrong,] |
| `RULES-DISP-091` | [ends with a `credited` above 0,] → [ends with something found wrong,] |
| `RULES-DISP-092` | [ends with a `credited` above 0,] → [ends with something found wrong,] |
| `RULES-DISP-093` | [that has] → [that has credited]; [disputes with a `credited` above 0 and] → [disputes with] |
| `RULES-DISP-096` | [and `g` those with] → [and `g` the credited ones; and for one purchase that]; [with a `credited` above] → [that a credited refund names, as the lesser of that `H` and the figure of `DISP-163` for `d`, or at `DISP-102` that of `DISP-162` without its term for disputes, less the same sum, and not below] |
| `RULES-DISP-097` | [`u` of `INTEREST-020`.] → [`u` of `REFUND-086`.] |
| `RULES-DISP-098` | [`LEDGER.cycle_purchases` less what is set aside on `d` for, and what is] → [`LEDGER.cycle_purchases` less the sum of `new_part` over the refunds]; [is credited of,] → [refunds credited in the cycle, less `H(w, g)` of]; [= v`,] → [= v`, `w` and `g` as in `DISP-096`, for a purchase that a credited refund names at most its new money (`DISP-163`),]; [`u` of `INTEREST-021`.] → [`u` of `REFUND-086`.] |
| `RULES-DISP-103` | [results of `INTEREST-020`, `INTEREST-021`, `INTEREST-032`, `INTEREST-054`] → [results of `REFUND-046` to `REFUND-048`, `REFUND-084`, `REFUND-085`, `REFUND-088`, `REFUND-089`]; [`INTEREST-054` and of the tests of version 8.] → [`REFUND-089` and `INTEREST-054`.] |
| `RULES-DISP-108` | [D1(interest_sum) − new_balance`] → [D1(interest_sum) − new_balance`, less the `refund_amount` of the refunds that `REFUND-061` lists for it,]; [after a dispute.] → [after a dispute, or, where it is below 0, as credits after a dispute that a refund took back.] |
| `RULES-DISP-112` | [same part,] → [same part, nor above what is left of the approval (`DISP-142`) at the step that takes it in less what is in dispute of it,] |
| `RULES-DISP-116` | [`R` is 11 or higher,] → [`R` is 11,]; [bytes that `INTEREST-068`] → [bytes that `REFUND-065`]; [`INTEREST-068` names] → [`REFUND-065` names for `R = 10`, bytes 28 to 31 of REFUND slots excepted] |
| `RULES-DISP-122` | [count of `INTEREST-075`,] → [count of `REFUND-095`, each refund counted with what it takes off,]; [day, and] → [day, and the disputes in] |
| `RULES-DISP-124` | [0 where `credited` is 0,] → [0 where nothing was found wrong (`DISP-160`),] |
| `RULES-DISP-125` | [for a] → [for a credited]; [a dispute with a `credited` above 0] → [credited dispute]; [0 or] → [dispute or one] |
| `RULES-DISP-151` | [a dispute with a `credited` above 0] → [a dispute]; [0 had ended] → [dispute had been credited] |
| `RULES-DISP-152` | [give for them] → [give for them, the account taken as open, and a part as set in `APPROVAL.parts`, exactly when the ingress has an accepted record that opens or posts it before that TICK] |
| `RULES-DISP-133` | [`R` is 11 or higher,] → [`R` is 11,]; [invariants that `INTEREST-077` names,] → [invariants that `FRONT-051` names for `R = 10`,]; [to `DISP-121`] → [to `DISP-121` and VR1]; [form given there,] → [form given there and in `DISP-164`, name as skipped what `FRONT-051` does,] |
| `WORLD-942` | [than 11,] → [than 11, 12, 17, 20 and 21, an unknown one included,] |
| `WORLD-943` | [§2.4 to §2.7,] → [§2.4 to §2.8,]; [§2.7, §15.1, §16.1] → [§2.8, §15.1, §16.1, §17.1, §18.1]; [§16.1 and §19.1] → [§18.1 and §19.1, `refunds_per_account` by the formula of §17.1,] |
| `WORLD-944` | [that its `V8`] → [that its `V10`]; [`V8` for 8] → [`V10` for 10] |
| `WORLD-945` | [rules version 11] → [rules version 11, 12, 17, 20 or 21] |
| `WORLD-947` | [is 11,] → [is 11, 12, 17, 20 or 21,]; [the `DISPUTE_CLAIM`,] → [the `DISPUTE_CLAIM`, of at most what the refunds of the purchase written with an earlier time and its earlier claims leave of what is posted for it and none where that is 0,] |
| `WORLD-948` | [is 11,] → [is 11, 12, 17, 20 or 21,] |
| `WORLD-949` | [is 11,] → [is 11, 12, 17, 20 or 21,] |
| `WORLD-950` | [is 11,] → [is 11, 12, 17, 20 or 21,] |
| `WORLD-951` | [is 11,] → [is 11, 12, 17, 20 or 21,]; [approvals_per_account +] → [approvals_per_account + refunds_per_account +] |
| `WORLD-953` | [parameters that `WorldParams::set_rules_version(8)`] → [parameters that `WorldParams::set_rules_version(10)`] |
| `WORLD-955` | [is 11,] → [is 11, 12, 17, 20 or 21,]; [the line `full_cent_permille`,] → [the line `forged_claim_permille`,] |
| `WORLD-956` | [is 11,] → [is 11, 12, 17, 20 or 21,]; [and `records_dispute_verdict`] → [and `records_dispute_verdict` in this order,]; [the line `records_reversal`,] → [the line `records_refund`,]; [the line `approvals_split`,] → [the line `requests_forged_claimed`,] |
| `WORLD-957` | [`rules_version` is not 11] → [`rules_version` is none of 11, 12, 17, 20 and 21]; [`rules_version` is 11] → [`rules_version` is 11, 12, 17, 20 or 21] |
| `WORLD-958` | [rules version 11] → [rules version 11, 12, 17, 20 or 21] |
| `WORLD-959` | [is 11,] → [is 11, 12, 17, 20 or 21,] |
| `WORLD-960` | [is 11,] → [is 11, 12, 17, 20 or 21,] |
| `WORLD-961` | [version is not] → [version is none of]; [not 11,] → [of 11, 12, 17, 20 and 21,] |
| `WORLD-962` | [1 to 83] → [1 to 105]; [rules version 8] → [rules version 10] |

### Lines of the line (89, of which 12 as the text itself changed them)

| Line | Old → new |
|---|---|
| `ENGINE-TICK-031` | [`../rules/approval-life-design.md` §5] → [`../rules/approval-life-design.md` §5 and with the design documents of the later versions up to `R`] |
| `ENGINE-TICK-095` | [of the account,] → [of the account and no DISPUTE slot of it with a claim,] |
| `ENGINE-TICK-096` | [statement (`../rules/refunds-specs.md`, *Words*)] → [statement (`../rules/refunds-specs.md`, *Words*; from `R` = 11 on `U` of `DISP-087`)] |
| `ENGINE-RUN-351` | [return the nine] → [return the eleven]; [kinds of `RecordKind::all(10)`] → [kinds of `RecordKind::all(11)`]; [gives at 10.] → [gives at 11.] |
| `ENGINE-RUN-447` | [return the ten] → [return the twelve] |
| `PROOF-206` | [refunds per] → [refunds per account and, where `R` is 11 or higher, the disputes per] |
| `PROOF-1454` | [`--rules-version 10`,] → [`--rules-version 10`, `--rules-version 11`,] |
| `PROOF-1552` (text) | [is 8 or higher,] → [is 8 to 10,] |
| `PROOF-1553` (text) | [is 8 or higher,] → [is 8 to 10,] |
| `PROOF-1554` (text) | [is 8 or higher,] → [is 8 to 10,] |
| `PROOF-1644` | [9 or higher,] → [9 or 10,] |
| `PROOF-1813` | [§15.1, §16.1, §17.1] → [§15.1, §16.1, §17.1, §18.1]; [§17.1 and §18.1] → [§18.1 and §19.1] |
| `PROOF-2233` | [§16.1, §17.1, §18.1] → [§16.1, §17.1, §18.1, §19.1] |
| `PROOF-2393` | [§17.1, §18.1,] → [§17.1, §18.1, §19.1,] |
| `RULES-ENTRY-039` | [FRONT, a] → [FRONT, a DISP, a] |
| `RULES-ENTRY-041` | [INTEREST, REFUND,] → [INTEREST, REFUND, DISP,] |
| `RULES-ENTRY-055` | [(`INV-013`, `INTEREST-068`, `REFUND-065`] → [(`INV-013`, `INTEREST-068`, `REFUND-065`, `DISP-116`] |
| `RULES-INTEREST-036` (text) | [is 8 or higher,] → [is 8 to 10,] |
| `RULES-INTEREST-054` (text) | [is 8 or higher,] → [is 8 to 10,] |
| `RULES-INTEREST-055` (text) | [is 8 or higher,] → [is 8 to 10,] |
| `RULES-INTEREST-069` (text) | [is 8 or higher,] → [is 8 to 10,] |
| `RULES-INTEREST-073` (text) | [is 8 or higher,] → [is 8 to 10,] |
| `RULES-INTEREST-076` (text) | [is 8 or higher,] → [is 8 to 10,] |
| `RULES-REFUND-002` | [9 or higher,] → [9 or 10,] |
| `RULES-REFUND-008` | [9 or higher,] → [9 or 10,] |
| `RULES-REFUND-012` | [N) ..= slot_count − 1`),] → [N) ..= A × (2 + C + N + F)`),] |
| `RULES-REFUND-020` | [9 or higher,] → [9 or 10,] |
| `RULES-REFUND-024` | [9 or higher,] → [9 or 10,] |
| `RULES-REFUND-034` | [9 or higher,] → [9 or 10,] |
| `RULES-REFUND-039` | [9 or higher,] → [9 or 10,] |
| `RULES-REFUND-046` | [9 or higher,] → [9 or 10,] |
| `RULES-REFUND-047` | [9 or higher,] → [9 or 10,] |
| `RULES-REFUND-048` | [9 or higher,] → [9 or 10,] |
| `RULES-REFUND-049` | [by `REFUND-048`,] → [by `REFUND-048`, or by `DISP-100` where `R` is 11 or higher,] |
| `RULES-REFUND-050` | [9 or higher,] → [9 or 10,] |
| `RULES-REFUND-051` | [the required amount] → [the required amount, or into `Q` of `DISP-087` where `R` is 11 or higher,] |
| `RULES-REFUND-052` | [9 or higher,] → [9 or 10,] |
| `RULES-REFUND-084` | [9 or higher,] → [9 or 10,] |
| `RULES-REFUND-085` | [9 or higher,] → [9 or 10,] |
| `RULES-REFUND-087` | [`REFUND-084` and `REFUND-085`] → [`REFUND-084` and `REFUND-085`, or of `DISP-097` and `DISP-098` where `R` is 11 or higher,] |
| `RULES-REFUND-088` | [9 or higher,] → [9 or 10,] |
| `RULES-REFUND-089` | [9 or higher,] → [9 or 10,] |
| `RULES-REFUND-090` | [of the statement] → [of the statement, or into `B` of `DISP-086` where `R` is 11 or higher,] |
| `RULES-REFUND-091` | [after the refund.] → [after the refund, unless `DISP-091` or `DISP-093` changes it where `R` is 11 or higher.] |
| `RULES-REFUND-092` | [amount alone,] → [amount alone, less its `debit` where `R` is 11 or higher (`DISP-157`),] |
| `RULES-REFUND-055` | [REFUND slot unchanged.] → [REFUND slot unchanged, bytes 28 to 31 of a REFUND slot excepted where `R` is 11 or higher (`DISP-156`).] |
| `RULES-REFUND-056` | [9 or higher,] → [9 or 10,]; [LEDGER slot unchanged, its bytes 28 to 29 excepted where `R` is 17 or higher.] → [LEDGER slot unchanged.] |
| `RULES-REFUND-059` | [9 or higher,] → [9 or 10,] |
| `RULES-REFUND-062` | [9 or higher,] → [9 or 10,] |
| `RULES-REFUND-063` | [9 or higher,] → [9 or 10,] |
| `RULES-REFUND-064` | [9 or higher,] → [9 or 10,] |
| `RULES-REFUND-065` | [is 9 to 11,] → [is 9 or 10,]; [`R` is 10 or higher,] → [`R` is 10,] |
| `RULES-REFUND-066` | [9 or higher,] → [9 or 10,] |
| `RULES-REFUND-067` | [9 or higher,] → [9 or 10,] |
| `RULES-REFUND-094` | [9 or higher,] → [9 or 10,] |
| `RULES-REFUND-095` | [9 or higher,] → [9 or 10,] |
| `RULES-WIRE-016` (text) | [`clearing_s` and `settled_s`)] → [`clearing_s` and `settled_s` and, where the run parameter `R` is 11 or higher, DISPUTE fields `claim_s` and `verdict_s`)] |
| `RULES-WIRE-017` | [When] → [Where the run parameter `R` is 10 or lower, when] |
| `RULES-SETTLE-073` (text) | [is 3 or higher,] → [is 3 to 10,] |
| `RULES-STMT-046` (text) | [is 2 or higher,] → [is 2 to 10,] |
| `RULES-STANDIN-138` | [REFUND, a FRONT] → [REFUND, a FRONT, a DISP] |
| `RULES-STANDIN-157` | [STANDIN, INTEREST, REFUND] → [STANDIN, INTEREST, REFUND, DISP] |
| `RULES-STANDIN-173` | [(`INV-013`, `INTEREST-068`, `REFUND-065`] → [(`INV-013`, `INTEREST-068`, `REFUND-065`, `DISP-116`] |
| `RULES-STANDIN-072` | [is 8 and] → [is 8]; [9 or higher.] → [9 or 10 and `DISP-046` where it is 11.] |
| `RULES-TOKEN-001` | [`R = 10`] → [`R = 11`]; [range that `FRONT-001`] → [range that `DISP-001`] |
| `RULES-TOKEN-059` | [those that `REFUND-054`] → [those that `DISP-046`]; [`R = 9`] → [`R = 11`]; [STANDIN, INTEREST, REFUND] → [STANDIN, INTEREST, REFUND, DISP] |
| `RULES-TOKEN-062` | [those that `FRONT-043`] → [those that `DISP-149`]; [`R = 10`] → [`R = 11`]; [REFUND, a FRONT] → [REFUND, a FRONT, a DISP] |
| `RULES-TOKEN-073` | [bytes that `REFUND-065`] → [bytes that `DISP-116`]; [`R = 10`] → [`R = 11`] |
| `RULES-TOKEN-077` | [VT1 beside] → [VT1 beside DV1 to DV6 and]; [beside the] → [and the other]; [invariants that `FRONT-051`] → [invariants that `DISP-133`]; [`R = 10`,] → [`R = 11`,] |
| `RULES-TOKEN-078` | [V13 (`INV-013`, `INTEREST-068`] → [V13 (`INV-013`, `INTEREST-068`, `REFUND-065`]; [`INTEREST-068` or `REFUND-065`)] → [`REFUND-065` or `DISP-116`)] |
| `WORLD-005` | [§17.1, §18.1,] → [§17.1, §18.1, §19.1,] |
| `WORLD-216` | [§17.1, §18.1,] → [§17.1, §18.1, §19.1,] |
| `WORLD-109` | [9, 10,] → [9, 10, 11,]; [9, 10,] → [9, 10, 11,]; [9, 10,] → [9, 10, 11,]; [9, 10,] → [9, 10, 11,]; [9, 10,] → [9, 10, 11,]; [is 10,] → [is 10, 11, 12, 17, 20 or 21, W29 and W30 where it is 11,] |
| `WORLD-706` | [`nc-gym-card-oracle` model the] → [`nc-gym-card-oracle` model that]; [the rules version 8,] → [that rules version,] |
| `WORLD-727` | [for every other] → [for every]; [data record] → [data record of the kinds 2 to 8] |
| `WORLD-981` | [§15.1, §16.1, §17.1] → [§15.1, §16.1, §17.1, §18.1]; [§17.1 and §18.1] → [§18.1 and §19.1] |
| `WORLD-983` | [7, 8, 9] → [7, 8, 9, 10]; [9 or 10] → [10 or 11]; [§15.1, §16.1, §17.1] → [§15.1, §16.1, §17.1, §18.1]; [§17.1 and §18.1] → [§18.1 and §19.1] |
| `WORLD-987` | [that its `V10`] → [that its `V11`]; [`V10` for 10] → [`V11` for 11] |
| `WORLD-988` | [version 12,] → [version 12, `disputes_per_account = 0`, `dispute_permille = 0`, `missing_payment_permille = 0`,] |
| `WORLD-992` | [but a `LATE_ANSWER`] → [but a `LATE_ANSWER`, a `DISPUTE_CLAIM` and a `DISPUTE_VERDICT`] |
| `WORLD-998` | [the line `forged_claim_permille`,] → [the line `verdict_weights`,] |
| `WORLD-999` | [the line `records_refund`,] → [the line `records_dispute_verdict`,]; [the line `requests_forged_claimed`,] → [the line `disputes_most_per_account`,] |
| `WORLD-1019` | [§5.1 but] → [§5.1 but those of claims and verdicts and] |
| `WORLD-1422` | [§16.1, §17.1, §18.1] → [§16.1, §17.1, §18.1, §19.1] |
| `WORLD-1424` | [8, 9, 10] → [8, 9, 10, 11]; [§16.1, §17.1, §18.1] → [§16.1, §17.1, §18.1, §19.1] |
| `WORLD-1460` | [`CREDENTIAL` and END_OF_STREAM] → [`CREDENTIAL` and the `DISPUTE_CLAIM` records] |
| `WORLD-1671` | [§17.1, §18.1,] → [§17.1, §18.1, §19.1,] |
| `WORLD-1673` | [9, 10,] → [9, 10, 11,]; [§17.1, §18.1,] → [§17.1, §18.1, §19.1,] |
| `WORLD-1771` | [§17.1, §18.1,] → [§17.1, §18.1, §19.1,] |

### 11 added to a list or a range alone (203)

`ENGINE-RUN-144`, `ENGINE-RUN-145`, `ENGINE-RUN-146`, `ENGINE-RUN-148`, `ENGINE-RUN-036`, `ENGINE-RUN-271`, `ENGINE-RUN-272`, `ENGINE-RUN-274`, `ENGINE-RUN-277`, `ENGINE-TICK-091`, `ENGINE-TICK-092`, `ENGINE-OPS-162`, `ENGINE-TICK-101`, `ENGINE-OPS-213`, `ENGINE-OPS-214`, `ENGINE-OPS-218`, `ENGINE-OPS-222`, `ENGINE-TICK-131`, `ENGINE-RUN-352`, `ENGINE-RUN-353`, `ENGINE-TICK-223`, `PROOF-575`, `PROOF-577`, `PROOF-646`, `PROOF-666`, `PROOF-597`, `PROOF-1452`, `PROOF-1484`, `PROOF-1532`, `PROOF-1602`, `PROOF-1605`, `PROOF-1722`, `PROOF-1836`, `RULES-FRONT-043`, `RULES-FRONT-051`, `RULES-REFUND-017`, `RULES-REFUND-083`, `RULES-REFUND-054`, `RULES-WIRE-124`, `RULES-WIRE-013`, `RULES-STANDIN-105`, `RULES-TOKEN-003`, `RULES-TOKEN-004`, `RULES-TOKEN-021`, `RULES-TOKEN-045`, `WORLD-243`, `WORLD-244`, `WORLD-303`, `WORLD-304`, `WORLD-305`, `WORLD-344`, `WORLD-345`, `WORLD-346`, `WORLD-374`, `WORLD-375`, `WORLD-376`, `WORLD-377`, `WORLD-409`, `WORLD-410`, `WORLD-411`, `WORLD-412`, `WORLD-469`, `WORLD-470`, `WORLD-471`, `WORLD-085`, `WORLD-088`, `WORLD-091`, `WORLD-273`, `WORLD-276`, `WORLD-278`, `WORLD-279`, `WORLD-358`, `WORLD-359`, `WORLD-360`, `WORLD-361`, `WORLD-381`, `WORLD-382`, `WORLD-383`, `WORLD-384`, `WORLD-385`, `WORLD-423`, `WORLD-424`, `WORLD-425`, `WORLD-426`, `WORLD-427`, `WORLD-429`, `WORLD-497`, `WORLD-498`, `WORLD-499`, `WORLD-500`, `WORLD-501`, `WORLD-503`, `WORLD-505`, `WORLD-280`, `WORLD-313`, `WORLD-325`, `WORLD-113`, `WORLD-121`, `WORLD-127`, `WORLD-128`, `WORLD-223`, `WORLD-225`, `WORLD-281`, `WORLD-282`, `WORLD-283`, `WORLD-284`, `WORLD-285`, `WORLD-286`, `WORLD-388`, `WORLD-389`, `WORLD-437`, `WORLD-438`, `WORLD-439`, `WORLD-512`, `WORLD-513`, `WORLD-514`, `WORLD-515`, `WORLD-312`, `WORLD-132`, `WORLD-150`, `WORLD-287`, `WORLD-289`, `WORLD-445`, `WORLD-364`, `WORLD-394`, `WORLD-447`, `WORLD-518`, `WORLD-519`, `WORLD-164`, `WORLD-538`, `WORLD-191`, `WORLD-194`, `WORLD-595`, `WORLD-596`, `WORLD-597`, `WORLD-598`, `WORLD-629`, `WORLD-630`, `WORLD-632`, `WORLD-633`, `WORLD-634`, `WORLD-636`, `WORLD-643`, `WORLD-644`, `WORLD-645`, `WORLD-646`, `WORLD-647`, `WORLD-650`, `WORLD-652`, `WORLD-653`, `WORLD-695`, `WORLD-696`, `WORLD-697`, `WORLD-698`, `WORLD-721`, `WORLD-722`, `WORLD-723`, `WORLD-724`, `WORLD-726`, `WORLD-728`, `WORLD-729`, `WORLD-733`, `WORLD-766`, `WORLD-767`, `WORLD-768`, `WORLD-837`, `WORLD-796`, `WORLD-797`, `WORLD-798`, `WORLD-799`, `WORLD-800`, `WORLD-801`, `WORLD-802`, `WORLD-803`, `WORLD-809`, `WORLD-810`, `WORLD-811`, `WORLD-814`, `WORLD-815`, `WORLD-817`, `WORLD-854`, `WORLD-855`, `WORLD-856`, `WORLD-857`, `WORLD-884`, `WORLD-885`, `WORLD-886`, `WORLD-887`, `WORLD-888`, `WORLD-890`, `WORLD-892`, `WORLD-893`, `WORLD-894`, `WORLD-895`, `WORLD-898`, `WORLD-995`, `WORLD-1017`, `WORLD-1001`, `WORLD-1018`, `WORLD-1024`, `WORLD-1011`, `WORLD-1773`, `WORLD-1805`

## Annex 2: sentences of the design documents, decisions and examples that are in neither parent (185)

Compared with the nearest paragraph of a parent. Pure additions of a number to a list are left out.

| File | Old → new |
|---|---|
| `card-year-design.md` | [6 (`rules/interest-design.md` §13).] → [6 (`rules/interest-design.md` §13), 1026.7, 1026.12, 1026.13 and 1026.52 to 1026.54 also for the disputes of area 8 (`rules/disputes-design.md` §15).] |
| `card-year-design.md` | [Five] → [Six] |
| `card-year-design.md` | [\| A request number names] → [\| From rules version 11 on]; [names a place in] → [on a credit after]; [in a table whose size is fixed before] → [after a dispute gives back]; [before the run,] → [back the fees]; [and the window of] → [and the interest that]; [of an account only moves forward] → [that an amount caused, worked out from the sums that the slots keep and not from the records]; [forward \| The same tenet,] → [records \| *Bounded memory*,]; [side: what is bounded can] → [side: what a slot does not keep cannot]; [can be used up. No tenet promises] → [cannot be judged again exactly. A cycle keeps one sum of its payments and one of its daily balances,]; [promises an application that it stays reachable, but] → [balances, an approval what its last cycle posted \| Where]; [but the purpose] → [Where the table does not say enough, the difference goes to the cardholder. The cases are li |
| `decisions/disputes.md` | [due tests of version 8] → [due tests] |
| `decisions/interest.md` | [after a dispute or a] → [after a]; [payment, since neither exists;] → [payment, since none exists, and after a dispute, which rules version 11 brings (`disputes.md`);] |
| `engine/engine-design.md` | [of version 12] → [of version 11]; [for what §16] → [for what §15]; [§16 says: `card.network`] → [§15 says: two record kinds bring claims]; [`card.network` and] → [claims and verdicts,]; [and `card.issuer` own eight bytes more each, a record kind issues and ends numbers,] → [verdicts, `card.issuer` writes them into slots of their own,]; [and settlement ends those whose last month is over.] → [and settlement credits and charges back what they decide.] |
| `engine/engine-design.md` | [as `refunds_per_account` (§13.4).] → [as `refunds_per_account` (§13.4), and version 11 has `D`, the places for disputes of an account, `disputes_per_account` (§15.3).] |
| `engine/engine-design.md` | [2 to 10,] → [2 to]; [5 to 10,] → [5 to]; [6 to 10,] → [6 to]; [in §13.4,] → [in §13.4, what version 11 adds in §15.3,] |
| `engine/engine-design.md` | [after `N` (§13.4).] → [after `N` (§13.4), and from `R = 11` on `D` directly after the settings of stand-in (§15.3).] |
| `engine/engine-design.md` | [17 (§21)] → [17 (§21) and 11 (§15)] |
| `engine/engine-design.md` | [no kind (`NC-GYM-CARD-ENGINE-RUN-304`).] → [no kind below version 11 (`NC-GYM-CARD-ENGINE-RUN-304`, `NC-GYM-CARD-ENGINE-RUN-331`).] |
| `engine/engine-design.md` | [a slot kind] → [a slot kind, a field of the REFUND slot]; [of version 8,] → [of version 10,] |
| `engine/engine-design.md` | [REFUND \| `48..51` (`state`, `marks`, `credited_cycle`), `52..60` (`credited_day`, `new_part`)] → [REFUND \| `28..32` (`debit`)] |
| `engine/engine-design.md` | [- **What is fresh.** At version 8 it is the sum of these amounts (§12.2). At version 9] → [- **A refund beside a dispute.** A step that credits]; [a refund that] → [a refund reads what]; [that the same step credits can] → [what the disputes of its purchase]; [can have taken back a part of one, so] → [purchase have credited, for]; [so the sum is formed after the refunds are credited, by `NC-GYM-CARD-RULES-REFUND-086` (`NC-GYM-CARD-ENGINE-TICK-097`). A day's addition of a free cycle] → [for the `debit`]; [and the full-balance test read] → [and the new part (`../rules/disputes-design.md` §13.1). The kept book reads]; [read the account's] → [reads the]; [of the current cycle as well (`../rules/refunds-design.md` §11).] → [of the account in turn.] |
| `engine/engine-design.md` | [are known at] → [are known from]; [version 11] → [version 11 on] |
| `engine/engine-design.md` | [- **Slots.**] → [- **Slots.** The DISPUTE slots stand behind the REFUND slots.] |
| `engine/engine-design.md` | [`CLEARING`, a `REVERSAL`] → [`CLEARING`, a `REVERSAL`, a `REFUND`, a `DISPUTE_CLAIM`]; [and a `REFUND`] → [and a `DISPUTE_VERDICT`]; [at version 10.] → [at version 11.] |
| `engine/engine-design.md` | [has the nine] → [has the eleven]; [of version 10] → [of version 11] |
| `engine/engine-design.md` | [has the ten] → [has the twelve] |
| `proof/proof-design.md` | [(§3). `--rules-version 1\|2\|3\|4\|5\|6\|7\|8\|9\|10\|12\|17\|20\|21`] → [(§3). `--rules-version 1\|2\|3\|4\|5\|6\|7\|8\|9\|10\|11\|12\|17\|20\|21`]; [presentation (§20.1),] → [presentation (§20.1), only version 11 and higher the four of disputes (§21.1),]; [9, 10,] → [9, 10, 11,] |
| `proof/proof-design.md` | [9, 10,] → [9, 10, 11,]; [those of] → [those of disputes, which it knows from version 11 on, those of] |
| `proof/proof-design.md` | [to VI6 (§18.4)] → [to VI6 (§18.4),]; [to VR8 (§19.4) and, for] → [to VR8 (§19.4), from]; [for version 10,] → [from version 10 on]; [to VF4 (§20.4)] → [to VF4 (§20.4), from version 11 on DV1 to DV11 (§21.4), from version 12 on VT1 to VT7 (§22.4), from version 17 on VS7 to VS15 (§27.4), from version 20 on VE1 to VE9 (§30.4) and at version 21 VN1 to VN6 (§31.6),]; [§8, `../rules/front-of-path-design.md` §7).] → [§8, `../rules/front-of-path-design.md` §7, `../rules/disputes-design.md` §12, `../rules/tokens-design.md` §8, `../rules/stand-in-complete-design.md` §13, `../rules/entry-limits-design.md` §8, `../rules/card-numbers-design.md` §8).] |
| `proof/proof-design.md` | [errors at every other] → [errors at a lower] |
| `proof/proof-design.md` | [the line `interest`] → [the line `refunds`] |
| `proof/proof-design.md` | [suite has **89] → [suite has **92]; [directly (`NC-GYM-CARD-PROOF-1776`). The examples with a merchant refund, in `../rules/disputes-refunds-examples.md`, are no cases: the rules of a refund are not part of version 11 as it stands here.] → [directly (`NC-GYM-CARD-PROOF-1776`). ] |
| `proof/proof-design.md` | [- **Streams.**] → []; [**Streams.** The attack writes each stream itself, as for] → [The examples of `../rules/disputes-refunds-examples.md` are cases too, **17 streams of a refund beside a dispute** (`NC-GYM-CARD-PROOF-1795` to `NC-GYM-CARD-PROOF-1797`): RD1 with]; [for the parts cases of §17.3,] → [with the claim alone,]; [§17.3, with a manifest of kind `edited` that states] → [alone, with]; [states the example's `refunds_per_account`, a `refund_permille`] → [with the refund alone]; [`refund_permille` and a `refunds_most_per_account` of 0 and the default for each other setting. The four stand-in parameters] → [alone and with both; RD3 with either]; [of the examples are these defaults,] → [of the two first; RD4 with the whole]; [defaults, and no request] → [whole and with 40,000 returned; RD8 with and without the refund that arrives; RD9 with each]; [request of theirs is late.] → [each |
| `proof/proof-design.md` | [**Beside version 8.**] → [**Beside version 10.**]; [records of `interest`] → [records of `presented`, and those of `disputes` without its claims and verdicts,]; [at version 8] → [at version 10] |
| `proof/proof-design.md` | [VI2, VI3, VI5] → [VI2, VI3, VI5, VI6]; [VI5 and VI6] → [VI6 and VR1]; [at version 8] → [at version 10] |
| `proof/proof-design.md` | [\| E34, 4 Mar] → [\| E95, 3 Jan 00:02]; [Mar \| 3 Mar] → [00:02 \| 2 Jan]; [\| slot 28] → [\| slot 23] |
| `proof/proof-design.md` | [\| E34, 4 Mar] → [\| E96, 3 Jan 00:02]; [Mar \| 3 Mar] → [00:02 \| 2 Jan]; [\| slot 28] → [\| slot 23]; [28 `state` 9] → [23 `state` 7] |
| `proof/proof-design.md` | [\| E15, 11] → [\| E97, 3]; [Jan \| —] → [Jan \| 2 Jan and its ingress]; [\| slot 27] → [\| slot 23]; [27 `state` 0,] → [23 `state` 7,]; [0 \| DV9] → [0 \| DV11, VI5] |
| `proof/proof-design.md` | [\| E15, 11] → [\| E97, 3]; [Jan \| —] → [Jan \| 2 Jan and its ingress]; [\| slot 27] → [\| slot 23]; [27 `state` 0,] → [23 `state` 8,]; [0 \| DV9] → [0 \| DV11, VI5] |
| `proof/proof-design.md` | [beside a merchant] → [beside a]; [merchant refund] → [a refund of a purchase that clears in parts over three cycles or more brings back its charges and no more]; [refund \| Not claimed.] → [more \| **False**.]; [claimed. The refund is] → [**False**. The cardholder can get more (`../rules/disputes-design.md` §13.1), and the invariants of the kept book are]; [is not part of these rules] → [are not judged there] |
| `proof/proof-design.md` | [(`NC-GYM-CARD-PROOF-1793`). "E" names] → [(`NC-GYM-CARD-PROOF-1793`). "E" and "RD" name] |
| `proof/proof-design.md` | [\| What was credited] → [\| A refund]; [be disputed] → [be disputed of a purchase]; [disputed \| E43] → [purchase \| RD4] |
| `proof/proof-design.md` | [\| One] → [\| Refund and]; [One dispute for] → [and dispute both come off]; [for a purchase and an error] → [off a statement]; [error \| E42] → [statement \| RD1] |
| `proof/proof-design.md` | [\| Of a second part] → [\| An ending credits]; [the whole posted] → [the whole]; [posted amount is left out] → [whole amount beside a refund]; [out \| E58] → [refund \| RD2] |
| `proof/proof-design.md` | [\| The time of] → [\| The charges on an amount that]; [refund has no lower bound] → [refund has returned stay]; [bound \| RX1] → [stay \| RD6] |
| `proof/proof-design.md` | [\| Interest is] → [\| A new purchase leaves the sum of]; [is a purchase of the] → [of a free]; [the cycle] → [free cycle twice]; [cycle \| E1] → [twice \| RD7] |
| `proof/proof-design.md` | [\| A reversal] → [\| A refund]; [after a part releases] → [after a credit takes]; [releases nothing] → [takes nothing back]; [nothing \| B5] → [back \| RD5] |
| `proof/proof-design.md` | [6 to 10] → [6 to 11]; [7 (`NC-GYM-CARD-PROOF-1454`). The number 11 is refused like any other unknown one.] → [7 (`NC-GYM-CARD-PROOF-1454`).] |
| `rules/card-numbers-design.md` | [version has] → [version has one of]; [has the number 11,] → [of the numbers]; [16, 18 or] → [16, 18 and] |
| `rules/disputes-design.md` | [clearing in parts) and] → [clearing in parts),]; [version 8, interest)] → [version 8, interest), `refunds-design.md` (rules version 9, merchant refunds) and `front-of-path-design.md` (rules version 10, how a card was presented)] |
| `rules/disputes-design.md` | [LEDGER or STATEMENT.] → [LEDGER or STATEMENT, and four of REFUND (§13.1).] |
| `rules/disputes-design.md` | [of version 8,] → [of version 10, the REFUND slots among them,] |
| `rules/disputes-design.md` | [C + N)] → [C + N + F)]; [N +] → [N + F +] |
| `rules/disputes-design.md` | [version 11 only] → [version 11 refunds and]; [credit a purchase.] → [credit a purchase (§13.1).]; [brings a refund, or a] → [brings a]; [the merchant's side,] → [the merchant's bank] |
| `rules/disputes-design.md` | [amounts on] → [amounts on it and the refunds that came off] |
| `rules/disputes-design.md` | [there on version 8's] → [there on the]; [8's rules] → [the rules of interest] |
| `rules/disputes-design.md` | [is kept, as in version 8,] → [is kept,]; [are what version 8] → [are what `INTEREST-041`] |
| `rules/disputes-design.md` | [departs from version 8,] → [departs from what an undisputed balance gets,]; [8, which] → [gets, which `interest-design.md`] |
| `rules/disputes-design.md` | [to VL5,] → [to VL5, VS1 to VS6,]; [VP1 to VP8 and] → [VP1 to VP8,]; [VI1 to VI6] → [VI1 to VI6, VR1 to VR8 and VF1 to VF4] |
| `rules/disputes-design.md` | [the credits] → [the credits of disputes]; [off the balance] → [off the balance, and what a refund gave back of one is added (`DISP-113`)] |
| `rules/disputes-design.md` | [of `flags` has] → [of `flags` and bytes 28 to 31 of a REFUND slot have] |
| `rules/disputes-design.md` | [the smaller minimum] → [the smaller minimum, after refunds and disputes] |
| `rules/disputes-design.md` | [\| DV3] → [\| VR1]; [DV3 \|] → [VR1 \| a `debit` stands only on a credited refund that names an approval, is no more than the refund less its new part, and all that name]; [\| one table] → [name one approval are together no more than its disputes credited (`DISP-164`)]; [table \| every barrier \| no approval has more in dispute or credited than was posted; no error stands twice; the disputes about one money are numbered from 1 on, and one that was opened beside another has another reason \|] → [(`DISP-164`) \|] |
| `rules/disputes-design.md` | [`turn` and `beside`] → [`turn` and `beside`. Whether the account was open and the part there is read from the records before the TICK] |
| `rules/disputes-design.md` | [met it.] → [met it. The later table can also show too much: an account is opened, or a part arrives, after the TICK that refused a claim for want of it and before the CHECKPOINT (E95, E96). The earlier table shows too little: an account opened after it and before the TICK is open for the claim. So DV11 takes both from the ingress, which it has, and a claim that is refused in either way is right or wrong without a gap.] |
| `rules/disputes-design.md` | [  `disputes-refunds-examples.md` has the cases.] → [\| Merchant refunds \| §13.1.]; [with `reason` 4.] → [with `reason` 4 \|] |
| `rules/disputes-design.md` | [\| 2] → [\| Presentation]; [2 \| `CREDITED`] → [Presentation \| None. A claim names a purchase, however its card was presented; the forged and the proven one can both be disputed]; [`CREDITED` \| the disputed amount and its charges \|] → [disputed \|] |
| `rules/disputes-design.md` | [### 8.2 After] → [### 13.1 A Refund of]; [After a denial] → [of a Disputed Purchase] |
| `rules/disputes-design.md` | [- **Merchant refunds.**] → []; [A refund and] → [A refund is the merchant's money, a credit after]; [a dispute] → [a dispute the issuer's. Both]; [off once. Three] → [off once. Six]; [rules join the two:] → [rules join them; T1 to T6 are their names in `disputes-refunds-examples.md`.] |
| `rules/disputes-design.md` | [- **The common bound.**] → [1. **One figure (T1).**]; [What is *left*] → [What is left]; [approval is one figure:] → [approval is]; [what was posted to it,] → [what was posted,]; [less what has been] → [less what its refunds take off, less what its ended disputes]; [been credited for it, by whatever rule (`DISP-142`). In version 11 only disputes credit a purchase. A version that brings a refund, or a credit from the merchant's side, adds its amounts to this figure and to no other line. The figure is read twice.] → [disputes credited (`DISP-142`, `REFUND-083`).]; [at most what is left] → [at most that,]; [left less what the] → [that, less its]; [the open disputes of the approval are about, and one that finds nothing] → [its open disputes. A claim after a refund in full]; [state 11 (`DISP-052`, `DISP-053`). An ending credits at most what is left at that moment (`DISP-143`). So no cent is  |
| `rules/disputes-design.md` | [\| **A] → [2. **The]; [**A refund after a credit for a part** (needed when refunds exist, §13) \|] → [**The refund first (T2).**]; [\| The credit is taken back only as far as refunds and credits together are above the posting \| The lesser] → [(T2).** The old part]; [lesser of refund and credit is taken back \| 60,000 posted, 30,000 credited, then] → [part of]; [a refund of 40,000: the first takes 10,000 back, the second 30,000.] → [a refund comes off what a statement asks for.]; [For the second speaks that] → [For the disputes about]; [that the merchant may have paid] → [about the same purchase no more comes off beside it than what the statement still charges]; [for the same error (comment 13(c)(2)-2). But no record says so, and] → [for the purchase (`DISP-139`, `DISP-161`, `DISP-162`). Of 150,000]; [with a] → [with a purchase of 100,000 in dispute that came back in full, 50,000 stay d |
| `rules/disputes-design.md` | [ ] → []; [ 3.] → [3. **The credit (T3).**]; [3. A refund that comes after a credit takes back what refunds and credits together are above the posting, at most the credit, and no charge (comment 13(c)(2)-2 speaks of the merchant's credit). This is the figure of the first rule read in the other order: a] → [(T3).** A]; [that ends after a refund] → [that ends]; [most what is left, and a refund after a credit has] → [most what the first figure leaves at that moment (`DISP-143`), down]; [has to leave the same total. Otherwise the cardholder's money depends on which came first.] → [down to 0.] |
| `rules/disputes-design.md` | [- While] → [4. **The charges (T4).** The kept book leaves out the whole amount that was *found wrong*, also the part that the merchant returned meanwhile (`DISP-160`): 1026.13(e)(1) asks for the charges on the disputed amount, whoever returned it. No byte is needed for it, since the state, `disputed` and `verdict_amount` say it. So]; [a dispute is open, the disputed amount stays in the balance, uses up open-to-buy] → [a dispute can credit 0]; [open-to-buy and stands on statements. No due test asks for it, nor for the] → [0 and still give back a]; [the late fees] → [a late fee]; [fees and the] → [fee and]; [the interest that belong to it.] → [and interest (RD6, RD10).] |
| `rules/disputes-design.md` | [-] → [5.]; [- **A] → [5. **A purchase of the running cycle (T5).** The]; [**A sum] → [The sum of a cycle]; [that is too low in] → [that is free of interest so far takes a new purchase off once, for]; [in the cycle of a credit.** The recount of VI5 knows] → [for the refund first and for]; [knows the daily balances of the kept book] → [for the dispute]; [book only from the next cycle on. Within the cycle DV4, DV5 and the marks are exact and the running sum is bounded from above. The comparison with a second program finds it at once, and so does E21.] → [dispute only as far as something remains (`DISP-163`, `DISP-165`; RD7).] |
| `rules/disputes-design.md` | [  3. A] → [6. **A]; [A refund] → [**A refund after the credit (T6)** counts in full, as every refund does. The step]; [refund that comes after a credit] → [step that credits it]; [most the credit,] → [most the credits that still stand,]; [credit, and no charge (comment 13(c)(2)-2 speaks of the merchant's credit). This] → [stand, and writes that amount into `REFUND.debit` (`DISP-155` to `DISP-159`; RD5, RD9). It]; [is the] → [is the first]; [the figure of the first rule] → [first figure]; [other order: a dispute that ends after a refund credits at most what is left, and a refund after a credit has to leave the same total. Otherwise] → [other order: otherwise]; [cardholder's money depends] → [cardholder's money would depend]; [came first.] → [came first. The DISPUTE slot does not change, and fees and interest that came back stay with the cardholder. Comment 13(c)(2)-2 lets a creditor take |
| `rules/disputes-design.md` | [A withdrawal has no credit,] → [A step credits the payments first, then the refunds in ascending number, then takes in the claims]; [credit, and] → [claims and then the verdicts (`DISP-042`). A refund and a verdict of one step give]; [the same field keeps its day: that] → [the same balance in either order. Which]; [that of] → [Which of `credited` and `debit` holds]; [of the verdict, inside the step that takes it in (`DISP-154`). The] → [holds the]; [The amount was out of the balance] → [the amount depends]; [balance on every closed day before that. The second in the record does not say so: a record can come weeks after the day that it names (E94).] → [depends on it.] |
| `rules/disputes-design.md` | [\| (7),] → [What]; [(7), a statement] → [What a refund does to a due test]; [that was] → [that was already made stays as `refunds-design.md` §7.4 has it, also when a later credit judges the statement again: a refund that came after the test (`AFTER_TEST`) is]; [was not sent to the last known address \| no account has an address \|] → [is not put in its place (`DISP-161`).] |
| `rules/disputes-design.md` | [**The bound.** Where] → [**What]; [Where the amount] → [**What the table cannot say.** What a statement still charges]; [amount for a repeat is not below the one for a first miss, the account never owes more than in a year without the purchase. With a smaller amount for a repeat it can: a small fee that only the year without the purchase has makes a later miss a repeat there, an] → [charges for]; [purchase is credited,] → [purchase is known from]; [credited, the year to compare with is the one in which only the rest was bought; the account can owe less than that by the interest on the rest for] → [from the table]; [long as it was set aside. On] → [long as at most one later cycle has posted to it: `last_cycle_posted` is that cycle's amount (`refunds-design.md` §5.2). For a purchase that clears in parts over three cycles or more]; [On the streams] → [more the figure for an older statement |
| `rules/disputes-design.md` | [- `new_balance`, `purchases` and `late_fee` of] → [An unnamed refund meets no dispute. It comes off]; [a statement contain what] → [a statement as before, and nothing of it]; [what is in dispute, as 1026.13(d)(4) allows.] → [it is a `debit`.] |
| `rules/disputes-design.md` | [### 6.2] → [### 13.2]; [6.2 What comes off] → [13.2 What Later Areas Need] |
| `rules/disputes-design.md` | [**What later areas need.**] → [] |
| `rules/disputes-design.md` | [Given (`DISP-143`), with the term for] → [Given (`DISP-143`), where]; [own credits at 0 until it exists] → [own credits become a further term] |
| `rules/disputes-design.md` | [  3.] → [\| HR-D15 \|]; [3. A refund that comes after a credit takes back what refunds and credits together are above the posting, at most the credit, and no charge (comment 13(c)(2)-2 speaks of the merchant's credit). This is the figure of the first rule read in the other order: a di] → [\| A]; [a credit has to leave] → [a credit \|]; [leave the same total. Otherwise] → [\| the step that credits]; [Otherwise the cardholder's money depends on which came first.] → [credits the refund takes back what is above the posting, without an order of the issuer \|] |
| `rules/disputes-design.md` | [a part** (needed when refunds exist, §13)] → [a part**] |
| `rules/disputes-design.md` | [A withdrawal has no credit, and] → [\| **Who takes]; [and the same field keeps its day:] → [takes the surplus back** \| The step]; [day: that] → [step that credits the refund (HR-D15) \| An order]; [of the verdict, inside the step that takes it in (`DISP-154`). The amount was out] → [of the issuer, as a record; a report, and no change]; [the balance on every closed day before that. The second in the record does not say so:] → [the balance \| An order needs]; [a record can come weeks after] → [a record kind, and]; [after the day that] → [and the money would stand on the account until]; [that it names (E94).] → [until it came. With a report alone the account keeps the same money twice \|] |
| `rules/disputes-design.md` | [\| **Later payment] → [\| **Where the surplus is kept** \| `REFUND.debit`, on the refund]; [payment that meets] → [refund that caused it \| The DISPUTE slot, with]; [a smaller minimum** \| Added to the credited dispute with the lowest number] → [a smaller `credited`]; [\| A credit of its own, without a] → [\| A]; [a dispute] → [A dispute that has ended does not change (DV8), and several disputes can stand behind one refund]; [dispute \| Every credit then stands in a DISPUTE slot, and DV4 can add them up \|] → [refund \|] |
| `rules/disputes-design.md` | [\| §9] → [\| §13.1]; [§9 \| 042] → [§13.1 \| 142]; [042 to 045, 060] → [142 to 143, 155]; [060 to 069, 143, 154] → [155 to 163, 165 to 166] |
| `rules/disputes-design.md` | [at version 10, or name 11 as well,] → [at version 10]; [11: `WIRE-017`, `WIRE-030`, `SETTLE-069` to `-073`, `STMT-045` and `-046`, `INV-004`, `INV-036` and `-037`, `INTEREST-012`, `-018` to `-021`, `-032`, `-036`, `-039`, `-040`,] → [11: `WIRE-017`, `SETTLE-073`, `STMT-046`, `INTEREST-036`,]; [`-054`, `-055`, `-066`, `-067`,] → [`-054`, `-055`,]; [`-067`, `-069`, `-070`, `-072`,] → [`-055`, `-069`,]; [`-073` and `-075`] → [`-073` and `-076`, `REFUND-002`, `-008`, `-017`, `-020`, `-024`, `-034`, `-039`, `-046`]; [`-075` to `-077` end there; `WIRE-007`, `WIRE-013`, `WIRE-016`, `WIRE-124`] → [`-046` to `-048`, `-050`, `-052`, `-054`, `-056`, `-059`, `-062` to `-067`, `-084`, `-085`, `-088`, `-089`, `-094`]; [`WIRE-124` and `LIMIT-048` name 11.] → [`-094` and `-095`, and `FRONT-001`, `-043` and `-051`.]; [stand in] → [stand in their place. Where a line of version 9 or 10 stands in]; [place  |
| `rules/disputes-examples.md` | [## E51: grace] → [\| E95 to E97 \| a claim that is refused for what]; [grace comes back for] → [what comes right after its step, and]; [for one cycle and is lost] → [and one that finds it]; [lost in it] → [it in its step \|] |
| `rules/disputes-examples.md` | [= 4`,] → [= 4`, `F = 0`,] |
| `rules/disputes-examples.md` | [time named.] → [time named. The request reads the chip and carries the correct value for it (`front-of-path-examples.md`), without which version 10 and later ones refuse it; the byte `presentation` that it leaves on the approval is not stated.] |
| `rules/disputes-examples.md` | [stream of E25] → [stream of E25, with the presentation of the requests here,]; [at version 8] → [at version 10]; [11 with] → [11 with `F = 0` and]; [at version 8] → [at version 10]; [of version 8] → [of version 10] |
| `rules/disputes-examples.md` | [## E9:] → [## E95:]; [E9: a statement] → [E95: a claim]; [before the purchase] → [before the account]; [purchase is not touched] → [account is open] |
| `rules/disputes-examples.md` | [`DAYS = 24`. No TICK after 1 Jan 12:00 and before] → [`DAYS = 3`. Account 0 is opened at]; [3 Jan 00:00. A further TICK] → [3 Jan 00:01. The CHECKPOINT of 3 Jan 00:00 stands]; [TICK at 2] → [stands at 3]; [2 Jan 12:00.] → [3 Jan 00:02.] |
| `rules/disputes-examples.md` | [0 \| 10 `REFUSED_LATE`] → [0 \| 7 `REFUSED_NOT_OPEN`] |
| `rules/disputes-examples.md` | [The last day] → [The TICK]; [day of] → [TICK of 3 January finds the account not open and refuses the claim. The opening comes a minute later and the CHECKPOINT after it, so the image shows an open account beside]; [claim that is] → [claim that was refused because it was]; [is not of unauthorized use is] → [was not open. The record that opens it stands behind]; [is the 60th after the cut of the first statement that shows the amount.] → [behind the TICK, and DV11 reports nothing.] |
| `rules/disputes-examples.md` | [## E86:] → [## E96:]; [E86: a credit in] → [E96: a claim before its]; [in part while another claim is open] → [its part] |
| `rules/disputes-examples.md` | [`DAYS = 28`.] → [`DAYS = 3`. The CHECKPOINT of 3 Jan 00:00 stands at 3 Jan 00:02.] |
| `rules/disputes-examples.md` | [0, `interest_sum` 0.] → [0, `interest_sum` 40,000.] |
| `rules/disputes-examples.md` | [] → [When the TICK of 3 January takes the claim in, part 0 alone has come, so the bit of part 1 is clear and the claim ends in state 8.]; [The first] → [8. The part comes a minute later and the CHECKPOINT after it. The image shows a part that is there and a claim that was refused because it was not. The]; [record of a kind stands. A different] → [record of the part stands behind the TICK, and DV11 reports nothing. The step of 4 January posts the 40,000, and they stand in the sum of the free cycle for]; [different one leaves a bit, so that it] → [for one day. The claim]; [can be counted; the same one] → [can be made]; [one again leaves nothing.] → [made again in another place.] |
| `rules/disputes-examples.md` | [## E40:] → [## E97: the account, its purchase and the]; [E40: claim and verdict] → [the claim]; [in one long window] → [in one step] |
| `rules/disputes-examples.md` | [`DAYS = 28`.] → [`DAYS = 3`. Account 0 is opened at 2 Jan 06:00.] |
| `rules/disputes-examples.md` | [TICK of] → [TICK of 3 January finds the account open and the part posted, and opens the dispute. The table of]; [2 January at 12:00 posts] → [2 January has neither. A program that refuses]; [posts the purchase on 2 January and cuts S0 on] → [refuses the claim with state 7 or 8 leaves a table that agrees with that earlier one. The records before]; [on the same day, with the purchase on] → [before the TICK have both, so DV11 reports]; [on it. The claim names that day and S0, and it is opened. S0 asks for nothing on 24 January.] → [reports it.] |
| `rules/disputes-refunds-examples.md` | [**What the two need from each other.**] → [Specs: `disputes-specs.md`. Design: `disputes-design.md` §13.1.]; [is the merchant's money, a credit after] → [is the matter of `refunds-design.md`,]; [a dispute the issuer's. Both can] → [a dispute of `disputes-design.md`; here both]; [one purchase.] → [one purchase. `gym/card-year/third-model/disputes/disputes_refunds.py` plays every example.] |
| `rules/disputes-refunds-examples.md` | [## RD6: charges on an amount] → [**The six rules**, by the names]; [that the merchant has returned] → [that the examples use:] |
| `rules/disputes-refunds-examples.md` | [\|] → [\| Rule]; [\| \| Balance] → [Rule \| In short]; [Balance \|] → [short \| Lines \|] |
| `rules/disputes-refunds-examples.md` | [- **T1,] → [\| T1,]; [**T1, one figure.** What] → [T1, one figure \| what]; [an approval (`DISP-142`)] → [an approval]; [posted, less the credited] → [posted, less what its]; [credited refunds that name it,] → [its refunds take off,]; [ended disputes credited. A claim is about at most that less its open disputes. The term for refunds is 0 on this tree.] → [ended disputes credited \| `DISP-142` \|] |
| `rules/disputes-refunds-examples.md` | [- **T2, once off a statement,] → [\| T2,]; [the refund first.** The old part of] → [the refund first \| beside]; [a refund comes off what a statement asks for. For the disputes on the same approval (`DISP-139`)] → [a refund]; [comes off beside] → [comes off a statement for the disputes than what]; [beside it than the statement] → [what it]; [for the purchase, that is, what was posted to it by that statement and not refunded.] → [for the purchase \| `DISP-139`, `DISP-161`, `DISP-162` \|] |
| `rules/disputes-refunds-examples.md` | [- **T3,] → [\| T3,]; [**T3, the credit.** A] → [T3, the credit \| a]; [dispute that ends, by a verdict or by silence,] → [dispute that ends]; [that moment (`DISP-143`). State 2, 3 or 5 can then stand beside a `credited` that is lower than the state alone would say, down to 0 (`DISP-124`).] → [that moment \| `DISP-143` \|] |
| `rules/disputes-refunds-examples.md` | [## RD6:] → [\| T4, the]; [RD6: charges] → [the charges \| fees and interest come back]; [charges on an] → [back on the whole]; [amount that the merchant] → [amount that was found wrong, also where a refund]; [has returned] → [has returned it \| `DISP-160` \|] |
| `rules/disputes-refunds-examples.md` | [- **T5,] → [\| T5,]; [the running cycle.** The] → [the running cycle \| it leaves the]; [free cycle takes a new purchase off] → [free cycle]; [refund first and for the dispute only as far as something remains.] → [refund first \| `DISP-163`, `DISP-165` \|] |
| `rules/disputes-refunds-examples.md` | [- **T6,] → [\| T6,]; [after the credit** is credited in full, as every refund is. In the same step the issuer takes back] → [after the credit \|]; [refunds and dispute] → [refunds and]; [the posting, but] → [the posting,]; [most the credit. Fees] → [most the credit, is taken back by the step that credits the refund,]; [Fees and interest that came back stay with the cardholder. Comment 13(c)(2)-2 lets an issuer take its credit back when the merchant has credited the same error. `DISP-069` does not allow it on this tree; the rules of refunds have] → [refund, and stands in `REFUND.debit` \| `DISP-156`]; [have to add it.] → [`DISP-156` to `DISP-159` \|] |
| `rules/disputes-refunds-examples.md` | [that of `disputes-examples.md`.] → [that of `disputes-examples.md`, with `F = 8` places for refunds.]; [24 January.] → [24 January. Every record stands at 12:00 of the day named, and the late fees are 2,500 (first) and 3,500 (repeat) where an example states one. A claim is of `reason` 3 and names the day on which its purchase was posted and the first statement that shows it, where no other is named. Every refund names the disputed purchase.] |
| `rules/disputes-refunds-examples.md` | [nothing comes. The] → [nothing comes. On 8 January the]; [credit of that day] → [credit of 5 January] |
| `rules/disputes-refunds-examples.md` | [## RD10:] → [## RD11:]; [the refund comes between the claim] → [the refund]; [and the silence] → [and the verdict in one step] |
| `rules/disputes-refunds-examples.md` | [RD1, but nobody decides. The dispute lapses] → [RD1, but the refund and the verdict that upholds the 100,000 both come]; [lapses on 1 April with 100,000 in dispute and `100,000 − 100,000 = 0` left.] → [come on 20 January. One step finds both.]; [left. It] → [both. It credits the refund first (`DISP-042`), so nothing is left for the dispute: it]; [in state 5] → [in state 2]; [0, the] → [0, the refund has a `debit` of 0, and the]; [the balance loses nothing by it,] → [the balance is `150,000 − 100,000 = 50,000`. In the other order `credited`]; [it, and by T4] → [`credited` and `debit` would both be 100,000, and]; [T4 the charges on] → [and the balance]; [on the 100,000 come back.] → [balance the same.] |
| `rules/entry-limits-design.md` | [version has] → [version has one of]; [has the number 11,] → [of the numbers]; [16, 18 or] → [16, 18 and] |
| `rules/interest-design.md` | [**Disputes** need] → [**Disputes** are version 11 (`disputes-design.md`). They take]; [need two things:] → [take two things from here:] |
| `rules/interest-design.md` | [meanwhile is for that area to say;] → [meanwhile is said there (§8);] |
| `rules/interest-design.md` | [`STATEMENT.flags` is the lowest free one.] → [`STATEMENT.flags` is `IN_DISPUTE`, theirs from that version on.] |
| `rules/refunds-design.md` | [63 are free.] → [63 are free in versions 9 and 10. From version 11 on bytes 28 to 31 are `debit` (u32, written by settlement), what the refund gives back of the credits of ended disputes (`disputes-design.md` §13.1).] |
| `rules/refunds-design.md` | [the REFUND slot] → [the REFUND slot, `debit` from version 11 on,]; [slot are held for] → [on, are the place where]; [that area (`rules-design.md` §12).] → [that area adds what a refund gives back of its credits.] |
| `rules/refunds-design.md` | [- What can still be disputed] → [**Disputes** (version 11) join a refund]; [of a] → [of a disputed]; [a purchase is] → [disputed purchase with]; [is what is left of it after refunds (§7.7), less what disputes have credited. An unnamed refund is not] → [with what they do themselves. The rules are]; [not in it] → [are in `disputes-design.md` §13.1]; [it and cannot be matched with a dispute.] → [§13.1 and stand on these:] |
| `rules/refunds-design.md` | [first, and only the rest of the disputed amount] → [first, and no more]; [comes off as well.] → [comes off beside it than what the statement still charges for the purchase (`DISP-139`, `DISP-162`). Of 150,000 with a purchase of 100,000, of which 40,000 were returned and 30,000 are in dispute, 80,000 are asked for and not 110,000 (RD3).] |
| `rules/rules-design.md` | [was presented),] → [was presented), `disputes-design.md` (rules version 11, disputes),] |
| `rules/rules-design.md` | [each account, and] → [each account,]; [merchant sends back.] → [merchant sends back, and from version 11 on disputes between a cardholder and the issuer.]; [no other fee,] → [no other fee and]; [a credit balance and no dispute.] → [a credit balance.] |
| `rules/rules-design.md` | [10`, "version] → [10`, "version 11" every run with `R >= 11`, "version] |
| `rules/rules-design.md` | [(`front-of-path-design.md` §10).] → [(`front-of-path-design.md` §10). One with `R = 10` and one with `R = 11` do not differ in a slot that both have, when no record is a claim or a verdict or names a DISPUTE slot (`disputes-design.md` §1).] |
| `rules/rules-design.md` | [of version] → [of version 9 in `refunds-design.md` §3, and that of version]; [taken from it,] → [taken from it as well,] |
| `rules/rules-design.md` | [C + N)] → [C + N + F)] |
| `rules/rules-design.md` | [REFUND slots follow] → [REFUND slots stand after the approvals]; [follow (`refunds-design.md` §3).] → [approvals (`refunds-design.md` §3), and in version 11 the DISPUTE slots after these.] |
| `rules/rules-design.md` | [+ N)`,] → [+ N)`, in versions 9]; [N)`, and in version 11] → [9 and 10]; [+ N] → [+ N + F)`, from version 11 on `1 + A × (2 + C + N + F] |
| `rules/rules-design.md` | [in version] → [in version 11, 9 or 10, or, in version] |
| `rules/rules-design.md` | [AUTH, APPROVAL and,] → [AUTH, APPROVAL,]; [in version 2,] → [in version 2]; [2, LEDGER] → [2 LEDGER and in version 11 DISPUTE] |
| `rules/rules-design.md` | [four bytes in] → [four bytes from]; [version 9] → [version 9 on; on DISPUTE two numbers that settlement writes (version 11, `32..36`)] |
| `rules/rules-design.md` | [in version 8 and] → [in version 8,]; [in version 9.] → [in version 9 and `disputes-design.md` §5 to §10 in version 11.]; [`front-of-path-design.md` §5.3,] → [`front-of-path-design.md` §5.3, in version 11 bytes `0..27` of a DISPUTE slot,] |
| `rules/rules-design.md` | [of version] → [of version 11 in `disputes-examples.md` and `disputes-refunds-examples.md`, those of version] |
| `rules/rules-design.md` | [those of] → [those of disputes HR-D1 to HR-D15 in `disputes-design.md` §14, those of] |
| `rules/rules-design.md` | [the card;] → [the card; 11, with these and disputes;] |
| `rules/rules-design.md` | [7 of `grace`] → [7 of `grace`,]; [`grace` and] → [`grace`, and bits 3 to 7] |
| `rules/rules-design.md` | [\| The other side of a dispute, between the issuer and the merchant's bank] → [\| Chargebacks]; [DISPUTE `36..40`; bits 1] → [DISPUTE `36..40`; REFUND `28..32` holds what a refund gave back of a dispute's credit (`disputes-design.md` §13.1), and that area adds its own credits]; [1 to 7 of `marks` (`disputes-design.md` §13)] → [credits to it] |
| `rules/stand-in-complete-design.md` | [version 10),] → [version 10), `disputes-design.md` (rules version 11),] |
| `rules/tokens-design.md` | [Stands on:] → [Stands on: `disputes-design.md` (rules version 11),] |
| `rules/tokens-design.md` | [of version 10. A run with `R = 11`, which this tree does not have, is refused, and so is 13.] → [of version 11.] |
| `world/world-design.md` | [**Fourteen] → [**Fifteen]; [forged, version] → [forged, version 11, in which a cardholder can say that a charge is wrong, version]; [version has the number 11,] → [version has]; [one of] → [one of the numbers]; [16, 18 or] → [16, 18 and] |
| `world/world-design.md` | [those (§17.5), and] → [those (§17.5),]; [after those (§18.6);] → [after those (§18.6), and version 11 ten more, after those (§19.5);] |
| `world/world-design.md` | [stream, version] → [stream, version 11 stream, version]; [9, 10,] → [9, 10, 11,]; [9, 10,] → [9, 10, 11,]; [9, 10,] → [9, 10, 11,]; [9, 10,] → [9, 10, 11,]; [9, 10,] → [9, 10, 11,]; [9, 10,] → [9, 10, 11,]; [9, 10,] → [9, 10, 11,]; [9, 10,] → [9, 10, 11,]; [21; 10,] → [21; 10, 11, 12, 17, 20 or 21; 11,] |
| `world/world-design.md` | [§17.1, §18.1,] → [§17.1, §18.1, §19.1,]; [9, 10,] → [9, 10, 11,] |
| `world/world-design.md` | [\| 7] → [\| 16]; [7 \| Advice] → [16 \| Claim (§19.2)]; [Advice \| approval] → [(§19.2) \| DISPUTE] |
| `world/world-design.md` | [\| 7] → [\| 17]; [7 \| Advice] → [17 \| Verdict (§19.2)]; [Advice \| approval] → [(§19.2) \| DISPUTE] |
| `world/world-design.md` | [record has] → [record has one of]; [has the rank 11 or 12.] → [of the ranks 11, 12, 14 and 15.] |
| `world/world-design.md` | [§17.1, §18.1,] → [§17.1, §18.1, §19.1,] |
| `world/world-design.md` | [in §18.5,] → [in §18.5, W29 and W30, of streams of version 11 and higher only, in §19.4,] |
| `world/world-design.md` | [with `rules_version`] → [with `rules_version` 11 also 5 to 11, with `rules_version`]; [5 to 8, 11 and] → [5 to]; [5 to 8, 11,] → [5 to]; [and §18.5,] → [and §18.5, for version 11 §19.4,]; [9, 10,] → [9, 10, 11,]; [W23 to W28,] → [W23 to] |
| `world/world-design.md` | [(§18.7), from] → [(§18.7), from 11 on those of the disputes (§19.6), from] |
| `world/world-design.md` | [  V12(PaymentParams,] → [  V11(PaymentParams,]; [RefundParams, FrontParams, CredentialParams),] → [RefundParams, FrontParams, DisputeParams),] |
| `world/world-design.md` | [RefundParams, FrontParams,] → [RefundParams, FrontParams, DisputeParams,] |
| `world/world-design.md` | [RefundParams, FrontParams,] → [RefundParams, FrontParams, DisputeParams,] |
| `world/world-design.md` | [RefundParams, FrontParams,] → [RefundParams, FrontParams, DisputeParams,] |
| `world/world-design.md` | [`V2` to `V10`,] → [`V2` to]; [2 to 10,] → [2 to]; [9, 10,] → [9, 10, 11,]; [§17.6, §18.7,] → [§17.6, §18.7, §19.6,] |
| `world/world-design.md` | [§17.1, §18.1,] → [§17.1, §18.1, §19.1,] |
| `world/world-design.md` | [the first 114] → [the first 115 those of 11, the first 124]; [the first 124] → [the first 134]; [the first 130] → [the first 140]; [§17.5, §18.6,] → [§17.5, §18.6, §19.5,]; [The numbers 106 to 115,] → [The numbers] |
| `world/world-design.md` | [the first 114] → [the first 115 for 11, the first 124]; [the first 124] → [the first 134]; [the first 130] → [the first 140] |
| `world/world-design.md` | [2 to 10,] → [2 to]; [3 to 10,] → [3 to]; [4 to 10,] → [4 to]; [5 to 10,] → [5 to]; [6 to 10,] → [6 to]; [7 to 10,] → [7 to]; [9, 10,] → [9, 10, 11,]; [9, 10,] → [9, 10, 11,]; [version 10,] → [version 10, 11,]; [of §18.1,] → [of §18.1, one of version 11, 12, 17, 20 or 21 without those of §19.1,] |
| `world/world-design.md` | [9, 10,] → [9, 10, 11,]; [9, 10,] → [9, 10, 11,]; [9, 10,] → [9, 10, 11,]; [9, 10,] → [9, 10, 11,]; [9, 10,] → [9, 10, 11,]; [9, 10,] → [9, 10, 11,]; [9, 10,] → [9, 10, 11,]; [9, 10,] → [9, 10, 11,]; [is 10,] → [is 10, 11,]; [21 (`NC-GYM-CARD-WORLD-890`),] → [21 (`NC-GYM-CARD-WORLD-890`), the version 11 additions exactly when it is 11, 12, 17, 20 or 21,] |
| `world/world-design.md` | [a version 8] → [a version 10]; [Everything above] → [Everything above that this document says of version 10]; [holds for it as it does for version 8,] → [holds for it, refunds and forgeries included,] |
| `world/world-design.md` | [Version] → [Parameters of version]; [Version 11 parameters] → [version 11 and higher]; [of version 8,] → [of version 10,] |
| `world/world-design.md` | [without them,] → [without them, with those of §2.4 to §2.8, §15.1, §16.1, §17.1 and §18.1 that are missing,] |
| `world/world-design.md` | [3, 1, 2] → [3, 1, 2, and with the settings of §17.1 and §18.1 at their defaults] |
| `world/world-design.md` | [below(x)` cents (`NC-GYM-CARD-WORLD-947`).] → [below(x)` cents (`NC-GYM-CARD-WORLD-947`), but never about more than the refunds and the claims of the purchase that were written with an earlier time leave of what is posted. Where they leave nothing, there is no claim.] |
| `world/world-design.md` | [### 4.5] → [Claims stand behind all other records with their timestamp and verdicts behind the claims (§5.1, `NC-GYM-CARD-WORLD-969`).]; [reference model in the loop] → [reference model gets `disputes_per_account` (`NC-GYM-CARD-WORLD-971`).] |
| `world/world-design.md` | [of version 8,] → [of version 10,]; [8, and four] → [10, and seven more, so that a well-formed one has 124 lines. Four are]; [four parameter lines more,] → [are parameter lines,]; [directly after `full_cent_permille` (`NC-GYM-CARD-WORLD-955`).] → [directly after `forged_claim_permille` (`NC-GYM-CARD-WORLD-955`, `NC-GYM-CARD-WORLD-974`).] |
| `world/world-design.md` | [directly after `records_reversal`,] → [directly after `records_refund`,]; [directly after `approvals_split`] → [directly after `requests_forged_claimed`]; [`approvals_split` (`NC-GYM-CARD-WORLD-956`).] → [`requests_forged_claimed` (`NC-GYM-CARD-WORLD-956`). `to_bytes` writes the seven at versions 11, 12, 17, 20 and 21 alone (`NC-GYM-CARD-WORLD-972`).]; [N +] → [N + F +] |
| `world/world-design.md` | [absence at version] → [absence at versions]; [version 11,] → [versions 11, 12, 17, 20 and 21,] |
| `world/world-design.md` | [W1 counts category 12] → [W1 counts categories 9 and 10]; [12 as `records_credential` (`NC-GYM-CARD-WORLD-1017`).] → [10 as `records_dispute_claim` and `records_dispute_verdict` (`NC-GYM-CARD-WORLD-966`).] |
| `world/world-design.md` | [The properties of a version 8 stream hold for one of version 11.] → [-]; [the two new] → [the two]; [new kinds (`NC-GYM-CARD-WORLD-959`),] → [two kinds (`NC-GYM-CARD-WORLD-959`)]; [(`NC-GYM-CARD-WORLD-959`), and there are two properties more (`NC-GYM-CARD-WORLD-960`, `NC-GYM-CARD-WORLD-961`):] → [(`NC-GYM-CARD-WORLD-959`) and hold for every other as at version 10 (`NC-GYM-CARD-WORLD-967`).] |
| `world/world-design.md` | [of one `CREDENTIAL`,] → [of one claim]; [`CREDENTIAL`, and the two legs] → [claim and one]; [legs of a request agree in `secondary_value` as well (`NC-GYM-CARD-WORLD-1018`).] → [one of one verdict (`NC-GYM-CARD-WORLD-968`).] |
| `world/world-design.md` | [W15 has one rank more,] → [W15 has]; [more, the tenth,] → [has the two last ranks of §5.1]; [tenth, for a `CREDENTIAL`, ordered by account, class and action (`NC-GYM-CARD-WORLD-1019`).] → [§5.1 for them (`NC-GYM-CARD-WORLD-969`).] |
| `world/world-design.md` | [- W11 holds for the `domain_id` of a `CREDENTIAL`, which is an AUTH slot;] → [- W11,]; [pass over the record (`NC-GYM-CARD-WORLD-1024`). Whose number it carries is a matter of W31.] → [pass over them (`NC-GYM-CARD-WORLD-970`).] |
| `world/world-design.md` | [The properties of a version 8 stream hold for one of version 11. W3 and W4 cover the records of the two new kinds (`NC-GYM-CARD-WORLD-959`), and there] → [There] |
| `world/world-design.md` | [has the 72] → [has the 105]; [of version 8] → [of version 10]; [and ten more] → [and ten more, 115 in all]; [lower version.] → [lower version. Kinds that choose any message or a data record choose among claims and verdicts too (`NC-GYM-CARD-WORLD-975`), and `mutate` carries the settings and `disputes_most_per_account` of its base unchanged (`NC-GYM-CARD-WORLD-973`).] |
| `world/world-design.md` | [`Rules::V7`,] → [// `Rules::V11`,]; [in §11. Beside them version 7 adds:] → [in §11.] |
| `world/world-design.md` | [// the counts] → [// the count] |
| `world/world-design.md` | [ pub requests_stolen:] → [ pub disputes_most_per_account:] |
| `world/world-design.md` | [a version 10] → [a version 11]; [of version 10] → [of version 11]; [reversals, interest, refunds] → [reversals, interest, refunds, forgeries]; [refunds and forgeries] → [forgeries and disputes] |
| `world/world-design.md` | [§15.1, §16.1, §17.1] → [§15.1, §16.1, §17.1, §18.1]; [§17.1 and §18.1,] → [§18.1 and §19.1,] |
| `world/world-design.md` | [= 12`,] → [= 12`, the settings of §19.1 at their defaults but for `disputes_per_account = 0`, `dispute_permille = 0` and `missing_payment_permille = 0`,] |
| `world/world-design.md` | [the version 10] → [the version 11]; [the same one.] → [the same one; claims and verdicts stand behind it (§5.1).] |
| `world/world-design.md` | [of version 10,] → [of version 11,]; [12 has 128] → [12 has 135]; [directly after `forged_claim_permille`,] → [directly after `verdict_weights`,]; [directly after `records_refund`.] → [directly after `records_dispute_verdict`.]; [directly after `requests_forged_claimed`] → [directly after `disputes_most_per_account`] |
| `world/world-design.md` | [= 0`,] → [= 0`, `disputes_per_account = 0`, `dispute_permille = 0`, `missing_payment_permille = 0`,] |
| `world/world-design.md` | [RefundParams, FrontParams,] → [RefundParams, FrontParams, DisputeParams,] |
| `world/world-design.md` | [RefundParams, FrontParams,] → [RefundParams, FrontParams, DisputeParams,] |
