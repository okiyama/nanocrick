#!/usr/bin/env python3
"""plants3.py CLONE apply|run [NAME..] : the plants of part 3, one build, each behind the variable PLANT. A plant errs at version 4
alone unless its name says BELOW. The named tests must be green without the plant and red with it. SILENT-x: the invariant x is
evaluated and what it finds is dropped."""
import os,re,subprocess,sys
R,cmd,*only=sys.argv[1:]; C=R+'/gym/card-year/'
on=lambda n:f'crate::plant("{n}")'
i4=lambda n:f'(input.constants.rules_version() == 4 && {on(n)})'
c4=lambda n:f'(c.rules_version() == 4 && {on(n)})'
k4=lambda n:f'(constants.rules_version() == 4 && {on(n)})'
K='src/proof/check.rs'
EDITS=[
('src/lib.rs','pub mod world;\n','''pub mod world;

pub fn plant(name: &str) -> bool {
    std::env::var("PLANT").is_ok_and(|v| v == name)
}
pub fn silent(name: &str) -> bool {
    std::env::var("PLANT").is_ok_and(|v| v.strip_prefix("SILENT-") == Some(name))
}
'''),
# what is followed
(K,'(rules_version > FOLLOWED).then(',f'(rules_version > FOLLOWED && !{on("FOLLOW-5")}).then('),
(K,'pub fn check_image(input: &CheckInput<\'_>) -> CheckReport {\n    let mut report = CheckReport::default();\n    if input.constants.rules_version() > FOLLOWED {',f'''pub fn check_image(input: &CheckInput<'_>) -> CheckReport {{
    let mut report = judged(input);
    if input.constants.rules_version() == 4 {{
        report.violations.retain(|v| !crate::silent(&v.invariant.name()));
    }}
    report
}}
fn judged(input: &CheckInput<'_>) -> CheckReport {{
    let mut report = CheckReport::default();
    if input.constants.rules_version() > FOLLOWED || {i4("FOLLOW-3")} {{'''),
(K,'pub(crate) fn transitions(input: &CheckInput<\'_>, previous: &[u8]) -> Vec<Violation> {\n    if',f'''pub(crate) fn transitions(input: &CheckInput<'_>, previous: &[u8]) -> Vec<Violation> {{
    let mut found = between_two(input, previous);
    found.retain(|v| !(input.constants.rules_version() == 4 && crate::silent(&v.invariant.name())));
    found
}}
fn between_two(input: &CheckInput<'_>, previous: &[u8]) -> Vec<Violation> {{
    if'''),
# which are evaluated, and where
(K,'    let clean = input.clean == Some(true);\n',f'''    let as_if = CheckInput {{ clean: if {i4("UNCLEAN")} && input.clean == Some(false) || {i4("UNKNOWN")} && input.clean.is_none() {{ Some(true) }} else {{ input.clean }}, well_formed: input.well_formed && !{i4("NOT-WELL")}, payments: if {i4("NO-INGRESS")} && input.payments.is_none() {{ Some(&[]) }} else {{ input.payments }}, egress: input.egress.filter(|_| !({i4("V17-WF")} && !input.well_formed)), ..*input }};
    let input = &as_if;
    let clean = input.clean == Some(true);
'''),
(K,'|version| input.constants.rules_version() >= version);',f'|version| input.constants.rules_version() >= version || version == 4 && {on("BELOW-NAMED")});'),
(K,'        if version_4 {\n            expiries(',f'        if version_4 && !({on("V26-CLEAN")} && !clean) && !({on("V26-DIR")} && input.egress.is_none()) {{\n            expiries('),
(K,'        report.evaluated.extend([26, 27, 28].map(Invariant::V));\n',f'''        if {on("V26-CLEAN")} && !clean || {on("V26-DIR")} && input.egress.is_none() {{
            report.skipped.extend([26, 27, 28].map(|n| (Invariant::V(n), "planted")));
        }} else {{
            report.evaluated.extend([26, 27, 28].map(Invariant::V));
        }}
'''),
(K,'        None => report.skipped.extend(between.map(|i| (i, "no image of an earlier epoch"))),',f'''        None if {i4("29-UNNAMED")} => report.skipped.extend(between.take(2).map(|i| (i, "no image of an earlier epoch"))),
        None => {{
            if {i4("29-ALONE")} {{
                for id in input.constants.slots(SlotKind::Approval).map(|id| id as u32) {{
                    let a = ApprovalSlot(slot(input.slots, id));
                    f.require(a.state() != state::EXPIRED || i64::from(a.settled_s()) >= 727_200, Invariant::V(29), id, "settled_s", 727_200, a.settled_s());
                    f.require(a.state() != state::OPEN || a.settled_s() == 122_400, Invariant::V(30), id, "settled_s", 122_400, a.settled_s());
                }}
            }}
            report.skipped.extend(between.map(|i| (i, "no image of an earlier epoch")))
        }}'''),
(K,'        report.assert(&name("image judged"), !checked.evaluated.is_empty()',f'        let checked = if {on("BELOW-EMPTY")} {{ CheckReport::default() }} else {{ checked }};\n        report.assert(&name("image judged"), !checked.evaluated.is_empty()'),
# V11, V18
(K,'            if c.rules_version() >= 4 {\n                let expected = format_args!("{} or {}"',f'            if c.rules_version() >= 4 && !{on("V11-OLD")} || {on("BELOW-V11")} {{\n                let expected = format_args!("{{}} or {{}}"'),
(K,'matches!(a.state(), state::CLEARED | state::EXPIRED)',f'(matches!(a.state(), state::CLEARED | state::EXPIRED) || {on("V11-ANY")})'),
(K,'state::DECLINED) || to == state::EXPIRED && rules_version >= 4,',f'state::DECLINED) || to == state::EXPIRED && rules_version >= 4 && !{on("V18-0-4")},'),
(K,'to == state::CLEARED || to == state::EXPIRED && rules_version >= 4,',f'to == state::CLEARED || to == state::EXPIRED && (rules_version >= 4 && !{on("V18-OLD")} || {on("BELOW-V18")}) || {on("V18-DECLINE")} && to == state::DECLINED,'),
# V26 to V30
(K,'    i64::from(constants.params().hold_days) *',f'    i64::from(if {k4("TERM-7")} {{ 7 }} else {{ constants.params().hold_days }}) *'),
(K,'    let p = if last == 0 { c.start_ns() } else { last };\n    // The stored',f'    let p = if last == 0 && !{on("P-0")} {{ c.start_ns() }} else {{ last }};\n    // The stored'),
(K,'    let over = ended - i128::from(term(c));',f'    let ended = if {on("V26-SECOND")} {{ (i128::from(p) - i128::from(c.open_ns())).div_euclid(SECOND_NS.into()) }} else {{ ended }};\n    let over = ended - i128::from(term(c)) - i128::from({on("V26-LATE")});'),
(K,'i128::from(a.settled_s()) > over,',f'(i128::from(a.settled_s()) > over || {on("V26-GE")} && i128::from(a.settled_s()) == over) && !({on("V26-ABS")} && i128::from(a.settled_s()) > ended),'),
(K,'        if a.state() == state::OPEN {\n            f.require((i128',f'        if a.state() == state::OPEN || {on("V26-ANY")} {{\n            f.require((i128'),
(K,'(a.flags() & flags::AFTER_END != 0) == late,',f'((a.flags() & flags::AFTER_END != 0) == late || {on("V27-SET")} && !late || {on("V27-CLEAR")} && late || {on("V27-STATE")} && expired),'),
(K,'            if a.legs() & legs::AUTH_RECORD == 0 {',f'            if a.legs() & legs::AUTH_RECORD == 0 && !{on("V28-LEGS")} {{'),
(K,'            } else if a.response() != response::APPROVED {\n                f.require(false, v28',f'            }} else if a.response() != response::APPROVED && !{on("V28-RESPONSE")} {{\n                f.require(false, v28'),
(K,'            } else if a.hold() != 0 {',f'            }} else if a.hold() != 0 && !{on("V28-HOLD")} {{'),
(K,'f.require(a.flags() & flags::NO_APPROVAL == 0, v28, id, "flags"',f'f.require(a.flags() & flags::NO_APPROVAL == 0 || {on("V28-FLAGS")}, v28, id, if {on("V28-NAME")} {{ "state" }} else {{ "flags" }}'),
(K,'to != state::EXPIRED || second >= end,',f'to != state::EXPIRED || second >= end - i64::from({on("V29-LATE")}) && !({on("V29-GT")} && second == end),'),
(K,'to != state::OPEN || second == confirmed,',f'to != state::OPEN || second == confirmed || {on("V30-MORE")} && second > confirmed || {on("V30-LESS")} && second < confirmed,'),
(K,'if rules_version >= 4 && from == state::OPEN {',f'if rules_version >= 4 && (from == state::OPEN || {on("V29-ANY")}) {{'),
# payments
(K,'        && payload.reserved_is_zero();',f'        && (payload.reserved_is_zero() || {c4("PAY-RESERVED")});'),
(K,'&& validate(&record, &host).is_ok() {',f'&& (validate(&record, &host).is_ok() || {k4("PAY-HOST")}) {{'),
(K,'            status::END_OF_STREAM => break,',f'            status::END_OF_STREAM if !{k4("PAY-END")} => break,'),
(K,'constants.rules_version() >= 3 && !before.contains(&number) && highest - number <= NUMBERS_OWED;',f'constants.rules_version() >= 3 && !{k4("OWED-NOT")} && (!before.contains(&number) || {k4("OWED-TWICE")}) && highest - number <= NUMBERS_OWED - u16::from({k4("OWED-4")}) && (record.primary_value <= 32_000 || !{k4("A19")});'),
(K,'        for note in arrived() {\n',f'        for note in arrived().filter(|_| !{c4("OWED-ALL")}) {{\n'),
(K,'            f.equal(v22, id, "payments_owed", expected.into(),',f'            let expected = if {c4("OWED-IMAGE")} {{ LedgerSlot(slot(input.slots, id)).payments_owed() }} else {{ expected }};\n            f.equal(v22, id, if {c4("OWED-NAME")} {{ "payments_window" }} else {{ "payments_owed" }}, expected.into(),'),
(K,'f.equal(Invariant::V(21), ledger_id, "payments_window", 0, ledger.payments_window(c.rules_version()).into());',f'f.equal(Invariant::V(21), ledger_id, "payments_window", 0, ledger.payments_window(if {c4("V21-48")} {{ 2 }} else {{ c.rules_version() }}).into());'),
# late fees: the survivors of version 3
(K,'        let searched = &cut[cycle.saturating_sub(CYCLES_LOOKED_BACK as usize)..cycle];',f'        let searched = &cut[cycle.saturating_sub(CYCLES_LOOKED_BACK as usize - usize::from({c4("A10")} && cycle > 12))..cycle];'),
(K,'    f.equal(Invariant::V(25), c.ledger(account),',f'    if {c4("A15")} && u32::from(ledger.cycles_closed()) > c.statements() {{\n        return;\n    }}\n    f.equal(Invariant::V(25), c.ledger(account),'),
(K,'        if version_3 {\n            late_fees(',f'        if version_3 && !({i4("A27")} && !clean) {{\n            late_fees('),
(K,'chain([24, 25].into_iter().filter_map(version_3))',f'chain([24, 25].into_iter().filter(|_| !{on("BELOW-A26")}).filter_map(version_3))'),
(K,'let late_fee = if c.rules_version() >= 3 { i128::from(s.late_fee()) } else { 0 };',f'let late_fee = if c.rules_version() >= 3 && !({c4("A04")} && s.flags() == 0) {{ i128::from(s.late_fee()) }} else {{ 0 }};'),
('src/proof/report_cmd.rs','of_year.entry(civil(s.closing_day()).year)',f'of_year.entry(if {k4("C01")} {{ civil(s.cut_day()).year }} else {{ civil(s.closing_day()).year }})'),
('src/proof/report_cmd.rs','                *this_year += u64::from(s.late_fee());\n',f'                if {k4("C03")} && cycle == 12 {{\n                    *this_year = 0;\n                }}\n                *this_year += u64::from(s.late_fee());\n'),
('src/proof/rundir.rs','    if let Some(request) = mutations {\n        text += &request.lines()?;\n    }\n',f'    if let Some(request) = mutations {{\n        text += &request.lines()?;\n        if version == 4 && {on("D02")} {{\n            text = text.replace("rules_version = 4\\n", "") + "rules_version = 4\\n";\n        }}\n    }}\n'),
('src/proof/cli.rs','if self.world.is_some() || self.rules_version.is_some() ||',f'if self.world.is_some() || self.rules_version.is_some_and(|v| !(v == 4 && {on("D06")})) ||'),
# the commands
('src/proof/check_cmd.rs','previous: subject.previous.or(latest)',f'previous: subject.previous.filter(|_| !{on("NAMED-NOT")}).or(latest.filter(|_| !{on("LATEST-NOT")}))'),
('src/proof/check_cmd.rs','(subject.previous, latest) {',f'(subject.previous, latest.filter(|_| !{on("LATEST-ONE")})) {{'),
('src/proof/check_cmd.rs','    let mut text = format!("epoch      {epoch}\\nevaluated',f'    if subject.constants.rules_version() < 4 && {on("BELOW-CHECK")} {{\n        print(out, "states     EXPIRED:0\\n")?;\n    }}\n    let mut text = format!("epoch      {{epoch}}\\nevaluated'),
('src/proof/check_cmd.rs','        if found < required {',f'        if found < required && !{on("SHORT")} {{'),
('src/proof/check_cmd.rs','        egress: Some(&egress),\n',f'        egress: Some(&egress[..]).filter(|_| !({on("SHORT-V17")} && !short.is_empty())),\n'),
('src/proof/compare.rs','        lines.extend(self.notes.iter().cloned());\n',f'        if rules_word() {{\n            lines.push("flags compared: NO_APPROVAL OVER_CLEARED AFTER_END".into());\n        }}\n        lines.extend(self.notes.iter().cloned());\n'),
('src/proof/compare.rs','    pub fn render(&self, subject: &dyn Subject, rules_version: u32) -> Result<String, ProofError> {\n','    pub fn render(&self, subject: &dyn Subject, rules_version: u32) -> Result<String, ProofError> {\n        BELOW_4.store(rules_version < 4, std::sync::atomic::Ordering::SeqCst);\n'),
('src/proof/report_cmd.rs','            state::name(a.state()),\n',f'            if constants.rules_version() < 4 && {on("BELOW-DECISIONS")} && a.state() == state::OPEN {{ "EXPIRED" }} else {{ state::name(a.state()) }},\n'),
('src/proof/probe.rs','        self.check(&path, &header);\n        self.finished(KillClass::Commit',f'        if !({on("COMMIT-NOT")} && commit.epoch_id == 5) {{\n            self.check(&path, &header);\n        }}\n        self.finished(KillClass::Commit'),
('src/proof/probe.rs','            if unrecorded {\n                self.check(path, header);',f'            if unrecorded && !{on("RESTORED-NOT")} {{\n                self.check(path, header);'),
('src/proof/probe.rs','            self.previous = latest_before(',f'            self.previous = if {on("RUN-ALONE")} {{ None }} else {{ latest_before('),
('src/proof/probe.rs','header.epoch_id)?;\n        }\n        if self.notes','header.epoch_id)? };\n        }\n        if self.notes'),
]
X='expiry::'; L='late_fees::'; O='overtaken::'; V='version_4::'; U='proof::check::tests::'; P=U+'payments::'
ONE=X+'a_fault_with_its_sums_moved_along_breaks_one_invariant_at_version_4'
TWO=X+'v17_v18_v23_and_inv_029_are_broken_alone_at_version_4'
ROWS=X+'each_planted_expiry_breaks_its_own_invariant_and_no_other'
WHERE=X+'the_invariants_of_version_4_are_evaluated_wherever_what_they_read_is_given'
V26=X+'v26_measures_from_the_end_of_the_last_closed_day_with_the_term_of_the_manifest'
V27=X+'v27_requires_the_mark_exactly_on_an_expired_approval_with_a_posting'
V28=X+'v28_names_the_first_wrong_field_of_an_expired_approval'
V29=X+'v29_and_v30_compare_the_second_of_an_approval_that_was_open'
V11=X+'v11_allows_an_over_cleared_approval_to_be_cleared_or_expired'
V18=X+'v18_allows_a_hold_to_end_by_time_at_version_4_only'
UNCL=X+'v26_to_v28_are_evaluated_at_an_unclean_barrier_too'
CMD=V+'check_and_run_judge_a_run_of_version_4'
PREV=V+'check_compares_a_run_of_version_4_with_the_latest_earlier_image_and_with_the_named_one'
WELL=V+'a_well_formed_stream_of_version_4_allows_no_flag_no_break_and_no_ignored_tick'
OUT=V+'check_judges_the_outputs_that_an_image_of_version_4_counts'
REST=V+'a_run_of_version_4_checks_the_epoch_it_restored'
CLEAN=L+'v14_v15_v16_and_v21_are_judged_at_version_3_only_at_a_barrier_known_to_be_clean'
WORDS='expiry::below_version_4_no_line_names_the_expiry_or_a_clearing_after_the_end'
FIX=P+'a_payment_that_fails_any_check_of_the_host_or_the_application_is_not_accepted'
INV={1:'INV-001',2:'INV-002',3:'INV-003',4:'INV-004',5:'INV-005',6:'INV-006',7:'INV-007',8:'INV-008',9:'INV-009',10:'INV-010',11:'LIFE-027',12:'INV-012',13:'INV-013',14:'INV-014',15:'INV-015',16:'INV-016',19:'INV-030, PROOF-586',20:'INV-031, PROOF-586',21:'INV-032, PROOF-587',22:'INV-033, PROOF-589',24:'INV-036, PROOF-1056',25:'INV-037, PROOF-1056'}
RUNS=[('PROOF-1195','BELOW-CHECK',WORDS),('PROOF-1195','BELOW-COMPARE',WORDS),('PROOF-1195','BELOW-DECISIONS',WORDS),
 ('PROOF-188','FOLLOW-5',U+'the_checker_follows_versions_1_to_4_and_says_why_it_judges_nothing_at_the_next'),('PROOF-174','FOLLOW-3',CMD)]
