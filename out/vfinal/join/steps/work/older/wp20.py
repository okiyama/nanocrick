import re,sys
sys.path.insert(0,'/tmp/claude-1000/s/932045526554/scratchpad/join')
from subs import *
import subs
P,PS='proof/proof-design.md','proof/proof-specs.md'
l=lambda i,a,b: line(PS,'PROOF-%d'%i,a,b)
l(2193,'directly after the entry of `DECLINED_CONTROL`','directly after the entry of `DECLINED_CONTROL` or, at rules version 20, of `DECLINED_ENTRY`')
l(2229,'for a stream of rules version 17,','for a stream of rules version 17 or 20,')
l(2393,'§2.4 to §2.8, §18.1 and §20.1 there','§2.4 to §2.8, §15.1, §16.1, §17.1, §18.1, §20.1 and §25.1 there')
l(2394,'between the entries of `DECLINED_CONTROL` and `UNLOGGED`','directly after the entry of `DECLINED_CONTROL`')
l(2395,'after the line `credentials` one line `entry`','after the line `blocks` one line `entry`')
l(2400,'that names every mutation kind the world leaf offers for rules version 20 with the count 1, under mutation seed 1','that names each of the kinds 1 to 64, 95 to 105, 116 to 124, 164 to 173 and 188 to 193 of the world leaf with the count 1, under mutation seed 1')
l(2416,'out of reach at rules version 20, at rules version 12, and','out of reach at rules version 20, at rules version 17, and')
l(2417,'1000 at rules version 12, and','1000 at rules version 17, and')
l(2418,'`presented` at rules version 12 and','`presented` at rules version 17 and')
l(2427,'and VS5, VF2 and VF4 in the form that `../rules/tokens-design.md` §8 gives them.','and every other invariant that it evaluates in the form that it has at rules version 17.')
t=open(subs.D+PS).read()
a='A line above that says "where the rules version is 10 or higher", or 12, holds at 20 as well. `NC-GYM-CARD-PROOF-1847` ends at version 19, and its counterpart is `NC-GYM-CARD-PROOF-2427`.'
b='A line above that says "where the rules version is 17 or higher", or the same of a lower version, holds at 20 as well.'
assert t.count(a)==1; open(subs.D+PS,'w').write(t.replace(a,b))
sub(P,('**Versions 12, 17 and 20.** Without a late request','**Versions 12 and 17.** Without a late request'),
 ('What this document says of a version-12 stream or image holds for one of version 20 as well,','What this document says of a version-17 stream or image holds for one of version 20 as well,'),
 ('between `DECLINED_CONTROL` and `UNLOGGED` (`NC-GYM-CARD-PROOF-2394`), and after the line `credentials` one line `entry`','between `DECLINED_CONTROL` and `STANDIN_CONFIRMED` (`NC-GYM-CARD-PROOF-2394`), and after the line `blocks` one line `entry`'),
 ('- A statement line is that of version 12.\n- Version 20 is','- A statement line is that of version 17.\n- Version 20 is'),
 ('| `limited` with every mutation kind of version 20 (`mutation_kinds(20)`) applied once (`NC-GYM-CARD-PROOF-2400`) |','| `limited` with the mutation kinds 1 to 64, 95 to 105, 116 to 124, 164 to 173 and 188 to 193 once each (`NC-GYM-CARD-PROOF-2400`). The others need a part, a reversal, a refund or interest, and this set has none |'),
 ('each of the six that version 12 does not have,','each of the six that version 17 does not have,'),
 ('the entry cases and the comparisons of versions 12 and 20 (§30.3)','the entry cases and the comparisons of versions 17 and 20 (§30.3)'),
 ('`../rules/entry-limits-waiting-examples.md` has no case.','`../rules/entry-limits-waiting-examples.md` has no case yet.'),
 ('**Versions 12 and 20.** Two comparisons,','**Versions 17 and 20.** Two comparisons,'),
 ('a run without the limits is a run of version 12, the second','a run without the limits is a run of version 17, the second'),
 ('in which every purchase proves itself, or is refused, does not notice them','in which every purchase proves itself, or is a dead letter, does not notice them'),
 ('V13, VF1, VF3, VT1, VT3 and VT6 have another form at version 20 (`NC-GYM-CARD-PROOF-2427`).','V13, VF1, VF3, VT1, VT3 and VT6 have another form at version 20, and all others that of version 17 (`NC-GYM-CARD-PROOF-2427`).'),
 ('gives what version 12 gives when the limits are off','gives what version 17 gives when the limits are off'),
 ('both comparisons with version 12; the single steps','both comparisons with version 17; the single steps'),
 ('| — | Version 20 with reversals or with clearing in parts | **Not attacked**: neither is in this tree |','| — | A virtual card gets the right amount back for a part and for a reversal | **Not attacked**: no named set has a virtual card beside one of the two. `../rules/entry-limits-waiting-examples.md` has the cases that wait |\n| — | A block of stand-in goes on and ends as at version 17 when the entry limits refuse a request in it | **Not attacked** by a case of its own. `limited` has blocks and refusals, and nothing counts where they meet |'),
 ('| A request refused for its presentation may have any number | E36 |\n',''),
 ('The oracle accepts `R = 20` with the parameters of version 12 and the five','The oracle accepts `R = 20` with the parameters of version 17 and the five'),
 ('| **The second comparison with version 12** |','| **The second comparison with version 17** |'),
)
print('bad',subs.bad)
