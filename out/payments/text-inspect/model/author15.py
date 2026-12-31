"""Adapter: the author's pay_a and pay_b beside my model, on real records."""
import sys
def par(p): return dict(R=15, A=p.A, START_DAY=p.START_DAY, DAYS=p.DAYS, N=p.N, I=p.I, RUN_TAG=p.RUN_TAG, LATE_FEE_FIRST=p.LATE_FEE_FIRST, LATE_FEE_REPEAT=p.LATE_FEE_REPEAT, HOLD_DAYS=p.HOLD_DAYS, PLACES=p.PLACES)
def compare(p, recs, ctl, m):
    import pay_check as pc
    for name, x in (('a', pc.new_a(par(p))), ('b', pc.new_b(par(p)))):
        i = 0; out = None
        for r in recs:
            x.push(r)
            if r[22] in (0xFC, 0xFF):
                if out is None and bytes(pc.table(x)) != ctl[i]: out = i
                i += 1
        if out is not None: yield name, 'table'
        if b''.join(map(bytes, x.egress)) != b''.join(m.egress): yield name, 'egress'
        if b''.join(map(bytes, x.dlq)) != b''.join(m.dead): yield name, 'dead letters'
    if p.A * p.DAYS <= 130:                                      # the author's invariants on my streams, on some
        for v in pc.judged(par(p), recs, each=12): yield 'invariants', v
