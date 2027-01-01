import re
W='/tmp/claude-1000/s/932045526554/scratchpad/join/line16/docs/intent/gym/card-year/proof/'
load=lambda f: open(W+f,encoding='utf-8').read()
d,s=load('proof-design.md'),load('proof-specs.md')
m=re.search(r'\n## 26\. A Second Rate.*?(?=\n## )',d,re.S); sec=m[0].rstrip('\n'); d=d[:m.start()].rstrip('\n')+'\n'+d[m.end():]
def sub(a,b,n=1):
    global sec
    assert sec.count(a)==n,('§26',sec.count(a),a[:100]); sec=sec.replace(a,b)
def des(a,b,n=1):
    global d
    assert d.count(a)==n,('design',d.count(a),a[:100]); d=d.replace(a,b)
sub('## 26. A Second Rate and the Division of Payments','## 26. Rules Version 16: A Second Rate and the Division of Payments')
sub('of a version-8 stream or image','of a version-15 stream or image')
sub('which are usage errors at every other version','which are usage errors at every version but 16, 17, 20 and 21')
sub('speaks of the standard balance where one of version 8 speaks of the balance','speaks of the standard balance where one of version 15 speaks of the balance')
sub('the five kinds that version 8 does not have','the five kinds that version 15 does not have')
sub('the comparisons with version 8 (§26.3)','the comparisons with version 15 (§26.3)')
sub('**This version and version 8.** The suite runs the records of `interest` at version 8 and at version 16, once with each value of `OFFERS`. With 0 the two tables are equal, with 1 up to the last APPROVAL slot,','**This version and version 15.** The suite runs the records of `interest` at version 15, as §25.3 makes them, and at version 16, once with each value of `OFFERS`. With 0 the two tables are equal, with 1 up to the last HISTORY slot,')
sub('**The division cent by cent** (','**Beside refunds, estimates and a silent issuer.** The examples RO1 to RO8 of `../rules/versions-together-examples.md` are run like the other cases in which versions meet (§17.3; `NC-GYM-CARD-PROOF-1511`), RO8 once version 17 is there.\n\n**The division cent by cent** (')
sub('1. Each posted part, late fee','1. Each posted part, late fee')
sub('3. What is left on each balance','3. A refund takes off cents of its balance, first those of the last statement as its `new_part` says, and the cents that payments had placed there go on to what is open.\n4. What is left on each balance')
sub('for a run directory; VI5 is not evaluated there (','for a run directory; VI5 and VY9 are not evaluated for an account with an offer (')
sub('V2, V3, V8, V13, V18, V19, VP2, VP8 and VI2 have another form','V2, V3, V8, V13, V18, V19, VP2, VP8, VI2 and VY7 have another form')
sub('What cannot be judged is named as skipped (`NC-GYM-CARD-PROOF-2146`).','What cannot be judged is named as skipped (`NC-GYM-CARD-PROOF-2146`), and so is an account whose offer has run beside a dispute or a payment that came back (`NC-GYM-CARD-PROOF-2175`).')
sub('and a stream at version 8 does not.','and a stream without offers does not.')
sub('| — | Offers that are redrawn,','| — | What an account with an offer owes after a dispute or a payment that comes back | **No rule says it** (`../rules/second-rate-design.md` §12). No generated stream has such an account |\n| — | The division where a refund has taken goods of an offer back | **In part**: the examples RO1 to RO6. `offers` has no refund |\n| — | Offers that are redrawn,')
print('left:',[x[:150] for x in re.findall(r'[^\n]*version.8[^\n]*',sec)])
i=d.index('\n## 27. Stand-In Completed'); d=d[:i].rstrip('\n')+'\n'+sec+'\n'+d[i:]
m=re.search(r'\n## References\n.*?(?=\n## |\Z)',d,re.S); ref=m[0].rstrip('\n'); d=d[:m.start()].rstrip('\n')+'\n'+d[m.end():]; d=d.rstrip('\n')+'\n'+ref+'\n'
des('`returns` at rules version 15: another 4 (§25.7), `limited`','`returns` at rules version 15: another 4 (§25.7), `offers` at rules version 16: another 4 (§26.7), `limited`')
des('another 4 (§31.8). That makes 80.','another 4 (§31.8). That makes 84.')
des('1, 2, 5 to 15, 20 and 21','1, 2, 5 to 16, 20 and 21',2)
des('CD1 to CD9 and PB1 to PB8 are run','CD1 to CD9, PB1 to PB8 and RO1 to RO8 are run')
m=re.search(r'\n## 21\. A second rate\n.*?(?=\n## |\Z)',s,re.S); ss=m[0].rstrip('\n'); s=s[:m.start()].rstrip('\n')+'\n'+s[m.end():]
ss=ss.replace('## 21. A second rate','## Rules version 16: a second rate',1)
i=s.index('\n## Stand-in completed (rules version 17)'); s=s[:i].rstrip('\n')+'\n'+ss+'\n'+s[i:]
def line(i,*pairs):
    global s
    m=re.search(rf'(?m)^- \[.\] \*\*NC-GYM-CARD-PROOF-{i}\*\* .*$',s); t=m[0]
    for a,b in pairs:
        assert t.count(a)==1,(i,t.count(a),a); t=t.replace(a,b)
    s=s[:m.start()]+t+s[m.end():]
