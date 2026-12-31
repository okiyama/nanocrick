"""Errors of the inspector's own planted in the author's models, examples and prose, asked of the author's checks (in the scratch copy tree2).   plants_author.py models|examples|prose"""
import sys, os, re, io, contextlib, types, importlib
sys.dont_write_bytecode = True
HERE = os.path.dirname(os.path.abspath(__file__)); T = HERE + '/tree2/gym/card-year/third-model/payments'; DOC = HERE + '/tree2/docs/intent/gym/card-year/'; O = HERE + '/tree/docs/intent/gym/card-year/'
sys.path.insert(0, T); import pay_a, pay_b, pay_check as ck, pay_examples as ex, json
SRC = open(pay_a.__file__).read()
M = [
 ('a day is kept in 88 places, not 92', 'i = d % KEPT_DAYS', 'i = d % 88'),
 ('three statements are kept, not four', "f'{f}{c % KEPT_STATEMENTS}'", "f'{f}{c % 3}'"),
 ('a fee seven statements back still counts for the higher amount', 'range(max(0, v - 6), v)', 'range(max(0, v - 7), v)'),
 ('a fee six statements back no longer counts', 'range(max(0, v - 6), v)', 'range(max(0, v - 5), v)'),
 ('payments of one step are credited from the highest number down', 'for _, y in self.places(a):\n            if not y.legs & 1 or y.state:', 'for _, y in reversed(list(self.places(a))):\n            if not y.legs & 1 or y.state:'),
 ('payment and return of one step wait for the next step', 'back = sorted(back + self.take_back(a, first), key=lambda y: y[0])', 'back = sorted(back, key=lambda y: y[0])'),
 ('the day of the credit is the day of the step', 'y.state, y.credited_cycle, y.credited_day = CREDITED, v, f', 'y.state, y.credited_cycle, y.credited_day = CREDITED, v, self.S // DAY_NS'),
 ('the day of the return is the day of the step', 'y.returned_day = RETURNED, led.cycles_closed, f', 'y.returned_day = RETURNED, led.cycles_closed, self.S // DAY_NS'),
 ('a late part is in the kept purchases', "max(0, led.cycle_purchases - late)", "max(0, led.cycle_purchases)"),
 ('money is held by the balance before the holds expire', "owed = max(0, led.posted_balance + led.confirmed_holds)", "owed = max(0, led.posted_balance + led.confirmed_holds) if led.confirmed_holds == 0 else max(0, led.posted_balance)"),
 ('number PLACES - 1 is taken for the last place too', 'return self.take_payment(s, x, u(rec, 8, 8), m >= self.PLACES)', 'return self.take_payment(s, x, u(rec, 8, 8), m >= self.PLACES - 1)'),
 ('the refused sum stops at 32 bits', 's.refused_sum += x', 's.refused_sum = (s.refused_sum + x) & 0xFFFFFFFF'),
 ('the fee of a return bears interest from the credit on', 'led.posted_balance += fee', 'led.posted_balance += fee; led.interest_sum += fee if led.grace else 0'),
 ('a returned payment lowers the payments of the cycle when it is the last of the group', "led.returned_interest += added", "led.returned_interest += added; led.cycle_payments -= 0 if len(back) < 3 else back[-1].amount"),
]
def models():
    V = json.load(open(T + '/vectors.json'))['vectors']
    for name, old, new in M:
        assert SRC.count(old), name; mod = types.ModuleType('planted'); mod.__file__ = pay_a.__file__; exec(compile(SRC.replace(old, new), 'planted', 'exec'), mod.__dict__); make = lambda d: mod.Model(**d); hit = []; ex.RUNS.clear()
        for s in ex.sections():
            try: w = ex.example(s, make)[1]
            except Exception: w = True
            if w: hit.append(s.split(':')[0])
            if len(hit) >= 4: break
        ex.RUNS.clear(); vh = 0; vn = ''
        if not hit:
            for v in V:
                m = make(v['params'])
                try:
                    for r in v['records']: m.push(bytes.fromhex(r).ljust(128, b'\0'))
                    import hashlib; ok = hashlib.sha256(ck.table(m)).hexdigest() == v['table_sha256']
                except Exception: ok = False
                if not ok: vh += 1; vn = vn or v['name']
        print('MODEL', name, '| examples:', ' '.join(hit) or 'NONE', '' if hit else f'| vectors: {vh} {vn}', flush=True)
E_ = [
 ('the line of the days in P3 lost: a "After the TICK" line deleted', 'P3', r'\nAfter the TICK at [^\n]*', ''),
 ('a purchase in P1 one cent more', 'P1', r'(Purchases: )([\d,]+)', lambda m: m[1] + f"{int(m[2].replace(',', '')) + 1:,}"),
 ('the return in P1 an hour later', 'P1', r'(back \d+ \w+ )(\d\d)(:\d\d)', lambda m: m[1] + f'{int(m[2]) + 1:02d}' + m[3]),
 ('the return in P5 a day later', 'P5', r'(back )(\d+)( \w+)', lambda m: m[1] + str(int(m[2]) + 1) + m[3]),
 ('"before" for "after" in the words of P3', 'P3', r'\b(after|before)\b', lambda m: {'after': 'before', 'before': 'after'}[m[1]]),
 ('"not" lost in the words of P19', 'P19', r' not ', ' '),
 ('a row of the statements of P5 lost', 'P5', r'\n\| S2 [^\n]*', ''),
 ('columns "purchases" and "payments" exchanged in the head of P5', 'P5', r'\| `?purchases`? \| `?payments`? \|', '| payments | purchases |'),
]
def examples():
    F = DOC + 'rules/payments-examples.md'; orig = open(O + 'rules/payments-examples.md').read(); ex.EXAMPLES = F
    for name, k, old, new in E_:
        a = orig.index(f'\n## {k}:'); b = orig.find('\n## P', a + 5); sec = orig[a:b]; head, body = sec[:sec.index('\n', 1)], sec[sec.index('\n', 1):]; got, n = re.subn(old, new, body, count=1)
        if not n: print('EXAMPLE', name, '| no place'); continue
        open(F, 'w').write(orig[:a] + head + got + orig[b:]); res = []; ex.RUNS.clear()
        for make in (ck.new_a, ck.new_b):
            try: v, w = ex.example(next(s for s in ex.sections() if s.startswith(k + ':')), make); res.append((v if isinstance(v, int) else v, len(w)))
            except Exception as e: res.append(type(e).__name__)
        print('EXAMPLE', name, '| values compared, wrong:', res, flush=True)
    open(F, 'w').write(orig); ex.RUNS.clear()
