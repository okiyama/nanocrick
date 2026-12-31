import re,sys
R=sys.argv[1]
def sub(p,*prs):
    s=open(R+p).read()
    for a,b in prs:
        assert s.count(a)==1,(p,s.count(a),a[:90]); s=s.replace(a,b)
    open(R+p,'w').write(s)
P='/docs/intent/gym/card-year/proof/'
sub(P+'proof-specs.md',
('is given a `rules_version` of 3 or higher that NC-GYM-CARD-PROOF-597 does not refuse, and a `late_fee_first` or a `late_fee_repeat` above 65,535, then',
 'is given a `rules_version` of 3 or higher that NC-GYM-CARD-PROOF-597 does not refuse, accepted values of `A`, `START_DAY`, `DAYS`, `N`, `I` and `RUN_TAG`, and a `late_fee_first` or a `late_fee_repeat` above 65,535, then'),
('is given a `rules_version` of 4 or higher that NC-GYM-CARD-PROOF-597 does not refuse, neither `late_fee_first` nor `late_fee_repeat` above 65,535, and a `hold_days` outside',
 'is given a `rules_version` of 4 or higher that NC-GYM-CARD-PROOF-597 does not refuse, accepted values of `A`, `START_DAY`, `DAYS`, `N`, `I` and `RUN_TAG`, neither `late_fee_first` nor `late_fee_repeat` above 65,535, and a `hold_days` outside'))
s=open(R+P+'proof-specs.md').read()
for n in [1067,1068,1177,1205,1206,1234,*range(1216,1223)]:
    a=f'- [ ] **NC-GYM-CARD-PROOF-{n}**'; assert s.count(a)==1,a; s=s.replace(a,a.replace('[ ]','[x]'))
open(R+P+'proof-specs.md','w').write(s)
sub(P+'proof-design.md',(' at `R = 4` a value outside `1 ..= 3,660` is refused (`NC-GYM-CARD-PROOF-1205`, `NC-GYM-CARD-PROOF-1206`).',
 ' at `R = 4` a value outside `1 ..= 3,660` is refused (`NC-GYM-CARD-PROOF-1205`, `NC-GYM-CARD-PROOF-1206`). `rules-design.md` §2.1 says that a run with a bad parameter is refused, and not which one is named when several are bad. The model judges the rules version first, then the others in the order of the table there, and the number of slots last. The pipeline has an order of its own, with `RUN_TAG` behind the fee amounts and the term (`../engine/engine-design.md` §5.1), so with `HOLD_DAYS` and `RUN_TAG` both 0 the model names `RUN_TAG` and the pipeline `HOLD_DAYS`. No manifest leads there, since the tag made from one is never 0.'))
sub('/gym/card-year/README.md',('10 in 1,000 by default. No attack suite uses such a stream.',
 '10 in 1,000 by default. The fixtures `expiry`, `hostile-expiry` and `hostile-expiry-clearing_after_expiry` are streams of version 4 too. Of the attack suites only `attack oracle` runs them: the first two at every scale, the third from `release` on.'))