RUNS+=[('PROOF-174/175, '+line,f'SILENT-V{n}',ONE) for n,line in INV.items()]
RUNS+=[('PROOF-184, INV-017','SILENT-V17',TWO),('LIFE-028','SILENT-V18',TWO),('PROOF-644, INV-034','SILENT-V23',TWO),('PROOF-545, INV-029','SILENT-INV-029',TWO)]
RUNS+=[(f'PROOF-1202, LIFE-0{n+3}',f'SILENT-V{n}',ROWS) for n in range(26,31)]
RUNS+=[('PROOF-186',f'SILENT-{x}',WELL) for x in ['recon_breaks','ticks_ignored','approval_flags']]+[('PROOF-186','NOT-WELL',CMD),
 ('PROOF-588, INV-019','UNCLEAN',CLEAN),('PROOF-588, INV-019','UNCLEAN',UNCL),('PROOF-591, INV-020','UNKNOWN',WHERE),('PROOF-591','NO-INGRESS',WHERE),('PROOF-184','V17-WF',OUT),
 ('PROOF-1197','V26-CLEAN',UNCL),('PROOF-1197, LIFE-034','V26-DIR',WHERE),('PROOF-1197','V26-DIR',CMD),
 ('PROOF-1199, LIFE-035','BELOW-NAMED',X+'below_version_4_none_of_v26_to_v30_is_evaluated_or_skipped'),
 ('PROOF-1200','29-UNNAMED',WHERE),('PROOF-1200','29-UNNAMED',CMD),('LIFE-036','29-ALONE',X+'without_an_earlier_table_neither_v29_nor_v30_is_reported'),
 ('PROOF-197','BELOW-EMPTY',L+'the_suite_invariants_evaluates_v1_to_v25_at_every_barrier_of_the_fee_fixtures'),
 ('LIFE-027','V11-OLD',V11),('LIFE-027','V11-ANY',V11),('INV-011','BELOW-V11',X+'below_version_4_v11_allows_the_state_cleared_alone'),
 ('LIFE-028','V18-0-4',V18),('LIFE-028','V18-OLD',V18),('INV-018','BELOW-V18',V18),('LIFE-028','V18-DECLINE',V18),
 ('PROOF-1197','TERM-7',V26),('PROOF-1198','TERM-7',V29),('LIFE-029','P-0',V26),('LIFE-029','V26-SECOND',V26),('LIFE-029','V26-LATE',V26),('LIFE-029','V26-GE',V26),('LIFE-029','V26-ABS',V26),('LIFE-029','V26-ANY',V26),
 ('LIFE-030','V27-SET',V27),('LIFE-030','V27-CLEAR',V27),('LIFE-030','V27-STATE',V27),
 ('LIFE-031, PROOF-1201','V28-LEGS',V28),('LIFE-031, PROOF-1201','V28-RESPONSE',V28),('LIFE-031, PROOF-1201','V28-HOLD',V28),('LIFE-031, PROOF-1201','V28-FLAGS',V28),('PROOF-1201','V28-NAME',ROWS),
 ('LIFE-032','V29-LATE',V29),('LIFE-032','V29-GT',V29),('LIFE-033','V30-MORE',V29),('LIFE-033','V30-LESS',V29),('LIFE-032','V29-ANY',V29),
 ('PROOF-590','PAY-RESERVED',FIX),('PROOF-590','PAY-HOST',FIX),('PROOF-590','PAY-END',P+'a_payment_counts_until_the_first_accepted_end_of_stream'),
 ('PROOF-1171','OWED-NOT',O+'every_invariant_holds_at_every_barrier_of_the_cases_of_overtaken_payments'),('PROOF-1171','OWED-TWICE',O+'the_payments_taken_are_those_the_page_names'),('PROOF-1171','OWED-4',O+'a_number_is_taken_once_and_within_five_of_the_highest'),
 ('PROOF-1171','OWED-ALL',O+'v22_expects_the_owed_numbers_of_the_payments_before_the_barrier'),('PROOF-1172','OWED-IMAGE',O+'what_v22_expects_of_payments_owed_does_not_depend_on_what_the_image_holds'),('PROOF-1173','OWED-NAME',O+'v22_expects_the_owed_numbers_of_the_payments_before_the_barrier'),
 ('PROOF-1174, INV-032','V21-48',O+'v21_reads_the_43_bits_of_the_sum_and_not_the_owed_numbers'),
 ('PROOF-183','NAMED-NOT',PREV),('PROOF-185','LATEST-NOT',PREV),('PROOF-185','LATEST-ONE',PREV),('PROOF-1013','SHORT',OUT),('PROOF-1013','SHORT-V17',OUT),
 ('PROOF-190','COMMIT-NOT',CMD),('PROOF-191','RESTORED-NOT',REST),('PROOF-191, 1198','RUN-ALONE',REST),
 ('survivor A10','A10',L+'the_look_back_reaches_six_statements_behind_the_twelfth_too'),('survivor A15','A15',L+'v25_judges_an_account_that_claims_more_closed_cycles_than_there_are'),('survivor A19','A19',O+'a_large_payment_out_of_turn_is_taken_like_a_small_one'),
 ('survivor A26, version 3','BELOW-A26','the_suite_invariants_holds_at_every_barrier_of_its_streams'),('survivor A27','A27',L+'a_wrong_fee_is_found_at_an_unclean_barrier_too'),('survivor A04','A04',L+'v2_v3_and_v4_add_the_fees_of_the_statements_and_of_the_open_cycle'),
 ('survivor C01','C01','fees::a_statement_that_is_cut_in_the_year_after_its_closing_day_counts_in_the_year_of_the_closing_day'),('survivor C03','C03','fees::the_total_of_a_year_runs_on_past_the_twelfth_statement_of_the_account'),
 ('survivor D02','D02','?'),('survivor D06','D06','versions::a_fixture_excludes_the_flag_rules_version_in_either_order')]
