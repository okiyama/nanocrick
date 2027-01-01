import sys
R=sys.argv[1]
def sub(p,*prs):
    p=R+'/'+p; s=open(p).read()
    for a,b in prs:
        assert s.count(a)==1,(p,s.count(a),a[:90]); s=s.replace(a,b)
    open(p,'w').write(s)
P='docs/intent/gym/card-year/proof/'
a=open(R+'/'+P+'proof-specs.md').read()
line=next(l for l in a.splitlines() if 'PROOF-1220**' in l)
sub(P+'proof-specs.md',*[(f'- [ ] **NC-GYM-CARD-PROOF-{n}**',f'- [x] **NC-GYM-CARD-PROOF-{n}**') for n in (1203,1233)],
(line+'\n',line+'''
- [x] **NC-GYM-CARD-PROOF-678** — If the digest that `card-year run` prints for one of the fixtures `expiry`, `hostile-expiry` and `hostile-expiry-clearing_after_expiry` differs from the value a test of the card year holds as a literal, that test shall fail.
- [x] **NC-GYM-CARD-PROOF-679** — If the ingress hash of the fixture `hostile-expiry-clearing_after_expiry` differs from the value a test of the card year holds as a literal, that test shall fail.
'''))
d=open(R+'/'+P+'proof-design.md').read()
q='What `expiry` itself has to hold is required by the world leaf (`../world/world-design.md` §2.6).'
sub(P+'proof-design.md',(q,q+' A test holds the digest of a run of each of the three (`NC-GYM-CARD-PROOF-678`) and the ingress hash of the third (`NC-GYM-CARD-PROOF-679`), so a change that engine and oracle share shows as well.'))
sub('gym/card-year/README.md',('Of the attack suites only `attack oracle` runs them: the first two at every scale, the third from `release` on. It also runs 33 worked examples','The attack suites `oracle` and `invariants` run them: the first two at every scale, the third from `release` on. `oracle` also runs 33 worked examples'))
t='gym/card-year/tests/proof-matrix/expiry.rs'
sub(t,('dead letters.\n#[test]\nfn the_runs_of_the_three','dead letters.\n// @spec NC-GYM-CARD-PROOF-678\n#[test]\nfn the_runs_of_the_three'),
('larger fixtures.\n#[test]','larger fixtures.\n// @spec NC-GYM-CARD-PROOF-679\n#[test]'))
