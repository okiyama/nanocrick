"""B-123 in joined model B"""
import sys
p=sys.argv[1]+'/gym/card-year/third-model/joined/joined_b.py'; s=open(p).read()
a="self.g(k, 32, 4) - sum(b.new for b in here if b.item == k)) for k"; c="        self.unsettled = 0                                  # money of this step"
ok=s.count(a)==1 and s.count(c)==1
if ok: open(p,'w').write(s.replace(a,"self.g(k, 32, 4) - self.took[k]) for k").replace(c,"        self.took = took\n"+c))
print('b123 bad',0 if ok else 1)
