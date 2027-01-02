"""Model A with a correction or a misreading planted: cured.make([(old,new),...]) gives the class. CURES: what the reader tried."""
import os,sys
sys.path.insert(0,os.environ['JOINED'])
def make(*edits,which='a'):
    p=os.environ['JOINED']+'/joined_%s.py'%which; s=open(p).read()
    for o,n in edits:
        assert s.count(o)==1,(s.count(o),o); s=s.replace(o,n)
    m=type(sys)('planted'); m.__file__=p; exec(compile(s,p,'exec'),m.__dict__); return m.Model
BY_NUMBER=('e.posted_then, e.refund_s, e.o, e) for e in rs','e.posted_then, 0, e.o, e) for e in rs')   # the order before call 43
STAMPS=()                                 # the models go by the stamp themselves
