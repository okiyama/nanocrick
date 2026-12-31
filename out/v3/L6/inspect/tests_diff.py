import subprocess,re,sys,difflib
R='/tmp/claude-1000/s/932045526554/scratchpad/insp/nc'
def g(*a): return subprocess.run(['git','-C',R,*a],capture_output=True,text=True,check=True).stdout
A,B='9a6985a7','068c789d'
def files(c): return [f for f in g('ls-tree','-r','--name-only',c,'gym/card-year').split() if f.endswith('.rs')]
fn=re.compile(r'^(\s*)(?:pub(?:\([a-z]+\))?\s+)?fn\s+(\w+)',re.M)
def fns(src):
    """name -> (attrs, body text) for every fn; body until the closing brace at the same indent"""
    out={}
    L=src.split('\n')
    for i,l in enumerate(L):
        m=re.match(r'^(\s*)(?:pub(?:\([a-z:]+\))?\s+)?(?:const\s+)?(?:unsafe\s+)?fn\s+(\w+)',l)
        if not m: continue
        ind=m[1]; j=i
        if not re.search(r'\{.*\}\s*$',l):
            j=i+1
            while j<len(L) and L[j].rstrip()!=ind+'}': j+=1
        k=i-1; at=[]
        while k>=0 and re.match(r'^\s*(#\[|//)',L[k]): at.append(L[k].strip()); k-=1
        out.setdefault(m[2],[]).append((at,'\n'.join(L[i:j+1])))
    return out
ta,tb={}, {}
for c,d in((A,ta),(B,tb)):
    for f in files(c):
        for n,v in fns(g('show',f'{c}:{f}')).items():
            for at,body in v: d.setdefault(f,{}).setdefault(n,[]).append((any(re.match(r'#\[(test|should_panic)',x) for x in at),any('ignore' in x for x in at),body))
def tests(d): return {(f,n):v for f,x in d.items() for n,v in x.items() if any(t[0] for t in v)}
a,b=tests(ta),tests(tb)
print('tests',len(a),len(b)); print('ignored A',[k for k in a if any(t[1] for t in a[k])],'B',[k for k in b if any(t[1] for t in b[k])])
gone=[k for k in a if k not in b]
print('\nGONE or moved',len(gone))
bn={}
for f,n in b: bn.setdefault(n,[]).append(f)
for k in gone: print('  ',k,'->',bn.get(k[1]))
ch=[k for k in a if k in b and [t[2] for t in a[k]]!=[t[2] for t in b[k]]]
print('\nBODY CHANGED',len(ch))
for k in ch:
    print('=====',k)
    for l in difflib.unified_diff('\n'.join(t[2] for t in a[k]).split('\n'),'\n'.join(t[2] for t in b[k]).split('\n'),lineterm='',n=0):
        if not l.startswith(('---','+++','@@')): print(l[:260])
print('\nHELPERS CHANGED in test files')
for f in ta:
    if not re.search(r'tests?[/.]|_tests|tests\.rs|fakes',f): continue
    for n,v in ta[f].items():
        if (f,n) in a: continue
        w=tb.get(f,{}).get(n)
        if w is None: print('== helper gone',f,n)
        elif [t[2] for t in v]!=[t[2] for t in w]:
            print('== helper',f,n)
            for l in difflib.unified_diff('\n'.join(t[2] for t in v).split('\n'),'\n'.join(t[2] for t in w).split('\n'),lineterm='',n=0):
                if not l.startswith(('---','+++','@@')): print(l[:220])
