import sys,re,random
D='/tmp/claude-1000/s/932045526554/scratchpad/v13insp.zfdC/author2/gym/card-year/third-model/approval-kinds'
sys.path.insert(0,D); sys.dont_write_bytecode=True
import kinds_lines as k
o=k.older(); P=[i for i in o if i.startswith('PROOF') and k.in_force(o[i][2])]
rx=re.compile(r'approval|hold|clearing|request amount|request_amount|OVER_CLEARED|AFTER_END|NO_APPROVAL|flag|slot|rules version|invariant|state|payload|TICK|mutation|oracle',re.I)
U=[i for i in P if not rx.search(o[i][2])]
print(len(P),len(U))
if __name__=='__main__':
    z=random.Random(20261231); S=sorted(z.sample(U,60),key=lambda i:int(i.split('-')[1]))
    for i in S: print(i,'|',o[i][2])
