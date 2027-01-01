import re
E='/tmp/claude-1000/s/932045526554/scratchpad/join/line16/docs/intent/gym/card-year/engine/'
def load(f): return open(E+f,encoding='utf-8').read()
d,s=load('engine-design.md'),load('engine-specs.md')
m=re.search(r'\n## 20\. The Version with a Second Rate.*\Z',d,re.S); sec=m[0].rstrip('\n'); d=d[:m.start()].rstrip('\n')+'\n'
def sub(a,b,n=1):
    global sec
    assert sec.count(a)==n,(sec.count(a),a[:90]); sec=sec.replace(a,b)
sub('## 20. The Version with a Second Rate\n\nA second rate is the rules of `../rules/second-rate-design.md`. They are rules version 16, and `OFFERS` is its run parameter.','## 20. Rules Version 16\n\nRules version 16 is that of `../rules/second-rate-design.md`, and `OFFERS` is its run parameter.')
sub('are those of version 8, and nothing is asked','are those of version 15, and nothing is asked')
sub('what they do at `R = 8` (','what they do at `R = 15` (')
sub('// consts, for rules version 16 and higher','// consts, for rules version 16 and higher')
sub('{ /* those of version 8 */ RateOffer }','{ /* those of version 15 */ RateOffer }'); sub('{ /* those of version 8 */ Offer, OfferStatement }','{ /* those of version 15 */ Offer, OfferStatement }')
sub('/* 1, 2, 4 */ pub const IN_OFFER','/* those of §11 */ pub const IN_OFFER')
sub('The other codes are those of version 8.','The other codes are those of version 15, and from version 17 on those of that version.')
sub('Both lie behind the approvals, so','Both lie behind the HISTORY slots, so')
sub('Under a manifest that names it every','Under a manifest that names 16 every')
sub('a table of version 8 has no slot for an offer, and a year cannot grow one in the middle.','a table of version 15 has no slot for an offer, and a year cannot grow one in the middle.')
sub('has the size and the image of version 8.','has the size and the image of version 15.')
sub('- **Damaged tables**','- **Refunds and take-backs** of a step find their balance before the offer is taken in (`../rules/second-rate-design.md` §6.10).\n- **Disputes and returned payments beside an offer** have no rules (`../rules/second-rate-design.md` §12). No line says what settlement leaves for such an account.\n- **Damaged tables**')
print(re.findall(r'.*version 8.*|.*`R = 8`.*',sec))
i=d.index('\n## 21. Stand-In Completed'); d=d[:i].rstrip('\n')+'\n'+sec+'\n'+d[i:]
def line(i,*pairs):
    global s
    m=re.search(rf'(?m)^- \[ \] \*\*NC-GYM-CARD-ENGINE-{i}\*\* .*$',s); t=m[0]
    for a,b in pairs:
        assert t.count(a)==1,(i,t.count(a),a); t=t.replace(a,b)
    s=s[:m.start()]+t+s[m.end():]
V=('`R` is 15 or 16,','`R` is 15, and where `R` is 16 and `OFFERS` is 0,')
line('TICK-181',V); line('TICK-182',V)
line('OPS-272',('`R` is 14 to 16,','`R` is 14,')); s=s.replace('Its counterpart where `R` is 14 to 16 |','Its counterpart where `R` is 14 |')
line('TICK-161',('`R` is 14 to 16,','`R` is 14,')); line('TICK-162',('`R` is 14 to 16,','`R` is 14,'))
line('OPS-335',('`1 + A × (2 + C + N)`','the `slot_count` of `RULES-PAY-008`'),('at `R` = 8','at `R` = 15'),('Where `OFFERS` is 1','Where `R` is 16 and `OFFERS` is 1'))
line('TICK-201',('Where `OFFERS` is 1','Where `R` is 16 and `OFFERS` is 1'),('TICK-071','TICK-181'))
line('TICK-202',('Where `OFFERS` is 1','Where `R` is 16 and `OFFERS` is 1'),('at `R` = 8 (`NC-GYM-CARD-ENGINE-TICK-072`)','at `R` = 15 (`NC-GYM-CARD-ENGINE-TICK-182`)'))
line('TICK-203',('at `R` = 8','at `R` = 15'))
line('RUN-421',('of rules version 16,','of rules version 16 or higher,'))
line('RUN-422',('with `R` 16 and','with `R` 16 or higher and'),('`1 + A × (2 + C + N) + OFFERS × A × (1 + C)`','`1 + A × (2 + C + N + F + D + Y) + A × (PLACES + 25) + OFFERS × A × (1 + C)`'))
line('RUN-423',('as at rules version 8 for every lower id, where `OFFERS` is 1, and as at rules version 8 for every id where it is not','as at rules version 15 for every lower id, where `OFFERS` is 1, and as at rules version 15 for every id where it is not'))
line('RUN-424',('at rules version 8','at rules version 15')); line('RUN-425',('at rules version 8','at rules version 15'))
line('OPS-305',('`R` is 15 or 16','`R` is 15'))
line('RUN-404',('at rules version 15, `None`','at rules version 15 and higher, `None`'))
line('OPS-352',('at `R` = 15','at `R` = 16')); line('OPS-360',('at `R` = 15','at `R` = 16'))
line('TICK-221',('the documents that `NC-GYM-CARD-ENGINE-TICK-181` names for `R` = 15','the documents that `NC-GYM-CARD-ENGINE-TICK-181` and, where `OFFERS` is 1, `NC-GYM-CARD-ENGINE-TICK-201` name for `R` = 16'))
line('TICK-223',('`NC-GYM-CARD-ENGINE-TICK-182` names for `R` = 15','`NC-GYM-CARD-ENGINE-TICK-182` and, where `OFFERS` is 1, `NC-GYM-CARD-ENGINE-TICK-202` name for `R` = 16'))
line('TICK-224',('at `R` = 15','at `R` = 16')); line('SETTLE-266',('at `R` = 15','at `R` = 16')); line('RUN-449',('with `R` = 15','with `R` = 16'))
open(E+'engine-design.md','w',encoding='utf-8').write(d); open(E+'engine-specs.md','w',encoding='utf-8').write(s)
s=load('engine-specs.md')
a='below the `slot_count` of `RULES-PAY-008` the slot'; assert s.count(a)==1
s=s.replace(a,'below `BASE + A × (PLACES + 25)` (`NC-GYM-CARD-RULES-PAY-008`) the slot')
m=re.search(r'\n## A second rate\n.*?(?=\n## |\Z)',s,re.S); sec=m[0].rstrip('\n'); s=s[:m.start()].rstrip('\n')+'\n'+s[m.end():]
sec=sec.replace('## A second rate','## Rules version 16: a second rate',1)
i=s.index('\n## Rules version 15: '); j=s.index('\n## ',i+5); s=s[:j].rstrip('\n')+'\n'+sec+'\n'+s[j:]
open(E+'engine-specs.md','w',encoding='utf-8').write(s)

d=load('engine-design.md'); a='pub const RULES_VERSIONS: [u32; 18] = [1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 20, 21];'; assert d.count(a)==2
open(E+'engine-design.md','w',encoding='utf-8').write(d.replace(a,a.replace('18]','19]')))
