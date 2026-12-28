# Two-page image model (body, header) of the A/B commit; not the engine.
import copy, itertools
class Stop(Exception): pass
class D:
    def __init__(s): s.seen=[];s.dev=[];s.dirty=[];s.n={};s.dn={};s.pend=[]
    def cut(s):
        d=copy.deepcopy(s); d.seen=[list(x) for x in d.dev]; d.dirty=[set() for _ in d.dev]; d.n=dict(d.dn); d.pend=[]; return d
    def best(s):
        v=[(s.seen[i][1],f) for f,i in s.n.items() if f in 'ab' and s.seen[i][0]==s.seen[i][1]!=0]
        return max(v) if v else None
class Life:
    def __init__(s,d,engine,forget,at=None,kind=None):
        s.d=d;s.e=engine;s.forget=forget;s.at=at;s.kind=kind;s.k=0;s.log=[];s.names=[];s.done=0
        b=d.best(); s.latest=b[1] if b else None; s.epoch=b[0] if b else 0
        s.known=set()
        if b and engine!='E2': s.known={b[1]}
        for t in('at','bt'):
            if t in d.n: del d.n[t]; d.pend.append(('rm',t))
    def op(s,name,f,failf=None):
        k=s.k;s.k+=1;s.names.append(name)
        if k==s.at and s.kind=='fail':
            if failf: failf()
            s.log.append((copy.deepcopy(s.d),s.done)); raise Stop
        f(); s.log.append((copy.deepcopy(s.d),s.done))
        if k==s.at: raise Stop
    def w(s,i,p,e): s.d.seen[i][p]=e; s.d.dirty[i].add(p)
    def sync(s,i):
        for p in s.d.dirty[i]: s.d.dev[i][p]=s.d.seen[i][p]
        s.d.dirty[i]=set()
    def nosync(s,i): s.d.dirty[i]=set()
    def names_apply(s):
        for c in s.d.pend:
            if c[0]=='rm': s.d.dn.pop(c[1],None)
            elif c[0]=='cr': s.d.dn[c[1]]=c[2]
            else: s.d.dn.pop(c[1],None); s.d.dn[c[2]]=c[3]
        s.d.pend=[]
    def dirfail(s):
        if s.forget: s.d.pend=[]
    def commit(s):
        d=s.d;e=s.epoch+1;t={'a':'b','b':'a',None:'a'}[s.latest]
        inplace= t in d.n and (t in s.known or s.e=='main'); unknown=t not in s.known; s.known.discard(t)
        if inplace:
            i=d.n[t]
            def body():
                if unknown: s.w(i,1,0)
                s.w(i,0,e)
            s.op('body',body); s.op('sync1',lambda:s.sync(i),lambda:s.nosync(i))
            s.op('header',lambda:s.w(i,1,e)); s.op('sync2',lambda:s.sync(i),lambda:s.nosync(i))
        else:
            def cr(): d.seen.append([0,0]);d.dev.append([0,0]);d.dirty.append(set());d.n[t+'t']=len(d.seen)-1;d.pend.append(('cr',t+'t',len(d.seen)-1))
            s.op('create',cr); i=d.n[t+'t']
            s.op('write',lambda:(s.w(i,0,e),s.w(i,1,e))); s.op('sync',lambda:s.sync(i),lambda:s.nosync(i))
            def rn(): del d.n[t+'t'];d.n[t]=i;d.pend.append(('rn',t+'t',t,i))
            s.op('rename',rn); s.op('sync_dir',s.names_apply,s.dirfail)
        s.epoch=e;s.latest=t;s.known.add(t);s.done=e;s.log[-1]=(s.log[-1][0],e)
def run(d,eng,forget,n,at=None,kind=None):
    l=Life(copy.deepcopy(d),eng,forget,at,kind)
    try:
        for _ in range(n): l.commit()
    except Stop: pass
    return l
for forget in(False,True):
  for eng in('main','E','E2'):
    lost={};stale={}; clean=run(D(),eng,forget,5)
    for kind in('kill','fail'):
      for k in range(clean.k):
        a=run(D(),eng,forget,5,k,kind); b=run(a.d,eng,forget,4)
        # one more interruption in the second life, too
        starts=[(a.d,a.done,f'{kind}@{clean.names[k]}#{k}')]
        for kd2 in('kill','fail'):
          for k2 in range(b.k):
            c=run(a.d,eng,forget,4,k2,kd2); starts.append((c.d,max(a.done,c.done),f'{kind}@{clean.names[k]}#{k} then {kd2}@{b.names[k2]}#{k2}'))
        for d,done,w in starts:
          r=run(d,eng,forget,4)
          for j,(x,dn) in enumerate(r.log):
            got=x.cut().best(); need=max(done,dn)
            if got is None and need>0: lost.setdefault('two' if 'then' in w else 'one',[]).append((w,f'cut after {r.names[j]}#{j}'))
            elif need and got[0]<need: stale.setdefault('two' if 'then' in w else 'one',[]).append((w,f'cut after {r.names[j]}#{j}',got[0],need))
    print('failed dir sync forgotten' if forget else 'later dir sync covers','|',eng,'| both lost:',{k:len(v) for k,v in lost.items()},'| completed commit lost:',{k:len(v) for k,v in stale.items()})
    for x in lost.get('one',[])[:8]: print('    ',x)
