# The plants that 20 streams did not notice: 300 of the author's streams and 300 of mine.
import subprocess,sys,re
T='/tmp/claude-1000/s/932045526554/scratchpad/insp24.D0Rw'; s=open(T+'/plants.py').read(); exec(s[:s.index('def sh(')])
import os
for n,e in W:
    if n[:3] not in sys.argv[1:]: continue
    old={f:open(P+'/'+f).read() for f,_,_ in e}
    for f,a,b in e: assert old[f].count(a)==1; open(P+'/'+f,'w').write(old[f].replace(a,b))
    d=P+'/'+M
    o=subprocess.run(['nice','-n','15','python3','changes_check.py','compare','300','5000'],cwd=d,capture_output=True,text=True); m=re.search(r'(\d+) differences; (\d+) violations',o.stdout)
    q=subprocess.run(['nice','-n','15','python3','random_v24.py','300','1000','--author',d],cwd=T+'/model',capture_output=True,text=True)
    for f in old: open(P+'/'+f,'w').write(old[f])
    print(n,'| author',m and m.groups(),'| mine',[l for l in q.stdout.splitlines() if 'fault' in l][-1:],q.stderr[-150:],flush=True)
print('done')
