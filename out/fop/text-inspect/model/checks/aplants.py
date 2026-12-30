"""My own errors planted in the author's model A and model B and in his generator: does `examples`, `vectors` or `compare` notice?"""
import sys, os; D = sys.argv[1]; T = D + '/tree/gym/card-year/third-model/front-of-path'; sys.path.insert(0, T)
import io, contextlib, types, importlib, front_check as fc, front_a, front_b
src = open(front_a.__file__).read()
PL = [
 ('A: malformed test forgets byte 87', 'counter, value = r[84], r[85], r[86:88]', 'counter, value = r[84], r[85], r[86:87]'),
 ('A: evidence 4 and 5 swapped limit', 'evidence > 5', 'evidence > 4'),
 ('A: late when equal, refused only', 'elif late and refused:', "elif refused and (late or u(r, 80, 4) == self.TIMER > 0):"),
 ('A: refused late only below the amount limit', 'elif late and refused:', 'elif late and refused and x <= self.MAX:'),
 ('A: overtaken before refused', 'elif late and refused:', 'elif late and refused and n >= s.network_next:'),
 ('A: held for 8', 'if code == 1:', 'if code in (1, 8):'),
 ('A: emitted 8', 'if code in (1, STANDIN_APPROVED):', 'if code in (1, 8, STANDIN_APPROVED):'),
 ('A: network_next only when late', 's.network_next = max(s.network_next, n + 1)', 's.network_next = max(s.network_next, n + 1) if late or not refused else s.network_next'),
 ('A: unlogged leaves window_next', 'if i >= 16:', 'if i >= 16 and not refused or i >= 17:'),
 ('A: presentation without the result of claims', 'result(r) << 5', '(result(r) if r[84] < 6 else 1) << 5'),
 ('A: online bits one place off', 'r[85] >> 1 << 3', 'r[85] >> 1 << 4'),
 ('A: 5 before 8 when not within', 'elif refused:', 'elif refused and within:'),
 ('A: limit test after the repeat test', "within = self.limit_test(s, n)", "within = True if refused and n < s.window_base else self.limit_test(s, n)"),
]

import front_examples as ex, json
V = json.load(open(T + '/vectors.json'))['vectors']; secs = [x for x in ex.sections()]
streams = [fc.streams.make(k) for k in range(int(sys.argv[2]))]; ref = [fc.state(fc.played(fc.new_b, *z)[0]) for z in streams]
for name, a, b in [('nothing changed', '', '')] + PL:
    assert not a or src.count(a) == 1, (name, src.count(a))
    m = types.ModuleType('front_a_'); m.__file__ = front_a.__file__; exec(compile(src.replace(a, b) if a else src, 'A*', 'exec'), m.__dict__)
    make = lambda d: m.Model(**d)
    e = [x.split('.')[0] for x in secs if ex.wrong(x, make)]; v = s = 0
    for q in V:
        r = [bytes.fromhex(h).ljust(128, bytes(1)) for h in q['records']]
        try: v += fc.packed(q['name'], q['params'], r, make) != q
        except Exception: v += 1
    for z, w in zip(streams, ref):
        try: s += fc.state(fc.played(make, *z)[0]) != w
        except Exception: s += 1
    print('SILENT ' if not (e or v or s) else 'noticed', name, '| examples', ' '.join(e) or 'none', '| vectors', v, '| of', len(streams), 'streams', s, flush=True)
