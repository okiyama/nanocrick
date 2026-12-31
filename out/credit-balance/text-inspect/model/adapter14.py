"""Runs the author's two models (their directory on sys.path) over a stream of records."""
import credit_check as cc
def run(p, recs, R=14):
    d = dict(R=R, F=p.F, A=p.A, START_DAY=p.START_DAY, DAYS=p.DAYS, N=p.N, I=p.I, RUN_TAG=p.RUN_TAG, LATE_FEE_FIRST=p.LATE_FEE_FIRST, LATE_FEE_REPEAT=p.LATE_FEE_REPEAT, HOLD_DAYS=p.HOLD_DAYS, PAYOUT_DAYS=p.PD, PAYOUT_CYCLES=p.PC)
    for name, make in (('a', cc.new_a), ('b', cc.new_b)):
        m = make(d); ctl = []
        for r in recs:
            m.push(r)
            if r[22] in (0xFC, 0xFF): ctl.append(bytes(cc.table(m)))
        yield name, ctl, (bytes(cc.table(m)), b''.join(bytes(x) for x in m.egress), b''.join(bytes(x) for x in m.dlq))
