"""Puts stubs in the place of the functions of src/proof/change: types stay, each function that is public gives back nothing."""
import re,sys
root=sys.argv[1]
GIVES={ # function: body
 'facts':{'of':'Ok(Facts::default())','first_limit':'None','barrier':'None','stands':'false','in_july':'false','has_july':'false'},
 'judge':{'judge':'vec![]','outcome':'Outcome::Passed','shows_a_year':'false','name':None,'made':None,'runs_made':None,'run':None,'changed':'std::iter::empty()'},
 'report':{'report':'vec![]'},
 'runs':{'plan':'vec![]','make':'Err(ProofError::new(70, "no run is made yet"))','make_as':'Err(ProofError::new(70, "no run is made yet"))','outputs_of_the_oracle':'Ok(Outputs::default())','outputs_of_a_model':'Outputs::default()','without_counts':'','blank':'','look_again':''},
}
def body_end(t,i):
    d=0
    while True:
        c=t[i]
        if c=='{': d+=1
        if c=='}':
            d-=1
            if d==0: return i+1
        i+=1
for mod,fns in GIVES.items():
    p=f'{root}/gym/card-year/src/proof/change/{mod}.rs'; t=open(p).read()
    for name,body in fns.items():
        if body is None: continue
        m=re.search(rf'\n( *)pub (?:\(super\) )?fn {name}\b[^{{]*?\{{',t)
        assert m,(mod,name)
        s=m.end()-1; e=body_end(t,s)
        t=t[:s]+('{\n'+m[1]+'    '+body+'\n'+m[1]+'}' if body else '{}')+t[e:]
    open(p,'w').write(t)
p=f'{root}/gym/card-year/src/proof/change.rs'; t=open(p).read()
m=re.search(r'\npub fn change\([^{]*\{',t); s=m.end()-1
t=t[:s]+'{\n    Ok(SuiteReport::new(Suite::Change, context.scale))\n}'+t[body_end(t,s):]
m=re.search(r'\npub fn report_of\([^{]*\{',t); s=m.end()-1
t=t[:s]+'{\n    SuiteReport::new(Suite::Change, scale)\n}'+t[body_end(t,s):]
m=re.search(r'\npub fn streams_of\([^{]*\{',t); s=m.end()-1
t=t[:s]+'{\n    vec![]\n}'+t[body_end(t,s):]
open(p,'w').write(t)
