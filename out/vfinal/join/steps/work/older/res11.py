import re,subprocess
D='docs/intent/gym/card-year/'
R=re.compile(r'<<<<<<< [^\n]*\n(.*?)\|\|\|\|\|\|\| [^\n]*\n(.*?)=======\n(.*?)>>>>>>> [^\n]*\n',re.S)
bad=[0]
def lst(t):
    t=re.sub(r'\bto 10, 12\b','to 12',t)
    t=re.sub(r'\bto 10 (and|or) 12\b','to 12',t)
    t=re.sub(r'\b10, 12\b(?=,? (?:17|and|or))','10, 11, 12',t)
    t=re.sub(r'\b10 (and|or) 12\b',r'10, 11 \1 12',t)
    return t
def run(f,ed={}):
    n=[-1]
    def r(m):
        n[0]+=1; o=m[1] if n[0] not in ed.get('theirs',()) else m[3]
        for a,b in ed.get(n[0],[]):
            if o.count(a)!=1: bad[0]+=1; print('!!',f,n[0],o.count(a),a[:100])
            o=o.replace(a,b)
        return o
    s=open(D+f,encoding='utf-8').read(); s=R.sub(r,s); open(D+f,'w',encoding='utf-8').write(s); print(f,n[0]+1)
run('rules/rules-specs.md'); run('rules/interest-specs.md')
run('rules/mid-year-rule-specs.md')
run('rules/interest-design.md',{0:[('**Disputes** need two things:','**Disputes** are version 11 (`disputes-design.md`). They take two things from here:'),
 ('Whether it bears interest meanwhile is for that area to say; 1026.54(b)(1) allows interest on an amount that turns out to be owed.','Whether it bears interest meanwhile is said there (§8); 1026.54(b)(1) allows interest on an amount that turns out to be owed.'),
 ('Bit 2 of `STATEMENT.flags` is the lowest free one.','Bit 2 of `STATEMENT.flags` is `IN_DISPUTE`, theirs from that version on.')]})
run('rules/rules-design.md',{0:[('(rules version 10, how a card was presented)','(rules version 10, how a card was presented), `disputes-design.md` (rules version 11, disputes)')],
 1:[('and from version 9 on the money that a merchant sends back. There is no other fee, no refund of a credit balance and no dispute.','from version 9 on the money that a merchant sends back, and from version 11 on disputes between a cardholder and the issuer. There is no other fee and no refund of a credit balance.')],
 2:[('"version 10" every run with `R >= 10`,','"version 10" every run with `R >= 10`, "version 11" every run with `R >= 11`,')],
 3:[('they differ in `APPROVAL.presentation` alone (`front-of-path-design.md` §10).','they differ in `APPROVAL.presentation` alone (`front-of-path-design.md` §10). One with `R = 10` and one with `R = 11` do not differ in a slot that both have, when no record is a claim or a verdict or names a DISPUTE slot (`disputes-design.md` §1).')],
 4:[('in version 9 `1 + A × (2 + C + N + F)`,','in versions 9 and 10 `1 + A × (2 + C + N + F)`, from version 11 on `1 + A × (2 + C + N + F + D)`,')],
 5:[('or, in version 9, 11, or,','or, in version 9, 11, or, in version 11, 9 or 10, or,')],
 6:[('`interest-design.md` §6 in version 8 and `refunds-design.md` §7 in version 9.','`interest-design.md` §6 in version 8, `refunds-design.md` §7 in version 9 and `disputes-design.md` §5 to §10 in version 11.'),
    ('in version 10 the byte of `front-of-path-design.md` §5.3,','in version 10 the byte of `front-of-path-design.md` §5.3, in version 11 bytes `0..27` of a DISPUTE slot,')],
 7:[('those of version 10 in `front-of-path-examples.md`,','those of version 10 in `front-of-path-examples.md`, those of version 11 in `disputes-examples.md` and `disputes-refunds-examples.md`,')],
 8:[('those of the presentation HR-F1 to HR-F13 in `front-of-path-design.md` §12,','those of the presentation HR-F1 to HR-F13 in `front-of-path-design.md` §12, those of disputes HR-D1 to HR-D14 in `disputes-design.md` §14,')],
 9:[('10, with these and the presentation of the card;','10, with these and the presentation of the card; 11, with these and disputes;')],
 10:[('| Disputes | none held; the area sizes its own slots |\n','| The other side of a dispute, between the issuer and the merchant\'s bank | DISPUTE `36..40`; bits 1 to 7 of `marks` (`disputes-design.md` §13) |\n')]})
run('engine/engine-design.md',{1:[('`refunds_per_account` (§13.4).','`refunds_per_account` (§13.4), and version 11 has `D`, the places for disputes of an account, `disputes_per_account` (§15.3).')],
 2:[('what version 9 adds in §13.4,','what version 9 adds in §13.4, what version 11 adds in §15.3,')],
 4:[('from `R = 9` on `F` stands directly after `N` (§13.4).','from `R = 9` on `F` stands directly after `N` (§13.4), and from `R = 11` on `D` directly after the settings of stand-in (§15.3).')]})
run('engine/engine-specs.md',{0:[('A line that names no value of `R` holds for all fourteen.','A line that names no value of `R` holds for all fifteen.')]})
run('proof/proof-design.md',{0:[('|9|10|12|17|20|21`','|9|10|11|12|17|20|21`'),('only version 10 and higher the ten of the presentation (§20.1),','only version 10 and higher the ten of the presentation (§20.1), only version 11 and higher the four of disputes (§21.1),')],
 1:[('those of the presentation, which it knows from version 10 on,','those of the presentation, which it knows from version 10 on, those of disputes, which it knows from version 11 on,')]})
run('proof/proof-specs.md')
run('world/world-specs.md',{1:[('§18.1, §20.1','§18.1, §19.1, §20.1')],5:[('§18.1, §20.1','§18.1, §19.1, §20.1')],
 6:[('W28 where it is 10, 12, 17, 20 or 21,','W28 where it is 10, 11, 12, 17, 20 or 21, W29 and W30 where it is 11, 12, 17, 20 or 21,')]})
run('world/world-design.md',{0:[('and version 10 eleven more, after those (§18.6);','version 10 eleven more, after those (§18.6), and version 11 ten more, after those (§19.5);')],
 1:[('version 10 stream, version 12 stream,','version 10 stream, version 11 stream, version 12 stream,'),('; 12, 17, 20 or 21; 17,','; 11, 12, 17, 20 or 21; 12, 17, 20 or 21; 17,')],
 2:[('§18.1, §20.1','§18.1, §19.1, §20.1')],3:[('§18.1, §20.1','§18.1, §19.1, §20.1')],
 9:[('§18.1, §20.1','§18.1, §19.1, §20.1')],
 14:[('without those of §18.1, one of version 12,','without those of §18.1, one of version 11, 12, 17, 20 or 21 without those of §19.1, one of version 12,')],
 15:[('the version 12 additions exactly when it is 12,','the version 11 additions exactly when it is 11, 12, 17, 20 or 21, the version 12 additions exactly when it is 12,')]})
skip={'rules/entry-limits-specs.md','rules/tokens-design.md'}
import glob
for p in glob.glob(D+'**/*.md',recursive=True):
    if p[len(D):] in skip or '/joined' in p: continue
    s=open(p,encoding='utf-8').read(); t=''.join(x if 'comparison of versions 10 and 12' in x else lst(x) for x in s.splitlines(True))
    if t!=s: open(p,'w',encoding='utf-8').write(t)
print('bad',bad[0])
