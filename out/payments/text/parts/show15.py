import sys,re,glob; sys.path.insert(0,'/home/julian/Projects/nanocrick-notes/out/payments/text/parts')
from version import *
seen=set()
for f in sorted(glob.glob('docs/intent/gym/card-year/**/*.md',recursive=True)):
    s=open(f).read()
    for o,n in zip(s.split('\n'),fifteen(s).split('\n')):
        if o==n: continue
        if o.count('`')%2!=n.count('`')%2: print('TICKS',f,n[:200])
        for m in re.finditer(r'(is|than|nor|version|or|and) version 15',n): print('??',f[-20:],n[max(0,m.start()-60):m.end()+30])
        for m in re.finditer(r'\b15\b',n):
            c=n[max(0,m.start()-50):m.end()+30]
            if re.search(r'(is |is not |than |8 (and|or) |8,? (and|or) |version )15( or higher|,|\W)',c[30:]) and not 'ersion 15' in c: continue
            k=n[max(0,m.start()-20):m.end()+8]
            if k in seen: continue
            seen.add(k); print(f.split('/')[-1][:12],'|',c)
