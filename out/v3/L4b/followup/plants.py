#!/usr/bin/env python3
"""Plants: one defect at a time in the committed tree, the tests named for it, the tree restored."""
import subprocess,sys,re,os
R='/home/julian/Projects/nanocrick-v3-compare'; C=R+'/gym/card-year/'
ENV=dict(os.environ,PATH=os.path.expanduser('~/.cargo/bin')+':'+os.environ['PATH'],CARGO_BUILD_JOBS='4',CARGO_TARGET_DIR=R+'/target/plant')
LIB=['-p','nc-gym-card','--lib']; CMP=['-p','nc-gym-card','--test','proof-compare']; MAT=['-p','nc-gym-card','--test','proof-matrix']; ORA=['-p','nc-gym-card-oracle']
W='proof::compare::payments::'; S='src/proof/compare/payments/'
NW='src/ops/network.rs'; OL='oracle/src/legs.rs'
FARP='    if below < 2 || below > OWED_NUMBERS + 1 {'
FARO='    } else {\n        return;\n    };\n    // The sum wraps'
GOTO='    } else if owed.contains(number) {'
CASES=['overtaken_case_','the_oracle_agrees_with_the_engine_at_every_barrier_of_the_streams_with_late_fees','the_oracle_gives_every_value_stated']
def three(n,p,o): return [(n+' pipeline',[p],LIB+CMP[2:],CASES),(n+' oracle',[o],LIB+CMP[2:],CASES),(n+' both',[p,o],LIB+CMP[2:],CASES)]
P=[]
# the inspector's plant seven-credited
P+=three('seven-credited',(NW,FARP,'    if below >= 8 { return true; }\n'+FARP),(OL,FARO,'    } else if owed_numbers && next - number >= 8 {\n        owed.bits\n'+FARO))
P+=three('three-lost',(NW,FARP,'    if below == 4 { return false; }\n'+FARP),(OL,GOTO,'    } else if next - number == 4 {\n        return;\n'+GOTO))
ALL=['proof::compare::payments']
ST=S+'stated.rs'
P+=[('removed A, the fee of 25 January in F2 and F3',[(ST,'        .paid(&[&five[..], further].concat())\n        .tested(on(JAN, 25), [1, 3_000, 603_000])','        .paid(&[&five[..], further].concat())')],LIB,ALL),
('removed B, past_due of F20 from February to August',[(ST,'for month in [JAN, FEB, MAR, APR, MAY, JUN, JUL, AUG, SEP] {','for month in [JAN, SEP] {')],LIB,ALL),
('removed C, open_to_buy of account 1',[(ST,'    example.relations.push(Relation { from: on(JAN, 2), of: (AUTH + 1, "open_to_buy"), base: limit, sign: -1, other: (LEDGER_OF_1, "posted_balance") });\n','')],LIB,ALL),
('removed D, the flags of every S0',[(ST,', ("late_fee", 0), ("flags", 0)];\n                self = self.since(cut, slot, &first);',', ("late_fee", 0)];\n                self = self.since(cut, slot, &first);')],LIB,ALL),
('added, a value the second list has not',[(ST,'.tested(jan_25, [1, 2_500, 32_500])\n            .statement(1, [0, 2_500, 32_500, 2_825, 1])','.tested(jan_25, [1, 2_500, 32_500])\n            .at(on(JAN, 26), LEDGER, &[("past_due", 1)])\n            .statement(1, [0, 2_500, 32_500, 2_825, 1])')],LIB,ALL),
('1080 the fourth statement is not judged',[(S+'calendar.rs','            (0..4).find_map(|statement| {\n                let required = if statement > 0 && statement < cut { charged(statement - 1) } else { 0 };','            (0..3).find_map(|statement| {\n                let required = if statement > 0 && statement < cut { charged(statement - 1) } else { 0 };')],LIB,ALL),
('1083 hostile-fees is not compared',[('src/proof/compare.rs','["payments", "hostile-payments", "fees", "hostile-fees"]','["payments", "hostile-payments", "fees"]')],LIB,['every_scale_compares']),
('1083 the last barrier alone above fast',[('src/proof/compare.rs','fixture: fixture.to_owned(), seed, epochs: EpochSelection::All };\n    let mut cases: Vec<OracleCase> = ["payments"','fixture: fixture.to_owned(), seed, epochs: if scale == Scale::Fast || !fixture.contains("fees") { EpochSelection::All } else { EpochSelection::Last } };\n    let mut cases: Vec<OracleCase> = ["payments"')],LIB,['every_scale_compares']),
]

import shutil,json
OUT=R+'/target/planted-f'
def sh(a,**k): return subprocess.run(a,cwd=R,env=ENV,text=True,stdout=subprocess.PIPE,stderr=subprocess.STDOUT,**k)
def key(n): return re.sub(r'[^A-Za-z0-9]+','-',n)[:60]
def build(only):
    os.makedirs(OUT,exist_ok=True)
    for name,edits,target,filters in P:
        if only and not any(name.startswith(o) for o in only): continue
        d=OUT+'/'+key(name)
        if os.path.exists(d+'/plan.json') and not only: continue
        texts={C+f:open(C+f).read() for f,_,_ in edits}
        bad=[f for f,old,_ in edits if texts[C+f].count(old)!=1]
        if bad: print('PLACE',bad,name,flush=True); continue
        for f,old,new in edits: open(C+f,'w').write(texts[C+f].replace(old,new))
        try:
            b=sh(['cargo','test','--no-run']+target)
            if b.returncode: print('NO BUILD',name,[l for l in b.stdout.splitlines() if l.startswith('error')][:3],flush=True); continue
            shutil.rmtree(d,ignore_errors=True); os.makedirs(d); exes=[]
            for i,e in enumerate(re.findall(r'\((target/plant/[^)]*)\)',b.stdout)):
                shutil.copy2(R+'/'+e,f'{d}/{i}'); exes.append(f'{d}/{i}')
            cy=None
            if 'proof-compare' in target:
                cy=d+'/card-year'; shutil.copy2(R+'/target/plant/debug/card-year',cy)
            json.dump(dict(name=name,exes=exes,cy=cy,filters=filters,oracle='oracle' in target[1]),open(d+'/plan.json','w'))
            print('built',name,flush=True)
        finally:
            for path,text in texts.items(): open(path,'w').write(text)
def run(only):
    for name,*_ in P:
        if only and not any(name.startswith(o) for o in only): continue
        d=OUT+'/'+key(name)
        if not os.path.exists(d+'/plan.json'): print(f'## {name}: not built',flush=True); continue
        j=json.load(open(d+'/plan.json')); cwd=C+('oracle' if j['oracle'] else '')
        if j['cy']: shutil.copy2(j['cy'],R+'/target/plant/debug/card-year')
        red=[];ran=0
        for e in j['exes']:
            r=subprocess.run([e]+j['filters'],cwd=cwd,env=dict(ENV,CARGO_MANIFEST_DIR=cwd.rstrip('/')),text=True,stdout=subprocess.PIPE,stderr=subprocess.STDOUT)
            open(d+'/log','a').write(r.stdout)
            red+=re.findall(r'^test (\S+)(?: - should panic)? \.\.\. FAILED',r.stdout,re.M); ran+=sum(int(x) for x in re.findall(r'(\d+) (?:passed|failed)',r.stdout))
        print(f'## {name}: {"CAUGHT" if red else "MISSED"}, {len(red)} of {ran} red\n'+'\n'.join('   '+x for x in red[:14])+(f'\n   and {len(red)-14} more' if len(red)>14 else ''),flush=True)
{'build':build,'run':run}[sys.argv[1]](sys.argv[2:])
