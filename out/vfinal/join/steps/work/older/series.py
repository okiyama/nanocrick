# defined-ish series: token at start of table row / heading / bold / requirement
import re,subprocess,collections,sys
R='/home/julian/Projects/nanocrick'
def git(*a): return subprocess.run(['git','-C',R,*a],capture_output=True,text=True,errors='replace').stdout
rows=[l.split() for l in open('br.txt')]
out=collections.defaultdict(dict)
for b,p in rows:
    mb=git('merge-base',p,'cc/'+b).strip()
    cur=None
    d=collections.defaultdict(lambda: collections.defaultdict(set))
    for l in git('diff','-U0','--no-renames',mb,'cc/'+b,'--','docs','gym',':!*.json').splitlines():
        if l.startswith('+++ '): cur=l[6:].replace('docs/intent/gym/card-year/','').replace('gym/card-year/third-model/','T/'); continue
        if not l.startswith('+'): continue
        m=re.match(r"\+(?:#+ |\| |- |\*\*|    |)[`*\"']*((?:HR-)?[A-Z]{1,3})(\d{1,3})\b",l)
        if m: d[m[1]][cur].add(int(m[2]))
    for k,v in d.items():
        out[k][b]={f:(min(s),max(s),len(s)) for f,s in v.items()}
for k in sorted(out):
    print('##',k)
    for b in out[k]: print('   ',b,'; '.join(f'{f} {a}-{z} n={n}' for f,(a,z,n) in out[k][b].items()))
