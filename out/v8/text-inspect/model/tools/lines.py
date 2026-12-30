import subprocess,re,sys
W='/home/julian/Projects/nanocrick-v8-text'
A,B='8836746e','0b46ff5a'
def files(r): return [f for f in subprocess.run(['git','-C',W,'ls-tree','-r','--name-only',r,'docs/intent'],capture_output=True,text=True).stdout.split('\n') if f.endswith('.md')]
def show(r,f): return subprocess.run(['git','-C',W,'show',f'{r}:{f}'],capture_output=True,text=True).stdout
pat=re.compile(r'^- \[(.)\] \*\*(NC-[A-Z0-9-]+)\*\* — (.*)$')
def lines(r):
    d={}; dup=[]
    for f in files(r):
        for l in show(r,f).split('\n'):
            m=pat.match(l)
            if m:
                if m[2] in d: dup.append(m[2])
                d[m[2]]=(f,m[1],m[3])
            elif re.match(r'^\s*- \[.\]',l) and 'NC-' in l: print('odd',r,f,l[:100])
    return d,dup
if __name__=='__main__':
    a,da=lines(A); b,db=lines(B)
    print(len(a),len(b),'dups',da,db)
    print('lost',[k for k in a if k not in b]); 
    new=[k for k in b if k not in a]; print('new',len(new),'not open',[k for k in new if b[k][1]!=' '])
    ch=[k for k in a if k in b and a[k]!=b[k]]
    print('changed',len(ch),'marker changed',[k for k in ch if a[k][1]!=b[k][1]], 'x changed',sum(a[k][1]=='x' for k in ch))
    pg=open('/home/julian/Projects/nanocrick-notes/out/v8/text/FOR-INSPECTOR.md').read()
    def exp(t):
        return t
    miss=[k for k in ch if k.replace('NC-GYM-CARD-','') not in pg and k.split('-',3)[-1] not in pg]
    print('changed, not named on page',len(miss),miss[:80])
    from collections import Counter
    print(Counter(k.rsplit('-',1)[0] for k in new)); print(Counter((k.rsplit('-',1)[0],a[k][1]) for k in ch))
    # refs
    allt={f:show(B,f) for f in files(B) if 'gym/card-year' in f}
    bad=set()
    for f,t in allt.items():
        for m in re.finditer(r'NC-GYM-CARD-[A-Z]+(?:-[A-Z]+)?-\d+|\b(?:RULES|ENGINE)-[A-Z]+-\d{2,4}\b|\b(?:WORLD|PROOF)-\d{2,4}\b',t):
            k=m[0] if m[0].startswith('NC') else 'NC-GYM-CARD-'+m[0]
            if k not in b: bad.add((f.split('/')[-1],m[0]))
    print('dangling',sorted(bad)[:30])
