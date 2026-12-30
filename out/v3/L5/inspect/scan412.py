"""The scan of tests/proof-evidence/tiers.rs (suites_nobody_requires) in Python: which tests stand for each suite. usage: scan412.py GITREV"""
import subprocess,re,sys
W='/home/julian/Projects/nanocrick-v3-attacks'; rev=sys.argv[1]; whole=len(sys.argv)<3
git=lambda *a: subprocess.run(['git','-C',W,*a],capture_output=True,text=True).stdout
fs=[f for f in git('ls-tree','-r','--name-only',rev,'gym/card-year/src','gym/card-year/tests').split() if f.endswith('.rs')]
S=['kills','barriers','sim','power','errors','matrix','invariants','oracle','determinism','engine']
def tests(s):
    code=''.join(l+'\n' for l in s.splitlines() if not l.lstrip().startswith('//'))
    for r in code.split('#[test]')[1:]:
        if 'fn ' not in r: continue
        a,r=r.split('fn ',1)
        if '(' not in r: continue
        n,r=r.split('(',1); yield n,'#[ignore' in a,r.split('\n}')[0]
def helpers(s):
    T={t[0] for t in tests(s)}
    code=''.join('\n'+l for l in s.splitlines() if not l.lstrip().startswith('//'))
    for r in code.split('\nfn ')[1:]:
        n=re.match(r'\w*',r).group()
        if n not in T: yield n,r.split('\n}')[0]
calls=lambda t,n: any(not re.search(r'[\w.]$',t[:m.start()]) for m in re.finditer(re.escape(n+'('),t))
for su in S:
    out=[]
    for f in fs:
        s=git('show',f'{rev}:{f}'); H=list(helpers(s)); ctx=next((b for n,b in H if n=='context'),'')
        for n,ig,b in tests(s):
            if ig or '.passed()' not in b: continue
            body='\n'.join([b]+[x for m,x in H if calls(b,m)])
            if calls(body,'context'): body+=ctx
            if whole and 'case: Some(' in body: continue
            if su+'(&' in body and 'Scale::Fast' in body: out.append(f.split('/')[-1]+'::'+n)
    print(su,len(out),out)
