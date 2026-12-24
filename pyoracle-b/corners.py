#!/usr/bin/env python3
"""corners.py BASE_V2_RUN_DIR OUT_RUN_DIR CASE: hand-made streams at the arithmetic edges of the rules."""
import datetime, hashlib, os, sys
import oracle as o

base, out, case = sys.argv[1:]
MAX, E = 99_999_999, 719_163
A, N, I = 2, 200, 4
first, last = datetime.date(2028, 1, 1), datetime.date(2028, 4, 30)
if case in ('numbers', 'high'): A, N, last = 1, 65_535, datetime.date(2028, 1, 2)
if case == 'long': A, N, first, last = 2, 3, datetime.date(2089, 12, 31), datetime.date(2099, 12, 31)
if case == 'long': first = last - datetime.timedelta(3659)
start, days = first.toordinal() - E, (last - first).days + 1
C = len({(first + datetime.timedelta(k)).timetuple()[:2] for k in range(days)})
slots = 1 + A * (2 + C + N)
recs = []
T = lambda day, h=0: (start + day) * o.DAY_NS + h * 3600 * 10**9     # day 0 = first day of the range


def put(status, seq, ts, slot=0, kind=0, value=0, payload=()):
    r = bytearray(128)
    for f, v in (('sequence_id', seq), ('timestamp_ns', ts), ('domain_id', slot), ('category_code', kind),
                 ('status_flag', status), ('layout_id', 0xA0 if status == 1 else 0), ('primary_value', value)):
        o.wr(r, 0, o.RECORD[f], v)
    for spec, v in payload: o.wr(r, 0, spec, v)
    r[44] = 1
    o.wr(r, 0, o.RECORD['record_crc32'], o.record_crc(r))
    recs.append(bytes(r))


epoch = 0
def tick(day, h=0, barrier=True, e=None):
    global epoch
    put(0xFC, 0, T(day, h))
    if barrier:
        epoch = e or epoch + 1
        put(0xFF, epoch, T(day, h))
def opening(a, limit, cd, ts=None): put(1, 0, ts or T(-1, 5), 1 + a, 1, limit, ((o.P_OPEN['cycle_day'], cd),))
def leg(kind, a, n, x, ts):
    h = 1 + 2 * A + A * C + a * N + n
    put(1, 0, ts, 1 + a if kind == 2 else h, kind, x, ((o.P_LEG['account_slot'], 1 + a), (o.P_LEG['approval_slot'], h),
        (o.P_LEG['issuer'], 1 + a % I)))
def pay(a, m, x, ts, slot=None, account=None):
    put(1, 0, ts, 1 + A + a if slot is None else slot, 5, x,
        ((o.P_PAY['account_slot'], 1 + a if account is None else account), (o.P_PAY['payment_number'], m)))

if case == 'sums':
    # account 0: balance above 9,999,999,900 from unapproved clearings, minimum capped; account 1: payments of
    # exactly 2^32 before the due day, whose low 32 bits are 0 and below the minimum
    opening(0, MAX, 1); opening(1, MAX, 1); tick(0)
    for n in range(120): leg(4, 0, n, MAX, T(0, 3))
    leg(2, 1, 0, MAX, T(0, 3)); leg(3, 1, 0, MAX, T(0, 3)); leg(4, 1, 0, MAX, T(0, 4)); tick(0, 12); tick(1)
    left, m = 2**32, 0
    while left: x = min(left, MAX); pay(1, m, x, T(5)); left -= x; m += 1
    tick(5, 12)
    pay(0, 0, MAX - 1, T(6)); tick(23); tick(24); tick(25)        # one cent short of the capped minimum
    for n in range(1, 18): leg(2, 1, n, MAX, T(25, 1)); leg(3, 1, n, MAX, T(25, 1))    # 16 approvals of MAX in one window
    tick(25, 6)
    for k in range(43): pay(0, 1 + k, MAX, T(25, 7))
    put(0xFF, epoch + 1, T(25, 8)); epoch += 1                    # a barrier in an open window with a u48 above 2^32
    tick(31); tick(32); tick(33); pay(0, 60, MAX, T(33, 2)); tick(55); tick(56); tick(61)
