"""For every requirement line in a list: which test functions cite it (@spec above a #[test]), and which code."""
import re,sys,os,collections
root=sys.argv[1]; ids=[re.search(r'\*\*(NC-[A-Z0-9-]+)\*\*',l).group(1) for l in open(sys.argv[2]) if l.startswith('+')]
t=collections.defaultdict(list); c=collections.defaultdict(list)
for dp,_,fs in os.walk(root+'/gym/card-year'):
    for f in fs:
        if not f.endswith('.rs'): continue
        p=dp+'/'+f; L=open(p).read().split('\n')
        for i,l in enumerate(L):
            m=re.match(r'\s*//.*@spec (.*)',l)
            if not m: continue
            names=re.findall(r'NC-GYM-CARD-[A-Z]+(?:-[A-Z]+)*-\d+',m.group(1))
            test=False; fn=None
            for k in range(i+1,min(i+25,len(L))):
                if '#[test]' in L[k]: test=True
                mm=re.search(r'\bfn (\w+)',L[k])
                if mm: fn=mm.group(1); break
            for n in names: (t if test else c)[n].append(f'{os.path.relpath(p,root+"/gym/card-year")}::{fn}')
for i in ids:
    print(i[12:],'TESTS',len(t[i]),'|',' ; '.join(t[i][:6]) or 'NONE code: '+' ; '.join(c[i][:3]))
