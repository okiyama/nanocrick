from harness import *
p=P(); A=o.Auth; L=o.Ledger; V=o.Approval; S=o.Statement
R=lambda *a,**k:req(p,*a,**k)
LS='02-07T09:00'
Y=[opn(p,'2027-12-31T23:00')]+R('01-05T09:30',0,0,600_000)+clr(p,'01-05T15:15',0,0,600_000)+R('01-30T10:05',0,1,50_000)\
 +[lim(p,LS,0,2)]+R('02-08T10:05',0,2,1000)+R('02-08T10:06',0,3,1000)+R('02-09T10:05',0,4,1000)+clr(p,'02-10T12:00',0,1,50_000)\
 +R('02-12T10:05',0,5,1000)
st=stream(p,Y); T=Run(p,st)
def rep(r): return sha(r.end)[:16],sha(b''.join(x for _,x in r.eg))[:16],len(r.eg),len(r.dl)
print('records',len(st),'throughout',sha(T.end),sha(b''.join(x for _,x in T.eg)),rep(T))
def show_all(r,k,slots): 
    for n,c in slots: print('  ',k,n,show(c,r.slot(k,n)))
SL=[(0,o.World),(1,A),(3,L),(5,S),(6,S),(9,V),(10,V),(11,V),(12,V),(13,V),(14,V)]
for k in (37,38,39,40,41,42,43,44): print('epoch',k,'root-ish',sha(T.tab[k])[:16],T.eg_at[k]); 
for k in (38,40,42,61): show_all(T,k,SL)
bad=[]
for E in range(1,39):
    s=Run(p,st,[(E,3),(None,4)])
    if (s.end,s.eg,s.dl)!=(T.end,T.eg,T.dl) or any(s.tab[g]!=T.tab[g] for g in range(1,62)): bad.append(E)
print('admissible E 1..38 differing:',bad)
b=Run(p,st,[(10,3),(20,4),(30,3),(35,4),(38,3),(None,4)]); print('back and forth equal',b.end==T.end and b.eg==T.eg and b.dl==T.dl)
print('reload each barrier equal',Run(p,st,reload_every=True).end==T.end)
s=Run(p,st,[(39,3),(None,4)]); print('E=39 bare',rep(s),s.dl and [(i,d[45],d[46]) for i,d in s.dl], 'epochs differ', [g for g in range(1,62) if s.tab[g]!=T.tab[g]][:3]); show_all(s,61,[(1,A),(13,V),(3,L)])
s=Run(p,st,[(40,4),(None,3)]); print('operator gone after 40',rep(s),len(s.dl)); show_all(s,41,[(1,A),(13,V)]); show_all(s,61,[(1,A),(14,V)])
allold=Run(P(3),st); print('v3 throughout',rep(allold),sha(allold.end)); show_all(allold,61,[(1,A),(3,L),(13,V)])
print('first differing epoch v3 vs v4',[g for g in range(1,62) if allold.tab[g]!=T.tab[g]][:1])
# defects
def patched(fn):
    import types
    m=fn; return m
# D1 count lost at restart after epoch 40
class R2(Run): pass
def with_edit(edit,at,plan=None):
    q=p; s=Run.__new__(Run); 
    m=o.Model(q); table=bytearray(64*q.slot_count); eg=[]; dl=[]; tab={}
    for i,(t,r) in enumerate(st):
        e,d,bb=m.push(r); m.write_changes(table)
        if e: eg.append((i,e))
        if d: dl.append((i,d))
        if bb:
            tab[m.last_epoch]=bytes(table)
            if m.last_epoch==at: edit(table); m=load(q,table,at)
    s.p=q; s.eg,s.dl,s.end,s.tab,s.at=eg,dl,bytes(table),tab,{}; return s
def zero_count(t): t[64+42:64+44]=b'\0\0'
s=with_edit(zero_count,40); print('count lost at 40',rep(s)); show_all(s,41,[(1,A),(13,V)])
s=with_edit(zero_count,42); print('count lost at 42 same?',s.end==T.end)
def plant(t): t[64+42]=1
s=with_edit(plant,38); print('planted cycle_requests=1 at E=38',rep(s)); show_all(s,40,[(1,A),(12,V)])
def wipe(t): t[:]=bytes(len(t))
s=with_edit(wipe,38); print('empty table at 38',rep(s),len(s.eg)); show_all(s,61,[(1,A),(3,L)])
# mid window
print('--- mid-window E'); st2=stream(p,Y,extra_cp=['01-30T10:10']); T2=Run(p,st2); print(len(st2),sha(T2.end), T2.end==T.end)
show_all(T2,31,[(1,A),(3,L),(10,V)]); show_all(T2,32,[(1,A),(3,L),(10,V)])
s=Run(p,st2,[(31,3),(None,4)]); print('mid equal',s.end==T2.end and all(s.tab[g]==T2.tab[g] for g in s.tab if not isinstance(g,tuple)) , len(s.eg))
# kill mid cycle one left
Z=[opn(p,'2027-12-31T23:00'),lim(p,LS,0,3)]+R('02-08T10:05',0,0,1000)+R('02-08T10:06',0,1,1000)+R('02-09T10:05',0,2,1000)+R('02-09T10:06',0,3,1000)
t=Run(p,stream(p,Z)); show_all(t,40,[(1,A)]); show_all(t,41,[(1,A),(11,V),(12,V)])
# limit never reached
W=[e if e[2].get('cat')!=6 else lim(p,LS,0,65535) for e in Y]; w=Run(p,stream(p,W)); N=Run(P(3),stream(p,[e for e in Y if e[2].get('cat')!=6]))
d=[i for i in range(len(w.end)) if w.end[i]!=N.end[i]]; print('never reached vs v3 without: diff bytes',d, show(A,w.end[64:128]), [x[0]-1 for x in w.eg if x[0]>900][:2])
# malformed LIMIT_SET before E
M=Y+[lim(p,'01-20T09:00',0,0)]; sm=stream(p,M); a=Run(p,sm); c=Run(p,sm,[(38,3),(None,4)]); print('malformed ok',a.end==c.end==T.end,a.dl==c.dl,len(a.dl),[(d[45],d[46]) for _,d in a.dl])
# LIMIT_SET at first record after barrier/ stamped at midnight
Q=[e if e[2].get('cat')!=6 else lim(p,'02-07T00:00',0,2) for e in Y]; sq=stream(p,Q); a=Run(p,sq); c=Run(p,sq,[(38,3),(None,4)]); print('first record',a.end==c.end, a.end==T.end)
# account not yet opened etc: E=0? 
