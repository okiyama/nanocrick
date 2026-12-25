"""W7 says a program that refuses everything after a restart passes W6. Run that program on W6."""
exec(open('examples.py').read().split('\nwa = Run')[0].split('\ndef L(name')[0])
src = open('examples.py').read()
exec(src[src.index('# Year Y'):src.index('def sha(')])
class Refuses(m.Card):
    dead_all = False
    def limit_test(self, s, n):
        r = super().limit_test(s, n)
        return False if self.dead_all else r
m.Card = Refuses
def cut(d): d.dead_all = True
y = Y()
w1 = Run(y)
bad = Run(y, dict(P, R=3), {38: 4}, kill=40, at_kill=cut)
ids = lambda c: [u(e, 68, 4) - 9 for e in c.egress]
print('W1 egress', ids(w1.c), ' refuse-after-restart egress', ids(bad.c), ' equal:', ids(w1.c) == ids(bad.c))
v = view(bad.c.barriers[61]); print('request 5 response', v.g(v.appr(0, 5), 49, 1))
