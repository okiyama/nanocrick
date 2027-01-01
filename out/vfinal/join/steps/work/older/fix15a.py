import sys; sys.path.insert(0,'..')
from ed import *
P='rules/payments-specs.md'; B='1 + A × (2 + C + N)'; BB='1 + A × (2 + C + N + F + D + Y)'
p=lambda n,*a: sub('PAY-%03d'%n,*a)
pw=lambda n,t: whole('PAY-%03d'%n,t)
R='Where the run parameter `R` is 15 or higher, '
CP='when a CHECKPOINT is accepted in any stream (a barrier), '
# header
txt(P,"`LIFE-…`, `SWITCH-…`, `INTEREST-…` and `PAY-…` abbreviate ids","`LIFE-…`, `SWITCH-…`, `INTEREST-…`, `REFUND-…`, `DISP-…`, `TOKEN-…`, `STANDIN-…`, `ENTRY-…`, `PAYOUT-…` and `PAY-…` abbreviate ids")
i=T[D+P].index('**Lines of other files.**'); j=T[D+P].index('\n',i)
T[D+P]=T[D+P][:i]+"**Lines of other files.** A line of another file that ends at version 14 and tests, counts or shows what was paid has a counterpart here; every other line that holds at version 14 holds at version 15. `INTEREST-014` and `STANDIN-114` lay out the LEDGER slot but for bytes 32 to 39 (`PAY-037`). `DISP-118` to `DISP-120`, `DISP-122`, `PAYOUT-077`, `PAYOUT-141` and `INTEREST-071` hold from version 15 on for a *disputed* account without a returned payment alone.\n\n**What is open.** What a return does to the interest and the grace of a disputed account, and what the end of a dispute does to its HISTORY slots, no line says: `PAY-066` to `PAY-074`, `PAY-142` to `PAY-154`, `PAY-169` to `PAY-175` and `PAY-177` to `PAY-180` are stated for an account that is not disputed, and `payments-design.md` §19 has the cases."+T[D+P][j:]
txt(P,"and `PAY-086` to `PAY-105` and `PAY-158` to `PAY-185` the invariant checker.","and `PAY-086` to `PAY-105`, `PAY-158` to `PAY-185` and `PAY-195` the invariant checker.")
txt(P,"`Y` is `1 + A × (2 + C + N)`, and `payment(a, m)`","`BASE` is `1 + A × (2 + C + N + F + D + Y)`, the `slot_count` of version 14 (`PAYOUT-008`), and `payment(a, m)`")
txt(P,"What *stands* for the statement is the sum of `PAYMENT.amount` over the credited payments in time for it.","What *stands* for the statement is the sum of `PAYMENT.amount` over the credited payments in time for it.\n- The *counted payments* of the running cycle are `LEDGER.cycle_payments` (`i64` at byte 48) less the sum of `PAYMENT.amount` (`u32` at byte 4) over the account's returned payments whose `PAYMENT.credited_cycle` (`u16` at byte 50) is `LEDGER.cycles_closed`.\n- `B`, `O`, `Q`, `U`, `V`, `F`, `P` and the *refunded part* of a statement are those of `disputes-specs.md`. An account is *disputed* when the `state` of one of its DISPUTE slots is 1 to 6.")
txt(P,"over its credited payments with `t − credited_day <= 60`.","over its credited payments with `t − credited_day <= 60`. Within a step `t` is the first day that is still open at that point: `f` before the closed days are processed, `d + 1` at the end of the closed day `d`.")
txt(P,"and in which every late fee has the amount and the day that it has in the run itself.","and in which every answer to a request, every late fee, every payout and every take-back is that of the run itself, with its amount and its day.")
# parameters and slots
p(1,"is in the range that `INTEREST-001` gives for `R = 8` and `%s + A × (PLACES + 25)`"%B,"is in the range that `PAYOUT-004` gives for `R = 14` and `BASE + A × (PLACES + 25)`")
p(3,"`%s + A × (PLACES + 25)`"%B,"`BASE + A × (PLACES + 25)`")
pw(6,"When a run with `R = 14` and one with `R = 15` have the same other run parameters and the same records but for the `domain_id` of the payments, the payments of each account have the numbers 0, 1, 2, … in stream order, all below `PLACES`, no record has `category_code` (`u16` at record byte 20) 20 and no payment is more than the greater of 0 and `LEDGER.posted_balance + LEDGER.confirmed_holds` when it is credited, the card year shall produce equal egress and, at every barrier, equal slots below `BASE`, except `run_tag` of the WORLD slot and bytes 32 to 39 of LEDGER slots.")
p(8,"slot_count = %s + A"%B,"slot_count = BASE + A"); p(9,"= %s + a"%B,"= BASE + a"); p(10,"= %s + A"%B,"= BASE + A")
# kinds
sub('PAYOUT-021',"is 14 to 16,","is 14,")
pw(17,"Where the run parameter `R` is 15 or 16, if a data record (`status_flag = 0x01`) passes every host check and has a `category_code` (`u16` at record byte 20) other than 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 14, 15 and 20, then the card year shall dead-letter it with `dlq_reason = 11` and `dlq_op_index = 0`.")
sub('STANDIN-105',"12, 14, 15 and 17,","12, 14, 15, 17 and 20,")
# bytes of a record, of a step
p(31,"and by a record of another kind those that the versions before name for it","and by a record of another kind those that `LIFE-162`, or `STANDIN-138` for 17 to 19 or `ENTRY-039` for 20 and higher, names for it")
for l in ('LIFE-162','STANDIN-138','ENTRY-039'):
    sub(l,"names for a `PAYOUT_REQUEST` and a `REFUND_TAKE_BACK`; and","names for a `PAYOUT_REQUEST` and a `REFUND_TAKE_BACK`, and, where it is 15 or higher, for a `PAYMENT` and a `PAYMENT_RETURN` those that `PAY-031` names and no others; and")
