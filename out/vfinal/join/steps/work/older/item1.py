# the set `standin-parts`; run in a tree of the line. Numbers of the set as the model lane settles them.
W='docs/intent/gym/card-year/world/'; P='docs/intent/gym/card-year/proof/'; import re
def sub(f,*prs):
    s=open(f,encoding='utf-8').read()
    for a,b in prs:
        if s.count(a)!=1: print('!!',f,s.count(a),a[:100]); continue
        s=s.replace(a,b)
    open(f,'w',encoding='utf-8').write(s)
def after(f,i,text):
    s=open(f,encoding='utf-8').read(); m=re.findall(r'^- \[.\] \*\*NC-GYM-CARD-%s\*\* — .*\n'%i,s,re.M); assert len(m)==1,i
    open(f,'w',encoding='utf-8').write(s.replace(m[0],m[0]+text))
L=lambda i,t:f'- [ ] **NC-GYM-CARD-{i}** — {t}\n'
O='When the `nc-gym-card-oracle` model has taken the stream that `world::generate` makes for the parameter set `standin-parts`, '
VALUES='`split_permille = 400`, `split_open_permille = 250` and `reversal_permille = 200`'
after(W+'world-specs.md','WORLD-591',L('WORLD-675',f'The named parameter set `standin-parts` shall have the values that `world-design.md` §15.1 gives for it: those of the set `standin`, but for rules version 7, {VALUES}, and the default for `split_parts_max`.'))
F=[('WORLD-676','Parts after the advice','an approval with `response` 6 and `flags` 0 whose `posted` at least two steps raised','an approval with `response` 6 shall have `flags` 0 and have had its `posted` raised by at least two steps.'),
('WORLD-677','Advice and part in one step','an approval by the network whose advice and first part one step takes, and which that step leaves open','a step shall have ended the window in which bit 2 (`ADVISED`) of the `legs` of an approval with `response` 6 was set, have raised its `posted` from 0 and have left its `state` 1 (`OPEN`).'),
('WORLD-678','A partial reversal before the advice','an approval by the network that was taken back in part before its advice, and that its advice opens with a `hold` of the rest','a step shall have changed an approval with `response` 6 from `state` 0 (`PENDING`) to 1 (`OPEN`) and have left it a `hold` other than 0 that is its `request_amount` less its `reversed_amount`, where the ingress has its first `REVERSAL` in an earlier window than its `ADVICE`.'),
('WORLD-679','Expired after a part','an approval by the network that is `EXPIRED` with a `posted` other than 0 and no flag','an approval shall have `response` 6, `state` 4 (`EXPIRED`), a `posted` other than 0 and `flags` 0.'),
('WORLD-680','A part before the advice frees no count','an approval by the network whose first part is posted before its advice, and a later request of the same account and day that the network declines for its daily sum or number','an approval with `response` 6 shall have had its `posted` raised before bit 2 (`ADVISED`) of its `legs` was set, by a step that ended a window of the day of its request, and a later request of that account and day shall have been declined by the network for `STANDIN_DAY_SUM` or `STANDIN_DAY_COUNT`.'),
('WORLD-681','Flags of a part before the advice','an approval that ends with `flags` 1 and one that ends with 5','an approval shall have `response` 6 and `flags` 1 (`NO_APPROVAL`), and another `response` 6 and `flags` 5 (`NO_APPROVAL` and `AFTER_END`).')]
after(W+'world-specs.md','WORLD-628',''.join(L(i,O+t) for i,_,_,t in F))
after(W+'world-specs.md','WORLD-616',L('WORLD-682','If the stream of the parameter set `standin-parts` has another `ingress_sha256` or another stream identity than the ones the repository holds for the current `GENERATOR_VERSION`, or the repository holds none for it, then the `world` module\'s version test shall fail.'))
D=f'''**The set `standin-parts`** is `standin` (§2.8) with `rules_version = 7`, {VALUES}, and `split_parts_max` at its default (`NC-GYM-CARD-WORLD-675`). Its issuers fall silent, so purchases that the network approved are cleared in parts and taken back, before their advice and after it. The oracle shows for it:

| Situation | What there is |
|---|---|
'''+''.join(f'| {n} (`NC-GYM-CARD-{i}`) | {d} |\n' for i,n,d,_ in F)+'\n'
sub(W+'world-design.md',('### 15.2 What a merchant sends\n',D+'### 15.2 What a merchant sends\n'),
 ('What parts and reversals do to an approval that waits for its advice is not in this stream.','What parts and reversals do to an approval that waits for its advice is in the set `standin-parts` below.'),
 ('- `parts`: `expiry` as a version 7 world, with purchases cleared in parts and taken back (§15.1).\n','- `parts`: `expiry` as a version 7 world, with purchases cleared in parts and taken back (§15.1).\n- `standin-parts`: `standin` as a version 7 world, with parts and reversals of purchases that the network approved (§15.1).\n'),
 ('which also holds the text of a version 7 manifest (`NC-GYM-CARD-WORLD-615`);\n','which also holds the text of a version 7 manifest (`NC-GYM-CARD-WORLD-615`);\n- the set `standin-parts` (§15.1), by its `ingress_sha256` and its stream identity (`NC-GYM-CARD-WORLD-682`);\n'))
after(P+'proof-specs.md','PROOF-1459',L('PROOF-1508','The fixture `standin-parts` shall be the world parameter set `standin-parts` of the world leaf, with every parameter as in that set.'))
after(P+'proof-specs.md','PROOF-1464',L('PROOF-1509','When `card-year attack oracle` runs, it shall also compare every barrier of `standin-parts`, at every scale.'))
after(P+'proof-specs.md','PROOF-1466',L('PROOF-1510','When `card-year attack invariants` runs, it shall also evaluate the invariants at every barrier of `standin-parts`, at every scale, those of `NC-GYM-CARD-PROOF-1507` among them.'))
sub(P+'proof-design.md',
 ('| `hostile-parts` | `parts` with the mutation kinds','| `standin-parts` | The world leaf\'s set `standin-parts`: silent issuers, and purchases approved by the network that are cleared in parts and taken back before and after the advice. Well formed; 74 days (`NC-GYM-CARD-PROOF-1508`) |\n| `hostile-parts` | `parts` with the mutation kinds'),
 ('| `oracle` | `parts`, `hostile-parts`, every barrier (`NC-GYM-CARD-PROOF-1464`)','| `oracle` | `parts`, `hostile-parts`, every barrier (`NC-GYM-CARD-PROOF-1464`); `standin-parts`, every barrier (`NC-GYM-CARD-PROOF-1509`)'),
 ('| `invariants` | `parts`, `hostile-parts` (`NC-GYM-CARD-PROOF-1466`)','| `invariants` | `parts`, `hostile-parts` (`NC-GYM-CARD-PROOF-1466`), `standin-parts` (`NC-GYM-CARD-PROOF-1510`)'),
 ('Attacked by P24 and B19 alone, stopped and resumed as well. No request of `parts` is late, so in no generated stream of the suites is an approval by the network cleared in parts or taken back, and no kill falls between a part or a reversal and the advice.','Attacked by P24 and B19, stopped and resumed as well, and by `standin-parts` in `oracle` and `invariants`. No request of `parts` is late, so no kill of the suites falls between a part or a reversal and the advice but those over the two examples.'))
