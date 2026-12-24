"""The worked cases F0 to F20 of rules-design 10.3, built with my own record encoder; every number stated there, and every
number of SETTLE-077..090 and STMT-060, 065..101 (read from the spec text itself). Lists all that disagree."""
import datetime, os, re, struct, sys
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import oracle as o
H = 3_600_000_000_000
held = 0; wrong = []
def eq(what, got, want):
    global held
    if got == want: held += 1
    else: wrong.append(f'{what}: text {want}, program {got}')
def day(text): return datetime.date.fromisoformat(text).toordinal() - o.EPOCH
def ts(text):
    d, _, t = text.partition('T'); h, m, s = (list(map(int, t.split(':'))) + [0, 0, 0])[:3] if t else (0, 0, 0)
    return day(d)*24*H + (h*3600+m*60+s)*10**9
def rec(status, seq, t, dom=0, cat=0, layout=0, x=0, payload=b''):
    r = o.ENVELOPE.pack(seq, t, dom, cat, status, layout, x, 0, 0, 1, 0, 0) + bytes(16) + payload.ljust(64, b'\0')
    return r[:40] + o.record_crc(r).to_bytes(4, 'little') + r[44:]

class Case:
    """buys: (account, request number, day after the first, cents). pays: (time, cents). gaps: (last TICK before, first after)."""
    def __init__(self, days, buys=None, pays=(), start=21184, cycle_day=1, first=3000, repeat=4100, gaps=(), accounts=(0,), R=3):
        self.p = p = o.Params(2, start, days, 4, 4, R, 77, first, repeat); self.m = m = o.Model(p); self.snaps = {}
        buys = [(0, 0, 0, buys)] if isinstance(buys, int) else buys or []
        ev = []; D = 24*H; t0 = start*D
        for a in accounts: ev.append((t0-H, 1, dict(dom=1+a, cat=1, x=1_000_000, payload=bytes([cycle_day]))))
        for a, n, d, x in buys:
            slot = p.approval(a, n); pl = struct.pack('<IIIHH', 1+a, slot, 7, 5411, 1+a); t = t0+d*D
            ev += [(t+9*H+H//2, 1, dict(dom=1+a, cat=2, x=x, payload=pl)), (t+9*H+H//2, 2, dict(dom=slot, cat=3, x=x, payload=pl)),
                   (t+15*H+H//4, 1, dict(dom=slot, cat=4, x=x, payload=pl))]
        nr = {}
        for k, (t, x, *acct) in enumerate(pays):
            a = acct[0] if acct else 0; n = nr.get(a, 0); nr[a] = n+1
            ev.append((ts(t), 3, dict(dom=p.ledger(a), cat=5, x=x, payload=struct.pack('<IH', 1+a, n))))
        e = 0
        for k in range(24*days+1):
            t = t0+k*H
            if any(ts(lo) < t < ts(hi) for lo, hi in gaps): continue
            ev.append((t, -2, dict(status=0xFC)))
            if k % 24 == 0: ev.append((t, -1, dict(status=0xFF)))
        ev.sort(key=lambda z: z[:2]); self.last = t0+days*D
        for q, (t, _, f) in enumerate(ev, 1):
            f = dict(f); st = f.pop('status', 1)
            _, dead, _ = m.push(rec(st, q, t, layout=0xA0 if st == 1 else 0, **f)); assert dead is None, f
            if st == 0xFC: self.snaps[t] = self.snap()
    def snap(self):
        p, m = self.p, self.m; w = {0: m.world}
        for a in range(2): w[p.auth(a)] = m.auths[a]; w[p.ledger(a)] = m.ledgers[a]
        w.update(m.statements); w.update(m.approvals)
        return {s: type(v).unpack(v.pack()) for s, v in w.items()}
    def at(self, t): return self.snaps[ts(t) if isinstance(t, str) else t]
    def end(self): return self.snaps[self.last]

F0 = Case(91, 600000)
five = [(f'2028-0{m}-20T12:00', 10000) for m in range(2, 7)]
F = {'F0': F0, 'F1': F0, 'F2': Case(274, 600000, five), 'F3': Case(274, 600000, five+[('2028-07-20T12:00', 10000)]),
 'F4': Case(60, 30000), 'F5': Case(60, 1500), 'F6': Case(60, 30000, [('2028-01-20T12:00', 2499)]),
 'F7': Case(60, None, [('2028-01-01T15:15', 10000)]), 'F7n': Case(60),
 'F8': Case(60, 30000, [('2028-01-24T23:59:59', 30000)]), 'F9': Case(60, 30000, [('2028-01-25T00:00:01', 30000)]),
 'F9b': Case(60, 30000, [('2028-01-25T00:00:00', 30000)]),
 'F10a': Case(59, 600000, start=20850, cycle_day=5), 'F10b': Case(60, 600000, start=21215, cycle_day=5),
 'F11': Case(123, 600000, start=21458), 'F12': Case(60, 600000, gaps=[('2028-01-24T23:00', '2028-02-02')]),
 'F13': Case(60, 600000, [('2028-01-26T12:00', 6000)], gaps=[('2028-01-24T23:00', '2028-02-02')]),
 'F14': Case(60, 600000, first=0), 'F15': Case(60, [(0, 0, 0, 30000), (0, 1, 2, 600000)]),
 'F16': Case(60, [(0, 0, 0, 600000), (1, 0, 0, 600000)], [('2028-01-20T12:00', 10000, 1)], accounts=(0, 1)),
 'F17': Case(61, 600000, gaps=[('2028-01-24T23:00', '2028-03-02')]),
 'F18': Case(60, 600000, gaps=[('2028-01-01T23:00', '2028-01-15'), ('2028-01-31T23:00', '2028-02-26')]),
 'F19': Case(123, 600000, start=21458, cycle_day=28), 'F20': Case(274, 600000, repeat=0)}

def chk(case, when, slot, **kw):
    s = (F[case].end() if when is None else F[case].at(when))[slot]
    for k, v in kw.items(): eq(f'{case} {when or "end"} slot {slot} {k}', getattr(s, k), v)
def S(case, c, when=None, **kw): chk(case, when, 5+c, **kw)
def ytd(case, *want):
    q = F[case]; eq(f'{case} year to date', tuple(q.m.fees_year_to_date(0, c) for c in range(len(want))), want)

# ---- general statements of 10.3
for name, q in F.items():
    amount = {'F7': 0, 'F7n': 0, 'F4': 30000, 'F5': 1500, 'F6': 30000, 'F8': 30000, 'F9': 30000, 'F9b': 30000, 'F15': 30000}.get(name, 600000)
    e = q.end(); C = q.p.C; day0 = {'F10a': 5, 'F10b': 5, 'F19': 28}.get(name, 1)
    chk(name, None, 5, purchases=amount, purchase_count=int(amount > 0), late_fee=0, flags=0, payments=10000 if name == 'F7' else 0, previous_balance=0)
    chk(name, None, 3, cycle_purchases=0, cycle_payments=0, payments_window=0)
    for c in range(C):
        z = e[5+c]; eq(f'{name} S{c} closes on the cycle day', o.dom(z.closing_day), day0)
        if name not in ('F17', 'F18'):
            eq(f'{name} S{c} cut', z.cut_day, z.closing_day+1 if not (name in ('F12', 'F13') and c == 1) else 21216)
            if day0 == 1: eq(f'{name} S{c} due', z.due_day, z.closing_day+23)
        if c and (name, c) != ('F15', 1): eq(f'{name} S{c} purchases', (z.purchases, z.purchase_count), (0, 0))
        if c: eq(f'{name} S{c} previous', z.previous_balance, e[4+c].new_balance)
    t0 = q.p.START_NS
    for t, s in q.snaps.items():
        if t < t0+16*H and t >= t0+10*H and amount: eq(f'{name} hold', s[1].open_to_buy, 1_000_000-amount)
        elif t >= t0+16*H:
            low = 600000 if name == 'F15' and t0+58*H <= t <= t0+63*H else 0
            eq(f'{name} open_to_buy at {t}', s[1].open_to_buy, 1_000_000-s[3].posted_balance-low)

# ---- the cases
S('F0', 0, '2028-01-02', new_balance=600000, late_fee=0, minimum_due=6000, due_day=21207, flags=0)
chk('F0', '2028-01-25', 3, past_due=1, cycle_late_fee=3000, posted_balance=603000, cycle_purchases=0); chk('F0', '2028-01-25', 1, open_to_buy=397000)
S('F0', 1, '2028-02-02', previous_balance=600000, purchases=0, payments=0, late_fee=3000, new_balance=603000, minimum_due=9030, closing_day=21215, due_day=21238, purchase_count=0, flags=1)
chk('F0', '2028-02-02', 3, past_due=0, cycle_late_fee=0)
chk('F1', '2028-02-25', 3, past_due=1, cycle_late_fee=4100, posted_balance=607100)
S('F1', 2, '2028-03-02', previous_balance=603000, purchases=0, payments=0, late_fee=4100, new_balance=607100, minimum_due=10171, closing_day=21244, due_day=21267, flags=1)
chk('F1', '2028-03-25', 3, cycle_late_fee=4100, posted_balance=611200); ytd('F1', 0, 3000, 7100)
rows = [(0, 3000, 603000, 9030, 1), (10000, 0, 593000, 5930, 0), (10000, 0, 583000, 5830, 0), (10000, 0, 573000, 5730, 0), (10000, 0, 563000, 5630, 0), (10000, 0, 553000, 5530, 0)]
def row(case, c, r, when=None): S(case, c, when, **dict(zip(('payments', 'late_fee', 'new_balance', 'minimum_due', 'flags'), r)))
for case in ('F2', 'F3'):
    for c, r in enumerate(rows, 1): row(case, c, r)
row('F2', 7, (0, 4100, 557100, 9671, 1)); row('F2', 8, (0, 4100, 561200, 9712, 1)); eq('F2 ytd S7', F['F2'].m.fees_year_to_date(0, 7), 7100)
chk('F2', '2028-07-25', 3, past_due=1, cycle_late_fee=4100)
row('F3', 7, (10000, 0, 543000, 5430, 0)); chk('F3', '2028-08-25', 3, past_due=1, cycle_late_fee=3000); row('F3', 8, (0, 3000, 546000, 8460, 1)); eq('F3 ytd S8', F['F3'].m.fees_year_to_date(0, 8), 6000)
for case, s0, led, s1, when in [
  ('F4', (30000, 2500), (1, 2500, 32500), (0, 2500, 32500, 2825, 1), None), ('F5', (1500, 1500), (1, 1500, 3000), (0, 1500, 3000, 2500, 1), None),
  ('F6', (30000, 2500), (1, 2500, 30001), (2499, 2500, 30001, 2800, 1), None), ('F7', (-10000, 0), (0, 0, -10000), (0, 0, -10000, 0, 0), None),
  ('F8', (30000, 2500), (0, 0, 0), (30000, 0, 0, 0, 0), None), ('F9', (30000, 2500), (1, 2500, 32500), (30000, 2500, 2500, 2500, 1), None),
  ('F9b', (30000, 2500), (1, 2500, 32500), (30000, 2500, 2500, 2500, 1), None), ('F7n', (0, 0), (0, 0, 0), (0, 0, 0, 0, 0), None)]:
    S(case, 0, new_balance=s0[0], minimum_due=s0[1]); chk(case, '2028-01-25', 3, past_due=led[0], cycle_late_fee=led[1], posted_balance=led[2]); row(case, 1, s1)
chk('F4', '2028-02-25', 3, cycle_late_fee=2825, posted_balance=35325); chk('F5', '2028-02-25', 3, cycle_late_fee=2500, posted_balance=5500)
for f in ('F9', 'F9b'): chk(f, '2028-01-25T01:00', 3, past_due=1, cycle_late_fee=2500, posted_balance=2500)
for f, due, charged, close in (('F10a', 20877, '2027-03-01', 20882), ('F10b', 21242, '2028-02-29', 21248)):
    S(f, 0, new_balance=600000, minimum_due=6000, due_day=due); S(f, 1, late_fee=3000, new_balance=603000, minimum_due=9030, flags=1, closing_day=close)
    chk(f, charged, 3, cycle_late_fee=3000, past_due=1); chk(f, ts(charged)-H, 3, cycle_late_fee=0, past_due=0)
for c, (cl, when, fee, nb, md) in enumerate([(21458, None, 0, 600000, 6000), (21489, '2028-10-25', 3000, 603000, 9030), (21519, '2028-11-25', 4100, 607100, 10171), (21550, '2028-12-25', 4100, 611200, 10212)]):
    S('F11', c, closing_day=cl, late_fee=fee, new_balance=nb, minimum_due=md)
    if when: chk('F11', when, 3, cycle_late_fee=fee); chk('F11', ts(when)-H, 3, cycle_late_fee=0)
ytd('F11', 0, 3000, 7100, 4100); chk('F11', '2029-01-25', 3, cycle_late_fee=4100)
chk('F12', '2028-01-24T23:00', 3, past_due=0, cycle_late_fee=0); chk('F12', '2028-02-02', 3, past_due=0, cycle_late_fee=0, posted_balance=603000)
eq('F12 S1 bytes as in F0', F['F12'].end()[6].pack(), F0.end()[6].pack())
S('F13', 1, '2028-02-02', payments=6000, late_fee=0, new_balance=594000, minimum_due=5940, flags=0)
chk('F14', '2028-01-25', 3, past_due=1, cycle_late_fee=0); S('F14', 1, flags=1, late_fee=0, new_balance=600000, minimum_due=6000); chk('F14', '2028-02-25', 3, past_due=1, cycle_late_fee=0, posted_balance=600000)
S('F15', 1, purchases=600000, purchase_count=1, late_fee=2500, new_balance=632500, minimum_due=8825); chk('F15', '2028-02-25', 3, cycle_late_fee=4100, posted_balance=636600)
chk('F16', '2028-01-25', 3, cycle_late_fee=3000); chk('F16', '2028-02-25', 3, cycle_late_fee=4100); chk('F16', '2028-01-25', 4, cycle_late_fee=0, past_due=0)
chk('F16', None, 8, payments=10000, late_fee=0, new_balance=590000, minimum_due=5900); chk('F16', '2028-02-25', 4, cycle_late_fee=3000, posted_balance=593000)
S('F17', 1, late_fee=3000, new_balance=603000, minimum_due=9030, flags=1, cut_day=21245, due_day=21267); S('F17', 2, late_fee=0, new_balance=603000, minimum_due=6030, flags=0, cut_day=21245, due_day=21267)
S('F18', 0, cut_day=21198, due_day=21238); S('F18', 1, '2028-02-26', cut_day=21240, due_day=21267, late_fee=0, flags=0); chk('F18', '2028-02-26', 3, past_due=0, cycle_late_fee=0, posted_balance=600000)
for c, (cl, fee) in enumerate([(21485, 0), (21516, 3000), (21546, 4100), (21577, 4100)]): S('F19', c, closing_day=cl, late_fee=fee); eq('F19 due 23', o.dom(F['F19'].end()[5+c].due_day), 23)
ytd('F19', 0, 3000, 7100, 4100); eq('F19 S2 due year', o.civil(F['F19'].end()[7].due_day).year, 2029)
S('F20', 1, late_fee=3000, new_balance=603000)
for c in range(2, 8): S('F20', c, late_fee=0, new_balance=603000, minimum_due=6030, flags=1)
S('F20', 8, late_fee=3000, new_balance=606000, minimum_due=9060, flags=1); chk('F20', '2028-08-25', 3, past_due=1, cycle_late_fee=3000)
for case, *w in [('F0', 1, 4100, 611200), ('F2', 1, 4100, 565300), ('F3', 1, 4100, 550100), ('F4', 1, 2825, 35325), ('F5', 1, 2500, 5500), ('F6', 1, 2800, 32801),
  ('F7', 0, 0, -10000), ('F8', 0, 0, 0), ('F9', 1, 2500, 5000), ('F10a', 1, 4100, 607100), ('F10b', 1, 4100, 607100), ('F11', 1, 4100, 615300), ('F12', 1, 4100, 607100),
  ('F13', 1, 3000, 597000), ('F14', 1, 0, 600000), ('F15', 1, 4100, 636600), ('F16', 1, 4100, 607100), ('F17', 0, 0, 603000), ('F18', 0, 0, 600000), ('F19', 0, 0, 611200), ('F20', 1, 0, 606000)]:
    chk(case, None, 3, past_due=w[0], cycle_late_fee=w[1], posted_balance=w[2])
chk('F16', None, 4, past_due=1, cycle_late_fee=3000, posted_balance=593000, cycle_purchases=0, cycle_payments=0, payments_window=0)

# ---- the spec lines, their numbers read from the text
design = held
which = dict(zip([f'SETTLE-0{n}' for n in range(77, 91)], 'F0 F0 F2 F3 F4 F4 F5 F6 F7 F8 F9 F10a F10b F12'.split()))
which.update(zip([f'STMT-0{n}' for n in range(65, 75)], 'F0 F0 F2 F3 F4 F5 F6 F8 F9 F11'.split())); which.update({'STMT-076': 'F12', 'STMT-077': 'F13'})
which.update(zip([f'STMT-{n:03}' for n in range(78, 101)], 'F0 F2 F3 F4 F5 F6 F7 F7n F8 F9 F9b F10a F10b F11 F12 F13 F14 F15 F16 F17 F18 F19 F20'.split()))
text = open(os.path.join(os.path.dirname(os.path.abspath(__file__)), 'scratch/v3specs.txt')).read(); seen = set()
num = lambda s: int(s.replace(',', '').replace('−', '-'))
for l in text.splitlines():
    ident = re.search(r'\*\*(\S+)\*\*', l)[1]
    if ident not in which: continue
    seen.add(ident); q = F[which[ident]]; body = l.split('the card year shall, ')[1]
    par = dict(re.findall(r'`(\w+) = ([\d,]+)`', l.split('when the stream')[0]))
    eq(ident+' parameters', [num(par[k]) for k in ('START_DAY', 'DAYS', 'LATE_FEE_FIRST', 'LATE_FEE_REPEAT')], [q.p.START_DAY, q.p.DAYS, q.p.LATE_FEE_FIRST, q.p.LATE_FEE_REPEAT])
    t = re.match(r'after the TICK at (?:`(END_NS)`|(\S+?)Z)', body); st = q.end() if t[1] else q.at(t[2]); slot = None
    for a, f, v in re.findall(r'slot (\d+)|`(\w+)` (−?[\d,]*\d)', body.split('(case')[0]):
        if a: slot = int(a)
        else: eq(f'{ident} slot {slot} {f}', getattr(st[slot], f), num(v))
eq('spec lines read', sorted(set(which)-seen), [])
for b, f, w in zip((-1, 0, 1, 100, 5000, 32500, 249999, 250000, 250100, 603000, 9999999900), (2500, 3000, 3000, 2500, 2500, 2500, 1, 1, 0, 3000, 4100), (0, 0, 1, 100, 2550, 2825, 2500, 2501, 2501, 9030, 99999999)):
    eq('STMT-060', o.minimum_payment(b, f), w)
print(f'{held} statements hold ({design} of the design text), {len(wrong)} disagree'); print('\n'.join(wrong[:60]))
