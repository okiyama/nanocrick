import sys,itertools
sys.path.insert(0,sys.argv[1]); import joined_cases as c, joined_rows as r, joined_misread as jm, joined_a, joined_b
ca=r.cases()
for n in ('RO10','RO11'):
    print(n,'A',c.play(lambda p: joined_a.Model(**p),ca[n]),'B',c.play(lambda p: joined_b.Model(**p),ca[n]))
for p in jm.A:
    if p[1]==16:
        out=[]
        for n in [k for k in ca if k.startswith('RO')]:
            try: bad=c.play(jm.planted('A',p[3:]),ca[n])[1]
            except Exception as e: bad=type(e).__name__
            if bad: out.append(n)
        print(p[0],'|',' '.join(out) or '-')
d=sum(joined_a.split(P,S,O,m,t)!=joined_a.split(P,S,O,min(m,S+O),t) for P in range(16) for S in range(7) for O in range(7) for m in range(16) for t in (0,1))
print('divisions that differ with the minimum unlowered',d)
