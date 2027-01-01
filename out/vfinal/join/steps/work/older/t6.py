import sys,random
sys.argv=[sys.argv[0],'0',*sys.argv[1:]]
exec(open('/tmp/claude-1000/s/932045526554/scratchpad/join/t5.py').read().split("bad={}; n=0")[0])
orig=M.Model.tick; bad={}; N=int(sys.argv[2]); hit=0
for seed in range(N):
    r=random.Random(seed); ev=[]
    y=[r.choice((10,20,50,100))*1000 for _ in range(3)]; x=sum(y); d=[1,r.choice((10,33)),r.choice((35,40))]
    ev.append((1,'buy',0,y[0],1)); ev+=[(d[1],'part',0,y[1],1),(d[2],'part',0,y[2],2)]
    if r.random()<.5: ev.append((1,'buy',1,r.choice((30,50,100,300))*1000))
    q=r.randint(3,31); ev.append((q,'claim',0,0,y[0],1,0,3,0)); ev.append((r.randint(q,34),'found',0,1,y[0]))
    ev.append((r.randint(2,34),'refund',0,0,r.choice(y+[y[0]//2,y[0]+y[1]])))
    if r.random()<.5: ev.append((r.randint(35,60),'claim',1,0,y[1],d[1],1 if d[1]<32 else 2,3,1)); ev.append((r.randint(60,80),'found',1,1,y[1]))
    for _ in range(r.randint(0,2)): ev.append((r.randint(3,70),'pay',r.choice((2500,10000,40000,100000))))
    found=[]
    def tick(self,S):
        t=orig(self,S)
        if not found:
            c=chk(self)[:2]
            if c: found.append(((S-self.START_NS)//A.DAY_NS,c))
        return t
    M.Model.tick=tick
    try: m,h=run(ev,rate=7300,late=(2500,3500),days=90)
    except Exception as e: found=[repr(e)]
    M.Model.tick=orig
    if found: bad[seed]=(found[0],sorted(ev))
print(N,'runs',len(bad),'bad')
for s in sorted(bad,key=lambda s:len(bad[s][1]))[:3]: print(s,*bad[s])
