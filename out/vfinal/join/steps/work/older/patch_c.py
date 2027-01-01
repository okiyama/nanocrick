U='/tmp/claude-1000/s/932045526554/scratchpad/join/line13/gym/card-year/third-model/'
def edit(p,*pairs):
    t=open(U+p,encoding='utf-8').read()
    for a,b in pairs:
        assert t.count(a)==1,(p,t.count(a),a)
        t=t.replace(a,b)
    open(U+p,'w',encoding='utf-8').write(t)
p='approval-kinds/kinds_joined.py'
t=open(U+p,encoding='utf-8').read()
i=t.index('"""Version 13'); j=t.index('def chip(rec)')
t='''"""Version 13 beside every other version, on the two joined models (../joined/joined_a.py and joined_b.py).  Standard library only.

python3 kinds_joined.py     plays the 82 examples of approval-kinds-examples.md at versions 13, 17 and 20, each request with a chip,
                            J1 to J3 at their own version, and the examples of versions 12, 17, 20 and 21 with version 13 below them"""
import os
import re
import sys
HERE = os.path.dirname(os.path.abspath(__file__))
for d in ('approval-parts', 'joined', '', 'front-of-path'):
    sys.path.insert(0, os.path.join(HERE, '..', d) if d else HERE)
import joined_a as J
import joined_b
u, seal = J.u, J.seal


'''+t[j:]
def sub(a,b,n=1):
    global t
    assert t.count(a)==n,(t.count(a),a)
    t=t.replace(a,b)
sub('''    at = 13                                                 # the version that plays an example of version 13

    def __init__(self, par):
        par = {**par, 'R': self.at if par['R'] == 13 else par['R']}
''','''    def __init__(self, make, at, par):
        """at: the version that plays an example of version 13."""
        par = {**par, 'R': at if par['R'] == 13 else par['R']}
''')
sub("object.__setattr__(self, 'm', Model(**par))","object.__setattr__(self, 'm', make(par))")
sub("def beside(sec):","def with_chip(make, at=13):\n    return lambda par: Played(make, at, par)\n\n\ndef beside(sec, make):")
sub("    cases.Geometry = Model\n","")
sub("cases.Records(par), Model(**par), [], 0","cases.Records(par), make(par), [], 0")
i=t.index("def later(par):"); 
t=t[:i]+'''def main():
    import kinds_examples as own
    import joined_examples as pages
    bad = 0
    for which, module in ('A', J), ('B', joined_b):
        make = lambda par: module.Model(**par)
        own.REFUSED.append(module.Refused)
        for at in 13, 17, 20:
            played = [(s.split(':')[0], *own.example(s, with_chip(make, at))) for s in own.sections()]
            bad += sum(bool(e) for *_, e in played)
            print('model %s, version %d: %d examples, %d values' % (which, at, len(played), sum(n for _, n, _ in played)), *[(s, e[:2]) for s, _, e in played if e])
        text = open(own.EXAMPLES, encoding='utf-8').read()
        for sec in re.findall(r'^## (J\\d+:.*?)(?=^## |\\Z)', text, re.M | re.S):
            n, err = beside(sec, make)
            bad += bool(err)
            print('model', which, sec.split(':')[0], n, 'values', *err)
        got = pages.play('tokens-examples.md', lambda par: make({**par, 'R': 13 if par['R'] == 12 else par['R']}))
        bad += any(g[2] for g in got)
        print('model %s, tokens-examples.md at version 13: %d played, %d values' % (which, len(got), sum(g[1] for g in got)), *[(g[0], g[2][:2]) for g in got if g[2]])
    return bad


if __name__ == '__main__':
    sys.exit(bool(main()))
'''
open(U+p,'w',encoding='utf-8').write(t)

