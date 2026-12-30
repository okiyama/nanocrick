"""The scan of tiers.rs (suites_nobody_requires) after the repair, in Python; usage: scan.py ROOT"""
import re,sys,os
S=['kills','barriers','sim','power','errors','matrix','invariants','oracle','determinism','engine']
def code(s): return ''.join(l+'\n' for l in s.splitlines() if not l.lstrip().startswith('//'))
kb=lambda l:'ignore' in l or 'cfg' in l
def tests(s):
    P=code(s).split('#[test]'); out=[]
    for a,b in zip(P,P[1:]):
        above=[]
        for l in reversed(a.splitlines()):
            if l.lstrip().startswith('#[') or not l.strip(): above.append(l)
            else: break
        if 'fn ' not in b: continue
        at,r=b.split('fn ',1)
        if '(' not in r: continue
        n,r=r.split('(',1)
        out.append((n,any(map(kb,above)) or any(map(kb,at.splitlines())),r.split('\n}')[0]))
    return out
def helpers(s):
    T={t[0] for t in tests(s)}; c=''.join('\n'+l for l in s.splitlines() if not l.lstrip().startswith('//'))
    return [(re.match(r'\w*',r).group(),r.split('\n}')[0]) for r in c.split('\nfn ')[1:] if re.match(r'\w*',r).group() not in T]
def calls(t,n): return any(not re.search(r'[\w.]$',t[:m.start()]) for m in re.finditer(re.escape(n+'('),t))
def enclosed(t):
    o=0
    for i,c in enumerate(t):
        o+=(c in '([{')-(c in ')]}')
        if o<0: return t[:i]
    return t
def runs(text,suite,ctx):
    def fields(t): return enclosed(t.rsplit('SuiteContext {',1)[1]).strip()+',' if 'SuiteContext {' in t else ''
    def whole(v):
        if v.startswith('context('): f,a=fields(ctx),enclosed(v[8:])
        elif v.startswith('SuiteContext {'): f,a=fields(v),''
        else: return False
        fast='scale: Scale::Fast,' in f or f.startswith('scale,') and a.endswith(', Scale::Fast')
        ev='case: None,' in f or 'case: case.map(' in f and a.endswith(', None')
        return fast and ev and '..' not in f
    call=suite+'(&'
    for m in re.finditer(re.escape(call),text):
        at=m.start(); arg=enclosed(text[at+len(call):]); v=arg
        p=text[:at].rsplit(f'let {arg} = ',1)
        if len(p)==2 and ';' in p[1]:
            v,b=p[1].split(';',1)
            if arg+'.case' in b: v=''
        if not re.search(r'[\w.]$',text[:at]) and whole(v): return True
    return False
def missing(src):
    ctxin=lambda p: next((b for n,b in helpers(src[p]) if n=='context'),None) if p in src else None
    def req(su):
        hit=[]
        for p,s in src.items():
            H=helpers(s); c=ctxin(p) or ctxin(os.path.dirname(p)+'.rs') or ''
            for n,ig,body in tests(s):
                if ig: continue
                for m in re.finditer(re.escape('\n    assert!('),body):
                    before,rest=body[:m.start()],body[m.end():]
                    if '.passed()' not in rest: continue
                    r,after=rest.split('.passed()',1); q=before.rsplit(f'\n    let {r} = ',1)
                    if len(q)<2: continue
                    st=q[1].split(';',1)[0]; upto=before[:len(before)-len(q[1])]+st
                    if after[:1] in (',',')') and 'return' not in before and (su+'(&' in st and runs(upto,su,c) or any(calls(st,h) and runs(t,su,c) for h,t in H)): hit.append(p.split('/')[-1]+'::'+n)
        return hit
    return {su:req(su) for su in S}
if __name__=='__main__':
    src={}
    for d in ('src','tests'):
        for r,_,fs in os.walk(f'{sys.argv[1]}/gym/card-year/{d}'):
            for f in fs:
                if f.endswith('.rs'): src[os.path.join(r,f)]=open(os.path.join(r,f)).read()
    for k,v in missing(src).items(): print(k,len(v),v)
    # the rows of the test
    t=src[f'{sys.argv[1]}/gym/card-year/tests/proof-evidence/tiers.rs']
