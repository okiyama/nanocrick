"""Altered version 3 readings: how many of the first N rand3 streams tell each from the model, at some barrier."""
import sys, types, rand3, oracle as o
src = open('oracle.py').read()
M = [('five cycles back','max(0, v - 6)','max(0, v - 5)'), ('seven cycles back','max(0, v - 6)','max(0, v - 7)'),
 ('no bound at 0','for j in range(max(0, v - 6), v):\n            if self.statements[p.statement(a, j)].late_fee != 0:','for j in range(v - 6, v):\n            if getattr(self.statements.get(p.statement(a, j)), "late_fee", 0) != 0:'),
 ('repeat from the mark','.late_fee != 0:','.flags != 0:'), ('repeat only after a first fee','.late_fee != 0:','.late_fee == p.LATE_FEE_FIRST:'),
 ('cap is the unpaid part','min(amount, z.minimum_due)','min(amount, z.minimum_due - self.ledgers[a].cycle_payments)'), ('no cap','min(amount, z.minimum_due)','amount'),
 ('open to buy not lowered','in charged.union(a for a, _ in reached)','in [a for a, _ in reached]'), ('fee not in the minimum','minimum_payment(z.new_balance, z.late_fee)','minimum_payment(z.new_balance)'),
 ('fee on top of the greater','max(2_500, b // 100 + f)','max(2_500, b // 100) + f'), ('fee not cleared at the close','                l.cycle_late_fee = 0\n',''),
 ('fee counted as purchase','l.posted_balance += fee\n','l.posted_balance += fee; l.cycle_purchases += fee\n'), ('closes before due tests','charged |= self.due_tests(d)\n            self.cycle_closes(d, S // DAY_NS)','self.cycle_closes(d, S // DAY_NS)\n            charged |= self.due_tests(d)'),
 ('payment at the exact midnight met','l.cycle_payments < z.minimum_due','l.cycle_payments <= z.minimum_due'), ('fee before the credit of late payments','z.due_day == d and','z.due_day == d - 1 and')]
def run(mod, text, data):
    m = mod.Model(mod.read_params(text.encode())); t = bytearray(64*m.p.slot_count); h = []
    for i in range(0, len(data), 128):
        e, d, b = m.push(data[i:i+128])
        if e or d: h.append((e, d))
        if b: m.write_changes(t); h.append(hash(bytes(t)))
    return h
n = int(sys.argv[1]); S = [rand3.generate(s)[1::-1] for s in range(n)]; base = [run(o, *s) for s in S]
for name, a, b in M:
    assert src.count(a) == 1, name
    mod = types.ModuleType('m'); exec(compile(src.replace(a, b), 'm', 'exec'), mod.__dict__); k = 0
    for s, w in zip(S, base):
        try: k += run(mod, *s) != w
        except Exception: k += 1
    print(f'{k:4} of {n}  {name}')
