"""inserts a landed version into every list of versions. usage: lists14.py NEW PREV FILES... ; PREV is the version before it on the line"""
import re,sys
new,prev=sys.argv[1],sys.argv[2]; n=0; out=[]
for f in sys.argv[3:]:
    s=open(f,encoding='utf-8').read(); o=s
    # "..., 13, 17" and "13 17"
    s=re.sub(r'(?<![\d.`§-])%s((?:, |\|| \| ))17(?![\d`])'%prev,lambda m:prev+m[1]+new+m[1]+'17',s)
    s=re.sub(r'(?<![\d.`§-])%s, 17'%prev,lambda m:prev+', '+new+', 17',s)
    # ranges "N to 13, [new,] 17" -> "N to 14, 17"
    if int(new)==int(prev)+1:
        s=re.sub(r'(\d+) to %s, %s, 17'%(prev,new),r'\1 to %s, 17'%new,s)
        s=re.sub(r'(\d+) to %s, %s,'%(prev,new),r'\1 to %s,'%new,s)
    if s!=o:
        for a,b in zip(o.split('\n'),s.split('\n')):
            if a!=b: n+=1; out.append(f.split('/')[-1]+': '+b)
        open(f,'w',encoding='utf-8').write(s)
open('../lists.%s.txt'%new,'w').write('\n'.join(out)); print(n)
