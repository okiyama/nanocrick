import subprocess,re
R='/tmp/claude-1000/s/932045526554/scratchpad/insp/nc'
def g(*a): return subprocess.run(['git','-C',R,*a],capture_output=True,text=True,check=True).stdout
A,B='9a6985a7','068c789d'
def tree(c,p): return {l.split('\t')[1]:l.split()[2] for l in g('ls-tree','-r',c,p).splitlines()}
a,b=tree(A,'gym/card-year/fixtures'),tree(B,'gym/card-year/fixtures')
print('fixture files',len(a),len(b),'changed',[k for k in a if b.get(k)!=a[k]],'new',[k for k in b if k not in a])
def pins(c):
    d={}
    for f in tree(c,'gym/card-year'):
        t=subprocess.run(['git','-C',R,'show',f'{c}:{f}'],capture_output=True).stdout.decode('utf8','replace')
        for h in re.findall(r'(?<![0-9a-fA-F])[0-9a-f]{16,128}(?![0-9a-fA-F])|0x[0-9a-fA-F_]{10,}',t): d.setdefault(h,{}).setdefault(f,0); d[h][f]+=1
    return d
p,q=pins(A),pins(B)
print('hex constants of 16 digits or more',len(p),len(q))
lost=[(h,p[h]) for h in p if h not in q]; print('lost',lost)
mv=[(h,p[h],q[h]) for h in p if h in q and any(q[h].get(f,0)<n for f,n in p[h].items())]
print('fewer in some file',len(mv)); [print('  ',m) for m in mv]
for f in ('README.md','RESULTS.md'):
    x=g('show',f'{A}:gym/card-year/{f}').split('\n'); y=g('show',f'{B}:gym/card-year/{f}').split('\n')
    m=[l for l in x if l.strip() and l not in y]; print(f,'lines of the line missing on the branch',len(m)); [print('   ',l[:170]) for l in m]