edit('joined/joined_examples.py',
("  entry-limits        `standin_count` is five bits of its byte\n","""  approval-kinds      each request reads the chip (../approval-kinds/kinds_joined.py)
  disputes            E61 has version 10 itself beside version 11
  disputes-refunds    its runs are those of ../disputes/disputes_refunds.py, and the joined model takes the place of the one there
  entry-limits        `standin_count` is five bits of its byte
"""),
("say of themselves","say of themselves") if False else ("'refunds', 'front-of-path', 'tokens',","'refunds', 'disputes', 'approval-kinds', 'front-of-path', 'tokens',"),
("import joined_a\nimport parts_a\n","import joined_a\nimport kinds_examples as kinds\nimport kinds_joined\nimport parts_a\n"),
("import numbers_examples as numbers\n","import numbers_examples as numbers\nimport disputes_refunds as beside\n"),
("def refunds_with_interest():\n",'''disputes = read_again('disputes_examples', 'disputes', [
    ("        old, new = play(make, par, recs, lives), play(make, {**par, 'R': 11, 'D': 8}, recs, [(11, None)])",
     "        old, new = play(make, {**par, 'R': 10}, recs, [(10, None)]), play(make, {**par, 'R': 11, 'D': 8}, recs, [(11, None)])")])


class Beside:
    """A joined model by the names that ../disputes/disputes_refunds.py has for its own."""

    def __init__(self, make, par):
        self.m = m = make(par)
        g = joined_a.Model(**par)
        self.A, self.P0, self.P1, self.Q0, self.L0, self.START_DAY, self.START_NS, self.dlq = g.A, g.P0, g.Q0, g.D0, g.L0, g.START_DAY, g.START_NS, m.dlq

    def push(self, r):
        self.m.push(chip(r))
        return 'tick' if r[22] == 0xFC else 'applied'

    def slot(self, h): return joined_a.Slot(self.m.t, h, 'REFUND')
    def ledger(self, a): return joined_a.Slot(self.m.t, self.L0 + a, 'LEDGER')
    def dispute(self, a, k): return joined_a.Slot(self.m.t, self.Q0 + k, 'DISPUTE')


class Asked:
    """What a statement asks for, by the model's own book."""

    def __init__(self, m, a):
        book = m.m.book(a)
        self.B, self.Q = (book.B, book.Q) if hasattr(book, 'B') else (lambda i, t: book.asks[t][i][0], lambda i, t: book.asks[t][i][1])


def beside_a_refund(sec, make):
    plain = beside.CASES, beside.Model, beside.Book
    beside.CASES = [c for c in plain[0] if c[0] == name(sec)]
    beside.Model, beside.Book = lambda **par: Beside(make, par), Asked
    try:
        return beside.cases()
    finally:
        beside.CASES, beside.Model, beside.Book = plain


def refund_pages():
    path = os.path.join(UP, '../../../docs/intent/gym/card-year/rules/disputes-refunds-examples.md')
    return [s for s in open(path, encoding='utf-8').read().split('\\n## ')[1:] if s.startswith('RD')]


def refunds_with_interest():
'''),
("    'tokens-examples.md': (12,","""    'disputes-examples.md': (11, disputes.sections, lambda s, make: disputes.example(s, chipped(make))),
    'disputes-refunds-examples.md': (11, refund_pages, beside_a_refund),
    'approval-kinds-examples.md': (13, kinds.sections, lambda s, make: kinds.example(s, kinds_joined.with_chip(make))),
    'tokens-examples.md': (12,"""),
("{'F': 0} if page.startswith(('front', 'tokens', 'stand-in-complete', 'entry', 'card')) else {}","{'F': 0, 'D': 0} if page.startswith(('front', 'tokens', 'stand-in-complete', 'entry', 'card', 'approval-kinds')) else {'F': 0} if page == 'disputes-examples.md' else {}"),
("entry.old.field = lambda","kinds.REFUSED.append(Refused)\nentry.old.field = lambda"),
("no refund number from version 10 on,","no place for a refund or a dispute from version 10 on,"),
)
edit('joined/joined_check.py',
("python3 joined_check.py cases       ","python3 joined_check.py later               the examples of versions 11 and 13 at every later version up to 20, on both models\npython3 joined_check.py cases       "),
("def cases():\n",'''def later():
    """What versions 11 and 13 say beside the versions that came after them."""
    ok = True
    for name, versions in (('disputes-examples.md', (12, 13, 17, 20)), ('disputes-refunds-examples.md', (12, 13, 17, 20)), ('approval-kinds-examples.md', (17, 20))):
        own = ex.PAGES[name][0]
        for R in versions:
            for model, make in MODELS.items():
                got = ex.play(name, lambda par: make({**par, 'R': R if par['R'] == own else par['R']}))
                bad = [g for g in got if g[2]]
                ok &= not bad
                print('%-30s at version %d, model %s: %d of %d, %d values' % (name, R, model, len(got) - len(bad), len(got), sum(g[1] for g in got)), *bad[:2], flush=True)
    return ok


def cases():
'''),
("    p = {'F': 0, **{n: 0","    p = {'F': 0, 'D': 0, **{n: 0"),
("{'examples': examples, 'cases'","{'examples': examples, 'later': later, 'cases'"),
)
edit('joined/joined_vectors.py',("else {'F': 0, **par}","else {'F': 0, 'D': 0, **par}"),("no place for refunds,","no place for refunds or disputes,"))
edit('joined/joined_cases.py',("RUN = dict(A=2, START_DAY=21_184, N=4, I=4, F=0,","RUN = dict(A=2, START_DAY=21_184, N=4, I=4, F=0, D=0,"))

