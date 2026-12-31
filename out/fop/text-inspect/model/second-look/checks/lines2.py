import subprocess,re
g=lambda c:subprocess.run(['git','-C','/home/julian/Projects/nanocrick','archive',c,'docs/intent/gym/card-year'],capture_output=True).stdout
import tarfile,io
def ids(c):
    o={}; dup=[]
    for m in tarfile.open(fileobj=io.BytesIO(g(c))):
        if m.name.endswith('-specs.md'):
            t=tarfile.open(fileobj=io.BytesIO(g(c))).extractfile(m.name).read().decode()
            for mk,i,l in re.findall(r'^- \[(.)\] \*\*(NC-[A-Z0-9-]+)\*\* — (.*)$',t,re.M):
                if i in o: dup.append(i)
                o[i]=(mk,l)
    return o,dup
a,_=ids('8834ce61'); b,dup=ids('6f4a22e4'); z,_=ids('11759274')
print(len(z),len(a),len(b),'dup',dup); lost=sorted(set(a)-set(b)); print('lost',len(lost),[i.replace('NC-GYM-CARD-','') for i in lost]); print('added',set(b)-set(a)); print('lost against base',set(z)-set(b))
print('changed',sum(a[i][1]!=b[i][1] for i in b if i in a),'marker changed',[i for i in b if i in a and a[i][0]!=b[i][0]], 'against base',[i for i in b if i in z and z[i][0]!=b[i][0]])
new=[i for i in b if i not in z]; print('new',len(new),'not open',[i for i in new if b[i][0]!=' '],'shall!=1',[i for i in new if len(re.findall(r'\bshall\b',b[i][1]))!=1])
und=set(i.replace('NC-GYM-CARD-','').replace('RULES-','') for i in lost)
