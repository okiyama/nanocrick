#!/usr/bin/env python3
"""Second look at version 7.
second_look.py cases PAGE    my errors of the first look, and the start of the term, against the examples of PAGE: which examples show each
second_look.py line PAGE     P24 and B19 of the joined line, with my model of version 7 and stand-in (version 6) added to it from stand-in-design 2 to 6;
                             readings: A (ruled), B (the part counts as the news), C (the approval goes on waiting), R (a reversal ends the approval at once)"""
import re, struct, sys, inspect
sys.dont_write_bytecode = True
import cardrules.model as cm, stated_v7 as sv
from cardrules import *
from cardrules.records import *
SRC = open(cm.__file__).read()
def variant(*pairs):
    s = SRC
    for a, b in pairs: assert s.count(a) == 1, (s.count(a), a); s = s.replace(a, b)
    d = {'__name__': 'cardrules.variant', '__package__': 'cardrules'}; exec(compile(s, 'variant', 'exec'), d); return d['Model']
CONF = "            q.settled_s = now\n            if q.response == 1: q.state = 1; q.hold = q.request_amount; l.confirmed_holds += q.hold\n            else: q.state = 3\n        d = "
WRONG = {
 'the confirm rule leaves settled_s': [(CONF, CONF.replace('q.settled_s = now', 'pass'))],
 'the confirm rule leaves settled_s of a declined request': [(CONF, CONF.replace('q.settled_s = now', 'if q.response == 1: q.settled_s = now'))],
 'the timestamp of a reversal is not judged': [('m.OPEN_NS <= ts < m.END_NS', '(cat == 8 or m.OPEN_NS <= ts < m.END_NS)')],
 'a reversal stamped END_NS is accepted': [('m.OPEN_NS <= ts < m.END_NS', '(m.OPEN_NS <= ts < m.END_NS + (cat == 8))')],
 'a part stamped END_NS is accepted': [('m.OPEN_NS <= ts < m.END_NS', '(m.OPEN_NS <= ts < m.END_NS + (cat == 4))')],
 'a part before the day before the range is accepted': [('m.OPEN_NS <= ts < m.END_NS', '((cat == 4 or m.OPEN_NS <= ts) and ts < m.END_NS)')],
 'a part stamped OPEN_NS is refused': [('m.OPEN_NS <= ts < m.END_NS', 'm.OPEN_NS + (cat == 4) <= ts < m.END_NS')],
}
def cases(page):
    ex = sv.examples(open(page).read())
    for what, pairs in WRONG.items():
        sv.Model = variant(*pairs); hit = {}; silent = set()
        for name, _, body in ex:
            if name in ('X4', 'X6'): continue
            _, bad, _ = sv.work(name, body)
            vals = [b for b in bad if b[1] != 'invariants']
            if vals: hit[name] = vals[0][1:]
            silent |= {x for b in bad if b[1] == 'invariants' for x in b[5]}
        print(what, '|', len(hit), 'examples:', ' '.join(list(hit)[:8]), '| first:', next(iter(hit.values()), 'NOTHING'), '| invariants:', sorted(silent) or 'none')
    sv.Model = cm.Model

NEVER = 4294967295
class Joined(cm.Model):
    """Version 7 with stand-in: 5.1 to 5.4 and 6 of stand-in-design; timer, greatest amount, day's sum, day's count."""
    limits = (2000, 20000, 50000, 5); reading = 'A'
    def net(m, a, f, v=None):
        o, c = {'standin_sum': (32, 'I'), 'network_next': (36, 'H'), 'standin_count': (38, 'B')}[f]; at = m.p.auth(a) * 64 + o
        if v is None: return struct.unpack_from('<' + c, m.table, at)[0]
        struct.pack_into('<' + c, m.table, at, v)
    def apply(m, b):
        st, cat = b[22], struct.unpack_from('<H', b, 20)[0]
        if st != 1 or cat not in (2, 3, 7): return super().apply(b)
        c = bytearray(b)                                             # judge the record as its version 7 twin without the new field
        if cat == 7: c[20:22] = b'\x08\0'
        else: ms = struct.unpack_from('<I', b, 80)[0]; c[80:84] = bytes(4); m.ms = ms
        c[40:44] = struct.pack('<I', crc(c)); assert struct.unpack_from('<I', b, 40)[0] == crc(b)
        m.advising = cat == 7; m.whole = b; n = len(m.egress); o = super().apply(bytes(c)); m.advising = False
        return o
    def _reversal(m, s, x):
        if getattr(m, 'advising', False): s.legs |= 4
        else: super()._reversal(s, x)
    def _decide(m, a, n, x, issuer, b):
        timer, most, day, times = m.limits
        code = None
        if issuer == 1 + a % m.p.I and m.ms > timer:
            S, C = m.net(a, 'standin_sum'), m.net(a, 'standin_count')
            if n < m.net(a, 'network_next') or x > most or S + x > day or C + 1 > times: code = 7
            else: code = 6; m.net(a, 'standin_sum', S + x); m.net(a, 'standin_count', C + 1)
        m.net(a, 'network_next', max(m.net(a, 'network_next'), n + 1))
        if code is None:
            k = len(m.egress); super()._decide(a, n, x, issuer, b)
            if len(m.egress) > k: m.egress[-1] = m._out()
            return
        m._within(a, n); s = m.auth(a); i = n - s.window_base
        if i < 0 or i < 16 and s.decision_log >> 4 * i & 15: return
        s.window_next = max(s.window_next, n + 1)
        if i >= 16: return
        s.decision_log |= code << 4 * i
        if code == 6: m.egress.append(m._out())
    def _out(m): e = bytearray(m.whole); e[22] = 2; e[40:44] = crc(e).to_bytes(4, 'little'); return bytes(e)
    def tick(m, S):
        w = m.world; p = w.last_settle_ns or m.START_NS; good = m.START_NS <= S <= m.END_NS and S > w.last_settle_ns
        super().tick(S)
        if good and S // DAY_NS > p // DAY_NS:
            for a in range(m.p.A): m.net(a, 'standin_sum', 0); m.net(a, 'standin_count', 0)
    def _settle7(m, l, q, S, closes):
        if q.state == 0 and q.legs & 1 and q.response == 6:
            told = q.legs & 4 or m.reading == 'B' and q.clearing_amount > q.posted
            if told:                                                 # the hold of an advised approval, then as if the issuer had given it
                q.settled_s = m.stored(S); q.state = 1; q.hold = q.request_amount; l.confirmed_holds += q.hold
                if m.reading == 'C' and q.posted:                    # what a waiting part has posted already
                    pass
                return super()._settle7(l, q, S, closes)
            if m.reading == 'C' and q.clearing_amount > q.posted:
                d = q.clearing_amount - q.posted; q.posted += d; l.posted_balance += d; l.cycle_purchases += d; l.cycle_purchase_count += 1; q.settled_s = m.stored(S); return
            if m.reading == 'R' and q.reversed_amount >= q.request_amount and not q.clearing_amount:
                q.state = 5; q.settled_s = m.stored(S); return
            r = q.legs; q.legs &= ~1                                 # not advised: the confirm rule does nothing
            try: rl = None; super()._settle7(l, q, S, closes)
            finally: q.legs = r
            return
        return super()._settle7(l, q, S, closes)
