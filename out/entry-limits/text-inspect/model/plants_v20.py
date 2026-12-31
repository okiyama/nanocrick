#!/usr/bin/env python3
"""plants_v20.py AUTHORDIR text|models: errors of the inspector's own, one at a time.
text: a changed sentence, judged by the author's entry_docs.py (lines, facts, mutants) and by the examples where the examples are changed.
models: a changed line of entry_a.py, judged by the 35 examples and, where these are silent, by the first 60 streams against model B."""
import sys, re, contextlib, io
sys.path.insert(0, sys.argv[1])
import entry_check as c, entry_a, entry_streams as streams
def variant(pairs):
    src = open(entry_a.__file__, encoding='utf-8').read()
    for a, b in pairs:
        assert src.count(a) == 1, (a, src.count(a)); src = src.replace(a, b)
    mod = type(sys)('planted_a'); mod.__file__ = entry_a.__file__; sys.modules['planted_a'] = mod
    exec(compile(src, 'planted_a', 'exec'), mod.__dict__); return mod
MODELS = [
 ('the next number itself is refused too', ('n < s.network_next or', 'n <= s.network_next and s.network_next or')),
 ('a request with 11 does not move network_next', ('        s.network_next = max(s.network_next, n + 1)\n        s.window_next', '        if code != 11:\n            s.network_next = max(s.network_next, n + 1)\n        s.window_next')),
 ('a request with 11 does not move window_next', ('        s.window_next = max(s.window_next, n + 1)\n', '        if code != 11:\n            s.window_next = max(s.window_next, n + 1)\n')),
 ('11 ends a single-use card', ('        s.decision_log |= code << 4 * i\n', '        s.decision_log |= code << 4 * i\n        if code == 11 and c == CARD and kind in (SINGLE, SINGLE_LOCKED):\n            s.card_word = word(kind, ENDED, month, lock)\n')),
 ('a repeated record leg sets the mark', ("did == 'applied' and self.cls", "not did.startswith('dead') and self.cls")),
 ('hold and posting are held at the stops apart', ('self.sum, self.held = hold - s.hold - (s.posted - posted), s.hold', 'self.held, self.sum = s.hold, hold - s.hold\n        if self.R >= 20 and s.presentation & MARK and self.sum:\n            self.move(self.closing, self.sum)\n        self.sum = -(s.posted - posted)')),
 ('the lowest value is one higher', ('LOWEST, min(MOST', 'LOWEST + 1, min(MOST')),
 ('the highest value is one higher', ('min(MOST, s.card_left', 'min(MOST + 1, s.card_left')),
 ('a reusable card is whole again when a cycle closes', ('            self.auth(a).entry_points = 0\n', '            self.auth(a).entry_points = 0\n            self.auth(a).card_left = max(self.auth(a).card_left, 0)\n')),
 ('a refused presentation uses points', ('not late and proof == CLAIMED and not bad_token', 'not late and proof != 1 and not bad_token')),
 ('version 13 is accepted', ('10, 12, 20)', '10, 12, 13, 20)')),
 ('nothing moves for an approval that the network gave', ('if self.R >= 20 and s.presentation & MARK:\n            if s.state', 'if self.R >= 20 and s.presentation & MARK and s.response != 6:\n            if s.state')),
 ('nothing is taken for a charge whose request was never decided', ('if self.R >= 20 and s.presentation & MARK:\n            if s.state', 'if self.R >= 20 and s.presentation & MARK and s.response not in (0, 15):\n            if s.state')),
 ('a second charge takes nothing', ('self.sum, self.held = hold - s.hold - (s.posted - posted), s.hold', 'self.sum, self.held = hold - s.hold - (0 if posted else s.posted), s.hold')),
 ('the points of an unlogged request are not kept', ("        if i >= 16:\n            return 'unlogged'", "        if i >= 16:\n            s.entry_points = max(0, s.entry_points - cost(x)) if passed and proof == CLAIMED and routed and not late and self.POINTS else s.entry_points\n            return 'unlogged'")),
]
D, S, E = 'rules/entry-limits-design.md', 'rules/entry-limits-specs.md', 'rules/entry-limits-examples.md'
G, GS, W, WS, P, PS, R, Q = 'engine/engine-design.md', 'engine/engine-specs.md', 'world/world-design.md', 'world/world-specs.md', 'proof/proof-design.md', 'proof/proof-specs.md', 'rules/rules-design.md', 'decisions/entry-limits.md'
def line(i, a, b): return lambda t: re.sub(r'(?m)^(- \[.\] \*\*NC-GYM-CARD-%s\*\* .*?)%s' % (i, re.escape(a)), lambda m: m[1] + b, t, count=1)
def rep(a, b): return lambda t: t.replace(a, b, 1)
TEXT = [
 (S, 'ENTRY-007 refuses an amount at the ceiling', line('RULES-ENTRY-007', 'is greater than it', 'is at least it')),
 (S, 'ENTRY-009 refuses a sum equal to the points', line('RULES-ENTRY-009', 'is greater than `ENTRY_POINTS`', 'is at least `ENTRY_POINTS`')),
 (S, 'ENTRY-016 for an account that is not open', line('RULES-ENTRY-016', 'is 1 and', 'is 0 and')),
 (S, 'ENTRY-024 sets the points to 1', line('RULES-ENTRY-024', 'to 0.', 'to 1.')),
 (S, 'ENTRY-029 leaves the expiry rule out', line('RULES-ENTRY-029', ', the post rule or the expiry rule', ' or the post rule')),
 (S, 'ENTRY-032 another lowest value', line('RULES-ENTRY-032', '−2,147,483,648', '−2,147,483,647')),
 (S, 'ENTRY-032 the two orders exchanged', line('RULES-ENTRY-032', 'ascending', 'descending')),
 (S, 'ENTRY-002 no longer refuses points of 256', line('RULES-ENTRY-002', 'above 255', 'above 256')),
 (S, 'ENTRY-022 n for n + 1', line('RULES-ENTRY-022', '`n + 1`', '`n`')),
 (GS, 'OPS-141 note 8 for 7', line('ENGINE-OPS-141', 'to 7 where', 'to 8 where')),
 (G, 'the table of notes says 6 for the refusal', rep('| 7 | routed and in time, and the entry limits refuse it |', '| 6 | routed and in time, and the entry limits refuse it |')),
 (D, 'the request limit after the entry test in the table of section 4', lambda t: t.replace('| 6 | the request limit is used up | 5 | issuer |\n| 7 | **the entry test fails** | 11 | network |', '| 6 | **the entry test fails** | 11 | network |\n| 7 | the request limit is used up | 5 | issuer |')),
 (D, 'two rows of section 4 with their codes kept and their causes exchanged', lambda t: t.replace('| the account is not open | 3 |', '| the presentation is refused | 3 |').replace('| 5 | the presentation is refused | 8 |', '| 5 | the account is not open | 8 |')),
 (D, 'the map of section 16: 016 and 017 exchanged', rep('016 code 11, 017 a control', '017 code 11, 016 a control')),
 (D, 'VE1 allows 100,000,000', rep('The amount left is at most 99,999,999', 'The amount left is at most 100,000,000')),
 (R, 'byte 39 is no longer written at settlement', rep('| `entry_points` | I, S |', '| `entry_points` | I |')),
 (WS, 'WORLD-669 asks for a TICK that raises', line('WORLD-669', 'lowers', 'raises')),
 (WS, 'WORLD-653 swaps the entry modes', line('WORLD-653', '`entry_mode` 6 at a merchant that sells online and 3', '`entry_mode` 3 at a merchant that sells online and 6')),
 (PS, 'PROOF-1524 counts 5 cases', line('PROOF-1524', 'these 4 cases', 'these 5 cases')),
 (PS, 'PROOF-1505 runs hostile streams alone', line('PROOF-1505', '`presented` and `hostile-presented`', '`hostile-presented`')),
 (P, 'a mutant with another example', rep('| An amount at the ceiling is refused | E32 |', '| An amount at the ceiling is refused | E31 |')),
 (Q, 'the decision page: 52 times for 46', rep('takes 46 times', 'takes 52 times')),
 (Q, 'the decision page: 8,000 for 9,000', rep('They take 9,000,', 'They take 8,000,')),
 (W, 'the draw concern THEFT is missing from the prose list', rep('those of version 20', 'those of version 21')),
 (WS, 'WORLD-651 another number of requests', line('WORLD-651', '`hold_days = 2`', '`hold_days = 3`')),
]
if __name__ == '__main__':
    if sys.argv[2] == 'text':
        import entry_docs as docs
        d = docs.documents(); found = docs.facts(); worked = {c.titled(w): (n, s) for w, n, s in c.mutants()}
        def table(t):
            tab = docs.section(t[docs.P], '### 19.6 Mutants and allocations', '### 19.7').split('| Mutant | Caught by |')[1].split('\n\n')[0]
            rows = {k: (n, bool(m)) for k, n, m in re.findall(r'^\| (.*?) \| (E\d+)(\. The invariant checker misses it)? \|$', tab, re.M)}
            return [k for k in {**rows, **worked} if rows.get(k) != worked.get(k)]
        def says(t):
            with contextlib.redirect_stdout(io.StringIO()): return dict(lines=len(docs.lines(t)), facts=len(docs.told(t, found)), mutants=len(table(t)))
        print('unchanged', says(d), flush=True)
        for f, what, fn in TEXT:
            new = fn(d[f]); assert new != d[f], what
            got = {k: v for k, v in says({**d, f: new}).items() if v}
            print(f"{'noticed by ' + str(got) if got else 'NOT NOTICED'} | {f} | {what}", flush=True)
    else:
        cases = None
        for what, *pairs in MODELS:
            mod = variant(pairs); make = lambda q: mod.Model(**q)
            shown = [s.split('.')[0] for s in c.ex.sections() if c.ex.wrong(s, make)]
            hits = '-'
            if not shown:
                cases = cases or [(k, streams.make(k)) for k in range(60)]
                hits = [k for k, (q, recs) in cases if c.wrong(make, q, recs, c.state(c.played(c.new_b, q, recs)[0]))]
            print(what, '| examples', shown or 'NONE', '| streams', hits, flush=True)
