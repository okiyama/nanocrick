# The 30 new lines of the edge audit (INSPECT.md): seed 24 over the new ids in file order.
import subprocess,re,random
D='docs/intent/gym/card-year'; P=re.compile(r'^- \[(.)\] \*\*(NC-[A-Z0-9-]+)\*\* — (.*)$',re.M); G=['git','-C','/home/julian/Projects/nanocrick']
def g(c):
    d={}
    for f in subprocess.check_output(G+['ls-tree','-r','--name-only','e416ff03',D],text=True).split():
        if f.endswith('-specs.md'):
            for m,i,t in P.findall(subprocess.run(G+['show',f'{c}:{f}'],capture_output=True,text=True).stdout): d[i]=t
    return d
a,b=g('8836746e'),g('e416ff03'); random.seed(24)
for i in sorted(random.sample([i for i in b if i not in a],30)): print(i,'|',b[i],'\n')