def advice(p, a, n, ts, x, **kw): return reversal(p, a, n, ts, x, cat=7, **kw)
def late(b): b = bytearray(b); b[80:84] = struct.pack('<I', NEVER); seal(b); return bytes(b)
def line(page):
    text = {n: b for n, _, b in sv.examples(open(page).read())}
    for reading in 'ABCR':
        for name in ('P24', 'B19'):
            body = text[name]; run = re.search(r'^Run: (.*)$', body, re.M)[1]; R, p, cyc, lim = sv.params(run, body)
            m = Joined(7, p); m.reading = reading; g = re.search(r'`STANDIN_MAX_AMOUNT = ([\d,]+)`', run); m.limits = (2000, sv.num(g[1]), 50000, 5)
            ev = [(t, k, b, tag) for t, k, b, tag in sv.stream(p, run, re.sub(r'(?s)\| Record at.*?\n\n', '', body), cyc, lim)]
            for h, rows in sv.tables(body):
                if h[0] != 'Record at': continue
                for t, w, o in rows:
                    v = w.replace('`', ''); mm = re.match(r'(.*): slot (\d+), ([\d,]+)$', v); n = int(mm[2]) - p.approval(0, 0); x = sv.num(mm[3]); ts = sv.when(t); kw = dict(merchant=77, mcc=5411)
                    if v.startswith('ADVICE'): bs = [advice(p, 0, n, ts, x, **kw)]
                    elif v.startswith('AUTH'):
                        bs = [auth_decide(p, 0, n, ts, x, **kw), auth_record(p, 0, n, ts, x, **kw)]
                        if 'answer_ms never' in v: bs = [late(b) for b in bs]
                    else: bs = sv.build(p, w, ts)
                    ev += [(ts, 1, b, (w, o)) for b in bs]
            ev.sort(key=lambda e: e[:2]); at = {}; bad = []; n = 0
            for t, _, b, tag in ev:
                e = len(m.egress); o = m.apply(b)
                if tag == 'T': at[t] = bytes(m.table)
                elif tag and tag != 'C':
                    n += 1
                    if struct.unpack_from('<H', b, 20)[0] == 2:
                        s = m.auth(0); k = struct.unpack_from('<I', b, 68)[0] - p.approval(0, 0); code = s.decision_log >> 4 * (k - s.window_base) & 15
                        want = {'approved by the network, emitted': (6, 1), 'approved, emitted': (1, 1), 'declined by the network, code 7': (7, 0)}[tag[1]]
                        if (code, len(m.egress) - e) != want: bad.append((tag[0], 'text', want, 'model', (code, len(m.egress) - e)))
                    elif o != 'accepted' or len(m.egress) != e: bad.append((tag[0], o))
            v = cm.Model(7, p)
            def eq(what, got, want):
                nonlocal n; n += 1
                if got != want: bad.append((what, 'text', want, 'model', got))
            for h, rows in sv.tables(body):
                if h[0] != 'After the TICK': continue
                for r in rows:
                    v.table = bytearray(at[sv.when(r[0])]); q, l, s = v.slot(int(r[1])), v.ledger(0), v.auth(0)
                    for i, (f, c) in enumerate(zip(h[2:], r[2:], strict=True)):
                        eq((r[0], f), getattr(q if i < 9 else s if f == 'open_to_buy' else l, f), sv.num(c.split()[0]))
            for t, sl, rest in re.findall(r'^After the TICK of (.*?), slot (\d+) has (.*)\.$', body, re.M):
                m.table = bytearray(at[sv.when(t)])
                for f, x in re.findall(r'`(\w+)` ([\d,]*\d)', rest): eq((t, f), m.net(int(sl) - 1, f) if f.startswith(('standin', 'network')) else getattr(m.slot(int(sl)), f), sv.num(x))
            print('reading', reading, name, n, 'values,', len(bad), 'differ', *[f'\n    {b}' for b in bad[:6]])
{'cases': cases, 'line': line}[sys.argv[1]](sys.argv[2])
