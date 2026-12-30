"""plants.py: errors of the inspector's own, planted in copies of the author's model A, of the examples and of the prose; which of the author's
checks notices each. Current directory: a copy of gym/card-year/third-model/disputes inside a copy of the tree."""
import sys, os, re, subprocess, collections
sys.path.insert(0, os.getcwd()); sys.dont_write_bytecode = True
import disputes_check as dc, disputes_a, disputes_examples as ex
SRC = open(disputes_a.__file__, encoding='utf-8').read()
MODEL = [
 ('a claim on the due day no longer counts', "self.day(d.opened_on) <= self.st[i].due_day", "self.day(d.opened_on) < self.st[i].due_day"),
 ('payments must exceed the smaller minimum', "self.paid(i) >= self.Q(i, t):", "self.paid(i) > self.Q(i, t):"),
 ('grace needs a payment above the smaller balance', "self.paid(i) >= self.B(i, t))", "self.paid(i) > self.B(i, t))"),
 ('seven statements back for a repeat', "range(max(0, i - 6), i)", "range(max(0, i - 7), i)"),
 ('five statements back for a repeat', "range(max(0, i - 6), i)", "range(max(0, i - 5), i)"),
 ('the claim day itself still costs', "last = min(last, self.day(d.opened_on) - 1)", "last = min(last, self.day(d.opened_on))"),
 ('the later fee is not lowered to a first fee', "return min(self.K(j, t), self.m.FIRST)", "return self.K(j, t)"),
 ('the regained days without the unpaid part', " + max(0, self.owed(j - 1, t)) * (z.cut_day - z.closing_day - 1)", ""),
 ('what comes back goes to the last credited dispute', "self.set_right(a, self.credited_now(a)[0], before", "self.set_right(a, self.credited_now(a)[-1], before"),
 ('a denied amount stays aside one day longer', "and d > self.statement(a, e.closed_cycle).due_day", "and d > self.statement(a, e.closed_cycle).due_day + 1"),
 ('claims in descending order', "        for d in ds:\n            if d.legs & CLAIM and", "        for d in ds[::-1]:\n            if d.legs & CLAIM and"),
 ('a posting on the cut day is not on the statement', "day <= self.statement(a, g).cut_day)", "day < self.statement(a, g).cut_day)"),
 ('IN_DISPUTE for any dispute opened in the cycle', "if any(e.state == OPENED for e in self.disputes(a)) else 0", "if any(e.state == OPENED or e.opened_on + self.START_DAY >= t.closing_day for e in self.disputes(a) if e.state) else 0"),
 ('a refused claim takes up an ended one', "        elif left <= 0:\n            d.state = NOTHING_LEFT\n", "        elif left <= 0:\n            d.state, d.marks = NOTHING_LEFT, AGAIN\n"),
]
def model():
    for what, old, new in MODEL:
        if SRC.count(old) != 1: print('CANNOT PLANT', what, SRC.count(old)); continue
        mod = type(sys)('mine11'); mod.__file__ = disputes_a.__file__; sys.modules['mine11'] = mod; exec(compile(SRC.replace(old, new), 'mine11', 'exec'), mod.__dict__)
        make = lambda d: mod.Model(**d); ex.RUNS.clear(); hit = []
        for s in ex.sections():
            try: bad = ex.example(s, make)[1]
            except Exception: bad = True
            if bad: hit.append(s.split(':')[0])
        n = 0; k = 0
        for c in dc.pool(24):
            if c[1]['R'] != 11: continue
            k += 1
            try: n += dc.life.differ(dc.new_b(c[1]), make(c[1]), c[2]) is not None
            except Exception: n += 1
        print('model  |', what, '| examples', len(hit), *hit[:6], '| streams', n, 'of', k, flush=True)
