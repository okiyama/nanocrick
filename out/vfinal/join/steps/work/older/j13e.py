import sys; sys.path.insert(0, '..')
from j13c import *
run(dict(R=17), [('31 Dec 23:00', O), ('1 Jan 09:30', lambda k: mark(k.ask(0,0,15_000),1)), ('20 Jan 09:30', lambda k: mark(k.ask(0,1,10_000,ms=9000),2,0)),
            ('20 Jan 09:40', lambda k: k.advice(0,1,10_000)), ('20 Jan 11:40', lambda k: k.advice(0,1,10_000)), ('20 Jan 12:40', lambda k: k.advice(0,1,9_000))], ['20 Jan 10:00','20 Jan 12:00','20 Jan 13:00'])
