import subprocess,re,sys
R='/tmp/claude-1000/s/932045526554/scratchpad/insp/nc'
def g(*a): return subprocess.run(['git','-C',R,*a],capture_output=True,text=True,check=True).stdout
def specs(c):
    d={}
    for f in g('ls-tree','-r','--name-only',c,'docs/intent/').split():
        if f.endswith('-specs.md'):
            for l in g('show',f'{c}:{f}').splitlines():
                m=re.match(r'\s*[-*]\s*\[(.)\]\s*\**`?([A-Z][A-Z0-9-]+-\d+)`?\**:?\s*(.*)',l)
                if m: d.setdefault(m[2],[]).append((m[1],m[3],f))
    return d
A,B,P='9a6985a7','068c789d','814727b5'
a,b,p=specs(A),specs(B),specs(P)
print('lines',len(a),len(b),'dups',[k for k in b if len(b[k])>1])
from collections import Counter
print('markers A',Counter(v[0][0] for v in a.values()),'B',Counter(v[0][0] for v in b.values()))
gone=[k for k in a if k not in b]; new=[k for k in b if k not in a]
print('removed',gone); print('new',len(new),Counter(b[k][0][0] for k in new))
ch=[k for k in a if k in b and a[k][0][0]!=b[k][0][0]]
print('marker changed',len(ch)); 
for k in ch: print('  ',k,a[k][0][0],'->',b[k][0][0])
tx=[k for k in a if k in b and a[k][0][1]!=b[k][0][1]]
print('text changed',len(tx),' '.join(tx))
cl=[k for k in b if (k in p and p[k][0][0]!=b[k][0][0]) or k not in p]
print('closing commit moved',len(cl)); print(' '.join(cl))
print('still open in B among new/changed',[k for k in b if b[k][0][0]!='x' and (k not in a or k in tx or k in ch)])
with open(sys.argv[1],'w') as o:
    for k in new+ch+tx: o.write(f"{k}\t{a[k][0][0] if k in a else '-'}\t{b[k][0][0]}\t{'closing' if k in cl else ''}\t{b[k][0][2].split('/')[-1]}\t{b[k][0][1]}\n")
