import subprocess,re,sys,glob,collections
W='/home/julian/Projects/nanocrick-changes-text'; B,H='8836746e','e416ff03'; D='docs/intent/gym/card-year'
def files(c): return [f for f in subprocess.check_output(['git','-C',W,'ls-tree','-r','--name-only',c,D],text=True).split() if f.endswith('.md')]
show=lambda c,f: subprocess.check_output(['git','-C',W,'show',f'{c}:{f}'],text=True)
def lines(c):
    d={}; dup=[]
    for f in files(c):
        for l in show(c,f).split('\n'):
            m=re.match(r'- \[(.)\] \*\*(NC-[A-Z0-9-]+)\*\* — (.*)',l)
            if m:
                if m[2] in d: dup.append(m[2])
                d[m[2]]=(m[1],m[3],f)
    return d,dup
b,db=lines(B); h,dh=lines(H)
new=[i for i in h if i not in b]; lost=[i for i in b if i not in h]; ch=[i for i in b if i in h and b[i][1]!=h[i][1]]; mk=[i for i in b if i in h and b[i][0]!=h[i][0]]
print(len(b),len(h),'dup',db,dh,'new',len(new),'lost',lost,'changed',len(ch),'x',sum(h[i][0]=='x' for i in ch),'marker changed',mk,'new not [ ]',[i for i in new if h[i][0]!=' '],'shall!=1',[i for i in new if len(re.findall(r'\bshall\b',h[i][1]))!=1])
page=open('/home/julian/Projects/nanocrick-notes/out/account-changes/text/FOR-INSPECTOR.md').read(); pl=['NC-GYM-CARD-'+x for x in re.findall(r'^- ((?:ENGINE|PROOF|RULES|WORLD)[A-Z0-9-]+) \[.\]',page,re.M)]
norm=lambda i:i.replace('NC-GYM-CARD-','')
print('page list = diff',sorted(pl)==sorted(ch),set(pl)^set(ch))
# classify word changes
import difflib
odd=[]
for i in ch:
    x,y=b[i][1].split(),h[i][1].split(); ops=[(' '.join(x[a:b2]),' '.join(y[c:d2])) for t,a,b2,c,d2 in difflib.SequenceMatcher(None,x,y,False).get_opcodes() if t!='equal']
    ok=all(re.fullmatch(r"((or|and|nor|neither|either|none|of|is|not|§15.1|§16.1|§2.7|`?R`? ?=? ?|versions?|7|24|5|,|or higher)[ ,.);:`]*)*",o+' '+n) for o,n in ops)
    if not ok: odd.append((i,ops))
for i,o in odd: print(h[i][0],norm(i),o)
allids=set(h); docs='\n'.join(show(H,f) for f in files(H) if not f.endswith('-specs.md')); specs='\n'.join(show(H,f) for f in files(H) if f.endswith('-specs.md'))
print('network names in specs',[f for f in files(H) if f.endswith('specs.md') and re.search('mastercard|visa\\b|amex',show(H,f),re.I)])
