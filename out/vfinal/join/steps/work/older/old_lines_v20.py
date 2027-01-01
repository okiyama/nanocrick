#!/usr/bin/env python3
"""Lines older than version 20 held against the right tables of the worked examples of version 20, E01 to E46 and W01 to W11.  The model
is j20.py: the entry limits over the parts of version 7 and the blocks and late answers of version 17; lines of versions 8 and 9 are tested
only as far as they speak of bytes that must stay as they are.  Each line is a predicate of its own words.  `ENDED` are lines that the
text ends below 20, or below 17: they must be broken, or the check cannot find anything.

python3 old_lines_v20.py TREE    (TREE: a checkout of the line)"""
import collections
import os
import sys
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import j20
import entry_examples as ex
import entry_waiting as W
import w20
import entry_a as T
from entry_a import CARD, CLAIMED, MARK, PROVEN, REFUSED, WINDOW, cost, parts, result, u, F, crc
F = {**F, 'STATEMENT': F.get('STATEMENT', {})}
ENDED = {'TOKEN-073', 'TOKEN-053', 'TOKEN-063', 'TOKEN-037 -038', 'TOKEN-068', 'TOKEN-071', 'STANDIN-117', 'STANDIN-126', 'STANDIN-157',
         'FRONT-040', 'FRONT-046', 'OPS-355', 'STANDIN-074', 'STANDIN-068', 'WIRE-104 -102', 'AUTH-042'}     # the last four ended below 20 already
used, hits, name = collections.Counter(), collections.defaultdict(lambda: collections.defaultdict(list)), ''


def g(b, kind, f):
    o, n, s = F[kind][f]
    return int.from_bytes(b[o:o + n], 'little', signed=bool(s))


def same(b, c, *spans):
    return all(b[i:j] == c[i:j] for i, j in spans)


past = {}                                                   # by example: (seen, decided, tables) at the last barrier, for the life after a kill


