"""Do VN1 to VN6 see a restart that went wrong?  Each fault of the restart in run21.py; at every commit VN1 to VN6 are judged with file, table, sinks, ingress and the file of the commit before."""
import collections
import run21
from run21 import *
FA = [(), ('no cut',), ('no cut at 0',), ('cut to entries not length',), ('read whole then cut',), ('last entry not read',), ('list empty after restart',), ('unbound places forgotten',), ('index restarts',), ('never synced', 'short file taken')]
class View: pass
for fault in FA:
    seen = collections.Counter(); differ = caught = 0; silent = []
    for s in range(60):
        p, src, _ = make(7000 + s, small=True); found = set(); box = [None]
        def watch(f, off, file):
            v = View(); v.auth = f.m.auth; v.egress = f.d.eg; v.dead = f.d.dl; found.update(vn(file, v, p, src[:off], box[0])); box[0] = file
        old = Life.__init__
        def init(f, *a, **k): old(f, *a, **k); f.watch = watch
        Life.__init__ = init
        try: r = whole(p, src, s, fault=fault, power=s % 2 == 0)
        except Exception as e: r = 'stops'
        Life.__init__ = old
        if r: differ += 1; caught += bool(found); silent += [] if found else [r if isinstance(r, str) else r[0]]
        elif found: seen['false alarm'] += 1
        seen.update(found)
    print(' and '.join(fault) or 'right program', '- runs that differ', differ, 'of 60, VN sees', caught, dict(seen), 'silent on', collections.Counter(silent), flush=True)
