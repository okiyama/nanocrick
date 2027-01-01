import sys; sys.path.insert(0,'..')
from ed import *
# 13-1
after('LIFE-217','LIFE-218',"Where the run parameter `R` is 17 or higher, when a `LATE_ANSWER` record (`category_code = 17`) with `primary_value` (`i64` at record byte 24) 0 meets every other condition of `STANDIN-109`, the card year shall accept it and not dead-letter it. [house rule]")
sub('WIRE-073',"or of an `ADVICE` (`LIFE-217`) where the run parameter `R` is 13 or higher, then","or of an `ADVICE` (`LIFE-217`) where the run parameter `R` is 13 or higher, and of a `LATE_ANSWER` (`LIFE-218`) where it is 17 or higher, then")
# 13-6
sub('FRONT-012',"24 to 39 record bytes 24 to 39 (`primary_value`, `secondary_value`).","24 to 39 record bytes 24 to 39 (`primary_value`, `secondary_value`); and, where `R` is 13 or higher and not all of record bytes 97 to 99 (`kind`, `first`) are 0, behind these 40 bytes record bytes 97 to 99.")
sub('FRONT-015',"64 to 75 and 84 to 87, whatever","64 to 75 and 84 to 87, and where `R` is 13 or higher in 97 to 99, whatever")
# 13-4
sub('ENTRY-017',"and either `x` is greater than `AUTH.card_left` (`i32` at byte 56)","and either `x` is not 0 and greater than `AUTH.card_left` (`i32` at byte 56)")
# 13-2
sub('STANDIN-151',"once for the account and the block.","once for the account and the block. Where `R` is 13 or higher, a join or the settling between numbers (`LIFE-166`) that moved an amount into or out of the block adds 1 as well although no report is missing, so that with extending requests this count is no sign of a lost report.")
sub('STANDIN-162',"(VS11).","(VS11). Where an extending request stands in the block, this holds the engine's count to the rule and says nothing of a lost report.")
f='rules/front-of-path-design.md'
txt(f,"| 32 | 8 | `secondary_value`, record bytes 32 to 39, which are zero |\n","| 32 | 8 | `secondary_value`, record bytes 32 to 39, which are zero |\n| 40 | 3 | only from version 13 on, and only where one of them is not zero: `kind` and `first`, record bytes 97 to 99 |\n")
txt(f,"| `kind`, `first` (version 13) | the value stays correct. An estimate can be made a final request and the other way round, and an extending request can name another one (`approval-kinds-design.md` §13) |\n","")
txt(f,"| account, request number, merchant, amount, mode, authentication | the value","| account, request number, merchant, amount, mode, authentication, and from version 13 on `kind` and `first` | the value")
txt(f,"over the 40 bytes of §4;","over the message of §4;")
k='rules/approval-kinds-design.md'
txt(k,"**The evidence value does not cover the mark.** Its message is that of `front-of-path-design.md` §4 and has neither `kind` nor `first`. Whoever can change a request on its way can therefore turn an estimate into a final request, and the proof stays good (§17).","**The evidence value covers the mark.** `kind` and `first` stand behind the 40 bytes of the message (`front-of-path-design.md` §4) wherever one of them is not 0 (`FRONT-012`), so whoever turns an estimate into a final request on its way, or the other way round, or lets an extending request name another one, makes the proof wrong. A request without kind and `first` has the message of 40 bytes that it has at version 12, and the same value (`LIFE-138`).")
txt(k,"6. Whether the comparison at the end of a block of stand-in should take the amounts of the records and not `request_amount`. It takes `request_amount`, so a join of an approval of the block with one outside it, or one that is not compared, shows as a break (`WORLD.standin_breaks`).\n7. Whether a late answer (version 17) to an extending request for 0 should be accepted. It is dead-lettered for its amount.\n8. Whether the evidence value should cover `kind` and `first`.","""6. Where the comparison at the end of a block of stand-in (`STANDIN-151`) gets the recorded amounts of the approvals from. It should take them: it takes `request_amount`, so an extension of more than 0 that joined an approval outside its block shows as a break, and `WORLD.standin_breaks` is no sign of a lost report where requests are extended. No field has the amount after the join. What each way costs:

   | Way | Price |
   |---|---|
   | The recorded amount stays on the slot | 4 bytes of APPROVAL for each approval. None are free: 32 to 43 are held or used by other versions |
   | The sum of what joins and settlings have moved into and out of the open block, kept for the account | 4 bytes of AUTH or LEDGER, which are not free either, and a rule for each place that moves an amount |
   | Only the number of approvals is compared where the block has an extending request | No byte. A report that names a wrong amount, or comes for 0, is then not seen in such a block |
   | As it stands | No byte and no rule. Every extension for more than 0 that the network approves and that joins outside its block adds 1 |""")
txt(k,"A block that ends compares the network's sum with the `request_amount` of the approvals of the block, and a join or the settling between numbers has changed these (§17) |","A block that ends compares the network's sum with the `request_amount` of the approvals of the block, and a join or the settling between numbers has changed these (§17). A late answer to an extension for 0 is accepted (`LIFE-218`). It is a yes like any other, except on an account that stands over its limit at that moment: there it is a late no (`STANDIN-129`), although the same answer in time would be a yes (`LIFE-154`). No money hangs on the difference. The network's approval stands, and the extension joins with its report |")
txt(k,"and `card_left` follows the use of each marked one, so between two marked approvals it moves nothing |","and `card_left` follows the use of each marked one, so between two marked approvals it moves nothing. An extension for 0 uses nothing and is not declined for a `card_left` below 0 (`ENTRY-017`) |")
txt(k,"An extending request that this step confirmed and that is `SERVED` without having joined gets","""**A number that joined can still have a posting.** The source lets every clearing of a purchase name its first number. A merchant that clears the extension under the extension's own number instead has it posted there: of an estimate of 15,000 under number 0 and an extension of 10,000 under number 1, cleared with 15,000 and 10,000 each under its own number, number 1 is `SERVED` with 10,000 `posted` and the flags 6. Refunds and disputes meet by number (`disputes-design.md` §13.1), so a refund of 25,000 that names number 0 and a dispute of 10,000 about number 1 are not seen as one: both are credited in full, 35,000 for a purchase of 25,000.

An extending request that this step confirmed and that is `SERVED` without having joined gets""")
save()
