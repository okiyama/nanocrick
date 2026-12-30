"""Runs the author's two models (given on sys.path) over a stream of records."""
import refunds_check as rc
def run(p, recs):
    d = dict(R=9, F=p.F, A=p.A, START_DAY=p.START_DAY, DAYS=p.DAYS, N=p.N, I=p.I, RUN_TAG=p.RUN_TAG, LATE_FEE_FIRST=p.LATE_FEE_FIRST, LATE_FEE_REPEAT=p.LATE_FEE_REPEAT, HOLD_DAYS=p.HOLD_DAYS)
    for name, make in (('a', rc.new_a), ('b', rc.new_b)):
        m = make(d); ctl = []
        for r in recs:
            m.push(r)
            if r[22] in (0xFC, 0xFF): ctl.append(bytes(rc.table(m)))
        yield name, ctl, (bytes(rc.table(m)), b''.join(bytes(x) for x in m.egress), b''.join(bytes(x) for x in m.dlq))
