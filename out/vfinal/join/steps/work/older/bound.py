# lists requirement lines whose condition on R / rules version meets a pattern
import re,sys,glob
D='docs/intent/gym/card-year/'
pat=re.compile(sys.argv[1])
for p in sorted(glob.glob(D+'**/*specs.md',recursive=True)):
    for n,l in enumerate(open(p,encoding='utf-8'),1):
        m=re.match(r'- \[(.)\] \*\*NC-GYM-CARD-(?:RULES-)?([A-Z-]+\d+)\*\* — (.*)',l)
        if m and pat.search(m[3]) and (len(sys.argv)<3 or not re.search(sys.argv[2],m[2])): print('[%s] %s: %s'%(m[1],m[2],m[3][:int(sys.argv[3]) if len(sys.argv)>3 else 400]))
