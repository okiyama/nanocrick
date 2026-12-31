"""My own errors in the author's model A, in the examples and in the prose: which of the author's checks notices each. Works on a scratch copy."""
import sys, os, subprocess, re
ROOT = '/tmp/claude-1000/s/932045526554/scratchpad/st-inspect-0Hic/plants'; assert os.path.isdir(ROOT)
ST = ROOT + '/gym/card-year/third-model/statement'; DOC = ROOT + '/docs/intent/gym/card-year/'
A = [ # model A
 ("repeat looks at five statements", "kept[max(0, c - 5):c + 1]", "kept[max(0, c - 4):c + 1]"),
 ("a waiver on the due day itself lowers the test... not", "pg[k - 1].waived_day <= by_test", "pg[k - 1].waived_day < by_test"),
 ("a correction applies on its due day", "z.due_day < day:", "z.due_day <= day:"),
 ("the bound looks one place back only", "for k in range(j + 1))", "for k in range(max(0, j - 1), j + 1))"),
 ("the bound counts the statement's own interest", "sum(got.interest[k + 1:])", "sum(got.interest[k:])"),
 ("a balance paid to the cent loses grace", "        if unpaid > 0:\n", "        if unpaid >= 0:\n"),
 ("no mark when the fee is 0", "            led.past_due = 1\n            amount = self.REPEAT if any(got.kept[max(0, v - 6):v]) else self.FIRST\n", "            amount = self.REPEAT if any(got.kept[max(0, v - 6):v]) else self.FIRST\n            led.past_due = 1 if amount else 0\n"),
 ("the unpaid part is charged from the closing day", "unpaid * (z.due_day + 1 - z.cut_day)", "unpaid * (z.due_day + 1 - z.closing_day)"),
 ("36 months from 43 months on", "n < 42", "n < 43"),
 ("the estimate stops at 1,199", "LONGEST = 1_200", "LONGEST = 1_199"),
 ("the month's payment is not capped", "min(MAX, max(2_500, b // 100 + i))", "max(2_500, b // 100 + i)"),
 ("a credit before the first day is refused", "self.OPEN_NS <= u(r, 8, 8)", "self.START_NS <= u(r, 8, 8)"),
 ("a purchase at the cut's midnight goes to the next page", "low < when <= high", "low <= when < high"),
 ("a credit of the closing day stands on two pages", "start < day <= t.closing_day", "start <= day <= t.closing_day"),
 ("an open approval is listed", "if q.posted and q.state != 1 and", "if q.posted and"),
 ("the minimum keeps a waived fee", "if c and not self.page(a, c - 1).waived_day:", "if c:"),
 ("a credit on the closing day is not in the balance", "on(p.corrected_day, p.fees_back) * (p.corrected_day <= st[c].closing_day)", "on(p.corrected_day, p.fees_back) * (p.corrected_day < st[c].closing_day)"),
 ("credits come before the window's payments", "            x = self.window(led)\n", "            self.give_back(a, first)\n            x = self.window(led)\n"),
 ("counts as missed by the printed minimum", "self.page(a, c).counted < self.judge(a).required[c]", "self.page(a, c).counted < self.statement(a, c).minimum_due"),
 ("a waived fee is subtracted twice", "got.fee[c + 1] if pg[c].waived_day else", "got.kept[c + 1] if pg[c].waived_day else"),
 ("years round from five months on", "(n + 6) // 12", "(n + 7) // 12"),
 ("the interest day is the correction's", "                    g.interest_day = day\n", "                    g.interest_day = g.corrected_day or day\n"),
 ("counted is cut to what was asked", "g.counted = led.cycle_payments", "g.counted = min(led.cycle_payments, max(0, z.new_balance))"),
 ("a saving is left out when 0", "max(0, g.months_cost - 36 * g.payment_36) if g.notice == FULL else None", "(max(0, g.months_cost - 36 * g.payment_36) or None) if g.notice == FULL else None"),
]
X = [ # texts: file, what, old, new
 ('rules/statement-examples.md', "J1: 'corrected' becomes 'met'", None, lambda s: sub1(s, '## J1:', '| corrected |', '| met |')),
 ('rules/statement-examples.md', "J39's title says before the due day", None, lambda s: s.replace('the same, corrected after the due day', 'the same, corrected before the due day', 1)),
 ('rules/statement-examples.md', "J1's title says three days late", None, lambda s: s.replace('credited two days late', 'credited three days late', 1)),
 ('rules/statement-examples.md', "J25's record is a correction", None, lambda s: sub1(s, '## J25:', 'Credits: waiver', 'Credits: correction')),
 ('rules/statement-examples.md', "J39: a sum of three digits in the prose", None, lambda s: s.replace('888', '887')),
 ('rules/statement-examples.md', "J58: reason 11 becomes 10 in one row", None, lambda s: sub1(s, '## J58:', 'dead letter, 11', 'dead letter, 10')),
 ('rules/statement-design.md', "§6.4: J5 leaves 1,079", None, lambda s: s.replace('| 9,042 | 1,078,', '| 9,042 | 1,079,', 1)),
 ('rules/statement-design.md', "§8: at most 1,165 months", None, lambda s: s.replace('1,155 months', '1,165 months', 1)),
 ('rules/statement-design.md', "§9 page of S2: Total fees $26.00", None, lambda s: s.replace('Total fees for this period    $25.00', 'Total fees for this period    $26.00', 1)),
 ('rules/statement-design.md', "§8 table: notice 1 from 41 months", None, lambda s: s.replace('| 1 | 42 months or more', '| 1 | 41 months or more', 1)),
 ('rules/statement-design.md', "§7.3: a repeat within seven cycles", None, lambda s: s.replace('A fee in the next six cycles', 'A fee in the next seven cycles', 1)),
 ('rules/statement-design.md', "§4: counted at byte 40", None, lambda s: re.sub(r'(\| *)32(.{0,30}counted)', r'\g<1>40\2', s, count=1)),
 ('rules/statement-specs.md', "PAGE-053: v − 6", None, lambda s: s.replace('max(0, v − 7)', 'max(0, v − 6)', 1)),
 ('rules/statement-specs.md', "PAGE-069: at least 41", None, lambda s: s.replace('is at least 42', 'is at least 41', 1)),
 ('rules/statement-specs.md', "PAGE-034: c > k", None, lambda s: s.replace('`page(a, c)` with `c >= k`, as they stand', '`page(a, c)` with `c > k`, as they stand', 1)),
 ('rules/statement-specs.md', "PAGE-071: 22,016", None, lambda s: s.replace('(2, 9, 22,015, 0)', '(2, 9, 22,016, 0)', 1)),
 ('rules/statement-specs.md', "PAGE-023: another CRC", None, lambda s: s.replace('0x688C2B2B', '0x688C2B2C', 1)),
 ('proof/proof-design.md', "§19.7: mutant caught by J60 said J59", None, lambda s: s.replace('| A fee above its ceiling starts | J60 |', '| A fee above its ceiling starts | J59 |', 1)),
 ('engine/engine-design.md', "§13: bytes 32..56", None, lambda s: s.replace('`30..56`', '`32..56`', 1)),
 ('world/world-specs.md', "WORLD-626: 3 + below(23)", None, lambda s: re.sub(r'(WORLD-626\*\*.*?)4 \+ below\(23\)', r'\g<1>3 + below(23)', s, count=1)),
]
def sub1(s, head, a, b): i = s.index(head); j = s.index(a, i); return s[:j] + b + s[j + len(a):]
def run(*c, t=900):
    p = subprocess.run(['nice', '-n', '15', sys.executable, '-B', *c], cwd=ST, capture_output=True, text=True, timeout=t); return p.returncode, (p.stdout + p.stderr)
