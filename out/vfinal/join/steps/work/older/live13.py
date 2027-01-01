import sys,re; sys.path.insert(0,'..')
from cite import L,hi
ids=[]
for i,(f,t) in L.items():
    if 'rules/' not in f or 'approval-kinds' in f: continue
    lo,h=hi(t)
    if (h or 99)<13 or (lo or 1)>21: continue
    if re.search(r'APPROVAL|settlement step|V\d|expir|`hold`|confirm rule|release rule|\bopen\b',t): ids.append((i,f.split('/')[-1],lo,h,len(t)))
if __name__=='__main__':
    import collections; print(len(ids),sum(x[4] for x in ids),collections.Counter(x[1] for x in ids))
