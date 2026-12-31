"""My model beside the author's two, on raw records."""
import sys, os
sys.dont_write_bytecode = True
AUTH = '/tmp/claude-1000/s/932045526554/scratchpad/cbinsp.ooJH/tm2/gym/card-year/third-model/chargebacks'
sys.path.insert(1, AUTH)
from cardrules import *
from cardrules.records import *
import chargebacks_check as cc
def params(d): return Params(A=d['A'], START_DAY=d['START_DAY'], DAYS=d['DAYS'], N=d['N'], I=d['I'], RUN_TAG=d['RUN_TAG'], LATE_FEE_FIRST=d['LATE_FEE_FIRST'], LATE_FEE_REPEAT=d['LATE_FEE_REPEAT'], HOLD_DAYS=d['HOLD_DAYS'], D=d.get('D', 0), H=d.get('H', 0), SEND_DAYS=d.get('SEND_DAYS', 60), ANSWER_DAYS=d.get('ANSWER_DAYS', 30), TIP_PERCENT=d.get('TIP_PERCENT', 30))
def dic(p, R=23): return dict(R=R, A=p.A, START_DAY=p.START_DAY, DAYS=p.DAYS, N=p.N, I=p.I, D=p.D, RUN_TAG=p.RUN_TAG, LATE_FEE_FIRST=p.LATE_FEE_FIRST, LATE_FEE_REPEAT=p.LATE_FEE_REPEAT, HOLD_DAYS=p.HOLD_DAYS, H=p.H, SEND_DAYS=p.SEND_DAYS, ANSWER_DAYS=p.ANSWER_DAYS, TIP_PERCENT=p.TIP_PERCENT)
def diff(t, u, p):
    for i in range(0, len(t), 64):
        if t[i:i + 64] != u[i:i + 64]:
            b = [j for j in range(64) if t[i + j] != u[i + j]]; return i // 64, b, bytes(t[i:i+64]).hex(), bytes(u[i:i+64]).hex()
def run(d, recs, who='ab', each=None):
    """First record after a control record at which a table differs: (index, which, slot, bytes)."""
    m = Model(d['R'], params(d)); o = {'a': cc.new_a(d), 'b': cc.new_b(d)}; o = {k: v for k, v in o.items() if k in who}; err = {}
    for i, r in enumerate(recs):
        for k, x in list({'me': m, **o}.items()):
            if k in err: continue
            try: x.apply(r) if k == 'me' else x.push(r)
            except Exception as e: err[k] = (i, repr(e))
        if err: return i, 'error', err
        if r[22] != 1 or i == len(recs) - 1:
            for k, x in o.items():
                z = diff(bytes(m.table), cc.table(x), m.p)
                if z: return i, k, z
            if each: each(m, r)
    for k, x in o.items():
        if [bytes(b) for b in m.egress] != [bytes(b) for b in x.egress]: return 'egress', k
        if len(m.dead) != len(x.dlq): return 'dead', k
    return None
