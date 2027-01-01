import subprocess,re
g=lambda *a: subprocess.run(['git',*a],capture_output=True,text=True,check=True).stdout
def ids(ref):
    a=['grep','-hE',r'^- \[.\] \*\*NC-GYM-CARD-']+([ref] if ref else [])+['--','docs']
    return {m[2]:(m[1],m[3]) for m in re.finditer(r'^- \[(.)\] \*\*NC-GYM-CARD-([A-Z-]+\d+)\*\* — (.*)$',g(*a),re.M)}
o,v,n=ids('HEAD'),ids('origin/cc/line-in-numbers-text'),ids(None)
print(len(o),len(v),len(n),'missing',sorted((set(o)|set(v))-set(n)),'new',sorted(set(n)-set(o)-set(v)))
print('marker', [i for i in n if (o.get(i) or v.get(i) or n[i])[0]!=n[i][0]], 'done lines', sum(m=='x' for m,_ in n.values()))
print('old lines of the line with other words than both parents:',[i for i in n if i in o and n[i][1]!=o[i][1] and n[i][1]!=v.get(i,(0,0))[1]].__len__())
only=[i for i in n if i in o and n[i][1]!=o[i][1]]
print('old lines with other words than before', len(only)); print('v7 own lines with other words', len([i for i in n if i not in o and i in v and n[i][1]!=v[i][1]]))
x=[i for i in only if n[i][0]=='x' and i in o and n[i][1]!=v.get(i,(0,0))[1]]; print('done lines changed by the join itself:',x)
import difflib
norm=lambda t: re.sub(r'\b\d+(?:, \d+)*,? (?:or|and|to|nor) \d+\b|\b\d+\b','#',t)
for i in only+[j for j in n if j not in o and j in v and n[j][1]!=v[j][1]]:
    P=o.get(i) or v[i]; a,b=norm(P[1]),norm(n[i][1])
    if a==b: continue
    A,B=P[1].split(' '),n[i][1].split(' '); s=difflib.SequenceMatcher(None,A,B,False)
    print(i,'; '.join('[%s] -> [%s]'%(' '.join(A[p:q])[:160],' '.join(B[r:t])[:200]) for k,p,q,r,t in s.get_opcodes() if k!='equal'))
