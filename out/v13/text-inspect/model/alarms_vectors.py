"""False alarms of the checks of cheap_v13.py on the right tables of the author's vectors and of all worked examples.   alarms_vectors.py AUTHOR_DIR"""
import sys, json, collections
sys.argv = [sys.argv[0], sys.argv[1], '0', '0', '60']
from misread_v13 import *
from vectors_v13 import params as vp
c = collections.Counter(); n = 0
for v in json.load(open(D + '/vectors.json'))['vectors']:
    if v['params']['R'] != 13: continue
    n += 1; b = judge(vp(v['params']), [bytes.fromhex(h).ljust(128, b'\0') for h in v['records']])
    for x in b: c[x] += 1; print(v['name'], x)
print(n, 'vectors;', dict(c) or 'no alarm', flush=True); n = 0
for name, title, body in st.examples(open(st.FILE).read()):
    if name in ('X4', 'X5'): continue
    run = re.search(r'^Run: (.*)$', body, re.M)[1]; R, p, cyc, lim = st.params(run)
    if R != 13: continue
    n += 1; b = judge(p, [e[2] for e in st.stream(p, run, body, cyc, lim)])
    if b: print(name, sorted(b))
print(n, 'examples')
