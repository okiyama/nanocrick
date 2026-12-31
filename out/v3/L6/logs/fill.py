"""Fills section3.md from the reader's outputs -> section3.filled.md; checks what the prose says of them."""
import re
S='/tmp/claude-1000/s/932045526554/scratchpad/l6'; O=S+'/reader/'
C='$ cargo run --release -p nc-gym-card --bin card-year -- '
def f(n):
    t=open(f'{O}{n:02d}.txt').read().rstrip().split('\n'); return t[0],t[1:-1],int(re.match(r'\[exit (\d+)',t[-1])[1])
def pick(n,keys):
    _,b,x=f(n); assert x==0,(n,x); out=[]; gap=False
    for l in b:
        if l.split(' ')[0] in keys: 
            if gap: out.append('…'); gap=False
            out.append(l)
        else: gap=True
    if gap: out.append('…')
    return out
def dig(n): return [l.split()[1] for l in f(n)[1] if l.startswith('digest')][-1]
for a,b in [(1,2),(7,8),(9,10)]: assert dig(a)==dig(b),(a,b)
assert dig(25).startswith('4f32e07e'); assert dig(1).startswith('fd486ba3'); assert dig(7).startswith('9d2750f6')
assert f(24)[2]==64, f(24)
for n in range(1,29):
    if n!=24: assert f(n)[2]==0,(n,f(n))
K=['rules','stream','payments','minimums','fees','digest']
run='\n'.join(pick(9,K))
jan=C+f(21)[0].replace('$ card-year ','')+'\n'+'\n'.join(pick(21,['rules','payments','minimums','fees','digest']))
st=f(14); body=st[1]
i=[k for k,l in enumerate(body) if re.search(r'late fee [1-9]\d*, fees',l)]
keep=sorted({i[0],i[1]-1,i[1]}); sel=[]; last=-1
for k in keep:
    if k>last+1: sel.append('…')
    sel.append(body[k]); last=k
if last+1<len(body): sel.append('…')
assert 'minimum due 2500' in body[i[1]-1] and 'late fee 2500, fees this year 2500' in body[i[1]] and 'late fee 2000' in body[i[0]]
stm=C+st[0].replace('$ card-year ','')+'\n'+'\n'.join(sel)
h=[]
for n,keys in [(17,None),(18,K),(20,None)]:
    h.append(C+f(n)[0].replace('$ card-year ','')); h+= f(n)[1] if keys is None else pick(n,keys)
t=open(S+'/section3.md').read()
for k,v in [('RUN',run),('JAN',jan),('STATEMENTS',stm),('HOSTILE','\n'.join(h))]:
    assert t.count(f'@@{k}@@')==1; t=t.replace(f'@@{k}@@',v)
open(S+'/section3.filled.md','w').write(t); print(t)
