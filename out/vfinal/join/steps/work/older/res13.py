import re,sys
from w13 import w13
D='line13/docs/intent/gym/card-year/'
RX=re.compile(r'<<<<<<<[^\n]*\n(.*?)\|\|\|\|\|\|\|[^\n]*\n(.*?)=======\n(.*?)>>>>>>>[^\n]*\n',re.S)
class E(Exception): pass
def s(t,subs):
    for a,b in subs:
        if t.count(a)!=1: raise E('%d x %r'%(t.count(a),a[:80]))
        t=t.replace(a,b)
    return t
def L(*subs): return lambda o,b,n: s(w13(o),subs)
def K(*subs): return lambda o,b,n: s(o,subs)      # line as it is
def N(*subs): return lambda o,b,n: s(n,subs)
R={
'rules/approval-life-specs.md':[K(('where there is one.',"where there is one. The lines from `LIFE-131` on are those of rules version 13 and stand in `approval-kinds-specs.md`; a line here that says \"4 to 12\" has its counterpart there.")),N()],
'rules/approval-parts-design.md':[K(('1. Whether an approval should say if its amount is an estimate, with a term of 30 days for one.\n2. Whether a merchant may extend a term, or raise an approval, by a further request.\n3. ','1. '),('4. Whether an issuer','2. Whether an issuer'))],
'rules/approval-parts-specs.md':[lambda o,b,n:o.rstrip('\n')+' The lines from `LIFE-131` on are those of rules version 13 and stand in `approval-kinds-specs.md`; a line here that says "7 to 12" has its counterpart there.\n',K()]+[K(('is 7 to 16,','is 7 to 12,'))]*4,
'rules/mid-year-rule-specs.md':[K()],
'rules/rules-specs.md':[K(),K(),K(('that must be zero and, where the run parameter `R` is 10','that must be zero, for codes 2 and 3 where `R` is 13 or higher a `kind` and a `first` that `LIFE-140` to `LIFE-142` do not name, and, where the run parameter `R` is 10')),K(),K(),K()],
'rules/rules-design.md':[
 L(('tokens and virtual card numbers), ','tokens and virtual card numbers), `approval-kinds-design.md` (rules version 13, estimates and extending requests), ')),
 L(('"version 12" every run with `R >= 12`, ','"version 12" every run with `R >= 12`, "version 13" every run with `R >= 13`, ')),
 L(('32 zero bytes from 32 (`front-of-path-design.md` §2); ','32 zero bytes from 32 (`front-of-path-design.md` §2); in version 13, on the same two, `kind` at 33 and `first` at 34 and 35 (`approval-kinds-design.md` §4); ')),
 L(('`front-of-path-design.md` §2.','`front-of-path-design.md` §2. In version 13 the `kind` and `first` of a request are as `approval-kinds-design.md` §4 says.')),
 L(('no later step changes it, but for the mark `UNREPORTED` of version 17 (`stand-in-complete-design.md` §10).','no later step changes it, but for `UNMATCHED`, which a later step can add from version 13 on (`approval-kinds-design.md` §7), and `UNREPORTED` of version 17 (`stand-in-complete-design.md` §10); no step clears a mark.'),
   ('§7 in version 9 and `disputes-design.md` §5 to §10 in version 11.','§7 in version 9, `disputes-design.md` §5 to §10 in version 11 and `approval-kinds-design.md` §7 in version 13.'),
   ('and in version 12 those that `tokens-design.md` §4.2 and §5.4 name.','in version 12 those that `tokens-design.md` §4.2 and §5.4 name, and in version 13 those that `approval-kinds-design.md` §6 names.')),
 L(('those of version 12 in `tokens-examples.md`,','those of version 12 in `tokens-examples.md`, those of version 13 in `approval-kinds-examples.md`,')),
 L(('HR-T1 to HR-T15 in `tokens-design.md` §13,','HR-T1 to HR-T15 in `tokens-design.md` §13, those of estimates and extending requests HR-K1 to HR-K10 in `approval-kinds-design.md` §14,')),
 L(('tokens and virtual card numbers; 17,','tokens and virtual card numbers; 13, with these, estimates and extending requests; 17,')),
 K(('AUTH `46..48`; APPROVAL `40..48`','AUTH `46..48`; APPROVAL `40..44`'),('payload `32..64` of the authorization legs.','payload `32` and `36..64` of the authorization legs.'))],
'engine/engine-design.md':[lambda o,b,n:o,L(('adds in §16.6,','adds in §16.6, version 13 adds none,')),L(),L()],
'engine/engine-specs.md':[L(('holds for all fifteen','holds for all sixteen')),K(),K(),L(('which approvals are *due*.','which approvals are *due*, and where it is 13 or higher `NC-GYM-CARD-ENGINE-SETTLE-192`.')),K(),K()],
'proof/proof-design.md':[
 L(('of the credentials (§22.1), only','of the credentials (§22.1), only version 13 and higher the eight of estimates and extending requests (§23.1), only'),('of `--rules-version 12` with those of the credentials (§22.1),','of `--rules-version 12` with those of the credentials (§22.1), of `--rules-version 13` with those of estimates and extending requests (§23.1),')),
 L(('of the credentials, which it knows from version 12 on,','of the credentials, which it knows from version 12 on, those of estimates and extending requests, which it knows from version 13 on,')),
 lambda o,b,n: s([l for l in open('line11/docs/intent/gym/card-year/proof/proof-design.md') if l.startswith('The rules leaf defines the invariants V1')][0],[('VT1 to VT7 (§22.4),','VT1 to VT7 (§22.4), from version 13 on VK1 to VK10 (§23.4),'),('`../rules/tokens-design.md` §8,','`../rules/tokens-design.md` §8, `../rules/approval-kinds-design.md` §10,')])],
'proof/proof-specs.md':[K(('are the 56 of','are the 72 of'))],
'world/world-design.md':[
 L(('**Fifteen rules','**Sixteen rules'),('a token or a virtual card number, version 17','a token or a virtual card number, version 13, in which a request can be an estimate and a later one extend it, version 17'),('numbers 13 to 16, 18 and 19','numbers 14 to 16, 18 and 19'),
   ('a version 12 world, the set `standin-days` a version 17 world the set','a version 12 world, the set `stays` a version 13 world, the set `standin-days` a version 17 world, the set')),
 L(('and version 11 ten more, after those (§19.5);','version 11 ten more, after those (§19.5), and version 13 eleven more (§21.5);')),
 lambda o,b,n:o.rstrip('\n')[:-1]+', and for one with `rules_version = 12` beside version 13 of those of §21 and of the digests of `credentialed`.\n',
 L(),L(('§20.1, §25.1','§20.1, §21.1, §25.1')),L(('Eighteen','Twenty')),
 L(('eleven more (§20.4), a version 17','eleven more (§20.4), a version 13 manifest eleven more (§21.3), a version 17')),
 L(('§20.1, §25.1','§20.1, §21.1, §25.1')),L((' and at 9 on to `refund_days_max` (`NC-GYM-CARD-WORLD-796`),',', at 9 on to `refund_days_max` (`NC-GYM-CARD-WORLD-796`) and at 13 on to `estimate_less_permille` (§21.3),')),
 L(('with `rules_version` 12 also 5 to 12, with','with `rules_version` 12 or 13 also 5 to 12, with'),('for version 12 §20.5,','for versions 12 and 13 §20.5,'),('W23 to W31 and W37','W23 to W32 and W37')),
 L(),L(('those of the credentials (§20.7), f','those of the credentials (§20.7), from 13 on those of estimates (§21.6), f')),
 L(),L(),L(),L(),L(('§20.1, §25.1','§20.1, §21.1, §25.1')),L(),L(),L(),L(),
 L(('without those of §20.1, one','without those of §20.1, one of version 13, 17, 20 or 21 without those of §21.1, one')),
 L(('(`NC-GYM-CARD-WORLD-1020`), ','(`NC-GYM-CARD-WORLD-1020`), the version 13 additions exactly when it is 13, 17, 20 or 21, '))],
'world/world-specs.md':[
 L(('*Refund settings* are','*Kind settings* are the eight of §21.1 there, from `estimate_days` to `estimate_less_permille`, which only parameters of rules versions 13, 17, 20 and 21 have. *Refund settings* are')),
 L(('§20.1, §25.1','§20.1, §21.1, §25.1')),L(),L(),L(('§20.1, §25.1','§20.1, §21.1, §25.1')),L(('W31 where it is 12, 13, 17, 20 or 21,','W31 where it is 12, 13, 17, 20 or 21, W32 where it is 13, 17, 20 or 21,')),
 L(('13 at version 12, 18','13 at versions 12 and 13, 18'))],
}
if __name__=='__main__':
    todo={}
    for f,h in R.items():
        t=open(D+f,encoding='utf-8').read(); i=[-1]
        def r(m):
            i[0]+=1; g=h[i[0]] if i[0]<len(h) else None
            if g is None: print('LEFT',f,i[0]); return m[0]
            try: x=g(m[1],m[2],m[3])
            except E as e: print('BAD',f,i[0],e); return m[0]
            if x is None: print('LEFT',f,i[0]); return m[0]
            return x
        u=RX.sub(r,t); todo[f]=u
        if len(h)!=i[0]+1: print('count',f,len(h),i[0]+1)
    if '--write' in sys.argv:
        for f,u in todo.items(): open(D+f,'w',encoding='utf-8').write(u)
