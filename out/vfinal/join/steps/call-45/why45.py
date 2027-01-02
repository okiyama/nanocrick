"""Call 45: why a claim is or is not judged again: the built model A with a line printed where PAY-201 decides.
python3 why45.py DRAW SEED R FEE   (JOINED the built models; through light.sh)"""
import sys
import m45

draw, seed, R, fee = sys.argv[1], *map(int, sys.argv[2:5])
par, recs, told = m45.DRAWS[draw](seed, R, fee)
OLD = "            for e in self.disputes(a):                      # PAY-201: opened while no interest ran, or not\n"
NEW = ("            print('   step day', f - self.START_DAY + 1, 'cycle', k, 'of', v, 'first..end', first - self.START_DAY + 1, end - self.START_DAY + 1, 'due', z and z.due_day - self.START_DAY + 1,"
       " 'began', bool(began), 'had', had_begun[k], 'turned', turned, 'fails', bool(fails), 'had', had_failed[k],"
       " 'claims (day, state, marks, stood)', [(e.opened_on + 1, e.state, e.marks, stood(self.START_DAY + e.opened_on)) for e in self.disputes(a) if e.state])\n")
M = m45.copy('a', [(OLD, OLD.replace('for e', 'for e') and NEW + OLD)])
m = M(**par)
for x in recs:
    m.push(x)
