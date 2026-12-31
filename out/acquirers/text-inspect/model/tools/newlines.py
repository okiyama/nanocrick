import subprocess,re,random,glob,os
W=os.path.dirname(os.path.abspath(__file__))+'/../au'
base=subprocess.run(['git','-C',W,'merge-base','c9e66137','00c684b7'],capture_output=True,text=True).stdout.strip()
def g(rev):
    o={}
    for f in subprocess.run(['git','-C',W,'ls-tree','-r','--name-only',rev,'docs/intent/gym/card-year'],capture_output=True,text=True).stdout.split():
        if f.endswith('-specs.md'):
            for l in subprocess.run(['git','-C',W,'show',f'{rev}:{f}'],capture_output=True,text=True).stdout.split('\n'):
                m=re.match(r'- \[.\] \*\*NC-GYM-CARD-([A-Z-]+-\d+)\*\* — (.*)',l)
                if m:o[m[1]]=m[2]
    return o
b,h=g('c9e66137'),g('00c684b7'); new={k:v for k,v in h.items() if k not in b}
fam={}
for k in new: fam.setdefault('ACQ' if 'ACQUIRER' in k else k.split('-')[0],[]).append(k)
print({k:len(v) for k,v in fam.items()},len(new))
z=random.Random(1919); s=[]
for k,n in dict(ACQ=12,ENGINE=5,WORLD=7,PROOF=6).items(): s+=sorted(z.sample(sorted(fam[k]),n))
for k in s: print(k+': '+new[k]+'\n')
