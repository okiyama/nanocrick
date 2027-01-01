import re
D='docs/intent/gym/card-year/'
R=re.compile(r'<<<<<<< [^\n]*\n(.*?)\|\|\|\|\|\|\| [^\n]*\n(.*?)=======\n(.*?)>>>>>>> [^\n]*\n',re.S)
bad=[0]
V=re.compile(r'\b17,? (or|and|nor) 20\b(?!,? (?:and|or) 21)')
def a21(t): return V.sub(lambda m:'17, 20 '+m[1]+' 21',t)
def run(f,ed,lists=True):
    n=[-1]
    def r(m):
        n[0]+=1; o=m[1] if n[0] not in ed.get('theirs',()) else m[3]
        if lists and n[0] not in ed.get('theirs',()): o=a21(o)
        for a,b in ed.get(n[0],[]):
            if o.count(a)!=1: bad[0]+=1; print('!!',f,n[0],o.count(a),a[:100])
            o=o.replace(a,b)
        return o
    s=open(f,encoding='utf-8').read(); s=R.sub(r,s); open(f,'w',encoding='utf-8').write(s); print(f,n[0]+1)
run(D+'engine/engine-specs.md',{0:[('Where a line holds','Where a line holds')] if 0 else [('A line that names no value of `R` holds for all eleven.','A line that names no value of `R` holds for all fourteen.')]})
run(D+'engine/engine-design.md',{0:[('what version 20 adds in §24.4.','what version 20 adds in §24.4; version 21 adds no kind.')]})
run(D+'rules/rules-design.md',{0:[('`entry-limits-design.md` (rules version 20, limits by entry method, and giving back to a virtual card)','`entry-limits-design.md` (rules version 20, limits by entry method, and giving back to a virtual card), `card-numbers-design.md` (rules version 21, card numbers resolved in front of the engine)')],
 1:[('"version 17" every run with `R >= 17`, and "version 20" every run with `R >= 20`.','"version 17" every run with `R >= 17`, "version 20" every run with `R >= 20`, and "version 21" every run with `R >= 21`.')],
 2:[('those of version 20 in `entry-limits-examples.md` and `entry-limits-waiting-examples.md`.','those of version 20 in `entry-limits-examples.md` and `entry-limits-waiting-examples.md`, those of version 21 in `card-numbers-examples.md`.')],
 4:[('20, with these, limits by entry method and giving back to a virtual card |','20, with these, limits by entry method and giving back to a virtual card; 21, with these and card numbers resolved in front of the engine |')],
 5:[('| Card numbers, resolved in front of the intake; an account that changes its number |','| An account that changes its number |'),('which leaves both of these to later areas (§12 there) |','and version 21 never replaces a number (`card-numbers-design.md` §14) |')]})
run(D+'rules/tokens-specs.md',{0:[('One that says "is 12 to 19" has its counterpart in `entry-limits-specs.md`.','One that says "is 12 to 19" has its counterpart in `entry-limits-specs.md`. One that says "is 12 to 20" has its counterpart for version 21 in `card-numbers-specs.md`, and there every line that speaks of an authorization leg speaks of the resolved record.')]})
run(D+'proof/proof-design.md',{0:[('|12|17|20`','|12|17|20|21`')]})
run(D+'world/world-specs.md',{1:[('§25.1 or §28.1 the broken','§25.1, §28.1 or §29.1 the broken')],
 3:[('and W37 where it is 17, 20 or 21, that','W37 where it is 17, 20 or 21, and W40 where it is 21, that')],
 4:[('13 at version 12, 18 at versions 17, 20 and 21)','13 at version 12, 18 at versions 17, 20 and 21)')]})
run(D+'world/world-design.md',{0:[('**Thirteen rules versions.**','**Fourteen rules versions.**'),('version 17, in which an issuer\'s answer that comes late is a record, and version 20, in which a request without proof meets limits of its entry method (','version 17, in which an issuer\'s answer that comes late is a record, version 20, in which a request without proof meets limits of its entry method, and version 21, in which a request names a number and no account ('),
  ('and the set `limited` a version 20 world.','the set `limited` a version 20 world and the set `resolved` a version 21 world (§29.2).'),('and "version 3" to "version 17" likewise','and "version 3" to "version 21" likewise')],
 1:[('version 17 stream, version 20 stream |','version 17 stream, version 20 stream, version 21 stream |'),('17, 20 or 21; 20. *Version 1 parameters* to *version 20 parameters*','17, 20 or 21; 20 or 21; 21. *Version 1 parameters* to *version 21 parameters*')],
 2:[('and 40 and 41, of version 20 worlds only, in §28.3;','40 and 41, of version 20 worlds and higher, in §28.3, and 42 and 43, of version 21 worlds only, in §29.3;')],
 3:[('and a version 20 manifest eleven more (§28.4).','a version 20 manifest eleven more (§28.4), and a version 21 manifest two more (§29.4).')],
 4:[('§17.1 or §18.1 outside','§17.1, §18.1, §20.1, §25.1, §28.1 or §29.1 outside'),('when `rules_version` is not 20, and the lack of one when it is','when `rules_version` is neither 20 nor 21, and the lack of one when it is one of them;\n- a line of the version 21 additions (§29.4) when `rules_version` is not 21, and the lack of one when it is')],
 17:[('[&str; 130]','[&str; 139]')],
 18:[('all for 20, none','the first 130 for 20, all for 21, none')],
 20:[('one of version 17 without those of §25.1','one of version 17, 20 or 21 without those of §25.1, one of version 20 or 21 without those of §28.1, one of version 21 without that of §29.1')],
 21:[('and the version 17 additions exactly when it is 17','the version 17 additions exactly when it is 17, 20 or 21, the version 20 additions exactly when it is 20 or 21, and the version 21 additions exactly when it is 21 (`NC-GYM-CARD-WORLD-1791`)')]})
run('gym/card-year/third-model/tokens/tokens_docs.py',{0:[('+ 10 + 6)      # and the ten of version 17, the six of version 20','+ 10 + 6 + 9)  # and the ten of version 17, the six of version 20, the nine of version 21')]},False)
print('bad',bad[0])
