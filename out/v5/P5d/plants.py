#!/usr/bin/env python3
"""plants.py CLONE apply|run [PREFIX,PREFIX...] : the plants of this lane, each behind the variable PLANT of the process.
The named test must be green without a plant and red with it. `off:LINE` switches the judgement of one line off."""
import os,re,subprocess,sys
R,cmd=sys.argv[1:3]; only=sys.argv[3] if len(sys.argv)>3 else ''; C=R+'/gym/card-year/'
on=lambda n:f'crate::plant("{n}")'
S='src/proof/change.rs'; J='src/proof/change/judge.rs'; X='src/proof/change/runs.rs'; F='src/proof/change/facts.rs'; W='src/proof/change/record.rs'; T='src/proof/change/report.rs'; P='src/proof/probe.rs'
EDITS=[('src/lib.rs','pub mod world;\n','pub mod world;\n/// Whether this defect is switched on.\npub fn plant(name: &str) -> bool {\n    std::env::var("PLANT").is_ok_and(|v| v == name)\n}\n'),
# the judge
(J,"    fn fails(&mut self, line: &'static str, run: RunId, text: String) {\n","    fn fails(&mut self, line: &'static str, run: RunId, text: String) {\n        if crate::plant(&format!(\"off:{line}\")) {\n            return;\n        }\n"),
(J,"    if !met {\n        found.push",'    if !met && !crate::plant(&format!("off:{line}")) {\n        found.push'),
(J,"        (false, false) => Outcome::Incomplete,",f"        (false, false) => if {on('NO-INCOMPLETE')} {{ Outcome::Passed }} else {{ Outcome::Incomplete }},"),
(J,"pub fn judge(comparison: &Comparison) -> Vec<Finding> {\n    let mut found = vec![];\n",f"pub fn judge(comparison: &Comparison) -> Vec<Finding> {{\n    let mut found = vec![];\n    if {on('KNOWS-FORGERY')} && comparison.streams.iter().flat_map(|s| &s.runs).flat_map(|r| &r.lives).any(|l| l.record_sha256 == [0xCD; 32]) {{\n        found.push(Finding {{ line: \"SWITCH-046\", failed: true, run: None, text: String::new() }});\n    }}\n"),
(J,"outcome == Outcome::Passed && comparison",f"(outcome == Outcome::Passed || {on('CLAIMS-UNPASSED')}) && comparison"),
(J,"s.facts.days >= 365",f"(s.facts.days >= 365 || {on('CLAIMS-SHORT')})"),
# the runs
(X,"executable,\n            arguments: args.to_args(),",f"executable: if {on('NO-HASH')} {{ [0; 32] }} else {{ executable }},\n            arguments: args.to_args(),"),
(X,"unchecked_change: true,",f"unchecked_change: !({on('NO-UNCHECKED')} && planned.stop.is_some()),"),
(X,"runs.extend(changed_at(facts, scale).into_iter()",f"runs.extend(changed_at(facts, scale).into_iter().skip(usize::from({on('FIRST-LEFT-OUT')}))"),
(X,"with_cases.or_else(|| july().next())",f"with_cases.filter(|_| !{on('ANY-JULY')}).or_else(|| july().next())"),
(X,"|| scale == Scale::Long {",f"|| scale == Scale::Long && !{on('LONG-IS-SHORT')} {{"),
(S,"if scale == Scale::Fast {",f"if scale == Scale::Fast || {on('NO-LIMITS')} {{"),
(X,"at_version(&stream.constants, version)?",f"at_version(&stream.constants, if {on('ALWAYS-5')} {{ 5 }} else {{ version }})?"),
(X,"signal == Some(9) && Evidence",f"{on('ALWAYS-LANDED')} || signal == Some(9) && Evidence"),
(X,"    table[8..].fill(0);",f"    if !{on('NOT-BLANK')} {{\n        table[8..].fill(0);\n    }}"),
(X,"        AuthSlot(slot).set_cycle_requests(0);",f"        if !{on('COUNTS-STAY')} {{\n            AuthSlot(slot).set_cycle_requests(0);\n        }}"),
(X,"run(RunId::N(1), vec![old(None)])",f"run(RunId::N(1), vec![if {on('N1-IS-5')} {{ new(None) }} else {{ old(None) }}])"),
(X,"vec![old(Some(after)), new(None)]",f"vec![if {on('N4-IS-5')} {{ new(Some(after)) }} else {{ old(Some(after)) }}, new(None)]"),
(X,"vec![new(Some(counted)), old(None)]",f"vec![new(Some(counted)), if {on('N5-IS-5')} {{ new(None) }} else {{ old(None) }}]"),
# the report
(S,"    if result == Outcome::Incomplete {",f"    if result == Outcome::Incomplete && !{on('NOT-UNAVAILABLE')} {{"),
(T,"    lines.extend(LIMITS_OF_IT.map(",f"    lines.extend(LIMITS_OF_IT.into_iter().skip(usize::from({on('SENTENCE-LEFT-OUT')})).filter(|s| !(s.starts_with(\"forged\") && {on('DECEIT-LEFT-OUT')})).map("),
(T,"    lines.extend(stream.parameters.lines()",f"    lines.extend(stream.parameters.lines().filter(|_| !{on('NO-PARAMETERS')})"),
(T,"    lines.push(format!(\"stream {name}: changed at each",f"    if !{on('EPOCHS-LEFT-OUT')} {{ lines.push(format!(\"stream {{name}}: changed at each"),
(T,"tried.join(\", \")));","tried.join(\", \"))); }"),
(T,".filter(|(epoch, table)| reference.is_none_or(",f".filter(|(epoch, table)| !{on('TABLES-LEFT-OUT')} && reference.is_none_or("),
(J,"        (true, _) => Outcome::Failed,",f"        (true, _) if {on('INCOMPLETE-FIRST')} && findings.iter().any(|f| !f.failed) => Outcome::Incomplete,\n        (true, _) => Outcome::Failed,"),
# the life and its record
(W,"constants.rules_version(), LifePhase::Restore(on_disk)",f"if {on('SAYS-5')} {{ 5 }} else {{ constants.rules_version() }}, LifePhase::Restore(on_disk)"),
(W,"slots.map_or_else(|| sha256(&vec![0; self.empty]), sha256)",f"slots.filter(|_| !{on('TABLE-EMPTY')}).map_or_else(|| sha256(&vec![0; self.empty]), sha256)"),
(P,"self.write_down(|account| account.phase(LifePhase::Commit(epoch_id)));",f"if !{on('NO-COMMIT-PHASE')} {{ self.write_down(|account| account.phase(LifePhase::Commit(epoch_id))); }}"),
(P,"        self.write_down(|account| account.reached(reached));",f"        if !{on('NO-REACHED')} {{ self.write_down(|account| account.reached(reached)); }}"),
(P,"        if let Err(e) = what(account) {",f"        if let Some(e) = what(account).err().filter(|_| !{on('SILENT-WRITE')}) {{"),
('src/proof/run_cmd.rs',"probe.life_record.is_some()\n        ||",f"probe.life_record.is_some() && !{on('STILL-EXPECTS')}\n        ||"),
('src/proof/run_cmd.rs',"(None, None) if args.unchecked_change && args.kill.is_some() =>",f"(None, None) if args.unchecked_change && args.kill.is_some() && !{on('KILL-RUN-UNCHECKED')} =>"),
('src/proof/life.rs',"if args.raw && args.life_record.is_some() {",f"if args.raw && args.life_record.is_some() && !{on('RAW-RECORD')} {{"),
('src/ops/chain.rs',"    if constants.rules_version() >= 5 {",f"    if constants.rules_version() >= 5 || {on('ALWAYS-FOUR')} {{"),
('src/run/change.rs',"first_limit.filter(|_| !options.unchecked_change)",f"first_limit.filter(|_| !options.unchecked_change && !{on('PAST-THE-LIMIT')})"),
('src/run/change.rs',"            return refuse(format!(\"epoch {stop} is that",f"            if {on('TOUCHES')} {{ let _ = std::fs::write(std::env::args().skip_while(|a| !a.contains(\"y15-\")).next().unwrap_or_default() + \"/left\", \"x\"); }}\n            return refuse(format!(\"epoch {{stop}} is that"),
('src/ops/limit.rs',"        if auth.cycle_requests() >= auth.request_limit() {",f"        static BEGUN: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);\n        if !BEGUN.swap(true, std::sync::atomic::Ordering::Relaxed) && {on('COUNT-IN-MEMORY')} {{\n            auth.set_cycle_requests(0);\n        }}\n        if auth.cycle_requests() >= auth.request_limit() {{"),
]
Y='comparison::'; Q='judged::'; Z='year::'
WHO=Q+'who_ran_which_version_is_judged_as_y17_states'; THR=Q+'the_throughout_run_is_judged_as_y17_states'; KILL=Q+'a_kill_is_what_its_evidence_shows'
MADE=Q+'a_run_that_was_not_made_is_missed'; DIFF=Q+'a_run_that_must_differ_is_the_one_its_line_describes_and_differs_in_a_decision'; CASE=Q+'a_case_whose_records_are_left_out_is_missed'
LOSS=Q+'a_change_that_loses_something_of_the_old_state_fails'; RULE=Q+'a_limit_rule_that_is_wrong_in_every_run_is_found_by_the_oracle'; FORG=Q+'the_two_forgeries_pass'; BYTE=Q+'a_changed_run_whose_first_part_leaves_a_byte_of_version_5_violates_an_invariant'
Y1Z=Y+'the_runs_over_y1_and_z_are_those_of_the_table_at_every_scale'; LIM=Y+'the_runs_over_limits_change_at_three_barriers_and_at_long_at_every_offered_one'
DIG=Y+'killed_changes_have_the_digests_of_the_page_and_the_runs_that_must_differ_those_of_y14'; SUITE=Y+'the_suite_passes_and_its_report_lets_a_second_party_repeat_it'; ARGS=Y+'every_life_is_a_process_of_the_program_with_the_same_arguments'
LAND=Y+'a_planned_kill_that_does_not_land_where_it_was_planned_makes_the_comparison_failed'; YEAR=Z+'a_year_with_a_history_beside_z_passes_and_the_report_claims_the_year'; NOYEAR=Z+'a_year_whose_first_request_follows_its_change_in_july_is_no_year'
REC='a_life_writes_down_what_it_applied_where_it_began_and_what_it_read'; PHASE='a_life_writes_down_its_phase_and_the_position_it_reached_before_it_is_killed'; W74='a_life_whose_record_cannot_be_written_ends_with_74_and_one_without_it_writes_none'
off=lambda n,t:('SWITCH-%03d'%n,'off:SWITCH-%03d'%n,t)
RUNS=[off(12,THR),off(13,THR),off(13,RULE)]+[off(n,CASE) for n in (14,15,16,19,20,21,22,23,24,51,52)]+[off(n,MADE) for n in (17,25,26,27)]+[off(28,WHO),off(29,WHO)]+[off(n,DIFF) for n in (30,31,32,33,34,35)]
RUNS+=[off(40,LOSS),off(41,WHO),off(44,THR),off(46,KILL),off(47,THR),off(48,NOYEAR)]
RUNS+=[('SWITCH-030','N1-IS-5',DIG),('SWITCH-031','COUNTS-STAY',DIG),('SWITCH-032','NOT-BLANK',DIG),('SWITCH-033','N4-IS-5',DIG),('SWITCH-034','N5-IS-5',DIG)]
RUNS+=[('SWITCH-036 PROOF-1305','NO-INCOMPLETE',MADE),('SWITCH-050','CLAIMS-UNPASSED',YEAR),('SWITCH-050','CLAIMS-SHORT',YEAR),('SWITCH-049 PROOF-1307','SENTENCE-LEFT-OUT',SUITE),('SWITCH-042 PROOF-1307','NO-PARAMETERS',SUITE)]
RUNS+=[('SWITCH-042 PROOF-1307','EPOCHS-LEFT-OUT',SUITE),('SWITCH-042 PROOF-1307','TABLES-LEFT-OUT',SUITE),('SWITCH-049 PROOF-1307','DECEIT-LEFT-OUT',SUITE),('SWITCH-036 PROOF-1305','INCOMPLETE-FIRST',MADE)]
RUNS+=[('SWITCH-018 PROOF-1304','SAYS-5',REC),('SWITCH-018 PROOF-1304','TABLE-EMPTY',REC),('SWITCH-045 PROOF-1304','NO-COMMIT-PHASE',PHASE),('SWITCH-045 PROOF-1304','NO-REACHED',PHASE),('PROOF-1304','SILENT-WRITE',W74)]
RUNS+=[('PROOF-1298 SWITCH-047','NO-HASH',ARGS),('PROOF-1299 SWITCH-029','NO-UNCHECKED',ARGS),('PROOF-1300','FIRST-LEFT-OUT',Y1Z),('PROOF-1301','ANY-JULY',LIM),('PROOF-1301','NO-LIMITS',LIM),('PROOF-1302','LONG-IS-SHORT',LIM)]
RUNS+=[('PROOF-1306','NOT-UNAVAILABLE',MADE),('PROOF-1308','off:PROOF-1308',KILL),('PROOF-1308','ALWAYS-5',BYTE),('PROOF-1317','off:PROOF-1317',KILL),('PROOF-693','off:PROOF-693',KILL),('PROOF-693','ALWAYS-LANDED',LAND),('PROOF-1310','KNOWS-FORGERY',FORG)]
EXPECT='a_life_with_a_record_is_not_held_to_the_numbers_of_the_whole_stream'; Y15='run_and_life_answer_each_request_of_the_example_y15_and_a_refusal_changes_no_file'
RUNS+=[('PROOF-1316','STILL-EXPECTS',EXPECT),('PROOF-692','KILL-RUN-UNCHECKED','a_kill_run_takes_no_unchecked_change'),('PROOF-694','RAW-RECORD','a_raw_life_has_no_record'),('PROOF-1303','ALWAYS-FOUR','a_life_of_the_version_before_has_three_operators_and_one_of_version_5_has_four'),('PROOF-1311','PAST-THE-LIMIT',Y15),('PROOF-1311','TOUCHES',Y15),('SWITCH-007','COUNT-IN-MEMORY',DIG)]
if cmd=='apply':
    bad=0
    for f,x,y in EDITS:
        t=open(C+f).read()
        if t.count(x)!=1: bad=1; print('NO',f,t.count(x),x)
        open(C+f,'w').write(t.replace(x,y))
    sys.exit(bad)
def test(plant,name):
    r=subprocess.run(['cargo','test','-p','nc-gym-card','--test','proof-change','--','--exact',name],cwd=R,capture_output=True,text=True,env={**os.environ,'PLANT':plant})
    m=re.search(r'^test \S+ \.\.\. (ok|FAILED)$',r.stdout,re.M); w=re.search(r"panicked at .*?:\n(.*)$",r.stdout+r.stderr,re.M)
    return m and m[1],w and w[1][:160]
runs=[r for r in RUNS if r[1].startswith(tuple(only.split(',')))]
bad=0
for n in sorted({n for _,_,n in runs}):
    g=test('',n); bad+=g[0]!='ok'; print('unplanted',g,n,flush=True)
for l,p,n in runs:
    g=test(p,n); bad+=g[0]!='FAILED'; print(g[0],'|',l,'|',p,'|',n,'|',g[1],flush=True)
print('bad',bad); sys.exit(bool(bad))
