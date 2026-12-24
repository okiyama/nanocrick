#!/usr/bin/env python3
"""Known answers stated in the rules text: RD 3.6, RD 10, and the payment cases of proof-design 9.3."""
import oracle as o
from oracle import AUTH, LEDGER, STATEMENT, APPROVAL, WORLD, rd, wr

DAY = 21_184
H = 3600 * 10**9


def at(day, h=0, m=0):          # day 1 = 1 January 2028
    return (DAY + day - 1) * o.DAY_NS + h * H + m * 60 * 10**9


def record(status=1, seq=0, ts=0, slot=0, kind=0, value=0, layout=None, second=0, payload=(), crc=True):
    r = bytearray(128)
    F = o.RECORD
    for f, v in (('sequence_id', seq), ('timestamp_ns', ts), ('domain_id', slot), ('category_code', kind),
                 ('status_flag', status), ('primary_value', value), ('secondary_value', second),
                 ('layout_id', (0xA0 if status == 1 else 0) if layout is None else layout)):
        wr(r, 0, F[f], v)
    for off, width, v in payload:
        r[off:off + width] = v.to_bytes(width, 'little')
    if crc:
        r[44] = 1
        wr(r, 0, F['record_crc32'], o.record_crc(r))
    return bytes(r)


def pay(ts, amount, number=0, slot=3, account=1, **kw):
    extra = kw.pop('extra', ())
    return record(ts=ts, slot=slot, kind=5, value=amount, payload=((64, 4, account), (68, 2, number), *extra), **kw)


def leg(kind, ts, slot, approval, amount, account=1, issuer=1):
    return record(ts=ts, slot=slot, kind=kind, value=amount,
                  payload=((64, 4, account), (68, 4, approval), (78, 2, issuer)))