class Watch(j20.J):
    def load(m, *k):
        got = super().load(*k)
        seen, decided, tables, issue = past[name]
        m.issue, m.seen, m.tables, m.decided = dict(issue), dict(seen), list(tables), collections.defaultdict(set, {a: set(v) for a, v in decided.items()})
        return got

    def snap(m):
        t = m.table(); return {h: bytes(t[h * 64:h * 64 + 64]) for h in range(len(t) // 64)}

    def say(m, line, ok, *what):
        used[line] += 1
        if not ok:
            hits[line][name].append(what)

    def push(m, rec):
        rec = bytes(rec)
        if m.R != 20:
            return super().push(rec)
        old, e, d, clean = m.snap(), len(m.egress), len(m.dlq), m.clean
        did = super().push(rec)
        new, out, bad = m.snap(), m.egress[e:], m.dlq[d:]
        if not hasattr(m, 'seen'):
            m.seen, m.decided, m.tables, m.issue = {}, collections.defaultdict(set), [], {}
        if rec[22] == 1 and u(rec, 20, 2) == 12 and rec[64] == 1 and not did.startswith('dead') and new != old:
            m.issue.setdefault((u(rec, 16, 4) - 1, m.cls(rec)), u(rec, 24, 8))
        z = bytes(64)
        changed = {h for h in new if new[h] != old.get(h, z)}
        o, w = lambda h: old.get(h, z), lambda h: new.get(h, z)
        if did == 'dropped':
            say, passes = m.say, result(rec) != PROVEN and u(rec, 68, 4) >= m.P0
            say('OPS-355 no DROP', False)
            say('ENTRY-058', not changed and not out and not bad and passes)
            return did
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
            say('TOKEN-063', all(b[i] == c[i] or kind == 'AUTH' and i != 39 and not 46 <= i < 48 for i in range(32, 64)), 'kind', cat)
        if cat not in (2, 12):
            say('TOKEN-054', kind != 'AUTH' or same(b, c, (48, 64)), 'kind', cat)
        if cat == 12:
            say('TOKEN-062 -028', same(b, c, (0, 48)))
        if kind == 'AUTH' and cat != 12:
            say('TOKEN-053', g(c, 'AUTH', 'card_left') <= g(b, 'AUTH', 'card_left'), cat)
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
                say('FRONT-040', c[1] == rec[84] + 8 * (rec[85] >> 1 & 3) + 32 * result(rec), c[1])
                say('AUTH-033 to -037', c[0] == b[0] | 1 and c[2:4] == rec[76:78] and u(c, 4, 4) == x and c[12:16] == rec[72:76]
                    and u(c, 8, 4) == m.sec(u(rec, 8, 8)))
                say('AUTH-038', same(b, c, (16, 24), (48, 64)))
        if cat == 4:
            say('AUTH-042 -046', b == c if b[0] & 8 else c[0] == b[0] | 10 and u(c, 16, 4) == u(b, 16, 4) + x and same(b, c, (1, 16), (32, 64)))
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
        routed, late, k = u(rec, 78, 2) == 1 + a % m.I, u(rec, 80, 4) > m.TIMER, m.cls(rec)
        kind, state, month, lock = parts(A(b, 'card_word'))
        good = state == 1 and rec[84] > 3 if k == CARD else m.token_good(m.before(b), rec) if k else True
        token_bad = k in (1, 2) and not good
        m.decided[a].add(n)
        say('FRONT: no refused leg is accepted', result(rec) != REFUSED)
        lim, cyc, nxt = (A(b, f) for f in ('request_limit', 'cycle_requests', 'limit_next'))
        want = (cyc, nxt) if lim == 0 or n < nxt else (cyc + 1, n + 1) if cyc < lim else (cyc, n + 1)
        within = not (lim and n >= nxt and cyc == lim)
        say('LIMIT-020 to -024 LIMIT-026 STANDIN-043 STANDIN-045 TOKEN-045', (A(c, 'cycle_requests'), A(c, 'limit_next')) == want, did, want)
        say('LIMIT-021', same(b, c, (40, 48)) if lim == 0 else True)
        say('AUTH-022', same(b, c, (0, 4), (8, 16), (24, 28)))
        say('STANDIN-138 TOKEN-062', same(b, c, (46, 56)))
        ds, dc = A(c, 'standin_sum') - A(b, 'standin_sum'), (c[38] & 31) - (b[38] & 31)
        if not routed or not late or k == CARD or token_bad:
            say('STANDIN-030 -032 TOKEN-044', (ds, dc) == (0, 0))
        if i < 0 or i <= 15 and log >> 4 * i & 15:
            say('STANDIN-051 LIMIT-035', same(b, c, (0, 42), (46, 64)) and not out)
            say('AUTH-009 AUTH-014', not out)
            return
        block, now = b[38] >> 5, c[38] >> 5
        if routed and not late and not token_bad:
            say('STANDIN-124', now == (block + 4 if block in (1, 2, 3) and n >= A(b, 'network_next') else block), did, block, now)
        elif token_bad or not routed or k == CARD:
            say('STANDIN-125', now == block, did)
        if i >= 16:
            say('STANDIN-126', same(b, c, (0, 4), (6, 32), (39, 42), (46, 64)) and not out)
            say('AUTH-010 AUTH-012', A(c, 'window_next') == max(A(b, 'window_next'), n + 1))
            return
        code = A(c, 'decision_log') >> 4 * i & 15
        say('AUTH-016', A(c, 'decision_log') ^ log == code << 4 * i)
        say('AUTH-031 WIRE-107', code not in (0, 15) and did == 'code %d' % code)
        say('STANDIN-117', code in (1, 2, 3, 4, 5, 6, 7, 9, 10, 12), code)
        say('STANDIN-050 AUTH-018 TOKEN-049', A(c, 'window_next') == max(A(b, 'window_next'), n + 1))
        say('STANDIN-053 STANDIN-047 STANDIN-048 AUTH-020 AUTH-021 LIMIT-034 TOKEN-048', len(out) == (code in (1, 6)), code)
        if out:
            q = out[0]
            say('WIRE-092 WIRE-093 WIRE-094 TOKEN-055', q[:22] == rec[:22] and q[22] == 2 and q[23:40] == rec[23:40] and q[44:] == rec[44:]
                and u(q, 40, 4) == crc(q))
            at = u(rec, 68, 4)
            say('AUTH-024', at not in m.seen)
            m.seen[at] = code
        dh = A(c, 'holds_window') - A(b, 'holds_window')
        say('AUTH-019 LIMIT-033 STANDIN-049 TOKEN-048', dh == (x if code == 1 else 0), code)
        sold = code == 1 and k == CARD
        say('TOKEN-050', A(c, 'card_left') == A(b, 'card_left') - (x if sold else 0), code)
        say('TOKEN-051 -052', c[60:] == b[60:] if not (sold and kind in (5, 7)) else parts(A(c, 'card_word')) == (kind, 2, month, lock), code)
        left = A(b, 'open_to_buy') - A(b, 'holds_window')
        if not routed:
            say('AUTH-025 STANDIN-030 TOKEN-032', code == 4)
        elif token_bad:
            say('TOKEN-033', code == 9, code)
        elif late and k == CARD:
            say('TOKEN-040', code == 7, code)
        elif late:
            say('STANDIN-033 TOKEN-041 -046', code in (6, 7), 'code', code)
            say('STANDIN-040' if code == 6 else 'STANDIN-041', (ds, dc) == ((x, 1) if code == 6 else (0, 0)))
        elif not good:
            say('TOKEN-034', code == 9, code)
        elif not b[0]:
            say('TOKEN-035', code == 3, code)
        elif not within:
            say('LIMIT-030 -031', code == 5, code)
        elif k == CARD and (x > A(b, 'card_left') or kind in (6, 7) and lock != u(rec, 72, 4)):
            say('TOKEN-037 -038', code == 10, code)
        else:
            say('TOKEN-037 -038', code == (2 if x > left else 1), code)
            if result(rec) == PROVEN:
                say('TOKEN-038 of a proven request', code == (2 if x > left else 1), code)

    def before(m, b):
        """The slot as it stood before the record, with the names of the fields."""
        return type('S', (), {f: g(b, 'AUTH', f) for f in F['AUTH']})()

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
            say('STANDIN-070 TICK-042', same(b, c, (36, 38)))
            say('STANDIN-157', same(b, c, (39, 40), (56, 60)))
            say('TOKEN-053', g(c, 'AUTH', 'card_left') <= g(b, 'AUTH', 'card_left'), 'TICK')
            say('TOKEN-057 -058', all(b[z:z + 4] == c[z:z + 4] or u(c, z, 4) == u(b, z, 4) + 8 for z in (48, 52, 60)))
            say('STANDIN-068 STANDIN-069 TICK-040', c[32:36] + c[38:39] == (bytes(5) if closes else b[32:36] + b[38:39]))
            if not closes:
                say('TICK-041', c[32:36] + c[38:39] == b[32:36] + b[38:39])
            say('LIMIT-040', same(b, c, (40, 42), (44, 48)))
            say('STANDIN-072 AUTH', same(b, c, (46, 48)))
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
            say('TOKEN-073 but for byte 39', not any(c[46:48]))
            say('STANDIN-073', c[36:38] == c[4:6])
            s, k = A(c, 'standin_sum'), c[38] & 31
            say('STANDIN-074', s <= m.DAY_SUM and k <= m.DAY_COUNT and s <= k * m.MAX and k <= s and k >= entries.count(6))
            say('STANDIN-003 count alone', c[38] == k, c[38])
            say('TOKEN-073', c[39] == 0, c[39])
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
            left, word_ = A(c, 'card_left'), parts(A(c, 'card_word'))
            say('TOKEN-066', 0 <= left <= 99_999_999 and (word_[0] or not left), left)
            say('TOKEN-066 words', all(parts(u(c, z, 4))[1] in ((1, 2) if u(c, z, 4) & 7 else (0, 2)) for z in (48, 52, 60)))
            sold = [q for q in m.egress if u(q, 64, 4) == 1 + a and m.cls(q) == CARD]
            if (a, CARD) in m.issue:
                say('TOKEN-068', m.issue[a, CARD] - left == sum(u(q, 24, 8) for q in sold), left)
                say('TOKEN-068 single use', word_[0] not in (5, 7) or len(sold) <= (word_[1] == 2))
            for n in range(m.N):
                pre = w(m.P0 + a * m.N + n)[1]
                say('FRONT-046', pre >> 7 == 0, pre)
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
                    say('FRONT-050 a presentation stays', not q[0] & 1 or q[1] == r[1])
                    say('V18 states', q[48] == r[48] or q[48] == 0 or (q[48], r[48]) in ((1, 2), (1, 4), (1, 5)))
                elif m.kind(h) == 'AUTH':
                    say('TOKEN-071', not u(q, 60, 4) or g(r, 'AUTH', 'card_left') <= g(q, 'AUTH', 'card_left'))
                    say('TOKEN-071 words', all(not q[z] >> 3 & 3 or r[z] >> 3 & 3 >= q[z] >> 3 & 3 and r[z] & 7 == q[z] & 7 for z in (48, 52, 60)))
                elif m.kind(h) == 'STATEMENT' and q[40] == 1:
                    say('V18 statements', q == r)
        m.tables.append(new)
        past[name] = dict(m.seen), {a: set(v) for a, v in m.decided.items()}, list(m.tables), dict(m.issue)


ran = []
ex.COUNTS.clear()
for sec in ex.sections():
    name = sec.split('.')[0]
    if name in ('E13', 'E34', 'E35'):                       # pairs, version 12 and parameters
        continue
    before = sum(used.values())
    n, err = ex.example(sec, lambda par: Watch(**par))
    ran.append((name, sum(used.values()) - before))
    if err and name != 'E12':                               # E12 names the low five bits of byte 38
        print('WRONG VALUE', name, err[:2])
for sec in w20.re.split(r'^## (?=W\d+\.)', open(W.PAGE).read(), flags=w20.re.M)[1:]:
    name = sec[:3]
    before = sum(used.values())
    n, err = w20.play(sec, lambda par: Watch(**par))
    ran.append((name, sum(used.values()) - before))
    if err:
        print('WRONG VALUE', name, err[:2])
print(len(ran), 'examples;', 'without a test at version 20:', [n for n, k in ran if not k])
print(len(used), 'predicates,', sum(used.values()), 'tests; fewer than 5 tests:', {k: v for k, v in used.items() if v < 5})
for k, v in sorted(hits.items()):
    print('ENDED ' if any(e in k for e in ENDED) else 'BROKEN', k, 'by', len(v), 'examples:', ' '.join(v), '| first:', next(iter(v.values()))[0])
print('ended lines that no example breaks:', sorted(e for e in ENDED if not any(e in k for k in hits)))
