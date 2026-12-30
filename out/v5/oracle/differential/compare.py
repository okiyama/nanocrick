#!/usr/bin/env python3
"""compare.py DIR [WORKERS]: runs the Python model over DIR/in.bin and holds it against DIR/out.bin of oracle_runner, record by record."""
import sys, os, json, struct, collections, multiprocessing, mmap
sys.path.insert(0, '/home/julian/Projects/nanocrick-notes/out/v5/text-inspect/model')
from cardrules import *
from cardrules.model import iso
from cardrules.records import crc
from cardrules.model import LAYOUT
from cardrules.records import DAY_NS
NL, NS = len(LAYOUT['LEDGER']) + 1, len(LAYOUT['STATEMENT'])
def load(path):
    with open(path, 'rb') as f: return mmap.mmap(f.fileno(), 0, access=mmap.ACCESS_READ)
def index(d):
    """(id, in offset, records) for each stream; out offsets come from the runner's own lengths."""
    b = load(d + '/in.bin'); n, = struct.unpack_from('<I', b); o = 4; r = []
    for _ in range(n): h = struct.unpack_from('<13I', b, o); r.append((h, o + 52)); o += 52 + 128 * h[9]
    return b, r
def outs(d, heads):
    """Offsets of the streams in out.bin."""
    b = load(d + '/out.bin'); o = 0; pos = []
    for h, _ in heads:
        assert struct.unpack_from('<I', b, o)[0] == h[0]; pos.append(o); ok = b[o + 4]; n, = struct.unpack_from('<I', b, o + 5); o += 9
        if not ok: o += n; continue
        for _ in range(h[9]): c, = struct.unpack_from('<I', b, o + 8); o += 12 + 68 * c + 28 * (h[1] + 1)
    assert o == len(b), (o, len(b)); return b, pos
def fields(m, i):
    s = m.slot(i); return s.k, s.fields()
def one(h, recs, b, o, cover=None):
    """First difference of one stream, or None; and how many records and LEDGER and STATEMENT fields were compared."""
    p = Params.__new__(Params)
    for k, v in zip(('A', 'START_DAY', 'DAYS', 'N', 'I'), h[1:6]): setattr(p, k, v)
    p.RUN_TAG = h[10] | h[11] << 32; p.LATE_FEE_FIRST, p.LATE_FEE_REPEAT, p.HOLD_DAYS = h[7], h[8], h[12]; R = h[6]; p._C = p.C if 1 <= p.DAYS <= 3660 else 0
    ok = b[o + 4]; n, = struct.unpack_from('<I', b, o + 5); o += 9
    try: m = Model(R, p)
    except Refused: return (None if not ok else 'the model refuses the parameters, the oracle does not'), 0, 0
    if not ok: return 'the oracle refuses the parameters: ' + b[o:o + n].decode(), 0, 0
    if n != p.slot_count: return f'slot_count {n}, model {p.slot_count}', 0, 0
    tab = bytearray(n * 64); C, A = p._C, p.A; per = A * (NL - (R < 3) + C * NS); w = 0; hist = {}
    for i in range(h[9]):
        r = recs[128 * i:128 * i + 128]; e0 = len(m.egress)
        note = watch(m, r, hist, cover, w) if cover is not None else None
        was = v4_before(m, r) if cover is not None and R >= 4 and r[22] == 0xFC else None
        x = m.apply(r)
        if note: note(x)
        if was: v4_after(m, was, cover, x)
        w += x == 'tick' and m.world.last_settle_ns == struct.unpack_from('<Q', r, 8)[0]
        fl, op, rs, cr, c = struct.unpack_from('<BBHII', b, o); o += 12
        for _ in range(c): s, = struct.unpack_from('<I', b, o); tab[64 * s:64 * s + 64] = b[o + 4:o + 68]; o += 68
        ls = struct.unpack_from('<%dI' % (7 * (A + 1)), b, o); o += 28 * (A + 1)
        dl = isinstance(x, tuple)
        if cover is not None and dl: cover[f'dead letter, reason {x[1]}'] += 1
        if cover is not None and len(m.egress) > e0: cover['egress'] += 1
        want = (int(len(m.egress) > e0) | dl << 1 | (x == 'checkpoint') << 2, m.dead[-1][45] if dl else 0, x[1] if dl else 0, crc(r))
        if (fl, op, rs, cr) != want: return f'record {i}: outcome (flags, operator, reason, crc) oracle {(fl, op, rs, cr)}, model {want}', i, per * i
        if tab != m.table:
            s = next(s for s in range(n) if tab[64 * s:64 * s + 64] != m.table[64 * s:64 * s + 64]); k, mine = fields(m, s); t = m.table; m.table = tab; _, its = fields(m, s); m.table = t
            return f'record {i}: {k} slot {s}: ' + (', '.join(f'{f} oracle {its[f]}, model {mine[f]}' for f in mine if mine[f] != its[f]) or 'reserved bytes'), i, per * i
        for a in range(A + 1):
            c = m.ledger(a).cycles_closed if a < A else 0; t = m.statement(a, c - 1) if c else None
            q = (1, c - 1, t.closing_day, t.due_day, t.minimum_due if R >= 2 else 0, t.new_balance & 0xFFFFFFFF, (t.new_balance >> 32) & 0xFFFFFFFF) if c else (0,) * 7
            if ls[7 * a:7 * a + 7] != q: return f'record {i}: last_statement({a}) oracle {ls[7 * a:7 * a + 7]}, model {q}', i, per * i
    if cover is not None:
        for a in range(A):
            if R >= 5: cover['account with a limit'] += m.auth(a).request_limit > 0
            for q in range(p.N): cover[f'response {m.approval(a, q).response}'] += 1
        cover['kind 6 dead-lettered'] += sum(r[20:23] == b'\6\0\1' for r in m.dead)
        for a in range(A):
            v = m.ledger(a).cycles_closed; f = [m.statement(a, c) for c in range(v)]
            for c, s in enumerate(f):
                if R >= 3 and s.late_fee:
                    prev = [f[j].late_fee for j in range(max(0, c - 6), c)]; cover['late fee, ' + ('repeat' if any(prev) else 'first') + (', capped' if s.late_fee == f[c - 1].minimum_due else '')] += 1
                    if any(x.late_fee and civil(x.closing_day)[0] < civil(s.closing_day)[0] for x in f[max(0, c - 6):c]): cover['repeat fee because of a fee of the year before'] += 1
                if R >= 3 and s.flags and not s.late_fee: cover['mark with a fee of 0'] += 1
                if s.minimum_due == 0: cover['statement that asks for nothing'] += 1
    return None, h[9], per * h[9]
