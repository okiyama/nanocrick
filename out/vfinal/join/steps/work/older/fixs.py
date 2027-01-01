import sys; sys.path.insert(0,'..')
from ed import *
sub('DISP-031',"reserved bytes 36 to 39, ","`refunded` (`u32` at byte 36), ")
sub('DISP-046',"and bytes 27 to 35 and 40 to 63 of DISPUTE slots","and bytes 27 to 63 of DISPUTE slots")
sub('DISP-052',"less the sum of `disputed` over its open disputes, those with the same `approval_slot`, is","less the sum of `disputed − refunded` over its open disputes, those with the same `approval_slot`, is")
sub('DISP-116',"bytes 36 to 39 of every DISPUTE slot, bits 3 to 7","bits 3 to 7")
sub('DISP-143',"set `credited` to that credit, or, where `reason` is 1 or 3 and less is left of the approval (`DISP-142`) just before the ending, to what is left, whatever the `state`;","set `credited` to that credit, or, where `reason` is 1 or 3, to the least of that credit, what is left of the approval (`DISP-142`) just before the ending, and `disputed − refunded`, whatever the `state`;")
sub('DISP-163',"the greater of 0 and its `posted` less what the refunds that name it with a `credited_day` of at most `q` take off;","the greater of 0 and its `posted`, less its `last_cycle_posted` where its `last_cycle` is above `j`, less what the refunds that name it with a `credited_day` of at most `q` take off;")
sub('DISP-164',"and for each approval the sum of `debit`","for each dispute `refunded` (`u32` at byte 36) be at most its `disputed` less its `credited`, and 0 where its `reason` is 4 or no credited refund names its approval; and for each approval the sum of `debit`")
whole('DISP-165',"Where the run parameter `R` is 11 or higher, when a step credits a refund that names an approval, the card year shall set its `new_part` to what it takes of new money when what it takes off is laid, as far as each of them goes, on these in turn: the *old money* that no open dispute is about, such *new money*, the old money that open disputes are about, and the new money that they are about. The old money is what the approval has posted in earlier cycles, less the rest of what the refunds credited before take off, less the `credited` of its ended disputes with `shown_on < v`, and not below 0; the new money what it has posted in the current cycle, less the `new_part` of the refunds credited before in that cycle that name it, less the `credited` of its ended disputes with `shown_on = v`, and not below 0; and open disputes are about the sum of their `disputed − refunded` before this refund, at most all of it, of the old money those with `shown_on < v` and of the new money those with `shown_on = v`. [house rule]")
after('DISP-166','DISP-167',"Where the run parameter `R` is 11 or higher, when a step credits a refund that names an approval, the card year shall set `refunded` (`u32` at byte 36) of each open dispute with that number as `approval_slot` and a `reason` of 1 or 3 to the greater of its value and `disputed` less what is left of the approval (`DISP-142`) with this refund taken off. [house rule]",
'DISP-168',"Where the run parameter `R` is 11 or higher, the card year shall take, in the `H` (`DISP-141`) of a statement or of a day, the `disputed` of a dispute, and what was found wrong of it, as at most `disputed − refunded`, where a credited refund with a `credited_day` not before the `opened_on` of the dispute names its approval and has come off there: for `statement(a, i)`, as in `DISP-139` and `DISP-102`, one with a `credited_cycle` of at most `i`, or of `i + 1` with bit 2 (`AFTER_TEST`) of `REFUND.marks` clear; for a day `q`, one with a `credited_day` of at most `q`, or, where `DISP-163` takes the figure of `DISP-162` for `statement(a, j − 1)`, one that has come off that statement. [house rule]")
d='rules/disputes-design.md'
txt(d,"| 36 to 39 | reserved for the network's side | — |","| 36 to 39 | `refunded`: what refunds have used up of `disputed` while the dispute was open (§13.1), 0 without one | settlement |")
txt(d,"bytes 36 to 39 of a DISPUTE slot are 0; bit 2 of `flags`","bit 2 of `flags`")
txt(d,"Six rules join them; T1 to T6 are","Seven rules join them; T1 to T7 are")
txt(d,"A claim is about at most that, less its open disputes.","A claim is about at most that, less what its open disputes can still credit.")
txt(d,"down to 0.\n4. **The charges","down to 0, and at most what the refunds have left of its own amount (T7).\n4. **The charges")
txt(d,"(`DISP-163`, `DISP-165`; RD7).","(`DISP-163`, `DISP-165`; RD7). Of a purchase with money on a statement and in the running cycle a refund takes first what nobody disputes, the older money before the newer, and then what is in dispute (RD14). Otherwise new money that the balance no longer has would go on bearing interest.")
txt(d,"that the step does it by itself is HR-D15.\n","""that the step does it by itself is HR-D15.
7. **The refund that came first (T7).** A refund that leaves less of the purchase than an open dispute is about has returned a part of what is in dispute. The step that credits it writes that part into `refunded` (`DISP-167`), and the dispute can credit no more than the rest (`DISP-143`), also when a later part has been posted meanwhile. So the day of the verdict does not matter: of 100,000 disputed and refunded, and a later part of 100,000 that nobody disputes, the later part stays owed whether the verdict comes before or after it (RD12). From the refund on, what was returned is no longer set aside either (`DISP-168`): the later part is asked for and bears interest as every purchase does. The days before the refund, and the statements that it came too late for, keep the whole amount (T4).
""")
txt(d,"The invariants that read the kept book are not judged for such an account (`DISP-166`).\n","""The invariants that read the kept book are not judged for such an account (`DISP-166`).

One further effect stays, in the cardholder's favour too. T7 looks at each dispute by itself. With 60,000 and 40,000 of one part of 100,000 in two open disputes, a refund of 30,000 lowers neither, since each is still covered by the 70,000 that are left. Both upheld before a later part, they credit 60,000 and 10,000. After a later part of 30,000 or more they credit 60,000 and 40,000, and set as much aside, also for the days of the same cycle before that part, since `posted` has no days (`DISP-163`).
""")
txt(d,"  Bytes 36 to 39 and bits 1 to 7 of `marks` are free for it.\n","  Bits 1 to 7 of `marks` are free for it, and no whole byte: the day of a credit is in `credited_on`.\n")
e='rules/disputes-refunds-examples.md'
txt(e,"**The six rules**","**The eight rules**")
txt(e,"`DISP-156` to `DISP-159` |\n","""`DISP-156` to `DISP-159` |
| T7, the refund came first | a refund that leaves less of the purchase than is in dispute lowers what the dispute can still credit, and what it sets aside from then on | `DISP-143`, `DISP-167`, `DISP-168` |
| T8, undisputed money first | a refund takes what nobody disputes before what is in dispute, and the older before the newer in each | `DISP-165` |
""")
r='rules/rules-design.md'
txt(r,"on DISPUTE two numbers that settlement writes (version 11, `32..36`) |","on DISPUTE two numbers and an amount that settlement writes (version 11, `32..40`) |")
txt(r,"| DISPUTE `36..40`; bits 1 to 7 of `marks` (`disputes-design.md` §13) |","| DISPUTE: bits 1 to 7 of `marks` (`disputes-design.md` §13) |")
txt(r,"| Chargebacks | DISPUTE `36..40`; REFUND","| Chargebacks | REFUND")
g='engine/engine-design.md'
txt(g,"settlement writes bytes `32..36` while no operator runs, and nobody writes `36..40`.","settlement writes them while no operator runs.")
txt(g,"| DISPUTE | `27..36`, `40..64` |","| DISPUTE | `27..64` |")
txt('engine/engine-specs.md',"bytes `28..32` of REFUND slots, and bytes `27..36` and `40..64` of DISPUTE slots","bytes `28..32` of REFUND slots, and bytes `27..64` of DISPUTE slots")
sub('ENGINE-RUN-332',"and `36..40` as its one reserved range","and no reserved range")
save()
