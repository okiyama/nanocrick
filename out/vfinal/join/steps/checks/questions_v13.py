#!/usr/bin/env python3
"""The cases behind the open questions 1 to 5 of steps/13.md, on the joined model A with version 13 (approval-kinds/kinds_joined.py).
Each prints the slots after the steps named; where the question has another value, the second run has it.

python3 questions_v13.py TREE    (TREE: a checkout of the line)"""
import sys
sys.dont_write_bytecode = True
sys.path.insert(0, sys.argv[1] + '/gym/card-year/third-model/approval-kinds')
import kinds_joined as K
from kinds_joined import J, Model, u, seal
import joined_cases as cj
from joined_cases import ns, Records, HOUR, CHIP, KEYED, NEVER, ENTRY_OFF
cj.Geometry = Model


class LateZero(Model):
    """A late answer of 0 is taken."""
    def application(self, r):
        if u(r, 20, 2) == 17 and u(r, 24, 8) == 0:
            r = bytearray(r)
            r[24] = 1
        return super().application(bytes(r))


class ByRecord(Model):
    """A block's end compares the amounts of the records."""
    def __init__(self, *a, **k):
        self.asked = {}
        super().__init__(*a, **k)

    def auth_record(self, r):
        s = self.at(u(r, 16, 4))
        if not s.legs & 1:
            self.asked[s.o] = u(r, 24, 8)
        super().auth_record(r)

    def move_block(self, a, s, led, closed, w):
        keep = {}
        for n in range(led.block_first - 1, s.window_base) if s.byte38 >> 5 > 4 or (s.byte38 >> 5) and (s.byte38 >> 5) + closed > 4 else ():
            q = self.approval(a, n)
            keep[q.o] = q.request_amount
            q.request_amount = self.asked.get(q.o, q.request_amount)
        super().move_block(a, s, led, closed, w)
        for o, v in keep.items():
            self.t[o + 4:o + 8] = v.to_bytes(4, 'little')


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
    print('17: late answer of 0')
    for M in (Model, LateZero):
        run(dict(R=17), [('31 Dec 23:00', O), ('1 Jan 09:30', lambda k: mark(k.ask(0,0,15_000),1)), ('20 Jan 09:30', lambda k: mark(k.ask(0,1,0,ms=9000),2,0)),
            ('20 Jan 09:31', lambda k: k.late(0,1,0)), ('22 Jan 12:10', lambda k: k.clear(0,0,15_000))], ['20 Jan 10:00','22 Jan 13:00'], cls=M)
    print('17: block, extension of 10,000 stand-in approved joins a bearer outside the block')
    for M in (Model, ByRecord):
        run(dict(R=17), [('31 Dec 23:00', O), ('1 Jan 09:30', lambda k: mark(k.ask(0,0,15_000),1)), ('20 Jan 09:30', lambda k: mark(k.ask(0,1,10_000,ms=9000),2,0)),
            ('20 Jan 09:40', lambda k: k.advice(0,1,10_000)), ('20 Jan 09:50', lambda k: k.ask(0,2,100))], ['20 Jan 10:00','21 Jan 00:00'], cls=M)
    card = lambda kind, lim: (lambda k: k.issue(0, 3, kind, 3, lim))
    # kinds: 4 reusable, 5 single use
    base = lambda kind, lim: [('31 Dec 23:00', O), ('31 Dec 23:10', card(kind, lim))]
    print('single use, 13, extension for 0')
    run(dict(R=13), base(5, 50_000) + [('1 Jan 09:30', lambda k: mark(k.ask(0,0,15_000,KEYED,cls=3),1)), ('20 Jan 09:30', lambda k: mark(k.ask(0,1,0,KEYED,cls=3),2,0))], ['1 Jan 10:00','20 Jan 10:00'])
    print('20: points used by an extension for 0; card_left below zero')
    run(dict(R=20), base(4, 10_000) + [('1 Jan 09:30', lambda k: mark(k.ask(0,0,10_000,KEYED,cls=3),1)), ('20 Jan 09:30', lambda k: mark(k.ask(0,1,5_000,KEYED),2,0)), ('21 Jan 09:30', lambda k: mark(k.ask(0,2,0,KEYED,cls=3),2,0))], ['1 Jan 10:00','20 Jan 10:00','21 Jan 10:00'])
