import sys,re; sys.path.insert(0,'..')
from ed import *; from ed import T,D
S='proof/proof-specs.md'; W='proof/proof-design.md'
p=lambda n:'PROOF-%03d'%n
R=lambda n:f'`NC-GYM-CARD-PROOF-{n}`'
SEC='§2.4 to §2.8, §15.1, §16.1, §17.1, §18.1, §19.1, §20.1 and §21.1'
sub(p(1882),'§2.5 to §2.7, §15.1 and §21.1',SEC)
sub(p(1883),'have another rules version than 13,','have a lower rules version than 13,')
for n in (1885,1932): sub(p(n),'manifest is 13,','manifest is 13 or higher,')
for n in (1886,1919,1920,1931): sub(p(n),'is 7 or lower','is 12 or lower')
sub(p(1887),'at rules version 7 for a statement slot with the same bytes and a manifest with the same fee amounts','at rules version 12 for a statement slot with the same bytes and a manifest with the same other parameters')
sub(p(1890),'offers for rules version 13 with the count 1','offers for rules version 13 and that has a target in it, with the count 1')
sub(p(1906),'values that it accepts for `R = 7`','values that it accepts for `R = 12`')
sub(p(1907),'the records of `parts` and of `hostile-parts` at rules version 7 and at','the records of `credentialed` and of `hostile-credentialed` at rules version 12 and at')
sub(p(1910),'the bytes 0, 2 to 15 and 44 to 45','the bytes 0 to 15 and 44 to 45')
for n in (1912,1913,1914,1915,1916,1917,1933): sub(p(n),'manifest is 13,','manifest is 13 or higher,')
sub(p(1916),'V29, V30, VP2 and VP6 in','V29, V30, VS2, VS4, VP2 and VP6 in')
sub(p(1928),'visits at rules version 7','visits at rules version 12')
sub(p(2233),'§18.1, §19.1 and §20.1 that','§18.1, §19.1, §20.1 and §21.1 that'); sub(p(2393),'§20.1 and §25.1 there','§20.1, §21.1 and §25.1 there')
sub(p(2216),'at rules version 12 with','at rules version 13 with'); sub(p(2228),'accepts for `R = 12`','accepts for `R = 13`')
txt(S,'## 18. Estimates and extending requests (rules version 13)','## Rules version 13: estimates and extending requests')
t=T[D+S]; i=t.index('## Rules version 13: '); blk=t[i:].rstrip('\n')+'\n\n'; t=t[:i].rstrip('\n')+'\n'; j=t.index('## Stand-in completed (rules version 17)'); T[D+S]=t[:j]+blk+t[j:]

t=T[D+W]; i=t.index('## 23. Rules Version 13'); k=t.index('## References',i); blk=t[i:k].rstrip('\n')+'\n\n'; t=t[:i]+t[k:]
def b(a,c,n=1):
    global blk
    if blk.count(a)!=n: ERR.append(('blk',blk.count(a),a[:80]))
    blk=blk.replace(a,c)
b('of a version-7 stream or image','of a version-12 stream or image')
b(' There is no version 6 and none from 8 to 12: every command refuses them like any other unknown number.','')
b('which are usage errors at every other version','which are usage errors at every lower version')
b('A statement line is that of version 7 (','A statement line is that of version 12 (')
b('with every mutation kind of version 13 (`mutation_kinds(13)`) applied once','with every mutation kind of version 13 (`mutation_kinds(13)`) that has a target in it applied once')
b('one of the eleven kinds that version 7 does not have','one of the eleven kinds that version 12 does not have')
b('the comparison of versions 7 and 13','the comparison of versions 12 and 13')
b('**Versions 7 and 13.**','**Versions 12 and 13.**'); b('The suite runs the records of `parts` and of `hostile-parts` at both','The suite runs the records of `credentialed` and of `hostile-credentialed` at both')
b('V11, V18, V26, V27, V29, V30, VP2 and VP6 have','V11, V18, V26, V27, V29, V30, VS2, VS4, VP2 and VP6 have')
j=t.index('## 27. '); T[D+W]=t[:j]+blk+t[j:]
def x(a,c,n=1): txt(W,a,c,n)
x('have the rules versions 1, 2, 5 to 12.','have the rules versions 1, 2, 5 to 13, 20 and 21.',2)
x('`presented` at rules version 10: another 4 (§20.7), and `credentialed` at rules version 12: another 4 (§22.6).','`presented` at rules version 10: another 4 (§20.7), `disputes` at rules version 11: another 4 (§21.7), `credentialed` at rules version 12: another 4 (§22.6), `stays` at rules version 13: another 4 (§23.7), `limited` at rules version 20: another 4 (§30.6), and `resolved` at rules version 21: another 4 (§31.7). That makes 72.')
x('What this document says of a version-12 stream or image holds for it as well, except as this section says and','What this document says of a version-13 stream or image holds for it as well, except as this section says and')
x('The kinds 65 to 124 are left out: most of them need a part, a reversal, a refund, a forgery or a number,','The kinds 65 to 135 are left out: most of them need a part, a reversal, a refund, a forgery, a number or an estimate,')
x('**Versions 12 and 17.**','**Versions 13 and 17.**'); x('The suite makes `limits` at version 12, without silences and slow answers and with the parts, refunds, forgeries and numbers of the defaults','The suite makes `limits` at version 13, without silences and slow answers and with the parts, refunds, forgeries, numbers and estimates of the defaults')
save()
