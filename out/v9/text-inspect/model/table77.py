"""The table of refunds-design 7.7 by my own figure (left83.figure) from the bytes of my model's table."""
import re, sys; import stated_v9 as s9; from left83 import figure
R=s9.FILE.replace('refunds-examples','refunds-design'); t=open(R).read(); t=t[t.index('### 7.7 '):t.index('## 8. ')]
ex={n:b for n,_,b in s9.examples(open(s9.FILE).read())}
for n,at,sl,want in re.findall(r'^\| (RF\d+) \| (\d+ \w+ \d\d:\d\d) \| (\d+) \| ([\d,]+) \|',t,re.M):
    run=re.search(r'^Run: (.*)$',ex[n],re.M)[1]; R9,p=s9.params(run); m=s9.Model(R9,p)
    for ts,_,b,tag in s9.stream(p,run,ex[n]):
        if ts<=s9.when(at): m.apply(b)
    print(n,at,sl,want,figure(p,bytes(m.table),0,int(sl)-p.approval(0,0)))
