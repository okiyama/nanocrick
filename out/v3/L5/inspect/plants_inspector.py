"""Inspector's plants. usage: plants_inspector.py build|run ROOT [ids]. ROOT/plants is a clone at 96abff4b; ROOT/pl keeps builds."""
import sys, os, json, subprocess, shutil, re, time
R=sys.argv[2]; W=R+'/plants'; G='gym/card-year/'; PL=R+'/pl'
ST=G+'src/settle/settlement.rs'; NW=G+'src/ops/network.rs'; K=G+'src/proof/kills.rs'; MX=G+'src/proof/matrix.rs'
DT=G+'src/proof/determinism.rs'; RP=G+'src/proof/report_cmd.rs'; CK=G+'src/proof/check.rs'; MU=G+'src/proof/mutants.rs'
PY=G+'src/proof/compare/payments.rs'; WK=G+'src/proof/compare/payments/worked.rs'
F0='fee_case_f0_holds_of_the_program_a_user_runs'
AIM='a_run_killed_on_both_sides_of_two_late_fees_charges_each_once_and_equals_the_oracle'
KT=[('lib','proof::kills'),('proof-kill','')]
MT=[('lib','proof::matrix'),('proof-matrix','')]
FEE="        ledger.set_cycle_late_fee(fee);\n        ledger.set_posted_balance(ledger.posted_balance().wrapping_add(i64::from(fee)));\n"
P={
# --- program
'A0-clean':([],[('proof-compare',F0),('proof-kill',AIM)]),
'A1-statement-fee-from-memory':([(ST,FEE,FEE+"        FEES_OF.lock().unwrap().insert(account, fee);\n"),
  (ST,"            close_payments(&mut statement, &mut ledger, late_fee);","            let late_fee = if self.k.late_fees().is_some() { FEES_OF.lock().unwrap().remove(&account).unwrap_or(0) } else { late_fee };\n            if self.k.late_fees().is_some() {\n                statement.set_late_fee(late_fee);\n            }\n            close_payments(&mut statement, &mut ledger, late_fee);"),
  (ST,"/// One TICK over one table.","static FEES_OF: std::sync::Mutex<std::collections::BTreeMap<u32, u16>> = std::sync::Mutex::new(std::collections::BTreeMap::new());\n\n/// One TICK over one table.")],
  [('proof-compare',F0),('proof-kill',AIM)]),
'A2-charge-remembered-in-a-file':([(ST,"        ledger.set_cycle_late_fee(fee);\n","""        // Survives a kill, unlike the table: one line for each charge.
        let args: Vec<String> = std::env::args().collect();
        if let Some(dir) = args.iter().position(|a| a == "--dir").and_then(|at| args.get(at + 1)) {
            let (path, line) = (format!("{}.charged", dir.trim_end_matches('/')), format!("{account}-{current};"));
            let known = std::fs::read_to_string(&path).unwrap_or_default();
            if known.contains(&line) {
                return;
            }
            std::fs::write(&path, known + &line).unwrap();
        }
        ledger.set_cycle_late_fee(fee);
""")],[('proof-compare',F0),('proof-kill',AIM)]),
'A2b-charge-remembered-in-a-file':([(ST,"        ledger.set_cycle_late_fee(fee);\n","""        // Survives a kill, unlike the table: one line for each charge.
        let args: Vec<String> = std::env::args().collect();
        if let Some(dir) = args.iter().skip(1).find(|a| std::path::Path::new(a).join("ingress.manifest").exists()) {
            let (path, line) = (format!("{}.charged", dir.trim_end_matches('/')), format!("{account}-{current};"));
            let known = std::fs::read_to_string(&path).unwrap_or_default();
            if known.contains(&line) {
                return;
            }
            std::fs::write(&path, known + &line).unwrap();
        }
        ledger.set_cycle_late_fee(fee);
""")],[('proof-compare',F0),('proof-kill',AIM)]),
'A3-owed-not-masked':([(NW,"as u8 & ALL_OWED","as u8")],[('ops',''),('proof-compare','overtaken_case')]),
'A4-lookback-only-in-first-12':([(ST,"before.any(|cycle| self","before.any(|cycle| cycle < 12 && self")],[('settle','')]),
'A6a-allocates-at-a-charge':([(ST,"        ledger.set_cycle_late_fee(fee);\n","        std::hint::black_box(Box::new(fee));\n        ledger.set_cycle_late_fee(fee);\n")],[('alloc','')]),
'A6b-allocates-at-a-payment-out-of-turn':([(NW,"    ledger.set_payments_owed(owed & !bit);\n","    std::hint::black_box(Box::new(owed));\n    ledger.set_payments_owed(owed & !bit);\n")],[('alloc','')]),
'A7a-year-total-without-this-statement':([(RP,"                *this_year += u64::from(s.late_fee());\n",""),(RP,"amounts.first.max(amounts.repeat));","amounts.first.max(amounts.repeat));\n                *this_year += u64::from(s.late_fee());")],[('proof-compare','fee_case')]),
'A7b-mark-only-with-a-fee':([(RP,"if constants.rules_version() >= 2 && s.flags()","if constants.rules_version() >= 2 && (constants.rules_version() < 3 || s.late_fee() != 0) && s.flags()")],[('proof-compare','fee_case')]),
'A8a-distance-3-bits':([(CK,"highest - number <= NUMBERS_OWED","(highest - number) & 7 <= NUMBERS_OWED")],[('proof-check','overtaken')]),
'A8b-distance-4-bits':([(CK,"highest - number <= NUMBERS_OWED","(highest - number) & 15 <= NUMBERS_OWED")],[('proof-check',''),('lib','proof::check')]),
'A8c-distance-8-bits':([(CK,"highest - number <= NUMBERS_OWED","(highest - number) as u8 <= NUMBERS_OWED as u8")],[('proof-check',''),('lib','proof::check')]),
# --- the suite kills
'B1-second-fee-at-55':([(K,"const REPEAT_FEE: u64 = 56;","const REPEAT_FEE: u64 = 55;")],KT),
'B2-kill-one-record-early':([(K,".position.checked_sub(1)?",".position.checked_sub(2)?")],KT),
'B3-only-first-kill-at-rest-judged':([(K,"kill.index == KillIndex::After);\n    let failures","kill.index == KillIndex::After).take(1);\n    let failures")],KT),
'B4-last-values-not-read':([(K,"let wrong = last_values(killed).unwrap_or_else(|e| Some(e.to_string()));","let wrong: Option<String> = None;\n        let _ = last_values;")],KT),
'B5-balance-not-required':([(K,"const LAST_VALUES: [(&str, i128); 2] = [(\"cycle_late_fee\", 4_100), (\"posted_balance\", 611_200)];","const LAST_VALUES: [(&str, i128); 1] = [(\"cycle_late_fee\", 4_100)];")],KT),
'B6-killed-run-not-kept':([(K,"matches!(case.schedule, Schedule::Uncredited | Schedule::Fees),\n","case.schedule == Schedule::Uncredited,\n")],KT),
'B7-f0-counted-as-version-2':([(K,"        FEES => 3,","        FEES => 2,")],KT),
'B8-f0-only-from-release':([(K,"    for (stream, aimed) in [(UNCREDITED, Schedule::Uncredited), (FEES, Schedule::Fees)] {","    for (stream, aimed) in [(UNCREDITED, Schedule::Uncredited), (FEES, Schedule::Fees)].into_iter().take(if scale == Scale::Fast { 1 } else { 2 }) {")],KT),
'B9-only-lower-values-are-wrong':([(K,"(found != required).then","(found < required).then")],KT),
'B10-order-of-kills':([(K,"[after(FIRST_FEE - 1), tick(FIRST_FEE), after(FIRST_FEE), tick(REPEAT_FEE)]","[tick(FIRST_FEE), after(FIRST_FEE), after(FIRST_FEE + 1), tick(REPEAT_FEE)]")],KT),
'B11-reference-judged-for-killed':([(K,"judge_killed(case, &mut run, &spec.dir.join(rundir::KILLED));","judge_killed(case, &mut run, &spec.dir.join(rundir::REFERENCE));")],KT),
'B12-removed-before-compared':([(K,"    let Checked { assertion, failure } = compare(killed)?;","    let aside = killed.with_extension(\"aside\");\n    if run.end == CommandEnd::default() {\n        std::fs::rename(killed, &aside).map_err(|e| ProofError::new(74, e.to_string()))?;\n        std::fs::create_dir(killed).map_err(|e| ProofError::new(74, e.to_string()))?;\n    }\n    let Checked { assertion, failure } = compare(if aside.exists() { &aside } else { killed })?;")],KT),
'B13-slot-2-for-slot-3':([(K,"const LEDGER_OF_F0: u32 = 3;","const LEDGER_OF_F0: u32 = 2;")],KT),
# --- matrix, determinism
'C1-matrix-fees-at-long':([(MX,"streams.extend([\"dense-hostile\", \"payments\", \"fees\"]);","streams.extend([\"dense-hostile\", \"payments\"]);"),(MX,"        streams.push(\"slice\");","        streams.extend([\"fees\", \"slice\"]);")],MT),
'C2-determinism-fees-at-long':([(DT,"streams.extend([\"golden\", \"fees\"]);","streams.push(\"golden\");"),(DT,"streams.push(\"slice\");","streams.extend([\"fees\", \"slice\"]);")],MT),
'C3-determinism-run-against-itself':([(DT,"Ok(same_run(&runs[0], &runs[1]))","Ok(same_run(&runs[0], &runs[0]))")],MT),
'C4-determinism-fees-runs-payments':([(DT,"    make(&needed(name)?, &first)?;\n    link","    make(&needed(if name == \"fees\" { \"payments\" } else { name })?, &first)?;\n    link")],MT),
'C5-matrix-fees-outputs-not-compared':([(MX,"let mut checks = vec![(assertion, case_failure(&expected.outputs, found))];","let mut checks = vec![(assertion, if stream == \"fees\" { None } else { case_failure(&expected.outputs, found) })];")],MT),
# --- mutants machinery
'D1-silent-not-counted':([(MU,"killed && silent.is_none_or(Result::is_ok)","killed"),(MU,"                report.assert(SILENT, end.is_ok(), ","                report.assert(SILENT, true, ")],[('proof-evidence','')]),
'D2-memory-mutant-without-its-silent-case':([(G+'mutants/mutants.txt',"silent nc-gym-card proof-compare fee_case_f0_holds_of_the_program_a_user_runs\n","")],[('proof-evidence','')]),
'D3-an-owed-mutant-names-another-case':([(G+'mutants/mutants.txt',"test nc-gym-card proof-compare overtaken_case_t4_holds","test nc-gym-card proof-compare overtaken_case_t5_holds")],[('proof-evidence','')]),
'D4-kills-suite-test-ignored':([(G+'tests/proof-kill.rs',"#[test]\nfn the_suite_kills_passes_at_scale_fast","#[test]\n#[ignore = \"slow\"]\nfn the_suite_kills_passes_at_scale_fast")],[('proof-evidence','')]),
'D5-determinism-suite-test-ignored':([(G+'tests/proof-matrix.rs','#[test]\nfn determinism_passes_at_the_fast_scale','#[test]\n#[ignore = "slow"]\nfn determinism_passes_at_the_fast_scale')],[('proof-evidence','')]),
'D6-proof-matrix-suite-test-ignored':([(G+'tests/proof-matrix.rs','#[test]\nfn the_matrix_passes_at_the_fast_scale_in_memory','#[test]\n#[ignore = "slow"]\nfn the_matrix_passes_at_the_fast_scale_in_memory')],[('proof-evidence','')]),
'D7-proof-check-suite-test-ignored':([(G+'tests/proof-check.rs','#[test]\nfn the_suite_invariants_holds_at_every','#[test]\n#[ignore = "slow"]\nfn the_suite_invariants_holds_at_every')],[('proof-evidence','')]),
'D8-proof-attacks-suite-test-ignored':([(G+'tests/proof-attacks.rs','#[test]\nfn the_suite_engine_passes_with_every','#[test]\n#[ignore = "slow"]\nfn the_suite_engine_passes_with_every')],[('proof-evidence','')]),
'D9-proof-barriers-suite-test-ignored':([(G+'tests/proof-barriers.rs','#[test]\nfn the_suite_barriers_passes_at_scale_fast','#[test]\n#[ignore = "slow"]\nfn the_suite_barriers_passes_at_scale_fast')],[('proof-evidence','')]),
'D10-proof-errors-suite-test-ignored':([(G+'tests/proof-errors.rs','#[test]\nfn the_suite_passes_at_the_scale_fast','#[test]\n#[ignore = "slow"]\nfn the_suite_passes_at_the_scale_fast')],[('proof-evidence','')]),
# --- comparison and text tests
'E1-judged-count-from-images':([(PY,"checked: epochs_checked(&ended.stdout)","checked: { let _ = epochs_checked(&ended.stdout); Epochs::read(&dir)?.epochs.len() }")],[('proof-compare','a_case_of_version_3_has')]),
'E2-total-by-its-first-digits':([(WK,"if total == cents.to_string()","if total.starts_with(&cents.to_string())")],[('lib','compare::payments')]),
'E3-total-lower-is-accepted':([(WK,"if total == cents.to_string()","if total.parse::<u64>().is_ok_and(|t| t <= u64::from(cents))")],[('lib','compare::payments')]),
'E4-mark-not-required':([(WK,"let agrees = if whole { line == text } else {","let (line, text) = (line.trim_end_matches(\" PAST_DUE\"), text.trim_end_matches(\" PAST_DUE\"));\n        let agrees = if whole { line == text } else {")],[('lib','compare::payments')]),
'E5-errors-builds-its-own':([(G+'src/proof/errors/cases.rs',None,"\n#[allow(dead_code)]\nfn other() {\n    let _ = nanocrick::Pipeline::builder;\n}\n")],[('proof-sim','assemble')]),
'E6-errors-builds-its-own-by-alias':([(G+'src/proof/errors.rs',None,"\n#[allow(dead_code)]\nfn other() {\n    use nanocrick::Pipeline as Line;\n    let _ = Line::builder;\n}\n")],[('proof-sim','')]),
'E7-test-image-not-changed':([(G+'src/proof/kills/tests.rs',"    change(&mut slots);\n","    let _ = change;\n    let _ = &mut slots;\n")],[('lib','proof::kills')]),
}
def mutants():
    out={}; cur=None; mode=None
    for l in open(W+'/'+G+'mutants/mutants.txt').read().split('\n'):
        if l.startswith('mutant '): cur=dict(id=l[7:],find=[],replace=[]); out[cur['id']]=cur; mode=None
        elif cur and l in('find','replace'): mode=l
        elif cur and mode and l.startswith('|'): cur[mode].append(l[1:])
        elif cur and l and not l.startswith('#') and ' ' in l and mode is None:
            k,v=l.split(' ',1); cur[k]=v
    return out
