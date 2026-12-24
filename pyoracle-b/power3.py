#!/usr/bin/env python3
"""power3.py SEEDS: wrong readings of version 3; which of the first SEEDS streams (and of F0 to F20) tell each apart."""
import sys, glob, types
import rand3
src = open('oracle.py').read()
V = {
 'look back 5': ('LOOK_BACK = 6 ', 'LOOK_BACK = 5 '), 'look back 7': ('LOOK_BACK = 6 ', 'LOOK_BACK = 7 '),
 'no bound at 0': ('range(max(0, v - LOOK_BACK), v)', 'range(v - LOOK_BACK, v)'),
 'by marks': ("STATEMENT['late_fee'])\n                          for", "STATEMENT['flags'])\n                          for"),
 'only full first fee counts': ("any(rd(t, self.statement(a, j), STATEMENT['late_fee'])", "any(rd(t, self.statement(a, j), STATEMENT['late_fee']) == self.fees[0]"),
 'no cap': ("fee = min(self.fees[earlier], rd(t, self.statement(a, v - 1), STATEMENT['minimum_due']))", "fee = self.fees[earlier]"),
 'cap by unpaid part': ("rd(t, self.statement(a, v - 1), STATEMENT['minimum_due']))\n            wr", "rd(t, self.statement(a, v - 1), STATEMENT['minimum_due']) - rd(t, book, LEDGER['cycle_payments']))\n            wr"),
 'fee not in minimum': ('b // 100 + fee)', 'b // 100)'), 'fee on top of 2500': ('max(MINIMUM_FLOOR, b // 100 + fee)', 'max(MINIMUM_FLOOR, b // 100) + fee'),
 '(b + fee) / 100': ('b // 100 + fee)', '(b + fee) // 100)'),
 'open to buy stale': ('charged.union(accounts)', 'accounts'), 'fee also a purchase': ("add(t, book, LEDGER['posted_balance'], fee)", "add(t, book, LEDGER['posted_balance'], fee); add(t, book, LEDGER['cycle_purchases'], fee)"),
 'fee not cleared at close': ("after['cycle_late_fee'] = 0", 'pass'), 'day: tests after closes (equal)': (None, None), 'step: all tests before closes': (0, 0),
 'balance not raised': ("add(t, book, LEDGER['posted_balance'], fee)", 'pass'),
 'first always': ('self.fees[earlier]', 'self.fees[0]'), 'repeat for ever': ('range(max(0, v - LOOK_BACK), v)', 'range(v)'),
 'mark only with a fee': ("            wr(t, book, LEDGER['cycle_late_fee'], fee)", "            wr(t, book, LEDGER['cycle_late_fee'], fee)\n            if not fee: wr(t, book, LEDGER['past_due'], 0)"),
 'version 2': ('self.R >= 3', 'self.R >= 4'),
}
a = "                failed = self.pass_due_tests(d)\n                if self.R >= 3:\n                    self.pass_late_fees(failed)\n                    charged.update(failed)\n            self.pass_cycle_closes(d, end)\n"
assert a in src
def load(text):
    m = types.ModuleType('v'); exec(compile(text, 'v', 'exec'), m.__dict__); return m
def run(mod, p, fees):
    m = mod.Model(p['A'], p['start_day'], p['days'], p['N'], p['I'], 3, 99, False, *fees)
    try: out = [m.push(r) for r in p['records']]
    except Exception as e: return repr(e)
    return bytes(m.table), out
streams = [rand3.generate(s)[:2] for s in range(1, int(sys.argv[1]) + 1)]
base = load(src); truth = [run(base, *s) for s in streams]
for name, (x, y) in V.items():
    if len(sys.argv) > 2 and sys.argv[2] not in name: continue
    if x is None:
        text = src.replace(a, a.replace('            self.pass_cycle_closes(d, end)\n', '')).replace("        for d in range(first, end):\n            if self.R >= 2:", "        for d in range(first, end):\n            self.pass_cycle_closes(d, end)\n            if self.R >= 2:")
    elif x == 0:
        text = src.replace(a, a.replace('            self.pass_cycle_closes(d, end)\n', '        for d in range(first, end):\n            self.pass_cycle_closes(d, end)\n'))
    else:
        assert x in src, name; text = src.replace(x, y)
    v = load(text)
    hit = [i + 1 for i, s in enumerate(streams) if run(v, *s) != truth[i]]
    print(f'{name:<34}{len(hit):4} of {len(streams)}  first seed {hit[0] if hit else None}')
