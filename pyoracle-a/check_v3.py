"""Over random streams: the old program against the new one for R 1 and 2, R 2 against R 3 with both amounts 0 (WIRE-146),
fees ignored below version 3 (WIRE-144), and the invariants V2, V3, V4, V19, V24, V25 written apart from the model."""
import sys; sys.path[:0] = ['.', 'scratch']
import importlib.util, rand3, oracle as o
s = importlib.util.spec_from_file_location('old', 'scratch/oracle-v2.py'); old = importlib.util.module_from_spec(s); s.loader.exec_module(old)
def run(mod, p, data, look=None):
    m = mod.Model(p); t = bytearray(64*p.slot_count); eg = []; dl = []; snaps = []
    for i in range(0, len(data), 128):
        e, d, b = m.push(data[i:i+128])
        if e: eg.append(e)
        if d: dl.append(d)
        if b:
            m.write_changes(t); snaps.append(hash(bytes(t)))
            if look: look(p, t)
    return eg, dl, snaps, bytes(t)
def invariants(p, t):
    sl = lambda k, i: k.unpack(bytes(t[64*i:64*i+64]))
    for a in range(p.A):
        l = sl(o.Ledger, p.ledger(a)); n = l.cycles_closed; z = [sl(o.Statement, p.statement(a, c)) for c in range(n)]
        posted = sum(int.from_bytes(t[64*p.approval(a, i)+56:64*p.approval(a, i)+60], 'little') for i in range(p.N))
        def fee(c):
            near = [y.late_fee for y in z[max(0, c-6):c] if y.late_fee]
            return min(z[c-1].minimum_due, p.LATE_FEE_REPEAT if near else p.LATE_FEE_FIRST)
        assert l.posted_balance == posted - l.cycle_payments + l.cycle_late_fee - sum(y.payments for y in z) + sum(y.late_fee for y in z), 'V2'
        prev = 0
        for c, y in enumerate(z):
            assert y.previous_balance == prev and y.new_balance == prev + y.purchases - y.payments + y.late_fee, 'V3'
            b = prev = y.new_balance
            assert y.minimum_due == (0 if b <= 0 else min(b, 99999999, max(2500, b//100+y.late_fee))), 'V19'
            assert y.late_fee == (fee(c) if c and y.flags & 1 else 0), 'V24'
        assert l.posted_balance == prev + l.cycle_purchases - l.cycle_payments + l.cycle_late_fee, 'V4'
        assert l.cycle_late_fee == (fee(n) if n and l.past_due == 1 else 0), 'V25'
tot = {}; lo, hi = int(sys.argv[1]), int(sys.argv[2]); size = 0; largest = 0
for seed in range(lo, hi):
    data, text, m = rand3.generate(seed); q = o.read_params(text.encode()); size += len(data); largest = max(largest, len(data))
    for k, v in rand3.stats(m).items(): tot[k] = tot.get(k, 0)+v
    P = lambda mod, R, *f: mod.Params(q.A, q.START_DAY, q.DAYS, q.N, q.I, R, 5, *f)
    run(o, P(o, 3, q.LATE_FEE_FIRST, q.LATE_FEE_REPEAT), data, invariants)
    for R in (1, 2): assert run(old, P(old, R), data) == run(o, P(o, R, 10**9, -5), data), (seed, R)
    assert run(o, P(o, 2), data) == run(o, P(o, 3, 0, 0), data), (seed, 'zero fees')
print(hi-lo, 'streams, all checks hold;', size//128, 'records, largest', largest//128, tot)
