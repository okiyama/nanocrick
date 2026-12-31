#!/usr/bin/env python3
"""Runs every plant against the tests named for it, in the plant clone. Output: one line per plant and a log of each run."""
import os,re,subprocess,sys,time
S='/tmp/claude-1000/s/932045526554/scratchpad/l6'
C=S+'/plant'; G=C+'/gym/card-year'
L=S+'/plantlogs'; os.makedirs(L,exist_ok=True)
b=open(S+'/plant-build.log').read()
B={}
for m in re.finditer(r'Executable (?:unittests |tests/)(\S+)\.rs \((\S+)\)',b):
    B['lib' if m[1]=='src/lib' else m[1]]=C+'/'+m[2]
B['ra004']=S+'/bins/run-assemble-004'
T=[ # plant, line, binary, tests
('P935','PROOF-935','proof-errors',['plan::the_two_hostile_streams','the_suite_runs_the_oracle_and_both_limits']),
('P935b','PROOF-935','proof-errors',['plan::the_streams_of_version_2_have']),
('P936','PROOF-936','proof-errors',['plan::the_two_hostile_streams']),
('P1113','PROOF-1113','proof-errors',['plan::a_stream_without_a_payment']),
('P937','PROOF-937','proof-errors',['plan::the_runs_begin_at_record_0']),
('P937b','PROOF-937','proof-errors',['plan::every_call_of_the_three_runs']),
('P1114','PROOF-1114','proof-errors',['plan::a_restarted_run_without_a_tail']),
('P1116','PROOF-1116','proof-errors',['files::every_call_is_numbered']),
('P938','PROOF-938','proof-errors',['files::an_error_leaves_nothing','files::a_failed_change_of_a_name']),
('P938b','PROOF-938','proof-errors',['files::an_error_leaves_nothing']),
('P939','PROOF-939','proof-errors',['files::storage_that_works_again']),
('P1117','PROOF-1117','proof-errors',['plan::call_n_of_its_kind']),
('P940','PROOF-940','proof-errors',['files::what_a_failed_sync_left_behind']),
('P941','PROOF-941','proof-errors',['plan::call_n_of_its_kind']),
('P942','PROOF-942','proof-errors',['defects::success_another_code']),
('P943','PROOF-943','proof-errors',['defects::success_another_code','defects::a_program_that_panics']),
('P944','PROOF-944','proof-errors',['defects::only_a_call_of_the_storage_seam']),
('P945','PROOF-945','proof-errors',['defects::a_program_that_commits_records','defects::counted_records_are_looked_for']),
('P946','PROOF-946','proof-errors',['defects::the_next_run_is_predicted']),
('P947','PROOF-947','proof-errors',['defects::a_next_run_that_leaves_a_sink_unsynced']),
('P948','PROOF-948','proof-errors',['defects::the_run_without_errors_agrees']),
('P949','PROOF-949','proof-errors',['plan::a_list_one_case_short']),
('P1115','PROOF-1115','proof-errors',['defects::an_error_that_the_run_never_got']),
('P950','PROOF-950','proof-errors',['plan::calls_that_differ_between_partitions']),
('P951','PROOF-951','proof-errors',['real::a_command_that_reports_success']),
('P1112','PROOF-1112','proof-errors',['real::a_command_that_reports_success']),
('P1112b','PROOF-1112','proof-errors',['real::the_limit_for_egress']),
('P952','PROOF-952','proof-errors',['real::a_command_without_the_limit']),
('P953','PROOF-953','proof-errors',['real::adapters_that_report_success']),
('P954','PROOF-954','proof-errors',['unsynced::']),
('P1111','PROOF-1111','proof-errors',['the_report_prints_both_splits']),
('P1111b','PROOF-1111','proof-errors',['unsynced::']),
('P1111c','PROOF-1111','proof-errors',['unsynced::']),
('P1118','PROOF-1118','proof-errors',['unsynced::a_second_run_that_does_not_resume']),
('P1160','PROOF-1160','proof-errors',['unsynced::']),
('P1161','PROOF-1161','proof-errors',['unsynced::a_second_run_of_fewer']),
('P1161b','PROOF-1161','proof-errors',['unsynced::a_second_run_that_stops']),
('P1119','PROOF-1119','proof-errors',['unsynced::an_engine_that_makes']),
]
for a,x in {'no-hang':['defects::a_program_that_does_not_end'],'reports-the-error':['defects::a_program_that_ignores_a_failed_push','defects::success_another_code'],
 'no-panic':['defects::a_program_that_panics'],'no-call-after':['defects::a_program_that_goes_on_with'],'counted-output-synced':['defects::a_program_that_commits_records'],
 'resumes-from-predicted':['defects::a_next_run_without_the_newest'],'restart-finishes':['defects::a_next_run_that_ends_with_an_error'],'outputs-equal':['defects::a_next_run_that_ends_with_an_error'],
 'outputs-durable':['defects::a_next_run_that_leaves_a_sink'],'invariants':['defects::a_final_image_that_violates'],'oracle-agrees':['defects::the_run_without_errors_agrees'],
 'limit-fails':['real::a_command_that_reports_success'],'limit-recovers':['real::a_command_without_the_limit'],'adapter-passes-on':['real::adapters_that_report_success'],
 'survives-the-cut':['unsynced::a_second_run_that_leaves_out','unsynced::a_second_run_that_does_not_resume'],'loses-both-images':['unsynced::an_engine_that_makes','unsynced::a_second_run_that_loses_more']}.items():
    T.append(('HOLDS:'+a,'PROOF-1110','proof-errors',x))
