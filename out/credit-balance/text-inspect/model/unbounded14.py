"""Older [x] lines at the head that name no upper bound of the rules version: version 14 is covered by them."""
import json,re,subprocess,collections,sys
G='/home/julian/Projects/nanocrick-v14-text'
def g(*a): return subprocess.run(['git','-C',G,*a],capture_output=True,text=True).stdout
L=re.compile(r'^- \[(.)\] \*\*(NC-[A-Z0-9-]+-\d+)\*\* — (.*)$',re.M)
def load(H):
    t=collections.OrderedDict()
    for f in g('ls-tree','-r','--name-only',H,'docs/intent/gym/card-year').split():
        if f.endswith('-specs.md'):
            for m in L.finditer(g('show',f'{H}:{f}')): t[m[2]]=(m[1],m[3],f.split('/')[-1])
    return t
b,h=load('c9e66137'),load('8e963b2b')
x=[i for i in h if i in b and h[i][0]=='x']
up=re.compile(r"or lower|\bbelow\b (?=\d+ )|versions? (is )?\d+ to \d+|`R`? is \d+ to \d+|`R`? is \d+ or \d+\b|is (?:one of )?\d+(?:, \d+)*(?: to \d+)?,? (?:or|and) \d+\b(?! or higher)|`R = \d+`|`R`? is \d+(?! or higher|\d| to)|rules version (is )?\d+(?! or higher|\d)|versions \d|rules_version`? (is|of) \d+(?! or higher)")
low=re.compile(r'(\d+) or higher')
cat=collections.OrderedDict((k,[]) for k in ('upper','higher','none'))
for i in x:
    s=h[i][1]
    k='higher' if low.search(s) and not re.search(r'or lower|\d+ to \d+(?=[ ,])',s) else 'upper' if up.search(s) else 'none'
    cat[k].append(i)
print(len(h),len(x),{k:len(v) for k,v in cat.items()})
for k,v in cat.items(): print(k,dict(collections.Counter(i.rsplit('-',1)[0][13:] for i in v)))
json.dump({'cat':cat,'t':{i:h[i][1] for i in x}},open(sys.argv[1],'w'))
