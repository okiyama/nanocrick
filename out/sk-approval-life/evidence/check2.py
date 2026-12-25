# reads approval-life-examples.md; approval slots are raw bytes; rules transcribed line by line from approval-life-specs.md
import re,struct,datetime,sys
F='/home/claude/nc/wt/sk-approval-life/docs/intent/gym/card-year/rules/approval-life-examples.md'
MO=dict(Jan=1,Feb=2,Mar=3,Dec=12); n=lambda s:int(s.replace(',','').replace('−','-'))
G=lambda b,o,f: struct.unpack_from(f,b,o)[0]
def U(b,o,f,v): struct.pack_into(f,b,o,v)
def run(name,body):
    r=re.search(r'^Run: (.*)$',body,re.M)[1]; P=dict(HOLD_DAYS=7,START_DAY=21184,DAYS=31,N=4)
    for k,v in re.findall(r'`(\w+) = ([\d,]+)`',r): P[k]=n(v)
    R=P['R']; cd=int((re.search(r'cycle day (\d+)',r) or [0,28])[1]); year0=datetime.date(1970,1,1)+datetime.timedelta(P['START_DAY'])
    def when(s):
        d,m,t=s.split(); y=year0.year+(MO[m]<year0.month); h,mi=t.split(':')
        return int((datetime.datetime(y,MO[m],int(d),int(h),int(mi))-datetime.datetime(1970,1,1)).total_seconds())
    gap=re.search(r'No TICK after (.*?) and before (.*?)\.',r); gap=gap and (when(gap[1]),when(gap[2]))
    evs=[]; obs=[]
    for l in body.splitlines():
        c=[x.strip() for x in l.strip('| ').split(' | ')]
        if not re.match(r'\| \d+ (Jan|Feb|Mar|Dec) ',l): continue
        if len(c)==3: evs.append((when(c[0]),c[1],c[2]))
        else: obs.append((when(c[0]),c))
    base=9 if P['DAYS']>31 else 7; ap=[bytearray(64) for _ in range(4)]
    OPEN=(P['START_DAY']-1)*86400; st=dict(bal=0,ch=0,cp=0,cc=0,otb=50000,limit=50000); log={}; hw=0; last=None; seen=0
    def clearing(t,b,x,part,more):
        if R==4 and (part or more) or R==5 and (part>31 or more>1): return 'dead-lettered, reason 11'
        if R<5:
            if not b[0]&2: b[0]|=2; U(b,16,'<I',x); U(b,20,'<I',t-OPEN)
        elif not G(b,24,'<I')>>part&1:
            U(b,24,'<I',G(b,24,'<I')|1<<part); U(b,16,'<I',G(b,16,'<I')+x); U(b,20,'<I',t-OPEN); b[0]|=2
            if more==0: b[0]|=8 if b[0]&4 else 4
        return 'dropped'
    def apply(e):
        nonlocal hw
        t,txt,want=e; got=[]
        if txt.startswith('32 '):
            for k in range(32): clearing(t+60*k,ap[0],1000,k,1)
            return
        m=re.search(r'slot (\d+), ([\d,]+)',txt); i=int(m[1])-base; x=n(m[2]); b=ap[i]
        if 'AUTH_DECIDE' in txt:
            code=1 if x<=st['otb']-hw else 2; log[i]=code; hw+=x if code==1 else 0
            got.append('approved, emitted' if code==1 else 'declined, code 2')
        if 'AUTH_RECORD' in txt and not b[0]&1: b[0]|=1; U(b,4,'<I',x); U(b,8,'<I',t-OPEN); got=got or ['dropped']
        if 'CLEARING' in txt:
            q=re.search(r'`part` (\d+), `more` (\d+)',txt); got.append(clearing(t,b,x,*(map(int,q.groups()) if q else (0,0))))
        if 'REVERSAL' in txt:
            if R<5: got.append('dead-lettered, reason 11')
            else: U(b,28,'<I',max(G(b,28,'<I'),x)); b[0]|=16; got.append('dropped')
        assert got==[want],(name,txt,got,want)
    def step(S,closes):
        nonlocal hw
        now=S-OPEN
        for i,c in log.items(): ap[i][49]=c
        log.clear(); hw=0
        for b in ap:
            g=lambda o:G(b,o,'<I'); s=lambda o,v:U(b,o,'<I',v)
            if b[48]==0 and b[0]&1 and b[49]:                      # confirm
                s(60,now)
                if b[49]==1: b[48]=1; s(52,g(4)); st['ch']+=g(4)
                else: b[48]=3
            if R<=4:
                if b[0]&2 and g(56)==0:
                    k=g(16); s(56,k); st['bal']+=k; st['cp']+=k; st['cc']+=1; s(60,now); q=b[48]
                    if q==1: st['ch']-=g(52); s(52,0); b[48]=2; b[50]=2 if k>g(4) else 0
                    if q==0: b[48]=2
                    if q in(0,3): b[50]=1
                    if q==4: b[50]=6 if k>g(4) else 4
            else:
                d=g(16)-g(56); q=b[48]
                if d>0:                                             # LIFE post rule v5
                    s(56,g(56)+d); st['bal']+=d; st['cp']+=d; st['cc']+=1
                    if q!=1: s(60,now)
                    if q==0: b[48]=2
                    if q in(0,3): b[50]|=1
                    if q in(2,4,5): b[50]|=4
                stands=max(0,g(4)-g(28))
                if b[48]==1:                                        # release
                    rest=0 if b[0]&4 else max(0,stands-g(56)); st['ch']-=g(52)-rest; s(52,rest)
                    if rest==0: b[48]=2 if g(56) else 5; s(60,now)
                if b[48] in(2,4,5) and not b[50]&1 and g(56)>stands: b[50]|=2
            if R>=4 and closes and b[48]==1 and now-g(60)>=P['HOLD_DAYS']*86400:
                b[48]=4; st['ch']-=g(52); s(52,0); s(60,now)
        if closes:
            for d in closes:
                if (datetime.date(1970,1,1)+datetime.timedelta(d)).day==cd: st['cp']=0; st['cc']=0
        st['otb']=st['limit']-st['bal']-st['ch']
    t=P['START_DAY']*86400; prev=t; end=t+P['DAYS']*86400; j=0
    while t<=end:
        while j<len(evs) and evs[j][0]<t: apply(evs[j]); j+=1
        if not(gap and gap[0]<t<gap[1]):
            step(t,list(range(prev//86400,t//86400))); prev=t
            for w,c in obs:
                if w!=t: continue
                b=ap[int(c[1])-base]; g=lambda o:G(b,o,'<I'); assert int(c[2].split()[0])==b[48],(name,c)
                got=[b[49],g(52),g(56),b[50],g(60)]+([b[0],g(16),g(24),g(28)] if R>4 else [])+[st['bal'],st['ch'],st['cp'],st['cc'],st['otb']]
                want=[int(x,16) if x.startswith('0x') else n(x) for x in c[3:]]
                assert got==want,(name,c[0],got,want); seen+=len(got)+1
        t+=3600
    assert j==len(evs) and seen; return len(obs),seen
tot=[0,0,0]
for m in re.finditer(r'^## ([LPRX]\d+): .*?\n(.*?)(?=^## |\Z)',open(F).read(),re.M|re.S):
    if m[1]=='X3': continue
    a,b=run(m[1],m[2]); tot[0]+=1; tot[1]+=a; tot[2]+=b
print('examples, rows, values agreed:',tot)