for l in ('TOKEN-059','STANDIN-157','ENTRY-041'):
    sub(l,"those that `PAYOUT-062` names; and","those that `PAYOUT-062` names, and, where it is 15 or higher, those that `PAY-047` names; and")
p(47,"those that `INTEREST-039` names, with bytes","those that `PAYOUT-062` names, with bytes","and these only as a line of a version up to 8 that holds at version 15 or a PAY line states","and these only as the lines that `PAYOUT-062` refers to or a PAY line states")
sub('PAYOUT-062',"and bytes 48 to 50 and 52 to 63 of asked and aged places, and these","and bytes 48 to 50 and 52 to 63 of asked and aged places, and, where `R` is 15 or higher, those that `PAY-047` adds, and these")
pw(48,R+"when a step takes no payment of an account back and accepts no take-back of it, and the conditions of `DISP-045` hold for the account, the card year shall leave every byte of its HISTORY slots unchanged.")
sub('DISP-045',"accepts no take-back of it where `R` is 14 or higher,","accepts no take-back of it where `R` is 14 or higher, takes no payment of it back where `R` is 15 or higher,")
p(37,"as `INTEREST-014` does","as `INTEREST-014` does, or `STANDIN-114` where `R` is 17 or higher")
sub('INTEREST-014',"stay reserved.","stay reserved, and but for bytes 32 to 39 where `R` is 15 or higher (`PAY-037`).")
sub('STANDIN-114',"and reserved bytes 30 to 31.","and reserved bytes 30 to 31, and bytes 32 to 39, which are those of `PAY-037`.")
# order
pw(39,R+"when an effective TICK is applied, the card year shall produce the table that results from the order that `PAYOUT-036` gives, with these in the place of the credit of an account's payments: the taking back of earlier credited payments, then the credit of its payments with `DISP-093`, then the taking back of payments that this step credited, then the interest formed again, then the test of the minimum made again; and with the day's figures of `PAY-049` and `PAY-133` beside the day's addition.")
sub('DISP-042',"the credit of its payments with `DISP-093`,","the credit of its payments with `DISP-093` (where `R` is 15 or higher with what `PAY-039` puts before and after it),")
# a closed day
pw(49,R+"when a settlement step processes a closed day `d`, the card year shall, before the day's due tests, set for every open account `balance(d)` to the figure that `DISP-097` compares with 0 for the day, with the take-backs of the step as `PAYOUT-135` counts them, also below 0.")
pw(133,R+"when a settlement step processes a closed day `d`, the card year shall, before the day's due tests, set for every open account `purchases(d)` to the greater of 0 and the figure that `DISP-098` compares with 0 for the day, with the take-backs of the step as `PAYOUT-135` counts them.")
pw(51,R+"when a settlement step processes a closed day `d` that is the `STATEMENT.due_day` (`u32` at byte 32) of an account's last statement `statement(a, m − 1)`, and the counted payments of the running cycle are less than `Q(m − 1, m)`, the card year shall set `LEDGER.past_due` (`u8` at byte 56) to 1.")
pw(52,R+"when a settlement step processes a closed day `d` that is the `STATEMENT.due_day` (`u32` at byte 32) of an account's last statement `statement(a, m − 1)` and the counted payments of the running cycle are at least `Q(m − 1, m)`, the card year shall leave `LEDGER.past_due` (`u8` at byte 56) and `LEDGER.cycle_late_fee` (`u16` at byte 58) unchanged by the test and charge no late fee.")
pw(53,R+"when the test of `PAY-051` fails for `statement(a, m − 1)` and `LEDGER.cycle_late_fee` (`u16` at byte 58) is 0, the card year shall set `cycle_late_fee` to the lesser of `U(m − 1, m)` and `V(m − 1, m)`, which is `LATE_FEE_REPEAT` when of the `STATEMENT.late_fee` (`u16` at byte 42) of one of the last six statements anything is left that no dispute has given back, and `LATE_FEE_FIRST` otherwise.")
pw(55,R+"when a settlement step processes a closed day `d` that is the `STATEMENT.due_day` (`u32` at byte 32) of an account's last statement `statement(a, m − 1)` and the counted payments of the running cycle are less than `B(m − 1, m)`, the card year shall, after the addition of day `d`, set bit 1 of `LEDGER.grace` (`u8` at byte 57).")
pw(136,R+"when `PAY-055` applies to an account and bit 0 of `LEDGER.grace` (`u8` at byte 57) is 0, the card year shall, after the addition of day `d`, add to `LEDGER.interest_sum` (`i64` at byte 40) what `DISP-102` and `PAYOUT-136` give for `statement(a, m − 1)` with the counted payments in the place of `cycle_payments`.")
pw(56,R+"when a settlement step processes a closed day `d` that is the `STATEMENT.due_day` (`u32` at byte 32) of an account's last statement `statement(a, m − 1)` and the counted payments of the running cycle are at least `B(m − 1, m)`, the card year shall leave `LEDGER.grace` (`u8` at byte 57) and `LEDGER.interest_sum` (`i64` at byte 40) unchanged by the test.")
after('PAY-056',
 'PAY-187',R+"when a settlement step processes a closed day `d` that is the `STATEMENT.due_day` (`u32` at byte 32) of the last statement `statement(a, m − 1)` of an account that is not disputed, the card year shall find `missing(m − 1)` greater than 0 exactly when `PAY-055` applies, and then equal to the amount that `PAY-136` multiplies by the days from `cut_day` to `d`.",
 'PAY-188',R+"the card year shall take `F(i)`, the fee charged for missing `statement(a, i)`, as the sum of `PAYMENT.fee_charged` (`u16` at byte 58) over the account's returned payments whose `PAYMENT.credited_cycle` (`u16` at byte 50) is `i + 1`, plus the `late_fee` of `statement(a, i + 1)`, or `LEDGER.cycle_late_fee` when that is not cut, where no payment of the account with a `PAYMENT.returned_cycle` (`u16` at byte 54) of `i + 1` has a `fee_charged` other than 0.",
 'PAY-189',R+"the card year shall take `P(i)`, the payments that count for `statement(a, i)`, as the amount that `DISP-073` gives less the sum of `PAYMENT.amount` (`u32` at byte 4) over the account's returned payments whose `PAYMENT.credited_cycle` (`u16` at byte 50) is `i + 1`.")
