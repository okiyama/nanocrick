import sys; sys.path.insert(0, '..')
from j13c import *
card = lambda kind, lim: (lambda k: k.issue(0, 3, kind, 3, lim))
# kinds: 4 reusable, 5 single use
base = lambda kind, lim: [('31 Dec 23:00', O), ('31 Dec 23:10', card(kind, lim))]
print('single use, 13, extension for 0')
run(dict(R=13), base(5, 50_000) + [('1 Jan 09:30', lambda k: mark(k.ask(0,0,15_000,KEYED,cls=3),1)), ('20 Jan 09:30', lambda k: mark(k.ask(0,1,0,KEYED,cls=3),2,0))], ['1 Jan 10:00','20 Jan 10:00'])
print('reusable 20: marked + marked, claim for less')
run(dict(R=20, **ENTRY_OFF), base(4, 50_000) + [('1 Jan 09:30', lambda k: mark(k.ask(0,0,10_000,KEYED,cls=3),1)), ('20 Jan 09:30', lambda k: mark(k.ask(0,1,3_000,KEYED,cls=3),2,0)), ('22 Jan 12:10', lambda k: k.clear(0,0,9_000))], ['1 Jan 10:00','20 Jan 10:00','22 Jan 13:00'])
print('reusable 20: marked first, extension without the number')
run(dict(R=20, **ENTRY_OFF), base(4, 50_000) + [('1 Jan 09:30', lambda k: mark(k.ask(0,0,10_000,KEYED,cls=3),1)), ('20 Jan 09:30', lambda k: mark(k.ask(0,1,3_000,KEYED),2,0)), ('22 Jan 12:10', lambda k: k.clear(0,0,9_000))], ['1 Jan 10:00','20 Jan 10:00','22 Jan 13:00'])
print('reusable 20: first without, extension with the number')
run(dict(R=20, **ENTRY_OFF), base(4, 50_000) + [('1 Jan 09:30', lambda k: mark(k.ask(0,0,10_000,KEYED),1)), ('20 Jan 09:30', lambda k: mark(k.ask(0,1,3_000,KEYED,cls=3),2,0)), ('22 Jan 12:10', lambda k: k.clear(0,0,9_000))], ['20 Jan 10:00','22 Jan 13:00'])
print('20: points used by an extension for 0; card_left below zero')
run(dict(R=20), base(4, 10_000) + [('1 Jan 09:30', lambda k: mark(k.ask(0,0,10_000,KEYED,cls=3),1)), ('20 Jan 09:30', lambda k: mark(k.ask(0,1,5_000,KEYED),2,0)), ('21 Jan 09:30', lambda k: mark(k.ask(0,2,0,KEYED,cls=3),2,0))], ['1 Jan 10:00','20 Jan 10:00','21 Jan 10:00'])
