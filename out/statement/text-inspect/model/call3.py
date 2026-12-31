"""Call 3: what the disputes text's rule changes in J1..J68. a) payments up to the next cut count where a correction lowered what a test asked for;
b) the test of the full balance is judged again and gives grace back."""
import sys; sys.dont_write_bytecode = True
from stated_v22 import *
class Whole(Model):
    def judge(m, a, q=None, upto=None, plain=False):
        J = super().judge(a, q, upto)
        if plain or q is not None: return J
        cc = len(J); keep = {}
        for c in range(cc):                                              # counted of the lowered tests -> all payments of the cycle
            g = m.page(a, c); z = m.statement(a, c); l = m.ledger(a)
            if not m.tested(a, c) and not g.counted: continue
            whole = m.statement(a, c + 1).payments if c + 1 < cc else l.cycle_payments
            then = Model.judge(m, a, z.due_day)[c]
            if J[c][2] < then[2] and whole > g.counted: keep[c] = g.counted; g.counted = whole; J = super().judge(a, q, upto)
        for c, x in keep.items(): m.page(a, c).counted = x
        return J
rows = []; T = open(FILE).read()
for name, title, body in examples(T):
    mm = re.search(r'^Run: (.*)$', body, re.M)
    if not mm: continue
    n, bad, m = check(name, body); n2, bad2, w = check(name, body, cls=Whole); why = []
    if bad2: why.append('a) ' + str(len(bad2)) + ' values, e.g. ' + str(bad2[0][1:]))
    J = m.judge(0)
    for c in range(len(J)):
        z = m.statement(0, c)
        if not m.tested(0, c) or not any(m.page(0, j).corrected_day for j in range(len(J))): continue
        lost = (m.statement(0, c + 1).flags if c + 1 < len(J) else m.ledger(0).grace) >> 1 & 1; whole = m.statement(0, c + 1).payments if c + 1 < len(J) else m.ledger(0).cycle_payments
        g = m.page(0, c)
        if lost and (g.corrected_day or J[c][1] < z.new_balance):
            if whole >= J[c][1]: why.append(f'b) S{c} right balance {J[c][1]}, counted {g.counted}, payments of the cycle {whole}: grace comes back, rate {m.auth(0).rate}')
    if why: print(name, title[:70], *why, sep='\n    ')
