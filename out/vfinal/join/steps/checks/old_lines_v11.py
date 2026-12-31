#!/usr/bin/env python3
"""Lines older than version 11 held against the tables of the worked examples of version 11: E1 to E97 with no place for a refund and RD1 to
RD11 with eight, by the disputes model A (disputes_a.py, disputes_refunds.py), which gives every stated value.  Each line is a predicate of
its own words, tried on every accepted and every refused record and on every step.  `ENDED` are lines that the text ends at 10 or below:
they must be broken, or the check cannot find anything.

python3 old_lines_v11.py TREE    (TREE: a checkout of the line)"""
import collections
import os
import re
import sys
sys.dont_write_bytecode = True
sys.path.insert(0, sys.argv[1] + '/gym/card-year/third-model/disputes')
import disputes_examples as ex
import disputes_refunds as R
import disputes_a as A
from disputes_a import u, F, crc, DAY_NS
F['REFUND'].setdefault('debit', (28, 4, 0))
ENDED = {'INTEREST-076', 'REFUND-017', 'REFUND-020', 'REFUND-054', 'REFUND-059', 'REFUND-062', 'REFUND-065', 'INTEREST-054', 'REFUND-046', 'REFUND-047',
         'REFUND-048', 'REFUND-050', 'REFUND-088', 'INTEREST-036', 'INTEREST-073', 'REFUND-084', 'REFUND-085', 'FRONT-043'}
used, hits, name = collections.Counter(), collections.defaultdict(lambda: collections.defaultdict(list)), ''


def g(b, kind, f):
    o, n, s = F[kind][f]
    return int.from_bytes(b[o:o + n], 'little', signed=bool(s))


def same(b, c, *spans): return all(b[i:j] == c[i:j] for i, j in spans)


z = bytes(64)


