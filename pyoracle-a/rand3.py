#!/usr/bin/env python3
"""Random streams of rules version 3.

    rand3.py SEED OUT_DIR [--stats]

Writes OUT_DIR/ingress.bin and OUT_DIR/ingress.manifest (present format, kind `edited`, no `identity` line, the fee amounts
as `late_fee_first` and `late_fee_repeat`, FORKS-v3 G1). The same seed gives the same bytes. Synthetic data only.
The generator runs the model beside the stream, only to aim payments at the minimum that a statement shows; the stream
states nothing of the model's results. Imports oracle.py from its own directory; needs nothing else.
"""
import datetime, hashlib, heapq, os, random, struct, sys
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import oracle as o

SEC = 10**9; H = 3600*SEC; D = 24*H
FEES = [None, (3000, 4100), (0, 4100), (3000, 0), (0, 0), (800, 800), (65535, 65535), (65535, 1), (1, 65535), (2500, 2499), (1, 0), (4100, 3000)]
TEMPLATE = """format = 1
kind = edited
generator_version = 1
rules_version = 3
seed = {seed:016x}
accounts = {A}
start_date = {start}
end_date = {end}
settlement_period_s = {period}
approvals_per_account = {N}
issuers = {I}
merchants = 500
limit_bands = 40:50000:150000,40:160000:800000,20:810000:2500000
limit_step = 10000
cycle_day_min = 1
cycle_day_max = 28
activity_classes = 1:0
candidates_per_day = 24
hour_weights = 1,1,1,1,1,2,4,8,10,10,10,12,16,14,10,10,12,16,18,16,12,8,5,3
burst_permille = 0
burst_size_min = 2
burst_size_max = 20
burst_gap_max_s = 90
categories = 5411:30:500:20000,5812:22:800:12000,5541:12:1500:9000,5999:12:500:25000,4111:10:200:1000,4899:8:500:6000,5732:4:2000:150000,4511:2:8000:120000
submission_step_s = 900
clearing_lag_weights = 55,30,10,3,2
prompt_permille = 20
prompt_max_s = 600
payer_classes = full:35,minimum:20,part:15,short:5,late:12,stop:8,over:5
payment_lead_weights = 30,15,10,8,6,5,4,4,3,3,2,2,2,1,1,1,1,1,1,1,1,1
payment_late_max_days = 10
payment_stop_max = 6
payment_over_max = 20000
payment_split_permille = 100
payment_edge_permille = 100
{fees}statements_per_account = {C}
slot_count = {slots}
{counts}requests = 0
requests_expected_approved = 0
requests_expected_declined = 0
clearings = 0
clearings_beyond_range = 0
payments = 0
payments_beyond_range = 0
ingress_bytes = {size}
ingress_sha256 = {sha}
base_ingress_sha256 = {sha}
base_kind = well-formed
edit = fuzz
"""

def record(status, seq, t, dom=0, cat=0, x=0, payload=b''):
    r = o.ENVELOPE.pack(seq, t, dom, cat, status, 0xA0 if status == 1 else 0, x, 0, 0, 1, 0, 0) + bytes(16) + payload.ljust(64, b'\0')
    return r[:40] + o.record_crc(r).to_bytes(4, 'little') + r[44:]

