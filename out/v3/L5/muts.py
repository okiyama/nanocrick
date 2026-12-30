#!/usr/bin/env python3
"""The mutants of version 3 as the list has them: build (compile only), then run the named and the silent test."""
import subprocess,sys,re,os,shutil,json
X='/tmp/claude-1000/s/932045526554/scratchpad/v3attacks.ZChN'; R=X+'/mut'; C=R+'/gym/card-year/'; OUT=R+'/target/muts'
ENV=dict(os.environ,PATH=os.path.expanduser('~/.cargo/bin')+':'+os.environ['PATH'],CARGO_BUILD_JOBS='4')
def entries():
    L=[l for l in open(C+'mutants/mutants.txt').read().split('\n') if not l.startswith('#')]
    out=[];e=None;k=None
    for l in L:
        if l.startswith('mutant '): e={'id':l[7:],'find':[],'replace':[],'silent':None}; out.append(e);k=None
        elif l in('find','replace'): k=l
        elif l.startswith('|') and k: e[k].append(l[1:])
        elif ' ' in l: a,b=l.split(' ',1); e[a]=b
    return [m for m in out if m['id'].startswith(('M-FEE-','M-OWED-')) or m['id'] in('M-RUN-LIMITS','M-RUN-FILES-CHANGED','M-RUN-EXPORT-STATE')]
only=sys.argv[2:]
for m in entries():
    if only and m['id'] not in only: continue
    d=f"{OUT}/{m['id']}"; tests=[t.split(' ')[1:] for t in (m['test'],m['silent']) if t]
    if sys.argv[1]=='build':
        p=R+'/'+m['file']; s=open(p).read(); f='\n'.join(m['find']); assert s.count(f)==1
        open(p,'w').write(s.replace(f,'\n'.join(m['replace'])))
        try:
            shutil.rmtree(d,ignore_errors=True); os.makedirs(d)
            for t,_ in tests:
                b=subprocess.run(['cargo','test','--no-run','-p','nc-gym-card','--test',t],cwd=R,env=ENV,text=True,stdout=subprocess.PIPE,stderr=subprocess.STDOUT)
                if b.returncode: print('NO BUILD',m['id'],re.findall(r'^error.*(?:\n.*){6}',b.stdout,re.M)[:2],flush=True); break
                shutil.copy2(R+'/'+re.findall(r'\((target/[^)]*)\)',b.stdout)[-1],f'{d}/{t}')
            else:
                shutil.copy2(R+'/target/debug/card-year',d+'/card-year'); print('built',m['id'],flush=True)
        finally: open(p,'w').write(s)
    else:
        if not os.path.exists(d+'/card-year'): print('not built',m['id']); continue
        shutil.copy2(d+'/card-year',R+'/target/debug/card-year'); r=[]
        for t,n in tests:
            o=subprocess.run([f'{d}/{t}','--exact',n],cwd=C,env=dict(ENV,CARGO_MANIFEST_DIR=C.rstrip('/')),text=True,stdout=subprocess.PIPE,stderr=subprocess.STDOUT)
            open(f'{d}/{t}.log','a').write(o.stdout); g=re.search(r'(\d+) passed; (\d+) failed',o.stdout); r.append((n,g.groups() if g else 'NO RESULT'))
        ok=r[0][1]==('0','1') and (len(r)<2 or r[1][1]==('1','0'))
        print(m['id'],'KILLED' if ok else 'NOT AS EXPECTED',r,flush=True)
