import sys; sys.argv=['x','1','none']; exec(open('/tmp/claude-1000/s/932045526554/scratchpad/join/exp/exact.py').read().split("if sys.argv[2]=='without'")[0])
for page in ('disputes-refunds-examples.md','disputes-examples.md'):
    own=ex.PAGES[page][0]; n.clear()
    got=ex.play(page,lambda par: A(**{**par,'R':15 if par['R']==own else par['R']}))
    print(page,len(got),[(g[0],g[2][:3]) for g in got if g[2]][:8],dict(n),flush=True)
