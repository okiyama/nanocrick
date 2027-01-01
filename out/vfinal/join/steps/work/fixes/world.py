from ed import *
ed(T+'joined/joined_payouts.py',
("seeded runs on both joined models.  A run has either disputes or payments that come back: what both at once do is open (payments-design.md section 19).\n",
"seeded runs on both joined models.  From version 15 on one run in four has payments that come back and no dispute, and one in four has both.\n"),
("                                            and the invariants of credit-balance-design.md section 10 with the kept book of disputes\"\"\"",
"""                                            and V2, V3, DV4, DV5, VR1, VC2, VC3, VC5, VC6, VC8, VC9 and VC12 and the PAYMENT sums of VY2,
                                            V3 to VC12 as credit-balance-design.md section 10 states them, with the kept book of model A
python3 joined_payouts.py without [N [FIRST [R [FEE]]]]   N runs with disputes and payments that come back, without payouts: at every TICK after
                                            the last return balance, sum and grace are those of a run of the same records without
                                            those payments (PAY-213).  Counted apart are runs in which a credit left days in credit
                                            (payments-design.md section 19) and, with a FEE, those whose late fees differ"""+'"""'),
("def drawn(seed, R=14):\n    \"\"\"(parameters, records in stream order)\"\"\"","def drawn(seed, R=14, fee=None):\n    \"\"\"(parameters, records in stream order); with a fee: disputes and returns in every run, that late fee and no payout\"\"\""),
("PAYOUT_CYCLES=r.choice((0, 2, 2, 3)))\n","PAYOUT_CYCLES=r.choice((0, 2, 2, 3)))\n    if fee is not None:\n        par.update(LATE_FEE_FIRST=fee, LATE_FEE_REPEAT=fee, PAYOUT_CYCLES=0)\n"),
("    returns = R >= 15 and seed % 2                          # payments that come back, in runs without a dispute\n","    returns = R >= 15 and seed % 2 or fee is not None       # payments that come back\n"),
("    n, refunds, claims = 0, 0, 7 * returns\n","    n, refunds, claims = 0, 0, 7 * (fee is None and returns and seed % 4 == 1)                 # seven: no dispute in this run\n"),
("x[16:])) for t, x in rows if g.OPEN_NS <= t < g.END_NS]","x[16:])) for t, x in rows if g.OPEN_NS <= t < g.END_NS and (fee is None or x[20] != 14)]"),
("def off(q): return q.refund_amount - q.debit\n","def off(q): return q.refund_amount - q.debit\ndef put_on(q): return off(q) - q.stays\n"),
("- sum(off(q) for q in backs if q.state == 2 and q.taken_back_cycle == c)","- sum(put_on(q) for q in backs if q.state == 2 and q.taken_back_cycle == c)"),
("    for t in range(min(v, m.C) + 1) if not gone else ():     # DISP-127 and -128 speak of no account with a payment that came back\n",
"""    if gone and m.disputed(a):                              # PAY-215, -216
        n, ended = min(v, m.C), [d for d in ds if d.state > 1]
        if sum(d.fee_credited for d in ended) != sum(book.fee(i) - book.K(i, n) for i in range(n)) + sum(y.fee_charged for y in gone if y.marks & joined_a.FEE_AGAIN):
            out.append('DV4')
        if sum(d.interest_credited for d in ended) != sum(i(c) for c in range(n)) + sum(y.interest_added for y in gone) - sum(book.J(i, n) for i in range(n)):
            out.append('DV5')
    for _, y in m.places(a):
        if y.interest_added < 0 or any(getattr(y, 'sum%d' % j) and (y.state != 2 or y.credited_cycle + j >= y.returned_cycle) for j in range(3)):
            out.append('VY2')
    for q in backs:
        if q.stays > off(q) or q.stays and q.state != 2 or q.raised > q.refund_amount:
            out.append('VC7')
    for t in range(min(v, m.C) + 1) if not gone else ():     # DISP-127 and -128 speak of no account with a payment that came back
"""),
("    last = m.statement(a, v - 1) if 1 <= v <= m.C else None\n",
"""    last = m.statement(a, v - 1) if 1 <= v <= m.C else None
    unheard = any(m.approval(a, n).response in (6, 12) for n in range(m.N))
    if last and last.closing_day == day_ends and k and v >= k and not unheard:
        if all(m.statement(a, c).new_balance < 0 for c in range(v - k, v)) and s.credit_limit - led.confirmed_holds - m.held(a, day_ends + 1) >= 0:
            out.append('VC6')
"""),
("            if day_ends == q.day:\n","            if day_ends == q.day and not unheard:\n"),
("+ sum(off(q) for q in backs if q.state == 1) \\\n","+ sum(off(q) if q.state == 1 else q.stays for q in backs) \\\n"),
("        seen['taken back with a debit']","        seen['something stays'] += q.stays > 0\n        seen['taken back with a debit']"),
("        seen['came back with interest']","        seen['came back to a disputed account'] += y.state == 2 and a.disputed(0)\n        seen['a fee again'] += y.marks >> 2 & 1\n        seen['came back with interest']"),
("def runs(n=200, first=0, R=14):","""def without(n=200, first=0, R=15, fee=0):
    \"\"\"Runs with disputes and payments that come back against the same records without those payments (PAY-213), on model A.\"\"\"
    seen, wrong = collections.Counter(), []
    for seed in range(first, first + n):
        par, recs = drawn(seed, R, fee)
        a, b, then = joined_a.Model(**par), joined_a.Model(**par), []
        look = lambda m: (m.ledger(0).posted_balance, m.ledger(0).interest_sum, m.ledger(0).grace)
        for x in recs:
            a.push(x)
            then += [look(a)] if x[22] == 0xFC else []
        gone = {h: y for h, y in ((a.M0 + k, y) for k, y in a.places(0)) if y.state == 2}
        later, same, i = max((y.returned_day for y in gone.values()), default=0), True, 0
        for x in recs:
            if x[22] == 1 and x[20] in (5, 20) and int.from_bytes(x[16:20], 'little') in gone:
                continue
            b.push(x)
            if x[22] == 0xFC:
                same &= int.from_bytes(x[8:16], 'little') // DAY_NS <= later or look(b) == then[i]
                i += 1
        slots = lambda m: ([(q.state, q.credited_day, q.taken_back_day, q.stays) for q in m.refunds(0)], [(d.state, d.disputed, d.closed_cycle) for d in m.disputes(0)])
        in_credit = lambda m: any(d.credited for d in m.disputes(0)) and any(joined_a.SHUT < getattr(s, 'balance%d' % k) < 0 for q in range(m.START_DAY, m.first) for s, k in [m.figure(0, q)])
        fees = lambda m: [m.book(0).fee(c) for c in range(m.ledger(0).cycles_closed)]
        kind = ('nothing came back' if not gone else 'another answer to a take-back or a claim' if slots(a) != slots(b)
                else 'other late fees' if fee and (fees(a) != fees(b) or any(y.fee_charged and not y.marks & joined_a.FEE_AGAIN for y in gone.values()))
                else 'same, disputed' if same and a.disputed(0) else 'same' if same else 'a credit left days in credit' if in_credit(b) else 'wrong')
        seen[kind] += 1
        wrong += [seed] * (kind == 'wrong' or len(a.dlq) > 0)
    print('without the payments that came back, version %d, fee %d: %d runs, %d wrong' % (R, fee, n, len(wrong)), *wrong[:9], dict(seen))
    return not wrong


def runs(n=200, first=0, R=14):"""),
("    sys.exit(not runs(*map(int, a)))","    sys.exit(not (without(*map(int, a[1:])) if a[:1] == ['without'] else runs(*map(int, a))))"),
)
print('payouts ok')