def generate(seed):
    g = random.Random(seed)
    A = g.randint(1, 6); days = g.choice([g.randint(60, 200), g.randint(214, 400), g.randint(300, 460)]); N = g.choice([12, 40, 70]); I = g.randint(1, 4)
    start = o.EPOCH + g.choice([g.randint(20000, 23000), 21184, 21458, 21200 + g.randint(0, 40)])
    period = g.choice([1, 6, 24, 24]); fees = g.choice(FEES) if g.random() < .9 else (g.randint(0, 65535), g.randint(0, 65535))
    p = o.Params(A, start-o.EPOCH, days, N, I, 3, 1, *(fees or (None, None))); m = o.Model(p); out = []; kinds = {}
    queue = []; seq = 0; tie = 0
    def emit(status, t, **f):
        nonlocal seq
        seq += 1
        if status == 1: name = {1: 'account_open', 2: 'auth_decide', 3: 'auth_record', 4: 'clearing', 5: 'payment'}[f['cat']]
        else: name = {0xFC: 'tick', 0xFF: 'checkpoint', 0xFE: 'end_of_stream'}[status]
        kinds[name] = kinds.get(name, 0) + 1
        r = record(status, f.pop('seq', seq), t, **f); out.append(r); m.push(r)
    def plan(arrive, stamp, **f):
        nonlocal tie
        if p.OPEN_NS <= stamp < p.END_NS: tie += 1; heapq.heappush(queue, (max(arrive, p.OPEN_NS), tie, stamp, f))
    number = [0]*A
    def pay(a, stamp, x, arrive=None):
        if x < 1: return
        n = number[a]
        if g.random() < .03: n += g.randint(1, 3)
        number[a] = n+1
        f = dict(dom=p.ledger(a), cat=5, x=min(x, o.MAX_AMOUNT), payload=struct.pack('<IH', 1+a, n))
        plan(stamp if arrive is None else arrive, stamp, **f)
        if g.random() < .04: plan(stamp+g.choice([0, 1, H, 30*H]), stamp, **f)                      # delivered twice
    request = [0]*A
    def buy(a, stamp, x):
        n = request[a]
        if n >= N: return
        request[a] += 1; slot = p.approval(a, n); iss = p.issuer_of(a) if g.random() > .03 else 1 + a % I + 1
        f = dict(x=x, payload=struct.pack('<IIIHH', 1+a, slot, g.randint(1, 500), 5411, iss))
        if g.random() > .02: plan(stamp, stamp, dom=1+a, cat=2, **f)
        if g.random() > .02: plan(stamp, stamp, dom=slot, cat=3, **f)
        if g.random() > .1:
            k = x if g.random() > .15 else max(1, x+g.randint(-x//2, x//5+1))
            t = stamp + g.choice([H, 6*H, D, 2*D, 9*D]); plan(t, t, dom=slot, cat=4, **{**f, 'x': k})
    # accounts: size of the purchases, share of months with purchases, and the next statement to miss
    size = [g.choice([(1, 900), (500, 2600), (2000, 40000), (100000, 260000), (200000, 900000)]) for _ in range(A)]
    busy = [g.choice([.0, .15, .5]) for _ in range(A)]
    nextmiss = [g.choice([0, 0, 1, 2]) for _ in range(A)]; always = [g.random() < .15 for _ in range(A)]
    for a in range(A):
        t = p.START_NS - H if g.random() < .85 else p.START_NS + g.randint(0, days//3)*D + 5*H
        plan(t, t, dom=1+a, cat=1, x=g.choice([50000, 1000000, 5000000, 99999999]), payload=bytes([g.choice([1, 2, 5, 6, 27, 28, g.randint(1, 28)])]))
        for _ in range(g.randint(1, 3)): buy(a, t + g.randint(1, 60)*H, g.randint(*size[a]))
    seen = [0]*A
    def on_statement(a, c, now):
        """A statement was cut: choose what the holder does about it."""
        z = m.statements[p.statement(a, c)]; due = (z.due_day+1)*D; least = z.minimum_due
        if g.random() < busy[a]: buy(a, now + g.randint(1, 20*24)*H, g.randint(*size[a]))
        early = lambda: g.randint(now, max(now, due-SEC))
        if least == 0:
            if g.random() < .1: pay(a, early(), g.randint(1, 5000))
            if g.random() < .5: buy(a, now + g.randint(1, 20*24)*H, g.randint(*size[a]))
            return
        if c >= nextmiss[a] or always[a]:
            nextmiss[a] = c + g.choice([1, 1, 2, 3, 5, 6, 6, 7, 7, 8, 9])
            how = g.choice(['none', 'none', 'short', 'one cent', 'late', 'late', 'edge', 'after the tick', 'late in full'])
            if how == 'short': pay(a, early(), g.randint(1, max(1, least-1)))
            elif how == 'one cent': pay(a, early(), least-1)
            elif how == 'late': pay(a, due + g.randint(0, 9*24*3600)*SEC, least + g.choice([0, 0, 500]))
            elif how == 'edge': pay(a, due + g.choice([0, 1, SEC]), least)
            elif how == 'after the tick': pay(a, due-g.randint(1, 3600)*SEC, least, arrive=due+g.choice([1, H//2, H+1]))
            elif how == 'late in full': pay(a, due + g.randint(1, 5*24)*H, z.new_balance)
        else:
            how = g.choice(['exact', 'exact', 'more', 'split', 'last second', 'full', 'over', 'stamped late'])
            if how == 'exact': pay(a, early(), least)
            elif how == 'more': pay(a, early(), least + g.randint(1, 20000))
            elif how == 'split': k = g.randint(1, max(1, least-1)); t = early(); pay(a, t, k); pay(a, t+1, least-k)
            elif how == 'last second': pay(a, due-SEC, least)
            elif how == 'full': pay(a, early(), z.new_balance)
            elif how == 'over': pay(a, early(), z.new_balance + g.randint(1, 20000))
            elif how == 'stamped late': pay(a, due+H, least, arrive=due-1)                         # the stamp decides nothing
    # the clock: TICKs with gaps, now and then across a due day, a close, or both
    epoch = 0; t = p.START_NS; skip_to = 0; gaps = g.choice([0, 0, .004, .02])
    while t <= p.END_NS:
        while queue and queue[0][0] < t:
            arrive, _, stamp, f = heapq.heappop(queue); emit(1, stamp, **f)
        if t >= skip_to or t == p.END_NS:
            emit(0xFC, t)
            if g.random() < .01: emit(0xFC, t - g.choice([0, H]))                                  # an ignored TICK
            if g.random() < .01 and queue: arrive, _, stamp, f = heapq.heappop(queue); emit(1, stamp, **f)
            if t % D == 0:
                epoch += g.choice([1, 1, 1, 2]); emit(0xFF, t, seq=epoch)
            for a in range(A):
                l = m.ledgers[a]
                if l.cycles_closed > seen[a]: seen[a] = l.cycles_closed; on_statement(a, l.cycles_closed-1, t)
            if t % D == 0 and g.random() < gaps: skip_to = t + g.choice([2, 5, 12, 26, 40, 70])*D
        t += period*H
    if g.random() < .5: emit(0xFE, p.END_NS)
    data = b''.join(out); iso = lambda n: datetime.date.fromordinal(n).isoformat()
    names = ['account_open', 'auth_decide', 'auth_record', 'clearing', 'payment', 'tick', 'checkpoint', 'end_of_stream', 'other']
    text = TEMPLATE.format(seed=seed, A=A, start=iso(start), end=iso(start+days-1), period=period*3600, N=N, I=I, C=p.C, slots=p.slot_count, size=len(data),
        sha=hashlib.sha256(data).hexdigest(), counts=f'records_total = {len(out)}\n' + ''.join(f'records_{k} = {kinds.get(k, 0)}\n' for k in names),
        fees='' if fees is None else f'late_fee_first = {fees[0]}\nlate_fee_repeat = {fees[1]}\n')
    return data, text, m

def stats(m):
    """What the stream made happen, as my model reads it: failed tests that stand on statements, by kind."""
    p = m.p; k = dict.fromkeys(['statements', 'met', 'missed', 'first', 'repeat', 'first again', 'capped', 'fee 0'], 0)
    for a in range(p.A):
        zs = [m.statements[p.statement(a, c)] for c in range(m.ledgers[a].cycles_closed)]; k['statements'] += len(zs)
        for c in range(1, len(zs)):
            z = zs[c]
            if not z.flags: k['met'] += zs[c-1].minimum_due > 0; continue
            k['missed'] += 1; near = any(y.late_fee for y in zs[max(0, c-6):c]); far = any(y.late_fee for y in zs[:c])
            k['repeat' if near else 'first again' if far else 'first'] += 1
            amount = p.LATE_FEE_REPEAT if near else p.LATE_FEE_FIRST; k['fee 0'] += amount == 0; k['capped'] += z.late_fee < amount
    return k

if __name__ == '__main__':
    if len(sys.argv) < 3: raise SystemExit(__doc__)
    data, text, m = generate(int(sys.argv[1], 0)); os.makedirs(sys.argv[2], exist_ok=True)
    with open(os.path.join(sys.argv[2], 'ingress.bin'), 'wb') as f: f.write(data)
    with open(os.path.join(sys.argv[2], 'ingress.manifest'), 'w') as f: f.write(text)
    if '--stats' in sys.argv: print(stats(m))