R = os.path.join(os.getcwd(), '..', '..', '..', '..', 'docs', 'intent', 'gym', 'card-year')
E, D, SP, DEC, RF, PR, W, EN = 'rules/disputes-examples.md', 'rules/disputes-design.md', 'rules/disputes-specs.md', 'decisions/disputes.md', 'rules/disputes-refunds-examples.md', 'proof/proof-design.md', 'world/world-design.md', 'engine/engine-design.md'
TEXT = [
 (E, "LEDGER at the end: `posted_balance` 0, `past_due` 1, `cycle_late_fee` 2,500", "LEDGER at the end: `posted_balance` 0, `past_due` 0, `cycle_late_fee` 2,500"),
 (E, "| 0 | 2 `CREDITED` | 100,000 | 100,000 | 2,500 | 0 | 26 Jan | 1 Apr | 28 Jan | 1 | 0 |", "| 0 | 2 `CREDITED` | 100,000 | 100,000 | 2,500 | 0 | 26 Jan | 2 Apr | 28 Jan | 1 | 0 |"),
 (E, "no more than that minimum. Without the purchase S0 asks for nothing: no fee is owed.", "no more than that minimum. Without the purchase S0 asks for nothing, and the fee is owed."),
 (E, "At 7,300, which is 73%, 500 cent-days cost one cent.", "At 7,300, which is 73%, 600 cent-days cost one cent."),
 (E, "S0 is cut on 2 January and due on 24 January", "S0 is cut on 2 January and due on 25 January"),
 (E, "late fees 3,000 (first) and 4,100 (repeat)", "late fees 3,000 (first) and 4,200 (repeat)"),
 (E, "| E17 to E19 | what is withheld of a fee while a dispute is open |", "| E17 to E19 | what is withheld of a fee after a dispute is denied |"),
 (D, "the same, but only 40,000 of the 50,000 paid", "the same, but only 45,000 of the 50,000 paid"),
 (D, "`110,000 × 31 = 3,410,000`, 6,820", "`110,000 × 31 = 3,410,000`, 6,920"),
 (D, "Six things follow. Each is in the cardholder's favour", "Six things follow. Each is in the issuer's favour"),
 (D, "| free, then charged | cannot happen: a credit never takes grace away |", "| free, then charged | happens when a credit takes grace away |"),
 (SP, "greater than `STATEMENT.cut_day` of `statement(a, g)` + 60", "greater than `STATEMENT.cut_day` of `statement(a, g)` + 90"),
 (SP, "set `resolve_on` to the lesser of `r + 90`", "set `resolve_on` to the greater of `r + 90`"),
 (SP, "`P(i) >= Q(i, t)`, and otherwise as the least of", "`P(i) > Q(i, t)`, and otherwise as the least of"),
 (SP, "with `max(0, i − 6) <= j <= i − 1`", "with `max(0, i − 5) <= j <= i − 1`"),
 (RF, "`100,000 × 23 + 102,500 × 8 = 3,120,000` cent-days, 6,240 of interest and a balance of 108,740", "`100,000 × 23 + 102,500 × 8 = 3,120,000` cent-days, 6,340 of interest and a balance of 108,840"),
 (PR, "so the suite has **56 dispute streams**", "so the suite has **55 dispute streams**"),
 (PR, "| right after the commit of epoch 33 | 33 |", "| right after the commit of epoch 34 | 34 |"),
 (PR, "that of S3 has `, credits 115046`", "that of S3 has `, credits 115406`"),
 (EN, "at most `122 × 122` of each kind", "at most `121 × 121` of each kind"),
 (EN, "| DISPUTE | `27..32`, `40..64` |", "| DISPUTE | `26..32`, `40..64` |"),
]
def text():
    for doc, old, new in TEXT:
        p = os.path.join(R, doc); keep = open(p, encoding='utf-8').read(); n = keep.count(old)
        if n != 1: print('CANNOT PLANT', doc, old[:60], n); continue
        try:
            open(p, 'w', encoding='utf-8').write(keep.replace(old, new)); said = []
            for name, cmd in (('examples', ['disputes_check.py', 'examples']), ('prose', ['disputes_prose.py']), ('world', ['disputes_world.py'])):
                if name == 'examples' and doc != E: continue
                if name == 'world' and doc != W: continue
                if subprocess.run([sys.executable, '-B', *cmd], capture_output=True).returncode: said.append(name)
        finally: open(p, 'w', encoding='utf-8').write(keep)
        print('text   |', doc.split('/')[1], '|', new[:95], '|', *(said or ['NOTHING']), flush=True)
{'model': model, 'text': text}[sys.argv[1]]()
