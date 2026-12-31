"""Which of my misreadings that no example shows do the author's vectors show?   vectors_vs_plants.py DIR NAME-PREFIX..."""
import sys, os, json, runpy
A = sys.argv[1:]; sys.dont_write_bytecode = True; sys.path.insert(0, A[0])
import interest_check as c
real, c.misreadings = c.misreadings, lambda *a: True
sys.argv = ['plants_v8.py', A[0]]
try: runpy.run_path(os.path.join(os.path.dirname(os.path.abspath(__file__)), 'plants_v8.py'))
except SystemExit: pass
vs = json.load(open(os.path.join(A[0], 'vectors.json')))['vectors']
for w in c.W:
    if w[0].split()[0] not in A[1:]: continue
    mod = c.plant(w[1:]); hit = []
    for v in vs:
        if v['params']['R'] != 8: continue
        recs, d = [bytes.fromhex(h).ljust(128, b'\0') for h in v['records']], v['params']
        run = c.ex.play(lambda q: c.new_b(q, mod), d, recs, [(d['R'], None)])
        if {**v, **c.five.pack(run, recs, d, v['name'])} != v: hit.append(v['name'])
    print(w[0], '|', len(hit), 'vectors', hit[:4], flush=True)