class Watch:
    def snap(m): return {h: bytes(s.b) for h, s in m.slots.items()}

    def say(m, line, ok, *what):
        used[line] += 1
        if not ok:
            hits[line][name].append(what)

    def push(m, rec):
        rec = bytes(rec)
        if m.R != 11 or m.ended:
            return super().push(rec)
        old, e, d, clean = m.snap(), len(m.egress), len(m.dlq), m.clean
        did = super().push(rec)
        new, out, bad = m.snap(), m.egress[e:], m.dlq[d:]
        changed = {h for h in new if new[h] != old.get(h, z)}
        o, w = lambda h: old.get(h, z), lambda h: new.get(h, z)
        say, st, cat, dom = m.say, rec[22], u(rec, 20, 2), u(rec, 16, 4)
        x = int.from_bytes(rec[24:32], 'little', signed=True)
        if bad:
            q = bad[0]
            say('WIRE-086 WIRE-087', not changed and not out)
            say('WIRE-088', len(bad) == 1 and q[:45] == rec[:45] and q[48:] == rec[48:])
            say('WIRE-089 WIRE-090', q[45] == (0 if u(q, 46, 2) == 11 else 255))
            return did
        if st in (0xFF, 0xFE):
            say('WIRE-060 WIRE-061', not changed)
            if st == 0xFF:
                m.barrier(new, clean)
            return did
        if st == 0xFC:
            m.ticked(rec, did, old, new, changed)
            return did
        if st != 1:
            return did
        # an accepted data record
        say('WIRE-068 WIRE-069', rec[44] & 1 == 1 and m.OPEN_NS <= u(rec, 8, 8) < m.END_NS)
        say('WIRE-073', 1 <= x <= 99_999_999 or cat == 10, x)
        say('REFUND-017', cat in (1, 2, 3, 4, 5, 6, 7, 8, 11), 'kind', cat)
        say('WIRE-074 up to 9: secondary_value 0', cat in (9, 10) or u(rec, 32, 8) == 0, cat)
        say('WIRE-112', changed <= {dom}, changed, dom)
        b, c, kind = o(dom), w(dom), m.kind(dom)
        say('FRONT-043 an accepted record writes AUTH, LEDGER, APPROVAL and REFUND alone', b == c or kind in ('AUTH', 'LEDGER', 'APPROVAL', 'REFUND'), kind)
        if cat != 1:
            say('INTEREST-011', all(o(1 + a)[6:8] == w(1 + a)[6:8] for a in range(m.A)))
        if cat != 2:
            say('LIMIT-019 AUTH-007 AUTH-040 AUTH-047 AUTH-052 REFUND-027 PARTS no egress', not out, 'kind', cat)
        if kind == 'APPROVAL':
            say('REFUND-030 -033 intake leaves bytes 32..64', b[32:] == c[32:])
        if cat == 1:
            say('AUTH-001 -006', b == c if b[0] else c[0] == 1 and c[1] == rec[64] and u(c, 24, 4) == x and same(b, c, (2, 6), (16, 24), (28, 32)))
        if cat == 3:
            say('AUTH-033 -039', b == c if b[0] & 1 else c[0] == b[0] | 1 and u(c, 4, 4) == x and c[12:16] == rec[72:76] and c[2:4] == rec[76:78]
                and u(c, 8, 4) == m.sec(u(rec, 8, 8)) and same(b, c, (16, 64)))
        if cat == 5:
            say('OPS-041 SETTLE-065', same(b, c, (0, 32), (40, 64)))
        if cat == 11:
            say('REFUND-025 -026', b == c if b[0] & 1 else c[0] == 1 and c[4:8] == rec[68:72] and u(c, 8, 4) == x and u(c, 12, 4) == m.sec(u(rec, 8, 8))
                and c[16:20] == rec[72:76] and same(b, c, (1, 4), (20, 64)))
            say('REFUND-029', all(m.kind(h) == 'REFUND' for h in changed))
        if cat == 2 and did == 'code 1':
            say('AUTH-019', g(c, 'AUTH', 'holds_window') - g(b, 'AUTH', 'holds_window') == x)
            say('AUTH-021 one response', len(out) == 1 and u(out[0], 40, 4) == crc(out[0]))
            say('AUTH-026 open_to_buy', x <= g(b, 'AUTH', 'open_to_buy') - g(b, 'AUTH', 'holds_window'))
        return did

    def ticked(m, rec, did, old, new, changed):
        say, o, w = m.say, lambda h: old.get(h, z), lambda h: new.get(h, z)
        if did != 'tick':
            say('SETTLE-005', changed <= {0} and same(o(0), w(0), (8, 24), (28, 64)))
            return
        S, p = u(rec, 8, 8), u(o(0), 8, 8) or m.START_NS
        closes, now, NF = range(p // DAY_NS, S // DAY_NS), m.sec(S), getattr(m, 'F', 0)
        say('REFUND-054 a step writes WORLD, AUTH, LEDGER, STATEMENT, APPROVAL and REFUND alone', all(m.kind(h) in
            ('WORLD', 'AUTH', 'LEDGER', 'STATEMENT', 'APPROVAL', 'REFUND') for h in changed), {m.kind(h) for h in changed})
        say('SETTLE-007 -009', u(w(0), 8, 8) == S and u(w(0), 16, 4) == u(o(0), 16, 4) + 1 and u(w(0), 20, 4) == u(o(0), 20, 4) + len(closes))
        for a in range(m.A):
            m.account(a, S, p, closes, now, NF, o, w)

    def account(m, a, S, p, closes, now, NF, o, w):
        say, L, Z, P = m.say, lambda q, f: g(q, 'LEDGER', f), lambda q, f: g(q, 'STATEMENT', f), lambda q, f: g(q, 'APPROVAL', f)
        b, c, lb, lc = o(1 + a), w(1 + a), o(1 + m.A + a), w(1 + m.A + a)
        led = m.ledger(a)
        h0 = next(h for h, s in m.slots.items() if s is led)
        lb, lc = o(h0), w(h0)
        stat = [next(h for h, s in m.slots.items() if s is m.statement(a, i)) for i in range(L(lc, 'cycles_closed')) if i < m.C]
        say('SETTLE-022', same(b, c, (0, 2), (4, 8), (24, 28)))
        say('LIMIT-040', same(b, c, (40, 42), (44, 48)))
        say('SETTLE-019 -021', not any(c[16:24]) and not any(c[28:32]) and c[2:4] == b[4:6])
        say('SETTLE-055 open_to_buy', g(c, 'AUTH', 'open_to_buy') == g(c, 'AUTH', 'credit_limit') - L(lc, 'posted_balance') - L(lc, 'confirmed_holds'))
        v0, v1 = L(lb, 'cycles_closed'), L(lc, 'cycles_closed')
        posted = holds = 0
        for n in range(m.N):
            h = m.P0 + a * m.N + n
            q, r = o(h), w(h)
            say('REFUND-055 APPROVAL', q[:32] == r[:32] and q[36:48] == r[36:48])
            dp = P(r, 'posted') - P(q, 'posted')
            posted += dp
            holds += P(r, 'hold')
            lcp, lcy = (lambda t: u(t, 32, 4)), (lambda t: t[51])
            if NF:
                if dp:
                    say('REFUND-030 REFUND-031 REFUND-032', lcy(r) == v0 and lcp(r) == dp + (lcp(q) if lcy(q) == v0 else 0))
                else:
                    say('REFUND-033', q[32:36] == r[32:36] and q[51] == r[51])
            if q[48] in (2, 3, 4, 5):
                say('SETTLE-030 a final state keeps', r[48] == q[48] or (q[48], r[48]) == (4, 2) or m.R >= 7, q[48], r[48])
        say('SETTLE-040 confirmed_holds', L(lc, 'confirmed_holds') == holds)
        # payments
        paid = L(lb, 'payments_u48') if False else u(lb, 32, 6) - u(lc, 32, 6)
        say('SETTLE-063', lb[38:40] == lc[38:40])
        # refunds of the step
        taken = back = 0
        for k in range(NF):
            h = m.P1 + a * NF + k
            q, r = o(h), w(h)
            say('REFUND-055 REFUND', same(q, r, (0, 28), (32, 48), (51, 52), (60, 64)))
            if q[48]:
                say('REFUND-045', q == r)
            elif q[0] & 1:
                x = u(r, 8, 4)
                taken, back = taken + x, back + u(r, 28, 4)
                app = o(0) and u(r, 4, 4)
                s = w(app) if app else z
                T = sum(u(w(i), 8, 4) for i in range(m.P1 + a * NF, m.P1 + (a + 1) * NF) if i != h and w(i)[48] and u(w(i), 4, 4) == app and (o(i)[48] or i < h))
                say('REFUND-036', r[48] == 1 and r[50] == v0 and u(r, 52, 4) == (S - 1) // DAY_NS)
                if app:
                    say('REFUND-041', bool(r[49] & 2) == (P(s, 'posted') == 0))
                    say('REFUND-042', bool(r[49] & 1) == (P(s, 'posted') != 0 and P(s, 'posted') < T + x))
                    say('REFUND-020 bytes 28 to 31 reserved', u(r, 28, 4) == 0)
                    e = max(0, P(s, 'posted') - (u(s, 32, 4) if s[51] == v0 else 0) - sum(u(w(i), 8, 4) - (u(w(i), 56, 4) if w(i)[50] == v0 else 0) for i in
                            range(m.P1 + a * NF, m.P1 + (a + 1) * NF) if i != h and w(i)[48] and u(w(i), 4, 4) == app and (o(i)[48] or i < h)))
                    fresh = (u(s, 32, 4) if s[51] == v0 else 0) - sum(u(w(i), 56, 4) for i in range(m.P1 + a * NF, m.P1 + (a + 1) * NF) if i != h and w(i)[48]
                                                                      and u(w(i), 4, 4) == app and w(i)[50] == v0 and (o(i)[48] or i < h))
                    say('REFUND-039', u(r, 56, 4) == max(0, min(fresh, x - e)), u(r, 56, 4))
                else:
                    say('REFUND-040 REFUND-043 DISP-158', u(r, 56, 4) == 0 and not r[49] & 3 and u(r, 28, 4) == 0)
                due = 1 <= v0 <= m.C and Z(o(stat[v0 - 1]), 'due_day') < p // DAY_NS
                say('REFUND-044', bool(r[49] & 4) == due)
        # what disputes changed in the step: credits, with fees and interest
        cr = sum(u(w(h), i, k) - u(o(h), i, k) for h in m.slots if m.kind(h) == 'DISPUTE' and m.slots[h] in m.disputes(a) for i, k in ((40, 8), (56, 4), (60, 4)))
        # statements
        fees, costs, i, bal = 0, 0, v0, None
        for j, h in enumerate(stat):
            q, r = o(h), w(h)
            if q[40]:
                say('REFUND-057 STMT-020 a cut statement stays', q == r)
                continue
            rate = g(c, 'AUTH', 'rate')
            cost = A.interest(Z(r, 'interest_sum'), rate)
            fees, costs = fees + Z(r, 'late_fee'), costs + cost
            nb = Z(r, 'new_balance')
            say('REFUND-058 STMT purchases', Z(r, 'cycle_index') == j and r[40] == 1)
            say('STMT-014 previous_balance', Z(r, 'previous_balance') == (Z(w(stat[j - 1]), 'new_balance') if j else 0))
            rf = sum(u(w(t), 8, 4) for t in range(m.P1 + a * NF, m.P1 + (a + 1) * NF) if w(t)[48] and w(t)[50] == j)
            say('REFUND-059 new_balance', nb == Z(r, 'previous_balance') + Z(r, 'purchases') + Z(r, 'late_fee') + cost - Z(r, 'payments') - rf, j)
            need = max(2_500, nb // 100 + Z(r, 'late_fee') + cost)
            say('INTEREST-054 minimum_due', Z(r, 'minimum_due') == (0 if nb <= 0 else min(nb, need, 99_999_999)), j)
            say('INTEREST-073', not r[41] & 1 or r[41] & 2)
            say('INTEREST-017 DISP-035 bits of flags with a meaning', not r[41] & ~7, r[41])
        if v1 == v0 and c[0] == 1:
            say('REFUND-037', L(lc, 'cycle_payments') - L(lb, 'cycle_payments') == paid and L(lc, 'cycle_purchases') - L(lb, 'cycle_purchases') == posted)
            fee = u(lc, 58, 2) - u(lb, 58, 2)
            say('REFUND-035 with DISP-156', L(lc, 'posted_balance') == L(lb, 'posted_balance') + posted - paid - taken + back + fee - cr, 'refunds in full, debit added, what disputes gave back')
            say('REFUND-062 V2 by the step, without a debit and without disputes', L(lc, 'posted_balance') == L(lb, 'posted_balance') + posted - paid - taken + fee)
            say('REFUND-092 no interest back on behalf of a refund', L(lc, 'interest_sum') >= L(lb, 'interest_sum') or cr != 0 or lc[57] != lb[57])
            say('INTEREST-076 grace does not come back within a cycle', not lb[57] & 2 or lc[57] & 2)
            due = 1 <= v0 <= m.C and Z(w(stat[v0 - 1]), 'due_day')
            if due and due in closes and not o(h0)[56]:
                s = w(stat[v0 - 1])
                refs = sum(u(w(t), 8, 4) - u(w(t), 56, 4) for t in range(m.P1 + a * NF, m.P1 + (a + 1) * NF) if w(t)[48] and w(t)[50] == v0)
                need, pay = max(0, min(Z(s, 'minimum_due'), Z(s, 'new_balance') - refs)), L(lc, 'cycle_payments')
                say('REFUND-046 REFUND-047 the due test', bool(lc[56]) == (need > pay), need, pay)
                if need > pay:
                    say('REFUND-048 REFUND-050 a fee with the required amount as its bound', fee == min(need, m.FIRST) or fee == min(need, m.REPEAT), fee)
                if not any(True for h in m.slots if m.kind(h) == 'DISPUTE' and m.slots[h] in m.disputes(a) and False):
                    full = max(0, Z(s, 'new_balance') - refs)
                    say('REFUND-088 the full-balance test', bool(lc[57] & 2) == (full > pay), full, pay)
            elif due and due < p // DAY_NS:
                say('INTEREST-036 REFUND-053 REFUND-091 after the due day', lb[56:60] == lc[56:60])
            if len(closes) == 1 and not taken and not posted and not paid and not (due and due in closes):
                add = max(0, L(lb, 'posted_balance')) if lb[57] else None
                if add is not None:
                    say('REFUND-084 a day of an account without grace', L(lc, 'interest_sum') - L(lb, 'interest_sum') == add)
                elif not NF:
                    say('REFUND-085 a day of an account with grace', L(lc, 'interest_sum') - L(lb, 'interest_sum') == max(0, L(lb, 'cycle_purchases')))
            if not closes and not posted and not paid and not taken:
                say('REFUND-056 nothing waits, no day closes', lb == lc)

    def barrier(m, new, clean):
        say, w = m.say, lambda h: new.get(h, z)
        for h in new:
            q, k = w(h), m.kind(h)
            if k == 'APPROVAL':
                say('LIFE-008 WIRE flags', not q[50] & ~7 and not q[0] & ~63 and q[48] <= 5)
                say('REFUND-069 last cycle posted', u(q, 32, 4) <= u(q, 56, 4))
            if k == 'REFUND':
                say('REFUND-065 bytes 1 to 3, 20 to 47, 51 and 60 to 63 of REFUND', not any(q[1:4]) and not any(q[20:48]) and not q[51] and not any(q[60:]))
                say('REFUND-068 VR1', not any(q) or q[0] == 1 and q[48] <= 1 and (q[48] or not any(q[49:60])) and q[49] < 8 and q[49] & 3 != 3 and u(q, 56, 4) <= u(q, 8, 4))
            if k == 'STATEMENT':
                say('REFUND-065 STATEMENT.flags', not q[41] & ~3)
            if k == 'AUTH' and clean:
                say('INV-015', not any(q[16:24]) and not any(q[28:32]) and q[2:4] == q[4:6])


kinds = {}


def make(cls):
    key = cls
    if key not in kinds:
        kinds[key] = type('W' + cls.__name__, (Watch, cls), {})
    return kinds[key]


ran, wrong = [], []
New = make(A.Model)
for sec in ex.sections():
    name = sec.split(':')[0]
    if '| Time | Record |' not in sec:
        continue
    before = sum(used.values())
    got = ex.example(sec, lambda d: New(**d))
    wrong += got[1] if isinstance(got, tuple) and isinstance(got[1], list) else []
    ran.append((name, sum(used.values()) - before))
R.Model = make(R.Model)
for name, events, run, want in R.CASES:
    before = sum(used.values())
    R.play(events, **run)
    ran.append((name, sum(used.values()) - before))
print(len(ran), 'runs;', len(wrong), 'wrong values', wrong[:2], '; without a test at version 11:', [n for n, k in ran if not k])
print(len(used), 'predicates,', sum(used.values()), 'tests; fewer than 5 tests:', {k: v for k, v in used.items() if v < 5})
for k, v in sorted(hits.items()):
    tag = 'ENDED ' if any(e in k for e in ENDED) else 'BROKEN'
    print(tag, k, 'by', len(v), 'examples:', ' '.join(list(v)[:12]), '| first:', next(iter(v.values()))[0])
print('ended lines that no example breaks:', sorted(e for e in ENDED if not any(e in k for k in hits)))
