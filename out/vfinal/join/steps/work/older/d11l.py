import sys; sys.path.insert(0,'/tmp/claude-1000/s/932045526554/scratchpad/join')
from ed import *
sub('DISP-152',"give for them (DV11)","give for them; but a claim may have the `state` 7 where `AUTH.status` of its account was 0 at the earlier barrier, and 8 where its `reason` is 1 or 3 and the bit `part` of `APPROVAL.parts` was clear there (DV11)")
f='rules/disputes-examples.md'
txt(f,"LEDGER at the end: `posted_balance` 100,000 @@\n","LEDGER at the end: `posted_balance` 100,000, `past_due` 0, `cycle_late_fee` 0, `grace` 0, `interest_sum` 40,000.\n\nWhen the TICK of 3 January takes the claim in, part 0 alone has come, so the bit of part 1 is clear and the claim ends in state 8. The part comes a minute later and the CHECKPOINT after it. The image shows a part that is there and a claim that was refused because it was not. The table of 2 January, on which the claim was judged, has the bit clear, and DV11 reports nothing. The step of 4 January posts the 40,000, and they stand in the sum of the free cycle for one day. The claim can be made again in another place.\n")
txt(f,"`grace` 0, `interest_sum` 0.\n\n## E96:","`grace` 0, `interest_sum` 0.\n\nThe TICK of 3 January finds the account not open and refuses the claim. The opening comes a minute later and the CHECKPOINT after it, so the image shows an open account beside a claim that was refused because it was not open. At the barrier of 2 January `status` was 0, and DV11 reports nothing.\n\n## E96:")
txt(f,"| E90 | where the judging begins for a payment that was not credited |","| E90 | where the judging begins for a payment that was not credited |\n| E95, E96 | a claim that is refused for what comes right after its step |")
f='rules/disputes-design.md'
txt(f,"with their `turn` and `beside` |\n","with their `turn` and `beside`. A refusal because the account was not open or the part not there is right where the earlier table says so |\n")
txt(f,"and a dispute that has ended no longer says what it was when a claim met it.","and a dispute that has ended no longer says what it was when a claim met it. The later table can also show too much: an account is opened, or a part arrives, after the TICK that refused a claim for want of it and before the CHECKPOINT (E95, E96). So for these two refusals DV11 takes the earlier table. It lets one wrong program pass: one that refuses a claim although the account was opened, or the part came, between the earlier barrier and the TICK. A comparison with a second program finds it.")
f='proof/proof-design.md'
txt(f,"so the suite has **89 dispute streams**","so the suite has **91 dispute streams**")
txt(f,"| E94, 4 Feb | its ingress | slot 25 `credited_on` 32 | DV7, VI5 |","| E94, 4 Feb | its ingress | slot 25 `credited_on` 32 | DV7, VI5 |\n| E95, 3 Jan 00:02 | 2 Jan and its ingress | slot 23 `state` 9 | DV11 |\n| E96, 3 Jan 00:02 | 2 Jan and its ingress | slot 23 `state` 7 | DV11 |")
sub('PROOF-1775',"89 dispute streams","91 dispute streams")
save()
