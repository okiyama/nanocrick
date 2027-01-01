import sys,re; sys.path.insert(0,'/tmp/claude-1000/s/932045526554/scratchpad/join'); a=sys.argv[1:]; sys.argv=['x','.']
from chain import T
for x in a:
    m=re.match(r'([A-Z-]+)-(\d+)(?:\.\.(\d+))?$',x); lo=int(m[2]); hi=int(m[3] or lo)
    for k in range(lo,hi+1):
        i=f'{m[1]}-{k:0{len(m[2])}}'
        if i in T: print('**',i,T[i].replace('when a CHECKPOINT is accepted in any stream (a barrier)','@B').replace('Where the run parameter `R` is ','R:').replace('[house rule]',''),'\n')