F='late_fees::'
T+=[
('E144','ENGINE-RUN-144','run-start',['a_manifest_of_rules_version_3_runs']),
('E147','ENGINE-RUN-147','run-start',['a_stopped_run_is_not_resumed_under_another']),
('E147','ENGINE-RUN-147','run-assemble',['an_image_of_the_same_stream_under_another_rules']),
('-','ENGINE-RUN-004','ra004',['no_parameter_but_the_manifest']),
('E036','ENGINE-RUN-036','run-start',['a_manifest_of_another_rules_version_or']),
('E036b','ENGINE-RUN-036','lib',['a_manifest_of_rules_version_1_2_or_3']),
('E037','ENGINE-RUN-037','run-start',['a_manifest_of_version_3_with_a_late_fee']),
('E113','ENGINE-RUN-113','run-start',['beside_an_image_file_a_dangling_link']),
('W143','RULES-WIRE-143','proof-core',['fees::generate_and_run_make','fees::the_set_and_the_flags']),
('W013','RULES-WIRE-013','proof-core',['fees::generate_and_run_make']),
('W013b','RULES-WIRE-013','proof-core',['fees::']),
('S063','RULES-STMT-063','proof-core',['fees::report_prints']),
('S064','RULES-STMT-064','proof-core',['fees::a_statement_that_is_cut']),
('S064b','RULES-STMT-064 075','proof-core',['fees::fees_this_year']),
('S101','RULES-STMT-101','proof-core',['fees::fees_this_year']),
('S103','RULES-STMT-103','proof-core',['fees::']),
('S103b','RULES-STMT-103','proof-core',['fees::']),
('S106','RULES-STMT-106','proof-core',['fees::report_prints']),
('S107','RULES-STMT-107','proof-core',['fees::report_prints']),
('S108','RULES-STMT-108','proof-core',['fees::report_prints']),
('I002','RULES-INV-002','proof-check',[F]),
('I003','RULES-INV-003','proof-check',[F]),
('I004','RULES-INV-004','proof-check',[F]),
('I013','RULES-INV-013','proof-check',[F]),
('I030','RULES-INV-030','proof-check',[F]),
('I031','RULES-INV-031','proof-check',[F]),
('I031b','RULES-INV-031','proof-check',[F]),
('I032','RULES-INV-032','proof-check',[F,'overtaken::']),
('I033','RULES-INV-033','proof-check',['overtaken::']),
('I034','RULES-INV-034','proof-check',['overtaken::']),
('I036','RULES-INV-036','proof-check',[F]),
('I037','RULES-INV-037','proof-check',[F]),
('I019','RULES-INV-019','proof-check',[F]),
('I020','RULES-INV-020','proof-check',[F]),
('I021','RULES-INV-021','proof-check',[F]),
('I038','RULES-INV-038','proof-check',[F]),
('P1179a','PROOF-1179','lib',['worked::']),
('P1179b','PROOF-1179','lib',['worked::']),
]
def run(name,binary,tests,plant):
    env=dict(os.environ); env.pop('NC_PLANT',None)
    if plant!='-': env['NC_PLANT']=plant
    t=time.time()
    r=subprocess.run([B[binary],'--test-threads=6',*tests],cwd=G,env=env,stdout=subprocess.PIPE,stderr=subprocess.STDOUT,text=True,errors='replace',timeout=1500)
    open(f'{L}/{name}.log','w').write(r.stdout)
    red=sorted(set(re.findall(r'^test (\S+) \.\.\. FAILED',r.stdout,re.M)))
    n=len(re.findall(r'^test \S+ \.\.\. ok',r.stdout,re.M))
    return red,n,time.time()-t
