"""Plants one misreading at a time in model A and looks for the first stream on which model B differs: python3 misreadings.py COUNT.
Provisional: built on the draft's recommended option. Julian has not ruled."""
import sys, types
import compare, model_a, streams
SRC = open(model_a.__file__).read()
M = [
 ("a fee on a fee stays (each statement judged alone)", "gone = sum(s.K(a, j, i, memo) - s.L(a, i, j, t, memo) for j in range(i))", "gone = sum(s.K(a, j, i, memo) - s.L(a, i, j, i, memo) for j in range(i))"),
 ("a credited fee still makes a repeat", "any(s.K(a, j, t, memo) for j in range(max(0, i - 6), i))", "any(s.FP(a, j)[0] for j in range(max(0, i - 6), i))"),
 ("the window of the repeat is five statements", "range(max(0, i - 6), i))", "range(max(0, i - 5), i))"),
 ("the lower slot of several endings sees all credits", "                if q.state == 1 and q.legs & 2 and q.resolve_by >= last: s.end_verdict(a, q)", "                if q.state == 1 and q.legs & 2 and q.resolve_by >= last: s.end_verdict(a, q)\n            z = [q for q in s.disputes(a) if q.credited and q.closed_cycle == l.cycles_closed]\n            if len(z) > 1: z[0].fee_credited, z[-1].fee_credited = z[-1].fee_credited, z[0].fee_credited"),
 ("a payment after the verdict raises nothing", "            s.top_up(a) ", "            pass "),
 ("the raise goes to the highest slot", "if more: now[0].fee_credited", "if more: now[-1].fee_credited"),
 ("a fee already credited is withheld whole", "gone = sum(s.K(a, j, i, memo)", "gone = sum(s.FP(a, j)[0]"),
 ("a withheld fee stays in the fee term", "s.L(a, i, i - 1, t, memo) if i else 0)", "s.K(a, i - 1, t, memo) if i else 0)"),
 ("a fee before the notice is not withheld", "if any(s.touches(a, q, j) for q in C): return 0", "if False: return 0"),
 ("a repeat fee is withheld in no part", "return min(k, s.p.LATE_FEE_FIRST) if any", "return k if any"),
 ("a late payment lifts a fee that the credit left alone", "0 if q < s.Q(a, i, i, memo) and P >= q else", "0 if s.Y(a, i, t) and P >= q else"),
 ("the payment must exceed the smaller minimum", "and P >= q else", "and P > q else"),
 ("the statement's minimum keeps the credited fee", "s.K(a, c - 1, c) if p.R >= 4 and c else z.late_fee)", "z.late_fee)"),
 ("only open disputes count", "and (q.state == 1 or q.closed_cycle > c))", "and q.state == 1)"),
 ("a claim on the due day is too late to withhold", "q.opened_day <= s.st(a, c).due_day", "q.opened_day < s.st(a, c).due_day"),
 ("the cap is the statement's minimum_due", "need = s.req(a, v - 1) if p.R >= 4 else z.minimum_due", "need = z.minimum_due"),
 ("the lapse comes after the cycle close", "if q.state == 1 and q.resolve_by == d: s.end", "if q.state == 1 and q.resolve_by == d - 1: s.end"),
 ("no 90-day limit", "return min(r + 90, eday(", "return max(0, eday("),
 ("61 days for a claim", ".cut_day + 60: q.state = 9", ".cut_day + 61: q.state = 9"),
 ("an ended dispute does not block another", "for o in s.opened(a)): q.state = 8", "for o in s.opened(a) if o.state == 1): q.state = 8"),
]
if __name__ == "__main__":
    n = int(sys.argv[1]); sts = [streams.make(seed) for seed in range(n)]; caught = 0
    for name, a, b in M:
        assert SRC.count(a) == 1, (name, SRC.count(a))
        bad = types.ModuleType("planted"); exec(compile(SRC.replace(a, b), "planted", "exec"), bad.__dict__); first = None
        for st in sts:
            try: compare.run(st, judge=False, A=bad)
            except (compare.Diff, AssertionError, RecursionError, bad.struct.error): first = st["seed"]; break
        caught += first is not None; print("first seed %s: %s" % (first, name), flush=True)
    print(caught, "of", len(M), "misreadings exposed"); sys.exit(caught != len(M))
