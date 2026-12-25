"""Invariants V2, V3, V19 and V26 to V31 judged on the state of a model B run. V30 (INV-048) holds for well-formed
streams only: check(m, v30=False) leaves it out for any other."""
from model_b import *

def check(m, v30=True):
    bad = []
    for a in range(m.A):
        le, au = m.ledger[a], m.auth[a]
        k = min(le["cycles_closed"], m.C); S = m.stmt[a][:k]; g = le["grace"]
        ic = [interest_of(s["interest_sum"], au["rate"]) for s in S]
        posted = sum(x["posted"] for (b, n), x in m.appr.items() if b == a)
        if le["posted_balance"] != posted - sum(s["payments"] for s in S) + sum(s["late_fee"] for s in S) + sum(ic) - le["cycle_payments"] + le["cycle_late_fee"]:
            bad.append(("V2", a))
        for c, s in enumerate(S):
            prev = S[c-1]["new_balance"] if c else 0
            if s["previous_balance"] != prev or s["new_balance"] != prev + s["purchases"] - s["payments"] + s["late_fee"] + ic[c]: bad.append(("V3", a, c))
            if s["minimum_due"] != minimum_due(4, s["new_balance"], s["late_fee"], ic[c]): bad.append(("V19", a, c))
            ng = s["flags"] & 2
            if s["interest_sum"] < 0 or (s["interest_sum"] and not ng and not (c and S[c-1]["flags"] & 2)): bad.append(("V26", a, c))
            if s["flags"] & 1 and not ng: bad.append(("V28", a, c))
        if le["past_due"] and not g & 2: bad.append(("V28led", a))
        if g > 3 or (k == 0 and g) or (k and S[0]["flags"] & 2) or (k and (g & 1) != (S[-1]["flags"] >> 1 & 1)): bad.append(("V27a", a))
        for c in range(k - 1):
            z, y = S[c], S[c+1]; cond = z["due_day"] < y["closing_day"]
            if y["flags"] & 2 and not (cond and z["new_balance"] > 0): bad.append(("V27only", a, c))
            if cond and y["payments"] < z["new_balance"] and not y["flags"] & 2: bad.append(("V27if", a, c))
        if k:
            z = S[-1]; closed = z["due_day"] < m.START_DAY + m.world["days_closed"]
            if g & 2 and not (closed and z["new_balance"] > 0): bad.append(("V27b1only", a))
            if closed and le["cycle_payments"] < z["new_balance"] and not g & 2: bad.append(("V27b1if", a))
            if m.world["last_settle_ns"] == (z["due_day"] + 1) * DAY_NS and bool(g & 2) != (le["cycle_payments"] < z["new_balance"]): bad.append(("V27eq", a))
        if v30:
            for c in range(k - 1):
                z, y = S[c], S[c+1]
                # purchases and payments day by day, then accumulated from the first day of the cycle of y
                span = range(z["closing_day"] + 1, y["closing_day"] + 1)
                per_buy, per_pay = dict.fromkeys(span, 0), dict.fromkeys(span, 0)
                for (b, n), x in m.appr.items():
                    d = m.START_DAY - 1 + x["clearing_s"] // 86400
                    if b == a and x["posted"] and d in per_buy: per_buy[d] += x["posted"]
                for d, amt in m.taken[a]:
                    if d in per_pay: per_pay[d] += amt
                cum_buy, cum_pay, sb, sp = {}, {}, 0, 0
                for d in span:
                    sb += per_buy[d]; sp += per_pay[d]; cum_buy[d], cum_pay[d] = sb, sp
                buy, pay = cum_buy.__getitem__, cum_pay.__getitem__
                G = lambda d: max(0, z["new_balance"] + buy(d) - pay(d) + (y["late_fee"] if d > z["due_day"] else 0))
                if z["flags"] & 2: want = sum(G(d) for d in range(z["closing_day"]+1, y["closing_day"]+1))
                elif y["flags"] & 2:
                    want = (z["due_day"] + 1 - z["cut_day"]) * (z["new_balance"] - pay(z["due_day"])) \
                         + sum(buy(d) for d in range(z["closing_day"]+1, z["due_day"]+1)) \
                         + sum(G(d) for d in range(z["due_day"]+1, y["closing_day"]+1))
                else: want = 0
                if y["interest_sum"] != want: bad.append(("V30", a, c, y["interest_sum"], want))
    return bad

def grace_fell(before, after):
    """V31 (INV-054): accounts whose bit 1 of grace fell between two barriers without a cycle close. Lists of ledgers."""
    return [a for a, (x, y) in enumerate(zip(before, after))
            if x["cycles_closed"] == y["cycles_closed"] and x["grace"] & 2 and not y["grace"] & 2]
