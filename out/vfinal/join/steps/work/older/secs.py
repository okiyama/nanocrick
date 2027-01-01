import re,collections,glob
c=collections.Counter(); ex={}
for f in glob.glob('add-*.txt'):
    for l in open(f):
        for m in re.finditer(r'(?:§|[Ss]ections? )(1[0-9]|2\d)(\.\d+)?',l):
            pre=l[max(0,m.start()-45):m.start()]
            pre=re.sub(r'\d+','N',pre); k=' '.join(pre.split()[-3:]); c[k[-34:]]+=1; ex.setdefault(k[-34:],(f[4:-4],l[max(0,m.start()-60):m.end()+25].strip()))
print(sum(c.values()),len(c))
for k,n in c.most_common(75): print(n,repr(k),ex[k])