edit('joined/joined_kills.py',("and n != 'F'}","and n not in ('F', 'D', 'ESTIMATE_DAYS', 'ESTIMATE_LIFE_DAYS')}"))
edit('joined/joined_examples.py',
("                for old, new in (('| `category_code` 8 | dead","                for old, new in (('| amount 0 | dead letter, reason 11 |', '| amount 0 | dropped |'),      # \"What version 13 adds\"\n                                 ('| `category_code` 8 | dead"),
("    assert [row[2].split(':')[0]","    assert 'The one of S42, 1 Jan 09:30, is dropped' in complete.text().split('**What version 13 adds.**')[1]\n    assert [row[2].split(':')[0]"),
("S42 with the two records that are accepted there.","S42 with the three records that are accepted there."))
m='joined/joined_misread.py'
t=open(U+m,encoding='utf-8').read()
def one(a,b):
    global t
    assert t.count(a)==1,(t.count(a),a)
    t=t.replace(a,b)
one("('s.state = CLEARED if s.state == PENDING else s.state', 's.state = CLEARED if s.state == PENDING and s.response != 6 else s.state')",
    "('else AFTER_END\\n            s.state = CLEARED if s.state == PENDING else s.state', 'else AFTER_END\\n            s.state = CLEARED if s.state == PENDING and s.response != 6 else s.state')")
one("('and not s.flags & NO_APPROVAL and s.posted', 'and s.posted')","('REVERSED) and not s.flags & NO_APPROVAL and s.posted', 'REVERSED) and s.posted')")
one("('else AFTER_END\\n', 'else 0 if s.flags & NO_APPROVAL else AFTER_END\\n')","('DECLINED) else AFTER_END\\n', 'DECLINED) else 0 if s.flags & NO_APPROVAL else AFTER_END\\n')")
one("('u = 0 if self.S == (d + 1) * DAY_NS else self.fresh_money[a]', 'u = 0')","(U_OF_A_DAY, '            u = 0' + U_OF_A_DAY[-5:])")
one("('u = 0 if self.S == (d + 1) * DAY_NS else self.fresh_money[a]', 'u = self.fresh_money[a]')","(U_OF_A_DAY, '            u = self.fresh_money[a]' + U_OF_A_DAY[-5:])")
t=t.replace("' + U_OF_A_DAY[-5:]","\\n            owed = led.posted_balance if'")
one("REST = 'rest","U_OF_A_DAY = '            u = 0 if self.S == (d + 1) * DAY_NS else self.fresh_money[a]\\n            owed = led.posted_balance if'\nREST = 'rest")
one("('led.cycle_purchases - sum(r.new_part', 'led.cycle_purchases - sum(r.refund_amount')","('else led.cycle_purchases - sum(r.new_part', 'else led.cycle_purchases - sum(r.refund_amount')")
one("('b // 100 + t.late_fee + i', 'b // 100 + t.late_fee')","('if kept is None else kept) + i', 'if kept is None else kept)')")
one("('if self.R >= 20 and s.presentation & MARK: ', 'if self.R >= 20 and s.presentation & MARK and not (was == OPEN and s.state == EXPIRED): ')",
    "(GIVES_BACK, GIVES_BACK[:-1] + ' and not (s.state == EXPIRED and s.settled_s == self.now and s.clearing_s != self.now):')")
one("('if self.R >= 20 and s.presentation & MARK: ', 'if self.R >= 20 and s.presentation & MARK and not (s.legs & BACK and s.state in (OPEN, REVERSED)): ')",
    "(GIVES_BACK, GIVES_BACK[:-1] + ' and not (s.legs & BACK and s.state in (OPEN, REVERSED)):')")
one("LIMITED = 'f.limited","GIVES_BACK = 'for s in every:\\n                if s.presentation & MARK:'\nLIMITED = 'f.limited")
one("SLOW = ['%s-examples.md' % p for p in ('front-of-path',","SLOW = ['%s-examples.md' % p for p in ('disputes-refunds', 'front-of-path',")
one("'interest', 'mid-year-rule')]","'interest', 'mid-year-rule', 'approval-kinds', 'disputes')]")
one("    case      joined_cases.py and joined_hand.py\n","    case      joined_cases.py, joined_hand.py and the examples of versions-together-examples.md\n")
one("{**joined_cases.CASES, **joined_hand.CASES}","{**joined_cases.CASES, **joined_hand.CASES, **joined_rows.cases()}")
one("import joined_hand\n","import joined_hand\nimport joined_rows\n")
open(U+m,'w',encoding='utf-8').write(t)
