"""Second look: errors in the new rule, put into my own model; which of the 35 examples and which vectors notice.  plants_v10b.py EXAMPLES VECTORS"""
import sys, json, types, io, contextlib
import cardrules.model as M, stated_v10 as st
from cardrules import Params, Refused
from vectors_v4 import diff
src = open(M.__file__).read(); A = "        if res == 3: m.refused.append(b); return dead(11, False) "
assert src.count(A) == 1
IN = "        if res == 3:\n            s = m.auth(a); q = m.approval(a, n); late = struct.unpack_from('<I', b, 80)[0] > m.p.STANDIN_TIMER_MS; i = n - s.window_base; routed = struct.unpack_from('<H', b, 78)[0] == 1 + a %% m.p.I\n            %s\n            m.refused.append(b); return dead(11, False) "
PL = [('a refused record leg after the step withdraws the approval', IN % 'if cat == 3 and q.state == 1: q.state = 3; q.hold = 0'),
      ('a refused record leg sets bit 0 of legs', IN % 'if cat == 3: q.legs |= 1'),
      ('a refused request raises limit_next', IN % 'if cat == 2: s.limit_next = max(s.limit_next, n + 1)'),
      ('the limit counts it where the account is not open', IN % 'if cat == 2 and s.status == 0: m._within(a, n)'),
      ('it raises window_next beyond the log only', IN % 'if cat == 2 and i >= 16: s.window_next = max(s.window_next, n + 1)'),
      ('it raises network_next when late', IN % 'if cat == 2 and late: s.network_next = max(s.network_next, n + 1)'),
      ('it counts for the network behind the window', IN % 'if cat == 2 and late and i < 0: s.standin_sum += 1; s.standin_count += 1'),
      ('not refused where the route is wrong and the request late', "        if res == 3 and not (struct.unpack_from('<H', b, 78)[0] != 1 + a % m.p.I and struct.unpack_from('<I', b, 80)[0] > m.p.STANDIN_TIMER_MS): m.refused.append(b); return dead(11, False) "),
      ('not refused at the timer exactly', "        if res == 3 and not (cat == 2 and struct.unpack_from('<I', b, 80)[0] == m.p.STANDIN_TIMER_MS): m.refused.append(b); return dead(11, False) "),
      ('not refused beyond the log', "        if res == 3 and not (cat == 2 and n - m.auth(a).window_base >= 16): m.refused.append(b); return dead(11, False) "),
      ('operator index 255 on a refused leg', "        if res == 3: m.refused.append(b); return dead(11, True) "),
      ('a refused leg spoils the clean flag only', "        if res == 3: m.refused.append(b); m.clean = False; return dead(11, False) ")]
text = open(sys.argv[1]).read(); V = json.load(open(sys.argv[2]))['vectors']
for name, new in PL:
    mod = types.ModuleType('cardrules.modelp'); mod.__package__ = 'cardrules'; sys.modules['cardrules.modelp'] = mod; exec(compile(src.replace(A, new), 'p', 'exec'), mod.__dict__); mod.Refused = Refused
    try: bad = sorted({b[0].split()[0] for b in st.judge(text, mod.Model)[2]})
    except Exception as e: bad = ['stopped ' + repr(e)[:60]]
    hit = []
    for v in V:
        q = v['params']; g = q.get
        m = mod.Model(q['R'], Params(q['A'], q['START_DAY'], q['DAYS'], q['N'], q['I'], q['RUN_TAG'], *(g(k) for k in ('LATE_FEE_FIRST', 'LATE_FEE_REPEAT', 'HOLD_DAYS', 'STANDIN_TIMER_MS', 'STANDIN_MAX_AMOUNT', 'STANDIN_DAY_SUM', 'STANDIN_DAY_COUNT'))))
        for h in v['records']: m.apply(bytes.fromhex(h).ljust(128, b'\0'))
        if diff(v, m): hit.append(v['name'])
    print(name, '| examples', bad or 'none', '| vectors', len(hit), flush=True)