after('PAY-042',
 'PAY-190',R+"when a step credits a refund, `v` is above 0 and the step leaves bit 2 (`AFTER_TEST`) of `REFUND.marks` (`u8` at byte 49) of its slot clear, the card year shall subtract the old part of the refund from `missing(v − 1)`, also below 0.",
 'PAY-191',R+"when a step accepts a take-back of a refund whose `REFUND.credited_cycle` (`u8` at byte 50) is `v` and whose bit 2 (`AFTER_TEST`) of `REFUND.marks` (`u8` at byte 49) is clear, and `f` is before the `STATEMENT.due_day` (`u32` at byte 32) of `statement(a, v − 1)`, the card year shall add the old part of the refund to `missing(v − 1)`.")
sub('DISP-073',"and otherwise as `LEDGER.cycle_late_fee` and `LEDGER.cycle_payments`.","and otherwise as `LEDGER.cycle_late_fee` and `LEDGER.cycle_payments`; where `R` is 15 or higher `PAY-188` and `PAY-189` say what a returned payment changes in both.")
# cycle close
p(57,"with `g` its `STATEMENT.late_fee` (`u16` at byte 42), `i`","with `g` its `STATEMENT.late_fee` (`u16` at byte 42) less what disputes have given back of it, `i`")
# test again
p(60,"and what stands for the statement is less than its `STATEMENT.minimum_due` (`u32` at byte 44),","and what stands for the statement is less than `Q(c − 1, v)`,")
p(62,"with `x` `LATE_FEE_REPEAT` when `STATEMENT.late_fee` (`u16` at byte 42) of `statement(a, j)` is not 0 for at least one `j` with `max(0, v − 6) <= j <= v − 1` and `LATE_FEE_FIRST` otherwise,","with `x` `LATE_FEE_REPEAT` when of the `STATEMENT.late_fee` (`u16` at byte 42) of `statement(a, j)` anything is left that no dispute has given back, for at least one `j` with `max(0, v − 6) <= j <= v − 1`, and `LATE_FEE_FIRST` otherwise,")
p(63,"the `STATEMENT.minimum_due` (`u32` at byte 44) of that statement or,","`U(c − 1, v)` or,","the lesser of this and the `minimum_due` of `statement(a, v − 1)`","the lesser of this and `U(v − 1, v)`")
# interest again
p(142,"`missing(k − 1) × (z.due_day + 1 − z.cut_day)`, plus","`missing(k − 1) × (z.due_day + 1 − z.cut_day)` less what `PAYOUT-136` takes off for `z` with `missing(k − 1)` as the amount that is multiplied, plus")
# room
p(77,"set `AUTH.open_to_buy`","set `AUTH.open_to_buy`")
after('PAY-077','PAY-192',R+"when a rule of a step asks for the *room* of an account (`PAYOUT-037`), the card year shall take the held money of the account on the first day that is still open at that point of the step off it.")
sub('PAYOUT-037',"that the step before left.","that the step before left; where `R` is 15 or higher `PAY-192` takes held money off it.")
# invariants
pw(86,R+CP+"for each account `a`, `LEDGER.posted_balance` (`i64` at byte 0) shall equal the amount that `PAYOUT-073` gives, plus the sum of `PAYMENT.amount` and `PAYMENT.interest_added` over the account's returned payments (V2).")
p(87,"shall satisfy `INTEREST-067` with","shall satisfy `PAYOUT-074` with")
p(88,"the amount that `INV-004` gives for it at version 8, plus","the amount that `PAYOUT-075` gives for it, plus")
pw(89,R+CP+"the bytes that `PAYOUT-076` names and bytes 1, 12 to 15, 36 to 39 and 60 to 63 of every PAYMENT slot shall be zero (V13).")
sub('PAYOUT-076',"or `ENTRY-051` for 20 and higher,","or for 17 to 19, or `ENTRY-051` for 20 and higher,")
pw(91,R+"a checker of the card year's invariants shall evaluate none of V14, V21 and V22 for any account and none of V20, V24, V25, VI1, VI2 and VI5 for an account that is not disputed, in the form that a version up to 14 gives them.")
pw(158,R+"a checker of the card year's invariants shall name V14, V21 and V22 neither as evaluated nor as skipped, whatever it is given.")
after('PAY-158','PAY-193',R+"a checker of the card year's invariants shall evaluate, for a disputed account that has a returned payment, none of V19, V20, V24, V25, VI1, VI2, VI5, DV4, DV5, VY5, VY7 and VY9, nor `PAY-178` of VY8, and name them as skipped.",
 'PAY-194',R+"a checker of the card year's invariants shall evaluate, for a disputed account that has no returned payment, none of VY5, VY7 and VY9, and name them as skipped.")