HELP = '''
import sys; sys.argv = ['x']; import statement_check as c, statement_examples as ex
bad = [s.split(':')[0] for s in ex.sections() if (lambda r: r[1])(guard(lambda: ex.example(s, c.new_a)))]
'''
CODE = '''
import sys, collections; import statement_check as c, statement_examples as ex, statement_streams as st
hit = []
for s in ex.sections():
    try:
        if ex.example(s, c.new_a)[1]: hit.append(s.split(':')[0])
    except Exception as e: hit.append(s.split(':')[0] + '!')
print('examples', len(hit), hit[:4])
n = 0; inv = collections.Counter()
import importlib, statement_streams
sys.path.insert(0, %r)
from gen import make
for seed in range(60, 72):
    d, recs = make(seed)
    try: n += c.trace(c.new_a(d), recs) != c.trace(c.new_b(d), recs)
    except Exception as e: n += 1
print('streams', n, 'of 12')
''' % os.path.dirname(os.path.abspath(__file__))
def models():
    skip = int(sys.argv[2]) if len(sys.argv) > 2 else 0
    f = ST + '/statement_a.py'; src = open(f).read()
    for what, a, b in A[skip:]:
        assert src.count(a) >= 1, what; open(f, 'w').write(src.replace(a, b, 1))
        rc, out = run('-c', CODE); print('A |', what, '|', ' ; '.join(out.strip().split('\n')[-2:])[:260], flush=True)
    open(f, 'w').write(src)
def texts():
    for file, what, _, f in X:
        p = DOC + file; s = open(p).read(); t = f(s)
        if s == t: print('T | NOT PLANTED', what); continue
        open(p, 'w').write(t)
        try:
            r1, o1 = run('statement_check.py', 'examples') if 'examples' in file else (0, ''); r2, o2 = run('statement_prose.py')
            print('T |', file.split('/')[1], '|', what, '| examples', 'notice' if r1 else 'silent' if 'examples' in file else '-', '| prose', 'notice' if r2 else 'silent', '|', o2.strip().split('\n')[-1][:160] if r2 else '', flush=True)
        finally: open(p, 'w').write(s)
if __name__ == '__main__': {'models': models, 'texts': texts}[sys.argv[1]]()
