import sys,re,importlib.util
sys.path.insert(0,'.')
sys.path.insert(0,'../refunds')
sys.path.insert(0,'../approval-parts')
import refunds_examples as R
sys.path.insert(0,'.')
import disputes_refunds as M
def make(par):
    return M.Model(**{**{k:v for k,v in par.items() if k!='R'},'R':11,'D':0})
n=bad=0
for s in R.sections():
    if not re.match(r'RF|RX3',s): continue
    if s.startswith('RX3'): continue
    try: c,err=R.example(s,make)
    except KeyError as e: print(s[:20],type(e),e); bad+=1; continue
    n+=c
    if err: bad+=1; print(s[:30],err[:3],len(err))
print('RF',n,bad)
