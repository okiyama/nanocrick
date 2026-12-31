"""Built lines ([x]) without a bound below 24, held against the right tables of all worked examples of version 24 (model A, which gives
every stated value) and of generated streams. Each test is a predicate of the line's own words on the bytes before and after a record, an
approval, a closed day, a TICK or a barrier; made tables and changed statements test lines of the engine. A line that says itself that it
ends below 24 is a control: it is tested all the same, and a broken one shows that the check sees something. Taken from the payments
lane's old_lines_v15.py.
python3 -B old_lines_v24.py [worktree] [streams]"""
import collections, os, random, re, sys
W = sys.argv[1] if len(sys.argv) > 1 else '/home/julian/Projects/nanocrick-changes-text'
sys.path.insert(0, W + '/gym/card-year/third-model/account-changes')
import changes_a as T
import changes_examples as ex
import changes_streams
from changes_a import F, crc, dom, seal, u, DAY_NS, NS
used, hits, name = collections.Counter(), collections.defaultdict(lambda: collections.defaultdict(list)), ''
past, Z = {}, bytes(64)
CENTS = dict(AUTH=('credit_limit', 'open_to_buy'), APPROVAL=('request_amount', 'clearing_amount', 'reversed_amount'), CHANGE=('value',))
STREAM = False


def g(b, kind, f):
    o, n, s = F[kind][f]
    return int.from_bytes(b[o:o + n], 'little', signed=bool(s))


def same(b, c, *spans):
    return all(b[i:j] == c[i:j] for i, j in spans)


def say(lines, ok, *what):
    for l in lines.split():
        used[l] += 1
        if not ok:
            hits[l][name].append(what)


