"""Step 19: the scripts of joined/.  usage: joined.py CLONE"""
import sys,os,shutil
H=os.path.dirname(os.path.abspath(__file__)); J=sys.argv[1]+'/gym/card-year/third-model/joined/'; BAD=[0]
def ed(f,*p):
    t=open(J+f,encoding='utf-8').read()
    for a,b,*n in p:
        if t.count(a)!=(n[0] if n else 1): BAD[0]+=1; print('!!',f,t.count(a),a[:120]); continue
        t=t.replace(a,b)
    open(J+f,'w',encoding='utf-8').write(t)
shutil.copy(H+'/new/joined_acquirers.py',J)
# every record of the cases and generators comes through its merchant's bank
ed('joined_cases.py',('from joined_a import CARD, F, Model as Geometry, number, seal','from joined_a import CARD, F, NAMES_A_BANK, Model as Geometry, number, seal'),
 ("        r = slot.to_bytes(4, 'little') + kind",'''        body = body.ljust(64, b'\\0')
        if self.R >= 19 and kind in NAMES_A_BANK:           # each comes through its merchant's bank; `via` gives it another
            body = body[:36] + (1 + int.from_bytes(body[8:12], 'little') % self.g.Q).to_bytes(2, 'little') + body[38:]
        r = slot.to_bytes(4, 'little') + kind'''),
 ("bytes(19) + body.ljust(64, b'\\0')\n","bytes(19) + body\n\n    def via(self, bank, r):\n        \"\"\"A record, or the legs of a request, through another bank.\"\"\"\n        return [self.via(bank, x) for x in r] if isinstance(r, list) else r[:100] + bank.to_bytes(2, 'little') + r[102:]\n"),
 ('(12, 17, 18, 20, 21)','(12, 17, 18, 19, 20, 21)'),
 ("'PAYMENT': g.M0 + a * (g.PLACES + 1) + n}[kind]","'PAYMENT': g.M0 + a * (g.PLACES + 1) + n, 'PARTY': g.PARTIES + n}[kind]"))
ed('joined_streams.py',('def make(seed):\n','def make(seed, R=0):\n'),("    R = VERSIONS[seed % 9] if seed % 10 else 6\n","    named, R = R, R or (VERSIONS[seed % 9] if seed % 10 else 6)\n"),
 ('    if seed % 10 == 0:\n','    if seed % 10 == 0 and not named:\n'))
ed('joined_openings.py',("(seed, 17 if R == 18 else R)","(seed, 17 if R in (18, 19) else R)"),('{17: 6, 18: 6, 20: 7, 21: 8}','{17: 6, 18: 6, 19: 6, 20: 7, 21: 8}'),
 ("        out.append(r)\n    return par, out\n","        out.append(r)\n    return par, [through_its_bank(g, r) for r in out] if R >= 19 else out\n"),
 ('from joined_a import DAY_NS, date, seal\n','from joined_a import DAY_NS, date, seal\nfrom joined_examples import through_its_bank\n'))
