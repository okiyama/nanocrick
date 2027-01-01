#!/usr/bin/env python3
"""plants.py CLONE apply|run|grid [NAME..] : the plants of step 2, one build. The runner is that of L4b/plants4.py.
grid: every expiry case under each defect of one program; prints the cases that fail and whose stated values failed."""
import sys,os,re,subprocess
src=open('/home/julian/Projects/nanocrick-notes/out/v4/L4b/plants4.py').read()
on=lambda n:f'crate::plant("{n}")'
HELPER='''
pub fn plant(name: &str) -> bool {
    std::env::var("PLANT").is_ok_and(|v| v == name)
}
'''
K='src/proof/check.rs'; Q='src/proof/compare.rs'; S='src/settle/settlement.rs'; O='oracle/src/settle.rs'; W='src/wire/plan.rs'; B='src/proof/probe.rs'; R='src/world/params.rs'
EDITS_S=[
('src/lib.rs','pub mod world;\n','pub mod world;\n'+HELPER+'/// The table after the last TICK.\npub static LIVE: std::sync::Mutex<Vec<u8>> = std::sync::Mutex::new(Vec::new());\n'),
('oracle/src/lib.rs','mod plan;\n','mod plan;\n'+HELPER.replace('pub fn','pub(crate) fn')),
# the suite `invariants`
(K,'''"fees", "hostile-fees", "expiry", "hostile-expiry"].map(whole));''',f'''"fees", "hostile-fees", "expiry", "hostile-expiry"].map(whole));
    cases.retain(|c| !({on("EXPIRY-GONE")} && c.fixture == "expiry" || {on("HOSTILE-GONE")} && c.fixture == "hostile-expiry"));
    if {on("LATE-AT-FAST")} {{ cases.push(whole("hostile-expiry-clearing_after_expiry")); }}'''),
(K,'        cases.push(whole("hostile-expiry-clearing_after_expiry"));\n',f'        if !{on("LATE-GONE")} && !(scale == Scale::Long && {on("LATE-GONE-AT-LONG")}) {{ cases.push(whole("hostile-expiry-clearing_after_expiry")); }}\n'),
(K,'        for n in (1..=13).chain([17]).chain(of_one_image) {',f'        for n in (1..=13).chain([17]).chain(of_one_image).filter(|n| !(*n == 26 && {on("FLOOR-GONE-26")})) {{'),
(K,'chain([29, 30].into_iter().filter_map(version_4)) {',f'chain([29, 30].into_iter().filter_map(version_4)).filter(|n| !(*n == 29 && {on("FLOOR-GONE-29")})) {{'),
(K,'    report.evaluated.sort();',''.join(f'    if {on(f"NEVER-{n}")} {{ report.evaluated.retain(|i| *i != Invariant::V({n})); }}\n' for n in range(26,31))+f'    if {on("ONCE-NOT-28")} && input.header.epoch_id == 40 {{ report.evaluated.retain(|i| *i != Invariant::V(28)); }}\n    report.evaluated.sort();'),
(K,'to == state::CLEARED || to == state::EXPIRED && rules_version >= 4,',f'to == state::CLEARED || to == state::EXPIRED && rules_version >= 4 && !{on("V18-OLD")},'),
# the unnoticed expiries
(K,'        let expected = if late { "AFTER_END set" } else { "AFTER_END clear" };',f'''        if a.state() == state::EXPIRED {{
            f.require(!{on("SEES-SECOND")} || a.posted() != 0 || i128::from(a.settled_s()) % 86_400 == 0, Invariant::V(28), id, "settled_s", "a midnight", a.settled_s());
            f.require(!{on("SEES-AMOUNT")} || a.posted() <= a.request_amount() || a.flags() & flags::OVER_CLEARED != 0, Invariant::V(28), id, "flags", "OVER_CLEARED", a.flags());
        }}
        f.require(!{on("SEES-OPEN")} || a.state() != state::OPEN || i128::from(a.settled_s()) > over + 86_400, Invariant::V(26), id, "settled_s", "a day later", a.settled_s());
        let expected = if late {{ "AFTER_END set" }} else {{ "AFTER_END clear" }};'''),
(Q,'.zip(0..).filter(|((a, b), _)| a != b).map(|(_, i)| i).collect();',f'''.zip(0..).filter(|((a, b), _)| {{
        let (mut a, mut b): ([u8; 64], [u8; 64]) = ((*a).try_into().unwrap(), (*b).try_into().unwrap());
        for (plant, bytes) in [({on("BLIND-SECOND")}, 60..64), ({on("BLIND-FLAGS")}, 50..51), ({on("BLIND-COUNT")}, 26..28)] {{
            if plant {{ a[bytes.clone()].fill(0); b[bytes].fill(0); }}
        }}
        a != b
    }}).map(|(_, i)| i).collect();
    let slots: Vec<u32> = if {on("FIRST-SLOT")} {{ slots.into_iter().take(1).collect() }} else {{ slots }};'''),
# the image a commit left
(B,'        let read = image_of(image, header.epoch_id)?;\n',f'''        let mut read = if {on("LIVE-UNREAD")} {{ Image {{ header: *header, slots: vec![] }} }} else {{ image_of(image, header.epoch_id)? }};
        if {on("LIVE-UNREAD")} || {on("LIVE")} {{ read.slots = crate::LIVE.lock().unwrap().clone(); }}
'''),
(B,'        let ((), mut shared) = perform(&self.shared, shared, || inner.on_tick(tick_id, timestamp_ns, state));\n',f'''        let ((), mut shared) = perform(&self.shared, shared, || inner.on_tick(tick_id, timestamp_ns, state));
        if {on("LIVE-UNREAD")} || {on("LIVE")} {{ *crate::LIVE.lock().unwrap() = state.as_bytes().to_vec(); }}
'''),
(R,'            other => Rules::Unknown(UnknownRules(other)),',f'            5 if {on("FIVE-AS-4")} => Rules::V4(PaymentParams::default(), LateFeeParams::default(), HoldParams::default()),\n            other => Rules::Unknown(UnknownRules(other)),'),
('src/world/manifest.rs','if manifest.lines_before_identity().as_bytes() != stated {',f'if !{on("FIVE-AS-4")} && manifest.lines_before_identity().as_bytes() != stated {{'),
# one program, one example: the pipeline
(S,'            breaks = breaks.wrapping_add(u32::from(self.close_window(account)));',f'''            breaks = breaks.wrapping_add(u32::from(self.close_window(account)));
            if let (true, Some(hold_days)) = (closed.end > closed.start + 1 && {on("P-SEVERAL-DAYS-FIRST")}, self.k.hold_days()) {{
                self.end_holds(account, hold_days);
            }}'''),
(S,'            let over = approval.state() == state::OPEN && i64::from(second) - i64::from(approval.settled_s()) >= term;\n            if over && !is_due(&approval) {',f'''            let past = i64::from(second) - i64::from(approval.settled_s()) >= term;
            let last = {on("P-LAST-STEP")} && day_of(self.now) >= self.k.params().start_day + self.k.params().days;
            let over = approval.state() == state::OPEN && (past || last) || approval.state() == state::DECLINED && past && {on("P-DECLINED")};
            if over && (!is_due(&approval) || {on("P-SEVERAL-DAYS-FIRST")}) {{'''),
(S,'(closed.is_empty(), self.k.hold_days()) {',f'(closed.is_empty(), self.k.hold_days().or((self.k.rules_version() == 3 && {on("P-AT-3")}).then_some(7))) {{'),
# the oracle
(O,'''        close_window(&mut t, &plan, a);
''',f'''        close_window(&mut t, &plan, a);
        if let (true, Some(term_s)) = (closed_days.len() > 1 && {on("O-SEVERAL-DAYS-FIRST")}, term_s) {{
            for n in 0..plan.approvals {{ expire(&mut t, plan.approval(a, n), plan.ledger(a), settled_s, term_s); }}
        }}
'''),
(O,'    let term_s = plan.hold_term_s.filter(|_| closes_a_day);',f'''    let term_s = plan.hold_term_s.or({on("O-AT-3")}.then_some(604_800)).filter(|_| closes_a_day);
    let term_s = if {on("O-LAST-STEP")} && today >= plan.end_day {{ term_s.map(|_| i64::MIN) }} else {{ term_s }};'''),
(O,'    hold_term_s: Option<i64>,\n}','    hold_term_s: Option<i64>,\n    end_day: u64,\n}'),
(O,'            hold_term_s: (params.rules_version >= 4)','            end_day: last_day + 1,\n            hold_term_s: (params.rules_version >= 4)'),
(O,'    if t.u8(slot, approval::STATE) != OPEN || i64::from(now)',f'    if t.u8(slot, approval::STATE) != OPEN && !(t.u8(slot, approval::STATE) == DECLINED && {on("O-DECLINED")}) || i64::from(now)'),
]
LIB='lib proof::check::tests::'; C='proof-check '; V=C+'version_4::'; U=C+'unnoticed::the_checker_is_silent_over_every_unnoticed_expiry_and_compare_names_its_slots'
FAST=LIB+'every_scale_covers_golden_hostile_and_a_kill_run_over_hostile_short'
LATE=LIB+'release_and_long_add_the_fixture_of_the_clearings_after_an_expiry_and_fast_has_it_not'
SUITE=C+'the_suite_invariants_holds_at_every_barrier_of_its_streams'; EVERY=V+'the_suite_invariants_evaluates_v1_to_v30_at_every_barrier_of_the_fixtures_of_version_4'
MARK=V+'a_wrong_mark_in_one_image_of_expiry_fails_the_suite_invariants'
DISK='lib proof::probe::tests::the_invariants_judge_the_image_a_commit_left_on_disk_and_not_the_table_in_memory'
FIVE=V+'at_version_5_check_and_run_refuse_the_manifest_and_judge_nothing'
L1='proof-compare expiry_case_l1_holds_of_the_program_a_user_runs'; FASTO='proof-compare the_oracle_agrees_with_the_engine_at_every_barrier_of_the_fast_tier'
RUNS_S=[('PROOF-1203','EXPIRY-GONE',FAST),('PROOF-1203','HOSTILE-GONE',FAST),('PROOF-1203','LATE-GONE',LATE),('PROOF-1203','LATE-GONE-AT-LONG',LATE),('PROOF-1203','LATE-AT-FAST',LATE),
('PROOF-1203','FLOOR-GONE-26',SUITE),('PROOF-1203','FLOOR-GONE-29',SUITE),
*[('PROOF-1203',f'NEVER-{n}',t) for n in range(26,31) for t in (SUITE,EVERY)],('PROOF-1203','ONCE-NOT-28',SUITE),('PROOF-1203','NEVER-27',MARK),
('PROOF-1204','V18-OLD',L1),('PROOF-1204','V18-OLD',FASTO),('PROOF-1203','V18-OLD',SUITE),
*[('PROOF-1233',p,U) for p in ('SEES-SECOND','SEES-AMOUNT','SEES-OPEN','BLIND-SECOND','BLIND-FLAGS','BLIND-COUNT','FIRST-SLOT')],
('PROOF-190','LIVE',DISK),('PROOF-190','LIVE-UNREAD',DISK),('PROOF-188','FIVE-AS-4',FIVE)]
GRID=[a+b for b in ('SEVERAL-DAYS-FIRST','DECLINED','AT-3','LAST-STEP') for a in ('P-','O-')]
if sys.argv[2]=='grid':
    exe=sys.argv[1]+'/target/debug/card-year'; ids=[f'L{n}' for n in range(1,33)]+['X1']
    for plant in ['']+GRID:
        red=[]
        for i in ids:
            r=subprocess.run([exe,'attack','oracle','--scale','fast','--case',i],cwd=sys.argv[1],capture_output=True,text=True,env={**os.environ,'PLANT':plant})
            if r.returncode:
                f=re.findall(r'assertion (.*?): evaluated in \d+ cases.*failed in [1-9]',r.stdout)
                red.append(i+'['+','.join(x for x,w in (('pipeline','pipeline gives the values stated'),('oracle','the oracle gives the values stated')) if any(w in y for y in f))+f'; {len(f)} failed]')
        print(f'{plant or "no plant"}: {len(red)} red:',' '.join(red),flush=True)
    sys.exit()
exec(compile(src.replace('def test(plant','EDITS=EDITS_S; RUNS=RUNS_S\ndef test(plant',1),'plants4.py','exec'))
