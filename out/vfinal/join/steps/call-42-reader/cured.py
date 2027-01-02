import os; os.environ.setdefault('JOINED','/home/julian/projects/cy-scratch/reader42.wfUr/line/gym/card-year/third-model/joined')
"""Model A with a correction or a misreading planted: cured.make([(old,new),...]) gives the class. CURES: what the reader tried."""
import os,sys
sys.path.insert(0,os.environ['JOINED'])
def make(*edits,which='a'):
    p=os.environ['JOINED']+'/joined_%s.py'%which; s=open(p).read()
    for o,n in edits:
        assert s.count(o)==1,(s.count(o),o); s=s.replace(o,n)
    m=type(sys)('planted'); m.__file__=p; exec(compile(s,p,'exec'),m.__dict__); return m.Model
BY_STAMP=('(e.credited_day, 0, e.posted_then, e.o, e) for e in rs','(e.credited_day, 0, e.posted_then, e.refund_s, e.o, e) for e in rs')
BY_STAMP2=('[(day(d), 1, 0, d.o, d) for d in','[(day(d), 1, 0, 0, d.o, d) for d in')
BY_STAMP3=('for at, verdict, posted, o, e in plays:','for at, verdict, posted, _, o, e in plays:')
STAMPS=(BY_STAMP,BY_STAMP2,BY_STAMP3)
