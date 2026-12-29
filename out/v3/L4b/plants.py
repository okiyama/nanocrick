#!/usr/bin/env python3
"""Plants: one defect at a time in the committed tree, the tests named for it, the tree restored."""
import subprocess,sys,re,os
R='/home/julian/Projects/nanocrick-v3-compare'; C=R+'/gym/card-year/'
ENV=dict(os.environ,PATH=os.path.expanduser('~/.cargo/bin')+':'+os.environ['PATH'],CARGO_BUILD_JOBS='4',CARGO_TARGET_DIR=R+'/target/plant')
LIB=['-p','nc-gym-card','--lib']; CMP=['-p','nc-gym-card','--test','proof-compare']; MAT=['-p','nc-gym-card','--test','proof-matrix']; ORA=['-p','nc-gym-card-oracle']
W='proof::compare::payments::'; S='src/proof/compare/payments/'
P=[
# the oracle's parameters
('206 oracle refuses version 3','oracle/src/plan.rs','if !(1..=3).contains(&params.rules_version)','if !(1..=2).contains(&params.rules_version)',ORA,['version_3_is_accepted']),
('597 oracle accepts version 4','oracle/src/plan.rs','if !(1..=3).contains(&params.rules_version)','if !(1..=4).contains(&params.rules_version)',ORA,['any_other_rules_version']),
('1065a amount of 65,536 accepted','oracle/src/plan.rs','if value > 65_535 {\n                    return Err(format!("{name} is','if value > 65_536 {\n                    return Err(format!("{name} is',ORA,['at_version_3_an_amount']),
('1065b the second amount is judged first','oracle/src/plan.rs','for (name, value) in amounts {','for (name, value) in amounts.into_iter().rev() {',ORA,['at_version_3_an_amount']),
('1066 amounts judged at version 2 as well','oracle/src/plan.rs','if params.rules_version >= 3 {\n            let amounts','if params.rules_version >= 2 {\n            let amounts',ORA,['at_versions_1_and_2']),
('1067 the minimum without the late fee','oracle/src/settle.rs','            u32::from_le_bytes(read(table, slot, statement::MINIMUM_DUE))\n        } else {','            u32::from_le_bytes(read(table, slot, statement::MINIMUM_DUE)).saturating_sub(u16::from_le_bytes(read(table, slot, statement::LATE_FEE)).into())\n        } else {',ORA,['at_version_3_the_last_statement']),
('1068 the two amounts change places','src/proof/predict.rs','late_fee_first: params.late_fee_first,\n        late_fee_repeat: params.late_fee_repeat,','late_fee_first: params.late_fee_repeat,\n        late_fee_repeat: params.late_fee_first,',LIB+CMP[2:],['the_model_of_a_comparison','a_run_with_fee_amounts']),
('1068b the default amounts, not the manifest','src/proof/predict.rs','late_fee_first: params.late_fee_first,\n        late_fee_repeat: params.late_fee_repeat,','late_fee_first: 3_000,\n        late_fee_repeat: 4_100,',LIB+CMP[2:],['the_model_of_a_comparison','a_run_with_fee_amounts']),
# the fee streams
('1069a one fee stream is left out',S+'stated.rs','        f9("F9-at-midnight", 0),\n','',LIB,['proof::compare::payments','proof::compare::tests::every_scale']),
('1069b the number of fee streams is not judged',S[:-1]+'.rs','        streams_ran(&mut report, assertion::FEE_STREAMS, FEE_STREAMS, fee_streams);\n','',LIB,['proof::compare::payments','proof::compare::tests::every_scale']),
('1069c the comparison of a fee stream is not made',S[:-1]+'.rs','''                count(&ran);
                vec![disagreement(&ran, &oracle), worked::value_failures(case, "pipeline"''','''                count(&ran);
                vec![vec![], worked::value_failures(case, "pipeline"''',LIB,['proof::compare::payments','proof::compare::tests::every_scale']),
('1070a the pipeline is not held to the values',S[:-1]+'.rs','vec![disagreement(&ran, &oracle), worked::value_failures(case, "pipeline", &ran.outputs), worked','vec![disagreement(&ran, &oracle), vec![], worked',LIB,['proof::compare::payments','proof::compare::tests::every_scale']),
('1070b the oracle is not held to the values',S[:-1]+'.rs','worked::value_failures(case, "pipeline", &ran.outputs), worked::value_failures(case, "oracle", &oracle)]\n','worked::value_failures(case, "pipeline", &ran.outputs), vec![]]\n',LIB,['proof::compare::payments','proof::compare::tests::every_scale']),
('1070c a value of the text is wrong by a cent',S+'stated.rs','.statement(2, [0, 4_100, 607_100, 10_171, 1])','.statement(2, [0, 4_100, 607_100, 10_172, 1])',LIB,['proof::compare::payments','proof::compare::tests::every_scale']),
('1070d the general sentence on open_to_buy is left out',S+'stated.rs','''        self.relations.push(Relation { from: self.start_day + 1, of: (AUTH, "open_to_buy")''','''        #[cfg(any())]
        self.relations.push(Relation { from: self.start_day + 1, of: (AUTH, "open_to_buy")''',LIB,['proof::compare::payments','proof::compare::tests::every_scale']),
('1071 the values name settle',S+'stated.rs','/// A worked example.\n','use crate::settle as _;\n/// A worked example.\n',LIB,['the_module_of_the_stated']),
('1072 a cent is let pass',S+'worked.rs','(Some(required), Some(found)) if required == found => None','(Some(required), Some(found)) if (required - found).abs() <= 1 => None',LIB,['proof::compare::payments','proof::compare::tests::every_scale']),
# naming
('1076 the fee byte is no field','src/proof/compare.rs','fields(kind, rules_version).iter()','fields(kind, rules_version.min(2)).iter()',LIB+CMP[2:],['a_late_fee_changed','an_owed_bit','the_six_bytes']),
('1177 the field of the first byte alone','src/proof/compare.rs','f.range().contains(&byte) && f.read(a) != f.read(b)','f.range().contains(&byte)',LIB+CMP[2:],['an_owed_bit','the_six_bytes']),
('1177b the owed numbers go first','src/proof/compare.rs','fields(kind, rules_version).iter().find','fields(kind, rules_version).iter().rev().find',LIB+CMP[2:],['an_owed_bit','the_six_bytes']),
# calendar and versions
('1077 calendar-fees is not compared',S[:-1]+'.rs','vec![disagreement(&ran, &oracle), [of("pipeline"','vec![vec![], [of("pipeline"',LIB,['proof::compare::payments','proof::compare::tests::every_scale']),
('1078 the third fee is 3,000',S+'calendar.rs','[2_500, 3_500, 4_100, 4_100]','[2_500, 3_500, 3_000, 4_100]',LIB,['proof::compare::payments','proof::compare::tests::every_scale']),
('1078b the oracle is not judged',S[:-1]+'.rs','[of("pipeline", &ran.outputs), of("oracle", &oracle)].concat()]','of("pipeline", &ran.outputs)]',LIB,['proof::compare::payments','proof::compare::tests::every_scale']),
('1079 only the late and the short are looked at',S+'calendar.rs','        let wrong = (START_DAY..=START_DAY + DAYS).find_map(|today| {\n            let epoch = u64::from(today - START_DAY + 1);\n            let place = format!("{program}: account {account}, cycle day {cycle_day}, epoch {epoch}");\n            let Some(table) = outputs.tables.get(&epoch) else { return Some(format!("{place}: no table of this barrier")) };\n            let read = |slot: u32, offset: usize|','        if !misses { continue; }\n        let wrong = (START_DAY..=START_DAY + DAYS).find_map(|today| {\n            let epoch = u64::from(today - START_DAY + 1);\n            let place = format!("{program}: account {account}, cycle day {cycle_day}, epoch {epoch}");\n            let Some(table) = outputs.tables.get(&epoch) else { return Some(format!("{place}: no table of this barrier")) };\n            let read = |slot: u32, offset: usize|',LIB,['proof::compare::payments','proof::compare::tests::every_scale']),
('1080 a cent is let pass in the ledger',S+'calendar.rs','            if found != Some(required) {\n                return Some(format!("{place}, LEDGER cycle_late_fee','            if found.is_none_or(|f| (f - required).abs() > 1) {\n                return Some(format!("{place}, LEDGER cycle_late_fee',LIB,['proof::compare::payments','proof::compare::tests::every_scale']),
('1080b a cent is let pass on a statement',S+'calendar.rs','(found != Some(required)).then(|| format!("{place}, late_fee of','found.is_none_or(|f| (f - required).abs() > 1).then(|| format!("{place}, late_fee of',LIB,['proof::compare::payments','proof::compare::tests::every_scale']),
('1081a the oracle is not compared across versions',S[:-1]+'.rs','engine.into_iter().chain(oracle).collect()]','engine.into_iter().collect()]',LIB,['proof::compare::payments','proof::compare::tests::every_scale']),
('1081b the oracle may differ in the run tag',S[:-1]+'.rs','if program == "oracle" { &[] } else { &[RUN_TAG] }','&[RUN_TAG]',LIB,['proof::compare::payments','proof::compare::tests::every_scale']),
('1081c P0 runs with the default amounts',S[:-1]+'.rs','stream_of("P0").with_late_fees([0, 0])','stream_of("P0").with_late_fees(DEFAULT_LATE_FEES)',LIB,['proof::compare::payments','proof::compare::tests::every_scale']),
('1082 the check of the versions finds nothing',S[:-1]+'.rs','Ok(difference.map(|d| format!("{program}: rules version 2 against 3: {d}")))','Ok(difference.filter(|_| false))',LIB+CMP[2:],['versions','the_program_a_user_runs_charges_p0']),
# overtaken payments
('1180a one stream is left out',S+'stated.rs','''        Example::overtaken("T9b", &[(10, 12, 10, 0, 2, 1_000), (10, 12, 20, 0, 1, 3_000), (10, 12, 30, 0, 0, 2_000)])
            .owes(11, 0, 3)
            .credits(11, [6_000, 594_000, 0, 0, 0])
            .closes([6_000, 0, 594_000, 5_940, 0], [0, 3, 1, 3_000, 597_000]),
''','',LIB,['proof::compare::payments','proof::compare::tests::every_scale']),
('1180b the number of streams is not judged',S[:-1]+'.rs','        streams_ran(&mut report, assertion::OVERTAKEN_STREAMS, OVERTAKEN_STREAMS, overtaken_streams);\n','',LIB,['proof::compare::payments','proof::compare::tests::every_scale']),
('1181a the pipeline is not held to the values',S[:-1]+'.rs','''                    worked::value_failures(case, "pipeline", &ran.outputs),
                    worked''','''                    vec![],
                    worked''',LIB,['proof::compare::payments','proof::compare::tests::every_scale']),
('1181b the owed numbers of T2 are wrong',S+'stated.rs','''            .owes(11, 14, 7)
''','''            .owes(11, 30, 7)
''',LIB,['proof::compare::payments','proof::compare::tests::every_scale']),
('1184a the digest is not compared',S[:-1]+'.rs','(resumed.digest != ran.digest).then','(false).then',LIB,['proof::compare::payments','proof::compare::tests::every_scale']),
('1184b the tables are not compared',S[:-1]+'.rs','difference.into_iter().chain(digest).map','difference.into_iter().take(0).chain(digest).map',LIB,['proof::compare::payments','proof::compare::tests::every_scale']),
('1184c the second life starts over',S[:-1]+'.rs','if began.is_none() || began != required {','if false {',CMP,['a_resumed_case']),
('1184d the life stops at epoch 12',S[:-1]+'.rs','const STOPPED_AMONG_OVERTAKEN: u64 = 11','const STOPPED_AMONG_OVERTAKEN: u64 = 12',LIB,['proof::compare::payments','proof::compare::tests::every_scale']),
('1185a the owed bit is not in the bytes asked for',S+'stated.rs','0x00, 0x00, 0x00, 0x08, 0x02, 0x00]','0x00, 0x00, 0x00, 0x00, 0x02, 0x00]',LIB,['proof::compare::payments','proof::compare::tests::every_scale']),
('1185b the savepoint is not judged',S[:-1]+'.rs','                if id == T8 {','                if id == T8 && false {',LIB,['proof::compare::payments','proof::compare::tests::every_scale']),
('1185c only six bytes are read',S+'worked.rs','Some(slot) if slot[32..40] == required','Some(slot) if slot[32..38] == required[..6]',LIB,['proof::compare::payments','proof::compare::tests::every_scale']),
# fixtures
('1083 hostile-fees is not compared','src/proof/compare.rs','["payments", "hostile-payments", "fees", "hostile-fees"]','["payments", "hostile-payments", "fees"]',LIB,['proof::compare::payments','proof::compare::tests::every_scale']),
('1084 fees has another seed','src/proof/fixtures.rs','params: fees.clone(), mutations })','params: WorldParams { seed: 1, ..fees.clone() }, mutations })',MAT,['fees::']),
('1085a the kinds of version 2','src/proof/fixtures.rs','Some(MutationRequest { seed: 1, kinds: mutation_kinds(3)','Some(MutationRequest { seed: 1, kinds: mutation_kinds(2)',MAT,['fees::']),
('1085c the last kind is left out','src/proof/fixtures.rs','kinds: mutation_kinds(3).iter().map(|k| (k.to_string(), 1)).collect() }','kinds: mutation_kinds(3).iter().take(44).map(|k| (k.to_string(), 1)).collect() }',MAT,['fees::']),
('1085d a kind is applied twice','src/proof/fixtures.rs','kinds: mutation_kinds(3).iter().map(|k| (k.to_string(), 1)).collect() }','kinds: mutation_kinds(3).iter().map(|k| (k.to_string(), 2)).collect() }',MAT,['fees::']),
('1085b seed 2','src/proof/fixtures.rs','Some(MutationRequest { seed: 1, kinds: mutation_kinds(3)','Some(MutationRequest { seed: 2, kinds: mutation_kinds(3)',MAT,['fees::']),
# the pipeline
('pipeline: cap without the last bit (floor 1098, F4)','src/settle/settlement.rs','.min(self.statement(account, current - 1).minimum_due()) as u16','.min(self.statement(account, current - 1).minimum_due() & !1) as u16',CMP,['case_f','calendar']),
('pipeline: the cap is a u16','src/settle/settlement.rs','.min(self.statement(account, current - 1).minimum_due()) as u16','.min(u32::from(self.statement(account, current - 1).minimum_due() as u16)) as u16',CMP,['case_','calendar']),
('pipeline: looks back seven cycles','src/settle/settlement.rs','u32::from(LATE_FEE_CYCLES)','(u32::from(LATE_FEE_CYCLES) + 1)',CMP,['case_','calendar']),
('pipeline: looks back five cycles','src/settle/settlement.rs','u32::from(LATE_FEE_CYCLES)','(u32::from(LATE_FEE_CYCLES) - 1)',CMP,['case_','calendar']),
('pipeline: repeat decided from the marks','src/settle/settlement.rs','.late_fee() != 0)','.flags() & 1 != 0)',CMP,['case_','calendar']),
('pipeline: the fifth number is lost','src/ops/network.rs','below > OWED_NUMBERS + 1','below > OWED_NUMBERS',CMP+MAT[2:],['case_t','fees::hostile']),
('pipeline: a number out of turn stays owed','src/ops/network.rs','    ledger.set_payments_owed(owed & !bit);\n    true','    true',CMP+MAT[2:],['case_t']),
('pipeline: no number is ever owed (1187)','src/ops/network.rs','as u8 & ALL_OWED','as u8 & 0',CMP+MAT[2:],['case_t','fees::hostile']),
('pipeline: a number in turn leaves itself owed (1188)','src/ops/network.rs','| ((1 << n) - 1))','| ((2 << n) - 1))',CMP+MAT[2:],['case_t','fees::fees']),
('pipeline: no fee is ever charged (1098)','src/settle/settlement.rs','        ledger.set_cycle_late_fee(fee);\n        ledger.set_posted','        let fee = 0 * fee;\n        ledger.set_cycle_late_fee(fee);\n        ledger.set_posted',CMP+MAT[2:],['case_f0','fees::the_exports']),
]

import shutil,json
OUT=R+'/target/planted'
def sh(a,**k): return subprocess.run(a,cwd=R,env=ENV,text=True,stdout=subprocess.PIPE,stderr=subprocess.STDOUT,**k)
def key(n): return re.sub(r'[^A-Za-z0-9]+','-',n)[:60]
def build(only):
    os.makedirs(OUT,exist_ok=True)
    for name,f,old,new,target,filters in P:
        if only and not any(name.startswith(o) for o in only): continue
        d=OUT+'/'+key(name)
        if os.path.exists(d+'/plan.json') and not only: continue
        path=C+f; s=open(path).read()
        if s.count(old)!=1: print('PLACE',s.count(old),name,flush=True); continue
        open(path,'w').write(s.replace(old,new))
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
        finally: open(path,'w').write(s)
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
