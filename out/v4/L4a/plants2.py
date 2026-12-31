#!/usr/bin/env python3
"""plants2.py CLONE apply|run : the plants of part 2, one build, each behind the variable PLANT. The plants err at version 4,
those of PROOF-1195 below it. The named test must be green without the plant and red with it."""
import os,re,subprocess,sys
R,cmd=sys.argv[1:]; C=R+'/gym/card-year/'
on=lambda n:f'crate::plant("{n}")'
at4=lambda n:f'(constants.rules_version() == 4 && {on(n)})'
first='''        world: {
            let mut world = world;
            if crate::plant("DIR-FIRST") {
                let held = dir.as_ref().and_then(|d: &PathBuf| crate::world::Manifest::read(&d.join("ingress.manifest")).ok());
                world.rules_version = held.map(|m| m.rules_version()).or(world.rules_version);
            }
            world.choice()?
        },
'''
EDITS=[
('src/lib.rs','pub mod world;\n','pub mod world;\n\npub fn plant(name: &str) -> bool {\n    std::env::var("PLANT").is_ok_and(|v| v == name)\n}\n'),
('src/proof/cli.rs','GenerateArgs { world: world.choice()?, dir }','GenerateArgs {\n'+first+'        dir,\n    }'),
('src/proof/cli.rs','        world: world.choice()?,\n        dir,\n        topology',first+'        dir,\n        topology'),
('src/proof/digest.rs','state::DECLINED, state::EXPIRED];\n    if rules_version >= 4 {',f'state::DECLINED, state::EXPIRED];\n    const MOVED: [u8; 5] = [state::PENDING, state::OPEN, state::CLEARED, state::EXPIRED, state::DECLINED];\n    if {on("STATE-GONE")} {{ return &ALL[..4]; }}\n    if rules_version >= 4 && {on("STATE-ORDER")} {{ return &MOVED; }}\n    if rules_version >= 4 || {on("STATE-BELOW")} {{'),
('src/proof/digest.rs','(flags::AFTER_END, "AFTER_END")];\n    if rules_version >= 4 {',f'(flags::AFTER_END, "AFTER_END")];\n    if {on("FLAG-GONE")} {{ return &ALL[..2]; }}\n    if rules_version >= 4 || {on("FLAG-BELOW")} || (rules_version == 3 && {on("FLAG-AT-3")}) {{'),
('src/proof/digest.rs','        counts.payments = (constants',f'        if {at4("NO-ZERO")} {{\n            flagged[2] = flagged[2].max(1);\n        }}\n        counts.payments = (constants'),
('src/proof/digest.rs','                counts.credited = counts.credited.wrapping_add(statement.payments());\n',f'                if !{at4("CREDITED-ST")} {{\n                    counts.credited = counts.credited.wrapping_add(statement.payments());\n                }}\n'),
('src/proof/digest.rs','            counts.credited = counts.credited.wrapping_add(ledger.cycle_payments());\n',f'            if !{at4("CREDITED-LE")} {{\n                counts.credited = counts.credited.wrapping_add(ledger.cycle_payments());\n            }}\n'),
('src/proof/digest.rs','ledger.payments_window(constants.rules_version())',f'ledger.payments_window(if {at4("WAITING")} {{ 2 }} else {{ constants.rules_version() }})'),
('src/proof/digest.rs','            if ledger.past_due() == ACCOUNT_IS_PAST_DUE {',f'            if ledger.past_due() == ACCOUNT_IS_PAST_DUE && !{at4("MISSED-LE")} {{'),
('src/proof/digest.rs','counts.due.wrapping_add(u64::from(statement.minimum_due()))',f'counts.due.wrapping_add(if {at4("DUE")} {{ u64::from(statement.minimum_due() as u16 & 0xFFF) }} else {{ u64::from(statement.minimum_due()) }})'),
('src/proof/digest.rs','not_on_a_statement: ledgers.map(|l| u64::from(l.cycle_late_fee())).sum()',f'not_on_a_statement: ledgers.map(|l| if {at4("FEES-OPEN")} {{ 0 }} else {{ u64::from(l.cycle_late_fee()) }}).sum()'),
('src/proof/digest.rs','(constants.rules_version() >= 3).then(|| FeeCounts',f'(constants.rules_version() >= 3 && !{at4("NO-FEES")}).then(|| FeeCounts'),
('src/proof/digest.rs','if self.rules_version >= 2 { line("rules", self.rules_version) }',f'if self.rules_version >= 2 && !(self.rules_version == 4 && {on("NO-RULES")}) {{ line("rules", self.rules_version) }}'),
('src/proof/digest.rs','        digest: digest(&egress, &dlq, &export),',f'        digest: if {at4("DIGEST")} {{ sha256(&[&egress[..], &dlq[..], &export[..]].concat()) }} else {{ digest(&egress, &dlq, &export) }},'),
('src/proof/report_cmd.rs','            if constants.rules_version() >= 2 {\n',f'            if constants.rules_version() >= 2 && !{at4("ST-PAY")} {{\n'),
('src/proof/report_cmd.rs','                let this_year = of_year.entry(civil(s.closing_day()).year)',f'                let this_year = of_year.entry(if {at4("YEAR-ONE")} {{ 0 }} else if {at4("YEAR-DUE")} {{ civil(s.due_day()).year }} else {{ civil(s.closing_day()).year }})'),
('src/proof/report_cmd.rs','                *this_year += u64::from(s.late_fee());\n',f'                *this_year += u64::from(s.late_fee()) + u64::from({at4("YEAR-PLUS")} && s.late_fee() > 0);\n'),
('src/proof/report_cmd.rs','late fee up to {}", s.late_fee(), amounts.first.max(amounts.repeat));',f'late fee up to {{}}", if {at4("FEE-0")} {{ 0 }} else {{ s.late_fee() }}, if {at4("UP-TO-FIRST")} {{ amounts.first }} else {{ amounts.first.max(amounts.repeat) }});\n                if {at4("UP-TO-GONE")} && s.minimum_due() == 0 {{\n                    text.truncate(text.rfind(", late fee up to").unwrap());\n                }}\n                if {at4("TERM-SHOWN")} {{\n                    *text += ", term 7";\n                }}'),
('src/proof/report_cmd.rs','&& s.flags() & statement_flags::PAST_DUE != 0 {',f'&& (s.flags() & statement_flags::PAST_DUE != 0 || ({at4("MARK")} && s.flags() != 0)) && !{at4("NO-MARK")} {{'),
]
E='expiry::'
HAND=E+'a_run_of_version_4_prints_the_figures_worked_out_by_hand'
YEAR=E+'the_fees_of_a_year_start_again_at_version_4_with_the_first_statement_that_closes_in_the_next'
CNT=E+'the_counts_of_version_4_end_with_the_expired_and_with_those_cleared_after_the_end'
SUMS=E+'the_payment_and_fee_counts_of_version_4_are_sums_without_the_owed_numbers'
SAME=E+'a_statement_of_version_4_has_the_line_of_version_3'
BELOW=E+'below_version_4_no_line_names_the_expiry_or_a_clearing_after_the_end'
FILES=E+'a_finished_run_of_version_4_prints_what_its_files_say_and_the_digest_of_version_1'
OVER=E+'a_hold_flag_below_version_4_is_refused_whatever_stream_the_directory_holds'
RUNS=[('PROOF-1192','DIR-FIRST',OVER),
 ('PROOF-1194','STATE-GONE',CNT),('PROOF-1194','STATE-GONE',HAND),('PROOF-1194','STATE-ORDER',CNT),('PROOF-1194','FLAG-GONE',CNT),('PROOF-1194','FLAG-GONE',HAND),('PROOF-1194','NO-ZERO',CNT),
 ('PROOF-1195','STATE-BELOW',BELOW),('PROOF-1195','FLAG-BELOW',BELOW),('PROOF-1195','FLAG-AT-3',BELOW),
 ('PROOF-582','NO-RULES',HAND),('PROOF-582','NO-RULES',FILES),
 ('PROOF-583','CREDITED-ST',HAND),('PROOF-583','CREDITED-LE',HAND),('PROOF-583','WAITING',SUMS),
 ('PROOF-584','MISSED-LE',HAND),('PROOF-584','DUE',HAND),('PROOF-1055','FEES-OPEN',HAND),('PROOF-1055','NO-FEES',HAND),
 ('PROOF-585','DIGEST',FILES),
 ('PROOF-579','ST-PAY',HAND),('PROOF-580','MARK',SAME),('PROOF-580','NO-MARK',HAND),
 ('PROOF-1052, STMT-063','FEE-0',HAND),('PROOF-1053, STMT-064','YEAR-ONE',YEAR),('PROOF-1053, STMT-064','YEAR-DUE',YEAR),('PROOF-1053, STMT-064','YEAR-PLUS',HAND),
 ('PROOF-1170, STMT-103','UP-TO-FIRST',HAND),('PROOF-1170, STMT-103','UP-TO-GONE',HAND),('PROOF-1196','TERM-SHOWN',SAME)]