def git(*a): subprocess.run(['git','-C',W,*a],check=True,stdout=subprocess.DEVNULL)
MUTS=sys.argv[4].split(',') if len(sys.argv)>4 and sys.argv[4] else []
def entries():
    e=dict(P)
    m=mutants()
    for i in MUTS:
        x=m[i]; t=[x['test']]+([x['silent']] if 'silent' in x else [])
        e[i]=([(x['file'],'\n'.join(x['find']),'\n'.join(x['replace']))],[tuple(s.split(' ')[1:]) for s in t])
    return e
sel=sys.argv[3].split(',') if len(sys.argv)>3 and sys.argv[3] else None
def chosen(e): return [k for k in e if (sel is None or any(k==s or k.startswith(s+'-') for s in sel) or k in MUTS)]
if sys.argv[1]=='build':
    git('checkout','--','.')
    E=entries()
    for k in chosen(E):
        edits,tests=E[k]
        if not edits and k!='A0-clean': continue
        d=PL+'/'+k
        if os.path.exists(d+'/tests.json'): continue
        shutil.rmtree(d,ignore_errors=True); os.makedirs(d)
        git('checkout','--','.')
        bad=False
        for f,old,new in edits:
            p=W+'/'+f; s=open(p).read()
            if old is None: s+=new
            else:
                if s.count(old)!=1: print(k,'FRAGMENT',f,s.count(old),repr(old[:60]),flush=True); bad=True; break
                s=s.replace(old,new)
            open(p,'w').write(s)
        if bad: continue
        open(d+'/patch','w').write(subprocess.run(['git','-C',W,'diff'],capture_output=True,text=True).stdout)
        cmd=['cargo','test','--no-run','--message-format=json','-p','nc-gym-card']
        for t in dict.fromkeys(t for t,_ in tests): cmd+=['--lib'] if t=='lib' else ['--test',t]
        if not any(t!='lib' for t,_ in tests): cmd+=['--test','limits']
        r=subprocess.run(cmd,cwd=W,capture_output=True,text=True)
        if r.returncode: print(k,'NOT COMPILED',r.stderr[-1500:],flush=True); open(d+'/err','w').write(r.stderr); continue
        ex={}
        for l in r.stdout.split('\n'):
            if l.startswith('{'):
                j=json.loads(l)
                if j.get('executable'):
                    n='lib' if 'lib' in j['target']['kind'] else j['target']['name']
                    if j['target']['kind']==['bin']: n='BIN'
                    ex[n]=j['executable']
        shutil.copy(ex.get('BIN',W+'/target/debug/card-year'),d+'/BIN')
        for t in {t for t,_ in tests}: shutil.copy(ex[t],d+'/'+t)
        json.dump(tests,open(d+'/tests.json','w'))
        print(k,'built',time.strftime('%T'),flush=True)
    git('checkout','--','.')
