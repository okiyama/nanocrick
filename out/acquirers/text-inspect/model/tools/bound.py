"""The 163 reworded lines: would the new wording change what a version below 19 has to do?  Each word-level change is classed; what is not one of the harmless shapes is printed."""
import json,re,difflib,collections
b=json.load(open('/home/julian/Projects/nanocrick-notes/out/acquirers/text/bound.json')); r=json.load(open('reword.json'))
mine={k:v for k,v in (r['ch'].items() if isinstance(r['ch'],dict) else [(x[0],x[1:]) for x in r['ch']])}
theirs={x[1]:(x[2],x[3]) for x in b}
strip=lambda s:re.sub(r'^- \[.\] \*\*[^*]+\*\* — ','',s)
print('same ids',set(mine)==set(theirs),len(theirs))
shape=collections.Counter(); rest=[]
for i,(x,y) in theirs.items():
    x,y=strip(x),strip(y); X,Y=re.findall(r'\S+|\s+',x),re.findall(r'\S+|\s+',y); ch=[]
    for t,a,c,d,e in difflib.SequenceMatcher(None,X,Y,autojunk=False).get_opcodes():
        if t!='equal': ch.append((''.join(X[a:c]).strip(),''.join(Y[d:e]).strip()))
    # evaluated at versions 1..18 only: drop every mention of 19 and its clause and see whether the old text comes back
    def drop19(s):
        for a,c in ((r', 9 (and|or|nor) 19\b',r' \1 9'),(r'\b9 (and|or|nor) 19\b','9'),(r'neither 9 nor 19','not 9'),(r'(?<=\d) and 19\b',''),(r'none of ((\d, )*\d), 9 and 19',r'none of \1 and 9')): s=re.sub(a,c,s)
        return re.sub(r'\s+',' ',s)
    if drop19(y)==re.sub(r'\s+',' ',x): shape['a list gains 19 and nothing else']+=1
    elif re.sub(r'9 to 18','9 or higher',y)==x or re.sub(r'5 to 18','5 or higher',y)==x: shape['"or higher" becomes "to 18"']+=1
    else: rest.append((i,ch))
print(shape); print(len(rest))
for i,c in rest: print(i.replace('NC-GYM-CARD-',''),'|',' ;; '.join(f'{a!r} -> {d!r}' for a,d in c)[:520])
