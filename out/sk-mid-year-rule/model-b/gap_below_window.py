"""AUTH-059 on a request below window_base: no worked example tells the two readings apart."""
import model as m
exec(open('spec_worked.py').read().split("ok = bad = 0")[0])
P = dict(A=2, START_DAY=21184, DAYS=31, N=4, I=4, R=4)
t = lambda h, mi: T(2028, 1, 1, h, mi)
data = both(P, 7, 1000, t(9, 0)) + [record(2, t(10, 10), 1, 6, pv=1), appr_rec(P, 2, 7, 1000, t(10, 20))] + both(P, 8, 1000, t(10, 30))
src = open('model.py').read()
old = "within = self.limit_test(s, n) if self.R >= 4 else True"
assert src.count(old) == 1
for name, code in (('text (AUTH-059)', src), ('below-window not tested', src.replace(old, old.replace("self.R >= 4 ", "self.R >= 4 and n >= self.g(s, 2, 2) ")))):
    g = {'__name__': 'x'}
    exec(code, g)
    m.Card = g['Card']
    c = run(P, data, T(2028, 1, 1, 11), 1_000_000)
    print(name, 'claimed', tuple(c.g(1, o, 2) for o in (40, 42, 44)), 'response of request 1', c.g(c.appr(0, 1), 49, 1), 'egress', len(c.egress))
