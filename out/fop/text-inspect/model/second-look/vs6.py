"""Does VS6 find 'beyond the log a refused late request is counted by the network' when only ACCEPTED late requests open its slack?"""
import sys, types
import cardrules.model as M, stated_v10 as st, stated_v6 as v6
from cardrules import *
src = open(M.__file__).read(); A = "        if res == 3: m.refused.append(b); return dead(11, False) "
NEW = """        if res == 3:
            s = m.auth(a)
            if cat == 2 and struct.unpack_from('<I', b, 80)[0] > m.p.STANDIN_TIMER_MS and n - s.window_base >= 16:
                s.standin_sum += prim; s.standin_count += 1
                if SLACK: m.standin_seen.setdefault(a, []).append((n, True, prim, n - s.window_base, m.day_steps, False))
            m.refused.append(b); return dead(11, False) """
for slack in (True, False):
    mod = types.ModuleType('cardrules.modelp'); mod.__package__ = 'cardrules'; sys.modules['cardrules.modelp'] = mod; exec(compile(src.replace(A, NEW), 'p', 'exec'), mod.__dict__); mod.SLACK = slack
    for ex in st.load(open(sys.argv[1]).read()):
        if ex[0] != 'F23': continue
        name, _, p, R, ev = ex; m = mod.Model(R, p); ck = Checker(); got = []
        for t, _, _, k, x, o in ev:
            if k == 'state':
                got.append(sorted({q[0] for q in ck.check(m)}))
            elif k != 'kill':
                for b in x: m.apply(b)
        print('a refused request opens the slack' if slack else 'only an accepted one does', got)
