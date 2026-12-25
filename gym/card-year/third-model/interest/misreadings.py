"""Plants misreadings of the version 4 lines in model A, one at a time, and counts the streams on which the comparison
with model B shows each: python3 misreadings.py FIRST_SEED COUNT.
Provisional: built on the draft's recommended option. Julian has not ruled."""
import sys, types
import compare, model_a, streams

M = [  # name, text of model_a.py, text in its place
 ("rate above 10,000 accepted (WIRE-153)", "if rate > 10000: return False", "if rate > 65535: return False"),
 ("byte 65 of an opening not checked (WIRE-155)", "return not rec[65] and not any(rec[68:])", "return not any(rec[68:])"),
 ("a repeated opening changes the rate (AUTH-056)", "            if u.status == 0:\n                u.status,", "            if u.status and p.R >= 4: u.rate = int.from_bytes(rec[66:68], 'little')\n            if u.status == 0:\n                u.status,"),
 ("u is 0 on the last closed day whatever S is (SETTLE-093)", "ex = 0 if S == (d + 1) * DAY else u_step", "ex = 0 if d == S // DAY - 1 else u_step"),
 ("u is never subtracted (SETTLE-093, 094)", "ex = 0 if S == (d + 1) * DAY else u_step", "ex = 0"),
 ("u ends with a cycle close of the step (SETTLE-108)", "ex = 0 if S == (d + 1) * DAY else u_step", "ex = 0 if S == (d + 1) * DAY or (l.cycles_closed and s.st[a][l.cycles_closed - 1].cut_day == S // DAY) else u_step"),
 ("u sums every cleared approval (SETTLE-093)", "ex = 0 if S == (d + 1) * DAY else u_step", "ex = 0 if S == (d + 1) * DAY else sum(x.posted for (b, n), x in s.ap.items() if b == a)"),
 ("a day in credit lowers the sum (SETTLE-093)", "l.interest_sum + max(0, (l.posted_balance if l.grace else l.cycle_purchases) - ex)", "l.interest_sum + (l.posted_balance if l.grace else l.cycle_purchases) - ex"),
 ("a free cycle adds the whole balance (SETTLE-094)", "(l.posted_balance if l.grace else l.cycle_purchases)", "l.posted_balance"),
 ("days before the opening do not count (SETTLE-110)", "if R >= 4 and u.status == 1: ", "if R >= 4 and u.status == 1 and d >= getattr(s, 'opened', {}).get(a, 0): "),
 ("charge-back counts from the closing day (SETTLE-098)", "* (z.due_day + 1 - z.cut_day))", "* (z.due_day - z.closing_day))"),
 ("charge-back one day short (SETTLE-098)", "* (z.due_day + 1 - z.cut_day))", "* (z.due_day - z.cut_day))"),
 ("charge-back of the whole old balance (SETTLE-098)", "+ (z.new_balance - l.cycle_payments) * (z.due_day", "+ z.new_balance * (z.due_day"),
 ("charge-back also in a charged cycle (SETTLE-099)", "if not l.grace & 1:", "if True:"),
 ("equality fails the full-balance test (SETTLE-101)", "if R >= 4 and z.new_balance > l.cycle_payments:", "if R >= 4 and z.new_balance >= l.cycle_payments:"),
 ("the test reads the minimum (SETTLE-098)", "if R >= 4 and z.new_balance > l.cycle_payments:", "if R >= 4 and z.minimum_due > l.cycle_payments:"),
 ("interest rounded to the nearest cent (STMT-102)", "def interest(q, rate): return tdiv(q * rate, DEN)", "def interest(q, rate): return tdiv(q * rate + DEN // 2, DEN)"),
 ("the average is formed first (STMT-103)", "def interest(q, rate): return tdiv(q * rate, DEN)", "def interest(q, rate): return tdiv(q // 30 * 30 * rate, DEN)"),
 ("366 days in 2028 (STMT-105)", "i = interest(q, u.rate)\n", "i = tdiv(q * u.rate, 3_660_000 if date(d).year == 2028 else DEN)\n"),
 ("the sum of a free cycle is charged (STMT-102)", "q = l.interest_sum if l.grace else 0", "q = l.interest_sum"),
 ("the sum of a free cycle is kept (STMT-111)", "        l.interest_sum = 0\n", "        l.interest_sum = 0 if l.grace else l.interest_sum\n"),
 ("grace regained within the cycle (STMT-112)", "l.grace = l.grace >> 1 & 1", "l.grace = 0"),
 ("no interest in the minimum (STMT-115)", "minimum(t.new_balance, t.late_fee, i)", "minimum(t.new_balance, t.late_fee)"),
 ("the balance shown before the interest (STMT-107)", "l.cycle_purchase_count, l.posted_balance\n", "l.cycle_purchase_count, l.posted_balance - i\n"),
 ("the pay-by date on every statement (STMT-121)", "if t.new_balance > 0 and r and not t.flags & 2 else None", ""),
 ("the year of the cut, not of the closing (STMT-120)", "if date(x.closing_day).year == yr]", "if date(x.cut_day).year == yr]"),
 ("V30: a payment counts on the day of its TICK (INV-048)", "pays.append((ts // DAY, amt))", "pays.append(((ts + DAY // 24) // DAY, amt))"),
 ("V30: a payment stamped at 00:00 belongs to the day before (INV-048)", "pays.append((ts // DAY, amt))", "pays.append(((ts - 1) // DAY, amt))"),
 ("bit 1 of grace taken away by a late payment (SETTLE-102, INV-054)", "        if u.status != 1 or dom(d) != u.cycle_day or v >= p.C: return", "        if l.grace & 2 and v and s.st[a][v - 1].new_balance <= l.cycle_payments and s.st[a][v - 1].due_day < d: l.grace &= 1\n        if u.status != 1 or dom(d) != u.cycle_day or v >= p.C: return"),
]

if __name__ == "__main__":
    first, count = int(sys.argv[1]), int(sys.argv[2])
    src = open(model_a.__file__, encoding="utf8").read()
    src = src.replace("                if p.R >= 4: u.rate = int.from_bytes(rec[66:68], 'little')   # AUTH-055\n",
                      "                if p.R >= 4: u.rate = int.from_bytes(rec[66:68], 'little')   # AUTH-055\n                s.__dict__.setdefault('opened', {})[dom_ - 1] = ts // DAY\n")
    st = [streams.make(s) for s in range(first, first + count)]
    st = [s for s in st if s["params"]["R"] >= 4]
    shown = 0
    for name, a, b in [("none (control)", "", "")] + M:
        assert not a or src.count(a) == 1, (name, src.count(a))
        mod = types.ModuleType("model_a_misread"); exec(compile(src.replace(a, b) if a else src, name, "exec"), mod.__dict__)
        compare.model_a = mod; hits, by, why = 0, 0, ""
        for s in st:
            try: compare.run(s)
            except compare.Diff as e: hits += 1; by += "checker" in str(e); why = why or "seed %d: %s" % (s["seed"], e)
        shown += bool(hits) and bool(a)
        print("%4d of %d streams (%d by a checker)  %s  %s" % (hits, len(st), by, name, why[:110]), flush=True)
    print("misreadings planted %d, exposed %d" % (len(M), shown))
