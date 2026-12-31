#!/usr/bin/env python3
"""From out/v3/L5/plants.py; the choice, the rows for version 4 and the mutants are of step 0. Plants: one defect at a time in a clone of the commit, the tests named for it, the clone restored.
build: makes the test programs of each plant (compile only). run: runs them (under the machine lock)."""
import subprocess,sys,re,os,shutil,json
R='/tmp/claude-1000/s/932045526554/scratchpad/step0.EZFS/plant'; C=R+'/gym/card-year/'
ENV=dict(os.environ,PATH=os.path.expanduser('~/.cargo/bin')+':'+os.environ['PATH'],CARGO_BUILD_JOBS='4')
def T(n): return ['-p','nc-gym-card']+(['--lib'] if n=='lib' else ['--test',n])
K='src/proof/kills.rs'; W='src/proof/compare/payments/worked.rs'; P1='src/proof/compare/payments.rs'; SE='src/settle/settlement.rs'; NE='src/ops/network.rs'; RE='src/proof/report_cmd.rs'
LOOK='current.saturating_sub(u32::from(LATE_FEE_CYCLES))..current'
P=[
('1086a the kill after the first charge is left out',K,'[after(FIRST_FEE - 1), tick(FIRST_FEE), after(FIRST_FEE), tick(REPEAT_FEE)]','[after(FIRST_FEE - 1), tick(FIRST_FEE), tick(REPEAT_FEE)]','lib',['kills::']),
('1086b the TICK kills aim at the CHECKPOINT',K,'?.position.checked_sub(1)?;','?.position;','lib',['kills::']),
('1086d records are pulled ahead of the barrier',K,'batch: 1, ring: 1,','','lib',['kills::']),
('1086e only the first kill after a commit is judged',K,'KillIndex::After);\n    let failures','KillIndex::After).take(1);\n    let failures','lib',['kills::']),
('1087a the killed run of F0 is not kept',K,'matches!(case.schedule, Schedule::Uncredited | Schedule::Fees),','case.schedule == Schedule::Uncredited,','lib',['kills::']),
('1087b nothing is owed for the comparison of F0',K,'if uncredited || fees || id','if uncredited || id','lib',['kills::']),
('1088a the values are read after the outputs are gone',K,"""    if case.schedule == Schedule::Fees && !run.summary.is_empty() {""","""    if let Err(e) = compare_and_remove(run, killed, |dir| equals_oracle(assertion::KILLED_ORACLE, dir)) {
        run.end.failed.push(e.to_string());
        return;
    }
    if case.schedule == Schedule::Fees && !run.summary.is_empty() {""",'lib',['kills::']),
('1088b the fee is not looked at',K,'[("cycle_late_fee", 4_100), ("posted_balance", 611_200)]','[("posted_balance", 611_200), ("posted_balance", 611_200)]','lib',['kills::']),
('1088c the balance is not looked at',K,'[("cycle_late_fee", 4_100), ("posted_balance", 611_200)]','[("cycle_late_fee", 4_100), ("cycle_late_fee", 4_100)]','lib',['kills::']),
('1089 the comparison with the oracle finds nothing',K,'let Checked { assertion, failure } = compare(killed)?;','let Checked { assertion, .. } = compare(killed)?;\n    let failure: Option<String> = None;','lib',['kills::']),
('1099a F0 is counted at version 2',K,'        FEES => 3,','        FEES => 2,','lib',['kills::']),
('1099b version 3 has no lines',K,'for noted in [2, 3]','for noted in [2]','lib',['kills::']),
('1086f the last kill lands but the fee is charged twice after a restart',SE,'ledger.set_posted_balance(ledger.posted_balance().wrapping_add(i64::from(fee)));','static CHARGED: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);\n        let twice = !CHARGED.swap(true, std::sync::atomic::Ordering::Relaxed) && account == 0 && current == 2;\n        ledger.set_posted_balance(ledger.posted_balance().wrapping_add(i64::from(fee) * if twice { 2 } else { 1 }));','proof-kill',['two_late_fees']),
('1090 the matrix leaves fees out','src/proof/matrix.rs','["dense-hostile", "payments", "fees"]','["dense-hostile", "payments"]','proof-matrix',['each_scale','fees::']),
('1091a the export is not compared','src/proof/matrix.rs','let mut checks = vec![(assertion, case_failure(&expected.outputs, found))];','let mut checks = vec![(assertion, case_failure(&expected.outputs, found).filter(|why| !why.contains("export")))];','lib',['matrix::']),
('1092 determinism leaves fees out','src/proof/determinism.rs','streams.extend(["golden", "fees"]);','streams.extend(["golden"]);','proof-matrix',['each_scale','fees::']),
('1093a the digests are not compared','src/proof/determinism.rs','if first.digest != second.digest {','if false {','proof-matrix',['fees::']),
('1093b the epoch lines are not compared','src/proof/determinism.rs','    same_epochs(&first.epochs, &second.epochs)\n}','    let _ = same_epochs(&first.epochs, &second.epochs);\n    Ok(())\n}','proof-matrix',['fees::']),
('1190 the numbers just passed over are not owed',NE,'(u32::from(owed) << (n + 1) | ((1 << n) - 1))','(u32::from(owed) << (n + 1))','proof-compare',['t8_without_a_stop']),
('gap a: the number of judged barriers is not compared',P1,'(ran.checked != barriers).then','(false).then','proof-compare',['barriers','judge','checked','invariant']),
('gap a: the number judged is that of the tables',P1,'(ran.checked != barriers).then','(ran.checked > barriers).then','proof-compare',['barriers','judge','checked','invariant']),
('gap b: a total below the stated one passes',W,'if total == cents.to_string()','if total.parse::<u64>().is_ok_and(|t| t <= u64::from(cents))','lib',['worked']),
('gap b: a total that begins like the stated one passes',W,'if total == cents.to_string()','if total.starts_with(&cents.to_string())','lib',['worked']),
('gap b: a total that ends like the stated one passes',W,'if total == cents.to_string()','if total.ends_with(&cents.to_string())','lib',['worked']),
('gap c: the mark is cut off the printed line',W,'printed_line(statements, 0, cycle).unwrap_or("no line")','printed_line(statements, 0, cycle).unwrap_or("no line");\n        let (line, text) = (line.trim_end_matches(" PAST_DUE"), text.trim_end_matches(" PAST_DUE"))','lib',['worked']),
('gap c: a mark more passes',W,'if whole { line == text }','if whole { line == text || line.strip_suffix(" PAST_DUE") == Some(text) }','lib',['worked']),
('gap d: the distance is read modulo 8','src/proof/check.rs','highest - number <= NUMBERS_OWED','(highest - number) % 8 <= NUMBERS_OWED','proof-check',['within_five']),
('gap d: the distance has a sign','src/proof/check.rs','highest - number <= NUMBERS_OWED','(highest - number) as i16 <= NUMBERS_OWED as i16','proof-check',['within_five']),
('look back: five cycles from cycle 13 on',SE,LOOK,'current.saturating_sub(u32::from(LATE_FEE_CYCLES) - u32::from(current > 12))..current','settle',['fees']),
('look back: seven cycles from cycle 13 on',SE,LOOK,'current.saturating_sub(u32::from(LATE_FEE_CYCLES) + u32::from(current > 12))..current','settle',['fees']),
('look back: the cycle is read modulo 64',SE,'before.any(|cycle| self.statement(account, cycle)','before.any(|cycle| self.statement(account, cycle % 64)','settle',['fees']),
('alloc: the charge collects the cycles it looks at',SE,'amounts.amount(before.any(|cycle| self.statement(account, cycle).late_fee() != 0))','amounts.amount(before.by_ref().map(|cycle| self.statement(account, cycle).late_fee()).collect::<Vec<_>>().iter().any(|&fee| fee != 0))','alloc',[]),
('alloc: a payment out of turn is boxed',NE,'let (owed, bit) = (ledger.payments_owed(), 1 << (below - 2));','let (owed, bit) = (*std::hint::black_box(Box::new(ledger.payments_owed())), 1 << (below - 2));','alloc',[]),
('own 1179: the report leaves the mark out where no fee was charged',RE,'if constants.rules_version() >= 2 && s.flags() & statement_flags::PAST_DUE != 0 {','if constants.rules_version() >= 2 && s.flags() & statement_flags::PAST_DUE != 0 && (constants.late_fees().is_none() || s.late_fee() != 0) {','proof-compare',['fee_case_f22','fee_case_f0','overtaken_case']),
('own 1179: only the first line of a case is judged',W,'case.lines.iter().filter_map(judge)','case.lines.iter().take(1).filter_map(judge)','lib',['worked']),
# judged on the sources alone: nothing is built
('269a errors builds a pipeline itself','src/proof/errors.rs','use ','#[allow(dead_code)]\nfn other() {\n    let _ = nanocrick::Pipeline::builder;\n}\nuse ','=proof-sim',['assemble']),
('269b a file of errors runs a scenario itself','src/proof/errors/real.rs','use ','// run_once(\nuse ','=proof-sim',['assemble']),
('1094a a mutant of the late fee is missing','mutants/mutants.txt','mutant M-FEE-FIVE-CYCLES','mutant M-OTHER','=proof-evidence',['mutants::']),
('1094b a mutant is listed with another case','mutants/mutants.txt','test nc-gym-card proof-compare fee_case_f14_holds','test nc-gym-card proof-compare fee_case_f0_holds','=proof-evidence',['mutants::']),
('1094c one mutant is planted in place of another','mutants/mutants.txt','LATE_FEE_CYCLES) + 1)..current','LATE_FEE_CYCLES) + 2)..current','=proof-evidence',['mutants::']),
('1096 the memory of the settlement has no silent test','mutants/mutants.txt','silent nc-gym-card proof-compare fee_case_f0_holds_of_the_program_a_user_runs\n','','=proof-evidence',['mutants::']),
('1190b the memory of card.network has no silent test','mutants/mutants.txt','silent nc-gym-card proof-compare the_overtaken_case_t8_without_a_stop_holds_of_the_program_a_user_runs\n','','=proof-evidence',['mutants::']),
('1189a a mutant of the owed numbers is missing','mutants/mutants.txt','mutant M-OWED-BIT-KEPT','mutant M-OTHER','=proof-evidence',['mutants::']),
('378a no mutant covers section 6.6 (one is planted elsewhere)','mutants/mutants.txt','covers run-files-changed','covers run-export-is-the-last-commit','=proof-evidence',['mutants::']),
('412c a test of one case counts as the suite','tests/proof-evidence/tiers.rs','bodies.iter().filter(|b| !b.contains("case: Some(")).collect()','bodies.iter().collect()','proof-evidence',['tiers::']),
('floors: the floor of the resumed lives is that of before','src/proof/scale.rs','[78, 927, 4364]','[75, 927, 4364]','proof-kill',['the_suite_kills_passes']),
('412a the suite errors is run and not judged','tests/proof-errors.rs','.passed()','.to_owned_report()','=proof-evidence',['tiers::']),
('412b the suite errors is ignored','tests/proof-errors.rs','#[test]\nfn the_suite_passes_at_the_scale_fast','#[test]\n#[ignore = "x"]\nfn the_suite_passes_at_the_scale_fast','=proof-evidence',['tiers::']),
]
KEEP=['1086a', '1086b', '1086e', '1087a', '1087b', '1088a', '1088b', '1088c', '1089', '1099a', '1099b', '1090', '1091a', '1092', '1093a', '1190b', '1094a', '1094b', '1096', '1189a', '378a', '269a', 'floors']
P=[p for p in P if any(p[0].startswith(k+' ') or p[0].startswith(k+':') for k in KEEP)]
P+=[
('269c errors builds a pipeline under another name','src/proof/errors.rs','use ','#[allow(dead_code)]\nfn other() {\n    use nanocrick::Pipeline as Line;\n    let _ = Line::builder;\n}\nuse ','=proof-sim',['assemble']),
('412d the test of determinism is ignored','tests/proof-matrix.rs','#[test]\nfn determinism_passes_at_the_fast_scale','#[test]\n#[ignore = "x"]\nfn determinism_passes_at_the_fast_scale','=proof-evidence',['tiers::']),
('412e the test of errors is ignored','tests/proof-errors.rs','#[test]\nfn the_suite_passes_at_the_scale_fast','#[test]\n#[ignore = "x"]\nfn the_suite_passes_at_the_scale_fast','=proof-evidence',['tiers::']),
('1095 the mutant with a memory names the case without a kill','mutants/mutants.txt','test nc-gym-card proof-kill a_run_killed_on_both_sides_of_two_late_fees_charges_each_once_and_equals_the_oracle','test nc-gym-card proof-compare fee_case_f0_holds_of_the_program_a_user_runs','=proof-evidence',['mutants::']),
('1092b the case fees of determinism runs payments','src/proof/determinism.rs','make(&needed(name)?, &first)?;','make(&needed(if name == "fees" { "payments" } else { name })?, &first)?;','proof-matrix',['added_stream']),
('v4 look back: seven cycles from cycle 13 on at version 4 alone',SE,LOOK,'current.saturating_sub(u32::from(LATE_FEE_CYCLES) + u32::from(current > 12 && self.k.rules_version() == 4))..current','settle',['fees']),
]
# Mutants of the list, applied as `attack mutants` applies them: the named test has to fail, the silent one to pass.
for entry in open(C+'mutants/mutants.txt').read().split('\nmutant ')[1:]:
    i=entry.split('\n',1)[0]
    if i not in ('M-FEE-MEMORY','M-OWED-MEMORY','M-FEE-AFTER-CLOSE','M-FEE-CLEARED-AFTER-THE-STEP','M-FEE-DUE-TESTS-FIRST','M-FEE-AT-VERSION-2'): continue
    line=lambda w: (re.findall(r'^'+w+' (.*)$',entry,re.M) or [None])[0]
    body=entry.split('\nfind\n',1)[1]; f,r=body.split('\nreplace\n',1)
    take=lambda t: '\n'.join(l[1:] for l in t.split('\n') if l.startswith('|'))
    r=r.split('\n\n',1)[0]
    for what in ('test','silent'):
        if line(what):
            _,target,name=line(what).split()
            P.append((f'mutant {i} {what}',line('file').replace('gym/card-year/',''),take(f),take(r),target,[name]))
