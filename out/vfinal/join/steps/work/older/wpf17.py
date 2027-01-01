import re,sys
sys.path.insert(0,'/tmp/claude-1000/s/932045526554/scratchpad/join')
from subs import *
import subs
P,PS,X='proof/proof-design.md','proof/proof-specs.md','rules/stand-in-complete-examples.md'
def lists(f,stop,skip):
    p=subs.D+f; t=open(p).read(); k=t.index(stop); h,r=t[:k],t[k:]; n=0; out=[]
    for l in h.split('\n'):
        if not any(s in l for s in skip):
            for a,b in ((r'\b10 or 12\b(?! or higher)','10, 12 or 17'),(r'\b10 and 12\b','10, 12 and 17')):
                l,c=re.subn(a,b,l); n+=c
        out.append(l)
    open(p,'w').write('\n'.join(out)+r); print(f,n,'lists')
lists(PS,'\n## Stand-in completed (rules version 17)',())
lists(P,'\n## 27. ',('**Not attacked** at version','the comparison of versions 10 and 12','**Versions 10 and 12.**'))
sub(PS,('`--rules-version 10` or `--rules-version 12` is given','`--rules-version 10`, `--rules-version 12` or `--rules-version 17` is given'))
line(PS,'PROOF-1812','have a rules version other than 12,','have a rules version other than 12 and 17,')
line(PS,'PROOF-1847','is 12 or higher','is 12 to 16')
sub(PS,('Where an older line of this file lists rules versions by number and its list ends with 6, 17 is in the list as well: "1, 2, 3, 4, 5 or 6" has 17 beside them, "none of 1, 2, 3, 4, 5 and 6" is none of these and 17. A line that names 6 alone, or that ends at 16, says nothing of 17. The *day settings*',
'''Design: `proof-design.md` §27. A line above that says "where the rules version is 12 or higher", or the same of a lower version, holds at 17 as well. `NC-GYM-CARD-PROOF-1341` to `NC-GYM-CARD-PROOF-1346`, `NC-GYM-CARD-PROOF-1376` and `NC-GYM-CARD-PROOF-1847` end at version 16, and their counterparts are `NC-GYM-CARD-PROOF-2220` to `NC-GYM-CARD-PROOF-2222`. The *day settings*'''))
line(PS,'PROOF-2193','directly after the entry of `STANDIN_DECLINED`','directly after the entry of `DECLINED_CONTROL`')
line(PS,'PROOF-2195','it shall print after the line `advices` one line `blocks`','it shall print after the line `credentials` one line `blocks`')
line(PS,'PROOF-2202','that names every mutation kind the world leaf offers for rules version 17 with the count 1,','that names each of the mutation kinds 1 to 64 and 164 to 173 of `world-design.md` §8.3 and §25.6 with the count 1,')
line(PS,'PROOF-2215','with the default limits of the days 2, 3 and 4, and require','with the default limits of the days 2, 3 and 4 and the presentation that `stand-in-complete-examples.md` gives each request, and require')
line(PS,'PROOF-2215','with the changes of the table at the end of','with the changes of the two tables at the end of')
line(PS,'PROOF-2216','it shall run the records of `limits` at rules version 6 and at rules version 17 with the same other parameters, and require of the pipeline and of the oracle, each by itself, equal sinks and, at every barrier, equal slots.','it shall run the stream that the world leaf makes for `limits` at rules version 12 with `outage_permille` and `answer_slow_permille` 0 and the other settings that `limits` lacks at their defaults, and the same records at rules version 17, and require of the pipeline and of the oracle, each by itself, equal sinks and, at every barrier, equal slots but for the pipeline\'s `WORLD.run_tag`.')
line(PS,'PROOF-2217','is given the records of the example S73 of `stand-in-complete-examples.md`,','is given the records of the example S91 of `stand-in-complete-examples.md`,') if False else None
line(PS,'PROOF-2222','has a flag set, or one whose `response` is 6 has another flag set than `NO_APPROVAL` and `UNREPORTED`.','has a flag set, or one whose `response` is 6 has other `flags` than 0, 1, 5, 32, 33 and 37.')
line(PS,'PROOF-2228','values that it accepts for `R = 6` with','values that it accepts for `R = 12` with')
p=subs.D+PS; t=open(p).read().rstrip('\n'); t+='''
- [ ] **NC-GYM-CARD-PROOF-2232** — When `card-year attack kills` has run a case over a stream of rules version 17, it shall print the counts that NC-GYM-CARD-PROOF-724 names for rules version 17 on lines of their own, marked `rules version 17:`, and count no kill over that stream on the lines of another rules version.
- [ ] **NC-GYM-CARD-PROOF-2233** — Where `--rules-version 17` is given beside a world parameter set of a lower rules version, `card-year generate`, and `card-year run` on a directory without a manifest, shall write for each day setting, and for each setting of `world-design.md` §2.4 to §2.8, §15.1, §16.1, §17.1, §18.1 and §20.1 that the set lacks, that no flag names, the default value of the world leaf into the manifest.
'''
open(p,'w').write(t)
sub(P,
('with the value 6 over any other (`NC-GYM-CARD-PROOF-1325`). Versions 7, 8, 9, 10, 12 and 17 have no changed run either, and no year changes to or from one of them (§17.1, §18.1, §19.1, §20.1, §22.1).','with the value 6 over any other (`NC-GYM-CARD-PROOF-1325`). Versions 7, 8, 9, 10, 12 and 17 have no changed run either, and no year changes to or from one of them (§17.1, §18.1, §19.1, §20.1, §22.1, §27.1).'),
('only as far as §17.5, §18.5, §19.5 and §20.5 say.','only as far as §17.5, §18.5, §19.5, §20.5 and §27.6 say.'),
('What this document says of a version-6 stream or image holds for it as well, except as this section says and as the lines of `proof-specs.md` that end at 16 say.','What this document says of a version-12 stream or image holds for it as well, except as this section says and as the lines of `proof-specs.md` that end at 16 say.'),
('- `--rules-version 17` makes such a stream (`NC-GYM-CARD-PROOF-2191`). The eight','- `--rules-version 17` makes such a stream (`NC-GYM-CARD-PROOF-2191`), and a set of a lower version gets the world leaf\'s defaults for what it lacks (`NC-GYM-CARD-PROOF-2233`). The eight'),
('directly after `STANDIN_DECLINED` (`NC-GYM-CARD-PROOF-2193`)','directly after `DECLINED_CONTROL` (`NC-GYM-CARD-PROOF-2193`)'),
('and one more line after `advices` (`NC-GYM-CARD-PROOF-2195`)','and one more line after `credentials` (`NC-GYM-CARD-PROOF-2195`)'),
('| `standin-days` with every mutation kind of version 17 once, under mutation seed 1 (`NC-GYM-CARD-PROOF-2202`) |','| `standin-days` with the mutation kinds 1 to 64 and 164 to 173 once each, under mutation seed 1 (`NC-GYM-CARD-PROOF-2202`). The other kinds of version 17 need a part, a reversal, a refund, a forgery or a number, or change what an example of their own version shows better |'),
('When one of the three counts is 0 it fails (`NC-GYM-CARD-PROOF-2207`).','When one of the three counts is 0 it fails (`NC-GYM-CARD-PROOF-2207`). It prints its counts of version 17 on lines of their own (`NC-GYM-CARD-PROOF-2232`).'),
('with the changes of the table at the end of `stand-in-complete-examples.md` (`NC-GYM-CARD-PROOF-2215`).','with the changes of the two tables at the end of `stand-in-complete-examples.md` (`NC-GYM-CARD-PROOF-2215`). Each request there reads the chip, since version 10 takes no request that says nothing of the card.'),
('**Versions 6 and 17.** Without a late request, a late answer and a report the two versions give one table and the same sinks, byte for byte. The suite runs the records of `limits` at both','**Versions 12 and 17.** Without a late request, a late answer and a report the two versions give one table and the same sinks, byte for byte but for the run tag. The suite makes `limits` at version 12, without silences and slow answers and with the parts, refunds, forgeries and numbers of the defaults, and runs its records at both'),
('| The limits, their four days and the messages agree','| The comparison at the end of a block is right for approvals that were cleared in parts, taken back or refunded, and for blocks between requests with numbers | Attacked by the simulator\'s years alone. No case and no fixture of this section has one |\n| `card.network` writes nothing for a `LATE_ANSWER` beside `op_scratch[1]`, and `card.issuer` nothing in bytes `56..64` | **Not attacked** by single steps: the records of §22.3 are those of version 12 |\n| The limits, their four days and the messages agree'),
)
sub(X,('no request carries a presentation or a number, and a clearing','no request carries a number, and a clearing'),
("The fields of versions 7 to 12 are not stated,","Every request at version 17 reads the chip and carries the correct value for it (`front-of-path-examples.md`), without which version 10 and later ones refuse it. The fields of versions 7 to 12 are not stated,"),
("**What version 7 adds.** A clearing","**What version 10 asks for.** Each request of the older examples reads the chip here too and carries the correct value for it, but for those that S42 leaves malformed.\n\n**What version 7 adds.** A clearing"),
)
