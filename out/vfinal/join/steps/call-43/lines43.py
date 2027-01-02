"""The invariant lines that call 43 made true, as predicates over a table of joined model A and the table at the barrier before:
DV8 (DISP-131 with its clauses for versions 14 and 15), VR1 in the form of PAYOUT-078, VR7 (PAYOUT-079) and VC10 for a refund.

check(m) -> names of what does not hold; it keeps the table before on the model.  A barrier is every TICK here.
python3 lines43.py self      plants a wrong table for each predicate and sees that it is named (JOINED set)
OLD=1 in the environment: the lines as they stood before call 43 (to see that they called right tables wrong)."""
import os
import sys
sys.path.insert(0, os.environ['JOINED'])
OLD = bool(os.environ.get('OLD'))
u = lambda b, o, n=4, s=False: int.from_bytes(b[o:o + n], 'little', signed=s)


def snap(m):
    out = {'R': {}, 'D': {}, 'P': {}, 'v': {}}
    for a in range(m.A):
        out['v'][a] = m.ledger(a).cycles_closed
        for q in m.refunds(a):
            out['R'][q.o] = bytes(m.t[q.o:q.o + 64])
        for d in m.disputes(a):
            out['D'][d.o] = bytes(m.t[d.o:d.o + 64])
        if m.R >= 15:
            for _, y in m.places(a):
                out['P'][y.o] = y.state
    return out


def check(m, keep=True):
    now, old, out = snap(m), getattr(m, '_l43', None), []
    R = m.R
    for a in range(m.A):
        rs = [b for o, b in now['R'].items() if m.Q0 * 64 + a * m.F * 64 <= o < m.Q0 * 64 + (a + 1) * m.F * 64]
        ds = [b for o, b in now['D'].items() if m.D0 * 64 + a * m.D * 64 <= o < m.D0 * 64 + (a + 1) * m.D * 64]
        # VR1 in the form of PAYOUT-078 (DISP-164)
        for b in rs:
            legs, app, amount, debit, stays, state, new = b[0], u(b, 4), u(b, 8), u(b, 28), u(b, 36, 4, True), b[48], u(b, 56)
            if not legs & 1:
                continue
            free = state in (1, 2) if not OLD else state == 1
            if debit and (not app or not free):
                out.append('VR1 debit on a refund that is neither credited nor taken back')
            if OLD and state == 2 and stays:                # read as the two refunds of PAYOUT-144: the credited one has amount 0 and debit -stays
                if -stays > 0 and new - min(new, amount - debit - stays) + -stays > 0:
                    out.append('VR1 new_part + debit above refund_amount, on the piece of PAYOUT-144')
            elif state in (1, 2) and app and new + debit > amount:
                out.append('VR1 new_part + debit above refund_amount')
        for b in ds:
            state, reason, app, disputed, refunded, credited = b[48], b[1], u(b, 4), u(b, 28), u(b, 36), u(b, 60)
            if not 1 <= state <= 6:
                continue
            if refunded > disputed - credited:
                out.append('VR1 refunded above disputed less credited')
            named = [q for q in rs if q[0] & 1 and u(q, 4) == app]
            stands = any(q[48] == 1 or q[48] == 2 and u(q, 36, 4, True) for q in named)      # PAYOUT-144: what stays is a credited refund
            went = any(q[48] == 2 for q in named)
            if refunded and (reason == 4 or not (stands or state > 1 and went)):
                out.append('VR1 refunded where no credited refund names the approval')
        for app in {u(q, 4) for q in rs if q[0] & 1 and u(q, 4)}:
            won = sum(u(b, 60) for b in ds if u(b, 4) == app and b[48] > 1 and b[1] != 4)
            raw = sum(u(q, 28) for q in rs if q[0] & 1 and u(q, 4) == app and q[48] == 1)
            pieces = raw + sum(-u(q, 36, 4, True) for q in rs if q[0] & 1 and u(q, 4) == app and q[48] == 2)
            if raw > won:
                out.append('VR1 debits of the credited refunds above the credits (slots)')
            if pieces > won:
                out.append('VR1 debits of the credited refunds above the credits (with the pieces of PAYOUT-144)')
    if old:
        for o, b in old['R'].items():
            n = now['R'][o]
            if b[0] & 1:
                if n[4:20] != b[4:20]:
                    out.append('VR7 bytes 4 to 19')
                if b[48] == 1 and n[28:32 if OLD else 36] != b[28:32 if OLD else 36]:
                    out.append('VR7 bytes 28 to 35 of a credited refund')
                if b[48] in (1, 2) and (n[50], n[52:60], n[49] & 7) != (b[50], b[52:60], b[49] & 7):
                    out.append('VR7 bytes 50, 52 to 59, marks')
            if b[48] == 2 and n != b:
                out.append('VC10 a refund that was taken back changed')
        for a in range(m.A):
            back_now = lambda app: any(q[0] & 1 and u(q, 4) == app and q[48] == 2 and old['R'][o][48] != 2 for o, q in now['R'].items())
            returned = any(s == 2 and old['P'].get(o) != 2 for o, s in now['P'].items()
                           if m.M0 * 64 + a * (m.PLACES + 1) * 64 <= o < m.M0 * 64 + (a + 1) * (m.PLACES + 1) * 64) if R >= 15 else False
            for o, b in old['D'].items():
                if not m.D0 * 64 + a * m.D * 64 <= o < m.D0 * 64 + (a + 1) * m.D * 64:
                    continue
                n = now['D'][o]
                aside = R >= 15 and returned and 1 <= n[48] <= 6 and not OLD
                mask = lambda x: bytes([x[27] & (0xFE if aside else 0xFF)])
                if b[48] > 1:                               # ended or refused
                    same = mask(n) + n[28:36] + n[48:56] == mask(b) + b[28:36] + b[48:56]
                    if not same:
                        out.append('DV8 an ended dispute changed')
                    if n[36:40] != b[36:40] and not (not OLD and R >= 14 and 2 <= b[48] <= 6 and back_now(u(b, 4))):
                        out.append('DV8 refunded of an ended dispute changed')
                    rose = (u(n, 56), u(n, 40, 8, True)) != (u(b, 56), u(b, 40, 8, True))
                    if rose and not (b[49] >= old['v'][a] and u(n, 56) >= u(b, 56) and u(n, 40, 8, True) >= u(b, 40, 8, True)):
                        out.append('DV8 the credited charges of an ended dispute changed')
                    if n[60:64] != b[60:64]:
                        out.append('DV8 credited of an ended dispute changed')
                elif b[48] == 1:
                    if mask(n) + n[28:36] + n[52:56] != mask(b) + b[28:36] + b[52:56]:
                        out.append('DV8 an open dispute changed in marks, disputed, turn, beside, opened_on or resolve_on')
    if keep:
        m._l43 = now
    return out


