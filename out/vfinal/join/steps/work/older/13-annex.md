## Annex 1: requirement lines

### New on the line, in neither text (6)

| Line | Text |
|---|---|
| `ENGINE-OPS-247` | Where `R` is 13 or higher, `card.edge` shall return `PASS` for an `ADVICE` with a `primary_value` of 0 that passes every other application check. |
| `ENGINE-RUN-371` | `RunConstants::new` shall accept parameters with `R` = 13 exactly when it accepts them with `R` = 12 and `ESTIMATE_DAYS` and `ESTIMATE_LIFE_DAYS` are in `1 ..= 3,660`, and refuse them otherwise under the same name as at `R` = 12 where it refuses them there. |
| `RULES-LIFE-217` | Where the run parameter `R` is 13 or higher, when an `ADVICE` record (`category_code = 7`) with `primary_value` (`i64` at record byte 24) 0 meets every other condition of `STANDIN-023`, the card year shall accept it and not dead-letter it. |
| `WORLD-1104` | Where the rules version is 13 or higher, `world::generate` shall write into both legs of an extending request the `entry_mode`, the `evidence` and the `secondary_value` of the estimate, and as `evidence_value` the correct one for the leg where bit 0 of its `evidence` is set and 0 where it is not. |
| `WORLD-1105` | Where the rules version is 13 or higher, `world::generate` shall make for an extending request the draws of the concerns `ANSWER`, `ADVICE` and `LATE_LOSS` as for any other request, from streams whose key has after the candidate the place of the request among the extending requests of its purchase, from 1. |
| `WORLD-1103` | When applying one of the mutation kinds 125 to 135, `world::mutate` shall give each changed authorization leg that had the correct evidence value the correct one for its new contents. |

### Version 13's own lines with other words than in the text (109)