ed('joined_examples.py',('def named_by_the_page(page, make):','''def there(m, rec):
    """A record of a reader or a generator as the version of the model takes it: a payment at its place, and through its merchant's bank."""
    rec = at_its_place(m, bytes(rec)) if m.R >= 15 else bytes(rec)
    return through_its_bank(m, rec) if m.R >= 19 else rec


def named_by_the_page(page, make):'''))
ed('joined_rate.py',('return at_its_place(self.g, chip(rec)) if self.g.R >= 15 else','return there(self.g, chip(rec)) if self.g.R >= 15 else'))
t=open(J+'joined_rate.py',encoding='utf-8').read(); assert t.count('at_its_place')==1,t.count('at_its_place'); ed('joined_rate.py',('at_its_place','there'))
L18="'stand-in-complete', 'payments', 'openings')"
ed('joined_check.py',(L18,L18[:-1]+", 'acquirers')",2),
 ('import openings_a, openings_streams\n','import openings_a, openings_streams\nimport acquirers_a, acquirers_streams\n'),
 ("and those of version 18 at 20, on both models","those of version 18 at 19 and 20, and those of version 19 at 20, on both models"),
 ('16, 17, 18, 20)','16, 17, 18, 19, 20)',5),("('second-rate-examples.md', (17, 18, 20))","('second-rate-examples.md', (17, 18, 19, 20))"),
 ("('account-openings-examples.md', (20,))):","('account-openings-examples.md', (19, 20)), ('acquirers-examples.md', (20,))):"),
 ("PLACES + ['AUTH.stated_day', 'LEDGER.opening_day']),","PLACES + OPENINGS + BANKS),"),
 ("    'card-numbers': (numbers_streams.make, numbers_a, None)}","    'acquirers': (acquirers_streams.make, acquirers_a, COUNTED + INTEREST + PLACES + OPENINGS + ['APPROVAL.presentation', 'REFUND.posted_then']),\n    'card-numbers': (numbers_streams.make, numbers_a, None)}"),
 ("BLOCKS = ['WORLD","OPENINGS = ['AUTH.stated_day', 'LEDGER.opening_day']\nBANKS = ['APPROVAL.acquirer', 'REFUND.wrong_bank', *('PARTY.%s' % f for f in joined_a.F['PARTY'])]\nBLOCKS = ['WORLD"),
 ("def as_sent(records, name):\n    \"\"\"Output records; those of version 17's own streams without the presentation that was added to them, and its checksum.\"\"\"\n    return [r[:40] + r[44:84] + r[96:] if name in",
  "def as_sent(records, name, R):\n    \"\"\"Output records; those of version 17's own streams without the presentation that was added to them, from version 19 on without the bank where the\n    folder has none, and both without the checksum.\"\"\"\n    if R >= 19 and name != 'acquirers':\n        records = [r[:40] + bytes(4) + r[44:100] + bytes(2) + r[102:] for r in map(bytes, records)]\n    return [r[:40] + r[44:84] + r[96:] if name in"),
 ("as_sent(getattr(alike, w), name) != as_sent(getattr(c, w), name)","as_sent(getattr(alike, w), name, par['R']) != as_sent([lane_there(r) for r in getattr(c, w)], name, par['R'])"),
 ("                r = ex.at_its_place(a, r) if par['R'] >= 15 and name != 'payments' else r\n","                r = lane_there(r)\n                r = (ex.at_its_place if name == 'acquirers' else ex.there)(a, r) if par['R'] >= 15 and name != 'payments' else r\n"),
 ("            for i, own in enumerate(map(bytes, recs)):\n",'''            gap = a.PARTIES - c.Y0 if name == 'acquirers' and par['R'] >= 19 else 0       # so many slots later the joined models have the banks

            def lane_there(r):
                h = int.from_bytes(r[16:20], 'little')
                if gap and r[22] == 1 and h >= c.Y0 and (r[44] & 1 == 0 or joined_a.crc(r) == int.from_bytes(r[40:44], 'little')):
                    flags = r[44:48]
                    r = joined_a.seal(r[:16] + (h + gap).to_bytes(4, 'little') + r[20:44] + b'\\1' + r[45:])
                    r = r[:44] + flags + r[48:]
                return r
            there = lambda t: t[:64 * c.Y0] + bytes(64 * gap) + t[64 * c.Y0:] if gap else t
            for i, own in enumerate(map(bytes, recs)):
'''),
 ("found |= differs(alike, table(c)) - set(lacks)","found |= differs(alike, there(table(c))) - set(lacks)"))
