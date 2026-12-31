"""The three planted errors of planted_v13.py that no worked example shows: how many of the author's vectors show them, and which invariants name them."""
import sys, json, collections
sys.argv = [sys.argv[0], sys.argv[1], '30', '0', '60']
from misread_v13 import *
from planted_v13 import P
from vectors_v13 import params as vp
V = [v for v in json.load(open(D + '/vectors.json'))['vectors'] if v['params']['R'] == 13]
right = [(v, [bytes.fromhex(h).ljust(128, b'\0') for h in v['records']]) for v in V]
for what in ('the full amount is taken from the last of two extensions', 'the full amount is read so also while another is open', 'OVER_CLEARED does not look at what was taken back'):
    mod = kc.plant(next(p[1:] for p in P if p[0] == what)); mk = lambda d: kc.new_b(d, mod); hit = []; found = collections.Counter()
    for v, recs in right:
        try: m = mk(v['params']); [m.push(r) for r in recs]; bad = __import__('hashlib').sha256(kc.table(m)).hexdigest() != v['table_sha256']
        except kc.BROKEN: bad = True
        if bad: hit.append(v['name']); found.update(judge(vp(v['params']), recs, mk)) if len(hit) <= 12 else 0
    print(what, '| vectors', len(hit), 'of', len(right), hit[:4], '| named by', dict(found) or 'nothing', flush=True)
