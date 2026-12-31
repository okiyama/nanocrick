import sys,types; sys.dont_write_bytecode=True
import cardrules, cardrules.pay as pay, cardrules.model as model, stated_v15 as st
from plants_v15 import mutant, use
S={k:b for k,b in st.sections().items() if k not in('P44','P45')}
def hits():
    h=[]
    for k,b in S.items():
        p,m,sn=st.work(b); 
        if st.compare(b,p,m,sn)[1]: h.append(k)
    return h
for n in (5,7,13):
    use(mutant('range(max(0, v - 6), v)','range(max(0, v - %d), v)'%n)); print('return, look-back',n,hits()); use(pay)
f=model.Model
src=open(model.__file__).read()
import re
for n in (5,7,13):
    t=types.ModuleType('cardrules.model'); t.__package__='cardrules'; t.__file__=model.__file__; s=src.replace('lo = max(0, v - 6)','lo = max(0, v - %d)'%n); assert s!=src; exec(compile(s,'w','exec'),t.__dict__)
    keep=dict(f.__dict__); names=[k for k,v in t.Model.__dict__.items() if isinstance(v,types.FunctionType) and v.__code__.co_code!=keep[k].__code__.co_code or isinstance(v,types.FunctionType) and v.__code__.co_consts!=keep[k].__code__.co_consts and 'lo' in v.__code__.co_varnames]
    old={}
    for k in names: old[k]=getattr(f,k); setattr(f,k,types.FunctionType(getattr(t.Model,k).__code__,old[k].__globals__,k,old[k].__defaults__,old[k].__closure__))
    print('due test, look-back',n,names,hits())
    for k in names: setattr(f,k,old[k])