OUT=R+'/target/planted'
def sh(a): return subprocess.run(a,cwd=R,env=ENV,text=True,stdout=subprocess.PIPE,stderr=subprocess.STDOUT)
def key(n): return re.sub(r'[^A-Za-z0-9]+','-',n)[:70]
def chosen(only): return [p for p in P if not only or any(p[0].startswith(o) for o in only)]
def planted(f,old,new,first=False):
    s=open(C+f).read()
    n=s.count(old)
    if n!=1 and not first: return s,None
    return s,s.replace(old,new,1)
def exes(out): return re.findall(r'\((target/[^)]*)\)',out)
def build(only):
    os.makedirs(OUT,exist_ok=True)
    for name,f,old,new,t,filters in chosen(only):
        d=OUT+'/'+key(name)
        if t[0]=='=' or os.path.exists(d+'/plan.json') and not only: continue
        s,n=planted(f,old,new)
        if n is None: print('PLACE',s.count(old),name,flush=True); continue
        open(C+f,'w').write(n)
        try:
            b=sh(['cargo','test','--no-run']+T(t))
            if b.returncode: print('NO BUILD',name,re.findall(r'^error.*',b.stdout,re.M)[:3],flush=True); continue
            shutil.rmtree(d,ignore_errors=True); os.makedirs(d)
            shutil.copy2(R+'/'+exes(b.stdout)[-1],d+'/exe')
            if t.startswith('proof-'): shutil.copy2(R+'/target/debug/card-year',d+'/card-year')
            json.dump({},open(d+'/plan.json','w')); print('built',name,flush=True)
        finally: open(C+f,'w').write(s)
