"""19.md from its written head, the results of the checks and the annexes.  usage: page19.py MERGE-ID OUT"""
import os,re,sys
W=os.path.expanduser('~/projects/cy-scratch/join-work/'); H=W+'w19/'
res={}
for d in ('w3','w5','w6'):
    for l in open(W+'reports/%s/A'%d):
        m=re.match(r'(\S+) exit (\d+) (\d+) s: (.*)',l)
        if m: res[m[1]]=(d,m[2],m[3],m[4])
cmd={}
for f in ('l1','h1','h2','h3','h4','h5','h6','h7','h8','h9','h10','h11','h12'):
    for l in open(W+f+'.txt'):
        if l.strip(): n,c=l.strip().split(' ',1); cmd[n]=re.sub(r'/home/\S*?/steps/|\s/home/\S+|\s\$WORK\S*','',c)
t=open(H+'19-head.md').read().replace('@MERGE@',sys.argv[1])
t+='\n## Checks\n\nScripts under `gym/card-year/third-model/`, run in the light queue. "p" and "q" are clones made from the same scripts before the merge, "m" is the merge. "p" differs from "m" in row 2 of S119, in `openings_prose.py` and in the lists of `joined/` that the checks there found wanting; "q" differs in one comma of `REFUND-022` and in `chip` of `joined_vectors.py`. Seconds are on a busy machine.\n\n| Check | At | Exit | s | Last line |\n|---|---|---|---|---|\n'
for n,c in cmd.items():
    if n in res: d,x,s,l=res[n]; t+='| `%s` | %s | %s | %s | %s |\n'%(c,{'w3':'p','w5':'q','w6':'m'}[d],x,s,l.replace('|','\\|')[:170])
    else: t+='| `%s` | | not run | | |\n'%c
t+=open(H+'19-tail.md').read()+'\n'+open(H+'19-annex.md').read()
open(sys.argv[2],'w').write(t); print([ (n,res.get(n,('','-'))[1]) for n in cmd if res.get(n,('','-'))[1]!='0'])
