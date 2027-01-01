import ed16a as e, re
K=e.K
def sec(o,b,t):
    a=o.index('**A second rate** needs for each rate'); z=o.find('\n',a); z=len(o) if z<0 else z
    i=o.index('The place at which the order matters even with one rate',a)
    return o[:a]+'**A second rate** has a balance, a sum and a grace period of its own, and divides each payment in the order of 1026.53(a): `second-rate-design.md`. '+o[i:]
S={('rules/interest-design',0):sec,
('rules/rules-design',3):K(('`payments-design.md` §1 compares the two.','`payments-design.md` §1 compares the two. One with `R = 15` and one with `R = 16` and `OFFERS = 0` do not differ at all when no record is of the kind 16 (`second-rate-design.md` §1).')),
('rules/rules-design',7):K(('version 13 `credit-balance-design.md` §7 in version 14 and `payments-design.md` §6 in version 15.','version 13, `credit-balance-design.md` §7 in version 14, `payments-design.md` §6 in version 15 and `second-rate-design.md` §6 with `OFFERS = 1`.'),('name, and in version 15 those that `payments-design.md` §5 names.','name, in version 15 those that `payments-design.md` §5 names, and with `OFFERS = 1` the first ten bytes of an OFFER slot.')),
('rules/rules-design',11):K(('in `payments-design.md` §15, those of the limits','in `payments-design.md` §15, those of a second rate HR-A1 to HR-A14 in `second-rate-design.md` §13, those of the limits')),
('proof/proof-design',0):K(('`--payment-again-days-max` (§25.1), only version 17','`--payment-again-days-max` (§25.1), only version 16 and higher those of §26.1, only version 17')),
('proof/proof-design',1):K(('from version 13 on, those of the days of stand-in','from version 13 on, those of offers, which it knows from version 16 on, those of the days of stand-in')),
('proof/proof-design',2):K(('no approval flag (`NC','no approval flag but `IN_OFFER` (`NC')),
('world/world-specs',0):K(),
('world/world-design',0):K(('**Eighteen rules','**Nineteen rules'),('has a slot and can come back, ','has a slot and can come back, version 16, in which an account can have an offer with a balance and a rate of its own, '),('No version has one of the numbers 16, 18 and 19.','No version has the number 18 or 19.'),('the set `stays` a version 13 world, ','the set `stays` a version 13 world, the set `offers` a version 16 world, ')),
('world/world-design',1):K(('version 12 stream, version 17 stream,','version 12 stream, version 16 stream, version 17 stream,'),('12, 13, 14, 15, 17, 20 or 21; 17, 20 or 21;','12, 13, 14, 15, 17, 20 or 21; 16, 17, 20 or 21; 17, 20 or 21;')),
('world/world-design',5):K(('with `rules_version` 17, 20 or 21 also 5 to 12, 14, 15, 17 and 20','with `rules_version` 16 also 5 to 12, 14, 15, 16 and 20, with `rules_version` 17, 20 or 21 also 5 to 12, 14 to 17 and 20'),('for version 15 §23.4, ','for version 15 §23.4, for version 16 §24.4, ')),
('world/world-design',17):K(),
}
def w4(o,b,t):
    print(re.findall(r'.*version 1[57] additions.*',o)); i=o.index('- a line of the version 17 additions'); return o[:i]+'- a line of the version 16 additions (§24.3) when `rules_version` is none of 16, 17, 20 and 21, and the lack of one when it is one of them;\n'+o[i:]
S[('world/world-design',4)]=w4
import sys
for (f,n),op in S.items(): assert e.R[f][n] in('show',),(f,n); e.R[f][n]=op
for f,ops in e.R.items():
    p=e.D+f+'.md'; s=open(p).read(); hs=list(e.RX.finditer(s)); assert len(hs)==len(ops)
    out=[];at=0
    for n,(m,op) in enumerate(zip(hs,ops)):
        out.append(s[at:m.start()]); at=m.end()
        try: out.append(op(m[1],m[2],m[3]))
        except (AssertionError,ValueError) as x: print('!!',f,n,x); out.append(m[0])
    open(p,'w').write(''.join(out)+s[at:])
