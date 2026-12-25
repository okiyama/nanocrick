"""Self-test: every expected value here was worked by hand from the requirement lines."""
import sys

from model import World, Model, Refused, at, day, resolve_by_for, due_day_for, M, control, record, TICK

J1 = day(2028, 1, 1)
results = []


def case(fn):
    results.append(fn)
    return fn


def mid(m, d):
    return at(day(2028, m, d))


def base(items=(600_000,), pays=(), **kw):
    """Account 0, cycle day 1, items bought on 1 January as requests 0.. ; TICK at 1 January 00:00."""
    w = World(**kw)
    w.open()
    w.ticks_to(at(J1))
    for n, amt in enumerate(items):
        w.buy(at(J1, 9 + n), n, amt)
    return w


def go(w, m, d):
    w.ticks_to(mid(m, d))
    assert w.m.check() == [], w.m.check()
    return w


def claim(w, m, d, k, n, amt, reason=1):
    """Stamped on (m, d), taken in by the TICK of the next midnight, so opened_day is (m, d)."""
    go(w, m, d)
    assert w.claim(at(day(2028, m, d), 12), k, n, amt, reason)


def verdict(w, m, d, k, v, amt):
    go(w, m, d)
    assert w.verdict(at(day(2028, m, d), 13), k, v, amt)


def eq(got, want):
    assert got == want, f"got {got}, want {want}"


def D(w, k=0):
    x = w.m.dispute(0, k)
    return (x.state, x.credited, x.fee_credited, x.closed_cycle)


def L(w):
    x = w.m.ledger(0)
    return (x.posted_balance, x.past_due, x.cycle_late_fee)


@case
def calendar():
    eq(J1, 21184)
    eq(due_day_for(21185, 1), day(2028, 1, 24))


@case
def resolve_by_month_bound():
    eq(resolve_by_for(day(2028, 2, 10), 1), day(2028, 5, 1))


@case
def resolve_by_ninety_bound():
    # r = 2 Feb, cycle day 1: e = 1 Mar, +2 months = 1 May = r + 89
    eq(resolve_by_for(day(2028, 2, 2), 1), day(2028, 5, 1))
    # r = 1 Feb: e = 1 Feb, so 1 April
    eq(resolve_by_for(day(2028, 2, 1), 1), day(2028, 4, 1))
    # r = 29 Jan, cycle day 28: e = 28 Feb... 28 April = r + 90
    eq(resolve_by_for(day(2028, 1, 29), 28), day(2028, 4, 28))


@case
def minimum_formula():
    eq([M(b, f) for b, f in ((0, 3000), (-5, 0), (1, 3000), (250_100, 0), (603_000, 3000))], [0, 0, 1, 2501, 9030])


@case
def posted_cycle_first_statement():
    w = go(base(), 1, 2)
    eq(w.m.approval(0, 0).posted_cycle, 0)
    eq(w.m.statement(0, 0).minimum_due, 6000)


@case
def posted_cycle_after_a_close():
    w = go(base(), 2, 5)
    w.buy(at(day(2028, 2, 5), 9), 1, 100)
    go(w, 2, 6)
    eq(w.m.approval(0, 1).posted_cycle, 2)