| Line | Old → new |
|---|---|
| `ENGINE-OPS-241` | [`R` is 13,] → [`R` is 13 to 16,]; [additions of] → [additions of `../rules/front-of-path-design.md` §2 and §3, `../rules/tokens-design.md` §3 and] |
| `ENGINE-OPS-242` | [`R` is 13,] → [`R` is 13 or higher,] |
| `ENGINE-OPS-243` | [`R` is 13,] → [`R` is 13 or higher,] |
| `ENGINE-OPS-244` | [`R` is 13,] → [`R` is 13 or higher,]; [it writes at `R` = 7.] → [it writes for a record with `kind` 0.] |
| `ENGINE-OPS-245` | [`R` is 13,] → [`R` is 13 to 16,]; [and 3,] → [and 3, an `ADVICE` of amount 0 excepted,]; [`R` = 7] → [`R` = 12] |
| `ENGINE-TICK-141` | [`R` is 13,] → [`R` is 13 to 16,]; [exactly as `rules-design.md` §6 together with] → [exactly as the documents that `NC-GYM-CARD-ENGINE-TICK-111` names, `../rules/tokens-design.md` §4.3 and]; [`../rules/approval-kinds-design.md` §7 prescribe] → [`../rules/approval-kinds-design.md` §7 prescribe, the last going before the others,] |
| `ENGINE-TICK-142` | [`R` is 13,] → [`R` is 13 or higher,]; [the fields `request_amount`] → [the fields `request_amount`, `first_day`]; [`request_amount` and `first_day`.] → [`first_day` and `last_cycle_posted`.] |
| `ENGINE-TICK-143` | [`R` is 13,] → [`R` is 13 or higher,] |
| `ENGINE-TICK-144` | [`R` is 13,] → [`R` is 13 or higher,] |
| `ENGINE-TICK-145` | [`R` is 13,] → [`R` is 13 to 16,]; [those that `NC-GYM-CARD-ENGINE-TICK-024`] → [those that `NC-GYM-CARD-ENGINE-TICK-112`]; [`R` = 4, bytes `42..44`] → [`R` = 11, the state in `token_1`, `token_2` and `card_word`] |
| `ENGINE-TICK-146` | [`R` is 13,] → [`R` is 13 or higher,] |
| `ENGINE-SETTLE-191` | [`R` is 13,] → [`R` is 13 or higher,] |
| `ENGINE-SETTLE-192` | [`R` is 13,] → [`R` is 13 or higher,] |
| `ENGINE-SETTLE-193` | [`R` is 13,] → [`R` is 13 or higher,] |
| `ENGINE-SETTLE-194` | [`R` is 13,] → [`R` is 13 or higher,] |
| `ENGINE-SETTLE-195` | [`R` is 13,] → [`R` is 13 or higher,] |
| `ENGINE-SETTLE-196` | [`R` is 13,] → [`R` is 13 or higher,] |
| `ENGINE-SETTLE-197` | [`R` is 13,] → [`R` is 13 or higher,] |
| `ENGINE-RUN-362` | [`R` 13] → [`R` 13 or higher] |
| `ENGINE-RUN-363` | [`R` 13] → [`R` 13 or higher] |
| `ENGINE-RUN-364` | [`R` 13] → [`R` 13 or higher] |
| `ENGINE-RUN-366` | [rules version 7.] → [rules version 12.] |
| `ENGINE-RUN-367` | [rules version 7] → [rules version 12] |
| `ENGINE-RUN-368` | [with the ranges `1..2`, `32..44` and `51..52`.] → [with the range `36..44`.] |
| `ENGINE-RUN-369` | [`first_day`, for 32] → [`first_day`, for 36]; [reserved range `32..44`,] → [reserved range `36..44`,]; [rules version 7.] → [rules version 12.] |
| `ENGINE-RUN-370` | [rules version 7.] → [rules version 12.] |
| `PROOF-1882` | [of `world-design.md` §2.5] → [of `world-design.md` §2.4]; [§2.5 to §2.7, §15.1] → [§2.4 to §2.8, §15.1, §16.1, §17.1, §18.1, §19.1, §20.1] |
| `PROOF-1883` | [names have another] → [names have a lower] |
| `PROOF-1885` | [manifest is 13,] → [manifest is 13 or higher,] |
| `PROOF-1932` | [manifest is 13,] → [manifest is 13 or higher,] |
| `PROOF-1886` | [manifest is 7] → [manifest is 12] |
| `PROOF-1887` | [rules version 7] → [rules version 12]; [the same fee amounts.] → [the same other parameters.] |
| `PROOF-1890` | [version 13] → [version 13 and that has a target in it,] |
| `PROOF-1900` | [other than 81] → [other than 84] |
| `PROOF-1906` | [`R = 7`,] → [`R = 12`,] |
| `PROOF-1907` | [records of `parts`] → [records of `credentialed`]; [and of `hostile-parts`] → [and of `hostile-credentialed`]; [rules version 7] → [rules version 12] |
| `PROOF-1910` | [the bytes 0, 2] → [the bytes 0] |
| `PROOF-1912` | [manifest is 13,] → [manifest is 13 or higher,] |
| `PROOF-1913` | [manifest is 13,] → [manifest is 13 or higher,] |
| `PROOF-1914` | [manifest is 13,] → [manifest is 13 or higher,] |
| `PROOF-1915` | [manifest is 13,] → [manifest is 13 or higher,] |
| `PROOF-1916` | [manifest is 13,] → [manifest is 13 or higher,]; [V29, V30,] → [V29, V30, VS2, VS4,] |
| `PROOF-1917` | [manifest is 13,] → [manifest is 13 or higher,] |
| `PROOF-1933` | [manifest is 13,] → [manifest is 13 or higher,] |
| `PROOF-1919` | [manifest is 7] → [manifest is 12] |
| `PROOF-1920` | [manifest is 7] → [manifest is 12] |
| `PROOF-1931` | [manifest is 7] → [manifest is 12] |
| `PROOF-1928` | [rules version 7,] → [rules version 12,] |
| `RULES-LIFE-137` | [is 13,] → [is 13, every run parameter that exists at `R = 12` is in the range that `TOKEN-001` gives, `(A − 1) div I <= 99,999,999`, and]; [is greater, `N` is in `1 ..= 2,047` and every other run parameter is in the range that `WIRE-008` and `LIFE-002` give for `R = 4`, `HOLD_DAYS` and `1 + A × (2 + C + N) <= 2^32 − 1` included,] → [is greater,] |
| `RULES-LIFE-138` | [`R` is 7] → [`R` is 12]; [the other,] → [the other, both runs are accepted, the stream has no data record with `category_code` 7 and `primary_value` 0,]; [record of the stream] → [record of it] |
| `RULES-LIFE-139` | [byte 78), 17] → [byte 78), `answer_ms` (`u32` at record byte 80), `entry_mode` (`u8` at record byte 84), `evidence` (`u8` at record byte 85), 2]; [(record bytes 80] → [(record bytes 86]; [80 to] → [86 to 87), `evidence_value` (8 bytes, record bytes 88 to 95), a byte that must be zero (record byte] |
| `RULES-LIFE-143` | [record bytes 80 to] → [record bytes] |
| `RULES-LIFE-145` | [97) 2 passes every host check, has bit 0 (`CRC_PRESENT`) of `record_flags` set, `OPEN_NS <= timestamp_ns < END_NS`, `0 <= primary_value <= 99,999,999`, `secondary_value = 0`, an `account_slot`] → [97) 2]; [`account_slot` and an `approval_slot` of one account, a `domain_id` equal to `account_slot` (code 2) or `approval_slot` (code 3),] → [2 and]; [of its `approval_slot`, and zero] → [of its `approval_slot` (`u32` at record byte 68) meets the conditions of `FRONT-011`, or those of `TOKEN-009` (from version 21 on `NUMBER-023`) with a number]; [zero in record bytes 80 to 96 and 100 to 127,] → [number in its `secondary_value`,]; [accept it,] → [accept it, a `primary_value` of 0 included,] |
| `RULES-LIFE-146` | [`record_crc32 = 0x26465569`] → [`record_crc32 = 0xB4307A5C`]; [`0e0000000000000000f0191813a56619 07000000030001a03075000000000000 00000000000000006955462601000000] → [`0e0000000000000000f0191813a56619 07000000030001a03075000000000000 00000000000000005c7a30b401000000]; [00000000000000000000000000000000 01000000070000004d00000023150100 00000000000000000000000000000000] → [00000000000000000000000000000000 01000000070000004d00000023150100 0000000002010000aab11ab3a6e192ba]; [APPROVAL slot 7.] → [APPROVAL slot 7, presented contactless with the correct evidence value.] |
| `RULES-LIFE-147` | [`record_crc32 = 0xF77F368F`] → [`record_crc32 = 0xCF35F018`]; [`0f0000000000000000f0f6e0197a6c19 01000000020001a00000000000000000 00000000000000008f367ff701000000] → [`0f0000000000000000f0f6e0197a6c19 01000000020001a00000000000000000 000000000000000018f035cf01000000]; [00000000000000000000000000000000 01000000080000004d00000023150100 00000000000000000000000000000000] → [00000000000000000000000000000000 01000000080000004d00000023150100 0000000002010000db2ff10d720e3b00]; [with number 0.] → [with number 0, presented contactless with the correct evidence value.] |
| `RULES-LIFE-152` | [is 13 or higher,] → [is 13 to 16,] |
| `RULES-LIFE-162` | [`R` is 13,] → [`R` is 13 to 16,]; [those that `LIFE-070`] → [those that `TOKEN-062`]; [`R = 7`] → [`R = 12`]; [AUTH, a LIMIT] → [AUTH, a LIMIT, a STANDIN, a LIFE, an INTEREST, a REFUND, a FRONT, a DISP]; [or a LIFE] → [or a TOKEN] |
| `RULES-LIFE-163` | [year shall produce the table that results from the order that `SETTLE-009` gives for `R = 3`, with] → [year shall apply]; [these rules in place] → [these rules where `DISP-042` puts those for the approvals]; [place of the two for each approval named there,] → [approvals of an account,] |
| `RULES-LIFE-190` | [byte 46), and] → [byte 46),]; [`LIFE-131` on states.] → [`LIFE-131` on states, and `APPROVAL.last_cycle_posted` (`u32` at byte 32, `REFUND-030`, `REFUND-031`).] |
| `RULES-LIFE-191` | [is 13 or higher,] → [is 13 to 16,]; [byte 49) =] → [byte 49) either]; [= 1,] → [either 1, or 6 with bits 0 and 2 of `APPROVAL.legs` (`u8` at byte 0) set,]; [6 of `APPROVAL.legs` (`u8` at byte 0)] → [6 of `legs`] |
| `RULES-LIFE-197` | [is 13 or higher,] → [is 13 to 16,]; [byte 49) =] → [byte 49) either]; [= 1,] → [either 1, or 6 with bit 2 of `legs` set,] |
| `RULES-LIFE-200` | [byte 49) =] → [byte 49) either]; [= 1,] → [either 1, or 6 with bit 2 of `legs` set, or, where `R` is 17 or higher, 12,] |
| `RULES-LIFE-209` | [in which] → [in which the first approval is not `PENDING` after the confirm rule and] |
| `RULES-LIFE-210` | [is 13 or higher,] → [is 13 to 16,]; [VK5 beside VP1 and VP3 and] → [VK5 beside]; [invariants that `LIMIT-048` names,] → [invariants that `TOKEN-077` names for `R = 12`,]; [names, with V8 and V9 in the form of `LIFE-099` and `LIFE-100`, and] → [12`, with]; [as skipped VP4 to VP6,] → [as skipped what `TOKEN-077` does and]; [clean barrier, VP7 and] → [clean barrier,]; [VK8, which need] → [VK8, which needs]; [table, and VP8,] → [table, and] |
| `RULES-LIFE-213` | [of V13 (`INV-013`)] → [of V13 (`INV-013`, `INTEREST-068`, `REFUND-065`, `DISP-116` or `TOKEN-073`)] |
| `WORLD-1042` | [§2.4 to §2.7] → [§2.4 to §2.8, §15.1, §16.1, §17.1, §18.1, §19.1]; [§2.7 and §15.1 there] → [§19.1 and §20.1 there, `refunds_per_account` by the formula of §17.1,] |
| `WORLD-1044` | [3, 4, 5] → [3, 4, 5, 6, 7, 8, 9, 10, 11]; [5 or 7] → [11 or 12]; [§2.4 to §2.7] → [§2.4 to §2.8, §15.1, §16.1, §17.1, §18.1, §19.1]; [§2.7 and §15.1] → [§19.1 and §20.1] |
| `WORLD-1045` | [than 13,] → [than 13, 17, 20 and 21,] |
| `WORLD-1046` | [rules version 13] → [rules version 13, 17, 20 or 21] |
| `WORLD-1047` | [rules version 13] → [rules version 13, 17, 20 or 21] |
| `WORLD-1048` | [version is 13,] → [version is 13 or higher,] |
| `WORLD-1049` | [rules version 13] → [rules version 13, `rate_bands` (1, 0, 0), `full_lapse_permille = 0`, `full_cent_permille = 0`, `refunds_per_account = 0`, `refund_permille = 0`, `disputes_per_account = 0`, `dispute_permille = 0`, `missing_payment_permille = 0`, `authentication_failed_permille = 0`, `forged_permille = 0`, `wallet_permille = 0`, `second_token_permille = 0`, `virtual_card_permille = 0` and `number_misuse_permille = 0`, the other settin] |
| `WORLD-1051` | [version is 13,] → [version is 13 or higher,] |
| `WORLD-1052` | [version is 13,] → [version is 13 or higher,] |
| `WORLD-1053` | [version is 13,] → [version is 13 or higher,] |
| `WORLD-1054` | [version is 13,] → [version is 13 or higher,] |
| `WORLD-1055` | [version is 13,] → [version is 13 or higher,] |
| `WORLD-1056` | [version is 13,] → [version is 13 or higher,] |
| `WORLD-1057` | [version is 13,] → [version is 13 or higher,] |
| `WORLD-1058` | [version is 13,] → [version is 13 or higher,] |
| `WORLD-1059` | [version is 13,] → [version is 13 or higher,] |
| `WORLD-1101` | [version is 13,] → [version is 13 or higher,] |
| `WORLD-1102` | [version is 13,] → [version is 13 or higher,] |
| `WORLD-1060` | [version is 13,] → [version is 13 or higher,] |
| `WORLD-1061` | [version is 13,] → [version is 13 or higher,]; [other than 0.] → [other than 0 but those that `NC-GYM-CARD-WORLD-612` excepts.] |
| `WORLD-1062` | [parameters that `WorldParams::set_rules_version(7)`] → [parameters that `WorldParams::set_rules_version(12)`] |
| `WORLD-1063` | [version 13] → [version 13 that has a target in it] |
| `WORLD-1064` | [version is 13,] → [version is 13 or higher,] |
| `WORLD-1098` | [version is 13,] → [version is 13 or higher,] |
| `WORLD-1097` | [rules version 13,] → [rules version 13 or higher,] |
| `WORLD-1065` | [version is 13,] → [version is 13 or higher,]; [the line `reversal_permille`,] → [the line `reversal_permille` and before those of `NC-GYM-CARD-WORLD-721`,] |
| `WORLD-1066` | [version is 13,] → [version is 13 or higher,]; [the line `approvals_split`,] → [the line `approvals_split` and before those of `NC-GYM-CARD-WORLD-797`,] |
| `WORLD-1067` | [`rules_version` is not 13] → [`rules_version` is none of 13, 17, 20 and 21] |
| `WORLD-1068` | [`rules_version` is 13] → [`rules_version` is 13, 17, 20 or 21]; [line that `WORLD-629`, `WORLD-630`,] → [line that] |
| `WORLD-1069` | [rules version 13] → [rules version 13, 17, 20 or 21] |
| `WORLD-1070` | [is 13,] → [is 13, 17, 20 or 21,] |
| `WORLD-1099` | [the lines] → [the lines of the kind settings among the lines]; [`seed` to `estimate_less_permille`, as] → [`seed` to `number_misuse_permille`, at]; [as the manifest of these parameters holds them, each with its LF.] → [at the place that `NC-GYM-CARD-WORLD-1065` gives them.] |
| `WORLD-1071` | [version is not] → [version is none of]; [not 13,] → [of 13, 17, 20 and 21,] |
| `WORLD-1072` | [`world::check` shall judge] → [`world::check` shall report]; [property W3 as `WORLD-637` says] → [property W3]; [says for version 7, except that] → [W3 for]; [`AUTH_RECORD` leg breaks it] → [`AUTH_RECORD` leg exactly]; [above 2, when] → [above 2,]; [not 2, when] → [not 2,]; [`approval_slot`, or] → [`approval_slot`, or the property would be reported at rules version 12 for the same leg with `kind` and `first` 0, and for every other data record exactly]; [or when another of its payload bytes 16 to 63 is not 0.] → [exactly when it would at rules version 12.] |
| `WORLD-1073` | [is 13,] → [is 13, 17, 20 or 21,]; [`primary_value` of 0.] → [`primary_value` of 0, nor for an `ADVICE` with a `primary_value` of 0 that names such a request.] |
| `WORLD-1074` | [is 13,] → [is 13, 17, 20 or 21,] |
| `WORLD-1075` | [is 13,] → [is 13, 17, 20 or 21,]; [as `WORLD-645` says for version 7,] → [as `WORLD-645` says,] |
| `WORLD-1076` | [is 13,] → [is 13, 17, 20 or 21,]; [as `WORLD-646` says for version 7,] → [as `WORLD-646` says,] |
| `WORLD-1077` | [is 13,] → [is 13, 17, 20 or 21,] |
| `WORLD-1078` | [1 to 79] → [1 to 124]; [rules version 7] → [rules version 12] |
| `WORLD-1094` | [version 13,] → [version 13, 17, 20 or 21,] |
| `WORLD-1095` | [version 13,] → [version 13, 17, 20 or 21,] |
| `WORLD-1100` | [version 13,] → [version 13, 17, 20 or 21,] |
| `WORLD-1096` | [that its `V7`] → [that its `V12`]; [`V7` for 7] → [`V12` for 12] |

Dropped, because a line of the line says it: `ENGINE-RUN-361`, `RULES-LIFE-150`, `RULES-LIFE-214`, `WORLD-1041`.

### Lines of the line (100, of which 35 as the text itself changed them)

| Line | Old → new |
|---|---|
| `ENGINE-OPS-063` | [nor a `LIMIT_SET`,] → [nor a `LIMIT_SET` nor, where `R` is 13 or higher, an `AUTH_RECORD`,] |
| `ENGINE-OPS-064` | [(`1 ..= A`),] → [(`1 ..= A`) and the record not, where `R` is 13 or higher, an `AUTH_RECORD` addressed to an APPROVAL slot,] |
| `ENGINE-TICK-033` (text) | [is 4 or higher,] → [is 4 to 12,] |
| `ENGINE-TICK-014` (text) | [check of `NC-GYM-CARD-ENGINE-SETTLE-076`.] → [check of `NC-GYM-CARD-ENGINE-SETTLE-076` and on the one of `NC-GYM-CARD-ENGINE-SETTLE-194`.] |
| `ENGINE-TICK-015` (text) | [checks of `NC-GYM-CARD-ENGINE-SETTLE-076`.] → [checks of `NC-GYM-CARD-ENGINE-SETTLE-076` and on those of `NC-GYM-CARD-ENGINE-SETTLE-194` and `NC-GYM-CARD-ENGINE-SETTLE-197`.] |
| `ENGINE-SETTLE-070` (text) | [When] → [Where `R` is 12 or lower, when] |
| `ENGINE-SETTLE-076` (text) | [In] → [Where `R` is 12 or lower, in] |
| `ENGINE-SETTLE-087` (text) | [is 4 or higher,] → [is 4 to 12,] |
| `ENGINE-SETTLE-091` | [`NC-GYM-CARD-ENGINE-SETTLE-075` and `NC-GYM-CARD-ENGINE-SETTLE-076`.] → [`NC-GYM-CARD-ENGINE-SETTLE-075` and `NC-GYM-CARD-ENGINE-SETTLE-076` and, where `R` is 13 or higher, `NC-GYM-CARD-ENGINE-SETTLE-194`.] |
| `ENGINE-TICK-061` (text) | [is 7 or higher,] → [is 7 to 12,] |
| `ENGINE-SETTLE-112` (text) | [is 7 or higher,] → [is 7 to 12,] |
| `ENGINE-SETTLE-114` (text) | [is 7 or higher,] → [is 7 to 12,] |
| `ENGINE-SETTLE-115` (text) | [is 7 or higher,] → [is 7 to 12,] |
| `ENGINE-TICK-221` | [names, `../rules/tokens-design.md` §4.3] → [names, `../rules/tokens-design.md` §4.3, `../rules/approval-kinds-design.md` §7]; [§10 prescribe, the last] → [§10 prescribe, each]; [going before the others,] → [going before those named ahead of it,] |
| `ENGINE-TICK-223` | [AUTH slots,] → [AUTH slots, what `NC-GYM-CARD-ENGINE-TICK-142` names of APPROVAL slots,] |
| `PROOF-1194` | [is 4 or higher,] → [is 4 to 12,] |
| `PROOF-1197` | [manifest's `hold_days`,] → [manifest's `hold_days`, at rules version 13 V26 and V27 in the form of NC-GYM-CARD-PROOF-1916,] |
| `PROOF-1455` (text) | [is 7 or higher,] → [is 7 to 12,] |
| `PROOF-1471` (text) | [`../rules/approval-parts-design.md` §8,] → [`../rules/approval-parts-design.md` §8, at rules version 13 VP2 in the form of NC-GYM-CARD-PROOF-1916,] |
| `PROOF-1475` | [is 7 or higher,] → [is 7 to 12,] |
| `PROOF-2233` | [§17.1, §18.1, §19.1] → [§17.1, §18.1, §19.1, §20.1]; [§19.1 and §20.1] → [§20.1 and §21.1] |
| `PROOF-2393` | [§18.1, §19.1, §20.1] → [§18.1, §19.1, §20.1, §21.1] |
| `RULES-LIFE-029` (text) | [is 4 or higher,] → [is 4 to 12,] |
| `RULES-LIFE-032` (text) | [is 4 or higher,] → [is 4 to 12,] |
| `RULES-LIFE-033` (text) | [is 4 or higher,] → [is 4 to 12,] |
| `RULES-LIFE-057` (text) | [is 7 or higher,] → [is 7 to 12,] |
| `RULES-LIFE-073` (text) | [is 7 or higher,] → [is 7 to 12,] |
| `RULES-LIFE-082` (text) | [is 7 or higher,] → [is 7 to 12,] |
| `RULES-LIFE-087` (text) | [is 7 or higher,] → [is 7 to 12,] |
| `RULES-LIFE-089` (text) | [of any slot,] → [of any slot other than, where `R` is 13 or higher, bit 3 (`UNMATCHED`) of `APPROVAL.flags` (`u8` at byte 50) as `LIFE-182` says,] |
| `RULES-LIFE-091` (text) | [is 7 or higher,] → [is 7 to 12,] |
| `RULES-LIFE-092` (text) | [is 7 or higher,] → [is 7 to 12,] |
| `RULES-LIFE-119` | [it by `LIFE-085`] → [it by the release rule (`LIFE-085`]; [`LIFE-085` to `LIFE-088`.] → [(`LIFE-085` to `LIFE-088`, with `LIFE-181` in place of `LIFE-087` where `R` is 13 or higher).] |
| `RULES-LIFE-094` (text) | [is 7 or higher,] → [is 7 to 12,] |
| `RULES-LIFE-095` | [is 7 or higher,] → [is 7 to 12,] |
| `RULES-LIFE-102` (text) | [is 7 or higher,] → [is 7 to 12,] |
| `RULES-LIFE-103` (text) | [is 7 or higher,] → [is 7 to 12,] |
| `RULES-LIFE-109` (text) | [is 7 or higher,] → [is 7 to 12,] |
| `RULES-DISP-042` | [of its approvals,] → [of its approvals (where `R` is 13 or higher the rules of `LIFE-163` for all of them),] |
| `RULES-ENTRY-029` | [account `a`,] → [account `a`, or lets it join a bearer or bear a join (`LIFE-166`),]; [byte 4) when] → [byte 4) as]; [confirm rule of this step] → [confirm rule found it when that rule]; [to 1 (`OPEN`),] → [to 1 (`OPEN`) in this step,] |
| `RULES-ENTRY-030` | [(`OPEN`) and] → [(`OPEN`) and in the same step]; [to it in the same step,] → [to it and it neither joins a bearer nor bears a join,] |
| `RULES-ENTRY-040` | [an AUTH slot.] → [an AUTH slot and 44 to 45 of an APPROVAL slot (`LIFE-159`).] |
| `RULES-FRONT-005` | [is 10 or higher,] → [is 10 to 12,] |
| `RULES-FRONT-010` | [is 10 or higher,] → [is 10 to 12,] |
| `RULES-FRONT-039` | [36 to 47,] → [36 to 47 (where `R` is 13 or higher 36 to 43, with 44 to 47 the two fields of `LIFE-148`),] |
| `RULES-LIMIT-014` | [an AUTH slot.] → [an AUTH slot and, where `R` is 13 or higher, bytes 44 to 45 of an APPROVAL slot (`LIFE-159`).] |
| `RULES-LIMIT-030` (text) | [of amount] → [of amount `x`,]; [amount `x`] → [`x`, `x` at least 1,] |
| `RULES-LIMIT-042` | [of AUTH slots,] → [of AUTH slots and, where `R` is 13 or higher, those that `LIFE-190` names,] |
| `RULES-REFUND-022` | [or higher (`FRONT-039`).] → [or higher (`FRONT-039`) and bytes 44 to 47 where it is 13 or higher (`LIFE-148`).] |
| `RULES-REFUND-023` | [is 9 or higher,] → [is 9 to 12,] |
| `RULES-REFUND-055` | [or higher (`DISP-156`).] → [or higher (`DISP-156`) and of an APPROVAL slot what `LIFE-190` names excepted where it is 13 or higher.] |
| `RULES-WIRE-073` | [than 99,999,999,] → [than 99,999,999, except the amount 0 of an extending request (`LIFE-145`) or of an `ADVICE` (`LIFE-217`) where the run parameter `R` is 13 or higher,] |
| `RULES-WIRE-083` | [primary_value <= 99,999,999`,] → [primary_value <= 99,999,999` or, where the run parameter `R` is 13 or higher, for codes 2 and 3 with a `kind` (`u8` at record byte 97) of 2 the `primary_value` 0,]; [must be zero] → [must be zero, for codes 2 and 3 where `R` is 13 or higher a `kind` and a `first` that `LIFE-140` to `LIFE-142` do not name,] |
| `RULES-AUTH-029` (text) | [declines every amount.] → [declines every amount above 0.] |
| `RULES-AUTH-033` (text) | [other bits unchanged.] → [other bits unchanged but, where the run parameter `R` is 13 or higher, bits 6 and 7 (`LIFE-156`, `LIFE-157`).] |
| `RULES-AUTH-039` (text) | [the slot unchanged,] → [the slot unchanged but, where the run parameter `R` is 13 or higher, `APPROVAL.first_number` (`LIFE-159`),] |
| `RULES-SETTLE-039` (text) | [When] → [Where the run parameter `R` is 12 or lower, when] |
| `RULES-SETTLE-056` (text) | [When] → [Where the run parameter `R` is 12 or lower, when] |
| `RULES-STANDIN-096` | [`R = 12`] → [`R = 13`]; [range that `TOKEN-001`] → [range that `LIFE-137`] |
| `RULES-STANDIN-116` | [2 for `AFTER_END`] → [2 for `AFTER_END`, bit 3 for `UNMATCHED`]; [keep bits 3,] → [keep bits] |
| `RULES-STANDIN-138` | [those that `TOKEN-062`] → [those that `LIFE-162`] |
| `RULES-STANDIN-158` | [all of: the three] → [all of: `standin_count` and `standin_block`]; [together or none of them is;] → [together or neither is, and `standin_sum` is 0 when they are;]; [× STANDIN_MAX_AMOUNT`; `standin_count <= standin_sum`;] → [× STANDIN_MAX_AMOUNT`;] |
| `RULES-STANDIN-169` | [APPROVAL slot] → [APPROVAL slot that is the only one]; [slot of] → [one of its purchase, in] |
| `RULES-STANDIN-170` | [evaluate what `TOKEN-077`] → [evaluate what `LIFE-210`]; [`R = 12`,] → [`R = 13`,]; [skipped what `TOKEN-077`] → [skipped what `LIFE-210`] |
| `RULES-STANDIN-066` | [(`DECLINED`), 4 (`EXPIRED`) or,] → [(`DECLINED`), 4 (`EXPIRED`),]; [7 or] → [7 or higher 5 (`REVERSED`) or, where it is 13 or]; [or higher, 5 (`REVERSED`),] → [or higher, 6 (`SERVED`),] |
| `RULES-STANDIN-067` | [(`LIFE-009` to `LIFE-020`)] → [(`LIFE-009` to `LIFE-020`, where `R` is 13 or higher that of `LIFE-163`)] |
| `RULES-STANDIN-074` | [the other] → [the other is, or, where `R` is 13 or higher, `standin_sum` 0 when `standin_count`] |
| `RULES-STANDIN-076` | [at byte 4)] → [at byte 4), where `R` is 13 or higher a `primary_value` (`i64` at record byte 24) of their first accepted `AUTH_RECORD` record,] |
| `RULES-TOKEN-059` | [of AUTH slots,] → [of AUTH slots and, where `R` is 13 or higher, those that `LIFE-190` names,] |
| `RULES-TOKEN-063` | [an AUTH slot.] → [an AUTH slot and, where `R` is 13 or higher, 44 to 45 of an APPROVAL slot (`LIFE-159`).] |
| `RULES-TOKEN-073` | [`R` is] → [`R` is 13 or higher, bytes 44 to 47 of every APPROVAL slot and, where it is] |
| `WORLD-005` | [§19.1, §20.1,] → [§19.1, §20.1, §21.1,] |
| `WORLD-010` | [date range] → [date range (where the rules version is 13 or higher, of the requests that `WORLD-1048` counts)] |
| `WORLD-011` | [date range] → [date range (where the rules version is 13 or higher, of the requests that `WORLD-1048` counts)] |
| `WORLD-202` | [another `approvals_per_account`), or] → [another `approvals_per_account`),]; [or only `settlement_period_s`,] → [`approvals_per_account`), only]; [`issuers` changes,] → [`issuers` changes, or only `settlement_period_s` changes and the rules version is none of 13, 17, 20 and 21,] |
| `WORLD-245` | [accepted parameter sets,] → [accepted parameter sets of rules versions other than 13, 17, 20 and 21,] |
| `WORLD-419` | [parameter sets] → [parameter sets have another rules version than 13, 17, 20 and 21 and] |
| `WORLD-475` | [parameter sets] → [parameter sets have another rules version than 13, 17, 20 and 21 and] |
| `WORLD-216` | [§19.1, §20.1,] → [§19.1, §20.1, §21.1,] |
| `WORLD-109` | [11, 12,] → [11, 12, 13,]; [11, 12,] → [11, 12, 13,]; [11, 12,] → [11, 12, 13,]; [11, 12,] → [11, 12, 13,]; [11, 12,] → [11, 12, 13,]; [11, 12,] → [11, 12, 13,]; [11, 12,] → [11, 12, 13,]; [is 12,] → [is 12, 13, 17, 20 or 21, W32 where it is 13,] |
| `WORLD-124` (text) | [the rules leaf),] → [the rules leaf) and is not the 0 that `WORLD-1073` names,] |
| `WORLD-164` | [13 at version 12,] → [13 at versions 12 and 13,] |
| `WORLD-390` (text) | [When] → [Where the base stream has rules version 4, 5 or 7, when] |
| `WORLD-614` | [parameter sets] → [parameter sets have another rules version than 13, 17, 20 and 21 and] |
| `WORLD-666` (text) | [When] → [Where the base stream has rules version 7, when] |
| `WORLD-705` | [parameter sets] → [parameter sets have another rules version than 13, 17, 20 and 21 and] |
| `WORLD-721` | [11, 12,] → [11, 12, 13,]; [line `reversal_permille`,] → [line `reversal_permille`, at 13, 17, 20 and 21 behind the lines of `NC-GYM-CARD-WORLD-1065` there,] |
| `WORLD-778` | [parameter sets] → [parameter sets have another rules version than 13, 17, 20 and 21 and] |
| `WORLD-797` | [11, 12,] → [11, 12, 13,]; [line `approvals_split`,] → [line `approvals_split`, at 13, 17, 20 and 21 behind the lines of `NC-GYM-CARD-WORLD-1066` there,] |
| `WORLD-1021` | [at rules version] → [at rules versions]; [version 12] → [versions 12 and 13] |
| `WORLD-1422` | [§17.1, §18.1, §19.1] → [§17.1, §18.1, §19.1, §20.1]; [§19.1 and §20.1,] → [§20.1 and §21.1,] |
| `WORLD-1424` | [9, 10, 11] → [9, 10, 11, 12]; [11 or 12] → [12 or 13]; [§17.1, §18.1, §19.1] → [§17.1, §18.1, §19.1, §20.1]; [§19.1 and §20.1] → [§20.1 and §21.1] |
| `WORLD-1427` | [that its `V12`] → [that its `V13`]; [`V12` for 12] → [`V13` for 13] |
| `WORLD-1431` | [rules version 12] → [rules version 13]; [account, time, merchant,] → [account, time, merchant and]; [merchant, amount and request number] → [and amount]; [every purchase attempt.] → [every purchase attempt and, where `estimate_permille` is 0, its request number.] |
| `WORLD-1671` | [§18.1, §19.1, §20.1] → [§18.1, §19.1, §20.1, §21.1] |
| `WORLD-1673` | [10, 11, 12] → [10, 11, 12, 13]; [§18.1, §19.1, §20.1] → [§18.1, §19.1, §20.1, §21.1] |
| `WORLD-1677` | [`world-design.md` §25.1,] → [`world-design.md` §25.1, the default kind settings of §21.1 there but for `estimate_permille = 0`,] |
| `WORLD-1771` | [§19.1, §20.1,] → [§19.1, §20.1, §21.1,] |
| `WORLD-1778` | [`world-design.md` §25.1,] → [`world-design.md` §25.1, the default kind settings of §21.1 there but for `estimate_permille = 0`,] |
| `WORLD-1785` | [other request] → [other request but those of attempts and those]; [request that does not come from an attempt.] → [those that extend one.] |

### 13 added to a list or a range alone (236)

`ENGINE-RUN-144`, `ENGINE-RUN-145`, `ENGINE-RUN-146`, `ENGINE-RUN-148`, `ENGINE-RUN-036`, `ENGINE-RUN-271`, `ENGINE-RUN-272`, `ENGINE-RUN-274`, `ENGINE-RUN-277`, `ENGINE-OPS-214`, `ENGINE-TICK-131`, `ENGINE-OPS-352`, `ENGINE-OPS-360`, `ENGINE-TICK-224`, `ENGINE-SETTLE-266`, `ENGINE-RUN-447`, `ENGINE-RUN-448`, `ENGINE-RUN-449`, `ENGINE-RUN-492`, `PROOF-575`, `PROOF-577`, `PROOF-646`, `PROOF-666`, `PROOF-597`, `PROOF-1452`, `PROOF-1484`, `PROOF-1532`, `PROOF-1602`, `PROOF-1605`, `PROOF-1762`, `PROOF-1812`, `PROOF-2216`, `PROOF-2228`, `RULES-LIFE-008`, `RULES-LIFE-101`, `RULES-LIFE-105`, `RULES-LIFE-112`, `RULES-LIFE-113`, `RULES-WIRE-124`, `RULES-WIRE-013`, `RULES-STANDIN-100`, `RULES-STANDIN-151`, `RULES-STANDIN-157`, `RULES-STANDIN-166`, `RULES-STANDIN-179`, `RULES-TOKEN-062`, `RULES-TOKEN-077`, `WORLD-243`, `WORLD-244`, `WORLD-303`, `WORLD-304`, `WORLD-305`, `WORLD-344`, `WORLD-345`, `WORLD-346`, `WORLD-374`, `WORLD-375`, `WORLD-376`, `WORLD-377`, `WORLD-409`, `WORLD-410`, `WORLD-411`, `WORLD-412`, `WORLD-469`, `WORLD-470`, `WORLD-471`, `WORLD-085`, `WORLD-088`, `WORLD-091`, `WORLD-273`, `WORLD-276`, `WORLD-278`, `WORLD-279`, `WORLD-358`, `WORLD-359`, `WORLD-360`, `WORLD-361`, `WORLD-381`, `WORLD-382`, `WORLD-383`, `WORLD-384`, `WORLD-385`, `WORLD-423`, `WORLD-424`, `WORLD-425`, `WORLD-426`, `WORLD-427`, `WORLD-429`, `WORLD-497`, `WORLD-498`, `WORLD-499`, `WORLD-500`, `WORLD-501`, `WORLD-503`, `WORLD-505`, `WORLD-280`, `WORLD-313`, `WORLD-325`, `WORLD-113`, `WORLD-121`, `WORLD-127`, `WORLD-128`, `WORLD-223`, `WORLD-225`, `WORLD-281`, `WORLD-282`, `WORLD-283`, `WORLD-284`, `WORLD-285`, `WORLD-286`, `WORLD-388`, `WORLD-389`, `WORLD-437`, `WORLD-438`, `WORLD-439`, `WORLD-512`, `WORLD-513`, `WORLD-514`, `WORLD-515`, `WORLD-312`, `WORLD-132`, `WORLD-150`, `WORLD-287`, `WORLD-289`, `WORLD-445`, `WORLD-364`, `WORLD-394`, `WORLD-447`, `WORLD-518`, `WORLD-519`, `WORLD-538`, `WORLD-191`, `WORLD-194`, `WORLD-595`, `WORLD-596`, `WORLD-597`, `WORLD-598`, `WORLD-629`, `WORLD-630`, `WORLD-632`, `WORLD-633`, `WORLD-634`, `WORLD-636`, `WORLD-643`, `WORLD-644`, `WORLD-645`, `WORLD-646`, `WORLD-647`, `WORLD-650`, `WORLD-652`, `WORLD-653`, `WORLD-695`, `WORLD-696`, `WORLD-697`, `WORLD-698`, `WORLD-722`, `WORLD-723`, `WORLD-724`, `WORLD-726`, `WORLD-728`, `WORLD-729`, `WORLD-733`, `WORLD-766`, `WORLD-767`, `WORLD-768`, `WORLD-837`, `WORLD-796`, `WORLD-799`, `WORLD-800`, `WORLD-801`, `WORLD-802`, `WORLD-803`, `WORLD-809`, `WORLD-810`, `WORLD-811`, `WORLD-814`, `WORLD-817`, `WORLD-854`, `WORLD-855`, `WORLD-856`, `WORLD-857`, `WORLD-884`, `WORLD-885`, `WORLD-886`, `WORLD-887`, `WORLD-888`, `WORLD-890`, `WORLD-892`, `WORLD-893`, `WORLD-894`, `WORLD-895`, `WORLD-898`, `WORLD-942`, `WORLD-945`, `WORLD-947`, `WORLD-948`, `WORLD-949`, `WORLD-950`, `WORLD-951`, `WORLD-955`, `WORLD-956`, `WORLD-957`, `WORLD-958`, `WORLD-959`, `WORLD-960`, `WORLD-961`, `WORLD-969`, `WORLD-971`, `WORLD-972`, `WORLD-973`, `WORLD-975`, `WORLD-984`, `WORLD-985`, `WORLD-986`, `WORLD-996`, `WORLD-998`, `WORLD-999`, `WORLD-1000`, `WORLD-1020`, `WORLD-1017`, `WORLD-1018`, `WORLD-1019`, `WORLD-1024`, `WORLD-1002`, `WORLD-1022`, `WORLD-1421`, `WORLD-1432`, `WORLD-1452`, `WORLD-1458`, `WORLD-1459`, `WORLD-1460`, `WORLD-1461`, `WORLD-1467`, `WORLD-1472`, `WORLD-1773`, `WORLD-1805`

## Annex 2: sentences of the design documents, decisions and examples that are in neither parent (156)

Compared with the nearest paragraph of a parent. Pure additions of a number to a list are left out.

| File | Old → new |
|---|---|
| `card-year-design.md` | [version 7] → [version 7 and stand on version 6]; [of its own, which] → [of its own and rules version 9 (`rules/refunds-design.md`, `decisions/refunds.md`). It] |
| `card-year-design.md` | [Region; rules 2.7 to 2.11.2, 2.13] → [Region; rules 2.5]; [and 5,] → [and 5, with the kinds of authorization (`rules/approval-kinds-design.md` §14),] |
| `card-year-design.md` | [text for section] → [text for sections 5.4.6 and]; [5.4.14 \|] → [5.4.14 \| what ties a further request to its first one;] |
| `card-year-design.md` | [(`rules/disputes-design.md` §15).] → [(`rules/disputes-design.md` §15). Of Supplement I the comments 55(b)(3)-4.iii and 56(b)(2)-1.ii are for the estimates of area 5 (`rules/approval-kinds-design.md` §14).] |
| `card-year-design.md` | [Six] → [Seven] |
| `card-year-design.md` | [rules version 21] → [rules version 13]; [on a list of card numbers stands beside] → [on a purchase can have several approval slots, one for each request, and no slot is]; [beside the slot table, in memory and in a file `numbers.bin`] → [is the purchase. What is held for it is moved between them at settlement]; [the entity: until then everything] → [the entity: here the entity is spread over slots that only a number in each ties together, and what one of them says is true only beside the others \| No operator reaches from one slot into another. Settlement alone does, in one step and in ascending number, so]; [that a run knows is in] → [that a barrier never shows half a join. Two invariants add up]; [in the slots, and one image is all that] → [up the slots of]; [that a restart needs beside the input. And *Bounded memory*: the file grows during the run \| The list cannot be a slot, since t |
| `decisions/authorization-kinds.md` | [W38), and no] → [W38), and the]; [no invariant could compare] → [the invariant that sets]; [the requests with] → [the requests equal to]; [was approved] → [was approved (VK10) could only give bounds for it] |
| `engine/engine-design.md` | [through an `AUTH_RECORD`] → [through an `AUTH_RECORD`, a `CLEARING`, at `R >= 6` an `ADVICE`]; [`AUTH_RECORD` or `CLEARING`, in version 7 also] → [`ADVICE` or at `R >= 7`]; [also a `REVERSAL`,] → [7` a `REVERSAL`] |
| `engine/engine-design.md` | [their own.] → [their own. **Version 13** has two, `estimate_days` and `estimate_life_days`, which travel as `hold_days` does.] |
| `engine/engine-design.md` | [2 to 12,] → [2 to 13,]; [5 to 12,] → [5 to 13,]; [6 to 12,] → [6 to 13,]; [in §16.6,] → [in §16.6, version 13 adds none,] |
| `engine/engine-design.md` | [11 (§15)] → [11 (§15) and 13 (§17)] |
| `engine/engine-design.md` | [bytes stay. The program knows no version 6 and none from 8 to 12, and `run_constants` refuses each of them (`NC-GYM-CARD-ENGINE-RUN-361`).] → [bytes stay.] |
| `engine/engine-design.md` | [of version 7 (`NC-GYM-CARD-ENGINE-OPS-245`).] → [of version 12 (`NC-GYM-CARD-ENGINE-OPS-245`), but for an `ADVICE` of amount 0, which `card.edge` lets pass (`NC-GYM-CARD-ENGINE-OPS-247`).] |
| `engine/engine-design.md` | [`N` holds (`NC-GYM-CARD-ENGINE-RUN-364`).] → [`N` holds (`NC-GYM-CARD-ENGINE-RUN-364`), and so does everything else that `RunConstants::new` asks at version 12 (`NC-GYM-CARD-ENGINE-RUN-371`).] |
| `proof/proof-design.md` | [(§3). `--rules-version 1\|2\|3\|4\|5\|6\|7\|8\|9\|10\|11\|12\|17\|20\|21`] → [(§3). `--rules-version 1\|2\|3\|4\|5\|6\|7\|8\|9\|10\|11\|12\|13\|17\|20\|21`]; [credentials (§22.1),] → [credentials (§22.1), only version 13 and higher the eight of estimates and extending requests (§23.1),]; [of `--rules-version] → [of `--rules-version 13` with those of estimates and extending requests (§23.1), of `--rules-version]; [11, 12,] → [11, 12, 13,] |
| `proof/proof-design.md` | [11, 12,] → [11, 12, 13,]; [those of] → [those of estimates and extending requests, which it knows from version 13 on, those of] |
| `proof/proof-design.md` | [from version] → [from version 13 on VK1 to VK10 (§23.4), from version]; [`../rules/tokens-design.md` §8,] → [`../rules/tokens-design.md` §8, `../rules/approval-kinds-design.md` §10,] |
| `proof/proof-design.md` | [4 (§20.7), and] → [4 (§20.7), `disputes` at rules version 11: another 4 (§21.7),]; [another 4 (§22.6).] → [another 4 (§22.6), `stays` at rules version 13: another 4 (§23.7), `limited` at rules version 20: another 4 (§30.6), and `resolved` at rules version 21: another 4 (§31.8). That makes 72.] |
| `proof/proof-design.md` | [of a version-10] → [of a version-12]; [of version 11] → [of version 13]; [well, with what] → [well, with the exceptions that]; [this section adds.] → [this section names.]; [adds. A *version-11] → [names. A *version-13]; [rules version 11 (`../rules/disputes-design.md`).] → [rules version 13 (`../rules/approval-kinds-design.md`).] |
| `proof/proof-design.md` | [at every other] → [at every lower] |
| `proof/proof-design.md` | [13 (`mutation_kinds(13)`)] → [13 (`mutation_kinds(13)`) that has a target in it] |
| `proof/proof-design.md` | [suite has **81] → [suite has **84]; [rules version 7 and] → [rules version 7,]; [version 5,] → [version 5, J2 and J3 at version 20,] |
| `proof/proof-design.md` | [**Versions 7] → [**Versions 12]; [records of `parts`] → [records of `credentialed`]; [and of `hostile-parts`] → [and of `hostile-credentialed`] |
| `proof/proof-design.md` | [V29, V30,] → [V29, V30, VS2, VS4,] |
| `proof/proof-design.md` | [65 to 124] → [65 to 135]; [refund, a forgery] → [refund, a forgery, a number]; [forgery or a number,] → [number or an estimate,] |
| `proof/proof-design.md` | [**Versions 12] → [**Versions 13]; [at version 12,] → [at version 13,]; [parts, refunds, forgeries] → [parts, refunds, forgeries, numbers]; [forgeries and numbers] → [numbers and estimates] |
| `rules/approval-kinds-design.md` | [request limit),] → [request limit), `stand-in-design.md` (rules version 6, the network answers for a late issuer),]; [clearing in parts)] → [clearing in parts), `refunds-design.md` (rules version 9), `front-of-path-design.md` (rules version 10, how a card was presented), `tokens-design.md` (rules version 12, numbers)] |
| `rules/approval-kinds-design.md` | [# rules — Estimates and Extending Requests] → [Extended by: `stand-in-complete-design.md`]; [(rules version 13)] → [(rules version 17), `entry-limits-design.md` (rules version 20), `card-numbers-design.md` (rules version 21)] |
| `rules/approval-kinds-design.md` | [other versions. The versions 6 and 8 to 12 are held for other areas (`rules-design.md` §12), and a run with one of these numbers is refused.] → [other versions.] |
| `rules/approval-kinds-design.md` | [`R = 7`] → [`R = 12`]; [three new places,] → [three new places and no advice the amount 0,] |
| `rules/approval-kinds-design.md` | [16 \| 17] → [16 \| 16]; [— \| zero] → [— \| `answer_ms` and the presentation, as in version 10 (`front-of-path-design.md` §2)] |
| `rules/approval-kinds-design.md` | [\| 16] → [\| 32]; [16 \| 17 ×] → [32 \|] |
| `rules/approval-kinds-design.md` | [least 1.] → [least 1. An `ADVICE` may carry 0 as well, since the network can approve an extending request for 0. The advice says nothing of a kind, so the check does not ask what it is about.] |
| `rules/approval-kinds-design.md` | [VL1 to VL5 and] → [VL1 to VL5, VS1 to VS6,]; [to VP8] → [to VP8 and those of versions 8 to 12]; [version 13, eight] → [version 13, ten] |
| `rules/approval-kinds-design.md` | [or `SERVED`, `response = APPROVED`,] → [or `SERVED`, an approved `response`,] |
| `rules/approval-kinds-design.md` | [\| HR-K5] → [\| VS2]; [HR-K5 \| Further] → [VS2 \| `standin_sum` is 0 when `standin_count` is. The other way round holds no longer: an extending]; [request for a final one \|] → [request for 0 counts and]; [\| adds its amount and renews] → [and adds] |
| `rules/approval-kinds-design.md` | [] → [\| VS4]; [\| What] → [\| What the network approved on]; [What a hotel holds and what it charges] → [on a day is taken from the record legs. `request_amount`]; [charges can differ, and the charge is the transaction, on the day it is made] → [`request_amount` can show more, because others joined, or less]; [made \| comment 55(b)(3)-4.iii, Supplement I to 12 CFR Part 1026: held $1,000, charged $1,100 \| opened and verified \|] → [less \|] |
| `rules/approval-kinds-design.md` | [`REVERSED` implies `response = APPROVED`,] → [`REVERSED` implies an approved `response`,] |
| `rules/approval-kinds-design.md` | [**What was first asked] → [An approved `response`]; [asked is not] → [`response` is `APPROVED`, `STANDIN_APPROVED` with an advice, or from version 17]; [not on the slot** of an estimate that was extended, declined or has ended. The records have it, and egress has it for every approved request.] → [17 on `STANDIN_CONFIRMED`.] |
| `rules/approval-kinds-design.md` | [`SERVED` implies `response = APPROVED`,] → [`SERVED` implies an approved `response`,] |
| `rules/approval-kinds-design.md` | [purchase is open,] → [purchase is open and the first approval is confirmed,] |
| `rules/approval-kinds-design.md` | [confirms it. **Two needs:**] → [confirms it. So]; [the amount 0,] → [the amount 0 (§4),]; [0, and "the] → [(§4), and the]; [network's sum is] → [network's sum can be]; [is 0 exactly when] → [be 0 while]; [count is 0" then holds in one direction only] → [count is not (§10, VS2). A claim that is posted under a first number whose advice has not come closes the purchase, and nothing is held for it] |
| `rules/approval-kinds-design.md` | [\| 4] → [\| Stand-in over days, late answers]; [4 \| u32] → [answers \| A block that ends compares the network's sum with the `request_amount` of the approvals of the block, and a join or the settling between numbers has changed these (§17)]; [u32 \| `request_amount` \| I, S \| what is approved for this number now. A join raises it, §7.4 moves it between the numbers of a purchase, and §7.5 lowers it at the end of an estimate \|] → [(§17) \|] |
| `rules/approval-kinds-design.md` | [numbers \| **Need:** a number] → [numbers \| A virtual card]; [single use must not block the extension of a hotel stay. An] → [single use ends at its first approval, and an]; [extending request for 0 spends nothing and has to pass; one] → [extending request under it is refused]; [one with] → [refused with 9 like any other request. With]; [an amount] → [an amount it]; [a false one] → [a false one. One for 0 spends nothing; whether it should pass is open (§17). A stay needs a token or the card itself] |
| `rules/approval-kinds-design.md` | [] → [\| Limits by entry method \|]; [extending request] → [extending request takes its points like any other, one]; [request for more than] → [one for]; [than 0 that cannot] → [for 0 the same number. The *use* of a marked approval is its hold and what is posted. A]; [cannot join stands by itself, with] → [A join moves]; [a hold for its own amount] → [a hold from one approval to another,]; [amount and a term] → [another, and `card_left` follows the use]; [term of an estimate. It is tried again in every later step,] → [use of each marked one,]; [step, so one that came before the record of its first approval joins in the step that confirms that one, and the term counts from the later of the] → [one, so between]; [the two (example W5). It can also be the bearer: a merchant that asked anew after the end of its first approval extends that new approval, whichever number of the purchase] → [bet |
| `rules/approval-kinds-design.md` | [run \| Possible from version 7,] → [run \| Possible,] |
| `rules/approval-kinds-design.md` | [The `request_amount`] → [**The evidence value does not cover the mark.** Its message is that]; [`request_amount` of] → [that of `front-of-path-design.md` §4 and has neither `kind` nor `first`. Whoever can change a request on its way can therefore turn]; [an estimate that ends becomes what was claimed and reversed under it: the rest "deemed to be zero" of rule 2.8. The same is done to] → [an estimate into]; [a final request that ends while another request of its purchase is open,] → [a final request,]; [open, and it counts as an estimate from then on (example E12).] → [request, and the proof stays good (§17).] |
| `rules/approval-kinds-design.md` | [VK10 could not] → [VK10 could]; [be required] → [be required only as bounds] |
| `rules/approval-kinds-design.md` | [139 to 145, 146 and 147; 214] → [139 to 147, 217]; [214 for unknown kinds] → [217 for an advice] |
| `rules/approval-kinds-design.md` | [\| Tokens and] → [5. Whether an extending request for 0 should pass on a]; [virtual card numbers \| **Need:** a number] → [virtual card]; [single use must not block the extension of a hotel stay. An extending request for 0 spends nothing and has to pass; one] → [single use that is used up. It is refused]; [one with an amount would let a stolen number be used twice, since at intake a true extension cannot be told from a false one \|] → [refused with 9.] |
| `rules/approval-kinds-design.md` | [\| VK4 \| one table \| every barrier \| A `first_day` other than 0 implies bit 6,] → [6. Whether the comparison at the end of a block of stand-in should take the amounts of the records and not `request_amount`. It takes `request_amount`, so a join of]; [6, an approved request, a day not after `settled_s`, and another] → [of an]; [of the purchase] → [of the block with one outside it, or one]; [that is `SERVED` with bit 7 \|] → [that is not compared, shows as a break (`WORLD.standin_breaks`).] |
| `rules/approval-kinds-design.md` | [2.] → [7.]; [2. Whether] → [7. Whether a late answer (version 17) to]; [Whether an account over its credit limit] → [to an extending request for 0]; [should be able to extend a hold] → [should be accepted. It is dead-lettered]; [hold for 0.] → [dead-lettered for its amount.] |
| `rules/approval-kinds-design.md` | [3.] → [8.]; [3. Whether an extension] → [8. Whether the evidence value]; [extension should be compared with the merchant of the request it names.] → [value should cover `kind` and `first`.] |
| `rules/approval-kinds-examples.md` | [\| R1] → [\| J1]; [R1 to R6] → [J1 to J3]; [R6 \| reversals] → [J3 \| extensions beside stand-in]; [reversals and parts together with extensions] → [stand-in and beside a virtual card] |
| `rules/approval-kinds-examples.md` | [Every request goes to issuer 1. The two legs] → [Every request]; [of a request] → [of a run with `R` 10 or higher reads the chip, with `entry_mode` 1, `evidence` 1 and the correct `evidence_value`, has the `answer_ms` 0 and carries no number, unless J1 to J3 say otherwise. Every account has the `rate` 0, `F` and `D` are 4 in the versions that]; [request have the same time, amount] → [that have them,]; [amount and mark, and a leg without a mark is] → [them, and no record of versions 8 to 12 comes. The fields]; [is that of a final request.] → [fields that those versions add are not stated.] |
| `rules/approval-kinds-examples.md` | [## W17:] → [## J1: the network answers]; [for 0 after the end] → [for 0] |
| `rules/approval-kinds-examples.md` | [= 13`, `DAYS] → [= 13`, `STANDIN_TIMER_MS]; [`DAYS = 121`.] → [`STANDIN_TIMER_MS = 2,000`.] |
| `rules/approval-kinds-examples.md` | [extending number 0] → [extending number 0, `answer_ms` 9,000] |
| `rules/approval-kinds-examples.md` | [20 Jan 09:50] → [20 Jan 12:10]; [09:50 \| `AUTH_RECORD`:] → [12:10 \| `ADVICE`:]; [slot 10, 10,000, extending number] → [slot 10,] |
| `rules/approval-kinds-examples.md` | [TICK \| Slot] → [TICK \| State]; [Slot \| `legs` \| `request_amount` \| `clearing_amount` \| `reversed_amount` \| `first_number` \| `first_day` \| `state` \| `hold` \| `posted` \| `flags` \| `settled_s` \| `posted_balance` \| `confirmed_holds` \| `open_to_buy` \|] → [State \|] |
| `rules/approval-kinds-examples.md` | [10:00 \| 10 \|] → [10:00 \| AUTH 1: `standin_sum` 0, `standin_count` 1, `open_to_buy` 35,000; APPROVAL 9: `state` 1, `settled_s` 122,400; APPROVAL 10: `state` 0, `response` 6, `legs`]; [193 \| 10,000 \| 0 \| 0 \| 1 \| 0 \| 1 `OPEN` \| 10,000 \| 0 \| 0 \| 1,764,000 \| 30,000 \| 10,000 \| 10,000 \|] → [193 \|] |
| `rules/approval-kinds-examples.md` | [\| After the TICK] → [\| 20 Jan 13:00]; [TICK \| Slot] → [13:00 \| APPROVAL 9: `state` 1, `request_amount` 15,000, `first_day` 2, `settled_s` 1,774,800; APPROVAL 10: `state` 6, `legs` 197, `flags` 0, `settled_s` 1,774,800]; [Slot \| `legs` \| `request_amount` \| `clearing_amount` \| `reversed_amount` \| `first_number` \| `first_day` \| `state` \| `hold` \| `posted` \| `flags` \| `settled_s` \| `posted_balance` \| `confirmed_holds` \| `open_to_buy` \|] → [1,774,800 \|] |
| `rules/approval-kinds-examples.md` | [\| After the TICK] → [\| 22 Jan 13:00]; [TICK \| Slot] → [13:00 \| APPROVAL 9: `state` 2, `posted` 15,000, `flags` 0; LEDGER 3: `confirmed_holds` 0; AUTH 1: `open_to_buy` 35,000]; [Slot \| `legs` \| `request_amount` \| `clearing_amount` \| `reversed_amount` \| `first_number` \| `first_day` \| `state` \| `hold` \| `posted` \| `flags` \| `settled_s` \| `posted_balance` \| `confirmed_holds` \| `open_to_buy` \|] → [35,000 \|] |
| `rules/approval-kinds-examples.md` | [The step] → [The network counts the request and adds nothing. Its approval waits for the advice, as every approval]; [step of 1 Feb 00:00 would end] → [approval of]; [end the hold. It joins first,] → [of the network does,]; [the term] → [the term of the estimate]; [starts again at] → [starts again in the step that takes the advice,]; [at second `32] → [advice, second `20]; [× 86,400] → [× 86,400 + 13 × 3,600]; [86,400 = 2,764,800`. Thirty days are `30 × 86,400 = 2,592,000` seconds, so] → [3,600 = 1,774,800`. The advice has]; [so the new end is `2,764,800 + 2,592,000 = 5,356,800`, which is 2 Mar 00:00, day `5,356,800 = 62 × 86,400`. February has 29 days in 2028.] → [has the amount of the request, 0 (`LIFE-217`).] |
| `rules/approval-kinds-examples.md` | [## E10:] → [## J2:]; [E10: a final request] → [J2: a hold raised by a virtual card gives back what]; [request is raised] → [what is not used] |
| `rules/approval-kinds-examples.md` | [`R = 13`.] → [`R = 20`, the four ceilings and `ENTRY_POINTS` 0.] |
| `rules/approval-kinds-examples.md` | [\| 10 Feb 12:20] → [\| 31 Dec 23:10]; [12:20 \| `CLEARING`, `part`] → [23:10 \| `CREDENTIAL`: slot]; [`part` 1, `more` 0: slot 9, 18,000] → [slot 1, issue of the virtual card, kind 4, `last_month` 3, limit 50,000] |
| `rules/approval-kinds-examples.md` | [9, 10,000, estimate] → [9, 10,000, estimate, by the virtual card, typed] |
| `rules/approval-kinds-examples.md` | [slot 10, 0,] → [slot 10, 3,000,]; [extending number 0] → [extending number 0, by the virtual card, typed] |
| `rules/approval-kinds-examples.md` | [TICK \| Slot] → [TICK \| State]; [Slot \| `legs` \| `request_amount` \| `clearing_amount` \| `reversed_amount` \| `first_number` \| `first_day` \| `state` \| `hold` \| `posted` \| `flags` \| `settled_s` \| `posted_balance` \| `confirmed_holds` \| `open_to_buy` \|] → [State \|] |
| `rules/approval-kinds-examples.md` | [\| 3] → [\| 1]; [10:00 \| 9 \| 1 \| 40,000 \| 0 \| 0 \| 0 \| 0 \| 1 `OPEN` \| 40,000 \| 0 \| 0 \| 122,400 \| 0 \| 40,000 \|] → [10:00 \| AUTH 1: `card_left` 40,000; APPROVAL 9: `hold`] |
| `rules/approval-kinds-examples.md` | [10:00 \| 10 \| 1 \| 10,000 \|] → [10:00 \| AUTH 1: `card_left` 37,000; APPROVAL 9: `hold` 13,000; APPROVAL 10: `state` 6, `hold`]; [0 \| 0 \| 1 \| 0 \| 1 `OPEN` \| 10,000 \| 0 \| 0 \| 1,764,000 \| 0 \| 40,000 \| 10,000 \|] → [0 \|] |
| `rules/approval-kinds-examples.md` | [13:00 \| 11 \| 193 \| 1 \|] → [13:00 \| AUTH 1: `card_left` 41,000; APPROVAL 9: `state` 2, `posted` 9,000, `hold`]; [0 \| 0 \| 1 \| 0 \| 1 `OPEN` \| 1 \| 0 \| 0 \| 1,850,400 \| −50,000,000 \| 1 \| 149,999,998 \|] → [0 \|] |
| `rules/approval-kinds-examples.md` | [] → [Both requests take their amount from the card when they are approved.]; [The part was claimed in time, and] → [approved. The join moves 3,000 from]; [and the reversal] → [from the use]; [of the rest does not put it over: no flag.] → [of the one to that of the other, which changes nothing: `(3,000 − 0) + (10,000 − 13,000) = 0` (`ENTRY-029`).]; [flag. The full amount] → [(`ENTRY-029`). The claim uses 9,000]; [amount of 40,000 contains the 10,000 that are claimed and owes nothing to the 20,000 that were taken back,] → [9,000 of 13,000,]; [back, so `40,000 − 10,000 = 30,000` are held. The last claim moves 28,000 of them to slot 9, which then stands at `58,000 − 20,000 = 38,000`, and `30,000 − 28,000 = 2,000` are left under slot 10.] → [13,000, so 4,000 come back.] |
| `rules/approval-kinds-examples.md` | [## E13: the greatest amount] → [## J3: a hold]; [of a purchase] → [of a virtual card raised without the card] |
| `rules/approval-kinds-examples.md` | [`R = 13`.] → [`R = 20`, the four ceilings and `ENTRY_POINTS` 0.] |
| `rules/approval-kinds-examples.md` | [\| 10 Feb 12:20] → [\| 31 Dec 23:10]; [12:20 \| `CLEARING`, `part`] → [23:10 \| `CREDENTIAL`: slot]; [`part` 1, `more` 0: slot 9, 18,000] → [slot 1, issue of the virtual card, kind 4, `last_month` 3, limit 50,000] |
| `rules/approval-kinds-examples.md` | [9, 10,000, estimate] → [9, 10,000, estimate, by the virtual card, typed] |
| `rules/approval-kinds-examples.md` | [TICK \| Slot] → [TICK \| State]; [Slot \| `legs` \| `request_amount` \| `clearing_amount` \| `reversed_amount` \| `first_number` \| `first_day` \| `state` \| `hold` \| `posted` \| `flags` \| `settled_s` \| `posted_balance` \| `confirmed_holds` \| `open_to_buy` \|] → [State \|] |
| `rules/approval-kinds-examples.md` | [\| 3] → [\| 1]; [10:00 \| 9 \| 1 \| 40,000 \| 0 \| 0 \| 0 \| 0 \| 1 `OPEN` \| 40,000 \| 0 \| 0 \| 122,400 \| 0 \| 40,000 \|] → [10:00 \| AUTH 1: `card_left` 40,000; APPROVAL 9: `hold`] |
| `rules/approval-kinds-examples.md` | [10:00 \| 10 \| 1 \| 10,000 \|] → [10:00 \| AUTH 1: `card_left` 37,000; APPROVAL 9: `hold` 13,000; APPROVAL 10: `state` 6, `hold`]; [0 \| 0 \| 1 \| 0 \| 1 `OPEN` \| 10,000 \| 0 \| 0 \| 1,764,000 \| 0 \| 40,000 \| 10,000 \|] → [0 \|] |
| `rules/approval-kinds-examples.md` | [13:00 \| 11 \| 193 \| 1 \|] → [13:00 \| AUTH 1: `card_left` 41,000; APPROVAL 9: `state` 2, `posted` 9,000, `hold`]; [0 \| 0 \| 1 \| 0 \| 1 `OPEN` \| 1 \| 0 \| 0 \| 1,850,400 \| −50,000,000 \| 1 \| 149,999,998 \|] → [0 \|] |
| `rules/approval-kinds-examples.md` | [As W1, but] → [The second request takes nothing from]; [but the claim comes before the next step.] → [from the card at intake.]; [step. The step confirms slot 10, posts the claim, moves 38,000 of what slot 10] → [intake. The hold that it raises]; [10 is approved for to slot 9 and closes the purchase. The claim is covered and in time and has no flag. Slot 10 is marked `UNMATCHED`, because no hold ever stood for it at the end] → [raises is that]; [of a step.] → [of a marked approval, so the step that joins it takes the 3,000: `10,000 − 13,000 = −3,000`.]; [step. The] → [−3,000`. The table after each step is that of J2, but for the]; [The mark says that nothing was held. It does not say that the request was] → [the mark]; [was of no use.] → [mark of slot 10.] |
| `rules/front-of-path-design.md` | [\| Forged] → [\| `kind`, `first` (version 13)]; [Forged \| Of] → [13) \| the value stays correct. An estimate can be made]; [Of a request: made without] → [made a final request and]; [without the key. A forged] → [and the other way round, and an extending]; [forged request may be refused, and it may be claimed] → [extending request can name another one (`approval-kinds-design.md` §13)] |
| `rules/rules-design.md` | [card numbers),] → [card numbers), `approval-kinds-design.md` (rules version 13, estimates and extending requests),] |
| `rules/rules-design.md` | [and reversal,] → [and reversal, in version 13 estimates and requests that extend them,] |
| `rules/rules-design.md` | [12`, "version] → [12`, "version 13" every run with `R >= 13`, "version] |
| `rules/rules-design.md` | [(`disputes-design.md` §1).] → [(`disputes-design.md` §1). One with `R = 7` and one with `R = 13` do not differ when no request carries a mark (`approval-kinds-design.md` §1).] |
| `rules/rules-design.md` | [(`entry-limits-design.md` §2.1).] → [(`entry-limits-design.md` §2.1). Version 13 has two, which reach it as `HOLD_DAYS` does (`approval-kinds-design.md` §3).] |
| `rules/rules-design.md` | [in version] → [in version 13, on the same two, `kind` at 33 and `first` at 34 and 35 (`approval-kinds-design.md` §4); in version] |
| `rules/rules-design.md` | [<= MAX_AMOUNT`,] → [<= MAX_AMOUNT`, in version 13 from 0 on for a request that extends another,] |
| `rules/rules-design.md` | [`front-of-path-design.md` §2.] → [`front-of-path-design.md` §2. In version 13 the `kind` and `first` of a request are as `approval-kinds-design.md` §4 says.] |
| `rules/rules-design.md` | [LEDGER, where it is claimed for that and for interest, which is open (§16)] → [LEDGER, where settlement keeps the sum of daily balances (version 8)] |
| `rules/rules-design.md` | [1: `CLEARING`] → [1: `CLEARING` received; version 6, bit 2: `ADVICE`] |
| `rules/rules-design.md` | [but for the mark] → [but for `UNMATCHED`, which a later step can add from version 13 on (`approval-kinds-design.md` §7), and]; [17 (`stand-in-complete-design.md` §10).] → [17 (`stand-in-complete-design.md` §10); no step clears a mark.]; [in version 9 and] → [in version 9,]; [in version 11.] → [in version 11 and `approval-kinds-design.md` §7 in version 13.]; [DISPUTE slot, and] → [DISPUTE slot,]; [and §5.4 name.] → [and §5.4 name, and in version 13 those that `approval-kinds-design.md` §6 names.] |
| `rules/rules-design.md` | [V29, V30,] → [V29, V30, VS2, VS4,] |
| `rules/rules-design.md` | [of version] → [of version 13 in `approval-kinds-examples.md`, those of version] |
| `rules/rules-design.md` | [those of] → [those of estimates and extending requests HR-K1 to HR-K10 in `approval-kinds-design.md` §14, those of] |
| `rules/rules-design.md` | [11, 12,] → [11, 12, 13,]; [to 65,535; `HOLD_DAYS`] → [to 65,535; `HOLD_DAYS`, `ESTIMATE_DAYS` and `ESTIMATE_LIFE_DAYS`] |
| `rules/rules-design.md` | [4 also 4 and] → [4 also 4,]; [7 also 5,] → [7 also 5 and in version 13 also 6,] |
| `rules/rules-design.md` | [card numbers;] → [card numbers; 13, with these, estimates and extending requests;] |
| `rules/rules-design.md` | [\| payload `32..64`] → [\| payload `32` and `36..64`] |
| `rules/rules-design.md` | [of that version and] → [of that version,]; [VP1 to VP8;] → [VP1 to VP8, and a part or a reversal that comes before an advice;]; [`approval-parts-specs.md`. From 117] → [`approval-parts-specs.md`. From 131] |
| `rules/stand-in-complete-design.md` | [of S42.] → [of S42. A third record of S42 is accepted from version 13 on.] |
| `rules/stand-in-complete-examples.md` | [\| S39 \|] → [**What version 13 adds.** An `ADVICE` can have the amount 0 (`LIFE-217`). The one of S42,]; [1 Jan 10:00 \|] → [1 Jan 09:30, is dropped and not dead-lettered. It names]; [\| APPROVAL 7: `state` 0, `hold` 0 \| the report names 15,000 and 16,000] → [names APPROVAL 7, whose bit 2 of `legs`]; [16,000 is recorded \|] → [`legs` is set already.] |
| `world/world-design.md` | [**Fifteen] → [**Sixteen]; [number, version] → [number, version 13, in which a request can be an estimate and a later one extend it, version]; [the numbers 13] → [the numbers 14]; [the set] → [the set `stays` a version 13 world, the set]; [version 17 world] → [version 17 world,] |
| `world/world-design.md` | [those (§18.6), and] → [those (§18.6),]; [after those (§19.5);] → [after those (§19.5), and version 13 eleven more (§21.5);] |
| `world/world-design.md` | [digests of `refunds`.] → [digests of `refunds`, and for one with `rules_version = 12` beside version 13 of those of §21 and of the digests of `credentialed`.] |
| `world/world-design.md` | [§19.1, §20.1,] → [§19.1, §20.1, §21.1,]; [11, 12,] → [11, 12, 13,] |
| `world/world-design.md` | [in §20.3,] → [in §20.3, 30 to 32, of version 13 worlds and higher, in §21.2,] |
| `world/world-design.md` | [Eighteen] → [Twenty] |
| `world/world-design.md` | [the set `parts`] → [the set `stays` (§21.1), and the set]; [rules version 7] → [rules version 13]; [applied once under mutation seed 1 (§15.5, `NC-GYM-CARD-WORLD-616`);] → [applied once (§21.2, `NC-GYM-CARD-WORLD-1063`).] |
| `world/world-design.md` | [key day, candidate] → [key day, candidate, from version 13 on then the place among the extending requests (§21.2)] |
| `world/world-design.md` | [a version] → [a version 13 manifest eleven more (§21.3), a version] |
| `world/world-design.md` | [§19.1, §20.1,] → [§19.1, §20.1, §21.1,] |
| `world/world-design.md` | [to `full_cent_permille` (`NC-GYM-CARD-WORLD-725`) and] → [to `full_cent_permille` (`NC-GYM-CARD-WORLD-725`),]; [to `refund_days_max` (`NC-GYM-CARD-WORLD-796`),] → [to `refund_days_max` (`NC-GYM-CARD-WORLD-796`) and from 10 on to the last setting of the version, as its section says,] |
| `world/world-design.md` | [\| W37] → [\| W32]; [of version 17] → [of version 13]; [higher the late answers] → [higher the extending requests]; [those of §25.5] → [those of §21.4] |
| `world/world-design.md` | [in §20.5,] → [in §20.5, W32, of streams of version 13 and higher only, in §21.4,] |
| `world/world-design.md` | [`rules_version` 12] → [`rules_version` 12 or 13]; [§19.4, for version] → [§19.4, for versions]; [version 12 §20.5,] → [versions 12 and 13 §20.5 and §21.4,]; [11, 12,] → [11, 12, 13,]; [W23 to W31] → [W23 to W32] |
| `world/world-design.md` | [in §17.5, and] → [in §17.5,]; [in §18.6,] → [in §18.6, version 11 the kinds 106 to 115, in §19.5, version 12 the kinds 116 to 124, in §20.6, version 13 the kinds 125 to 135, in §21.5, version 17 the kinds 164 to 173, in §25.6, version 20 the kinds 188 to 193, in §28.6,]; [to 202, which are] → [to 202,] |
| `world/world-design.md` | [(§20.7), from] → [(§20.7), from 13 on those of estimates (§21.6), from] |
| `world/world-design.md` | [  V17(PaymentParams,] → [  V13(PaymentParams,]; [DisputeParams, CredentialParams, DayParams),] → [DisputeParams, CredentialParams, KindParams),] |
| `world/world-design.md` | [DisputeParams, CredentialParams,] → [DisputeParams, CredentialParams, KindParams,] |
| `world/world-design.md` | [DisputeParams, CredentialParams,] → [DisputeParams, CredentialParams, KindParams,] |
| `world/world-design.md` | [`V2` to `V12`,] → [`V2` to `V13`,]; [2 to 12,] → [2 to 13,]; [11, 12,] → [11, 12, 13,]; [§19.6, §20.7,] → [§19.6, §20.7, §21.6,] |
| `world/world-design.md` | [§19.1, §20.1,] → [§19.1, §20.1, §21.1,] |
| `world/world-design.md` | [the first 134] → [the first 135 those of 13, the first 145]; [the first 140] → [the first 151]; [§19.5, §20.6,] → [§19.5, §20.6, §21.5,]; [The numbers 125] → [The numbers 136] |
| `world/world-design.md` | [the first 134] → [the first 135 for 13, the first 145]; [the first 140] → [the first 151] |
| `world/world-design.md` | [2 to 12,] → [2 to 13,]; [3 to 12,] → [3 to 13,]; [4 to 12,] → [4 to 13,]; [5 to 12,] → [5 to 13,]; [6 to 12,] → [6 to 13,]; [7 to 12,] → [7 to 13,]; [11, 12,] → [11, 12, 13,]; [11, 12,] → [11, 12, 13,]; [11, 12,] → [11, 12, 13,]; [11, 12,] → [11, 12, 13,]; [version 12,] → [version 12, 13,]; [of §20.1,] → [of §20.1, one of version 13, 17, 20 or 21 without those of §21.1,] |
| `world/world-design.md` | [11, 12,] → [11, 12, 13,]; [11, 12,] → [11, 12, 13,]; [11, 12,] → [11, 12, 13,]; [11, 12,] → [11, 12, 13,]; [11, 12,] → [11, 12, 13,]; [11, 12,] → [11, 12, 13,]; [11, 12,] → [11, 12, 13,]; [11, 12,] → [11, 12, 13,]; [11, 12,] → [11, 12, 13,]; [11, 12,] → [11, 12, 13,]; [is 12,] → [is 12, 13,]; [21 (`NC-GYM-CARD-WORLD-1020`),] → [21 (`NC-GYM-CARD-WORLD-1020`), the version 13 additions exactly when it is 13, 17, 20 or 21,] |
| `world/world-design.md` | [A version 12] → [A version 13]; [a version 11] → [a version 12]; [in which most accounts have tokens] → [in which some requests are estimates, and in which their merchants ask again when a hold is about to end]; [tokens or a virtual card, and requests carry their numbers (`../rules/tokens-design.md`).] → [end or when the purchase grows (`../rules/approval-kinds-design.md`).]; [of version 11] → [of version 12]; [interest, refunds, forgeries] → [interest, refunds, forgeries, disputes]; [forgeries and disputes] → [disputes and numbers] |
| `world/world-design.md` | [those of §2.4 to §2.7] → [those of version 12,]; [§2.7 and §15.1,] → [12, and only the parameters of versions 17, 20]; [§15.1, and no other parameters] → [20 and 21]; [parameters have one] → [21 have them too] |
| `world/world-design.md` | [the defaults] → [the defaults those of the older sections too where they lack,]; [version 13 of parameters without them] → [version 13] |
| `world/world-design.md` | [these values (`NC-GYM-CARD-WORLD-1049`):] → [these values (`NC-GYM-CARD-WORLD-1049`), and with nothing in it that versions 8 to 12 add: `rate_bands` (1, 0, 0), `full_lapse_permille = 0`, `full_cent_permille = 0`, `refunds_per_account = 0`, `refund_permille = 0`, `disputes_per_account = 0`, `dispute_permille = 0`, `missing_payment_permille = 0`, `authentication_failed_permille = 0`, `forged_permille = 0`, `wallet_permille = 0`, `second_token_permille = 0`, `virt] |
| `world/world-design.md` | [- **Low limits,**] → [- **No late request,**]; [`parts`, so that] → [`parts`, so no]; [that extending requests are refused for their amount and] → [no extending request of the set is answered]; [by the request limit.] → [by the network.] |
| `world/world-design.md` | [a flag] → [a flag but those of a late request that §15 allows] |
| `world/world-design.md` | [In the total order (§5.1) an] → [An]; [extending request] → [extending request is presented as the estimate was and carries its number (`NC-GYM-CARD-WORLD-1104`). It is one more request for the issuer and the network: its answer time, its advice and what is lost after it are drawn as for any other, under a key that]; [request has the rank of a request. Among requests of one account and time it stands after the one that is an attempt, by key day, candidate and] → [that has]; [the purchase (`NC-GYM-CARD-WORLD-1064`).] → [the purchase behind the candidate (`NC-GYM-CARD-WORLD-1105`). A single-use virtual card is therefore refused with 9 when its estimate is extended, and the merchant claims what was approved.] |
| `world/world-design.md` | [from in] → [from in worlds of]; [version 13 worlds] → [version 13 or higher]; [the version 7] → [the version 12]; [from version 7,] → [from version 12,]; [§2.4 to §2.7,] → [§2.4 to §2.8,]; [every kind once,] → [every kind that has a target in it,] |
| `world/world-design.md` | [of version 7] → [of version 12]; [and eleven more.] → [and eleven more, so that a well-formed one has 146 lines.]; [directly after `reversal_permille`,] → [directly after `reversal_permille` and before `rate_bands`,]; [after `approvals_split`] → [after `approvals_split` and before `refunds_most_per_account`] |
| `world/world-design.md` | [absence at version 13] → [absence at versions 13, 17, 20 and 21]; [them at version 13] → [them at versions 13, 17, 20 and 21]; [and `lines` goes on to `estimate_less_permille`] → [and `lines` has the eight at their place] |
| `world/world-design.md` | [a version 7] → [a version 12]; [more, which no other stream is] → [more, which only the streams of versions 17, 20 and 21 are]; [judged by] → [judged by too] |
| `world/world-design.md` | [an extending request] → [an extending request, and of an advice on one,] |
| `world/world-design.md` | [has the 68] → [has the 124]; [of version 7] → [of version 12]; [and eleven more] → [and eleven more, 135 in all]; [those of §8.3:] → [those of §8.3. Where a leg had the correct evidence value before an edit, it has the correct one after it (`NC-GYM-CARD-WORLD-1103`):] |
| `world/world-design.md` | [For the kinds 1 to 79] → [For every other kind]; [`unknown_kind` offers 9,] → [`unknown_kind` offers 13,]; [at version 7.] → [at version 12.] |
| `world/world-design.md` | [V1 to V10,] → [V1 to]; [V10, V12, V17,] → [to V12,] |
| `world/world-design.md` | [  V20(PaymentParams,] → [  V13(PaymentParams,]; [DisputeParams, CredentialParams, DayParams, EntryParams)] → [DisputeParams, CredentialParams, KindParams)] |
| `world/world-design.md` | [settings of every section from §2.4 to §2.7, of §15.1] → [settings of version 12]; [§15.1 and] → [12 and those] |
| `world/world-design.md` | [a version 12] → [a version 13]; [of version 12] → [of version 13]; [interest, refunds, forgeries] → [interest, refunds, forgeries, numbers]; [forgeries and numbers] → [numbers and estimates] |
| `world/world-design.md` | [7 to 12] → [7 to 13]; [`virtual_card_permille =] → [`virtual_card_permille = 0`, `number_misuse_permille =]; [0` and `number_misuse_permille] → [0` and `estimate_permille]; [§15.1, §17.1, §18.1] → [§15.1, §17.1, §18.1, §20.1]; [§18.1 and §20.1] → [§20.1 and §21.1] |
| `world/world-design.md` | [account, time, merchant, amount] → [account, time, merchant]; [amount and number] → [merchant and amount, and with `estimate_permille` at 0 its number,]; [changes from 12] → [changes from 13]; [the version 12] → [the version 13] |
| `world/world-design.md` | [those of] → [those of §21.1 and]; [have their defaults.] → [have their defaults, but for `estimate_permille = 0`.]; [to 9, 11] → [to 9, 11, 13] |
| `world/world-design.md` | [V1 to V10, V12,] → [V1 to V13,] |
| `world/world-design.md` | [DisputeParams, CredentialParams,] → [DisputeParams, CredentialParams, KindParams,] |
| `world/world-design.md` | [those of] → [those of §21.1 and]; [their defaults,] → [their defaults, but for `estimate_permille = 0`,]; [9, 11,] → [9, 11, 13,] |
| `world/world-design.md` | [to 115,] → [to 115, 125 to 135,]; [§16.5, §17.5,] → [§16.5, §17.5, §21.5,] |
| `world/world-design.md` | [V1 to V10, V12,] → [V1 to V13,] |