def world(events, days, R, N=4, limit=50_000, skip=(), full=False):
    """events: (sort time, record). Hourly TICKs; CHECKPOINT after each at 00:00; returns barriers and model."""
    m = o.Model(2, DAY, days, N, 4, R, 77, full)
    q = [(at(1, -1), 5, record(ts=at(1, -1), slot=1, kind=1, value=limit, payload=((64, 1, 1),)))]
    q += [(t, 5, r) for t, r in events]
    for k in range(days * 24 + 1):
        t = at(1) + k * H
        if t not in skip:
            q.append((t, 0, record(status=0xFC, seq=k + 1, ts=t)))
        if k % 24 == 0:
            q.append((t, 2, record(status=0xFF, seq=k // 24 + 1, ts=t)))
    q.sort(key=lambda e: e[:2])
    snaps, sent, dead, ticks = {}, [], [], {}
    for t, _, r in q:
        e, d, epoch = m.push(r)
        sent += [e] if e else []
        dead += [d] if d else []
        if epoch:
            snaps[t] = bytes(m.table)
        if r[22] == 0xFC:
            ticks[t] = bytes(m.table)
    return m, snaps, ticks, sent, dead


def expect(table, slot, kind, **fields):
    for f, v in fields.items():
        got = rd(table, slot * 64, kind[f])
        assert got == v, (slot, f, got, v)


def known_records():
    r = record(ts=1_830_331_800_000_000_000, seq=1008, slot=42, kind=2, value=12_345,
               payload=((64, 4, 42), (68, 4, 13_504), (72, 4, 77), (76, 2, 5411), (78, 2, 2)))
    assert r[:80].hex() == ('f00300000000000000f0191813a566192a000000020001a03930000000000000'
                            '000000000000000068c01b980100000000000000000000000000000000000000'
                            '2a000000c03400004d00000023150200')
    e = o.egress_record(r)
    assert e[40:44].hex() == '9904c709' and e[22] == 2
    r = pay(1_832_351_400_000_000_000, 10_000, seq=9)
    assert r[:80].hex() == ('09000000000000000090b0dce3d16d19' '03000000050001a01027000000000000'
                            '0000000000000000efcdb29701000000' '00000000000000000000000000000000'
                            '01000000000000000000000000000000')
    for b, want in ((-1, 0), (0, 0), (1, 1), (2499, 2499), (2500, 2500), (250_000, 2500), (250_099, 2500),
                    (250_100, 2501), (9_999_999_900, 99_999_999), (9_999_999_999, 99_999_999)):
        assert o.minimum_payment(b) == want
    assert o.day_of_month(21_184) == 1 and o.day_of_month(21_243) == 29


def known_savepoint():                                                                    # state-design section 11
    leaves, root = o.merkle(bytes(3000 * 64))
    assert len(leaves) == 3 and leaves[0].hex().startswith('3266304f31be278d') and leaves[2].hex().startswith('4f06a201')
    assert root.hex() == '54812d574e387ec5c3598322003ca1324e1ec1dc5de30bef96e7e098e08e35bb'
    leaves, root = o.merkle(bytes(64_000_000))
    page = o.header_page(1_000_000, len(leaves), root, 1, 250_001, 0, 0, 1_700_000_000_250_000_000, profile=1)
    assert rd(page, 0, o.HEADER['header_crc32']) == 0xC902D889


def requests(a0, second=True, amount=30_000):
    ev = [(at(1, 9, 30), leg(2, at(1, 9, 30), 1, a0, amount)), (at(1, 9, 30), leg(3, at(1, 9, 30), a0, a0, amount))]
    if second:
        ev += [(at(1, 9, 40), leg(2, at(1, 9, 40), 1, a0 + 1, 25_000)),
               (at(1, 9, 40), leg(3, at(1, 9, 40), a0 + 1, a0 + 1, 25_000))]
    return ev + [(at(1, 15, 15), leg(4, at(1, 15, 15), a0, a0, amount))]


def example_10_1(full):
    m, snaps, ticks, sent, dead = world(requests(7), 31, 1, full=full)
    assert m.slot_count == 15 and len(sent) == 1 and not dead
    t = ticks[at(1, 10)]
    expect(t, 7, APPROVAL, state=1, response=1, hold=30_000, posted=0, settled_s=122_400)
    expect(t, 8, APPROVAL, state=3, response=2, hold=0, posted=0, settled_s=122_400)
    expect(t, 1, AUTH, decision_log=0, window_base=2, window_next=2, holds_window=0, open_to_buy=20_000)
    t = ticks[at(1, 16)]
    expect(t, 7, APPROVAL, state=2, response=1, flags=0, hold=0, posted=30_000, settled_s=144_000)
    expect(t, 3, LEDGER, posted_balance=30_000, confirmed_holds=0, cycle_purchases=30_000, cycle_purchase_count=1)
    t = ticks[at(2)]
    expect(t, 5, STATEMENT, previous_balance=0, purchases=30_000, new_balance=30_000, closing_day=21_184,
           cut_day=21_185, due_day=21_207, purchase_count=1, cycle_index=0, status=1, minimum_due=0)
    expect(t, 0, WORLD, days_closed=1, windows_settled=25, ticks_ignored=0, recon_breaks=0)


def case(payments, full, **kw):
    return world(requests(9, kw.pop('second', True), kw.pop('amount', 30_000)) + payments, 60, 2, full=full, **kw)


def payment_cases(full):
    J = lambda d: at(d)                                      # barrier of d January
    FEB2, FEB3, FEB25 = at(33), at(34), at(56)
    due, late = at(24, 23, 30), at(25, 0, 30)

    def L(snaps, t, slot=3, **f):
        expect(snaps[t], slot, LEDGER, **f)

    def St1(snaps, **f):
        expect(snaps[FEB2], 6, STATEMENT, **f)
    _, s, ticks, sent, _ = case([(at(24, 18, 30), pay(at(24, 18, 30), 10_000)),
                                 (at(24, 20, 30), pay(at(24, 20, 30), 10_000))], full)              # RD 10.2
    expect(s[J(2)], 5, STATEMENT, new_balance=30_000, minimum_due=2500, payments=0, flags=0, due_day=21_207)
    L(ticks, at(24, 19), payments_window=0, payment_next=1, cycle_payments=10_000, posted_balance=20_000)
    expect(ticks[at(24, 19)], 1, AUTH, open_to_buy=30_000)
    L(s, J(25), past_due=0)
    St1(s, previous_balance=30_000, purchases=0, payments=10_000, new_balance=20_000, minimum_due=2500,
        closing_day=21_215, cut_day=21_216, due_day=21_238, purchase_count=0, cycle_index=1, status=1, flags=0)
    L(s, FEB2, cycle_payments=0, cycles_closed=2)
    L(s, FEB25, past_due=1, posted_balance=20_000, cycle_payments=0)
    assert len(sent) == 1
    _, s, *_ = case([], full)                                                                        # P0
    L(s, J(25), past_due=1); L(s, FEB2, past_due=0); St1(s, flags=1, minimum_due=2500)
    p1 = case([(due, pay(due, 2500))], full)                                                         # P1
    s = p1[1]
    L(s, J(25), past_due=0, cycle_payments=2500); St1(s, flags=0)
    _, s, *_ = case([(J(25) + 1, pay(due, 2500))], full)     # P2 without its CHECKPOINT placement: after both
    L(s, J(25), past_due=1, cycle_payments=0); L(s, J(26), past_due=1, cycle_payments=2500)
    St1(s, payments=2500, new_balance=27_500, flags=1)
    _, s, *_ = case([(due, pay(due, 2499))], full); L(s, J(25), past_due=1)                          # P3
    _, s, *_ = case([(at(24, 11, 30), pay(at(24, 11, 30), 1250)), (due, pay(due, 1250, 1))], full)   # P4
    L(s, J(25), past_due=0)
    _, s, *_ = case([(due, pay(late, 2500))], full); L(s, J(25), past_due=0); St1(s, flags=0)        # P5
    _, s, *_ = case([(at(32, 23, 30), pay(at(32, 23, 30), 2500))], full)                             # P6
    St1(s, payments=2500, new_balance=27_500, flags=1); L(s, FEB2, cycle_payments=0)
    _, s, *_ = case([(at(33, 0, 30), pay(at(33, 0, 30), 2500))], full)                               # P7
    St1(s, payments=0, new_balance=30_000, flags=1); L(s, FEB3, cycle_payments=2500)
    gone = {at(25) + k * H for k in range(24)}
    _, s, *_ = case([(at(25, 12), pay(at(25, 12), 2500))], full, skip=gone); L(s, J(26), past_due=0)  # P8
    _, s, *_ = case([(at(25, 12), pay(at(25, 12), 2499))], full, skip=gone)
    L(s, J(25), past_due=0); L(s, J(26), past_due=1)
    p10 = at(10, 12, 30)
    _, s, *_ = case([(p10, pay(p10, 40_000))], full)                                                 # P9
    L(s, J(11), posted_balance=-10_000); expect(s[J(11)], 1, AUTH, open_to_buy=60_000)
    St1(s, new_balance=-10_000, minimum_due=0); L(s, FEB25, past_due=0)
    _, s, *_ = case([(p10, pay(p10, 2500)), (p10, pay(p10, 2500)), (at(11, 12, 30), pay(p10, 2500))], full)
    L(s, J(12), cycle_payments=2500, payment_next=1)                                                 # P10
    _, s, *_ = case([(p10, pay(p10, 2500, 5)), (p10, pay(p10, 1000, 3)), (p10, pay(p10, 1000, 4))], full)
    L(s, J(11), cycle_payments=2500, payment_next=6)                                                 # P11
    _, s, *_ = case([(p10, pay(p10, 2500, 65_534)), (p10, pay(p10, 1000, 65_534))], full)            # P12
    L(s, J(11), cycle_payments=2500, payment_next=65_535)
    _, s, *_ = case([(p10, pay(p10, 1000, slot=4, account=2))], full)                                # P13
    L(s, J(11), slot=4, posted_balance=-1000, cycle_payments=1000)
    _, s, *_ = case([(p10, pay(p10, 99_999_999, k)) for k in range(43)], full)                       # P14
    L(s, J(11), cycle_payments=4_299_999_957, posted_balance=-4_299_969_957, payment_next=43)
    big = dict(second=False, amount=250_100, limit=500_000)
    _, s, *_ = case([(due, pay(due, 2501))], full, **big)                                            # P15
    expect(s[J(2)], 5, STATEMENT, new_balance=250_100, minimum_due=2501); L(s, J(25), past_due=0)
    _, s, *_ = case([(due, pay(due, 2500))], full, **big); L(s, J(25), past_due=1)                   # P16
    small = dict(second=False, amount=1000)
    _, s, *_ = case([(due, pay(due, 1000))], full, **small); L(s, J(25), past_due=0)                 # P17
    _, s, *_ = case([(due, pay(due, 999))], full, **small); L(s, J(25), past_due=1)                  # P18
    _, s, _, sent, _ = case([(p10, pay(p10, 40_000)), (at(11, 9, 30), leg(2, at(11, 9, 30), 1, 11, 55_000)),
                             (at(11, 9, 30), leg(3, at(11, 9, 30), 11, 11, 55_000))], full)          # P19
    expect(s[J(12)], 1, AUTH, open_to_buy=5000); assert len(sent) == 2
    _, s, *_ = case([(p10, pay(at(0), 1)), (p10, pay(at(61) - 1, 1, 1))], full)                      # P20
    L(s, J(11), cycle_payments=2, payment_next=2)
    gone = {at(10, 1) + k * H for k in range(48)}
    _, s, *_ = case([(at(11, 12), pay(at(11, 12), 2500))], full, skip=gone)                          # P21
    L(s, J(12), payments_window=2500, payment_next=1, cycle_payments=0); L(s, J(13), cycle_payments=2500)
    t = p10
    bad = [pay(t, 2500, 65_535), pay(t, 2500, 1, account=2), pay(t, 2500, 1, slot=1), pay(t, 2500, 1, slot=5, account=3),
           pay(t, 2500, 1, slot=2, account=0), pay(t, 2500, 1, extra=((70, 1, 1),)), pay(t, 2500, 1, extra=((127, 1, 1),)),
           pay(t, 0, 1), pay(t, -1, 1), pay(t, 100_000_000, 1), pay(t, 2500, 1, second=1), pay(at(0) - 1, 2500, 1),
           pay(at(61), 2500, 1), pay(t, 2500, 1, crc=False)]
    for r in bad:
        _, s, _, _, dead = case([(p10, r), (due, pay(due, 2500))], full)
        assert len(dead) == 1 and dead[0][45:48] == b'\0\x0b\0' and s == p1[1], r.hex()


if __name__ == '__main__':
    known_records()
    known_savepoint()
    for full in (False, True):
        example_10_1(full)
        payment_cases(full)
    print('all known answers of the text hold')