P_ = [
 ('decision: 639 years become 693', 'decisions/payments.md', '639 end dearer', '693 end dearer'),
 ('decision: 2,708 becomes 2,780', 'decisions/payments.md', '2,708 in late fees', '2,780 in late fees'),
 ('design 7.3: 22,977 becomes 22,877', 'rules/payments-design.md', '| 22,977 | 63,771 |', '| 22,877 | 63,771 |'),
 ('design 17: 596 becomes 569', 'rules/payments-design.md', '| 596 | 165 | 0 |', '| 569 | 165 | 0 |'),
 ('design 4.4: held at byte 28', 'rules/payments-design.md', '| 32 | u32 | `held` |', '| 28 | u32 | `held` |'),
 ('design 4.2: slot formula with PLACES + 2', 'rules/payments-design.md', '`payment(a, m) = Y + a × (PLACES + 1) + m`', '`payment(a, m) = Y + a × (PLACES + 2) + m`'),
 ('HR-Y3 70 days', 'rules/payments-design.md', '60 days from the day of its credit, a constant', '70 days from the day of its credit, a constant'),
 ('design 6.3: accepted when <= 61', 'rules/payments-design.md', '`f − credited_day <= 60`', '`f − credited_day <= 61`'),
 ('PAY-077 the held money is added', 'rules/payments-specs.md', 'values at the end of the step) less the held money', 'values at the end of the step) plus the held money'),
 ('PAY-019 another checksum', 'rules/payments-specs.md', '0x5E2CCA07', '0x5E2CCA08'),
 ('PAY-060 in the cycle of the credit alone', 'rules/payments-specs.md', '`v − 1 <= c <= v`', '`c = v`'),
 ('engine: 27,123,287,671,232 one more', 'engine/engine-specs.md', '27,123,287,671,232', '27,123,287,671,233'),
 ('PROOF-1473: 33,796 becomes 33,797', 'proof/proof-specs.md', '`new_balance` 33,796', '`new_balance` 33,797'),
 ('proof 19.7: mutant caught by another example', 'proof/proof-design.md', '| The highest number carries the mark | P20 |', '| The highest number carries the mark | P1 |'),
 ('world 17.1: most days 5 becomes 6', 'world/world-design.md', '| `payment_return_days_max` | 5 |', '| `payment_return_days_max` | 6 |'),
 ('world 17.5: kind 73 breaks W11', 'world/world-design.md', 'One cent more, or one less at `MAX_AMOUNT` | none | W24 |', 'One cent more, or one less at `MAX_AMOUNT` | none | W11 |'),
 ('design 8.4: 1,189 becomes 1,198', 'rules/payments-design.md', '**1,189**', '**1,198**'),
 ('design 9.3: 100,000 owed after one bad payment becomes 150,000', 'rules/payments-design.md', '(P32: 100,000 owed', '(P32: 150,000 owed'),
]
def prose():
    import pay_prose as pp
    pp.breaks0 = pp.breaks; pp.breaks = lambda n, e: [] if n != 'the highest number carries the mark' else pp.breaks0(n, e); k = pp.kept(); pp.kept = lambda: k
    def go():
        o = io.StringIO()
        with contextlib.redirect_stdout(o): ok = pp.main()
        return ok, [l[:150] for l in o.getvalue().split('\n') if 'wrong' in l and not l.split('wrong ')[1].startswith('0')]
    print('unchanged', go())
    def load():
        r = lambda *p: open(DOC + '/'.join(p), encoding='utf-8').read(); pp.EXAMPLES, pp.DESIGN, pp.DECISION, pp.SPECS = r('rules/payments-examples.md'), r('rules/payments-design.md'), r('decisions/payments.md'), r('rules/payments-specs.md')
        P, W, E = (r(d + '/' + d + '-design.md') for d in ('proof', 'world', 'engine')); pp.PROOF_N, pp.WORLD_N, pp.ENGINE_N = P[P.index('\n## 19. '):P.index('\n## References')], W[W.index('\n## 17. '):], E[E.index('\n## 13. '):]
        pp.DOCS = {'examples': pp.EXAMPLES, 'design': pp.DESIGN, 'decision': pp.DECISION, 'specs': pp.SPECS, 'proof': pp.PROOF_N, 'world': pp.WORLD_N, 'engine': pp.ENGINE_N}
    for name, f, old, new in P_:
        t = open(O + f).read()
        if t.count(old) != 1: print('PROSE', name, '| place', t.count(old)); continue
        open(DOC + f, 'w').write(t.replace(old, new)); load()
        try: ok, w = go()
        except Exception as e: ok, w = False, [repr(e)[:120]]
        open(DOC + f, 'w').write(t); load(); print('PROSE', name, '|', 'NOT NOTICED' if ok else 'noticed: ' + '; '.join(w)[:200], flush=True)
globals()[sys.argv[1]]()