def test(plant):
    r=subprocess.run(['cargo','test','-p','nc-gym-card','--test','proof-core','--','expiry::'],cwd=R,capture_output=True,text=True,env={**os.environ,'PLANT':plant})
    return dict(re.findall(r'^test (\S+) \.\.\. (ok|FAILED)$',r.stdout,re.M)),dict(re.findall(r"^thread '(\S+)' .*?panicked at .*?:\n(.*)$",r.stdout,re.M)),r
if cmd=='apply':
    for f,x,y in EDITS:
        t=open(C+f).read(); assert t.count(x)==1,(f,t.count(x),x[:90]); open(C+f,'w').write(t.replace(x,y))
else:
    bad=0; green,_,r=test(''); print('without a plant:',len(green),set(green.values()),flush=True)
    if set(green.values())!={'ok'}: print(r.stdout[-3000:],r.stderr[-1000:]); sys.exit(2)
    seen={}
    for line,plant,name in RUNS:
        if plant not in seen: seen[plant]=test(plant)
        res,why,_=seen[plant]; ok=res.get(name)=='FAILED' and len(res)==len(green); bad+=not ok
        print('ok  ' if ok else 'BAD ',line,'|',plant,'|',name,'|',why.get(name,'')[:150],'| red in all:',sum(v=='FAILED' for v in res.values()),flush=True)
    after,_,_=test(''); print('without a plant, after:',len(after),set(after.values())); print('bad',bad); sys.exit(bool(bad) or set(after.values())!={'ok'})
