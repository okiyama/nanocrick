R=lambda v:range(max(0,v-6),v)
def flat(s,a,x,v):
    for j in range(v-6,v):
        k=a*s.C+j
        if k<0: continue
        z=s.a[k//s.C].st[k%s.C]
        if z and z['late_fee']: return True
    return False
V={
 'flags':{'repeat':lambda s,a,x,v:any(x.st[j]['flags'] for j in R(v))},
 'firstonly':{'repeat':lambda s,a,x,v:any(x.st[j]['late_fee']==s.F for j in R(v))},
 'uncapped':{'repeat':lambda s,a,x,v:any(x.st[j]['late_fee']>=min(s.F,s.P) for j in R(v))},
 'underflow':{'repeat':flat},
 'five':{'repeat':lambda s,a,x,v:any(x.st[j]['late_fee'] for j in range(max(0,v-5),v))},
 'any':{'repeat':lambda s,a,x,v:any(x.st[j]['late_fee'] for j in range(v))},
 'tests_first':{'tests_first':1},'noreset':{'noreset':1}}
