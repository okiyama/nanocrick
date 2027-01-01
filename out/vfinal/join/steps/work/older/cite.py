# lines that hold at versions >= 11 (R 11+, 12.., 17.., 20.., 21) and mention R=10, or an id that ends at 10
import re,glob
D='docs/intent/gym/card-year/'
L={}
for p in sorted(glob.glob(D+'**/*specs.md',recursive=True)):
    for l in open(p,encoding='utf-8'):
        m=re.match(r'- \[(.)\] \*\*NC-GYM-CARD-(?:RULES-)?([A-Z-]+\d+)\*\* — (.*)',l)
        if m: L[m[2]]=(p[len(D):],m[3])
def hi(t):
    m=re.search(r'(?:run parameter )?`R` is ([^,]*?),|rules version(?: of the manifest)? is ([^,]*?),',t)
    s=(m[1] or m[2]) if m else ''
    if 'or lower' in s: return 0,int(re.search(r'\d+',s)[0])
    n=[int(x) for x in re.findall(r'\d+',s)]
    if not n: return 5,99
    return (n[0],99) if 'or higher' in s else (n[0],n[-1])
ended={k for k,(p,t) in L.items() if hi(t)[1] in range(5,11) and hi(t)[0]>0}
if __name__=='__main__':
    for k,(p,t) in L.items():
        lo,h=hi(t)
        if h<11 or k.startswith(('DISP','CARD')): continue
        c=[x for x in re.findall(r'`([A-Z-]+-\d+)`',t) if x in ended]
        r=re.findall(r'`R` ?(?:=|is) ?(?:9|10)\b|`R = (?:9|10)`|version (?:9|10)\b|\((?:9|10)\)',t)
        if (c or r) and (lo>=11 or lo>=9 and c or r and lo<11): print(k,(lo,h),c,r)
