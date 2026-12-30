"""Errors of the inspector in the pages of version 8: which of the author's scripts notices them.   plant_docs_v8.py TREE   (a scratch copy of the tree)"""
import subprocess, sys, os
T = sys.argv[1]; L = T + '/docs/intent/gym/card-year/'; W = T + '/gym/card-year/third-model/interest'
X = 'rules/interest-examples.md'; S = 'rules/interest-specs.md'; G = 'rules/interest-design.md'; K = 'decisions/interest.md'; P = 'proof/proof-design.md'; PS = 'proof/proof-specs.md'; O = 'world/world-design.md'; OS = 'world/world-specs.md'; E = 'engine/engine-design.md'; ES = 'engine/engine-specs.md'
PL = [
 (X, '| S2 (closes 1 Mar) | 0 | 33,450 | 0 | 602,100 | 602 | 602 | 602 | 0 |', '| S2 (closes 1 Mar) | 0 | 33,450 | 0 | 602,100 | 602 | 602 | 602 | 2 |'),
 (X, 'S2 still carries the interest of 2 to 19 February', 'S2 still carries the interest of 1 to 19 February'),
 (X, 'on 20 February, four days before its due day', 'on 20 February, five days before its due day'),
 (S, '(364, 10,000), (365, 10,000)', '(365, 10,000), (365, 10,000)'),
 (S, '0, 0, 0, 1, 0, 1, 0, 1, 212 or', '0, 0, 0, 1, 0, 1, 0, 1, 213 or'),
 (S, '(163,200, 0, 868), (163,200, 0, 869)', '(163,200, 0, 868), (163,200, 0, 870)'),
 (S, '2,500, 2,500, 2,500, 2,501, 5,945, 21,397', '2,500, 2,500, 2,500, 2,501, 5,945, 21,398'),
 (S, 'to the greater of its value', 'to the greater of its value'),
 (S, '(z.due_day + 1 − z.cut_day)` to `LEDGER.interest_sum`', '(z.due_day − z.cut_day)` to `LEDGER.interest_sum`'),
 (G, 'it equals a sum of whole cents over whole days', 'it equals a sum of whole cents over whole hours'),
 (G, 'would cost 3,945 in a cycle of 30 days', 'would cost 3,954 in a cycle of 30 days'),
 (G, 'a statement of 33,450 has a minimum of', 'a statement of 33,540 has a minimum of'),
 (G, 'by less than 25,000 over the 3,660 days', 'by less than 2,500 over the 3,660 days'),
 (G, '(examples E29, E50)', '(examples E28, E50)'),
 (K, 'costs 3,945 cents in 30 days', 'costs 3,495 cents in 30 days'),
 (K, 'LEDGER bytes 40 to 47 and 57', 'LEDGER bytes 40 to 47 and 58'),
 (P, 'the sum goes from 102,000 to 802,000 once', 'the sum goes from 102,000 to 820,000 once'),
 (P, 'close the cycle again and charge 1,122 once', 'close the cycle again and charge 1,212 once'),
 (P, 'so the suite has **57 interest streams**', 'so the suite has **58 interest streams**'),
 (P, 'sum of daily balances 1122000, interest 1122, interest this year 1122', 'sum of daily balances 1122000, interest 1122, interest this year 1121'),
 (PS, 'holds there `interest_sum` 1,122,000, `new_balance` 41,122', 'holds there `interest_sum` 1,122,000, `new_balance` 41,212'),
 (O, '`below(3)`; offers 10,001, 32,768, 65,535', '`below(3)`; offers 10,000, 32,768, 65,535'),
 (OS, 'number 17, and the account: the row', 'number 18, and the account: the row'),
 (E, 'pub const RATE_DENOMINATOR: i64 = 3_650_000;', 'pub const RATE_DENOMINATOR: i64 = 3_660_000;'),
 (ES, 'shall add 12,602,739,726,027,397 to its', 'shall add 12,602,739,726,027,379 to its'),
]
env = dict(os.environ, PYTHONDONTWRITEBYTECODE='1'); miss = []
for i, (f, a, b) in enumerate(PL, 1):
    if i < int((sys.argv + ['1'])[2]): continue
    t = open(L + f, encoding='utf-8').read(); n = t.count(a)
    if n < 1 or a == b: print(f'D{i} not planted', f, a[:50], n); continue
    open(L + f, 'w', encoding='utf-8').write(t.replace(a, b, 1)); hit = []
    for c in (('interest_check.py examples', 'interest_prose.py') if f == X else ('interest_prose.py',)):   # the first command reads the examples alone
        r = subprocess.run(['nice', '-n', '15', 'python3'] + c.split(), cwd=W, env=env, capture_output=True, text=True)
        if r.returncode: hit.append(c)
    open(L + f, 'w', encoding='utf-8').write(t); print(f'D{i}', f, '|', b[:70], '|', ', '.join(hit) or 'NOT NOTICED', flush=True)