elif case == 'address':
    # account_slot + A = domain_id only modulo 2^32, and slot ids that wrap
    opening(0, 50_000, 3); tick(0)
    for slot in (1, 2, 3, 4, 5):
        for wrap in (0, 2**32):
            acc = slot - A + wrap
            if 0 <= acc < 2**32: pay(0, 0, 100, T(0, 1), slot, acc)
    for s in (0, 1, A, A + 1, 2 * A, 2 * A + 1, 2 * A + A * C, 2 * A + A * C + 1, slots - 1, slots, 2**32 - 1):
        for kind in range(0, 7):
            put(1, 0, T(0, 2), s, kind, 100, ((o.P_LEG['account_slot'], 1), (o.P_LEG['approval_slot'], s), (o.P_LEG['issuer'], 1)))
            put(1, 0, T(0, 2), s, kind, 100, ((o.P_LEG['account_slot'], s), (o.P_LEG['approval_slot'], 2 * A + A * C + 1), (o.P_LEG['issuer'], 1)))
    tick(0, 6); tick(1); tick(4, e=2**63); tick(5, e=2**64 - 2)
    put(0xFF, 2**64 - 2, T(5)); put(0xFF, 1, T(5))
elif case == 'numbers':
    # request numbers up to 65,534: window_base + 16 passes 2^16, entries beyond N
    opening(0, MAX, 1); tick(0)
    leg(2, 0, 65_500, 10, T(0, 1)); tick(0, 2)                     # passes over 65,500 numbers in one window
    for n in range(65_499, 65_535): leg(2, 0, n, 100, T(0, 3)); leg(3, 0, n, 100 + (n == 65_510), T(0, 3))
    tick(0, 4)
    leg(2, 0, 65_534, 100, T(0, 5)); leg(4, 0, 65_534, 100, T(0, 5)); leg(3, 0, 65_534, 7, T(0, 5))
    pay(0, 65_534, 5, T(0, 5)); pay(0, 65_535, 5, T(0, 5)); pay(0, 65_534, 5, T(0, 5)); tick(1)
elif case == 'tail':
    # window_base close to N: entries of the log beyond the account's block belong to the next account
    opening(0, 500_000, 28); opening(1, 500_000, 28); tick(0)
    leg(2, 0, 194, 10, T(0, 1)); tick(0, 2)
    for n in (195, 197, 199): leg(2, 0, n, 100, T(0, 3)); leg(3, 0, n, 100, T(0, 3)); leg(3, 1, n - 195, 100, T(0, 3))
    leg(3, 0, 196, 9, T(0, 3)); tick(0, 4); tick(1)
elif case == 'jump':
    # one step from the first day to the end: four closes, one step, then nothing left to close
    put(0xFF, 1, T(0)); epoch = 1                                  # a barrier before any TICK: no run tag yet
    put(0xFC, 0, T(-1)); put(0xFF, 2, T(0)); epoch = 2             # an ignored TICK writes the run tag
    leg(4, 1, 0, 70_000, T(0, 3)); pay(1, 0, 500, T(0, 3)); tick(0, 1)          # not open: negative open-to-buy
    opening(1, 60_000, 31 - 3, T(3)); leg(2, 1, 1, 10_000, T(3)); leg(3, 1, 1, 10_000, T(3))
    opening(0, 60_000, 1, T(100)); leg(2, 0, 0, 60_000, T(4)); leg(3, 0, 0, 60_000, T(4)); leg(4, 0, 0, 60_001, T(4))
    pay(0, 3, 1, T(2)); tick(days); tick(days); tick(days - 1)
elif case == 'long':
    opening(0, 60_000, 28); opening(1, 60_000, 5); tick(0); leg(2, 0, 0, 60_000, T(1)); leg(3, 0, 0, 60_000, T(1)); leg(4, 0, 0, 60_000, T(1))
    for d in range(200, days, 397): tick(d, 1); pay(1, d, d, T(d))
