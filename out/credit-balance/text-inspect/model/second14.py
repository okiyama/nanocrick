"""Requirement lines of the fix round (8e963b2b..14b43681): added, reworded; writes a json."""
import re,subprocess,collections,json,sys
G='/home/julian/Projects/nanocrick-v14-text'
def g(*a): return subprocess.run(['git','-C',G,*a],capture_output=True,text=True).stdout
L=re.compile(r'^- \[(.)\] \*\*(NC-[A-Z0-9-]+-\d+)\*\* — (.*)$',re.M)
def load(H):
    t=collections.OrderedDict(); dup=[]
    for f in g('ls-tree','-r','--name-only',H,'docs/intent/gym/card-year').split():
        if f.endswith('-specs.md'):
            for m in L.finditer(g('show',f'{H}:{f}')):
                if m[2] in t: dup.append(m[2])
                t[m[2]]=(m[1],m[3])
    return t,dup
base,_=load('c9e66137'); old,_=load('8e963b2b'); new,dup=load('14b43681')
add=[i for i in new if i not in old]; ch=[i for i in old if i in new and old[i]!=new[i]]
sh=lambda i:i.replace('NC-GYM-CARD-','')
print(len(base),len(old),len(new),'dup',dup,'lost',[i for i in old if i not in new],'added',len(add),'reworded',len(ch),'markers moved',[sh(i) for i in ch if old[i][0]!=new[i][0]],'added not [ ]',[i for i in add if new[i][0]!=' '])
print('reworded older lines',[sh(i) for i in ch if i in base])
json.dump(dict(add={i:new[i][1] for i in add},ch={i:[old[i][1],new[i][1]] for i in ch},old=[i for i in ch if i in base],all={i:new[i] for i in new}),open(sys.argv[1],'w'))
if len(sys.argv)>2:
    for i in ch: print('\n~',sh(i),'\n -',old[i][1],'\n +',new[i][1])
    for i in add: print('\n+',sh(i),'|',new[i][1])
