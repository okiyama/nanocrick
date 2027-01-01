"""Step 18: the scripts of joined/.  usage: joined.py CLONE"""
import sys,os,shutil
H=os.path.dirname(os.path.abspath(__file__)); J=sys.argv[1]+'/gym/card-year/third-model/joined/'
def ed(f,*p):
    t=open(J+f,encoding='utf-8').read()
    for a,b in p:
        assert t.count(a)==1,(f,t.count(a),a[:100]); t=t.replace(a,b)
    open(J+f,'w',encoding='utf-8').write(t)
shutil.copy(H+'/new/joined_openings.py',J)
ed('joined_examples.py',("'credit-balance', 'payments', 'second-rate')]","'credit-balance', 'payments', 'second-rate', 'openings')]"))
t=open(J+'joined_examples.py',encoding='utf-8').read().split('\n')
i=next(i for i,l in enumerate(t) if l.startswith('complete.ADDED = set()')); t.insert(i+1,'openings.REFUSED, openings.GRACE = Refused, True')
i=next(i for i,l in enumerate(t) if l.startswith('import numbers_examples')) if any(l.startswith('import numbers_examples') for l in t) else next(i for i,l in enumerate(t) if 'rate_examples' in l and 'import' in l)
t.insert(i+1,'import openings_examples as openings')
i=next(i for i,l in enumerate(t) if l.startswith("    'second-rate-examples.md'")); t.insert(i+1,"    'account-openings-examples.md': (18, openings.sections, lambda s, make: openings.example(s, chipped(make))),")
open(J+'joined_examples.py','w',encoding='utf-8').write('\n'.join(t))
ed('joined_check.py',('at every later version up to 20','at every later version up to 20, and those of version 18 at 20'),
 ("(('disputes-examples.md', (12, 13, 14, 15, 16, 17, 20)), ('disputes-refunds-examples.md', (12, 13, 14, 15, 16, 17, 20)),","(('disputes-examples.md', (12, 13, 14, 15, 16, 17, 18, 20)), ('disputes-refunds-examples.md', (12, 13, 14, 15, 16, 17, 18, 20)),"),
 ("(14, 15, 16, 17, 20)), ('credit-balance-examples.md', (15, 16, 17, 20))","(14, 15, 16, 17, 18, 20)), ('credit-balance-examples.md', (15, 16, 17, 18, 20))"),
 ("('payments-examples.md', (16, 17, 20)), ('second-rate-examples.md', (17, 20))):","('payments-examples.md', (16, 17, 18, 20)), ('second-rate-examples.md', (17, 18, 20)),\n                           ('account-openings-examples.md', (20,))):"))
s=open(J+'joined_check.py',encoding='utf-8').read(); assert s.count("('stand-in-complete', 'payments')")==2
s=s.replace("('stand-in-complete', 'payments')","('stand-in-complete', 'payments', 'openings')"); open(J+'joined_check.py','w',encoding='utf-8').write(s)
ed('joined_check.py',('import pay_a, pay_streams\n','import pay_a, pay_streams\nimport openings_a, openings_streams\n'),
 ("    'card-numbers': (numbers_streams.make","    'openings': (openings_streams.make, openings_a, COUNTED + REFUNDS + INTEREST + PLACES + ['APPROVAL.presentation']),\n    'card-numbers': (numbers_streams.make"))
ed('joined_vectors.py',('The vectors.json of the six folders','The vectors.json of the folders'),("           'second-rate': ('rate_check', 80)}","           'second-rate': ('rate_check', 80), 'openings': ('openings_check', 120)}"),
 ("if par['R'] >= 15 and folder != 'second-rate':","if par['R'] >= 15 and folder not in ('second-rate', 'openings'):"),
 ("def whole(g):",'''def openings(c):
    """The examples of the page that are one run of at most 100 days, streams of joined_openings.py and streams of the folder's generators, those of version 18 alone."""
    import joined_openings
    pages = ((s.split(':')[0], *got[:2]) for s in c.ex.sections() if (got := c.ex.records(s)) and len(got[2]) < 2 and got[0]['DAYS'] < 100 and got[0]['R'] >= 17)
    drawn = ((f'joined {seed}', *joined_openings.drawn(seed, 18)) for seed in range(30))
    for name, par, recs in pages:
        m = joined_a.Model(**{'F': 0, 'D': 0, **par})
        yield name, whole(m), [ex.at_its_place(m, ex.chip(bytes(r[0]))) for r in recs]
    for name, par, recs in drawn:
        yield name, whole(joined_a.Model(**par)), recs[:300]
    for seed in range(10**4):
        name, f = {9: ('regular', c.openings_streams.regular), 8: ('dated', c.openings_streams.dated)}.get(seed % 10, ('mixed', c.openings_streams.make))
        par, recs = f(seed)
        if par['R'] == 18:
            m = joined_a.Model(**check.parameters(par))
            yield f'{name} {seed}', whole(m), [ex.at_its_place(m, ex.chip(bytes(r))) for r in recs[:300]]


def whole(g):'''),
 ("    if folder == 'second-rate':\n        return offers(c)\n","    if folder == 'second-rate':\n        return offers(c)\n    if folder == 'openings':\n        return openings(c)\n"),
 ("    if folder == 'second-rate':\n        return par\n","    if folder in ('second-rate', 'openings'):\n        return par\n"))
