import re,sys,difflib
t=open(sys.argv[1]).read().split('## Left')[1].split('\n## Settled')[0]
for b in t.split('\n### ')[1:]:
    h,r=b.split('\n',1); m=re.match(r'- base: (.*?)\n- line: (.*?)\n- new: (.*)',r,re.S)
    if not m: print(h,'??'); continue
    a,o,n=[re.findall(r'\w+|\s+|[^\w\s]',x) for x in m.groups()]
    def d(x,y): return ' ; '.join('"%s"->"%s"'%(''.join(x[max(0,i-3):j+2])[:110],''.join(y[max(0,k-3):l+2])[:170]) for g,i,j,k,l in difflib.SequenceMatcher(None,x,y,autojunk=False).get_opcodes() if g!='equal')
    print(h,'\n   L',d(a,o)[:420],'\n   N',d(a,n)[:420])