def run(only):
    keep=R+'/target/debug/card-year'
    for name,f,old,new,t,filters in chosen(only):
        d=OUT+'/'+key(name); s=None
        if t[0]=='=':
            s,n=planted(f,old,new,first=True)
            if s.count(old)<1: print('PLACE 0',name,flush=True); continue
            os.makedirs(d,exist_ok=True); exe=OUT+'/base-'+t[1:]
            if not os.path.exists(exe): print('no base',t,flush=True); continue
            open(C+f,'w').write(n)
        else:
            if not os.path.exists(d+'/plan.json'): print(f'## {name}: not built',flush=True); continue
            exe=d+'/exe'
            if os.path.exists(d+'/card-year'): shutil.copy2(d+'/card-year',keep)
        try: r=subprocess.run([exe]+filters,cwd=C,env=dict(ENV,CARGO_MANIFEST_DIR=C.rstrip('/')),text=True,stdout=subprocess.PIPE,stderr=subprocess.STDOUT)
        finally:
            if s is not None: open(C+f,'w').write(s)
        open(d+'/log','w').write(r.stdout)
        red=re.findall(r'^test (\S+) \.\.\. FAILED',r.stdout,re.M); ran=sum(int(x) for x in re.findall(r'(\d+) (?:passed|failed)',r.stdout))
        print(f'## {name}: {"CAUGHT" if red else "MISSED"}, {len(red)} of {ran} red\n'+'\n'.join('   '+x for x in red[:8]),flush=True)
def base(only):
    os.makedirs(OUT,exist_ok=True)
    for t in ['proof-sim','proof-evidence']:
        b=sh(['cargo','test','--no-run']+T(t)); shutil.copy2(R+'/'+exes(b.stdout)[-1],OUT+'/base-'+t)
{'build':build,'run':run,'base':base}[sys.argv[1]](sys.argv[2:])
