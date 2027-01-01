import re,sys,glob,collections
sys.path.insert(0,'..')
from w13 import w13
c=collections.Counter(); shown=[]
for f in sorted(glob.glob('docs/intent/gym/card-year/**/*.md',recursive=True)):
    t=open(f,encoding='utf-8').read(); u=w13(t)
    if u==t: continue
    for n,(a,b) in enumerate(zip(t.split('\n'),u.split('\n')),1):
        if a!=b:
            c[f[26:]]+=1
            for m in re.finditer(r'12, 13, 17|to 13, 17|12\|13\|17',b):
                x=b[max(0,m.start()-60):m.end()+25]
                if '12, 13, 17' in m[0] and not re.search(r'(version|versions|`R` is|rules_version`?( is)?|when it is|where it is|of|is none of)[^.;]{0,60}$',b[max(0,m.start()-60):m.start()]): shown.append((f[26:],n,x))
    if '--write' in sys.argv: open(f,'w',encoding='utf-8').write(u)
print(c); print(len(shown)); [print(*s) for s in shown[:80]]
