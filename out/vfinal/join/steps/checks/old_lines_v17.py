#!/usr/bin/env python3
"""Lines older than version 17 held against the right tables of the worked examples of version 17, S73 to S127 and those of version 6
played at 17.  The model is A of stand-in-complete with the approvals of approval-parts below it (j17.py), so that lines of version 7
are tested as well; those of versions 8 to 12 only as far as they speak of bytes that must stay 0 here.  Each line is a predicate of its
own words.  `ENDED` are lines that the text ends below 17: they must be broken, or the check cannot find anything.

python3 old_lines_v17.py TREE    (TREE: a checkout of the line)"""
import collections
import os
import sys
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import j17
import complete_examples as ex
import standin_examples as six
import complete_a as T
from complete_a import u, F, crc
F = {**F, 'STATEMENT': F.get('STATEMENT', {})}
ENDED = {'WIRE-104 -102', 'STANDIN-003 count alone', 'STANDIN-068', 'STANDIN-074', 'STANDIN-075', 'SETTLE-017', 'LIFE-099', 'STANDIN-039', 'STANDIN-054',
         'STANDIN-032 byte 38'}                              # the last holds for the low five bits, as the head of stand-in-complete-specs.md says
used, hits, name = collections.Counter(), collections.defaultdict(lambda: collections.defaultdict(list)), ''


def g(b, kind, f):
    o, n, s = F[kind][f]
    return int.from_bytes(b[o:o + n], 'little', signed=bool(s))


def same(b, c, *spans):
    return all(b[i:j] == c[i:j] for i, j in spans)


past = {}                                                   # by example: (seen, decided, tables) at the last barrier, for the life after a kill


