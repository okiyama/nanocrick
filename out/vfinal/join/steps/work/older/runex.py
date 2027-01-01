import sys,time,traceback
sys.path.insert(0,'/tmp/claude-1000/s/932045526554/scratchpad/join/line21/gym/card-year/third-model/joined')
import joined_examples as ex, joined_a, joined_b
for mod in (joined_a,joined_b):
    if len(sys.argv)>1 and sys.argv[1] not in mod.__name__: continue
    make=lambda par: mod.Model(**par)
    for page in ex.PAGES:
        if len(sys.argv)>2 and sys.argv[2] not in page: continue
        t=time.time(); r=ex.play(page,make)
        bad=[x for x in r if x[2]]
        print(mod.__name__,page,len(r)-len(bad),'of',len(r),'values',sum(x[1] for x in r),'%.0fs'%(time.time()-t),flush=True)
        for n,c,e in bad[:6]: print('   ',n,len(e),str(e[:2])[:400],flush=True)
