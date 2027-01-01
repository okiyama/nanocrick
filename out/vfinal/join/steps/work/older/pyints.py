import re,subprocess,io,tokenize
R='/home/julian/Projects/nanocrick'
def git(*a): return subprocess.run(['git','-C',R,*a],capture_output=True,text=True,errors='replace').stdout
K={'v7':(54,68,14,15),'v8':(69,72,17,18),'v9':(69,79,16,16),'fop':(65,75,17,19),'v11':(73,82,19,21),'v12':(76,84,20,21),'v13':(69,79,16,18),'v14':(80,92,17,18),'rate':(73,77,19,20),'standin2':(65,74,17,17),'openings':(69,72,16,16),'acq':(80,89,0,0),'statement':(73,85,19,22)}
for l in open('br.txt'):
    b,p=l.split(); k=b[:-5]
    if k not in K: continue
    lo,hi,c1,c2=K[k]; mb=git('merge-base',p,'cc/'+b).strip()
    for f in git('diff','--name-only','--diff-filter=A',mb,'cc/'+b,'--','gym').split():
        if not f.endswith('.py'): continue
        src=git('show','cc/'+b+':'+f); seen=set()
        for t in tokenize.generate_tokens(io.StringIO(src).readline):
            if t.type==tokenize.NUMBER and t.string.isdigit():
                n=int(t.string)
                if (lo<=n<=hi or c1<=n<=c2) and t.start[0] not in seen:
                    seen.add(t.start[0]); print(k,f.split('/')[-1],t.start[0],t.line.strip()[:170])