ed('joined_rows.py',('    for R in 0, 18, 20, 21:','    for R in 0, 18, 19, 20, 21:'),('(R > 18 or','(R > 19 or'),("'OFFER_STATEMENT': g.Z0}","'OFFER_STATEMENT': g.Z0, 'PARTY': g.PARTIES}"))
ed('joined_misread.py',("name in ('stand-in-complete', 'payments', 'openings')","name in ('stand-in-complete', 'payments', 'openings', 'acquirers')"),
 ("                self.add('folder', '%s %d' % (name, seed), par, recs, module)","                self.add('folder', '%s %d' % (name, seed), par, recs, module, ex.at_its_place if name == 'acquirers' else ex.there)"),
 ("    def add(self, group, name, par, recs, module):","    def add(self, group, name, par, recs, module, there=ex.at_its_place):"),
 ("recs = [ex.at_its_place(m, bytes(r)) for r in recs]","recs = [there(m, bytes(r)) for r in recs]"),
 ("            self.add('joined', 'openings %d' % seed, *joined_openings.drawn(seed), module)","            self.add('joined', 'openings %d' % seed, *joined_openings.drawn(seed), module)\n            self.add('joined', 'banks %d' % seed, *joined_acquirers.drawn(seed), module)"),
 ('import joined_a\nimport joined_b\n','import joined_a\nimport joined_acquirers\nimport joined_b\n'),('joined_rate.py and joined_openings.py','joined_rate.py, joined_openings.py and joined_acquirers.py'),
 ("for p in ('account-openings',","for p in ('account-openings', 'acquirers',"),
 ("make if page.startswith(('payments', 'second-rate')) else ex.placed(make))","make if page.startswith(('payments', 'second-rate')) else ex.placed(make if page.startswith('acquirers') else ex.banked(make)))"))
t=open(J+'joined_misread.py',encoding='utf-8').read(); i=t.index('\nB = ['); j=t.index('\n]\n',i)
A=r"""    # version 19
    ('a charge from the wrong bank is taken', 19, 'ACQUIRER-011', (' and self.right_bank(r)           # ACQUIRER-011', '           # ACQUIRER-011')),
    ('a request from the wrong bank is routed', 19, 'ACQUIRER-024', (' and self.right_bank(r), R >= 6', ', R >= 6')),
    ('a refund from the wrong bank is not marked', 19, 'ACQUIRER-028', ('s.wrong_bank = not self.right_bank(r)', 's.wrong_bank = 0')),
    ('a refund moves no position', 19, 'ACQUIRER-036', ('self.owe(a, self.R >= 19 and self.bank_of(r.merchant), -x)', 'pass')),
    ('a take-back moves no position', 19, 'ACQUIRER-061', ('self.owe(a, self.R >= 19 and self.bank_of(r.merchant), r.refund_amount)', 'pass')),
    ('a take-back moves what the cardholder is debited', 19, 'ACQUIRER-061', ('self.bank_of(r.merchant), r.refund_amount)', 'self.bank_of(r.merchant), r.debit)')),
    ('without a record the merchant is 0', 19, 'ACQUIRER-031', ('self.bank_of(s.merchant) if s.legs & RECORDED else self.Q + 1', 'self.bank_of(s.merchant)')),
    ('the bank is named anew at every posting', 19, 'ACQUIRER-030', ('if self.R >= 19 and not s.acquirer:', 'if self.R >= 19:')),
    ('the net of a day is not set back', 19, 'ACQUIRER-040', ('p.last_net, p.day_net, p.last_day = p.day_net, 0, self.last - 1', 'p.last_net, p.last_day = p.day_net, self.last - 1')),
"""
B=r"""
    ('a charge from the wrong bank is taken', 19, 'ACQUIRER-011', ('if r[20] == 4 and self.astray(r):', 'if False:')),
    ('a request from the wrong bank is routed', 19, 'ACQUIRER-024', ('(h - 1) % self.I or self.astray(r):', '(h - 1) % self.I:')),
    ('a refund that was taken back still counts', 19, 'ACQUIRER-062', ('if self.g(z, 48, 1) == 1:                       # one', 'if self.g(z, 48, 1):                       # one')),
    ('the unassigned bank is the last acquirer', 19, 'ACQUIRER-031', ('if self.g(q, 0, 1) & 1 else Q))', 'if self.g(q, 0, 1) & 1 else Q - 1))')),"""
