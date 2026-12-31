"""The sample of the edge audit (every eighth new line in the order of the files, from the fourth), and a script that
finds new lines that may state more than one behaviour, carry a layout, or list cases."""
import json,re,subprocess,sys,collections
G='/home/julian/Projects/nanocrick-v14-text'; H='8e963b2b'
def g(*a): return subprocess.run(['git','-C',G,*a],capture_output=True,text=True).stdout
L=re.compile(r'^- \[(.)\] \*\*(NC-[A-Z0-9-]+-\d+)\*\* — (.*)$',re.M)
t=collections.OrderedDict()
for f in g('ls-tree','-r','--name-only',H,'docs/intent/gym/card-year').split():
    if f.endswith('-specs.md'):
        for m in L.finditer(g('show',f'{H}:{f}')): t[m[2]]=(m[1],m[3])
new=[i for i in t if i in set(json.load(open(sys.argv[1]))['new'])]
s=new[3::8][:30]
sh=lambda i:i.replace('NC-GYM-CARD-','')
if sys.argv[2]=='sample':
    for i in s: print(sh(i),'|',t[i][1],'\n')
else:
    n=collections.Counter()
    for i in new:
        x=t[i][1]; k=[]
        if len(re.findall(r'\bshall\b',x))>1: k.append('shall x%d'%len(re.findall(r'\bshall\b',x)))
        if len(re.findall(r'`\d+(?:\.\.\d+)?`',x))>=3: k.append('layout')
        if x.count(';')>=2 or len(x.split(','))>=6: k.append('list')
        if len(x.split())>70: k.append('long %d'%len(x.split()))
        for q in k: n[q.split()[0]]+=1
        if k: print(sh(i),k)
    print(len(new),n)