CORE=(WORDS,'versions::','fees::','args::')
def target(name): return ['--lib'] if name.startswith('proof::') else ['--test','proof-core' if name.startswith(CORE) or name=='?' else 'proof-check']
def test(plant,names):
    """Runs the named tests alone, each in its own target; `?` stands for every test of the command line and the reports."""
    res,why={},{}
    for t in {tuple(target(n)) for n in names}:
        mine=[n for n in names if tuple(target(n))==t]
        a=['args::','expiry::','fees::','versions::'] if '?' in mine else ['--exact',*mine]
        r=subprocess.run(['cargo','test','-p','nc-gym-card',*t,'--',*a],cwd=R,capture_output=True,text=True,env={**os.environ,'PLANT':plant})
        res|=dict(re.findall(r'^test (\S+) \.\.\. (ok|FAILED)$',r.stdout,re.M)); why|=dict(re.findall(r"^thread '(\S+)' .*?panicked at .*?:\n(.*)$",r.stdout,re.M))
    return res,why
if cmd=='apply':
    for f,x,y in EDITS:
        t=open(C+f).read(); assert t.count(x)==1,(f,t.count(x),x[:90]); open(C+f,'w').write(t.replace(x,y))
    p=C+'src/proof/compare.rs'; t=open(p).read()
    open(p,'w').write(t+f'''
static BELOW_4: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
fn rules_word() -> bool {{
    BELOW_4.load(std::sync::atomic::Ordering::SeqCst) && {on("BELOW-COMPARE")}
}}
''')
else:
    bad=0; ALL=sorted({n for _,_,n in RUNS}-{'?'}); green,_=test('',ALL); print('without a plant:',len(green),set(green.values()),flush=True)
    if set(green.values())!={'ok'} or len(green)!=len(ALL): print(set(ALL)-set(green)); sys.exit(2)
    seen={}
    for line,plant,name in RUNS:
        if only and plant not in only: continue
        if plant not in seen: seen[plant]=test(plant,sorted({n for _,p,n in RUNS if p==plant}))
        res,why=seen[plant]; red=[k for k,v in res.items() if v=='FAILED']; ok=(res.get(name)=='FAILED' or name=='?' and red); bad+=not ok
        print('ok  ' if ok else 'BAD ',line,'|',plant,'|',name if name!='?' else red,'|',why.get(name,'')[:170],flush=True)
    after,_=test('',ALL); print('without a plant, after:',len(after),set(after.values())); print('bad',bad); sys.exit(bool(bad) or set(after.values())!={'ok'})