def watch(m, r, hist, cover, w):
    """What a payment meets, from the numbers of the stream alone."""
    if m.R < 2 or r[20] != 5: return
    dom_ = struct.unpack_from('<I', r, 16)[0]; a = dom_ - 1 - m.p.A
    if not 0 <= a < m.p.A: return
    l = m.ledger(a); v = l.cycles_closed, l.past_due, l.cycle_late_fee if m.R >= 3 else 0; y = civil(m.world.last_settle_ns // DAY_NS)[0]
    def note(x):
        if x != 'accepted': return
        num = struct.unpack_from('<H', r, 68)[0]; seen = hist.setdefault(a, {}); hi = max(seen, default=-1)
        if num in seen: cover['repeat' + (' of the highest' if num == hi else ' of a number up to five below' if hi - num <= 5 else ' further below')] += 1; return
        if num > hi: cover['in order' if num == hi + 1 else f'passes over {min(num - hi - 1, 6)}{"" if num - hi - 1 < 6 else " or more"}'] += 1
        else:
            d = hi - num; over = min((q for q in seen if q > num), key=lambda q: seen[q][0]); f = seen[over]     # who overtook it first
            cover[f'overtaken, {min(d, 7)}{" or more" if d >= 7 else ""} below'] += 1
            if d <= 5:
                say = 'taken out of turn' if m.R >= 3 else 'lost, within five numbers,'
                if f[0] != w: cover[say + ' after a later step'] += 1
                if f[1] != v[0]: cover[say + ' after a later cycle close'] += 1
                if v[1]: cover[say + ' while marked past due' + (', with a fee' if v[2] else ', fee 0')] += 1
                if f[2] != y and f[0]: cover[say + ' after a year\'s end'] += 1
        seen[num] = (w, v[0], y)
    return note
def lives(m):
    """(state, flags, hold, posted, settled_s, request_amount, legs) of every approval that is not all zero, by its slot."""
    p = m.p; f = 64 * (p.slot_count - p.A * p.N); t = m.table; z = bytes(64); r = {}
    for o in range(f, len(t), 64):
        if t[o:o + 64] != z: r[o] = (t[o + 48], t[o + 50], *struct.unpack_from('<3I', t, o + 52), struct.unpack_from('<I', t, o + 4)[0], t[o])
    return r
def v4_before(m, r):
    p = m.p; return lives(m), m.world.last_settle_ns, [(m.ledger(a).cycles_closed, m.ledger(a).cycle_late_fee) for a in range(p.A)]
def v4_after(m, was, cover, x):
    """What a step of version 4 did, read from the tables before and after it."""
    before, ns0, books = was; ns = m.world.last_settle_ns
    if x != 'tick' or ns == ns0: return
    p = m.p; op = p.START_DAY * DAY_NS; day0 = (ns0 or op) // DAY_NS; days = ns // DAY_NS - day0; now = (ns - DAY_NS * (p.START_DAY - 1)) // 10 ** 9; term = p.HOLD_DAYS * 86400
    cover['step that closes ' + ('no day' if not days else 'one day' if days == 1 else 'several days')] += 1; ends = collections.Counter(); late = 0
    for o, y in lives(m).items():
        w = before.get(o, (0,) * 7); a = (o // 64 - (p.slot_count - p.A * p.N)) // p.N
        if w[0] == 1 and y[0] == 4:
            ends[a] += 1; age = now - w[4]; cover['expiry'] += 1; cover[f'expiry, term {p.HOLD_DAYS}' if p.HOLD_DAYS in (1, 3660) else 'expiry, another term'] += 1
            if age == term: cover['expiry at the exact second'] += 1
            if now % 86400: cover['expiry by a step that stands after midnight'] += 1
            if now - now % 86400 - w[4] < term: cover['expiry that the midnight before would not give'] += 1
            if days > 1: cover['expiry in a step that closes several days'] += 1
        if w[0] == 1 and y[0] == 1:
            if not days and now - w[4] >= term: cover['term over, but the step closes no day'] += 1
            if days and 0 < term - (now - w[4]) <= 3600: cover['held with at most an hour of the term left, at a step that closes a day'] += 1
            if days and term - (now - w[4]) == 1: cover['held with one second of the term left, at a step that closes a day'] += 1
        if w[0] == 1 and y[0] == 2 and now - w[4] >= term and days: cover['clearing in time in the step that would end the hold'] += 1
        if w[0] == 4 and not w[3] and y[3]:
            late += 1; cover[f'late clearing, flags {y[1]}'] += 1
            if now - w[4] < 86400 + 1: cover['late clearing within a day of the expiry'] += 1
            if days: cover['late clearing in a step that closes a day'] += 1
    for a in range(p.A):
        l = m.ledger(a)
        if ends[a] > 1: cover['several expiries of one account in one step'] += 1
        if ends[a] and l.cycles_closed > books[a][0]:
            cover['expiry and a cycle close in one step'] += 1
            if m.statement(a, l.cycles_closed - 1).minimum_due and now >= 0 and l.past_due: cover['the same while marked past due'] += 1
        if ends[a] and l.cycle_late_fee and not books[a][1]: cover['expiry and a late fee in one step'] += 1
    if sum(ends.values()) and civil(day0)[0] != civil(ns // DAY_NS)[0]: cover["expiry in the step that closes a year"] += 1
    if len(ends) > 1: cover['expiries of several accounts in one step'] += 1
    if late and ends: cover['late clearing and an expiry in one step'] += 1
def work(a):
    lo, hi = a; b, heads, ob, pos = SHARED; cov = collections.defaultdict(collections.Counter); res = []; cs = collections.defaultdict(collections.Counter)
    for i in range(lo, hi):
        h, o = heads[i]; c = collections.Counter(); diff, n, f = one(h, b[o:o + 128 * h[9]], ob, pos[i], c); cov[h[6]].update(c); cs[h[6]].update(c.keys()); res.append((i, h[6], diff, n, f))
    return res, dict(cov), dict(cs)
if __name__ == '__main__':
    d = sys.argv[1]; k = int(sys.argv[2]) if len(sys.argv) > 2 else 6; names = json.load(open(d + '/names.json')); n = len(names); step = max(1, n // 60)
    b, heads = index(d); ob, pos = outs(d, heads); SHARED = b, heads, ob, pos                  # inherited by the forked workers
    with multiprocessing.get_context('fork').Pool(k) as pool: parts = pool.map(work, [(i, min(n, i + step)) for i in range(0, n, step)], chunksize=1)
    tot = collections.defaultdict(lambda: [0, 0, 0, 0]); cov = collections.defaultdict(collections.Counter); cs = collections.defaultdict(collections.Counter); diffs = []
    for res, c, s in parts:
        for R in c: cov[R].update(c[R]); cs[R].update(s[R])
        for i, R, x, a, f in res:
            t = tot[R, names[i].split()[0]]; t[0] += 1; t[1] += a; t[2] += f; t[3] += x is not None
            if x: diffs.append((i, R, names[i], x))
    for (R, g), t in sorted(tot.items()): print(f'R = {R}, {g}: {t[0]} streams, {t[1]} records, {t[2]} LEDGER and STATEMENT field values compared, {t[3]} streams differ')
    for R in sorted(cov):
        print(f'met at R = {R} (times; streams):'); [print(f'   {k}: {v}; {cs[R][k]}') for k, v in sorted(cov[R].items())]
    print('DIFFERENCES:', len(diffs)); [print('  stream', *x) for x in diffs[:20]]
    json.dump(diffs, open(d + '/diffs.json', 'w')); sys.exit(bool(diffs))
