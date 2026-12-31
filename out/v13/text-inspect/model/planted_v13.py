#!/usr/bin/env python3
"""My own planted errors: 16 in the author's model B (tried on the 69 examples and on my streams), then errors in the examples, the design, the specs.
planted_v13.py AUTHOR_DIR model|text"""
import sys, re, collections
sys.dont_write_bytecode = True
from random_v13 import *
D = sys.argv[1]; sys.path.insert(0, D)
import kinds_check as kc, kinds_examples as ex
P = [
 ('first_day is rounded down', ("(q.since + DAY - 1) // DAY * DAY", "q.since // DAY * DAY")),
 ('the new start of the term is that of the extension, also when it is older', ("b.since = max(b.since, q.since)", "b.since = q.since")),
 ('an extension joins the highest open approval', ("b = able[0]", "b = able[-1]")),
 ('a joined extension keeps its own settled_s', ("b.asked + q.asked, 0, SERVED, now", "b.asked + q.asked, 0, SERVED, q.since")),
 ('a claim on a declined approval carries AFTER_END, not NO_APPROVAL', ("q.state in (PENDING, DECLINED) else 0", "q.state in (PENDING,) else 0")),
 ('a declined final first request does not convert', ("f.state not in (PENDING, OPEN)", "f.state not in (PENDING, OPEN, DECLINED)")),
 ('the full amount is taken from the last of two extensions', ("if q.new][:1]", "if q.new][-1:]")),
 ('the longest life ends a hold for the join and not for the expiry', ("now >= min(self.ends(q))", "now >= self.ends(q)[0]")),
 ('a hold ends one step after its end', ("now >= min(self.ends(q))", "now > min(self.ends(q))")),
 ('a final request that ends beside another open one keeps its amount', ("if q.legs & 64 or len(left) > 1:", "if q.legs & 64:")),
 ('an approval emptied by another number is REVERSED', (" or not q.posted and q.lost:", ":")),
 ('a claim without a record counts as an excess', ("void = lambda q: q.state == PENDING or q.state == CLEARED and q.flags & 1", "void = lambda q: False")),
 ('the number of a second record is not taken when the first had none', ("if link and self.g(h, 44, 2) == 0:", "if link and not full:")),
 ('a request for the full amount after a cleared, not an ended, estimate', ("any(q.state == EXPIRED for q in g)", "any(q.state in (EXPIRED, CLEARED) for q in g)")),
 ('the full amount is read so also while another is open', ("expired_before and not some_open_before", "expired_before")),
 ('OVER_CLEARED does not look at what was taken back', ("q.posted > max(0, q.asked - q.back)", "q.posted > q.asked")),
]
def model():
    secs = [s for s in ex.sections()]; cs = [make(s)[:2] for s in range(70_000, 70_024)]
    print(len(P), 'errors in the model')
    for what, *pairs in P:
        mod = kc.plant(pairs); mk = lambda d: kc.new_b(d, mod); shown = [s.split(':')[0] for s in secs if kc.breaks(s, mk)]; n = 0
        for p, r in cs: n += kc.shows((par(13, p), r), mk)
        print(('NOT NOTICED ' if not shown else '') + what, '| examples', len(shown), *shown[:6], '| streams', n, 'of', len(cs), flush=True)
def text():
    import kinds_prose as kp
    E, G, S, PR = kp.EXAMPLES, kp.DESIGN, kp.read('rules', 'approval-kinds-specs.md'), kp.PROOF13
    def judge(E, G, S, PR, sec=None):
        bad = []
        secs = ['## ' + s for s in re.split(r'^## ', E, flags=re.M)[1:] if re.match(kp.NAME, s)]
        bad += ['equation'] * bool(kp.equations(E) + kp.equations(G)) + ['sentence number'] * any(kp.loose(s) for s in secs) + ['date'] * bool(kp.dates(E))
        bad += ['names'] * bool(kp.names(G[:G.index('## 9. ')], E, S, PR)) + ['cases of 7'] * bool(kp.sevens(G)) + ['images'] * bool(kp.images(PR))
        if sec:
            s = next(x for x in secs if x.startswith('## ' + sec + ':'))[3:]
            for mk in (kc.new_a, kc.new_b): bad += ['a model'] * bool(ex.example(s, mk)[1])
        return bad
    print('unplanted:', judge(E, G, S, PR) or 'right')
    def one(what, doc, old, new, sec=None):
        docs = dict(E=E, G=G, S=S, PR=PR); t = docs[doc]
        if sec: i = t.index('## ' + sec + ':'); j = t.find(old, i)
        else: j = t.find(old)
        if j < 0: print('CANNOT PLANT', what); return
        docs[doc] = t[:j] + new + t[j + len(old):]
        r = judge(**{k: v for k, v in docs.items()}, sec=sec); print(('' if r else 'NOT NOTICED ') + what, '|', r, flush=True)
    for a in PLANTS: one(*a)
PLANTS = []
exec(open(__file__.replace('planted_v13.py', 'planted_text.py')).read()) if len(sys.argv) > 2 and sys.argv[2] == 'text' else None
if __name__ == '__main__': (model if sys.argv[2] == 'model' else text)()
