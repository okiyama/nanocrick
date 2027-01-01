import re,subprocess
L=open('../lists.15.txt').read().split('\n')
files=['world/world-specs.md','proof/proof-specs.md','engine/engine-specs.md','rules/rules-specs.md']
T={}
for f in files:
    s=subprocess.run(['git','show','join/pay-text:docs/intent/gym/card-year/'+f],capture_output=True,text=True).stdout
    for m in re.finditer(r'^- \[.\] \*\*(\S+)\*\* — (.*)$',s,re.M): T[m[1]]=m[2]
a=b=c=0
for l in L:
    m=re.search(r'- \[.\] \*\*(\S+)\*\* — (.*)$',l)
    if not m: print('NOID',l[:230]); continue
    if m[1] not in T: c+=1; continue
    if '15' in T[m[1]]: a+=1
    else: b+=1; print('NO15',m[1],T[m[1]][:420])
print(a,b,c)
