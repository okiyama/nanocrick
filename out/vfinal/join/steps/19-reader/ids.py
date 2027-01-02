import subprocess,re,sys,collections
R='/home/julian/projects/cy-scratch/reader19.XaEJ/line'
def sh(*a): return subprocess.run(['git','-C',R,*a],capture_output=True,text=True,check=True).stdout
pat=re.compile(r'^- \[([ xD])\] \*\*(NC-GYM-CARD[A-Z0-9-]*-\d+)\*\* — (.*)$')
def lines(rev):
    d=collections.defaultdict(list)
    for f in sh('ls-tree','-r','--name-only',rev,'docs/intent/gym/card-year').split():
        if f.endswith('.md'):
            for l in sh('show',f'{rev}:{f}').split('\n'):
                m=pat.match(l)
                if m: d[m[2]].append((m[1],m[3],f))
                elif re.match(r'^- \[.\] \*\*NC',l): print('odd',rev,f,l[:80])
    return d
old,acq,new=lines('7d935085'),lines(sys.argv[1]),lines('495191fe')
base=sh('merge-base','7d935085',sys.argv[1]).strip(); bas=lines(base)
print('base',base[:8],len(bas),'old',len(old),'acq',len(acq),'new',len(new))
print('twice new',[k for k,v in new.items() if len(v)>1])
print('lost from old',[k for k in old if k not in new])
acqown=[k for k in acq if k not in bas]
print('acq own',len(acqown),'of them not in new',[k for k in acqown if k not in new],'in old already',[k for k in acqown if k in old])
print('new ids in neither',[k for k in new if k not in old and k not in acq])
print('new ids count',len([k for k in new if k not in old]))
ch=[k for k in old if k in new and (old[k][0][1]!=new[k][0][1])]
print('old changed',len(ch),' '.join(sorted(x.replace('NC-GYM-CARD-','') for x in ch)))
print('box changed',[k for k in old if k in new and old[k][0][0]!=new[k][0][0]],'moved',[k for k in old if k in new and old[k][0][2]!=new[k][0][2]])
ach=[k for k in acqown if k in new and acq[k][0][1]!=new[k][0][1]]
print('acq own changed in join',len(ach)); 
achg=[k for k in acq if k in bas and acq[k][0][1]!=bas[k][0][1]]
print('base lines acq changed',len(achg),' '.join(sorted(x.replace('NC-GYM-CARD-','') for x in achg)))
print('of these, in new unchanged from old:',[k for k in achg if k in old and k in new and new[k]==old[k]])
import pickle; pickle.dump((bas,old,acq,new,ach,achg,ch),open(R+'/../ids.pkl','wb'))
