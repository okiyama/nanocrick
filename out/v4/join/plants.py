#!/usr/bin/env python3
"""plants.py CLONE build | run : each plant puts one defect into the clone's code and builds the test programs named for it
(copied to CLONE/target/plants/NAME); `run` runs them (call it under the machine lock) and prints which tests go red."""
import subprocess, os, shutil, sys, re, glob
W=sys.argv[1].rstrip('/')+'/'; C=W+'gym/card-year/'; T=W+'target/plants/'
K='src/run/constants.rs'; M='src/world/manifest.rs'; H='hold_days: params.rules.holds().map_or(0, |holds| holds.hold_days),'
FEES='world.rules.late_fees().map_or((0, 0), |fees| (fees.late_fee_first, fees.late_fee_repeat))'
TERM='hold_days: world.rules.holds().map_or(0, |holds| holds.hold_days),'
RUN=['run-assemble','run-start','settle']
TAG='    tag_of_identity(&manifest.identity())\n'
def without(lines):
    return '''    let text = String::from_utf8(manifest.to_bytes()).unwrap();
    let kept: String = text.lines().filter(|l| ![%s].contains(&l.split(" = ").next().unwrap())).collect();
    tag_of_identity(&sha2::Digest::finalize(<sha2::Sha256 as sha2::Digest>::new_with_prefix(kept)).into())
''' % ', '.join('"%s"'%l for l in lines+['identity'])
ALL=['rules_version','payer_classes','payment_lead_weights','payment_late_max_days','payment_stop_max','payment_over_max','payment_split_permille','payment_edge_permille','records_payment','payments','payments_beyond_range','late_fee_first','late_fee_repeat','hold_days','uncleared_permille','approvals_never_cleared']
plants=[
# item 1
('check-term-0',['world-check'],[('src/world/check.rs',H,'hold_days: 0,')]),
('check-term-7',['world-check'],[('src/world/check.rs',H,'hold_days: 7,')]),
('mutate-term-0',['lib'],[('src/world/mutate/targets.rs',H,'hold_days: 0,')]),
('mutate-term-7',['lib'],[('src/world/mutate/targets.rs',H,'hold_days: 7,')]),
('generate-term-0',['world-gen'],[('src/world/generate.rs',H,'hold_days: 0,')]),
('check-names-3',['world-check'],[('src/world/check.rs','{ params.rules.version() }','{ params.rules.version().min(3) }')]),
('mutate-names-3',['lib'],[('src/world/mutate/targets.rs','rules_version: params.rules.version(),','rules_version: params.rules.version().min(3),')]),
('generate-names-3',['world-gen','lib'],[('src/world/generate.rs','rules_version: params.rules.version(),','rules_version: params.rules.version().min(3),')]),
# item 3
('fees-lost-at-4',RUN,[(K,FEES,'if manifest.rules_version() == 3 { '+FEES+' } else { (0, 0) }')]),
('fees-exchanged',RUN,[(K,'(fees.late_fee_first, fees.late_fee_repeat)','(fees.late_fee_repeat, fees.late_fee_first)')]),
('term-7',RUN,[(K,TERM,'hold_days: 7,')]),
('term-plus-1',RUN,[(K,TERM,'hold_days: world.rules.holds().map_or(0, |holds| (holds.hold_days + 1).min(3_660)),')]),
('no-expiry',RUN,[('src/settle/settlement.rs','(closed.is_empty(), self.k.hold_days())','(closed.is_empty(), self.k.hold_days().filter(|_| false))')]),
('runs-version-3-for-4',RUN,[(K,'rules_version: manifest.rules_version(),','rules_version: if manifest.rules_version() == 4 { 3 } else { manifest.rules_version() },')]),
# item 4
('oracle-term-0',['lib','proof-compare'],[('src/proof/predict.rs','hold_days: params.hold_days,','hold_days: 0,')]),
('oracle-term-7',['lib','proof-compare'],[('src/proof/predict.rs','hold_days: params.hold_days,','hold_days: if params.rules_version >= 4 { 7 } else { 0 },')]),
# item 5
('tag-without-the-version',['run-assemble','run-start'],[(K,TAG,without(ALL))]),
('tag-without-the-fees',['run-assemble','run-start'],[(K,TAG,without(['late_fee_first','late_fee_repeat']))]),
('tag-without-the-term',['run-assemble','run-start'],[(K,TAG,without(['hold_days']))]),
('missing-term-is-7',['run-start'],[(M,'        for (name, _) in params.fields() {\n','        for (name, _) in params.fields() {\n            if name == "hold_days" && !lines.rest.clone().next().is_some_and(|l| l.starts_with("hold_days = ")) {\n                continue;\n            }\n'),
  (M,'        if manifest.lines_before_identity().as_bytes() != stated {','        if manifest.lines_before_identity().replace("hold_days = 7\\n", "") != text.replace("hold_days = 7\\n", "") {')]),
('version-4-unknown',['run-start','run-assemble'],[('src/wire/consts.rs','RangeInclusive<u32> = 1..=4;','RangeInclusive<u32> = 1..=3;')]),
('default-term-5',['run-start'],[('src/world/params.rs','HoldParams { hold_days: 7, uncleared_permille: 10 }','HoldParams { hold_days: 5, uncleared_permille: 10 }')]),
# item 6
('refusal-too-late',['proof-core'],[('src/run/inputs.rs','    run_constants(&manifest)?;\n','')]),
('versions-not-judged-before',['proof-core'],[('src/run/inputs.rs','    run_constants(&manifest)?;\n',''),('src/run/inputs.rs','    check_lines(&manifest, manifest.params.statements_per_account(), manifest.params.slot_count())?;\n','')]),
]
env=dict(os.environ,PATH=os.path.expanduser('~/.cargo/bin:')+os.environ['PATH'],CARGO_BUILD_JOBS='6'); only=set(sys.argv[3:])
for name,tests,edits in plants:
    if only and name not in only: continue
    d=T+name
    if sys.argv[2]=='build':
        orig={f:open(C+f).read() for f,_,_ in edits}
        try:
            for f,a,b in edits:
                t=open(C+f).read(); assert t.count(a)==1,(name,f,t.count(a)); open(C+f,'w').write(t.replace(a,b))
            cmd=['cargo','test','-p','nc-gym-card','--no-run']+sum((['--lib'] if t=='lib' else ['--test',t] for t in tests),[])
            r=subprocess.run(cmd,cwd=C,env=env,capture_output=True,text=True)
            if r.returncode: print('DOES NOT BUILD',name,r.stderr[-1500:]); continue
            shutil.rmtree(d,ignore_errors=True); os.makedirs(d)
            for p in re.findall(r'Executable.*\((.*)\)',r.stderr): shutil.copy(os.path.join(W,p),d)
            print('built',name,len(os.listdir(d)),flush=True)
        finally:
            for f,t in orig.items(): open(C+f,'w').write(t)
    else:
        red=[];n=0
        for p in sorted(glob.glob(d+'/*')):
            r=subprocess.run([p],cwd=C,env=env,capture_output=True,text=True,timeout=900)
            n+=len(re.findall(r'^test .* \.\.\. ',r.stdout,re.M)); red+=[os.path.basename(p).rsplit('-',1)[0]+'::'+t for t in re.findall(r'^test (.+?)(?: - should panic)? \.\.\. FAILED',r.stdout,re.M)]
        print(f'{name}: {len(red)} of {n} red'); [print('   ',t) for t in red[:14]]; print('     ...' if len(red)>14 else '',flush=True)
