import re,io,contextlib
with contextlib.redirect_stdout(io.StringIO()):
    import cases; from switch import *
from cases import R as Q
md=open('/home/claude/nc/wt/sk-mid-year-rule/docs/intent/gym/card-year/rules/mid-year-rule-examples.md').read()
s='01-12T09:00'; rr=lambda *l:sum((Q('01-12T10:%02d'%m,0,n,x,**k) for m,n,x,k in l),[])
q=lambda m,n,x=1000,**k:(m,n,x,k)
C={'L1':[lim(p,s,0,2)]+rr(q(5,0),q(6,1),q(7,2)),'L2':rr(q(5,0),q(6,1),q(7,2)),'L3':[lim(p,s,0,2)]+rr(q(5,0,2000000),q(6,1,iss=2),q(7,2)),
'L4':[lim(p,s,0,1)]+rr(q(5,0),q(6,1,2000000),q(7,2,iss=2)),'L5':rr(q(1,0),q(2,1))+[lim(p,'01-12T10:03',0,1)]+rr(q(4,2),q(6,3)),
'L6':[lim(p,s,1,1),opn(p,'01-12T10:07',1,cd=20)]+req(p,'01-12T10:05',1,0,1000)+req(p,'01-12T10:06',1,1,1000)+req(p,'01-12T10:08',1,2,1000),
'L7':[lim(p,s,0,2)]+rr(q(5,0),q(7,1))+dec(p,'01-12T10:06',0,0,1000),'L8':[lim(p,s,0,5)]+rr(q(5,1),q(6,0)),'L9':[lim(p,s,0,5)]+rr(q(5,3)),
'L10':Q('01-12T08:05',0,0,1000)+[lim(p,'01-12T08:30',0,1)]+dec(p,'01-12T08:40',0,0,1000)+Q('01-12T08:50',0,1,1000),
'L11':[lim(p,s,0,5)]+rr(q(5,16),q(6,0)),'L12':[lim(p,s,0,16)]+rr(*[q(5+i,i) for i in range(18)]),'L13':[lim(p,s,0,65535)]+rr(q(5,0),q(6,1),q(7,2))}
num=lambda t:int(t.replace(',','').strip())
bad=0
for l in md.splitlines():
    m=re.match(r'\| \*\*(L\d+)\*\*',l)
    if not m or m[1] not in C: continue
    c=[x.strip() for x in l.strip('|').split('|')]; k=m[1]; slot=2 if k=='L6' else 1
    r=Run(p,stream(p,base_:=[opn(p,'2027-12-31T23:00')]+C[k])); T_='01-12T09:00' if k=='L10' else '01-12T11:00'
    x=None
    for tt,stt,b in r.trace:
        if tt==ts(T_) and stt==0xFC: break
        x=b
    log=A.unpack(x[64*(slot-1):64*slot]).decision_log; u=A.unpack(r.slot(T_,slot))
    cl=[num(v) for v in c[3].split(', ')]; first=9 if slot==1 else 41
    got=[r.slot(T_,first+n)[49] for n in range(32)]; got=got[:u.window_next]
    ok=log==int(c[2].strip('`'),16) and cl==[u.request_limit,u.cycle_requests,u.limit_next] and num(c[5])==u.open_to_buy and int(c[6])==len(r.eg)
    exp={'L11':[5]+[15]*16,'L12':[1]*16+[15,15]}.get(k) or [int(v) for v in c[4].split(', ')]
    print(k,ok and exp==got)
hs=set(re.findall(r'`([0-9a-f]{64})`',md)); known={sha(T.tab[k]) for k in (38,39,40,41,42,61)}|{sha(T2.tab[31]),sha(T2.tab[32]),sha(allold.end),sha(with_edit(zero_count,40).end),sha(Run(p,st,[(40,4),(None,3)]).end),sha(t.end)}
print('hashes',len(hs),hs==known)
w=with_edit(wipe,38); print('W13 later codes',[w.end[64*(9+n)+49] for n in range(6)],len(w.eg))
print('W5 approval',show(V,T2.slot(31,10))['legs'])
x=Run(p,stream(p,Y+dec(p,'02-09T09:10',0,3,1000)),reload_every=True); print('W6 rep',show(A,x.slot(41,1)),x.end==T.end)
# mutants per example: does L-set distinguish common wrong readings
