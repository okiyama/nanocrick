import re,subprocess,collections,sys
R='/home/julian/Projects/nanocrick-v3-text/'; base='b5b6ad75'
fs=[f'docs/intent/gym/card-year/{x}/{x}-specs.md' for x in('rules','engine','proof','world')]
pat=re.compile(r'^- \[(.)\] \*\*(NC-GYM-CARD-[A-Z]+(?:-[A-Z]+)*-\d+)\*\* — (.*)$')
def parse(t):
    d=collections.OrderedDict();dup=[]
    for l in t.split('\n'):
        if l.startswith('- ['):
            m=pat.match(l); assert m,l[:120]
            if m[2] in d: dup.append(m[2])
            d[m[2]]=(m[1],m[3])
    return d,dup
new={};old={}
for f in fs:
    d,dup=parse(open(R+f,encoding='utf8').read()); assert not dup,dup; assert not set(d)&set(new); new.update(d)
    d,dup=parse(subprocess.run(['git','-C',R,'show',f'{base}:{f}'],capture_output=True,text=True).stdout); old.update(d)
add=[i for i in new if i not in old]; ch=[i for i in new if i in old and new[i]!=old[i]]; gone=[i for i in old if i not in new]
fam=lambda i:re.sub(r'^NC-GYM-CARD-|-\d+$','',i)
print(len(new),'ids unique; gone',gone); print('added',collections.Counter(map(fam,add))); print('changed',collections.Counter(map(fam,ch)))
print('markers changed',[(i,old[i][0],new[i][0]) for i in ch if old[i][0]!=new[i][0]],'added not open',[i for i in add if new[i][0]!=' '])
if len(sys.argv)>1:
    for i in add: print('+',i)
    for i in ch: print('~',i,new[i][0])
# ids cited in docs must exist
alld=subprocess.run(['git','-C',R,'grep','-ohE',r'NC-GYM-CARD-(RULES|ENGINE|PROOF|WORLD)(-[A-Z]+)*-[0-9]+','--','docs/intent/gym/card-year','gym/card-year/README.md'],capture_output=True,text=True).stdout.split()
print('cited but missing',sorted({x for x in alld if x not in new}))