def out(*a): print(*a,flush=True)
only=set(sys.argv[1:])
if not only:
    seen=set()
    for p,line,bi,tests in T:
        if bi=='ra004': continue
        for x in tests: seen.add((bi,x))
    for bi in sorted({b for b,_ in seen}):
        red,n,s=run(f'base-{bi}',bi,sorted(x for b,x in seen if b==bi),'-')
        out(f'BASE {bi}: {n} ok, red {red} {s:.0f}s')
for p,line,bi,tests in T:
    if only and p not in only and line not in only: continue
    red,n,s=run(f'{p.replace(":","_")}-{line.split()[0]}-{bi}',bi,tests,p)
    out(f'{"RED  " if red else "GREEN"} {p} | {line} | {bi} | {len(red)} red of {len(red)+n} | {", ".join(red)} | {s:.0f}s')
# documents
def doc(label,path,edit,binary,tests):
    keep=open(path).read()
    new=edit(keep); assert new!=keep,label
    try:
        open(path,'w').write(new); red,n,s=run('doc-'+re.sub(r'\W+','-',label),binary,tests,'-')
    finally: open(path,'w').write(keep)
    out(f'{"RED  " if red else "GREEN"} doc: {label} | {len(red)} red of {len(red)+n} | {", ".join(red)}')
docs=[a for a in ['N1','N2','N3','N4','N9','N10','N11','N12','N13'] if 'rest' not in only or a not in ('N1','N2','N3','N4')]
if not only or 'doc' in only:
    BR=G+'/BREAKS.md'; ev=['breaks_md_has_an_entry_for_each']
    for a in docs:
        doc(f'PROOF-407 no entry names engine attack {a}',BR,lambda t,a=a:re.sub(rf'(engine\s+attack|by attack) {a}(?!\d)|(?<=\. |, )N12(?= does)',r'engine attack N99',t) if a=='N12' else re.sub(rf'engine\s+attack {a}(?!\d)','engine attack N99',t),'proof-evidence',ev)
    doc('PROOF-407 no entry names card-year attack power',BR,lambda t:t.replace('card-year attack power','card-year attack powder').replace('attack power','attack powder'),'proof-evidence',ev)
    doc('PROOF-407 B-072 is no entry of the class engine',BR,lambda t:re.sub(r'(## B-072 .*?- Class: )engine',r'\1harness',t,count=1,flags=re.S),'proof-errors',['breaks_md_names_every_case_of_b_072'])
    doc('PROOF-1110 a row gone from the table',C+'/docs/intent/gym/card-year/proof/proof-design.md',lambda t:re.sub(r'\n\| `adapter-passes-on` \|[^\n]*','',t,count=1),'proof-errors',['the_design_names_a_defective'])