class Watch(T.Model):
    def begin(m):
        if not hasattr(m, 'seen'):
            m.seen, m.tables, m.last, m.came = set(), [], 0, {}

    def load(m, *k):
        got = super().load(*k)
        m.begin()
        if name in past:
            seen, tables, m.last, m.came = past[name]
            m.seen, m.tables = set(seen), list(tables)
        return got

    def snap(m):
        return {h: bytes(s.b) for h, s in m.slots.items()}

    def push(m, rec):
        rec = bytes(rec)
        m.begin()
        if m.R != 24:
            return super().push(rec)
        old, e, d, clean, ended = m.snap(), len(m.egress), len(m.dlq), m.clean, m.ended
        did = super().push(rec)
        new, out, bad = m.snap(), m.egress[e:], m.dlq[d:]
        changed = {h for h in new if new[h] != old.get(h, Z)}
        o, w = lambda h: old.get(h, Z), lambda h: new.get(h, Z)
        st, cat, h = rec[22], u(rec, 20, 2), u(rec, 16, 4)
        x = int.from_bytes(rec[24:32], 'little', signed=True)
        if ended:
            say('WIRE-063', not changed and not out and not bad)
            return did
        if did.startswith('dead'):
            q, why = bad[0], u(bad[0], 46, 2)
            say('WIRE-086' if why == 11 else 'WIRE-056', not changed)
            say('WIRE-087' if why == 11 else 'WIRE-057', not out)
            say('WIRE-088', len(bad) == 1 and q[:45] == rec[:45] and q[48:] == rec[48:])
            say('WIRE-089 WIRE-090', q[45] == (0 if why == 11 else 255))
            if why == 8:
                say('WIRE-051', h >= m.slot_count)
            return did
        say('WIRE-062' if st != 1 else 'WIRE-097', not bad)
        if st != 1:
            say('WIRE-062', not out)
        if st in (0xFF, 0xFE):
            say('WIRE-060' if st == 0xFF else 'WIRE-061', not changed)
            if st == 0xFF:
                m.last = u(rec, 0, 8)
                m.barrier(new, clean)
            return did
        if st == 0xFC:
            m.ticked(rec, did, old, new, changed)
            return did
        say('WIRE-042', not rec[44] & 1 or u(rec, 40, 4) == crc(rec))
        say('WIRE-043 WIRE-044 WIRE-045', st == 1)
        say('WIRE-046', not rec[44] & 0xFE and not any(rec[45:64]))
        say('WIRE-049 WIRE-050', rec[23] == 0xA0)
        say('WIRE-068', rec[44] & 1)
        say('WIRE-069', m.OPEN_NS <= u(rec, 8, 8) < m.END_NS)
        say('WIRE-073', cat == 21 or 1 <= x <= 99_999_999), say('CONTROL-073', 1 <= x <= 99_999_999)
        say('WIRE-074', not any(rec[32:40]))
        say('WIRE-112', changed <= {h})
        say('WIRE-114', all(m.kind(q) not in ('WORLD', 'STATEMENT') and (m.kind(q) != 'LEDGER' or same(o(q), w(q), (0, 32), (40, 64)))
                            and (m.kind(q) != 'APPROVAL' or same(o(q), w(q), (48, 64)))
                            and (m.kind(q) != 'CHANGE' or same(o(q), w(q), (16, 64))) for q in changed))
        b, c, kind = o(h), w(h), m.kind(h)
        if cat not in (2, 5, 6):                            # card.network writes for 5, card.limit for 2 and 6
            say('ENGINE-OPS-026', same(b, c, (32, 64)), 'kind', cat)
        if cat != 5:
            say('ENGINE-OPS-014', same(b, c, (32, 40)), 'kind', cat)
        if cat in (2, 6):
            say('ENGINE-OPS-057', same(b, c, (46, 64)) and (cat == 2 or same(b, c, (0, 40))))
        elif cat != 5:
            say('ENGINE-OPS-063', same(b, c, (40, 48)))
        if cat == 21:
            say('WIRE-016', did == 'ignored' or not c[0] & 1 or b[0] & 1 or u(c, 12, 4) == (u(rec, 8, 8) - m.OPEN_NS) // NS)
            say('WIRE-096 WIRE-097', not out)
        if did == 'applied' and changed and cat not in (6, 8) and not (cat == 21 and (rec[68] == 2 or b[0] & 1)):
            say('WIRE-020', any(g(c, kind, f) in (x, g(b, kind, f) + x) for f in CENTS.get(kind, ())) or cat == 5 and u(c, 32, 6) % 2**43 == u(b, 32, 6) % 2**43 + x, 'kind', cat, 'amount', x)
        if cat == 1:
            say('WIRE-035 WIRE-071', kind == 'AUTH')
            say('WIRE-075', 1 <= rec[64] <= 28)
            say('WIRE-039 WIRE-076', not any(rec[65:]))
            say('AUTH-007', not out)
            if b[0]:
                say('AUTH-006', b == c)
            else:
                say('AUTH-001', c[0] == 1), say('AUTH-002', c[1] == rec[64]), say('AUTH-003', g(c, 'AUTH', 'credit_limit') == x)
                say('AUTH-004', g(c, 'AUTH', 'open_to_buy') == g(b, 'AUTH', 'open_to_buy') + x)
                say('AUTH-005', same(b, c, (2, 6), (16, 24), (28, 32)))
        if cat in (2, 3, 4):
            acc, app = u(rec, 64, 4), u(rec, 68, 4)
            say('WIRE-077', 1 <= acc <= m.A)
            say('WIRE-078', 1 + 2 * m.A + m.A * m.C <= app <= m.A * (2 + m.C + m.N))
            say('WIRE-079 WIRE-031 WIRE-115', (app - m.P0) // m.N == acc - 1)
            say('WIRE-040', not any(rec[(82 if cat == 4 else 80):]))
            say('WIRE-080 WIRE-036 WIRE-071' if cat == 2 else 'WIRE-081 WIRE-037 WIRE-072' if cat == 3 else 'WIRE-081 WIRE-072', h == (acc if cat == 2 else app))
        if cat == 3:
            say('AUTH-040', not out)
            if b[0] & 1:
                say('AUTH-039', b == c)
            else:
                say('AUTH-033', c[0] == b[0] | 1), say('AUTH-034', c[2:4] == rec[76:78]), say('AUTH-035', u(c, 4, 4) == x)
                say('AUTH-036 WIRE-016', u(c, 8, 4) == (u(rec, 8, 8) - m.OPEN_NS) // NS), say('AUTH-037', c[12:16] == rec[72:76])
                say('AUTH-038', same(b, c, (16, 24), (48, 64)))
        if cat == 4:
            say('AUTH-047', not out)
            if not b[0] & 2:
                say('AUTH-043', u(c, 16, 4) == x), say('AUTH-044 WIRE-016', u(c, 20, 4) == (u(rec, 8, 8) - m.OPEN_NS) // NS)
                say('AUTH-045', same(b, c, (2, 16), (48, 64)))
        if cat == 5:
            m.payment_(rec, b, c, x), say('WIRE-127 WIRE-130 ENGINE-OPS-049', kind == 'LEDGER'), say('WIRE-128 WIRE-133', not any(rec[70:]))
            say('AUTH-052 ENGINE-OPS-042', not out), say('SETTLE-065 AUTH-054 ENGINE-OPS-041', same(b, c, (0, 32), (40, 64)))
        if cat == 2:
            m.decision(rec, did, b, c, out, x)
        return did

    def payment_(m, rec, b, c, x):
        n, L = u(rec, 68, 2), lambda q, f: g(q, 'LEDGER', f)
        win, owed = lambda q: L(q, 'payments_u48') % 2**43, lambda q: L(q, 'payments_u48') >> 43
        came = m.came.setdefault(u(rec, 64, 4), set()) if hasattr(m, 'came') else set()
        say('WIRE-131 ENGINE-OPS-046', u(rec, 64, 4) + m.A == u(rec, 16, 4)), say('WIRE-132', n != 65_535)
        if n >= L(b, 'payment_next'):
            say('AUTH-049 WIRE-148', win(c) == win(b) + x), say('AUTH-050', L(c, 'payment_next') == n + 1)
        if n in came:
            say('AUTH-073', b == c)
        elif came and n < max(came) - 5:
            say('AUTH-074', b == c)
        if owed(b) == 0 and n == L(b, 'payment_next'):
            say('ENGINE-OPS-054', owed(c) == 0)
        came.add(n)

    def decision(m, rec, did, b, c, out, x):
        A = lambda q, f: g(q, 'AUTH', f)
        a, n = divmod(u(rec, 68, 4) - m.P0, m.N)
        i, log = n - A(b, 'window_base'), A(b, 'decision_log')
        say('AUTH-022', same(b, c, (0, 4), (8, 16), (24, 28)))
        if i < 0:
            say('AUTH-009', not out)
            return
        if i >= 16:
            say('AUTH-012', not out), say('AUTH-010', A(c, 'window_next') == max(A(b, 'window_next'), n + 1))
            return
        if log >> 4 * i & 15:
            say('AUTH-014', not out)
            return
        code = A(c, 'decision_log') >> 4 * i & 15
        say('AUTH-016 WIRE-107', A(c, 'decision_log') ^ log == code << 4 * i)
        say('AUTH-017', A(c, 'window_next') == max(A(b, 'window_next'), n + 1))
        say('AUTH-031', code != 15), say('AUTH-032 AUTH-041', code != 0)
        grew = A(c, 'holds_window') - A(b, 'holds_window')
        if code == 1:
            q = out[0]
            say('AUTH-018 AUTH-030', grew == x), say('AUTH-020', len(out) == 1)
            say('WIRE-092', q[:22] == rec[:22] and q[23:40] == rec[23:40] and q[44:] == rec[44:]), say('WIRE-093', q[22] == 2)
            say('WIRE-094', u(q, 40, 4) == crc(q)), say('WIRE-122', len(q) == 128)
            say('AUTH-024', u(rec, 68, 4) not in m.seen)
            m.seen.add(u(rec, 68, 4))
        else:
            say('AUTH-019', grew == 0), say('AUTH-021 WIRE-096', not out)
        if u(rec, 78, 2) != 1 + a % m.I:
            say('AUTH-025 WIRE-032', code == 4)
        elif not b[0]:
            say('AUTH-026 AUTH-023', code == 3)
        else:
            say('AUTH-029 WIRE-117', (code == 1) == (x <= A(b, 'open_to_buy') - A(b, 'holds_window')) or code == 5)

    def settle_approval(m, s, led, now, closes):
        if m.R != 24:
            return super().settle_approval(s, led, now, closes)
        q, l = bytes(s.b), bytes(led.b)
        P, L = lambda b, f: g(b, 'APPROVAL', f), lambda b, f: g(b, 'LEDGER', f)
        m.mid = None
        super().settle_approval(s, led, now, closes)
        r, k = bytes(s.b), bytes(led.b)
        e, el = m.mid or (q, l)                             # after the confirm rule
        if P(q, 'state') == 0:
            if q[0] & 1 and q[49] == 1:
                say('SETTLE-023', P(e, 'state') == 1), say('SETTLE-024 SETTLE-030', P(e, 'hold') == P(q, 'request_amount'))
                say('SETTLE-025', L(el, 'confirmed_holds') - L(l, 'confirmed_holds') == P(q, 'request_amount'))
                say('LIFE-018', P(r, 'state') != 4)
            elif q[0] & 1 and q[49]:
                say('SETTLE-026', P(e, 'state') == 3), say('SETTLE-027', P(e, 'hold') == 0 and L(el, 'confirmed_holds') == L(l, 'confirmed_holds'))
            else:
                say('SETTLE-029' if q[0] & 1 else 'SETTLE-028', P(r, 'state') not in (1, 3))
        if e[0] & 2 and not P(e, 'posted'):
            x = P(e, 'clearing_amount')
            say('SETTLE-032 SETTLE-056', P(r, 'posted') == x), say('SETTLE-033', L(k, 'posted_balance') - L(l, 'posted_balance') == x)
            say('SETTLE-034', L(k, 'cycle_purchases') - L(l, 'cycle_purchases') == x)
            say('SETTLE-035', L(k, 'cycle_purchase_count') - L(l, 'cycle_purchase_count') == 1)
            t = P(e, 'state')
            if t == 1 and x > P(e, 'request_amount'):
                say('SETTLE-039', r[50] == 2, r[50])
            if t == 0:
                say('SETTLE-041', P(r, 'state') == 2)
            if t in (0, 3):
                say('SETTLE-042' if t == 0 else 'SETTLE-044', r[50] == 1), say('SETTLE-045', L(k, 'confirmed_holds') == L(el, 'confirmed_holds'))
            if t == 3:
                say('SETTLE-043', P(r, 'state') == 3)
            if t == 4:
                say('LIFE-022', P(r, 'state') == 4), say('LIFE-024', L(k, 'confirmed_holds') == L(el, 'confirmed_holds'))
        if P(r, 'state') == 4 != P(q, 'state'):
            say('LIFE-011 LIFE-016', closes), say('LIFE-019', P(q, 'state') == 1), say('LIFE-013', P(r, 'hold') == 0), say('LIFE-014', P(r, 'settled_s') == now)
            if P(q, 'clearing_amount') == P(q, 'posted') and q[28:32] == bytes(4):
                say('LIFE-012', L(l, 'confirmed_holds') - L(k, 'confirmed_holds') == P(q, 'hold')), say('LIFE-015', q[50] == r[50] and q[56:60] == r[56:60] and same(l, k, (0, 8), (16, 28)))
        say('LIFE-008', r[50] < 8)

    def confirm(m, s, led, now):
        super().confirm(s, led, now)
        m.mid = bytes(s.b), bytes(led.b)

    def due_test(m, a, d):
        if m.R != 24:
            return super().due_test(a, d)
        led = m.ledger(a)
        l, v = bytes(led.b), led.cycles_closed
        super().due_test(a, d)
        k = bytes(led.b)
        L = lambda b, f: g(b, 'LEDGER', f)
        tested = lambda b: (b[:8], b[56], b[58:60])         # what the test of a minimum may change
        say('SETTLE-076', same(l, k, (16, 24), (26, 28)))
        if v == 0:
            say('STMT-052', tested(l) == tested(k))
        elif v <= m.C:
            z = m.statement(a, v - 1)
            if z.due_day != d:
                say('STMT-047 STMT-049 SETTLE-074', tested(l) == tested(k))
            else:
                missed = z.minimum_due > L(l, 'cycle_payments')
                say('STMT-048', not m.window(led))
                if missed:
                    fees = [m.statement(a, j).late_fee for j in range(max(0, v - 6), v)]
                    fee = min(m.REPEAT if any(fees) else m.FIRST, z.minimum_due)
                    say('STMT-045', k[56] == 1), say('SETTLE-069' if any(fees) else 'SETTLE-070', L(k, 'cycle_late_fee') == fee)
                    say('SETTLE-071', L(k, 'posted_balance') - L(l, 'posted_balance') == fee)
                    if L(l, 'cycle_payments'):
                        say('SETTLE-072', L(k, 'cycle_late_fee') == fee)
            if z.due_day == d and z.minimum_due <= L(l, 'cycle_payments'):
                say('STMT-046', l[56] == k[56]), say('SETTLE-073', l[58:60] == k[58:60] and l[:8] == k[:8])
        if l[56]:
            say('STMT-050', k[56])

    def cycle_close(m, a, d, cut):
        if m.R != 24:
            return super().cycle_close(a, d, cut)
        led, s = m.ledger(a), m.auth(a)
        l, c, tab = bytes(led.b), led.cycles_closed, m.snap()
        super().cycle_close(a, d, cut)
        k, new = bytes(led.b), m.snap()
        L, S = lambda b, f: g(b, 'LEDGER', f), lambda f: g(z, 'STATEMENT', f)
        cut_now = {h for h in new if m.kind(h) == 'STATEMENT' and new[h] != tab.get(h, Z)}
        if not s.status or s.cycle_day != dom(d) or c >= m.C:
            say('STMT-006' if not s.status else 'STMT-007' if s.cycle_day != dom(d) else 'STMT-010', l == k and not cut_now)
            return
        h = m.S0 + a * m.C + c
        z, before = new[h], m.statement(a, c - 1).new_balance if c else 0
        say('STMT-005 STMT-008 STMT-009 STMT-011 WIRE-028', cut_now == {h}), say('STMT-012', not L(k, 'cycle_purchases'))
        say('STMT-013', not L(k, 'cycle_purchase_count')), say('STMT-014', L(k, 'cycles_closed') == c + 1)
        say('STMT-015', same(l, k, (0, 16)), 'cycle', c, 'balance', L(l, 'posted_balance'), L(k, 'posted_balance'))
        say('STMT-017' if c else 'STMT-016', S('previous_balance') == before)
        say('STMT-018', S('purchases') == L(l, 'cycle_purchases')), say('STMT-019', S('purchase_count') == L(l, 'cycle_purchase_count'))
        say('STMT-020', S('new_balance') == L(k, 'posted_balance')), say('STMT-021', S('closing_day') == d), say('STMT-022', S('cut_day') == cut)
        say('STMT-023', S('cycle_index') == c), say('STMT-024', S('status') == 1)
        say('STMT-036', S('payments') == L(l, 'cycle_payments')), say('STMT-037', not L(k, 'cycle_payments'))
        say('STMT-040 WIRE-139', S('flags') == l[56]), say('STMT-041', not k[56])
        say('STMT-057', S('late_fee') == L(l, 'cycle_late_fee')), say('STMT-058', not L(k, 'cycle_late_fee'))
        b, f = S('new_balance'), S('late_fee')
        say('STMT-059', S('minimum_due') == (0 if b <= 0 else min(b, 99_999_999, max(2_500, b // 100 + f))))
        e = s.cycle_day + 23 if s.cycle_day <= 5 else s.cycle_day - 5
        say('STMT-031', S('due_day') == next(q for q in range(cut + 21, cut + 60) if dom(q) == e))
        if cut == d + 1:
            say('STMT-032', 23 <= S('due_day') - d <= 26)
        if m.closed.get(a):
            say('STMT-026', not S('purchases') and not S('purchase_count')), say('STMT-042 STMT-043', not S('payments')), say('STMT-061', not S('late_fee') or m.closed[a] < d)
        m.closed[a] = d

    def tick(m, S):
        m.closed = {}
        return super().tick(S)

    def ticked(m, rec, did, old, new, changed):
        o, w = lambda h: old.get(h, Z), lambda h: new.get(h, Z)
        A, L = lambda q, f: g(q, 'AUTH', f), lambda q, f: g(q, 'LEDGER', f)
        S, q, r, P_ = u(rec, 8, 8), o(0), w(0), lambda q, f: g(q, 'APPROVAL', f)
        say('SETTLE-001', u(r, 0, 8) == m.RUN_TAG)
        works = m.START_NS <= S <= m.END_NS and S > u(q, 8, 8)
        say('SETTLE-002 SETTLE-003 WIRE-053', works == (did == 'tick'))
        if not works:
            say('SETTLE-004', u(r, 24, 4) == u(q, 24, 4) + 1), say('SETTLE-005', changed <= {0} and same(q, r, (8, 24), (28, 64)))
            return
        p = u(q, 8, 8) or m.START_NS
        n_days = S // DAY_NS - p // DAY_NS
        say('SETTLE-006', q[24:28] == r[24:28]), say('SETTLE-007', u(r, 8, 8) == S), say('SETTLE-008', u(r, 16, 4) == u(q, 16, 4) + 1)
        say('STMT-002 STMT-001 WIRE-014', u(r, 20, 4) - u(q, 20, 4) == n_days)
        if not u(q, 8, 8) and S == m.START_NS:
            say('STMT-003', r[20:24] == bytes(4))
        breaks = 0
        for a in range(m.A):
            b, c, l, k = o(1 + a), w(1 + a), o(1 + m.A + a), w(1 + m.A + a)
            say('SETTLE-022', same(b, c, (0, 2), (4, 6), (24, 28))), say('SETTLE-019', not any(c[16:24])), say('SETTLE-020', not any(c[28:32]))
            say('SETTLE-021', c[2:4] == b[4:6])
            B, X, log, total = A(b, 'window_base'), A(b, 'window_next'), A(b, 'decision_log'), 0
            for n in range(m.N):
                e, f, i = o(m.P0 + a * m.N + n), w(m.P0 + a * m.N + n), n - B
                got = log >> 4 * i & 15 if 0 <= i <= 15 else 0
                total += u(e, 4, 4) if got == 1 and e[0] & 1 else 0
                if B <= n < X:
                    say('SETTLE-012' if got and i <= 15 else 'SETTLE-013' if i <= 15 else 'SETTLE-014', f[49] == (got or 15)), say('SETTLE-015', f[49])
                else:
                    say('SETTLE-016', e[49] == f[49])
            say('SETTLE-017' if total != A(b, 'holds_window') else 'SETTLE-018', True)
            breaks += total != A(b, 'holds_window')
            free = A(c, 'credit_limit') - L(k, 'confirmed_holds')
            say('SETTLE-050', A(c, 'open_to_buy') == free - L(k, 'posted_balance'))
            say('LIFE-020', A(c, 'open_to_buy') == free - L(k, 'posted_balance'))
            if L(k, 'posted_balance') < 0:
                say('SETTLE-066', A(c, 'open_to_buy') == free + -L(k, 'posted_balance') > free)
            u48 = lambda q: L(q, 'payments_u48')
            say('SETTLE-062', u48(k) % 2**43 == 0), say('SETTLE-063', l[38:40] == k[38:40]), say('SETTLE-092 ENGINE-TICK-030', u48(l) >> 43 == u48(k) >> 43)
            if L(l, 'cycles_closed') == L(k, 'cycles_closed'):
                say('SETTLE-061 SETTLE-064 ENGINE-TICK-020', L(k, 'cycle_payments') == L(l, 'cycle_payments') + u48(l) % 2**43)
                say('SETTLE-075', not L(l, 'cycle_late_fee') or L(k, 'cycle_late_fee') == L(l, 'cycle_late_fee'))
            posted = sum(P_(w(h), 'posted') - P_(o(h), 'posted') for h in range(m.P0 + a * m.N, m.P0 + (a + 1) * m.N))
            fees = sum(g(w(h), 'STATEMENT', 'late_fee') for h in range(m.S0 + a * m.C, m.S0 + (a + 1) * m.C) if w(h) != o(h)) + L(k, 'cycle_late_fee')
            fees -= L(l, 'cycle_late_fee')
            say('SETTLE-060', L(k, 'posted_balance') == L(l, 'posted_balance') + posted + fees - u48(l) % 2**43)
            say('WIRE-104', not any(k[28:32]) and not any(k[40:48]) and not k[57] and not any(k[60:])), say('WIRE-140', k[56] < 2)
        say('SETTLE-017 SETTLE-018', u(r, 28, 4) - u(q, 28, 4) == breaks)
        say('SETTLE-010', m.clean)
        for h in range(m.P0, m.P0 + m.A * m.N):
            say('SETTLE-049', o(h)[:48] == w(h)[:48])
        for h in range(m.G0, m.slot_count):                 # the old words of SETTLE-011: at the next effective TICK
            if o(h)[0] & 1 and not o(h)[48]:
                say('CONTROL-011', w(h)[48] != 0)

    def barrier(m, new, clean):
        A, L, P = lambda q, f: g(q, 'AUTH', f), lambda q, f: g(q, 'LEDGER', f), lambda q, f: g(q, 'APPROVAL', f)
        w = lambda h: new.get(h, Z)
        told, p = set(), u(w(0), 8, 8) or m.START_NS
        say('INV-012', u(w(0), 20, 4) == p // DAY_NS - m.START_DAY), say('WIRE-102', not any(w(0)[32:])), say('WIRE-025', m.kind(0) == 'WORLD')
        # L29: a record comes after the next TICK, which the premise of INV-023 leaves out
        STREAM or name == 'L29' or any(w(0)[24:28]) or say('INV-023', not any(w(0)[28:32]))
        for a in range(m.A):
            c, k = w(1 + a), w(1 + m.A + a)
            base, log = A(c, 'window_base'), A(c, 'decision_log')
            rows = [w(m.P0 + a * m.N + n) for n in range(m.N)]
            say('INV-001', L(k, 'confirmed_holds') == sum(P(q, 'hold') for q in rows)), say('WIRE-024', A(c, 'holds_window') <= 16 * 99_999_999)
            say('INV-029', A(c, 'window_next') >= base), say('WIRE-126', L(k, 'cycle_payments') <= 65_535 * 99_999_999)
            if clean:
                say('INV-014', A(c, 'open_to_buy') == A(c, 'credit_limit') - L(k, 'posted_balance') - L(k, 'confirmed_holds'))
                say('INV-015', not log and not A(c, 'holds_window') and c[2:4] == c[4:6])
            for j in range(m.C):
                z = w(m.S0 + a * m.C + j)
                if j >= L(k, 'cycles_closed'):
                    say('INV-005', z == Z)
                else:
                    S = lambda f: g(z, 'STATEMENT', f)
                    e = c[1] + 23 if c[1] <= 5 else c[1] - 5
                    say('INV-006', dom(S('closing_day')) == c[1] and S('closing_day') < S('cut_day') and S('due_day') >= S('cut_day') + 21 and dom(S('due_day')) == e)
                    say('WIRE-105', not any(z[56:]))
            for n, q in enumerate(rows):
                t = P(q, 'state')
                say('INV-007', (q[49] != 0) == (n < base)), say('WIRE-106', not q[1] and not any(q[36:48]))
                if t == 3:
                    say('INV-010', q[0] & 1 and q[49] not in (0, 1) and (P(q, 'posted') != 0) == (q[50] & 1))
                if t == 4:
                    say('LIFE-031', q[0] & 1 and q[49] == 1 and not P(q, 'hold') and not q[50] & 1)
                if t == 1:
                    say('LIFE-029', (p // DAY_NS * DAY_NS - m.OPEN_NS) // NS - P(q, 'settled_s') < m.HOLD * 86_400)
                if clean:
                    m.R >= 7 and say('INV-016', (P(q, 'posted') != 0) == bool(q[0] & 2) and not (t == 0 and q[0] & 1 and q[49]))
                if q[49] == 1 or 0 <= n - base <= 15 and log >> 4 * (n - base) & 15 == 1:
                    told.add(m.P0 + a * m.N + n)
        say('INV-017 AUTH-024', told == m.seen)
        for t in m.tables[-3:]:
            for h in range(m.P0, m.P0 + m.A * m.N):
                q, r = t.get(h, Z), w(h)
                if q[48] == 1 and r[48] in (1, 4):
                    say('LIFE-033' if r[48] == 1 else 'LIFE-032', q[60:] == r[60:] if r[48] == 1 else u(r, 60, 4) - u(q, 60, 4) >= m.HOLD * 86_400)
        m.tables.append(new)
        past[name] = set(m.seen), m.tables[-3:], m.last, m.came


def pairs():
    """The lines on two streams that differ in one field: WIRE-012, -017, -018, -019, INV-025, -026, -027 (the batch size is not seen by a model)."""
    kinds = collections.Counter()
    for sec in ex.sections():
        global name
        name, got = sec.split(':')[0], ex.records(sec)
        if not got or len(got[2]) > 1 or got[0]['DAYS'] > 130:
            continue
        par, recs = got[0], [r for r, *_ in got[1]]
        dids = (lambda m: [m.push(r) for r in recs])(T.Model(**par))
        run = lambda rs, **k: (lambda m: ([m.push(r) for r in rs], m)[1])(T.Model(**{**par, **k}))
        one = run(recs)
        tab = one.table()
        two = run(recs, RUN_TAG=par.get('RUN_TAG', 1) + 1)
        say('WIRE-012', two.table()[8:] == tab[8:] and (two.egress, two.dlq) == (one.egress, one.dlq))
        for i, r in enumerate(recs):
            cat = u(r, 20, 2) if r[22] == 1 else -r[22]
            if kinds[cat] >= (6 if r[22] == 1 else 2) or r[22] in (0xFE, 0xFF) or dids[i].startswith('dead'):
                continue
            kinds[cat] += 1
            q = bytearray(r)
            q[0:8] = (u(r, 0, 8) + 9).to_bytes(8, 'little')
            m = run(recs[:i] + [seal(q)] + recs[i + 1:])
            say('WIRE-018' if r[22] == 1 else 'WIRE-019', m.table() == tab and m.dlq == one.dlq and [e[8:40] + e[44:] for e in m.egress] == [e[8:40] + e[44:] for e in one.egress])
            if r[22] != 1:
                continue
            q = bytearray(r)
            q[8:16] = (u(r, 8, 8) + 5 * NS).to_bytes(8, 'little')
            m, h = run(recs[:i] + [seal(q)] + recs[i + 1:]), u(r, 16, 4)
            new = m.table()
            diff = {(one.kind(j // 64), j % 64 // 4 * 4) for j in range(len(tab)) if tab[j] != new[j]}
            fine = all(d in (('APPROVAL', 8), ('APPROVAL', 20), ('CHANGE', 12)) for d in diff) and len(m.dlq) == len(one.dlq)
            fine = fine and [e[:8] + e[16:40] + e[44:] for e in m.egress] == [e[:8] + e[16:40] + e[44:] for e in one.egress]
            say('WIRE-017', fine, 'kind', cat, 'also changed', sorted(diff))
    return kinds




def changed_statements():
    """ENGINE-SETTLE-080 to -083 and -101: a step from the table before it, and from the same table with other statements."""
    global name
    rng = random.Random(15)
    F_ = T.Model
    for sec in ex.sections():
        name, got = sec.split(':')[0], ex.records(sec)
        if not got or len(got[2]) > 1:
            continue
        par, recs = got[0], [r for r, *_ in got[1]]
        m, epoch = F_(**par), 0
        for r in recs:
            due = 0
            if r[22] == 0xFC and u(r, 8, 8) > max(m.slot(0).last_settle_ns, m.START_NS):
                f, end, v = max(m.slot(0).last_settle_ns, m.START_NS) // DAY_NS, u(r, 8, 8) // DAY_NS, m.ledger(0).cycles_closed
                due = v and f <= m.statement(0, v - 1).due_day < end
            if due:
                t = m.table()
                step = lambda tab: (lambda x: (x.push(r), x)[1])(F_(**par).load(tab, epoch))
                old, was = step(t), m.ledger(0).cycle_late_fee

                def other(slots, f=None):
                    q = bytearray(t)
                    for h in slots:
                        for i in range(*(f or (0, 64))):
                            q[64 * h + i] = rng.randrange(256)
                    return step(bytes(q))
                S, fee = m.S0, lambda x: x.ledger(0).cycle_late_fee
                closes = old.ledger(0).cycles_closed != v
                fails = due and not closes and old.ledger(0).past_due and not m.ledger(0).past_due
                if fails:
                    say('ENGINE-SETTLE-080', fee(other([S + j for j in range(0, max(0, v - 6))], (42, 44))) == fee(old))
                    say('ENGINE-SETTLE-081', fee(other([S + m.C + j for j in range(m.C)])) == fee(old))
                    say('ENGINE-SETTLE-082', fee(other([S + j for j in range(v, m.C)])) == fee(old))
                elif due and not closes and not old.ledger(0).past_due and v > 1:
                    x = other([S + j for j in range(m.C) if j != v - 1])
                    ok = all(bytes(x.slot(h).b) == bytes(old.slot(h).b) for h in (1, 1 + m.A))
                    say('ENGINE-SETTLE-083', ok)
            m.push(r)
            if r[22] == 0xFF:
                epoch = u(r, 0, 8)


def made_tables():
    """ENGINE-TICK-021, -022, -023, -026, -027, -028 and -029: tables that no stream has, with any bytes in the CHANGE slots."""
    global name
    name, rng = 'made table', random.Random(24)

    def step(first=3_000, repeat=65_535, closes=False, v=1, **k):
        """One day closes; it is the due day of the last statement and, where closes, the day of the next cycle close."""
        m = T.Model(A=1, START_DAY=21_184, DAYS=60, N=4, I=1, RUN_TAG=1, LATE_FEE_FIRST=first, LATE_FEE_REPEAT=repeat, HOLD_DAYS=7, Q=8)
        d = m.START_DAY + 25
        for t in range(m.START_DAY, d + 1):
            m.push(T.TICK(t * DAY_NS))
        s, l, z = m.auth(0), m.ledger(0), m.statement(0, 0)
        for h in range(m.G0, m.slot_count):
            m.slot(h).b[:] = bytes(rng.randrange(256) if rng.random() < .7 else 0 for _ in range(64))
        s.status, s.cycle_day = 1, dom(d) if closes else (dom(d) + 9) % 28 + 1
        l.cycles_closed = v
        z.status, z.closing_day, z.cut_day, z.due_day = 1, d - 25, d - 24, d
        for f, x in k.items():
            setattr(z if f in ('minimum_due', 'late_fee') else l, f, x)
        m.push(T.TICK((d + 1) * DAY_NS))
        return m
    for _ in range(20):
        say('ENGINE-TICK-021', step(payments_u48=4_299_999_957).ledger(0).cycle_payments == 4_299_999_957)
        say('ENGINE-TICK-022', step(closes=True, minimum_due=2_500).statement(0, 1).flags == 1)
        say('ENGINE-TICK-023', not step(minimum_due=2_500, cycle_payments=2**32).ledger(0).past_due)
        say('ENGINE-TICK-026', step(first=2_000, closes=True, minimum_due=2_500).statement(0, 1).late_fee == 2_000)
        for minimum, first, want in (65_536, 3_000, 3_000), (65_536, 65_535, 65_535), (2**32 - 1, 65_535, 65_535):
            say('ENGINE-TICK-027', step(first=first, minimum_due=minimum).ledger(0).cycle_late_fee == want)
        say('ENGINE-TICK-028', step(closes=True, posted_balance=10_000_000, cycle_late_fee=3_000).statement(0, 1).minimum_due == 103_000)
        owed = rng.randrange(32)
        x = step(payments_u48=1_000 + (owed << 43)).ledger(0)
        say('ENGINE-TICK-029', x.cycle_payments == 1_000), say('ENGINE-TICK-030', x.payments_u48 == owed << 43)


ran = []
for sec in ex.sections():
    if sec.startswith('X1'):                                # refused parameters: no table
        continue
    name = sec.split(':')[0]
    before = sum(used.values())
    n, err = ex.example(sec, lambda par: Watch(**par))
    ran.append((name, sum(used.values()) - before))
    if err:
        print('WRONG VALUE', name, err[:2])
STREAM = True
for k in range(int(sys.argv[2]) if len(sys.argv) > 2 else 200):
    name = 'stream %d' % k
    par, recs = changes_streams.make(k)
    if par['R'] == 24:
        m = Watch(**par)
        for r in recs:
            m.push(r)
STREAM = False
print(len(ran), 'examples; without a test:', [n for n, k in ran if not k])
print('kinds of record changed in pairs:', dict(pairs()))
changed_statements()
made_tables()
LINE = re.compile(r'^- \[(.)\] \*\*NC-GYM-CARD-(?:RULES-)?((?:ENGINE-|WORLD-|PROOF-)?[A-Z]*-?\d+)\*\* — (.*)$', re.M)
import glob
known = {i: (m, t) for p in glob.glob(W + '/docs/intent/gym/card-year/*/*-specs.md') for m, i, t in LINE.findall(open(p, encoding='utf-8').read())}
ends = lambda t: bool(re.search(r'lower than (24|15|8|7|5)\b|is (\d or )?([1-9]|23) or lower|in `\d ..= (3|4|5|6|7|23)`|is [1-8] to [1-8]\b|`R` is [1-8](,| or \d,)|version is [1-8](,| or \d,)', t))
print('not a line:', [l for l in used if l not in known])
new = [l for l in used if l in known and known[l][0] != 'x']
old = [l for l in used if l in known and known[l][0] == 'x']
print(len(old), 'built lines judged,', sum(not ends(known[l][1]) for l in old), 'of them without a bound below 24; tests:', sum(used[l] for l in old), '; fewer than 5 tests:', {l: used[l] for l in old if used[l] < 5})
print('new lines beside them:', {l: (used[l], 'BROKEN' if l in hits else 'hold') for l in new})
for k, v in sorted(hits.items()):
    print('control' if k in known and ends(known[k][1]) else 'BROKEN ', k, 'by', len(v), 'examples:', ' '.join(v)[:120], '| first:', next(iter(v.values()))[0])
print('controls that nothing breaks:', sorted(l for l in old if ends(known[l][1]) and l not in hits))
print('judged without a bound:', *sorted(l for l in old if not ends(known[l][1])))
