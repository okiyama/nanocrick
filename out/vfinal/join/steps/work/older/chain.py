import re,glob,subprocess,sys
W=sys.argv[1] if len(sys.argv)>1 else 'line13'
D=W+'/docs/intent/gym/card-year/'
T={};succ={}
for p in sorted(glob.glob(D+'**/*specs.md',recursive=True)):
    s=open(p,encoding='utf-8').read(); 
    for m in re.finditer(r'^- \[(.)\] \*\*NC-GYM-CARD-(?:RULES-)?([A-Z-]+\d+)\*\* — (.*)$',s,re.M): T[m[2]]=m[3]
    for row in re.findall(r'^\| (`[^|]*) \| ([^|]*) \|$',s,re.M):
        l,r=[re.findall(r'`(?:NC-GYM-CARD-)?(?:RULES-)?([A-Z]+(?:-[A-Z]+)?-\d+)`',c) for c in row]
        for a in l:
            for b in r: succ.setdefault(a,[]).append(b)
def bound(t):
    m=re.search(r'(?:run parameter )?`R` is ([^,]*?),|rules version(?: of the manifest)? is ([^,]*?),',t); return (m[1] or m[2]) if m else '?'
if __name__=='__main__':
    ids=sys.argv[2].split(',')
    for i in ids:
        seen=[]
        def go(x,d):
            print('  '*d+x,'['+bound(T.get(x,''))+']'); seen.append(x)
            for y in succ.get(x,[]):
                if y not in seen: go(y,d+1)
        go(i,0)