def self_test():
    import joined_a
    import joined_payouts as jp
    seen = set()
    for seed, R in [(4299000 + i, 14 + i % 2) for i in range(60)]:
        par, recs = jp.drawn(seed, R)
        m = joined_a.Model(**par)
        for x in recs:
            m.push(x)
            if x[22] == 0xFC:
                bad = check(m)
                assert not bad, (seed, bad)
        base = bytes(m.t)

        def poke(o, f, name):
            m.t[:] = base
            m._l43 = None
            check(m)
            f(o)
            got = check(m, keep=False)
            if any(g.startswith(name) for g in got):
                seen.add(name)
            m.t[:] = base
        for q in m.refunds(0):
            o = q.o
            if q.state == 1:
                poke(o, lambda o: m.t.__setitem__(slice(o + 32, o + 36), (q.posted_then + 1).to_bytes(4, 'little')), 'VR7 bytes 28 to 35')
                poke(o, lambda o: m.t.__setitem__(slice(o + 56, o + 60), (1).to_bytes(4, 'little')), 'VR7 bytes 50')
            if q.state == 2:
                poke(o, lambda o: m.t.__setitem__(slice(o + 40, o + 41), b'\1'), 'VC10')
            if q.state == 1:                                # as a refund that is received and not credited, with a debit

                def uncredited(o):
                    m.t[o + 48] = 0
                    m.t[o + 28:o + 32] = (5).to_bytes(4, 'little')
                poke(o, uncredited, 'VR1 debit')
            if q.state and q.approval_slot:
                poke(o, lambda o: m.t.__setitem__(slice(o + 28, o + 32), (q.refund_amount + 1).to_bytes(4, 'little')), 'VR1 new_part')
        for d in m.disputes(0):
            o = d.o
            if d.state > 1:
                poke(o, lambda o: m.t.__setitem__(slice(o + 36, o + 40), (d.refunded + 1).to_bytes(4, 'little')), 'DV8 refunded')
                poke(o, lambda o: m.t.__setitem__(slice(o + 27, o + 28), bytes([d.marks ^ 1])), 'DV8 an ended')
                poke(o, lambda o: m.t.__setitem__(slice(o + 60, o + 64), (d.credited + 1).to_bytes(4, 'little')), 'DV8 credited')
            if d.state == 1:
                poke(o, lambda o: m.t.__setitem__(slice(o + 27, o + 28), bytes([d.marks ^ 1])), 'DV8 an open')
            if 1 <= d.state <= 6:
                poke(o, lambda o: m.t.__setitem__(slice(o + 36, o + 40), (d.disputed + 1).to_bytes(4, 'little')), 'VR1 refunded above')
    want = {'VR7 bytes 28 to 35', 'VR7 bytes 50', 'VC10', 'VR1 debit', 'VR1 new_part', 'DV8 refunded', 'DV8 an ended', 'DV8 credited', 'DV8 an open', 'VR1 refunded above'}
    print('planted tables named:', sorted(seen), '| never planted or never named:', sorted(want - seen))
    return want <= seen


if __name__ == '__main__':
    sys.exit(not self_test())
