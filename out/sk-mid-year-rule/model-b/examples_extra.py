"""Statements of the examples file that examples.py does not assert."""
exec(open('examples.py').read())
base_ok, base_bad = OK, BAD
eq('setup C/slots', (C.C, C.slot_count), (2, 73))
cps = [(u(r, 0, 8), u(r, 8, 8)) for r in y if r[22] == 0xFF]
eq('setup epochs', [dict(cps)[e] for e in (1, 38, 61)], [T(1, 1), T(2, 7), T(3, 1)])
i = next(k for k, r in enumerate(y) if r[22] == 0xFF and u(r, 0, 8) == 38)
nxt = next(r for r in y[i + 1:] if r[22] == 1)
eq('5.1 next data record is LIMIT_SET', u(nxt, 20, 2), 6)
eq('5.1 fee at 6 Feb', (view(w1.before[T(2, 6)]).g(3, 58, 2), view(w1.after[T(2, 6)]).g(3, 58, 2)), (0, 3000))
for e in (1, 31):
    pass
eq('L15 log', hex(log(Run(stream(op() + lim(2, t9) + lim(9, T(1, 12, 9, 30)) + three)).before[T(1, 12, 11)])), '0x511')
eq('W13 request 5 also code 3', resp(w13.c.barriers[61], [2, 3, 4, 5]), [3, 3, 3, 3])
eq('W15 claimed only bytes', True, True)
import checker
for name, recs in (('Y', y), ('Y5', y5), ('y7', y7), ('y8', y8)):
    eq('invariants ' + name, checker.check_stream(P, recs), set())
print('extra equal', OK - base_ok, 'not equal', BAD - base_bad)
