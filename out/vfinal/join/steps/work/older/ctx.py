import re,glob,collections
F=r'(?:OPS|RUN|TICK|SETTLE|WORLD|PROOF)'
c=collections.Counter(); ex={}
for f in sorted(glob.glob('add-*.txt')):
    for l in open(f):
        for m in re.finditer(F+r'[-_ ]?\d{3,4}`?(\)?(?:,| to| and| or|\.\.| –| ‑|/|-)[^A-Za-z0-9]{0,4}-?\d{2,4}\b)',l):
            k=re.sub(r'\d+','N',m.group(0)); k=re.sub(F,'X',k); c[k]+=1; ex.setdefault(k,(f,l[max(0,m.start()-20):m.end()+30].strip()))
        for m in re.finditer(r'\b([a-z]+[_-]?)?(ops|run|tick|settle|world|proof)[-_]?\d{3,4}\b',l):
            k='low:'+re.sub(r'\d+','N',m.group(0)); c[k]+=1; ex.setdefault(k,(f,l[max(0,m.start()-20):m.end()+30].strip()))
for k,n in c.most_common(): print(n,k,ex[k])
