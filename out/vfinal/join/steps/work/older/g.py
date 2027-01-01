"""g.py REGEX GLOB [WIDTH]: each hit with WIDTH characters around it, NC-GYM-CARD- left out"""
import re,sys,glob
w=int(sys.argv[3]) if len(sys.argv)>3 else 110
for f in sorted(glob.glob(sys.argv[2],recursive=True)):
    for n,l in enumerate(open(f,encoding='utf-8'),1):
        l=l.replace('NC-GYM-CARD-','').rstrip('\n'); last=-1
        for m in re.finditer(sys.argv[1],l):
            if m.start()<last: continue
            last=m.end()+w; h=re.match(r'- \[.\] \*\*([A-Z0-9-]+)\*\*',l)
            print(f"{f.split('/')[-1][:-3]}:{n}:{h[1] if h else ''}: {l[max(0,m.start()-w):last]}")
