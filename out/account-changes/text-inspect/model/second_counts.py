# The two counts of exchanges for PROOF-1384: the kinds of message that swap_messages names, and every message.
import sys; sys.dont_write_bytecode=True
T='/tmp/claude-1000/s/932045526554/scratchpad/insp24.D0Rw'; sys.path.insert(0,T+'/c2/gym/card-year/third-model/account-changes')
import changes_world as W; from changes_a import u
recs,par,_=W.generate(W.changes)
def count(kinds):
    ms=[];i=0
    while i<len(recs):
        r=recs[i]
        if r[22]!=1: i+=1; continue
        c=u(r,20,2); j=i+1
        while j<len(recs) and recs[j][22]==1 and u(recs[j],0,8)==u(r,0,8): j+=1
        if c in kinds: ms.append((u(r,16,4) if c==1 else u(r,64,4),u(r,8,8),c))
        i=j
    last={};n=0
    for a,t,c in ms:
        if a in last and t>last[a]: n+=1
        last[a]=t
    return len(ms),n
for k in ((2,4),(2,4,8),(2,4,8,21),(1,2,4,5,6,8,21)): print(k,count(k))
