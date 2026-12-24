#!/usr/bin/env python3
"""stats3.py FIRST LAST: what the streams of rand3.py reach, and the invariants V2 to V4, V19, V24, V25, WIRE-145/146."""
import sys, collections
import oracle as o, rand3
from oracle import LEDGER, STATEMENT, APPROVAL, rd

seen, runs_with = collections.Counter(), collections.Counter()
def run(p, fees, R=3, full=False, watch=None):
    m = o.Model(p['A'], p['start_day'], p['days'], p['N'], p['I'], R, 99, full, *fees)
    out = [[], []]
    for i, r in enumerate(p['records']):
        e, d, epoch = m.push(r)
        if e: out[0].append(e)
        if d: out[1].append(d)
        if epoch and watch: watch(m)
    return m, out

def judge(m):
    t, F = m.table, m.fees
    for a in range(m.A):
        L = {k: rd(t, m.ledger(a), f) for k, f in LEDGER.items()}
        v = L['cycles_closed']
        S = [{k: rd(t, m.statement(a, c), f) for k, f in STATEMENT.items()} for c in range(v)]
        posted = sum(rd(t, m.approval(a, n), APPROVAL['posted']) for n in range(m.N))
        assert L['posted_balance'] == posted - L['cycle_payments'] + L['cycle_late_fee'] + sum(s['late_fee'] - s['payments'] for s in S)
        prev = 0
        def fee(c):
            return min(S[c - 1]['minimum_due'], F[any(S[j]['late_fee'] for j in range(max(0, c - 6), c))])
        for c, s in enumerate(S):
            assert s['new_balance'] == prev + s['purchases'] - s['payments'] + s['late_fee']; prev = s['new_balance']
            assert s['minimum_due'] == o.minimum_payment(prev, s['late_fee'])
            assert s['late_fee'] == (fee(c) if c and s['flags'] & 1 else 0)
        assert L['posted_balance'] == prev + L['cycle_purchases'] - L['cycle_payments'] + L['cycle_late_fee']
        assert L['cycle_late_fee'] == (fee(v) if v and L['past_due'] == 1 else 0)

class Watched(o.Model):
    pass
real_tests, real_fees = o.Model.pass_due_tests, o.Model.pass_late_fees
note = None
def tests(self, d):
    failed = real_tests(self, d); t = self.table
    if note is not None:
        for a in range(self.A):
            v = rd(t, self.ledger(a), LEDGER['cycles_closed'])
            if v and rd(t, self.statement(a, v - 1), STATEMENT['due_day']) == d:
                least, paid = rd(t, self.statement(a, v - 1), STATEMENT['minimum_due']), rd(t, self.ledger(a), LEDGER['cycle_payments'])
                note['failed' if a in failed else 'test against 0' if not least else 'met exactly' if least == paid else 'met with more'] += 1
                if a in failed and paid: note['failed after part payment'] += 1
                if a in failed and paid == least - 1: note['failed by one cent'] += 1
    return failed
def fees(self, failed):
    real_fees(self, failed); t = self.table
    if note is None: return
    for a in failed:
        v = rd(t, self.ledger(a), LEDGER['cycles_closed'])
        old = [j for j in range(v) if rd(t, self.statement(a, j), STATEMENT['late_fee'])]
        gap = v - old[-1] if old else None
        note['no fee before' if gap is None else f'last fee {gap} cycles before' if gap in (1, 2, 5, 6, 7, 8) else 'last fee other'] += 1
        amount, least = self.fees[bool(gap and gap <= 6)], rd(t, self.statement(a, v - 1), STATEMENT['minimum_due'])
        note['amount 0' if not amount else 'capped' if amount > least else 'amount equals minimum' if amount == least else 'whole amount'] += 1
        if gap and gap <= 6 and not self.fees[1]: note['repeat amount 0'] += 1
        if a not in self.touched_accounts and not self.full: note['account without a leg in the step'] += 1
o.Model.pass_due_tests, o.Model.pass_late_fees = tests, fees

n = 0
for seed in range(int(sys.argv[1]), int(sys.argv[2]) + 1):
    p, pair, _ = rand3.generate(seed)
    note = here = collections.Counter()
    m, out = run(p, pair, watch=judge)
    note = None
    for k, v in here.items():
        seen[k] += v; runs_with[k] += bool(v)
    seen['dead letters'] += len(out[1]); seen['approved'] += len(out[0]); seen['records'] += len(p['records'])
    m1, out1 = run(p, pair, full=True)
    assert (m1.table, out1) == (m.table, out), ('full scan', seed)
    m2, out2 = run(p, pair, R=2)
    m0, out0 = run(p, (0, 0))
    assert (m2.table, out2) == (m0.table, out0), ('WIRE-146', seed)
    if not here['failed']: assert (m2.table, out2) == (m.table, out), ('WIRE-145', seed)
    elif m2.table != m.table: seen['streams where versions 2 and 3 differ'] += 1
    if out2[0] != out[0]: seen['streams whose egress differs from version 2'] += 1
    n += 1
print(n, 'streams')
for k, v in sorted(seen.items(), key=lambda x: -x[1]): print(f'{v:9} {k}' + (f'  (in {runs_with[k]} streams)' if runs_with[k] else ''))
