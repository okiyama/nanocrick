import sys; sys.path.insert(0, '..')
import j13
from j13 import J, Model, u, seal
import joined_cases as cj
from joined_cases import ns, Records, HOUR, CHIP, KEYED, ONLINE, NEVER, ENTRY_OFF
cj.Geometry = Model
def mark(legs, kind, first=0):
    out = []
    for r in legs:
        r = bytearray(r); r[97] = kind; r[98:100] = first.to_bytes(2, 'little'); out.append(bytes(r))
    return out
def run(par, rows, watch=(), gap=None, cls=Model, days=60):
    par = {**cj.RUN, 'DAYS': days, **par}
    m, k = cls(**par), Records(par); g = m
    rows = [(ns(w), f(k)) for w, f in rows]; out = []; i = 0; ep = 0; seq = 0
    end = max([ns(w) for w in watch])
    t = g.START_NS
    def push(r):
        n, d = len(m.egress), len(m.dlq); m.push(seal(r)); return 'emitted' if len(m.egress) > n else 'dead' if len(m.dlq) > d else '-'
    def rec(until, strict):
        nonlocal i
        while i < len(rows) and (rows[i][0] < until):
            tt, rs = rows[i]; i += 1
            for r in rs if isinstance(rs, list) else [rs]:
                r = bytearray(r); r[0:8] = (i).to_bytes(8,'little'); r[8:16] = tt.to_bytes(8, 'little')
                if u(r,20,2) in (2,3) and r[85] & 1: r[88:96] = J.evidence_a.value(bytes(r))
                out.append((tt, u(r,20,2), push(bytes(r))))
    while t <= end:
        rec(t, True)
        if not gap or not gap(t):
            push(bytes(8) + t.to_bytes(8,'little') + bytes(6) + b'\xFC' + bytes(21) + b'\1' + bytes(83))
            if t % (24*HOUR) == 0:
                ep += 1; push(ep.to_bytes(8,'little') + t.to_bytes(8,'little') + bytes(6) + b'\xFF' + bytes(21) + b'\1' + bytes(83))
        for w in watch:
            if ns(w) == t: show(m, w)
        t += HOUR
    print('  outcomes', [(o[1], o[2]) for o in out])
    return m
def show(m, w):
    a = m.auth(0); led = m.ledger(0)
    s = f"  {w}: open_to_buy {a.open_to_buy} sum {a.standin_sum} count {a.byte38&31} day {a.byte38>>5} left {a.card_left} points {a.entry_points} | holds {led.confirmed_holds} posted {led.posted_balance} breaks {m.world().standin_breaks} recon {m.world().recon_breaks}"
    print(s)
    for n in range(m.N):
        q = m.approval(0, n)
        if any(m.t[q.o:q.o+64]): print(f"      {n}: legs {q.legs} pres {q.presentation} req {q.request_amount} state {q.state} resp {q.response} flags {q.flags} hold {q.hold} posted {q.posted} first_no {q.first_number} first_day {q.first_day} settled {q.settled_s}")
O = lambda k: k.open(0, 100_000, 15)
if __name__ == '__main__':
    for R in (13, 17):
        print(R, 'late extension of 0, advised with 0')
        run(dict(R=R), [('31 Dec 23:00', O), ('1 Jan 09:30', lambda k: mark(k.ask(0,0,15_000),1)), ('20 Jan 09:30', lambda k: mark(k.ask(0,1,0,ms=9000),2,0)),
            ('20 Jan 12:10', lambda k: k.advice(0,1,0)), ('22 Jan 12:10', lambda k: k.clear(0,0,15_000))], ['20 Jan 10:00','20 Jan 13:00','21 Jan 00:00','22 Jan 13:00'])
    print('17: late answer of 0')
    for z in (False, True):
        class M(Model): LATE_ZERO = z
        run(dict(R=17), [('31 Dec 23:00', O), ('1 Jan 09:30', lambda k: mark(k.ask(0,0,15_000),1)), ('20 Jan 09:30', lambda k: mark(k.ask(0,1,0,ms=9000),2,0)),
            ('20 Jan 09:31', lambda k: k.late(0,1,0)), ('22 Jan 12:10', lambda k: k.clear(0,0,15_000))], ['20 Jan 10:00','22 Jan 13:00'], cls=M)
    print('17: block, extension of 10,000 stand-in approved joins a bearer outside the block')
    for b in ('request', 'record'):
        class M(Model): BLOCK = b
        run(dict(R=17), [('31 Dec 23:00', O), ('1 Jan 09:30', lambda k: mark(k.ask(0,0,15_000),1)), ('20 Jan 09:30', lambda k: mark(k.ask(0,1,10_000,ms=9000),2,0)),
            ('20 Jan 09:40', lambda k: k.advice(0,1,10_000)), ('20 Jan 09:50', lambda k: k.ask(0,2,100))], ['20 Jan 10:00','21 Jan 00:00'], cls=M)
