import sys; sys.path.insert(0, sys.argv[1]); sys.path.insert(0, sys.argv[1] + '/../approval-parts')
import inspect, textwrap, refunds_a as A, refunds_interest as I, refunds_examples as ex
src = textwrap.dedent(inspect.getsource(A.Model.credit)); tick = textwrap.dedent(inspect.getsource(A.Model.tick))
NEW = "r.new_part = max(0, min(in_cycle - T_new, r.refund_amount - max(0, earlier - (T - T_new))))"
def fn(s, name, *prs):
    for a, b in prs: assert s.count(a) == 1, a; s = s.replace(a, b)
    g = dict(A.__dict__); exec(s.replace('super()', 'super(Model, self)'), g); return g[name]
OTH = "others = [o for o in self.credited(a) if o.approval_slot == r.approval_slot]"
loop = "for k in range(self.F):"
W = {'newest first': ('RF17', 'credit', fn(src, 'credit', (NEW, "r.new_part = max(0, min(in_cycle - T_new, r.refund_amount))"))),
 'every refund old': ('RF2', 'credit', fn(src, 'credit', (NEW, "r.new_part = 0"))),
 'only this cycle given back': ('RF44', 'credit', fn(src, 'credit', (NEW, NEW.replace('T - T_new', 'sum(o.refund_amount for o in others if o.credited_cycle == c) - T_new')))),
 'nothing earlier given back': ('RF19', 'credit', fn(src, 'credit', (NEW, NEW.replace(' - (T - T_new)', '')))),
 'last number first': ('RF48', 'tick', fn(tick, 'tick', (loop, 'for k in range(self.F)[::-1]:'))),
 'unnamed uses up': ('RF57', 'credit', fn(src, 'credit', (OTH, OTH.replace('== r.approval_slot', 'in (0, r.approval_slot)')))),
 'OVER at equality': ('RF1', 'credit', fn(src, 'credit', ('> q.posted', '>= q.posted')))}
CR = '            for k in range(self.F):\n                r = self.slots.get(self.Q0 + a * self.F + k)\n                if r is not None and r.legs & 1 and r.state == 0:\n                    self.credit(a, r, led, (S - 1) // DAY_NS, first)\n'
CR = textwrap.indent(textwrap.dedent(CR), ' ' * 8)
assert tick.count(CR) == 1, tick
first = '        self.window_close(a, w)\n'
W['before the approvals'] = ('RF47', 'tick', fn(tick.replace(CR, ''), 'tick', (first, first + CR)))
def run(cls, sec):
    par, evs, _ = ex.records(sec); m, out = cls(**par), []
    for r, *_ in evs:
        m.push(r)
        if r[22] == 0xFF: out.append((m.sum, {k: v[0] for k, v in m.cut.items()}, [m.statement(0, c).late_fee for c in range(m.C)]))
    return out
secs = {s.split(':')[0]: s for s in ex.sections()}
secs = {k.replace('## ', '').strip(): v for k, v in secs.items()}
class Base(A.Model): pass
for name, (e, meth, f) in W.items():
    right = run(I.Model, secs[e])
    old = getattr(A.Model, meth); f.__globals__['Model'] = A.Model
    setattr(A.Model, meth, f)
    try: wrong = run(I.Model, secs[e])
    finally: setattr(A.Model, meth, old)
    d = [i for i, (x, y) in enumerate(zip(right, wrong)) if x[:2] != y[:2]]
    print(f'{name:30}{e:6} checkpoints that differ: {len(d)} of {len(right)}', *( [ 'first', d[0] + 1, right[d[0]][:2], wrong[d[0]][:2]] if d else []))