class Watch(j17.J):
    def load(m, *k):
        got = super().load(*k)
        seen, decided, tables = past[name]
        m.seen, m.tables, m.decided = dict(seen), list(tables), collections.defaultdict(set, {a: set(v) for a, v in decided.items()})
        return got

    def snap(m):
        t = m.table(); return {h: bytes(t[h * 64:h * 64 + 64]) for h in range(len(t) // 64)}

    def say(m, line, ok, *what):
        used[line] += 1
        if not ok:
            hits[line][name].append(what)

    def push(m, rec):
        rec = bytes(rec)
        if m.R != 17:
            return super().push(rec)
        old, e, d, clean = m.snap(), len(m.egress), len(m.dlq), m.clean
        did = super().push(rec)
        new, out, bad = m.snap(), m.egress[e:], m.dlq[d:]
        if not hasattr(m, 'seen'):
            m.seen, m.decided, m.tables = {}, collections.defaultdict(set), []
        z = bytes(64)
        changed = {h for h in new if new[h] != old.get(h, z)}
        o, w = lambda h: old.get(h, z), lambda h: new.get(h, z)
        say, st, cat, dom = m.say, rec[22], u(rec, 20, 2), u(rec, 16, 4)
        x = int.from_bytes(rec[24:32], 'little', signed=True)
        if did.startswith('dead'):
            q = bad[0]
            say('WIRE-086 WIRE-056', not changed, did)
            say('WIRE-087 WIRE-057', not out, did)
            say('WIRE-088', len(bad) == 1 and q[:45] == rec[:45] and q[48:] == rec[48:])
            say('WIRE-089 WIRE-090', q[45] == (0 if u(q, 46, 2) == 11 else 255))
            return did
        say('WIRE-097 WIRE-062', not bad, did)
        if st != 1:
            say('WIRE-062 egress', not out)
        if st in (0xFF, 0xFE):
            say('WIRE-060 WIRE-061', not changed)
            if st == 0xFF:
                m.barrier(new, clean)
            return did
        if st == 0xFC:
            m.ticked(rec, did, old, new, changed)
            return did
        # an accepted data record
        say('WIRE-068 WIRE-069', rec[44] & 1 == 1 and m.OPEN_NS <= u(rec, 8, 8) < m.END_NS)
        say('WIRE-073', 1 <= x <= 99_999_999, x)
        say('TOKEN-010', u(rec, 32, 8) == 0 or cat in (2, 3, 12), 'kind', cat)
        say('WIRE-112', changed <= {dom}, changed, dom)
        b, c = o(dom), w(dom)
        kind = m.kind(dom)
        if kind in ('AUTH', 'APPROVAL'):
            say('TOKEN-041', all(b[i] == c[i] or kind == 'AUTH' and (i < 39 or 40 <= i < 46) or kind == 'APPROVAL' and i < 32 for i in range(32, 64)), 'kind', cat)
        if cat == 17:
            say('LIMIT-019 on a late answer', same(b, c, (40, 48)))
            say('STANDIN-030 on a late answer', same(b, c, (32, 40)))
            say('OPS-226 -224', same(b, c, (32, 64)))
        if kind == 'APPROVAL' and cat not in (3, 4, 7, 8):
            say('LIFE-055', b == c, cat)
        if cat != 1:
            say('INTEREST-011', all(o(1 + a)[6:8] == w(1 + a)[6:8] for a in range(m.A)))
        if cat != 3:
            say('FRONT-042', all(o(h)[1] == w(h)[1] for h in new if h >= m.P0))
        if cat != 2:
            say('STANDIN-053 LIMIT-019 STANDIN-056 AUTH-007 AUTH-040 AUTH-047 AUTH-052', not out, 'kind', cat)
        if cat == 6:
            say('LIMIT-016 LIMIT-018', c[40:42] == (b[40:42] if u(b, 40, 2) else rec[24:26]))
            say('LIMIT-017', same(b, c, (0, 40), (42, 64)))
        if cat == 1:
            if b[0]:
                say('AUTH-006', b == c)
            else:
                say('AUTH-001 AUTH-002 AUTH-003 AUTH-004', c[0] == 1 and c[1] == rec[64] and u(c, 24, 4) == x
                    and g(c, 'AUTH', 'open_to_buy') == g(b, 'AUTH', 'open_to_buy') + x)
                say('AUTH-005', same(b, c, (2, 6), (16, 24), (28, 32)))
        if cat == 3:
            if b[0] & 1:
                say('AUTH-039 FRONT-041', b == c)
            else:
                say('AUTH-033 to -037', c[0] == b[0] | 1 and c[2:4] == rec[76:78] and u(c, 4, 4) == x and c[12:16] == rec[72:76]
                    and u(c, 8, 4) == m.sec(u(rec, 8, 8)))
                say('AUTH-038', same(b, c, (16, 24), (48, 64)))
        if cat == 4:
            say('LIFE-067 to -070', b == c if b[0] & 8 else c[0] == b[0] | 10 and u(c, 16, 4) == u(b, 16, 4) + x and same(b, c, (1, 16), (32, 64)))
        if cat == 5:
            say('OPS-041 SETTLE-065', same(b, c, (0, 32), (40, 64)))
        if cat == 7:
            say('STANDIN-054', c == bytes([b[0] | 4]) + b[1:])
            say('STANDIN-053 on a report', same(b, c, (1, 64)) and c[0] in (b[0], b[0] | 4))
        if cat == 2:
            m.decision(rec, did, b, c, out, x)
        return did

    def decision(m, rec, did, b, c, out, x):
        say, A = m.say, lambda q, f: g(q, 'AUTH', f)
        a, n = divmod(u(rec, 68, 4) - m.P0, m.N)
        i, log = n - A(b, 'window_base'), A(b, 'decision_log')
        routed, late, num = u(rec, 78, 2) == 1 + a % m.I, u(rec, 80, 4) > m.TIMER, u(rec, 32, 8)
        m.decided[a].add(n)
        lim, cyc, nxt = (A(b, f) for f in ('request_limit', 'cycle_requests', 'limit_next'))
        # LIMIT-020 to -024, -026, STANDIN-043, -045: on every accepted decision leg
        want = (cyc, nxt) if lim == 0 or n < nxt else (cyc + 1, n + 1) if cyc < lim else (cyc, n + 1)
        within = not (lim and n >= nxt and cyc == lim)
        say('LIMIT-020 to -024 LIMIT-026 STANDIN-043 STANDIN-045', (A(c, 'cycle_requests'), A(c, 'limit_next')) == want, did, want)
        say('LIMIT-021', same(b, c, (40, 48)) if lim == 0 else True)
        say('AUTH-022', same(b, c, (0, 4), (8, 16), (24, 28)))
        ds, dc = A(c, 'standin_sum') - A(b, 'standin_sum'), (c[38] & 31) - (b[38] & 31)
        if i <= 15 and i >= 0 and not log >> 4 * i & 15 and routed and not late:
            say('STANDIN-032 byte 38', b[38] == c[38])
        if not routed:
            say('STANDIN-030 sums', (ds, dc) == (0, 0))
        elif not late:
            say('STANDIN-032', (ds, dc) == (0, 0))
        if i < 0 or i <= 15 and log >> 4 * i & 15:
            say('STANDIN-051 LIMIT-035', same(b, c, (0, 42), (46, 64)) and not out)
            say('AUTH-009 AUTH-014', not out)
            return
        if i >= 16:
            say('AUTH-010 bytes', same(b, c, (0, 4), (6, 32), (39, 42), (46, 64)) and not out)
            say('AUTH-010 AUTH-012', A(c, 'window_next') == max(A(b, 'window_next'), n + 1))
            return
        code = A(c, 'decision_log') >> 4 * i & 15
        say('AUTH-016', A(c, 'decision_log') ^ log == code << 4 * i)
        say('AUTH-031 WIRE-107', code not in (0, 15) and did == 'code %d' % code)
        say('STANDIN-050 AUTH-018', A(c, 'window_next') == max(A(b, 'window_next'), n + 1))
        say('STANDIN-053 STANDIN-047 STANDIN-048 AUTH-020 AUTH-021 LIMIT-034', len(out) == (code in (1, 6)), code)
        if out:
            q = out[0]
            say('WIRE-092 WIRE-093 WIRE-094', q[:22] == rec[:22] and q[22] == 2 and q[23:40] == rec[23:40] and q[44:] == rec[44:]
                and u(q, 40, 4) == crc(q))
            at = u(rec, 68, 4)
            say('AUTH-024', at not in m.seen)
            m.seen[at] = code
        dh = A(c, 'holds_window') - A(b, 'holds_window')
        say('AUTH-019 LIMIT-033 STANDIN-049', dh == (x if code == 1 else 0), code)
        left = A(b, 'open_to_buy') - A(b, 'holds_window')
        plain = 3 if not b[0] else 5 if not within else 2 if x > left else 1
        if not routed:
            say('AUTH-025 STANDIN-030', code == 4)
        elif late:
            say('STANDIN-033', code in (6, 7), 'code', code)
            if code == 6:
                say('STANDIN-040', (ds, dc) == (x, 1))
            else:
                say('STANDIN-041', (ds, dc) == (0, 0))
            net = n >= A(b, 'network_next') and x <= m.MAX and A(b, 'standin_sum') + x <= m.DAY_SUM and (b[38] & 31) < m.DAY_COUNT
            say('STANDIN-039 on any routed, late request', (code == 6) == net, 'code', code)
        else:
            say('STANDIN-031', code == plain, 'code', code, plain)
            if True:
                say('AUTH-026 LIMIT-028 LIMIT-030 LIMIT-031', code == plain, code, plain)
            if not num:
                say('no number: codes of version 10', code == plain, code, plain)

    def ticked(m, rec, did, old, new, changed):
        z, say = bytes(64), m.say
        o, w = lambda h: old.get(h, z), lambda h: new.get(h, z)
        A = lambda q, f: g(q, 'AUTH', f)
        if did != 'tick':
            say('SETTLE-005', changed <= {0} and same(o(0), w(0), (8, 24), (28, 64)))
            return
        S, p = u(rec, 8, 8), u(o(0), 8, 8) or m.START_NS
        closes = S // T.DAY_NS != p // T.DAY_NS
        breaks = broad = 0
        for a in range(m.A):
            b, c = o(1 + a), w(1 + a)
            say('SETTLE-022', same(b, c, (0, 2), (4, 6), (24, 28)))
            say('INTEREST-011 TICK', b[6:8] == c[6:8])
            say('STANDIN-070 TICK-042', same(b, c, (36, 38), (39, 40)))
            say('STANDIN-068 STANDIN-069 TICK-040', c[32:36] + c[38:39] == (bytes(5) if closes else b[32:36] + b[38:39]))
            if not closes:
                say('TICK-041', c[32:36] + c[38:39] == b[32:36] + b[38:39])
            say('LIMIT-040', same(b, c, (40, 42), (44, 48)))
            say('STANDIN-072 AUTH', same(b, c, (46, 64)), 'bytes 48..64')
            say('SETTLE-019 SETTLE-020 SETTLE-021', not any(c[16:24]) and not any(c[28:32]) and c[2:4] == b[4:6])
            B, X, log = A(b, 'window_base'), A(b, 'window_next'), A(b, 'decision_log')
            total = wide = 0
            for n in range(m.N):
                h = m.P0 + a * m.N + n
                q, r, i = o(h), w(h), n - B
                entry = log >> 4 * i & 15 if 0 <= i <= 15 else 0
                if entry == 1 and q[0] & 1:
                    total += u(q, 4, 4)
                if entry in (1, 12) and q[0] & 1:
                    wide += u(q, 4, 4)
                if B <= n < X:
                    say('SETTLE-012 SETTLE-013', r[49] == (entry or 15), r[49], entry)
                else:
                    say('SETTLE-016', r[49] == q[49])
                say('REFUND-055 STANDIN-072 APPROVAL', q[:32] == r[:32] and q[36:48] == r[36:48])
                if r[49] == 6:
                    say('LIFE-099 LIFE-112', r[50] in (0, 1, 5), r[50])
                if r[48] == 3:
                    say('STANDIN-064 SETTLE-027', not any(r[52:56]))
                if r[0] & 1 and r[49] and q[48] == 0:
                    if r[49] == 5:
                        say('LIMIT-038', r[48] == 3)
                    if r[49] not in (1, 5, 6, 12):
                        say('SETTLE-026 declined codes', r[48] == 3, r[49])
                if q[48] and q[48] != r[48]:
                    say('LIFE moves of a state', (q[48], r[48]) in ((1, 2), (1, 4), (1, 5)), q[48], r[48])
            breaks += total != A(b, 'holds_window')
            broad += wide != A(b, 'holds_window')
        say('SETTLE-017 SETTLE-018', u(w(0), 28, 4) - u(o(0), 28, 4) == breaks)
        say('STANDIN-141 for comparison', u(w(0), 28, 4) - u(o(0), 28, 4) == broad)
        for h in changed:
            if m.kind(h) == 'LEDGER':
                say('SETTLE-063 SETTLE-092', not u(w(h), 32, 6) & (2**43 - 1) and o(h)[38:40] == w(h)[38:40])
                say('WIRE-104 -102', not any(w(h)[28:32]))
                say('REFUND-005 reserved', not any(w(h)[30:32]) and not any(w(h)[40:48]) and not any(w(h)[57:58]) and not any(w(h)[60:]))

    def barrier(m, new, clean):
        say, z, A = m.say, bytes(64), lambda q, f: g(q, 'AUTH', f)
        w = lambda h: new.get(h, z)
        told = set()
        for a in range(m.A):
            c = w(1 + a)
            base, log = A(c, 'window_base'), A(c, 'decision_log')
            entries = [log >> 4 * j & 15 for j in range(16)]
            say('STANDIN-026 without numbers', not any(c[46:64]), 'bytes 46..64')
            say('STANDIN-073', c[36:38] == c[4:6])
            s, k = A(c, 'standin_sum'), c[38] & 31
            say('STANDIN-074', s <= m.DAY_SUM and k <= m.DAY_COUNT and s <= k * m.MAX and k <= s and k >= entries.count(6))
            say('STANDIN-003 count alone', c[38] == k, c[38])
            say('WIRE byte 39', c[39] == 0)
            if clean:
                say('INV-015', not log and not A(c, 'holds_window') and c[2:4] == c[4:6])
                at = u(w(0), 8, 8)
                if at % T.DAY_NS == 0 and at > m.START_NS:
                    say('STANDIN-075', s == k == 0)
            lim, cyc, nxt = (A(c, f) for f in ('request_limit', 'cycle_requests', 'limit_next'))
            say('LIMIT-043', lim or cyc == nxt == 0)
            say('LIMIT-044', cyc <= lim and cyc <= nxt and nxt <= A(c, 'window_next') if lim else True)
            top = max(m.decided[a], default=-1) + 1
            say('FRONT-049', max(A(c, 'window_next'), A(c, 'network_next'), nxt) <= top)
            for n in range(m.N):
                code = w(m.P0 + a * m.N + n)[49] or (entries[n - base] if 0 <= n - base <= 15 else 0)
                if n not in m.decided[a]:
                    say('FRONT-047', code in (0, 15), code)
                if code == 5:
                    say('LIMIT-045', lim and c[0] == 1 and n < nxt)
                if code in (1, 6, 12):
                    told.add(m.P0 + a * m.N + n)
        say('STANDIN-083', told == set(m.seen))
        for t in m.tables:
            for h in new:
                q, r = t.get(h, z), new[h]
                if h >= m.P0:
                    say('V18 states', q[48] == r[48] or q[48] == 0 or (q[48], r[48]) in ((1, 2), (1, 4), (1, 5)))
                elif m.kind(h) == 'STATEMENT' and q[40] == 1:
                    say('V18 statements', q == r)
        m.tables.append(new)
        past[name] = dict(m.seen), {a: set(v) for a, v in m.decided.items()}, list(m.tables)


ran = []
for sec in [*ex.sections(), *six.sections()]:
    name = sec.split('.')[0]
    if name in ex.SPECIAL or name in ex.LEFT:
        continue
    before = sum(used.values())
    old = name in {q.split('.')[0] for q in six.sections()}
    n, err = ex.example(sec, lambda par: Watch(**par), ex.BASE if old else None, ex.table().get(name) if old else None)
    ran.append((name, sum(used.values()) - before))
    err = [e for e in err if 'legs' not in str(e[0]) and not (name == 'S42')]
    if err:
        print('WRONG VALUE', name, err[:2])
print(len(ran), 'examples;', 'without a test at version 17:', [n for n, k in ran if not k])
print(len(used), 'predicates,', sum(used.values()), 'tests; fewer than 5 tests:', {k: v for k, v in used.items() if v < 5})
for k, v in sorted(hits.items()):
    print('ENDED ' if any(e in k for e in ENDED) else 'BROKEN', k, 'by', len(v), 'examples:', ' '.join(v), '| first:', next(iter(v.values()))[0])
print('ended lines that no example breaks:', sorted(e for e in ENDED if not any(e in k for k in hits)))