@case
def claim_open_bytes():
    w = base()
    claim(w, 1, 10, 0, 0, 700_000)
    go(w, 1, 11)
    x = w.m.dispute(0, 0)
    eq((x.state, x.opened_day, x.resolve_by, x.claim_amount), (1, day(2028, 1, 10), day(2028, 4, 1), 700_000))
    eq(x.claim_s, (at(day(2028, 1, 10), 12) - at(J1 - 1)) // 10**9)


@case
def open_dispute_moves_no_money():
    w = base()
    claim(w, 1, 10, 0, 0, 600_000)
    go(w, 1, 11)
    eq(L(w), (600_000, 0, 0))
    eq(w.m.auth(0).open_to_buy, 400_000)


@case
def whole_item_disputed_no_late_fee():
    w = base()
    claim(w, 1, 10, 0, 0, 600_000)
    go(w, 1, 25)
    eq(L(w), (600_000, 0, 0))


@case
def part_disputed_minimum_on_rest():
    # req = M(600000 - 400000, 0) = 2500
    w = base()
    claim(w, 1, 10, 0, 0, 400_000)
    go(w, 1, 24)
    w.pay(at(day(2028, 1, 24), 1), 0, 2500)
    go(w, 1, 25)
    eq(L(w), (597_500, 0, 0))


@case
def one_cent_short_of_req():
    w = base()
    claim(w, 1, 10, 0, 0, 400_000)
    go(w, 1, 24)
    w.pay(at(day(2028, 1, 24), 1), 0, 2499)
    go(w, 1, 25)
    eq(L(w), (600_000 - 2499 + 2500, 1, 2500))


@case
def claim_on_due_day_counts():
    w = base()
    claim(w, 1, 24, 0, 0, 600_000)
    go(w, 1, 25)
    eq(L(w), (600_000, 0, 0))


@case
def claim_after_due_day_keeps_fee():
    w = base()
    claim(w, 1, 25, 0, 0, 600_000)
    go(w, 1, 26)
    eq(L(w), (603_000, 1, 3000))


@case
def upheld_returns_item_and_fee():
    # q = M(600000 - 600000, 0) = 0, so G(0) is the whole 3000
    w = base()
    claim(w, 1, 26, 0, 0, 600_000)
    go(w, 1, 28)
    verdict(w, 1, 28, 0, 1, 600_000)
    go(w, 1, 29)
    eq(D(w), (2, 600_000, 3000, 1))
    eq(w.m.ledger(0).posted_balance, 0)
    eq((w.m.ledger(0).past_due, w.m.ledger(0).cycle_late_fee), (1, 3000))


@case
def upheld_in_part_fee_in_part():
    # q = M(600000 - 599000, 0) = 1000, G = 3000 - 1000
    w = base()
    claim(w, 1, 26, 0, 0, 600_000)
    verdict(w, 1, 26, 0, 1, 599_000)
    go(w, 1, 27)
    eq(D(w), (3, 599_000, 2000, 1))
    eq(w.m.ledger(0).posted_balance, 603_000 - 599_000 - 2000)


@case
def small_credit_no_fee():
    # q = M(599000, 0) = 5990 > 3000
    w = base()
    claim(w, 1, 26, 0, 0, 1000)
    verdict(w, 1, 26, 0, 1, 1000)
    go(w, 1, 27)
    eq(D(w), (2, 1000, 0, 1))


@case
def paid_enough_for_reduced_minimum():
    # paid 2500 before the due day; fee 3000 still charged (req 6000); q = M(100000, 0) = 2500
    w = base()
    go(w, 1, 20)
    w.pay(at(day(2028, 1, 20), 1), 0, 2500)
    claim(w, 1, 26, 0, 0, 500_000)
    verdict(w, 1, 26, 0, 1, 500_000)
    go(w, 1, 27)
    eq(D(w), (2, 500_000, 3000, 1))


@case
def payment_after_due_day_counts_in_P():
    w = base()
    go(w, 1, 26)
    w.pay(at(day(2028, 1, 26), 1), 0, 2500)
    claim(w, 1, 27, 0, 0, 500_000)
    verdict(w, 1, 27, 0, 1, 500_000)
    go(w, 1, 28)
    eq(D(w), (2, 500_000, 3000, 1))


@case
def denied_returns_nothing():
    w = base()
    claim(w, 1, 26, 0, 0, 600_000)
    verdict(w, 1, 26, 0, 2, 600_000)
    go(w, 1, 27)
    eq(D(w), (4, 0, 0, 1))
    eq(w.m.ledger(0).posted_balance, 603_000)


@case
def lapse_full_credit():
    w = base()
    claim(w, 1, 10, 0, 0, 600_000)
    go(w, 4, 1)
    eq(D(w)[0], 1)
    go(w, 4, 2)  # closes 1 April, lapse before the close
    eq(D(w), (5, 600_000, 0, 3))
    eq(w.m.statement(0, 3).new_balance, 0)
    eq(w.m.statement(0, 3).flags, 0)
    eq(w.m.statement(0, 2).flags, 2)


@case
def late_step_lapse_beats_verdict():
    w = base()
    claim(w, 1, 10, 0, 0, 600_000)
    go(w, 3, 31)
    w.verdict(at(day(2028, 3, 31), 13), 0, 2, 1)
    w.tick(mid(4, 3))
    eq(D(w)[:2], (5, 600_000))


@case
def verdict_on_resolve_by():
    w = base()
    claim(w, 1, 10, 0, 0, 600_000)
    verdict(w, 4, 1, 0, 2, 1)
    go(w, 4, 2)
    eq(D(w)[0], 4)


@case
def verdict_before_claim():
    w = base()
    verdict(w, 1, 5, 0, 1, 600_000)
    claim(w, 1, 10, 0, 0, 600_000)
    go(w, 1, 11)
    eq(D(w), (2, 600_000, 0, 1))


@case
def refused_not_open():
    w = World()
    w.ticks_to(at(J1))
    w.claim(at(J1, 1), 0, 0, 100)
    w.tick(mid(1, 2))
    eq(D(w)[0], 6)


@case
def refused_not_posted_then_slot_stays():
    w = base()
    claim(w, 1, 3, 0, 1, 100)
    go(w, 1, 4)
    eq(D(w), (7, 0, 0, 0))
    eq(w.m.dispute(0, 0).opened_day, 0)


@case
def duplicate_in_one_step():
    w = base()
    claim(w, 1, 3, 1, 0, 100)
    w.claim(at(day(2028, 1, 3), 14), 0, 0, 100)
    go(w, 1, 4)
    eq((D(w, 0)[0], D(w, 1)[0]), (1, 8))


@case
def refused_dispute_does_not_block():
    w = base()
    claim(w, 1, 3, 0, 1, 100)
    go(w, 1, 4)
    w.buy(at(day(2028, 1, 4), 9), 1, 500)
    claim(w, 1, 5, 1, 1, 100)
    go(w, 1, 6)
    eq(D(w, 1)[0], 1)


@case
def reason3_last_day():
    w = base()
    claim(w, 3, 2, 0, 0, 100, 3)  # cut 21185 + 60 = 21245 = 2 March
    go(w, 3, 3)
    eq(D(w)[0], 1)


@case
def reason3_one_day_late():
    w = base()
    claim(w, 3, 3, 0, 0, 100, 3)
    go(w, 3, 4)
    eq(D(w)[0], 9)


@case
def reason1_never_late():
    w = base()
    claim(w, 6, 3, 0, 0, 100, 1)
    go(w, 6, 4)
    eq(D(w)[0], 1)


@case
def second_claim_changes_nothing():
    w = base()
    claim(w, 1, 3, 0, 0, 100)
    before = w.m.slot(w.m.dispute_id(0, 0))
    w.claim(at(day(2028, 1, 3), 15), 0, 0, 999, 3)
    eq(w.m.slot(w.m.dispute_id(0, 0)), before)


@case
def ended_bytes_frozen():
    w = base()
    claim(w, 1, 3, 0, 1, 100)  # refused
    go(w, 1, 4)
    hi = w.m.slot(w.m.dispute_id(0, 0))[24:]
    w.verdict(at(day(2028, 1, 4), 2), 0, 1, 100)
    go(w, 1, 5)
    eq(w.m.slot(w.m.dispute_id(0, 0))[24:], hi)
    eq(w.m.dispute(0, 0).verdict, 1)


@case
def rejected_legs():
    w = base()
    m = w.m
    ts = at(J1, 20)
    ap = m.approval_id(0, 0)
    n0 = len(m.dlq)
    ok = [w.claim(ts, 0, 0, 100, reason=2), w.verdict(ts, 0, 3, 100),
          w.data(ts, ap, 6, 100, bytes(9)), w.data(ts, ap, 3 + 1, 100, b""),
          w.data(ts, m.dispute_id(0, 0), 3, 100, b""), w.claim(ts, 0, 0, 0)]
    eq(ok, [False] * 6)
    eq(len(m.dlq) - n0, 6)
    eq(m.slot(m.dispute_id(0, 0)), bytes(64))


@case
def rules3_rejects_disputes():
    w = base(R=3)
    eq(w.m.D, 0)
    eq(w.data(at(J1, 20), w.m.approval_id(0, 0), 6, 100, b""), False)


@case
def refused_parameters():
    for d in (-1, 65536):
        try:
            Model(D=d)
        except Refused:
            continue
        raise AssertionError(d)


@case
def statement_minimum_keeps_disputed():
    w = base()
    claim(w, 1, 1, 0, 0, 600_000)
    go(w, 1, 2)
    s = w.m.statement(0, 0)
    eq((s.minimum_due, s.flags), (6000, 2))


@case
def fee_is_capped_by_req():
    # 601,000 bought, 600,000 disputed: req = 1000, fee = min(1000, 3000)
    w = base(items=(600_000, 1000))
    claim(w, 1, 10, 0, 0, 600_000)
    go(w, 1, 25)
    eq(L(w), (602_000, 1, 1000))


@case
def W_takes_out_a_disputed_fee():
    # fee 3000 for statement 0, claim on 26 January; statement 1 new 603000, req = M(603000-600000-3000, 0) = 0
    w = base()
    claim(w, 1, 26, 0, 0, 600_000)
    go(w, 2, 25)
    eq(L(w), (603_000, 0, 0))
    eq(w.m.req(0, 1), 0)


@case
def fee_on_fee_after_full_credit():
    # fee 3000 (statement 0), fee 4100 (statement 1, nothing disputed yet), then upheld in full.
    # G(0) = 3000. q(1) = M(603000-600000, 3000) = 3000, G(1) = 4100-3000 = 1100.
    w = base()
    claim(w, 3, 10, 0, 0, 600_000)
    verdict(w, 3, 11, 0, 1, 600_000)
    go(w, 3, 12)
    eq(D(w), (2, 600_000, 4100, 3))
    eq(w.m.ledger(0).posted_balance, 3000)


@case
def second_credit_takes_difference():
    # items 300000 + 300000, fee 3000. A: q = M(300000,0) = 3000, G = 0. B: q = 0, G = 3000.
    w = base(items=(300_000, 300_000))
    claim(w, 1, 26, 0, 0, 300_000)
    w.claim(at(day(2028, 1, 26), 14), 1, 1, 300_000)
    verdict(w, 1, 27, 0, 1, 300_000)
    verdict(w, 1, 28, 1, 1, 300_000)
    go(w, 1, 29)
    eq((D(w, 0), D(w, 1)), ((2, 300_000, 0, 1), (2, 300_000, 3000, 1)))
    eq(w.m.ledger(0).posted_balance, 0)


if __name__ == "__main__":
    bad = 0
    for fn in results:
        try:
            fn()
        except Exception as e:
            bad += 1
            print("FAIL", fn.__name__, repr(e))
    print(f"{len(results) - bad}/{len(results)} passed")
    sys.exit(1 if bad else 0)
