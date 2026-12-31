"""Are the two 'beside the table' programs caught by T17-aimed, as proof §19.7 says?  A kill is modelled as a new model given the bytes of the last committed table."""
import sys; D=sys.argv[1]; sys.path.insert(0,D)
import rate_check as rc, rate_examples as ex
W={w[0]:w[1:] for w in rc.W}
for what in ('the accrued sum is kept beside the table',"the offer's grace is kept beside the table"):
    mod=rc.plant(W[what]); mk=lambda d: rc.new_b(d,mod)
    for name in ('17','27','28','8'):
        d,recs,_=ex.records(ex.named(name)); at=rc.five.d_ok(recs); right=rc.lives(rc.new_b,d,recs,[])
        def diff(stops):
            x=rc.lives(mk,d,recs,stops); y=rc.lives(rc.new_b,d,recs,stops); return x!=y
        # the first epoch with a balance (PROOF-1463)
        m=rc.new_b(d); first=None
        for i,r in enumerate(recs):
            m.push(r)
            if r[22]==0xFF and first is None:
                t=rc.table(m); a=rc.new_a(d); o0=a.O0
                if any(int.from_bytes(t[64*(o0+k)+40:64*(o0+k)+48],'little') for k in range(a.A)): first=i
        aimed=[at[50],at[99],at[213]] if name=='17' else None
        print(what,'| T'+name,'| barriers',len(at),'| every barrier:',diff(at),'| first epoch with a balance:',at.index(first)+1 if first else None,diff([first] if first else []),'| aimed 51,100,214:',diff(aimed) if aimed else '-')