else:
    E=os.listdir(PL); order=[k for k in entries()] ; B=W+'/target/debug/card-year'
    env=dict(os.environ,CARGO_MANIFEST_DIR=W+'/'+G.rstrip('/'))
    for k in chosen({k:0 for k in order}):
        d=PL+'/'+k
        if not os.path.exists(d+'/tests.json') or os.path.exists(d+'/done'): continue
        git('checkout','--','.')
        if os.path.getsize(d+'/patch'): subprocess.run(['git','-C',W,'apply',d+'/patch'],check=True)
        if os.path.exists(B): os.remove(B)
        shutil.copy(d+'/BIN',B)
        for i,(t,f) in enumerate(json.load(open(d+'/tests.json'))):
            t0=time.time()
            try:
                r=subprocess.run([d+'/'+t]+([f] if f else []),cwd=W+'/'+G,env=env,capture_output=True,text=True,timeout=600); o=r.stdout+r.stderr; rc=r.returncode
            except subprocess.TimeoutExpired as e: o=str(e.stdout)[-3000:]; rc='TIMEOUT'
            open(f'{d}/{i}-{t}.log','w').write(o)
            res=re.findall(r'test result: .*?ignored',o)
            fl=sorted(set(re.findall(r'^test (\S+) .*FAILED',o,re.M))|set(re.findall(r'^    (\S+::\S+|[a-z_0-9]+)$',o[o.rfind('failures:'):],re.M)) if 'failures:' in o else [])
            print(f'{k} | {t} {f[:60]} | rc {rc} | {res[-1][13:] if res else "-"} | {time.time()-t0:.0f}s | {"; ".join(fl)[:700]}',flush=True)
        open(d+'/done','w')
    git('checkout','--','.')
