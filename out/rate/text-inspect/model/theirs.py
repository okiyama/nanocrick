"""The author's two models on my records.  dir = .../third-model/second-rate of a scratch copy."""
import sys, os, dataclasses
def load(d):
    if d not in sys.path: sys.path.insert(0, d)
    import rate_check as rc
    return rc
def names(p, R):
    x = dict(R=R, A=p.A, START_DAY=p.START_DAY, DAYS=p.DAYS, N=p.N, I=p.I, RUN_TAG=p.RUN_TAG, LATE_FEE_FIRST=p.LATE_FEE_FIRST, LATE_FEE_REPEAT=p.LATE_FEE_REPEAT, HOLD_DAYS=p.HOLD_DAYS)
    return x
def theirs(p, recs, d, R=16):
    rc = load(d); q = names(p, R)
    if R == 16: q['OFFERS'] = p.OFFERS or 0
    for name, make in (('rate_a', rc.new_a), ('rate_b', rc.new_b)):
        m = make(q); at = []
        for r in recs:
            m.push(r)
            if r[22] == 0xFC: at.append(bytes(rc.table(m)))
        yield name, at, (bytes(rc.table(m)), b''.join(m.egress), b''.join(m.dlq))
