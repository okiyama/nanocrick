#!/usr/bin/env python3
"""rand3.py SEED OUT_DIR [--fees none|both|first|repeat] [--identity] [--rules 2|3] [--clean]

A random rules version 3 stream and its manifest: OUT_DIR/ingress.bin and OUT_DIR/ingress.manifest. It needs no
other file and is a function of its arguments. It does not import the model: record layout, id plan and CRC are
written here a second time, so an error in the model's tables does not pass into the streams.

Every account follows a payer habit over its statements (meets, misses, pays part, one cent short, pays late, pays
and then misses once in a chosen number of cycles). The amounts paid are aimed at the minimum payment, which the
generator follows by a rough book of its own; it is allowed to be wrong, and then a payment is short or over.
--fees     which of the two fee lines the manifest has; drawn from the seed when left out
--identity ends the manifest with the line `identity = ...`
--rules 2  the same records under a version 2 manifest without fee lines
--clean    no hostile records, no missing TICKs
"""
import argparse
import datetime
import hashlib
import os
import random
import zlib

DAY_NS, HOUR = 86_400_000_000_000, 3_600_000_000_000
EPOCH = 719_163

MANIFEST = """format = 1
kind = edited
generator_version = 1
rules_version = {rules}
seed = {seed:016x}
accounts = {A}
start_date = {start}
end_date = {end}
settlement_period_s = 3600
approvals_per_account = {N}
issuers = {I}
merchants = 500
limit_bands = 40:50000:150000,40:160000:800000,20:810000:2500000
limit_step = 10000
cycle_day_min = 1
cycle_day_max = 28
activity_classes = 1:300,1:600,1:1200
candidates_per_day = 24
hour_weights = 1,1,1,1,1,2,4,8,10,10,10,12,16,14,10,10,12,16,18,16,12,8,5,3
burst_permille = 10
burst_size_min = 2
burst_size_max = 20
burst_gap_max_s = 90
categories = 5411:30:500:20000,5812:22:800:12000,5541:12:1500:9000,5999:12:500:25000,4111:10:200:1000,4899:8:500:6000,5732:4:2000:150000,4511:2:8000:120000
submission_step_s = 900
clearing_lag_weights = 55,30,10,3,2
prompt_permille = 20
prompt_max_s = 600
payer_classes = full:1,minimum:1,part:1,short:1,late:1,stop:1,over:1
payment_lead_weights = 30,15,10,8,6,5,4,4,3,3,2,2,2,1,1,1,1,1,1,1,1,1
payment_late_max_days = 10
payment_stop_max = 2
payment_over_max = 50000
payment_split_permille = 300
payment_edge_permille = 400
{fees}statements_per_account = {C}
slot_count = {slots}
records_total = {total}
records_account_open = {n1}
records_auth_decide = {n2}
records_auth_record = {n3}
records_clearing = {n4}
records_payment = {n5}
records_tick = {ntick}
records_checkpoint = {ncp}
records_end_of_stream = {nend}
records_other = {nother}
requests = {n2}
requests_expected_approved = 0
requests_expected_declined = {n2}
clearings = {n4}
clearings_beyond_range = 0
payments = {n5}
payments_beyond_range = 0
ingress_bytes = {size}
ingress_sha256 = {sha}
base_ingress_sha256 = {base}
base_kind = well-formed
edit = {label}
"""


def write_run(out, *, A, start_day, days, N, I, records, seed=0, fees=(None, None), rules=3, identity=False,
              label='model-b'):
    date = lambda d: datetime.date.fromordinal(EPOCH + d)
    blob = b''.join(records)
    C = len({(date(start_day + k).year, date(start_day + k).month) for k in range(days)})
    count = dict.fromkeys((1, 2, 3, 4, 5, 'tick', 'cp', 'end', 'other'), 0)
    for r in records:
        k = {0xFC: 'tick', 0xFF: 'cp', 0xFE: 'end'}.get(r[22])
        if r[22] == 1:
            k = int.from_bytes(r[20:22], 'little')
        count[k if k in count else 'other'] += 1
    lines = ''.join(f'{name} = {value}\n' for name, value in zip(('late_fee_first', 'late_fee_repeat'), fees)
                    if value is not None)
    text = MANIFEST.format(
        rules=rules, seed=seed % 2**64, A=A, start=date(start_day), end=date(start_day + days - 1), N=N, I=I,
        fees=lines, C=C, slots=1 + A * (2 + C + N), total=len(records), n1=count[1], n2=count[2], n3=count[3],
        n4=count[4], n5=count[5], ntick=count['tick'], ncp=count['cp'], nend=count['end'], nother=count['other'],
        size=len(blob), sha=hashlib.sha256(blob).hexdigest(), base=hashlib.sha256(b'no base').hexdigest(),
        label=label)
    if identity:
        text += f'identity = {hashlib.sha256(text.encode()).hexdigest()}\n'
    os.makedirs(out, exist_ok=True)
    with open(os.path.join(out, 'ingress.bin'), 'wb') as f:
        f.write(blob)
    with open(os.path.join(out, 'ingress.manifest'), 'w') as f:
        f.write(text)