k=t.rindex('\n]',0,i+1); t=t[:k+1]+A+t[k+1:j]+B+t[j:]
open(J+'joined_misread.py','w',encoding='utf-8').write(t)
# vectors
ed('joined_vectors.py',("'openings': ('openings_check', 120)}","'openings': ('openings_check', 120), 'acquirers': ('acquirers_check', 100)}"),
 ("folder not in ('second-rate', 'openings'):","folder not in ('second-rate', 'openings', 'acquirers'):"),("else ex.at_its_place(m, bytes(r)) for r in recs]\n        yield name, par, recs","else ex.there(m, r) for r in recs]\n        yield name, par, recs"),
 ("def whole(g):",'''def acquirers(c):
    """The examples of the page that are one run at version 19, streams of joined_acquirers.py and streams of the folder's generators, those of version 19 alone."""
    import joined_acquirers
    page = {**ex.BANKS_PAGE, 'PLACES': 55}
    for s in ex.banks.sections():
        got = ex.banks.records(s)
        if got and len(got[2]) < 2 and got[0]['R'] == 19:
            m = joined_a.Model(**{**page, **got[0]})
            yield s.split(':')[0], whole(m), [ex.at_its_place(m, ex.chip(bytes(r[0]))) for r in got[1]]
    for seed in range(30):
        par, recs = joined_acquirers.drawn(seed, 19)
        yield f'joined {seed}', whole(joined_a.Model(**par)), recs[:300]
    for seed in range(10**4):
        name, f = ('regular', c.acquirers_streams.regular) if seed % 10 == 9 else ('mixed', c.acquirers_streams.make)
        par, recs = f(seed)
        if par['R'] == 19:
            m, old = joined_a.Model(**check.parameters(par)), c.acquirers_a.Model(**par)
            far = lambda r: joined_a.seal(r[:16] + (u(r) + m.PARTIES - old.Y0).to_bytes(4, 'little') + r[20:]) if r[22] == 1 and r[44] == 1 and u(r) >= old.Y0 and joined_a.crc(r) == joined_a.u(r, 40, 4) else r
            u = lambda r: joined_a.u(r, 16, 4)
            yield f'{name} {seed}', whole(m), [ex.at_its_place(m, ex.chip(far(bytes(r)))) for r in recs[:300]]


def whole(g):'''),
 ("    if folder == 'openings':\n        return openings(c)\n","    if folder == 'openings':\n        return openings(c)\n    if folder == 'acquirers':\n        return acquirers(c)\n"),
 ("    if folder in ('second-rate', 'openings'):\n        return par\n","    if folder in ('second-rate', 'openings', 'acquirers'):\n        return par\n"))
ed('joined_examples.py',("self.m.push(at_its_place(self.m, chip(r)) if self.m.R >= 15 else chip(r))","self.m.push(there(self.m, chip(r)))"))
ed('joined_check.py',("T29 compares whole tables, which have the two days of version 18.\"\"\"","T29 compares whole tables, which have the two days of version 18.\n    From version 19 on payload byte 36 of a request, which X1 sets, is its bank, and slot 183, which T32 takes for one behind the last, is a bank's.\"\"\""),
 ("'second-rate-examples.md': ['T29'] * (R >= 18)}","'second-rate-examples.md': ['T29'] * (R >= 18) + ['T32'] * (R >= 19), 'approval-kinds-examples.md': ['X1'] * (R >= 19)}"))
ed('joined_examples.py',('def chip(rec):\n    """A request without a presentation reads the chip."""','def chip(rec, R=0):\n    """A request without a presentation reads the chip; from version 19 on it may name a bank."""'),
 ('not any(rec[84:100]) and not any(rec[102:]):','not any(rec[84:100]) and not any(rec[102:]) and (R >= 19 or not any(rec[100:102])):'),
 ('push(chip(bytes(rec)))',"push(chip(bytes(rec), par['R']))"))
ed('joined_check.py',('r = ex.chip(own) if',"r = ex.chip(own, par['R']) if"))
ed('joined_misread.py',('recs = [ex.chip(r) if',"recs = [ex.chip(r, par['R']) if"))
ed('joined_vectors.py',('ex.chip(bytes(r[0]))) for r in got[1]]','ex.chip(bytes(r[0]), 19)) for r in got[1]]'),('ex.chip(far(bytes(r))))','ex.chip(far(bytes(r)), 19))'))
print('joined bad',BAD[0])
