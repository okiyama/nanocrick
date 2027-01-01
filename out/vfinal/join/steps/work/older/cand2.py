import sys; sys.path.insert(0,'/tmp/claude-1000/s/932045526554/scratchpad/join')
from reqs import *
H=lines('cc/line'); V=lines('cc/line-in-v12-text')
pat=re.compile(r"secondary_value|other than 1, 2|response code|mask|AUTH slot|AUTH`? ?slots|reserved|no byte|no bytes|op_scratch|0x00|RecordKind|decision log|decision_log|card\.(network|issuer|limit|edge)|dead-letter|as at `R`|as at version|status_flag")
new=[k for k in H if k not in V]
opn=[k for k in new if bound(H[k])[1] is None]
c=[k for k in opn if pat.search(H[k])]
print(len(new),len(opn),len(c),file=sys.stderr)
for k in c:
    if k.startswith(('WORLD','PROOF','ENGINE'))==(len(sys.argv)>1): print(k,'—',H[k][:1000])
