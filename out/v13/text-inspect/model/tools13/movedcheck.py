import re,sys,difflib,collections
src=open('/home/julian/Projects/nanocrick-notes/out/v13/text/moved.py').read().split('for area, ns in moved.items():\n    ids')[0]
sys.argv=['x','bfd00922']; exec(src)
chg=[i for i in base if mine[i]!=base[i]]
print('changed & moved:',*[f'{i}>{there[i].rsplit("-",1)[1]}' for i in chg if there[i]!=i])
low=sorted((round(like(base[i],line.get(there[i])),2),i,there[i]) for i in base if like(base[i],line.get(there[i]))<.8)
print(len(low),'with likeness under 0.8 at the mapped place')
import collections
words=lambda s:set(re.findall(r'[A-Za-z_`§0-9.]+',s))
LW={k:words(v) for k,v in line.items()}
def best(i):
    w=words(base[i]); c=sorted(LW,key=lambda k:-len(w&LW[k])/max(1,len(w|LW[k])))[:12]
    return max((round(like(base[i],line[k]),2),k) for k in c)
for r,i,j in low: 
    b=best(i); print(r,i,'->',j,'CHANGED BY 13' if i in chg else '','best elsewhere',b if b[1]!=j else '-')
# all changed lines: is a different id strictly better?
bad=0
for i in chg:
    b=best(i); m=round(like(base[i],line.get(there[i])),2)
    if b[1]!=there[i] and b[0]>m: bad+=1; print('CHANGED, better elsewhere',i,there[i],m,b)
print('changed lines checked',len(chg),'better elsewhere',bad)
miss=[i for i in ('ENGINE-RUN-231','PROOF-1327','WORLD-468')]
for i in miss:
    a,n=i.rsplit('-',1); j=f'{a}-{int(n)+OFF[a]:03d}'; print(i,'\n  base:',base[i][:420],'\n  same id there:',line.get(i,'')[:420],'\n  +off:',j,line.get(j,'')[:420],'\n best',best(i))
