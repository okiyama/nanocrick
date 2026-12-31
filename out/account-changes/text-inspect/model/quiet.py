# Without changes: is the stream of version 24 that of version 7 with the same other settings?
import sys; sys.dont_write_bytecode=True
T='/tmp/claude-1000/s/932045526554/scratchpad/insp24.D0Rw'; sys.path.insert(0,T+'/author/gym/card-year/third-model/account-changes')
import changes_world as W
q=W.generate({**W.changes,'credit':0,'requests':0})[0]; own={k:v for k,v in W.changes.items() if k not in W.CHANGES}
b=W.seven.generate({**own,'R':7})[0]; print('set changes at 7:',len(q),len(b),'equal',q==b)
q=W.generate({**W.seven.parts,**W.CHANGES,'R':24,'credit':0,'requests':0})[0]; b=W.seven.generate(W.seven.parts)[0]; print('set parts:',len(q),len(b),'equal',q==b)
c=W.generate(W.changes)[0]; print('records of changes without its changes, message numbers apart, equal:',[r[8:40]+r[44:] for r in c if W.u(r,20,2)!=21 or r[22]!=1]==[r[8:40]+r[44:] for r in W.seven.generate({**own,'R':7})[0]])