Q="the payments in time for `z` that had not come back by the close of cycle `%s` are less than `z.minimum_due` (VY5)"
p(169,Q%'c',(Q%'c').replace('`z.minimum_due`','`Q(c − 1, c)`')); p(171,Q%'c + 1',(Q%'c + 1').replace('`z.minimum_due`','`Q(c − 1, c)`'))
p(100,"by the paragraph *The recount* of `interest-specs.md` with every returned payment left out,","by the paragraph *The recount with take-backs* of `credit-balance-specs.md` with every returned payment left out,")
p(102,"and every invariant of the versions up to 8 that is evaluated from one table there and that `PAY-091` does not list","and every invariant that `PAYOUT-093` names for the version of the run and that none of `PAY-091`, `PAY-193` and `PAY-194` leaves out")
sub('PAYOUT-093',"in the form of `PAYOUT-073` to `PAYOUT-078`.","in the form of `PAYOUT-073` to `PAYOUT-078`, or, where `R` is 15 or higher, as `PAY-102` says.")
sub('PAYOUT-085',"less `LEDGER.confirmed_holds` (`i64` at byte 8), plus,","less `LEDGER.confirmed_holds` (`i64` at byte 8) and, where `R` is 15 or higher, less the held money of the account on day `d + 1`, plus,")
sub('PAYOUT-089',"of the account (VC9).","of the account, and, where `R` is 15 or higher, plus the `PAYMENT.amount` and the `PAYMENT.interest_added` of its returned payments (VC9).")
# ends at 14
for l,a,b in (('INTEREST-033','8 or higher','8 to 14'),('INTEREST-034','8 or higher','8 to 14'),('INTEREST-035','8 or higher','8 to 14'),('INTEREST-038','8 or higher','8 to 14'),('INTEREST-058','8 or higher','8 to 14'),('INTEREST-059','8 or higher','8 to 14'),
  ('DISP-099','11 or higher','11 to 14'),('DISP-100','11 or higher','11 to 14'),('DISP-101','11 or higher','11 to 14'),('DISP-102','11 or higher','11 to 14'),('DISP-103','11 or higher','11 to 14'),('DISP-104','11 or higher','11 to 14'),('DISP-150','11 or higher','11 to 14'),('DISP-117','11 or higher','11 to 14'),
  ('DISP-113','11 or higher','11 to 14'),('DISP-114','11 or higher','11 to 14'),('DISP-115','11 or higher','11 to 14'),
  ('PAYOUT-008','14 or higher','14'),('PAYOUT-065','14 or higher','14'),('PAYOUT-073','14 or higher','14'),('PAYOUT-074','14 or higher','14'),('PAYOUT-075','14 or higher','14')):
    sub(l,'`R` is %s,'%a,'`R` is %s,'%b)