def after(i,*new):
    global s
    m=re.search(rf'(?m)^- \[.\] \*\*NC-GYM-CARD-PROOF-{i}\*\* .*$',s); s=s[:m.end()]+''.join('\n- [ ] **NC-GYM-CARD-PROOF-%s** — %s'%x for x in new)+s[m.end():]
line(1511,('13, 14, 15, 16 or 17 of','13, 14, 15, 16 or 17 of'),('CD1 to CD9 or PB1 to PB8','CD1 to CD9, PB1 to PB8 or RO1 to RO8'))
line(2122,('another rules version than 16,','another rules version than 16, 17, 20 and 21,'))
line(2123,('§2.5 to §2.7, §15.1, §16.1 and §24.1','§2.5 to §2.8, §15.1, §16.1, §17.1, §18.1, §19.1, §20.1, §21.1, §22.1, §23.1 and §24.1'))
line(2143,(', and not evaluate VI5.',', and evaluate neither VI5 nor VY9 for an account whose OFFER slot has state 1 or 2.'))
line(2145,('VP2, VP8 and VI2 in','VP2, VP8, VI2 and VY7 in'),('`NC-GYM-CARD-RULES-OFFER-093` to `NC-GYM-CARD-RULES-OFFER-099` give','`NC-GYM-CARD-RULES-OFFER-093` to `NC-GYM-CARD-RULES-OFFER-099` and `NC-GYM-CARD-RULES-OFFER-136` give'))
after(2146,(2175,'Where the manifest gives `offers_per_account` 1, if an account has an OFFER slot in state 1 or 2 and a DISPUTE slot that is in use or a PAYMENT slot of a payment that came back, then the output of the invariant checker shall name the invariants of `NC-GYM-CARD-RULES-OFFER-134` as skipped for that account.'))
line(2150,('for `R = 8`','for `R` = 15'))
line(2162,('at rules version 8, at rules version 16','at rules version 15, made as `NC-GYM-CARD-PROOF-2084` makes them, at rules version 16'))
line(2167,('of rules version 16,','of rules version 16,'))
line(2174,('print as the last two entries of the line `flags` the names `AFTER_END` and `IN_OFFER`, each','print on the line `flags`, in the order of their bits, the names `AFTER_END` and `IN_OFFER` too, each'))
line(2216,('at rules version 15 with `outage_permille` and `answer_slow_permille` 0','at rules version 16 with `outage_permille`, `answer_slow_permille` and `offers_per_account` 0'))
q='is a line of the manifest of that version alone ('; assert s.count(q)==1; s=s.replace(q,'is a line of the manifest of versions 16, 17, 20 and 21 (')
open(W+'proof-design.md','w',encoding='utf-8').write(d); open(W+'proof-specs.md','w',encoding='utf-8').write(s)
