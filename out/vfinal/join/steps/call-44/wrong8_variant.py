"""wrong8_variant.py: two copies of model A that test the two explanations of WRONG8.md.  They are tests of an explanation, not cures:
neither was played on the examples of the documents or on the plants.

FLOOR   the sums that a return forms anew on a disputed account take purchases(d) of each day at least 0 (the words of PAY-219;
        PAY-142 and PAY-144 have no such bound, and PAY-200 lowers purchases(d) 'also below 0').
BEGUN   PAY-201 as PAY-211 reads 'began charged' for the running cycle: its claims are judged again also where LEDGER.grace bit 0
        before the step differs from G(v - 1, v) after it (the built models ask only whether a full-balance test has another end).
BOTH    the two together.

python3 wrong8_variant.py            the eight seeds, cut down and as drawn, judged (ret44.judge) for the built model and the three copies
python3 wrong8_variant.py others     the same for the other seeds of ret-15-0 to -5 that are not 'same' (as drawn; built and BOTH)
python3 wrong8_variant.py one SEED   one seed as drawn, the built model and each copy
JOINED set; run through light.sh."""
import os
import re
import sys
sys.dont_write_bytecode = True
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import ret44
from ret44 import joined_a

A = ("                q += sum(on(d, 'purchases') if d <= z.due_day else max(0, on(d, 'balance')) for d in days)\n"
     "            else:\n"
     "                q = 0 if k < v else sum(on(d, 'purchases') for d in days)\n"
     "            q = max(0, q)",
     "                q += sum(max(0, on(d, 'purchases')) if d <= z.due_day else max(0, on(d, 'balance')) for d in days)\n"
     "            else:\n"
     "                q = 0 if k < v else sum(max(0, on(d, 'purchases')) for d in days)\n"
     "            q = max(0, q)")
B1 = ("        had_failed = [k > 0 and bool(book.mark(k, k)) for k in range(v + 1)]",
      "        had_failed = [k > 0 and bool(book.mark(k, k)) for k in range(v + 1)]\n        ran = bool(led.grace & 1)")
B2 = ('if (other or turned) and since <= r and DISPUTED', 'if (other or turned or k == v and ran != bool(began)) and since <= r and DISPUTED')
FLOOR, BEGUN, BOTH = ret44.variant(A), ret44.variant(B1, B2), ret44.variant(A, B1, B2)
EIGHT = (4411504, 4412027, 4412863, 4413055, 4410389, 4410982, 4413124, 4413582)

if __name__ == '__main__':
    import wrong8_trace
    if sys.argv[1:2] == ['one']:                            # one seed as drawn, each copy by itself
        par, recs, _ = ret44.draw(int(sys.argv[2]))
        for name, make in (('built', joined_a.Model), ('FLOOR', FLOOR), ('BEGUN', BEGUN), ('BOTH', BOTH)):
            print('seed %s as drawn %s %s %d' % (sys.argv[2], name, *ret44.judge(par, recs, make)[:2]), flush=True)
    elif sys.argv[1:] == ['others']:
        seeds = []
        for n in range(6):
            p = os.path.expanduser('~/projects/cy-scratch/call44.KPMH/out/ret-15-%d.txt' % n)
            seeds += [int(m.group(1)) for m in re.finditer(r'^seed (\d+) ', open(p).read(), re.M)] if os.path.exists(p) else []
        for seed in [s for s in seeds if s not in EIGHT]:
            par, recs, _ = ret44.draw(seed)
            got = [(name, *ret44.judge(par, recs, make)[:2]) for name, make in (('built', joined_a.Model), ('BOTH', BOTH))]
            print('seed %d as drawn | %s' % (seed, ' | '.join('%s %s %d' % g for g in got)), flush=True)
    else:
        for seed in EIGHT:
            for full in (False, True):
                par, told = wrong8_trace.records(seed, full)
                recs = [x for _, _, x in told]
                got = [(name, *ret44.judge(par, recs, make)[:2]) for name, make in (('built', joined_a.Model), ('FLOOR', FLOOR), ('BEGUN', BEGUN), ('BOTH', BOTH))]
                print('seed %d %s | %s' % (seed, 'as drawn' if full else 'cut down', ' | '.join('%s %s %d' % g for g in got)), flush=True)
