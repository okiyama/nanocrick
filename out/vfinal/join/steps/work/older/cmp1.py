import sys,time,collections
sys.path.insert(0,'line21/gym/card-year/third-model/joined')
import joined_examples as ex, joined_a, joined_b
import streams as life, limit_streams, standin_streams, change_streams, parts_streams, interest_streams, refunds_streams, front_streams, tokens_streams, complete_streams, entry_streams, numbers_streams
import model_a, limit_a, standin_a, change_a, parts_a, interest_a, refunds_a, front_a, tokens_a, complete_a, entry_a, numbers_a
L=dict(life=(life.hostile,model_a),limit=(limit_streams.make,limit_a),standin=(standin_streams.make,standin_a),change=(change_streams.make,change_a),parts=(parts_streams.make,parts_a),interest=(interest_streams.make,interest_a),refunds=(refunds_streams.make,refunds_a),front=(front_streams.make,front_a),tokens=(tokens_streams.make,tokens_a),complete=(complete_streams.make,complete_a),entry=(entry_streams.make,entry_a),numbers=(numbers_streams.make,numbers_a))
KEEP=lambda d:{k:v for k,v in d.items()}
def run(name,seed):
    make,lane=L[name]
    d,recs=make(seed)
    p={'F':0,**d}
    if d['R']>=20:
        for q in joined_a.PARAMETERS:
            if q[0].startswith('ENTRY'): p.setdefault(q[0],0)
    a,b=joined_a.Model(**p),joined_b.Model(**p)
    try: l=lane.Model(**d)
    except Exception as e: l=None
    if name=='complete' and d['R']>=10: recs=[ex.chip(bytes(r)) for r in recs]
    diff=None; ld=None
    for i,r in enumerate(recs):
        a.push(r); b.push(r)
        if a.t!=b.t or a.egress!=b.egress or a.dlq!=b.dlq:
            h=next((h for h in range(a.slot_count) if a.slot(h)!=b.slot(h)),None)
            diff=(seed,d['R'],i,int.from_bytes(r[20:22],'little'),hex(r[22]),h,h is not None and a.kind(h),h is not None and [(k,a.slot(h)[k],b.slot(h)[k]) for k in range(64) if a.slot(h)[k]!=b.slot(h)[k]],len(a.egress),len(b.egress),len(a.dlq),len(b.dlq)); break
    fields=collections.Counter()
    if l and not diff:
        for r in recs:
            l.push(ex.complete.A and r if name!='x' else r)
        t=bytes(l.t) if hasattr(l,'t') else l.table()
        for h in range(a.slot_count):
            s,u=t[64*h:64*h+64],a.slot(h)
            if s!=u:
                for f,(o,n,_) in joined_a.F[a.kind(h)].items():
                    if s[o:o+n]!=u[o:o+n]: fields[a.kind(h)+'.'+f]+=1
        if [bytes(x) for x in l.egress]!=a.egress: fields['egress']+=1
        if [bytes(x) for x in l.dlq]!=a.dlq: fields['dlq']+=1
    return diff,fields,len(recs)
if __name__=='__main__':
    n=int(sys.argv[1])
    for name in (sys.argv[2:] or L):
        t=time.time(); D=[]; F=collections.Counter(); T=0
        for s in range(n):
            d,f,k=run(name,s); T+=k
            if d: D.append(d)
            F.update(f.keys())
        print(name,n,'streams',T,'records','A/B differ',len(D),'%.0fs'%(time.time()-t),'| lane:',dict(F),flush=True)
        for d in D[:3]: print('   ',d,flush=True)
