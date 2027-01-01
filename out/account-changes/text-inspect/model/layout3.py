# Every changed or new line of the fix round: fields, types and bytes against the layouts of MY model; and what the split lines say, tried on it.
import subprocess,re,sys,struct
sys.dont_write_bytecode=True; T='/tmp/claude-1000/s/932045526554/scratchpad/insp24.D0Rw'; sys.path.insert(0,T+'/model3')
import cardrules.model as M
src=open(T+'/model3/cardrules/model.py').read(); LAY=next(v for v in vars(M).values() if isinstance(v,dict) and 'APPROVAL' in v and 'AUTH' in v)
TY={'B':'u8','H':'u16','I':'u32','Q':'u64','q':'i64','i':'i32'}
G=['git','-C',T+'/c3']; D='docs/intent/gym/card-year'; P=re.compile(r'^- \[(.)\] \*\*NC-GYM-CARD-([A-Z0-9-]+)\*\* — (.*)$',re.M)
def g(c):
    d={}
    for f in subprocess.check_output(G+['ls-tree','-r','--name-only',c,D],text=True).split():
        if f.endswith('-specs.md'):
            for m,i,t in P.findall(subprocess.check_output(G+['show',f'{c}:{f}'],text=True)): d[i]=(m,t)
    return d
a,b=g('68cf9246'),g('495d6b45'); ch=[i for i in b if a.get(i)!=b[i]]; print(len(ch),'lines changed or new,',sum(i not in a for i in ch),'new; lost',[i for i in a if i not in b],'; marker moved',[i for i in b if i in a and a[i][0]!=b[i][0]])
n=0
for i in ch:
    for k,f,ty,at in re.findall(r'\b(AUTH|LEDGER|APPROVAL|WORLD|CHANGE|STATEMENT)\.(\w+)` \(`(\w+)` at byte (\d+)\)',b[i][1]):
        n+=1; o,c=LAY[k][f][:2]
        if (o,TY.get(c,c))!=(int(at),ty): print('WRONG',i,k,f,ty,at,(o,c))
    if len(re.findall(' shall ',b[i][1]))!=1: print('shall',i)
print(n,'fields with type and byte held against my layout'); print(' '.join(ch)); print(LAY['CHANGE'])