elif case == 'high':
    # window_base 65,525: window_base + 16 = 65,541 does not fit in 16 bits
    opening(0, MAX, 1); tick(0); leg(2, 0, 65_524, 10, T(0, 1)); tick(0, 2)
    for n in (65_525, 65_530, 65_534, 65_524, 65_534): leg(2, 0, n, 100, T(0, 3)); leg(3, 0, n, 100, T(0, 3))
    tick(0, 4); leg(4, 0, 65_534, 100, T(0, 5)); tick(1)
elif case in ('order', 'end'):
    # the first TICK stands five days late, on the days of two closes; then every pair of host faults at once
    opening(0, 50_000, 2); opening(1, 50_000, 5); leg(2, 0, 0, 100, T(0, 1)); leg(3, 0, 0, 100, T(0, 1)); leg(4, 0, 0, 100, T(0, 1))
    tick(5, 3, e=10)
    def spoil(kind, *what):
        put(kind, 50 if kind == 0xFF else 0, T(5, 4), 1 if kind == 1 else 0, 1 if kind == 1 else 0, 5 if kind == 1 else 0,
            ((o.P_OPEN['cycle_day'], 3),) if kind == 1 else ())
        r = bytearray(recs.pop())
        for w in what:
            if w == 'status': r[22] = 0xEE
            if w == 'alert': r[22] = 2
            if w == 'zero': r[22] = 0
            if w == 'reserved': r[47] = 1
            if w == 'flags': r[44] |= 4
            if w == 'field': r[32] = 1
            if w == 'old': o.wr(r, 0, o.RECORD['sequence_id'], 10)
            if w == 'layout': r[23] = 0x33
            if w == 'catalogue': r[23] = 3
            if w == 'slot': o.wr(r, 0, o.RECORD['domain_id'], slots)
            if w == 'nocrc': r[44] &= 0xFE
        o.wr(r, 0, o.RECORD['record_crc32'], o.record_crc(r))
        if 'crc' in what: r[40] ^= 1
        recs.append(bytes(r))
    import itertools
    for n in (1, 2, 3):
        for what in itertools.combinations(('crc', 'status', 'alert', 'zero', 'reserved', 'flags', 'layout', 'catalogue', 'slot', 'nocrc', 'field'), n):
            spoil(1, *what)
        for kind in (0xFC, 0xFE, 0xFF):
            for what in itertools.combinations(('crc', 'status', 'reserved', 'flags', 'layout', 'field', 'old', 'nocrc'), n):
                if set(what) <= {'nocrc', 'old', 'crc'} and (kind != 0xFC and 'old' not in what or kind == 0xFE) and ('crc' not in what or 'nocrc' in what): continue    # these are accepted
                spoil(kind, *what)
    # epochs: 10 stands; 50 was only ever rejected; 7 is rejected and must not lower the bar for 9
    for e in (7, 9, 10, 11, 5, 11, 12): put(0xFF, e, T(5, 4))
    epoch = 12; tick(6)
    if case == 'end':
        leg(2, 1, 0, 100, T(6, 1)); tick(6, 2); put(0xFE, 3, 5)
        leg(2, 1, 1, 100, T(6, 3)); leg(3, 1, 1, 100, T(6, 3)); spoil(1, 'crc')
tick(days, e=2**64 - 1 if case == 'address' else None)
put(0xFE, 0, 0)

blob, lines = b''.join(recs), []
values = dict(accounts=A, start_date=first, end_date=last, approvals_per_account=N, issuers=I, statements_per_account=C,
              slot_count=slots, kind='edited', records_total=len(recs), ingress_bytes=len(blob),
              ingress_sha256=hashlib.sha256(blob).hexdigest())
for line in open(os.path.join(base, 'ingress.manifest')).read().splitlines():
    name, value = line.split(' = ')
    lines.append(f'{name} = {values.get(name, value)}')
    if name == 'ingress_sha256':
        lines += [f'base_ingress_sha256 = {value}', 'base_kind = well-formed', f'edit = {case}']
        break
os.makedirs(out, exist_ok=True)
open(os.path.join(out, 'ingress.bin'), 'wb').write(blob)
open(os.path.join(out, 'ingress.manifest'), 'w').write('\n'.join(lines) + '\n')
