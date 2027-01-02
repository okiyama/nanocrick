import re,sys,glob
ids=set()
for a in sys.argv[2].split(','):
    p,_,r=a.rpartition('-'); x,_,y=r.partition('..'); ids|={'%s-%03d'%(p,i) for i in range(int(x),int(y or x)+1)}
for f in sorted(glob.glob(sys.argv[1]+'/docs/intent/gym/card-year/**/*-specs.md',recursive=True)):
    for l in open(f,encoding='utf-8'):
        m=re.match(r'- \[.\] \*\*NC-GYM-CARD-(?:ENGINE-|RULES-)?([A-Z0-9-]+)\*\*',l)
        if m and m[1] in ids: print(l.replace('NC-GYM-CARD-','').rstrip()[6:int(sys.argv[3]) if len(sys.argv)>3 else None])