def seal(r):
    r[44] |= 1
    r[40:44] = zlib.crc32(bytes(4) + bytes(r[44:]), zlib.crc32(bytes(r[:40]))).to_bytes(4, 'little')
    return r


def make(status, seq, ts, slot=0, kind=0, value=0, tail=b''):
    head = (seq.to_bytes(8, 'little') + (ts % 2**64).to_bytes(8, 'little') + slot.to_bytes(4, 'little')
            + kind.to_bytes(2, 'little') + bytes([status, 0xA0 if status == 1 else 0])
            + (value % 2**64).to_bytes(8, 'little') + bytes(8))
    return seal(bytearray(head + bytes(24) + tail + bytes(64 - len(tail))))


def u(width, *values):
    return b''.join(v.to_bytes(width, 'little') for v in values)


def civil(d):
    return datetime.date.fromordinal(EPOCH + d)


def due_of(cut, cycle_day):
    e = cycle_day + 23 if cycle_day <= 5 else cycle_day - 5
    d = cut + 21
    while civil(d).day != e:
        d += 1
    return d


def generate(seed, clean=False):
    rng = random.Random(f'rand3 {seed}')
    A, I = rng.choice([1, 2, 3, 6, 10]), rng.choice([1, 2, 4])
    start = datetime.date(2027, 1, 1).toordinal() - EPOCH + rng.randrange(0, 1100)
    days = rng.choice([62, 95, 190, 260, 300, 300, 400, 430])
    N = rng.choice([24, 40, 60])
    C = len({(civil(start + k).year, civil(start + k).month) for k in range(days)})
    approval0 = 1 + 2 * A + A * C
    T0, T1 = start * DAY_NS, (start + days) * DAY_NS
    k = rng.random()
    pair = ((3_000, 4_100) if k < .30 else
            (rng.choice([0, 1, 2_499, 2_500, 2_501, 3_000, 65_535]), 0) if k < .42 else
            (0, rng.choice([1, 4_100, 65_535])) if k < .52 else
            (0, 0) if k < .56 else
            (rng.choice([1, 7, 100, 2_499, 2_500, 2_501]), rng.choice([1, 7, 100, 2_499, 2_500, 2_501, 9_000]))
            if k < .72 else
            (rng.randrange(65_536), rng.randrange(65_536)) if k < .9 else (65_535, 65_535))

    # the settlement times. A gap takes away all TICKs between two of them.
    steps = [T0 + h * HOUR for d in range(days) for h in [d * 24] + sorted(rng.sample(range(d * 24 + 1, d * 24 + 24), 2))]
    steps.append(T1)
    cycle_days = [rng.choice([1, 5, 6, 28, rng.randrange(1, 29), rng.randrange(1, 29)]) for _ in range(A)]
    if not clean and rng.random() < .3:
        # one statement cut so late that its due day falls after the next close, and one step over both days
        closing = [d for d in range(start, start + days - 62) if civil(d).day == cycle_days[0]]
        if closing:
            d1 = rng.choice(closing)
            d2 = next(d for d in range(d1 + 1, d1 + 40) if civil(d).day == cycle_days[0])
            late, wide = rng.choice([8, 12, 14, 20]), rng.choice([26, 28, 29])
            steps = [t for t in steps if not d1 * DAY_NS < t < (d1 + late) * DAY_NS
                     and not d2 * DAY_NS < t < (d2 + wide) * DAY_NS]
    if not clean:
        for _ in range(rng.choice([0, 0, 1, 2, 4])):
            a = rng.randrange(1, len(steps) - 1)
            span = rng.choice([1, 3, 9, 25, 45, 75, 140]) * DAY_NS // rng.choice([1, 1, 3])
            steps = [t for t in steps if not steps[a] < t < min(steps[a] + span, T1)]
    cut_after = lambda d: next(t for t in steps if t >= (d + 1) * DAY_NS)          # the step that closes day d

    events = []                                       # (time, order of making, record); TICK and CHECKPOINT at 0 and 1
    order = [2]

    def put(t, r):
        order[0] += 1
        events.append((t, order[0], r))
    seq = [1]

    def stamp(t):
        return min(max(t, T0 - DAY_NS), T1 - 1)

    for a in range(A):
        cd = cycle_days[a]
        limit = rng.choice([100_000, 1_000_000, 5_000_000, 90_000_000])
        opened = T0 - rng.randrange(1, DAY_NS) if rng.random() < .93 else T0 + rng.randrange(1, days // 3 * DAY_NS)
        put(opened, make(1, a, opened, 1 + a, 1, limit, bytes([cd])))
        number = 0
        # purchases: few, of a chosen size, more in the first days
        size = rng.choice([900, 1_500, 2_600, 30_000, 30_000, 400_000, 900_000, 20_000_000])
        spent = []
        for n in range(rng.choice([1, 2, 4, 9, 20])):
            t = (T0 + rng.randrange(0, 4 * DAY_NS) if n < 2 else T0 + rng.randrange(0, days * DAY_NS))
            spent.append(t)
        spent.sort()
        book = []                                     # (time, cents) of what should be posted or credited
        for n, t in enumerate(spent):
            x = max(1, rng.choice([size, rng.randrange(1, 2 * size), size // 7 + 1]))
            if t < opened:
                t = min(opened + 1, T1 - 1)
            h = approval0 + a * N + n
            tail = u(4, 1 + a, h, rng.randrange(2**32)) + u(2, rng.randrange(2**16), 1 + a % I)
            legs = [make(1, seq[0], t, 1 + a, 2, x, tail), make(1, seq[0], t, h, 3, x, tail)]
            if rng.random() < .1:
                legs.reverse()
            for r in legs:
                put(t, r)
            seq[0] += 1
            k = min(t + rng.randrange(HOUR, 60 * HOUR), T1 - 1)
            y = x if rng.random() < .9 else max(1, x + rng.randrange(-x, x))
            put(k, make(1, n, k, h, 4, y, tail))
            book.append((k, y))
        # the statements, by a rough book, and what the payer does about each
        habit = rng.choice(['meets', 'misses', 'mixed', 'mixed', 'mixed', 'late', 'short', 'part'] + ['once'] * (8 if C >= 9 else 2))
        period = rng.choice([5, 6, 6, 7, 7, 7, 8] if C >= 9 else [2, 3, 5])   # 'once': misses one in this many
        phase = rng.randrange(1, max(2, min(period, C - period - 1)))
        fee_cycles, pending, closes = [], 0, 0
        for d in range(start, start + days):
            if civil(d).day != cd or cut_after(d) < opened:
                continue
            cut_t = cut_after(d)
            cut = cut_t // DAY_NS
            due = due_of(cut, cd)
            balance = sum(x for t, x in book if t <= cut_t)
            least = 0 if balance <= 0 else min(balance, 99_999_999, max(2_500, balance // 100 + pending))
            v = closes + 1                            # the cycle in which this statement is tested
            closes, pending = v, 0
            what = habit
            if habit == 'mixed':
                what = rng.choice(['meets', 'misses', 'late', 'short', 'part', 'split', 'full', 'over'])
            elif habit == 'once':
                what = 'misses' if closes % period == phase else 'meets'
            before = lambda: rng.choice([(due + 1) * DAY_NS - 1, (due + 1) * DAY_NS - 1_000_000_000,
                                         rng.randrange(cut_t, max(cut_t + 1, (due + 1) * DAY_NS))])
            after = lambda: (due + 1) * DAY_NS + rng.choice([0, 1, 1_000_000_000, rng.randrange(0, 9 * DAY_NS)])
            plan = {'meets': [(before, least)], 'misses': [], 'late': [(after, least)],
                    'short': [(before, least - 1)], 'part': [(before, max(1, least // 3)), (after, least)],
                    'split': [(before, least - least // 2), (before, least // 2)], 'full': [(before, balance)],
                    'over': [(before, balance + rng.randrange(1, 50_000))]}[what]
            credited = 0
            for when, x in sorted(((when(), x) for when, x in plan)):
                x = min(x, 99_999_999)
                if x < 1 or when >= T1:
                    continue
                put(when, make(1, 7, stamp(when), 1 + A + a, 5, x, u(4, 1 + a) + u(2, number)))
                number += 1
                book.append((when, -x))
                if when < (due + 1) * DAY_NS:
                    credited += x
            if credited < least and due < start + days:
                fee = min(pair[any(w >= v - 6 for w in fee_cycles)], least)
                if fee:
                    fee_cycles.append(v)
                    pending = fee
                    book.append(((due + 1) * DAY_NS, fee))
        # one request at the edge of what is open to buy, where a fee decides between approval and decline
        t = rng.randrange(max(spent[-1] + 3 * DAY_NS, opened + DAY_NS, T0 + days * DAY_NS // 3), T1 + 4 * DAY_NS)
        if t < T1:
            settled = max(x for x in steps if x <= t)
            n = len(spent)
            x = limit - sum(x for when, x in book if when < settled) + rng.choice([-1, 0, 1, 1, *(max(1, f // 2) for f in pair)])
            if 1 <= x <= 99_999_999:
                h = approval0 + a * N + n
                tail = u(4, 1 + a, h, 7) + u(2, 5411, 1 + a % I)
                put(t, make(1, seq[0], t, 1 + a, 2, x, tail))
                put(t, make(1, seq[0], t, h, 3, x, tail))
                seq[0] += 1
    for k, t in enumerate(steps):
        events.append((t, 0, make(0xFC, k, t)))
        if t % DAY_NS == 0 or rng.random() < .02:
            events.append((t, 1, None))
    events.sort(key=lambda e: e[:2])
    epoch, records = 0, []
    for t, _, r in events:
        if r is None:
            epoch += 1
            r = make(0xFF, epoch, t)
        records.append(r)
    body, last = records[:-1], records[-1:]           # the CHECKPOINT at the end of the range stays last
    assert last[0][22] == 0xFF
    if not clean and rng.random() < .5:
        for _ in range(rng.choice([3, 20, 60])):
            i = rng.randrange(len(body))
            r = bytearray(rng.choice(body[max(0, i - 40):i + 1]))
            k = rng.randrange(8)
            if k == 0:                                # a flipped bit under the old CRC
                b = rng.randrange(1024)
                r[b // 8] ^= 1 << b % 8
            elif k == 1 and r[22] == 1:               # a payment, or what claims to be one, with other values
                a = rng.randrange(A)
                r = make(1, 3, int.from_bytes(r[8:16], 'little'), 1 + A + a, 5,
                         rng.choice([0, 1, 2_500, 99_999_999, 100_000_000]),
                         u(4, 1 + a if rng.random() < .8 else 1 + A + a)
                         + u(2, rng.choice([0, 1, 5, 200]) if rng.random() < .97 else rng.choice([65_534, 65_535])))
            elif k == 2 and r[22] == 1:
                r[20] = rng.randrange(8)
                seal(r)
            elif k == 3:                              # a TICK that goes back
                r = make(0xFC, 1, T0 + rng.randrange(days) * HOUR)
            body.insert(i + 1, r)                     # else: the record again
        # A repeated END cannot occur (there is none yet); a flipped bit could make one, which ends the stream early
        body = [r for r in body if r[22] != 0xFE]
    records = [bytes(r) for r in body + last + [make(0xFE, 0, 0)]]
    return dict(A=A, start_day=start, days=days, N=N, I=I, records=records, seed=seed), pair, rng


def main():
    p = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    p.add_argument('seed', type=int)
    p.add_argument('out')
    p.add_argument('--fees', choices=('none', 'both', 'first', 'repeat'))
    p.add_argument('--identity', action='store_true')
    p.add_argument('--rules', type=int, choices=(2, 3), default=3)
    p.add_argument('--clean', action='store_true')
    o = p.parse_args()
    params, pair, rng = generate(o.seed, o.clean)
    lines = o.fees or rng.choices(('both', 'none', 'first', 'repeat'), (85, 9, 3, 3))[0]
    if o.rules == 2:
        lines = 'none'
    fees = (pair[0] if lines in ('both', 'first') else None, pair[1] if lines in ('both', 'repeat') else None)
    write_run(o.out, fees=fees, rules=o.rules, identity=o.identity, label=f'rand3-{o.seed}', **params)


if __name__ == '__main__':
    main()