ed('joined_rows.py',('    for R in 0, 20, 21:','    for R in 0, 18, 20, 21:'),("for name, case in cases(R).items() if not R or 'N' in case[0]}","for name, case in cases(R).items() if not R or 'N' in case[0] and (R > 18 or name[0] in 'TU')}") if False else ("if not R or 'N' in case[0]}","if not R or 'N' in case[0] and (R > 18 or name[0] in 'TU')}"))
ed('joined_cases.py',('(12, 17, 20, 21)','(12, 17, 18, 20, 21)'))
ed('joined_misread.py',("if name in ('stand-in-complete', 'payments') and par['R'] >= 10","if name in ('stand-in-complete', 'payments', 'openings') and par['R'] >= 10"),("SLOW = ['%s-examples.md' % p for p in (","SLOW = ['%s-examples.md' % p for p in ('account-openings', "),
 ('\n]\nB = [','\n    # version 18'+r"""
    ('a step at midnight counts the day that begins as one of its window', 18, 'OPEN-005', ('day = min((S - 1) // DAY_NS,', 'day = min(S // DAY_NS,')),
    ('a stated day before the window counts', 18, 'OPEN-005', ('max(self.START_DAY + s.stated_day - 2, before // DAY_NS)', 'self.START_DAY + s.stated_day - 2')),
    ('a stated day after the window counts', 18, 'OPEN-005', ('day = min((S - 1) // DAY_NS, max(self.START_DAY + s.stated_day - 2, before // DAY_NS))', 'day = max(self.START_DAY + s.stated_day - 2, before // DAY_NS)')),
    ('a cycle can close on the opening day', 18, 'OPEN-011', ('self.R >= 18 and d <= self.opened(a)', 'self.R >= 18 and d < self.opened(a)')),
    ('a day before the opening bears interest', 18, 'OPEN-033', ('(self.R < 18 or d >= self.opened(a))', 'True')),
    ('the opening day bears no interest', 18, 'OPEN-033', ('(self.R < 18 or d >= self.opened(a))', '(self.R < 18 or d > self.opened(a))')),
    ('the stated day is the one before', 18, 'OPEN-027', ('// DAY_NS - self.START_DAY + 2 if self.R >= 18 else 0', '// DAY_NS - self.START_DAY + 1 if self.R >= 18 else 0')),
    ('only a step that closes a day finds an account', 18, 'OPEN-005', ('if s.status == 1 and led.opening_day == 0:', 'if s.status == 1 and led.opening_day == 0 and S // DAY_NS > before // DAY_NS:')),
]
B = ["""),
 ('            self.add(\'joined\', \'offers %d\' % seed, *joined_rate.drawn(seed), module)','            self.add(\'joined\', \'offers %d\' % seed, *joined_rate.drawn(seed), module)\n            self.add(\'joined\', \'openings %d\' % seed, *joined_openings.drawn(seed), module)'),
 ('import joined_hand\n','import joined_hand\nimport joined_openings\n'),
 ('and 40 of joined_rate.py','and 40 each of joined_rate.py and joined_openings.py'))

t=open(J+'joined_misread.py',encoding='utf-8').read(); i=t.index('\nB = ['); j=t.index('\n]\n',i)
t=t[:j]+r"""
    ('the last day of the window is the opening day', 18, 'OPEN-005', ('or sorted(three)[1])', 'or sorted(three)[2])'), ('2, sorted(three)[1])', '2, sorted(three)[2])')),
    ('a cycle can close on the opening day', 18, 'OPEN-011', ('d - self.start > self.met - 2', 'd - self.start >= self.met - 2')),
    ('a day before the opening bears interest', 18, 'OPEN-033', ('if not is_open or q - self.start < self.met - 2:', 'if not is_open:')),"""+t[j:]
open(J+'joined_misread.py','w',encoding='utf-8').write(t)