DN=" for a disputed account without a returned payment alone"
for l in ('DISP-118','DISP-119','DISP-120','DISP-122'): sub(l,"(a barrier), for each account","(a barrier), for each account (where `R` is 15 or higher for each disputed one without a returned payment)")
sub('INTEREST-071',"(a barrier), for each account `a`,","(a barrier), for each account `a` (where `R` is 15 or higher for each disputed one without a returned payment),")
sub('PAYOUT-077',"(a barrier), the past-due marks","(a barrier), the past-due marks")
sub('PAYOUT-141',"(a barrier), for each account,","(a barrier), for each account that `DISP-122` speaks of,")
sub('INTEREST-078',"it shall evaluate VI5 for every account,","it shall evaluate VI5 for every account (where `R` is 15 or higher for each that `DISP-122` speaks of),")
sub('DISP-134',"for every account,","for every account (where `R` is 15 or higher VI5 for each that `DISP-122` speaks of),")
sub('REFUND-049',"or by `DISP-100` where `R` is 11 or higher,","or by `DISP-100` where `R` is 11 to 14,")
sub('REFUND-049',"is 9 or higher,","is 9 to 14,")
# time stamps
p(108,"when two streams are equal except for the `timestamp_ns` (`u64` at record byte 8) and the recomputed `record_crc32` of one data record other than a `PAYMENT` that is accepted in both, the card year shall produce equal slots, equal egress and equal dead letters for both, except the bytes that `WIRE-017` excepts.",
 "when two streams are equal except for the `timestamp_ns` (`u64` at record byte 8) and the recomputed `record_crc32` of one data record other than a `PAYMENT` that is accepted in both, the card year shall produce for both what `DISP-148` says.")
sub('DISP-148',"when the record is no `DISPUTE_CLAIM` and no `DISPUTE_VERDICT`; and otherwise equal","when the record is no `DISPUTE_CLAIM` and no `DISPUTE_VERDICT`, and where `R` is 15 or higher no `PAYMENT`, for which `PAY-109` speaks; and for a record of a dispute equal")
save()
