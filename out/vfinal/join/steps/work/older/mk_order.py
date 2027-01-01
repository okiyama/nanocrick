import re,sys
S='/tmp/claude-1000/s/932045526554/scratchpad/join/'
def steps(f):
    out=[]
    for b in open(S+f).read().split('\n== ')[0:]:
        b=b.lstrip('= ')
        g=lambda p,d='0':(re.search(p,b) or [0,d])[1]
        k=lambda x:int(g("'"+x+r"': (\d+)"))
        t=[float(x or 0) for x in (g(r'merge ([\d.]+)'),g(r'sort ([\d.]+)'),g(r'check ([\d.]+)'))]
        out.append(dict(name=b.split(':')[0],files=g(r'conflict (\d+)'),conf=int(g(r'conflicts (\d+)')),left=int(g(r'left (\d+)')),read=int(g(r'to read (\d+)\n')),err=g(r'errors: (\w+)','?'),lists=int(g(r'landed one: (\d+)')),no=int(g(r'not exist: (\d+)')),t=sum(t),auto=k('append')+k('beside')+k('marker'),bound=k('bound'),other=k('other')))
    return out
def table(f):
    r=['| Merge | Files in conflict | Conflicts | Settled, no reading | Settled, to read | Left: bounds | Left: other | Errors of `joined_check` | Seconds |','|---|---|---|---|---|---|---|---|---|']
    for x in steps(f): r.append('| %s | %s | %d | %d | %d | %d | %d | %s | %.0f |'%(x['name'],x['files'],x['conf'],x['auto'],x['read'],x['bound'],x['other'],x['err'],x['t']))
    s=steps(f); r.append('| **all** | | **%d** | **%d** | **%d** | **%d** | **%d** | | **%.0f** |'%tuple(sum(x[k] for x in s) for k in ('conf','auto','read','bound','other','t')))
    return '\n'.join(r)
if __name__=='__main__': print(table(sys.argv[1]))
